// machrun: runs a Mach-O program for macOS on Linux, on the same processor.
// It maps the program, binds what it imports to the C library or to the
// functions below, which translate what macOS numbers otherwise, and calls
// its entry. Libraries that the program was built with load the same way.
// For compiler tests: no frameworks.
#define _GNU_SOURCE
#include <dirent.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <math.h>
#include <poll.h>
#include <pthread.h>
#include <semaphore.h>
#include <signal.h>
#include <spawn.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/random.h>
#include <sys/resource.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <sys/uio.h>
#include <sys/un.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
#include <unwind.h>

static void die(const char *what, const char *name) {
    fprintf(stderr, "machrun: %s%s%s\n", what, name ? ": " : "", name ? name : "");
    _exit(121);
}

typedef struct { void *thunk; uint64_t key, offset; } Tlv;
static int g_argc;
static char **g_argv, **g_env;
static const char *g_path, *g_apple[] = {"executable_path=", 0};
// The program and the libraries that it loads.
typedef struct {
    const char *path;
    uint8_t *segments[32], *base, *tls;
    uint64_t slide, text_size, tls_file, tls_size, tls_align;
    const uint8_t *exports;
} Image;
static Image g_images[16];
static int g_count;

// Error numbers.
static int darwin_errno(int e) {
    static const short map[][2] = {
        {EAGAIN, 35}, {EDEADLK, 11}, {EINPROGRESS, 36}, {EALREADY, 37}, {ENOTSOCK, 38},
        {EDESTADDRREQ, 39}, {EMSGSIZE, 40}, {EPROTOTYPE, 41}, {ENOPROTOOPT, 42},
        {EPROTONOSUPPORT, 43}, {EOPNOTSUPP, 102}, {EAFNOSUPPORT, 47}, {EADDRINUSE, 48},
        {EADDRNOTAVAIL, 49}, {ENETDOWN, 50}, {ENETUNREACH, 51}, {ECONNABORTED, 53},
        {ECONNRESET, 54}, {ENOBUFS, 55}, {EISCONN, 56}, {ENOTCONN, 57}, {ETIMEDOUT, 60},
        {ECONNREFUSED, 61}, {ELOOP, 62}, {ENAMETOOLONG, 63}, {EHOSTUNREACH, 65},
        {ENOTEMPTY, 66}, {ENOSYS, 78}, {EILSEQ, 92}, {EOVERFLOW, 84}, {ECANCELED, 89},
    };
    for (unsigned i = 0; i < sizeof map / sizeof *map; i++)
        if (map[i][0] == e) return map[i][1];
    return e;
}
extern int __xpg_strerror_r(int, char *, size_t);
static __thread int t_errno;
static int *d_error(void) { t_errno = darwin_errno(errno); return &t_errno; }
static int d_strerror_r(int e, char *buf, size_t n) {
    for (int i = 1; i < 134; i++)
        if (darwin_errno(i) == e) return __xpg_strerror_r(i, buf, n);
    return __xpg_strerror_r(e, buf, n);
}

// A variable argument is on the stack in Apple's convention for Arm: as a
// ninth argument of this one.
#ifdef __aarch64__
#define PAD long p2, long p3, long p4, long p5, long p6, long p7,
#define PAD3 long p3, long p4, long p5, long p6, long p7,
#else
#define PAD
#define PAD3
#endif
static int open_flags(int f) {
    int out = f & 3;
    static const int map[][2] = {{4, O_NONBLOCK}, {8, O_APPEND}, {0x80, O_SYNC}, {0x100, O_NOFOLLOW},
        {0x200, O_CREAT}, {0x400, O_TRUNC}, {0x800, O_EXCL}, {0x20000, O_NOCTTY},
        {0x100000, O_DIRECTORY}, {0x1000000, O_CLOEXEC}};
    for (unsigned i = 0; i < sizeof map / sizeof *map; i++) if (f & map[i][0]) out |= map[i][1];
    return out;
}
// What a Mac does not have is not there.
static const char *known(const char *path) {
    return !strncmp(path, "/proc/", 6) || !strcmp(path, "/proc") || !strcmp(path, "/dev/full") ? "/none/such" : path;
}
static int d_open(const char *path, int flags, PAD int mode) { return open(known(path), open_flags(flags), mode); }
static int d_openat(int dir, const char *path, int flags, PAD3 int mode) {
    return openat(dir == -2 ? AT_FDCWD : dir, known(path), open_flags(flags), mode);
}
static int d_fcntl(int fd, int cmd, PAD long arg) {
    switch (cmd) {
    case 3: { int f = fcntl(fd, F_GETFL); if (f < 0) return f;
        return (f & 3) | (f & O_NONBLOCK ? 4 : 0) | (f & O_APPEND ? 8 : 0); }
    case 4: return fcntl(fd, F_SETFL, open_flags(arg));
    case 67: return fcntl(fd, F_DUPFD_CLOEXEC, arg);
    case 51: return fsync(fd);
    case 50: { char link[64]; snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
        ssize_t n = readlink(link, (char *)arg, 1023); if (n < 0) return -1; ((char *)arg)[n] = 0; return 0; }
    default: return cmd <= 4 ? fcntl(fd, cmd, arg) : (errno = EINVAL, -1);
    }
}
static int d_ioctl(int fd, unsigned long cmd, PAD void *arg) {
    (void)arg;
    if (cmd == 0x20006601) return fcntl(fd, F_SETFD, FD_CLOEXEC);  // FIOCLEX
    if (cmd == 0x8004667e) return fcntl(fd, F_SETFL, *(int *)arg ? O_NONBLOCK : 0);  // FIONBIO
    errno = ENOTTY; return -1;
}
// A number that is none has no sign.
static int d_vsnprintf(char *b, size_t n, const char *f, va_list list) {
    int size = vsnprintf(b, n, f, list);
    if (size == 4 && n > 4 && !strcmp(b, "-nan")) strcpy(b, "nan"), size = 3;
    return size;
}
#ifdef __aarch64__
// `printf(format, ...)` and its kind: the variable arguments begin at the
// stack pointer, each in 8 bytes, as those of a list after the registers.
static va_list stack_list(void **stack) {
    va_list list;
    memset(&list, 0, sizeof list);
    ((void **)&list)[0] = stack;  // __stack, and no registers left
    return list;
}
#define STACK(first) va_list list = stack_list((void **)&first)
static int d_printf(const char *f, long p1, long p2, long p3, long p4, long p5, long p6, long p7, long s) {
    STACK(s); return vprintf(f, list); }
static int d_snprintf(char *b, size_t n, const char *f, long p3, long p4, long p5, long p6, long p7, long s) {
    STACK(s); return d_vsnprintf(b, n, f, list); }
#else
#define d_printf printf
static int d_snprintf(char *b, size_t n, const char *f, ...) {
    va_list list; va_start(list, f); int size = d_vsnprintf(b, n, f, list); va_end(list); return size;
}
#endif

static void *d_mmap(void *at, size_t n, int prot, int flags, int fd, off_t off) {
    int out = flags & 0x13;
    if (flags & 0x1000) out |= MAP_ANONYMOUS;
    if (flags & 0x40) out |= MAP_NORESERVE;
    return mmap(at, n, prot, out, flags & 0x1000 ? -1 : fd, off);
}
static long d_sysconf(int name) {
    switch (name) {
    case 1: return sysconf(_SC_ARG_MAX);
    case 3: return sysconf(_SC_CLK_TCK);
    case 5: return sysconf(_SC_OPEN_MAX);
    case 29: return sysconf(_SC_PAGESIZE);
    case 57: return sysconf(_SC_NPROCESSORS_CONF);
    case 58: return sysconf(_SC_NPROCESSORS_ONLN);
    case 70: return 1024;
    case 71: return 4096;
    default: errno = EINVAL; return -1;
    }
}

// Threads. A mutex or condition of macOS that a program initializes as data
// begins with a signature, and one that is ours does not.
// Two threads may be the first to use one.
static void *ours(uint64_t *p, uint64_t signature, size_t size) {
    static pthread_mutex_t one = PTHREAD_MUTEX_INITIALIZER;
    if (__atomic_load_n(p, __ATOMIC_ACQUIRE) != signature) return p;
    pthread_mutex_lock(&one);
    if (p[0] == signature) { memset(p + 1, 0, size - 8); __atomic_store_n(p, 0, __ATOMIC_RELEASE); }
    pthread_mutex_unlock(&one);
    return p;
}
static pthread_mutex_t *mutex(uint64_t *m) { return ours(m, 0x32AAABA7, sizeof(pthread_mutex_t)); }
static int d_mutex_lock(uint64_t *m) { return darwin_errno(pthread_mutex_lock(mutex(m))); }
static int d_mutex_trylock(uint64_t *m) { return pthread_mutex_trylock(mutex(m)); }
static int d_mutex_unlock(uint64_t *m) { return darwin_errno(pthread_mutex_unlock(mutex(m))); }
static int d_mutexattr_settype(pthread_mutexattr_t *a, int kind) {
    static const int map[] = {PTHREAD_MUTEX_NORMAL, PTHREAD_MUTEX_ERRORCHECK, PTHREAD_MUTEX_RECURSIVE};
    return pthread_mutexattr_settype(a, map[kind % 3]);
}
static int d_threadid(pthread_t t, uint64_t *id) { (void)t; *id = syscall(SYS_gettid); return 0; }
static int d_setname(const char *name) { char s[16]; strncpy(s, name, 15); s[15] = 0; return pthread_setname_np(pthread_self(), s); }
static size_t stack_of(pthread_t t, void **top) {
    pthread_attr_t a; void *low; size_t n;
    if (pthread_getattr_np(t, &a)) die("no stack", 0);
    pthread_attr_getstack(&a, &low, &n); pthread_attr_destroy(&a);
    if (top) *top = (char *)low + n;
    return n;
}
static void *d_stackaddr(pthread_t t) { void *top; stack_of(t, &top); return top; }
static size_t d_stacksize(pthread_t t) { return stack_of(t, 0); }
static int d_attr_setstacksize(pthread_attr_t *a, size_t n) { return darwin_errno(pthread_attr_setstacksize(a, n)); }
static pthread_cond_t *cond(uint64_t *c) { return ours(c, 0x3CB0B1BB, sizeof(pthread_cond_t)); }
static int d_cond_wait(uint64_t *c, uint64_t *m) { return darwin_errno(pthread_cond_wait(cond(c), mutex(m))); }
static int d_cond_signal(uint64_t *c) { return darwin_errno(pthread_cond_signal(cond(c))); }
static int d_cond_broadcast(uint64_t *c) { return darwin_errno(pthread_cond_broadcast(cond(c))); }
static int d_cond_destroy(uint64_t *c) { return darwin_errno(pthread_cond_destroy(cond(c))); }
static int d_cond_relative(uint64_t *c, uint64_t *m, const struct timespec *t) {
    struct timespec at; clock_gettime(CLOCK_REALTIME, &at);
    at.tv_sec += t->tv_sec; at.tv_nsec += t->tv_nsec;
    if (at.tv_nsec >= 1000000000) at.tv_nsec -= 1000000000, at.tv_sec++;
    return darwin_errno(pthread_cond_timedwait(cond(c), mutex(m), &at));
}
static sem_t *d_sem_create(long n) { sem_t *s = malloc(sizeof *s); sem_init(s, 0, n); return s; }
static void d_sem_release(sem_t *s) { sem_destroy(s); free(s); }
static long d_sem_signal(sem_t *s) { sem_post(s); return 0; }
static long d_sem_wait(sem_t *s, uint64_t until) {
    if (until == ~0ull) { while (sem_wait(s)) {} return 0; }
    struct timespec at = {until / 1000000000, until % 1000000000};
    int r; while ((r = sem_timedwait(s, &at)) && errno == EINTR) {}
    return r ? 49 : 0;
}
static uint64_t d_time(uint64_t when, int64_t delta) {
    struct timespec now; clock_gettime(CLOCK_REALTIME, &now);
    return (when ? when : now.tv_sec * 1000000000ull + now.tv_nsec) + delta;
}

// Signals: accepted, but for the few that a test sends itself.
typedef struct { void *handler; uint32_t mask; int flags; } DSigaction;
static int d_sigaction(int sig, const DSigaction *new, DSigaction *old) { (void)sig; (void)new; if (old) memset(old, 0, sizeof *old); return 0; }
typedef struct { void *sp; size_t size; int flags; } DStack;
static int d_sigaltstack(const DStack *new, DStack *old) {
    stack_t n, o;
    if (new) n = (stack_t){.ss_sp = new->sp, .ss_flags = new->flags & 4 ? SS_DISABLE : 0, .ss_size = new->size};
    int r = sigaltstack(new ? &n : 0, &o);
    if (old) *old = (DStack){o.ss_sp, o.ss_size, o.ss_flags & SS_DISABLE ? 4 : 0};
    return r;
}
static void *d_signal(int sig, void *handler) { return signal(sig, handler); }

// Processes. macOS's attributes and file actions are pointers, and its sets of signals are 4 bytes.
static void set_of(sigset_t *out, const uint32_t *set) {
    sigemptyset(out);
    for (int i = 0; i < 32; i++) if (*set >> i & 1) sigaddset(out, i + 1);
}
static int d_sigemptyset(uint32_t *set) { *set = 0; return 0; }
static int d_sigaddset(uint32_t *set, int sig) { *set |= 1u << (sig - 1); return 0; }
static int d_sigmask(int how, const uint32_t *new, uint32_t *old) {
    sigset_t n; if (new) set_of(&n, new); if (old) *old = 0;
    return new ? pthread_sigmask(how - 1, &n, 0) : 0;
}
static int d_attr_init(posix_spawnattr_t **a) { *a = malloc(sizeof **a); return posix_spawnattr_init(*a); }
static int d_attr_destroy(posix_spawnattr_t **a) { free(*a); return 0; }
static int d_attr_flags(posix_spawnattr_t **a, short flags) { return posix_spawnattr_setflags(*a, flags & 15); }
static int d_attr_pgroup(posix_spawnattr_t **a, pid_t group) { return posix_spawnattr_setpgroup(*a, group); }
static int d_attr_default(posix_spawnattr_t **a, const uint32_t *set) { sigset_t s; set_of(&s, set); return posix_spawnattr_setsigdefault(*a, &s); }
static int d_attr_mask(posix_spawnattr_t **a, const uint32_t *set) { sigset_t s; set_of(&s, set); return posix_spawnattr_setsigmask(*a, &s); }
static int d_actions_init(posix_spawn_file_actions_t **a) { *a = malloc(sizeof **a); return posix_spawn_file_actions_init(*a); }
static int d_actions_destroy(posix_spawn_file_actions_t **a) { posix_spawn_file_actions_destroy(*a); free(*a); return 0; }
static int d_actions_dup2(posix_spawn_file_actions_t **a, int from, int to) { return posix_spawn_file_actions_adddup2(*a, from, to); }
static int d_actions_chdir(posix_spawn_file_actions_t **a, const char *to) { return posix_spawn_file_actions_addchdir_np(*a, to); }
// The arguments that start `path`: a program for macOS is this program's.
static char **through(const char *path, char **argv, char *own) {
    uint32_t magic = 0; int fd = open(path, O_RDONLY | O_CLOEXEC), count = 0;
    if (fd >= 0) { if (read(fd, &magic, 4) != 4) magic = 0; close(fd); }
    if (magic != 0xfeedfacf || readlink("/proc/self/exe", own, 4095) < 0) return 0;
    while (argv[count]) count++;
    char **out = calloc(count + 2, sizeof *out);
    out[0] = own; out[1] = (char *)path;
    for (int i = 1; i < count; i++) out[i + 1] = argv[i];
    return out;
}
static int d_spawn(pid_t *pid, const char *path, posix_spawn_file_actions_t **actions, posix_spawnattr_t **attr, char **argv, char **envp) {
    char own[4096] = {0}, **more = through(path, argv, own);
    return darwin_errno(posix_spawnp(pid, more ? own : path, actions ? *actions : 0, attr ? *attr : 0, more ? more : argv, envp));
}
static int d_exec(const char *path, char **argv) {
    char own[4096] = {0}, **more = through(path, argv, own);
    environ = g_env;
    return more ? execv(own, more) : execvp(path, argv);
}

// Files.
typedef struct { int32_t dev; uint16_t mode, nlink; uint64_t ino; uint32_t uid, gid; int32_t rdev;
    struct timespec atime, mtime, ctime, birth; int64_t size, blocks; int32_t blksize; uint32_t flags, gen; int32_t spare; int64_t q[2]; } DStat;
static int to_stat(int r, const struct stat *s, DStat *d) {
    if (r) return r;
    *d = (DStat){.dev = s->st_dev, .mode = s->st_mode, .nlink = s->st_nlink, .ino = s->st_ino, .uid = s->st_uid, .gid = s->st_gid,
        .rdev = s->st_rdev, .atime = s->st_atim, .mtime = s->st_mtim, .ctime = s->st_ctim, .birth = s->st_ctim,
        .size = s->st_size, .blocks = s->st_blocks, .blksize = s->st_blksize};
    return 0;
}
static int d_stat(const char *p, DStat *d) { struct stat s; return to_stat(stat(known(p), &s), &s, d); }
static int d_lstat(const char *p, DStat *d) { struct stat s; return to_stat(lstat(known(p), &s), &s, d); }
// A copy of a file: it can't share the content of the first one here.
static int d_clonefile(int from, int folder, const char *to, int flags) {
    (void)from, (void)folder, (void)to, (void)flags; errno = EXDEV; return -1;
}
static int64_t *d_copy_state(void) { return calloc(1, sizeof(int64_t)); }
static int d_copy_state_free(int64_t *s) { free(s); return 0; }
static int d_copy_state_get(int64_t *s, uint32_t what, int64_t *to) {
    if (what != 8) { errno = EINVAL; return -1; }
    *to = *s; return 0;
}
static int d_copyfile(int from, int to, int64_t *state, uint32_t flags) {
    char part[65536]; ssize_t n; struct stat s;
    while ((n = read(from, part, sizeof part)) > 0) {
        for (ssize_t at = 0, w; at < n; at += w) if ((w = write(to, part + at, n - at)) < 0) return -1;
        if (state) *state += n;
    }
    if (n < 0) return -1;
    // Its access goes with it (COPYFILE_STAT).
    return flags & 2 ? (fstat(from, &s) ? -1 : fchmod(to, s.st_mode)) : 0;
}
static int d_unlinkat(int dir, const char *path, int flags) {
    return unlinkat(dir == -2 ? AT_FDCWD : dir, path, flags & 0x80 ? AT_REMOVEDIR : 0);
}
// The address of a socket in a folder starts with its length and a short family.
typedef struct { uint8_t size, family; char path[104]; } DAddress;
static socklen_t unix_address(const DAddress *from, socklen_t size, struct sockaddr_un *to) {
    if (from->family != AF_UNIX || size < 2 || size > sizeof *from) die("another kind of socket address", 0);
    *to = (struct sockaddr_un){.sun_family = AF_UNIX};
    memcpy(to->sun_path, from->path, size - 2);
    return size;
}
static int d_bind(int fd, const DAddress *a, socklen_t size) {
    struct sockaddr_un to; size = unix_address(a, size, &to);
    return bind(fd, (struct sockaddr *)&to, size);
}
static int d_connect(int fd, const DAddress *a, socklen_t size) {
    struct sockaddr_un to; size = unix_address(a, size, &to);
    return connect(fd, (struct sockaddr *)&to, size);
}
static int d_accept(int fd, DAddress *a, socklen_t *size) {
    int got = accept(fd, 0, 0);
    if (got >= 0 && a) *a = (DAddress){.size = 2, .family = AF_UNIX}, *size = 2;
    return got;
}
// The time that a socket waits, and that a closed one raises no signal.
static int d_setsockopt(int fd, int level, int name, const void *value, socklen_t size) {
    if (level != 0xffff) return setsockopt(fd, level, name, value, size);
    if (name == 0x1022) return 0;
    if (name != 0x1005 && name != 0x1006) { errno = ENOPROTOOPT; return -1; }
    // Nor does a Mac set it once the other end is gone.
    struct pollfd other = {.fd = fd};
    if (poll(&other, 1, 0) > 0 && other.revents & POLLHUP) { errno = EINVAL; return -1; }
    struct timeval time = {*(const int64_t *)value, *(const int32_t *)((const char *)value + 8)};
    return setsockopt(fd, SOL_SOCKET, name == 0x1006 ? SO_RCVTIMEO : SO_SNDTIMEO, &time, sizeof time);
}
// Times of a file, in the order of the bits that name them: made, changed, read.
static int d_setattrlist(int fd, const uint32_t *list, const struct timespec *t, size_t size, uint64_t options) {
    struct timespec to[2] = {{0, UTIME_OMIT}, {0, UTIME_OMIT}};
    uint32_t common = list[1]; (void)size, (void)options;
    if (common & ~0x1600u) { errno = EINVAL; return -1; }
    if (common & 0x200) t++;
    if (common & 0x400) to[1] = *t++;
    if (common & 0x1000) to[0] = *t;
    return futimens(fd, to);
}
static int d_fstat(int fd, DStat *d) { struct stat s; return to_stat(fstat(fd, &s), &s, d); }
typedef struct { uint64_t ino, off; uint16_t reclen, namlen; uint8_t type; char name[1024]; } DDirent;
static int d_readdir_r(DIR *dir, DDirent *e, DDirent **out) {
    errno = 0; struct dirent *l = readdir(dir); *out = 0;
    if (!l) return errno;
    e->ino = l->d_ino; e->type = l->d_type; e->namlen = strlen(l->d_name); strcpy(e->name, l->d_name); *out = e;
    return 0;
}
static DDirent *d_readdir(DIR *dir) { static __thread DDirent e; DDirent *out; return d_readdir_r(dir, &e, &out) ? 0 : out; }
static char *d_realpath(const char *p, char *out) { return realpath(known(p), out); }
static DIR *d_opendir(const char *p) { return opendir(known(p)); }
static ssize_t d_readlink(const char *p, char *out, size_t size) { return readlink(known(p), out, size); }

// Time, randomness and the process.
static int d_clock(int id, struct timespec *t) {
    return clock_gettime(id == 0 ? CLOCK_REALTIME : id == 12 ? CLOCK_PROCESS_CPUTIME_ID : id == 16 ? CLOCK_THREAD_CPUTIME_ID : CLOCK_MONOTONIC, t);
}
static int d_random(void *at, size_t n) { while (n) { ssize_t r = getrandom(at, n, 0); if (r > 0) at = (char *)at + r, n -= r; } return 0; }
static int *d_argc(void) { return &g_argc; }
static char ***d_argv(void) { return &g_argv; }
static char ***d_environ(void) { return &g_env; }
static int d_exepath(char *out, uint32_t *n) { char p[4096]; if (!realpath(g_path, p)) return -1;
    uint32_t need = strlen(p) + 1; if (*n < need) { *n = need; return -1; } strcpy(out, p); return 0; }
static int d_sysctlbyname(const char *name, void *out, size_t *n, void *new, size_t m) {
    (void)new; (void)m; (void)out; (void)n; (void)name; errno = ENOENT; return -1; }
static int d_sysctl(int *mib, unsigned k, void *out, size_t *n, void *new, size_t m) {
    (void)new; (void)m; if (k == 2 && mib[0] == 6 && mib[1] == 25) { *(int *)out = sysconf(_SC_NPROCESSORS_ONLN); *n = 4; return 0; }
    errno = ENOENT; return -1; }
static void *d_dlopen(const char *path, int mode), *d_dlsym(void *h, const char *name);
static int d_dlclose(void *h) { (void)h; return 0; }
static char *t_problem;
static const char *d_dlerror(void) { char *text = t_problem; t_problem = 0; return text; }
static int d_tlv_atexit(void (*f)(void *), void *obj) { extern int __cxa_thread_atexit_impl(void (*)(void *), void *, void *); return __cxa_thread_atexit_impl(f, obj, &g_argc); }
static void d_assert_rtn(const char *f, const char *file, int line, const char *e) { fprintf(stderr, "%s:%d: %s: %s\n", file, line, f, e); abort(); }
static void d_bzero(void *at, size_t n) { memset(at, 0, n); }
static void d_pattern16(char *at, const char *pattern, size_t n) { for (size_t i = 0; i < n; i++) at[i] = pattern[i % 16]; }
static void d_sincos_unused(void) { die("a function that returns two values", "sincos"); }

static const struct { const char *name; void *at; } SHIMS[] = {
#define S(name, f) {name, (void *)(f)}
    S("__error", d_error), S("strerror_r", d_strerror_r), S("open", d_open), S("openat", d_openat), S("fcntl", d_fcntl),
    S("ioctl", d_ioctl), S("printf", d_printf), S("snprintf", d_snprintf), S("mmap", d_mmap), S("sysconf", d_sysconf),
    S("pthread_mutex_lock", d_mutex_lock), S("pthread_mutex_trylock", d_mutex_trylock), S("pthread_mutex_unlock", d_mutex_unlock),
    S("pthread_mutexattr_settype", d_mutexattr_settype), S("pthread_threadid_np", d_threadid), S("pthread_setname_np", d_setname),
    S("pthread_get_stackaddr_np", d_stackaddr), S("pthread_get_stacksize_np", d_stacksize), S("pthread_attr_setstacksize", d_attr_setstacksize),
    S("pthread_cond_timedwait_relative_np", d_cond_relative), S("pthread_cond_wait", d_cond_wait),
    S("pthread_cond_signal", d_cond_signal), S("pthread_cond_broadcast", d_cond_broadcast), S("pthread_cond_destroy", d_cond_destroy),
    S("dispatch_semaphore_create", d_sem_create), S("dispatch_release", d_sem_release), S("dispatch_semaphore_signal", d_sem_signal),
    S("dispatch_semaphore_wait", d_sem_wait), S("dispatch_time", d_time),
    S("sigaction", d_sigaction), S("sigaltstack", d_sigaltstack), S("signal", d_signal),
    S("sigemptyset", d_sigemptyset), S("sigaddset", d_sigaddset), S("pthread_sigmask", d_sigmask), S("sigprocmask", d_sigmask),
    S("posix_spawnattr_init", d_attr_init), S("posix_spawnattr_destroy", d_attr_destroy), S("posix_spawnattr_setflags", d_attr_flags),
    S("posix_spawnattr_setpgroup", d_attr_pgroup), S("posix_spawnattr_setsigdefault", d_attr_default), S("posix_spawnattr_setsigmask", d_attr_mask),
    S("posix_spawn_file_actions_init", d_actions_init), S("posix_spawn_file_actions_destroy", d_actions_destroy),
    S("posix_spawn_file_actions_adddup2", d_actions_dup2), S("posix_spawn_file_actions_addchdir_np", d_actions_chdir),
    S("posix_spawn_file_actions_addchdir", d_actions_chdir), S("posix_spawnp", d_spawn), S("posix_spawn", d_spawn), S("execvp", d_exec),
    S("stat", d_stat), S("lstat", d_lstat), S("fstat", d_fstat), S("stat$INODE64", d_stat), S("lstat$INODE64", d_lstat), S("fstat$INODE64", d_fstat),
    S("readdir", d_readdir), S("readdir$INODE64", d_readdir), S("readdir_r", d_readdir_r), S("readdir_r$INODE64", d_readdir_r),
    S("opendir$INODE64", d_opendir), S("opendir", d_opendir), S("readlink", d_readlink), S("realpath$DARWIN_EXTSN", d_realpath), S("realpath", d_realpath),
    S("clock_gettime", d_clock), S("CCRandomGenerateBytes", d_random), S("getentropy", d_random),
    S("_NSGetArgc", d_argc), S("_NSGetArgv", d_argv), S("_NSGetEnviron", d_environ), S("_NSGetExecutablePath", d_exepath),
    S("sysctlbyname", d_sysctlbyname), S("sysctl", d_sysctl), S("dlsym", d_dlsym), S("dlerror", d_dlerror),
    S("dlopen", d_dlopen), S("dlclose", d_dlclose), S("atexit", atexit), S("_tlv_atexit", d_tlv_atexit),
    S("__assert_rtn", d_assert_rtn), S("__bzero", d_bzero), S("bzero", d_bzero), S("memset_pattern16", d_pattern16), S("__sincos_stret", d_sincos_unused),
    S("unlinkat", d_unlinkat), S("bind", d_bind), S("connect", d_connect), S("accept", d_accept), S("setsockopt", d_setsockopt), S("fsetattrlist", d_setattrlist), S("fclonefileat", d_clonefile), S("fcopyfile", d_copyfile), S("copyfile_state_alloc", d_copy_state),
    S("copyfile_state_free", d_copy_state_free), S("copyfile_state_get", d_copy_state_get),
    {"__stdinp", &stdin}, {"__stdoutp", &stdout}, {"__stderrp", &stderr},
};

// Thread-local variables: each has a descriptor, whose function gives the
// variable's address in the calling thread and changes one register alone.
static __thread uint8_t *t_blocks[16];
__attribute__((used)) void *machrun_tlv(Tlv *d) {
    if (!t_blocks[d->key]) {
        Image *of = &g_images[d->key];
        uint8_t *block = aligned_alloc(of->tls_align, (of->tls_size + of->tls_align - 1) / of->tls_align * of->tls_align);
        memcpy(block, of->tls, of->tls_file);
        memset(block + of->tls_file, 0, of->tls_size - of->tls_file);
        t_blocks[d->key] = block;
    }
    return t_blocks[d->key] + d->offset;
}
void machrun_thunk(void);
#ifdef __aarch64__
__asm__(".text\n.globl machrun_thunk\nmachrun_thunk:\n"
    "stp x29,x30,[sp,#-16]!\nmov x29,sp\nsub sp,sp,#656\n"
    "stp x1,x2,[sp]\nstp x3,x4,[sp,#16]\nstp x5,x6,[sp,#32]\nstp x7,x8,[sp,#48]\nstp x9,x10,[sp,#64]\nstp x11,x12,[sp,#80]\n"
    "stp x13,x14,[sp,#96]\nstr x15,[sp,#112]\nstp q0,q1,[sp,#128]\nstp q2,q3,[sp,#160]\nstp q4,q5,[sp,#192]\nstp q6,q7,[sp,#224]\n"
    "stp q8,q9,[sp,#256]\nstp q10,q11,[sp,#288]\nstp q12,q13,[sp,#320]\nstp q14,q15,[sp,#352]\nstp q16,q17,[sp,#384]\nstp q18,q19,[sp,#416]\n"
    "stp q20,q21,[sp,#448]\nstp q22,q23,[sp,#480]\nstp q24,q25,[sp,#512]\nstp q26,q27,[sp,#544]\nstp q28,q29,[sp,#576]\nstp q30,q31,[sp,#608]\n"
    "bl machrun_tlv\n"
    "ldp x1,x2,[sp]\nldp x3,x4,[sp,#16]\nldp x5,x6,[sp,#32]\nldp x7,x8,[sp,#48]\nldp x9,x10,[sp,#64]\nldp x11,x12,[sp,#80]\n"
    "ldp x13,x14,[sp,#96]\nldr x15,[sp,#112]\nldp q0,q1,[sp,#128]\nldp q2,q3,[sp,#160]\nldp q4,q5,[sp,#192]\nldp q6,q7,[sp,#224]\n"
    "ldp q8,q9,[sp,#256]\nldp q10,q11,[sp,#288]\nldp q12,q13,[sp,#320]\nldp q14,q15,[sp,#352]\nldp q16,q17,[sp,#384]\nldp q18,q19,[sp,#416]\n"
    "ldp q20,q21,[sp,#448]\nldp q22,q23,[sp,#480]\nldp q24,q25,[sp,#512]\nldp q26,q27,[sp,#544]\nldp q28,q29,[sp,#576]\nldp q30,q31,[sp,#608]\n"
    "mov sp,x29\nldp x29,x30,[sp],#16\nret\n");
#else
__asm__(".text\n.globl machrun_thunk\nmachrun_thunk:\n"
    "push %rbp\nmov %rsp,%rbp\npush %rdi\npush %rsi\npush %rdx\npush %rcx\npush %r8\npush %r9\npush %r10\npush %r11\n"
    "sub $640,%rsp\nand $-64,%rsp\nfxsave (%rsp)\ncall machrun_tlv\nfxrstor (%rsp)\nlea -64(%rbp),%rsp\n"
    "pop %r11\npop %r10\npop %r9\npop %r8\npop %rcx\npop %rdx\npop %rsi\npop %rdi\npop %rbp\nret\n");
#endif

static uint64_t uleb(const uint8_t **p) { uint64_t v = 0; int s = 0; uint8_t b; do { b = *(*p)++; v |= (uint64_t)(b & 127) << s; s += 7; } while (b & 128); return v; }
static int64_t sleb(const uint8_t **p) { int64_t v = 0; int s = 0; uint8_t b; do { b = *(*p)++; v |= (int64_t)(b & 127) << s; s += 7; } while (b & 128);
    if (s < 64 && b & 64) v |= -1ll << s; return v; }

// The address of what a library exports as `name`: its names are the edges of a tree.
static void *exported(const Image *of, const char *name) {
    const uint8_t *p = of->exports;
    while (p) {
        uint64_t here = uleb(&p);
        if (!*name) return here && !(uleb(&p) & 8) ? of->base + uleb(&p) : 0;
        p += here;
        const uint8_t *next = 0;
        for (int edges = *p++; edges--; ) {
            size_t n = strlen((const char *)p); int same = !strncmp(name, (const char *)p, n);
            p += n + 1;
            uint64_t to = uleb(&p);
            if (same) { name += n; next = of->exports + to; break; }
        }
        p = next;
    }
    return 0;
}
static void *in_libraries(const char *name) {
    for (int i = 1; i < g_count; i++) { void *at = exported(&g_images[i], name); if (at) return at; }
    return 0;
}
static __attribute__((noreturn)) void missing_call(void) { die("a function that nothing defines was called (MACHRUN_MISSING=1 lists them)", 0); __builtin_unreachable(); }
static void *resolve(const char *name, int weak) {
    const char *plain = name[0] == '_' ? name + 1 : name;
    if (!strcmp(name, "__tlv_bootstrap")) return (void *)machrun_thunk;
    void *at = in_libraries(name);
    if (at) return at;
    for (unsigned i = 0; i < sizeof SHIMS / sizeof *SHIMS; i++)
        if (!strcmp(SHIMS[i].name, plain)) return SHIMS[i].at;
    if (!strcmp(name, "dyld_stub_binder")) return (void *)missing_call;  // lazy ones are bound at once
    char cut[128]; const char *variant = strchr(plain, '$');  // `close$NOCANCEL`
    if (variant && variant - plain < 128) { memcpy(cut, plain, variant - plain); cut[variant - plain] = 0; plain = cut; }
    at = dlsym(RTLD_DEFAULT, plain);
    if (at || weak) return at;
    if (getenv("MACHRUN_MISSING")) fprintf(stderr, "machrun: nothing defines %s\n", name);
    return (void *)missing_call;
}
static void bind_all(const Image *to, const uint8_t *p, const uint8_t *end, int lazy) {
    const char *name = ""; int weak = 0; int64_t addend = 0; uint8_t *at = 0; uint64_t n, skip;
#define PUT() (*(uint64_t *)at = (uint64_t)resolve(name, weak) + addend)
    while (p < end) {
        uint8_t op = *p & 0xf0, imm = *p++ & 15;
        switch (op) {
        case 0x00: if (!lazy) return; break;
        case 0x10: case 0x30: break;
        case 0x20: uleb(&p); break;
        case 0x40: name = (const char *)p; weak = imm & 1; p += strlen(name) + 1; break;
        case 0x50: break;
        case 0x60: addend = sleb(&p); break;
        case 0x70: at = to->segments[imm] + uleb(&p); break;
        case 0x80: at += uleb(&p); break;
        case 0x90: PUT(); at += 8; break;
        case 0xa0: PUT(); at += 8 + uleb(&p); break;
        case 0xb0: PUT(); at += 8 + 8 * imm; break;
        case 0xc0: n = uleb(&p); skip = uleb(&p); while (n--) { PUT(); at += 8 + skip; } break;
        default: die("binding information", 0);
        }
    }
}
static void rebase(const Image *to, const uint8_t *p, const uint8_t *end) {
    uint8_t *at = 0; uint64_t n, skip;
#define ADD() (*(uint64_t *)at += to->slide)
    while (p < end) {
        uint8_t op = *p & 0xf0, imm = *p++ & 15;
        switch (op) {
        case 0x00: return;
        case 0x10: break;
        case 0x20: at = to->segments[imm] + uleb(&p); break;
        case 0x30: at += uleb(&p); break;
        case 0x40: at += 8 * imm; break;
        case 0x50: while (imm--) { ADD(); at += 8; } break;
        case 0x60: n = uleb(&p); while (n--) { ADD(); at += 8; } break;
        case 0x70: ADD(); at += 8 + uleb(&p); break;
        case 0x80: n = uleb(&p); skip = uleb(&p); while (n--) { ADD(); at += 8 + skip; } break;
        }
    }
}

#ifdef __aarch64__
#define PAGE 0x4000
#else
#define PAGE 0x1000
#endif
// The unwind tables for libgcc, which reads up to a zero word: macOS's have none, but an end. In a
// copy near by, what is relative to its own address needs the distance added.
static int moved(uint8_t *at, int form, int64_t by) {
    int size = (form & 7) == 3 ? 4 : 8;
    if (form == 0xff) return 0;
    if ((form & 0x70) == 0x10) { if (size == 4) *(int32_t *)at += by; else *(int64_t *)at += by; }
    return size;
}
static void register_frames(const Image *of, const uint8_t *from, uint64_t size) {
    extern void __register_frame(void *);
    uint8_t *copy = mmap(of->base - 0x10000000, size + 8, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0);
    if (copy == MAP_FAILED) die("cannot map", "unwind tables");
    memcpy(copy, from, size);
    int64_t by = from - copy;
    for (uint8_t *entry = copy, *next; entry + 4 < copy + size && *(uint32_t *)entry; entry = next) {
        next = entry + 4 + *(uint32_t *)entry;
        uint32_t back = *(uint32_t *)(entry + 4);
        int code = 0, data = 0xff, common = back == 0;
        const uint8_t *text = common ? entry + 9 : entry + 4 - back + 9, *p = text + strlen((char *)text) + 1;
        uleb(&p); sleb(&p); uleb(&p);
        if (*text == 'z') uleb(&p);
        for (const uint8_t *letter = text + 1; *text == 'z' && *letter; letter++) {
            if (*letter == 'R') code = *p++;
            else if (*letter == 'L') data = *p++;
            else if (*letter == 'P') { int form = *p++; p += moved((uint8_t *)p, form, common ? by : 0); }
        }
        if (common) continue;
        uint8_t *at = entry + 8;
        at += moved(at, code, by);
        at += (code & 7) == 3 ? 4 : 8;
        const uint8_t *more = at;
        if (*text == 'z' && uleb(&more) && data != 0xff) {
            int wide = (data & 7) != 3, none = wide ? !*(int64_t *)more : !*(int32_t *)more;
            if (!none) moved((uint8_t *)more, data, by);
        }
    }
    __register_frame(copy);
}

typedef struct { uint32_t cmd, size; char name[16]; uint64_t addr, vmsize, off, filesize; uint32_t max, init, count, flags; } Segment;
typedef struct { char name[16], segment[16]; uint64_t addr, size; uint32_t off, align, reloff, count, flags, r[3]; } Section;


// Loads the program or library at `path`, runs its initializers and says where its entry is.
static Image *load(const char *path, uint64_t *entry) {
    int fd = open(path, O_RDONLY | O_CLOEXEC); struct stat s;
    if (fd < 0 || fstat(fd, &s)) return 0;
    uint8_t *file = mmap(0, s.st_size, PROT_READ, MAP_PRIVATE, fd, 0);
    close(fd);
    uint32_t *head = (uint32_t *)file;
#ifdef __aarch64__
    if (head[0] != 0xfeedfacf || head[1] != 0x0100000c) die("not a program for this processor", path);
#else
    if (head[0] != 0xfeedfacf || head[1] != 0x01000007) die("not a program for this processor", path);
#endif
    if (g_count == 16) die("too many libraries", path);
    Image *new = &g_images[g_count];
    new->path = path; new->slide = 0x5500000000 + 0x200000000 * (uint64_t)g_count; new->tls_align = 16;
    const uint32_t *info = 0; Section *inits[64]; int init_count = 0; uint8_t *frames = 0; uint64_t frames_size = 0;
    int segments = 0;
    uint8_t *cmd = file + 32;
    for (uint32_t i = 0; i < head[4]; i++, cmd += ((uint32_t *)cmd)[1]) {
        uint32_t kind = *(uint32_t *)cmd;
        if (kind == 0x19) {
            Segment *g = (Segment *)cmd; uint8_t *at = (uint8_t *)(g->addr + new->slide);
            new->segments[segments++] = at;
            if (!g->init && !g->filesize) continue;
            uint64_t size = (g->vmsize + PAGE - 1) & ~(PAGE - 1ull);
            if (mmap(at, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0) != at) die("cannot map", g->name);
            memcpy(at, file + g->off, g->filesize);
            if (!strcmp(g->name, "__TEXT")) new->base = at, new->text_size = g->filesize;
            Section *c = (Section *)(g + 1);
            for (uint32_t k = 0; k < g->count; k++, c++) {
                uint32_t type = c->flags & 0xff;
                uint8_t *where = (uint8_t *)(c->addr + new->slide);
                if (type == 0x11 || type == 0x12) {  // thread-local data, then zeros
                    if (!new->tls) new->tls = where;
                    if (1ull << c->align > new->tls_align) new->tls_align = 1ull << c->align;
                    uint64_t end = where + c->size - new->tls;
                    if (type == 0x11) new->tls_file = end;
                    new->tls_size = end;
                }
                for (uint64_t at = 0; type == 0x13 && at < c->size; at += sizeof(Tlv)) ((Tlv *)(where + at))->key = g_count;
                if (type == 9 && init_count < 64) inits[init_count++] = c;
                if (!strncmp(c->name, "__eh_frame", 16)) frames = where, frames_size = c->size;
            }
        } else if (kind == 0x80000022 || kind == 0x22) info = (uint32_t *)cmd;
        else if (kind == 0x80000028 && entry) *entry = *(uint64_t *)(cmd + 8);
        else if (kind == 0x80000034) die("chained fixups are not known here: link for macOS 11", 0);
    }
    if (!info || !new->base) die("no binding information", path);
    if (info[11]) new->exports = file + info[10];
    g_count++;
    // The libraries that it was linked with, but for those of the system.
    cmd = file + 32;
    for (uint32_t i = 0; i < head[4]; i++, cmd += ((uint32_t *)cmd)[1]) {
        uint32_t *c = (uint32_t *)cmd; const char *name = (const char *)cmd + c[2];
        if ((c[0] == 0xc || c[0] == 0x80000018) && strncmp(name, "/usr/lib/", 9) && strncmp(name, "/System/", 8) && !d_dlopen(name, 0))
            die("cannot open", name);
    }
    rebase(new, file + info[2], file + info[2] + info[3]);
    bind_all(new, file + info[4], file + info[4] + info[5], 0);
    // A weak definition of the program's own stands, so its weak bindings are done.
    bind_all(new, file + info[8], file + info[8] + info[9], 1);
    cmd = file + 32;
    for (uint32_t i = 0; i < head[4]; i++, cmd += ((uint32_t *)cmd)[1]) {
        Segment *g = (Segment *)cmd;
        if (g->cmd != 0x19 || !g->init) continue;
        mprotect((void *)(g->addr + new->slide), (g->vmsize + PAGE - 1) & ~(PAGE - 1ull), g->init);
    }
#ifdef __aarch64__
    __builtin___clear_cache((char *)new->base, (char *)new->base + new->text_size);
#endif
    if (frames) register_frames(new, frames, frames_size);
    for (int i = 0; i < init_count; i++) {
        void (**f)(int, char **, char **, const char **) = (void *)(inits[i]->addr + new->slide);
        for (uint64_t k = 0; k < inits[i]->size / 8; k++) f[k](g_argc, g_argv, g_env, g_apple);
    }
    return new;
}

// A library by its path, or by its name in one of the folders that a variable lists.
static void *d_dlopen(const char *path, int mode) {
    (void)mode;
    if (!path) return &g_images[0];
    const char *name = strrchr(path, '/'); name = name ? name + 1 : path;
    for (int i = 1; i < g_count; i++) {
        const char *known = strrchr(g_images[i].path, '/');
        if (!strcmp(known ? known + 1 : g_images[i].path, name)) return &g_images[i];
    }
    Image *found = access(path, R_OK) ? 0 : load(strdup(path), 0);
    static const char *const LISTS[] = {"DYLD_LIBRARY_PATH", "DYLD_FALLBACK_LIBRARY_PATH", "LD_LIBRARY_PATH"};
    for (int i = 0; i < 3 && !found; i++) {
        const char *folder = getenv(LISTS[i]);
        while (folder && *folder && !found) {
            size_t n = strcspn(folder, ":"); char *full = malloc(n + strlen(name) + 2);
            sprintf(full, "%.*s/%s", (int)n, folder, name);
            if (access(full, R_OK)) free(full); else found = load(full, 0);
            folder += n + (folder[n] == ':');
        }
    }
    if (!found && asprintf(&t_problem, "dlopen(%s): no such file", path) < 0) t_problem = 0;
    return found;
}
static void *d_dlsym(void *h, const char *name) {
    char full[512]; snprintf(full, sizeof full, "_%s", name);
    Image *of = h; int known = of >= g_images && of < g_images + g_count;
    void *at = known ? exported(of, full) : in_libraries(full);
    if (!at && asprintf(&t_problem, "dlsym(%s): symbol not found", name) < 0) t_problem = 0;
    return at;
}

int main(int argc, char **argv, char **envp) {
    if (argc < 2) die("machrun PROGRAM [ARGUMENTS]", 0);
    g_path = argv[1]; g_argc = argc - 1; g_argv = argv + 1; g_env = envp;
    uint64_t entry = 0;
    Image *program = load(g_path, &entry);
    if (!program) die("cannot open", g_path);
    int (*start)(int, char **, char **, const char **) = (void *)(program->base + entry);
    exit(start(g_argc, g_argv, g_env, g_apple));
}
