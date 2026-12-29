extern "C" {
long wide_address();
int far_call();
int count(long);
unsigned lengths();
extern const unsigned char more_sizes[5];
}

int main()
{
    if (wide_address() != 0x1210)
        return 1;
    if (far_call() != 33)
        return 2;
    if (count(0) != 0 || count(4) != 12)
        return 3;
    if (lengths() != 0x03060403)
        return 4;
    const unsigned char expected[] = {3, 3, 8, 3, 2};
    for (int i = 0; i < 5; ++i)
        if (more_sizes[i] != expected[i])
            return 5 + i;
    return 0;
}
