#define JOINED fo ## o
#define foo 17
#define INC(x) ((x) + 1)
#define NAME INC
#define RUN NAME (JOINED)
#define CHAIN RUN + RUN
#define EMPTY
#define SELF SELF + 1
#define Q_(x) #x
#define Q(x) Q_(x)
#define FIRST(x, y) x
#define AS_ARGS JOINED, EMPTY foo
CHAIN
SELF
Q(start EMPTY end RUN)
Q((AS_ARGS))
FIRST(AS_ARGS, 9)
#undef foo
#define foo 21
RUN
