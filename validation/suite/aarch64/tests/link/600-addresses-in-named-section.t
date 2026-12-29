// A constant that holds an address is written once by the loader, also in a
// section that the program names. One without stays in read-only memory.
static const int numbers[2] = {15, 27};

__attribute__((used, section("ours.pointers")))
static const int* const pointers[2] = {&numbers[1], &numbers[0]};

__attribute__((used, section("ours.numbers")))
static const int plain = 4;

int main()
{
	const int* const volatile* read = pointers;
	const volatile int* number = &plain;
	return *read[0] - *read[1] + *number;
}
