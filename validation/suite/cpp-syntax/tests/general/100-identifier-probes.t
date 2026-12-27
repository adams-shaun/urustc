// A type operator and an ordinary name can both precede a parenthesis.
typedef int I;
__attribute__((unused)) I value;
__typeof__(value) copy;
static_assert(__is_same(I, __typeof__(copy)), "same");
int fetch(I);
int use() { return fetch(copy); }
