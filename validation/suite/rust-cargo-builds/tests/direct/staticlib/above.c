/* In `libabove.a`. Another library has the function that this one calls. */
int inside_twice(int n);
int above_twice(int n) { return inside_twice(n) + 1; }
