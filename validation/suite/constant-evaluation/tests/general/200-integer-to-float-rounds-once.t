// VALIDATION: compile-pass
// An integer that a constant converts to float is rounded once, from all its
// bits. By way of a double it would lose the last bit first, and then go to
// the even neighbor below. This must not depend on the compiler's own host.

constexpr unsigned long long middle = (1ull << 63) + (1ull << 39);
constexpr float above = middle + 1;
constexpr float at = middle;
constexpr float below = 3 * (1ull << 39) + (1ull << 63) - 1;
static_assert(above == 0x1.000002p63f, "just above the middle goes up");
static_assert(at == 0x1p63f, "the middle goes to the even neighbor");
static_assert(below == 0x1.000002p63f, "just below the next middle goes down");

constexpr long long negative = -(1ll << 62) - (1ll << 38) - 1;
static_assert(static_cast<float>(negative) == -0x1.000002p62f, "a negative number");
static_assert(static_cast<float>(~0ull) == 0x1p64f, "the greatest number");
static_assert(static_cast<double>((1ull << 63) + (1ull << 10) + 1) == 0x1.0000000000001p63, "a double");

int main()
{
  return above == 0x1.000002p63f ? 0 : 1;
}
