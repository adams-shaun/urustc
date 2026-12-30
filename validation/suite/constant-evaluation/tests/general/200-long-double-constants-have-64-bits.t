// VALIDATION: compile-pass
// A long double constant has the 64 bits and the exponents of the x87 format,
// and every operation is rounded to them once. This must not depend on the
// long double of the computer that compiles it, which may be a double.

constexpr long double one = 1;
static_assert(one + 0x1p-63L != one, "the last of 64 bits");
static_assert(one + 0x1p-64L == one, "the middle goes to the even neighbor");
static_assert(one + 0x1p-63L + 0x1p-64L == one + 0x1p-62L, "also when that is above");

constexpr long double third = one / 3;
static_assert(third == 0xaaaaaaaaaaaaaaabp-65L, "a quotient");
static_assert(0.1L == 0xcccccccccccccccdp-67L, "a decimal number");
static_assert(0x1p16383L * 0x1p-16445L == 0x1p-62L, "the range of the exponents");
static_assert(0x1p-16445L / 2 == 0, "below the least value");

static_assert(~0ull + one == 0x1p64L, "from an integer");
static_assert(static_cast<unsigned long long>(0x1p64L - 1) == ~0ull, "to an integer");
static_assert(static_cast<double>(one + 0x1p-53L + 0x1p-63L) == 0x1.0000000000001p0, "to double");
static_assert(static_cast<float>(one + 0x1p-24L + 0x1p-63L) == 0x1.000002p0f, "to float");

struct Value { long double number; unsigned long long significand; unsigned short exponent; };

Value values[] = {
  {2, 0x8000000000000000, 0x4000},
  {-third, 0xaaaaaaaaaaaaaaab, 0xbffd},
  {0x1.8p-16400L, 0x0000300000000000, 0},
  {0xffffffffffffffffp16320L, 0xffffffffffffffff, 0x7ffe},
};

int main()
{
  for (const Value& value : values) {
    const unsigned char* bytes = reinterpret_cast<const unsigned char*>(&value.number);
    for (int i = 0; i < 10; ++i) {
      unsigned expected = i < 8 ? value.significand >> (8 * i) : value.exponent >> (8 * (i - 8));
      if (bytes[i] != (expected & 255))
        return 1 + i;
    }
  }
  return 0;
}
