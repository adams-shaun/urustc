#define NOTHING
#define ERASE(x)
#define KEEP(x) x
#define T_(x) #x
#define T(x) T_(x)
#define EMPTY_ALIAS NOTHING
#define INNER first NOTHING last
T(INNER)
T(start EMPTY_ALIAS end)
T(first KEEP(NOTHING) last)
T(first ERASE(UNKNOWN) last)
T(+NOTHING+)
T(+ERASE() +)
#undef NOTHING
#define NOTHING middle
T(INNER)
