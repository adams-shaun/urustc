#define NAME CALL
#define CALL(x) VALUE(x)
#define VALUE(x) x
#define CONSTANT(unused) N
#define N 9
#define LOOP LOOP
#define LINK() CALL
#define PASS(x) x
#define TEXT_INNER(x) #x
#define TEXT(x) TEXT_INNER(x)
NAME(1) LINK()(2) PASS(NAME)(3) CONSTANT(LOOP) LOOP
TEXT(NAME(4) CONSTANT(1) LOOP)
#undef N
#define N 7
CONSTANT(3) N
