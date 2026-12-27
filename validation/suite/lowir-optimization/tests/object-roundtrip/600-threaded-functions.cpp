// Enough independent functions to reach the parallel passes. Calls keep
// the bodies large through optimization, with a distinct constant in each.
extern unsigned mix(unsigned);

#define FUNCTION(N)                                      \
    unsigned step##N(unsigned x) {                       \
        x = mix(x + N) ^ mix(x + 1);                     \
        x = mix(x + 2) ^ mix(x + 3);                     \
        x = mix(x + 4) ^ mix(x + 5);                     \
        x = mix(x + 6) ^ mix(x + 7);                     \
        return mix(x + 8) ^ mix(x + 9);                  \
    }
#define TEN(N) FUNCTION(N##0) FUNCTION(N##1) FUNCTION(N##2) FUNCTION(N##3) FUNCTION(N##4) \
               FUNCTION(N##5) FUNCTION(N##6) FUNCTION(N##7) FUNCTION(N##8) FUNCTION(N##9)
#define HUNDRED(N) TEN(N##0) TEN(N##1) TEN(N##2) TEN(N##3) TEN(N##4) \
                   TEN(N##5) TEN(N##6) TEN(N##7) TEN(N##8) TEN(N##9)
HUNDRED(1)
HUNDRED(2)
HUNDRED(3)
HUNDRED(4)
