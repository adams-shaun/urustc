/* Nothing calls for this object. It counts itself before `main`. */
extern int enrolled;

__attribute__((constructor)) static void enrol(void) { enrolled += 1; }
