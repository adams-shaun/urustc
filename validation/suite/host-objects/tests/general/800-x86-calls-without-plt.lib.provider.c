int provided(int n) { return n + 8; }
int (*callback)(int) = provided;
