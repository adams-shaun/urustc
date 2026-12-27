// A large compare constant may also supply the selected value.
using Size = unsigned long;
constexpr Size cap = 0x7fffffffffffffful;

__attribute__((noinline)) Size clamp(Size n) {
  return n > cap ? cap : n;
}

__attribute__((noinline)) Size replace(Size n) {
  return n > cap ? cap + 1 : n;
}

int main() {
  return clamp(cap) != cap || clamp(cap + 2) != cap ||
         replace(cap - 1) != cap - 1 || replace(cap + 2) != cap + 1;
}
