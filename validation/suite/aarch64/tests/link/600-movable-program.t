// `cc` makes this a program that can move, and a shared library may have what
// it only declares. Without an option for position-independent code, the
// addresses come from the global offset table all the same. Its own symbols
// need no table.
extern "C" {
extern int stock[4];
int count(int);
}

int own = 5;
static int (*pick())(int) { return &count; }

int main() {
  int *place = stock;
  place[1] += own;
  return pick()(place[1]) + stock[3];
}
