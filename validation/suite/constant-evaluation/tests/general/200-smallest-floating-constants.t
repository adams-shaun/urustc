// VALIDATION: compile-pass
// Below its least exponent a floating type has fewer bits, down to one. Such a
// constant keeps them, and an operation is rounded to those that are left.

constexpr float single = 0x1p-149f;
constexpr double least = 0x1p-1074;
constexpr long double extended = 0x1p-16445L;
static_assert(single * 0.5f == 0 && single * 0.75f == single, "a float");
static_assert(least * 0.5 == 0 && least * 0.75 == least, "a double");
static_assert(extended * 0.5L == 0 && extended * 0.75L == extended, "a long double");
static_assert(static_cast<float>(0x1.8p-149) == 0x1p-148f, "from double");
static_assert(static_cast<double>(0x1.7p-1073L) == 0x1p-1073 + least, "from long double");

float singles[] = {single, -0x1.8p-130f, 0x1.fffffcp-127f};
double doubles[] = {least, -0x1.8p-1030, 0x1.ffffffffffffep-1023};
long double extendeds[] = {extended, -0x1.8p-16400L, 0x0.fffffffffffffffep-16382L};

int main()
{
  if (singles[1] != -0x3p-131f || singles[2] + single != 0x1p-126f)
    return 1;
  if (doubles[1] != -0x3p-1031 || doubles[2] + doubles[0] != 0x1p-1022)
    return 2;
  if (extendeds[1] != -0x3p-16401L || extendeds[2] + extendeds[0] != 0x1p-16382L)
    return 3;
  return 0;
}
