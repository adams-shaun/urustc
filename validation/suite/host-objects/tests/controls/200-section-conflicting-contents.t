// A section has the properties of code or of data.
__attribute__((section("shared"))) int variable = 1;
__attribute__((section("shared"))) int function() { return variable; }

int main()
{
	return function();
}
