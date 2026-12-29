extern "C" int names();
extern "C" int second();
extern "C" int dispatch(int);
extern "C" const unsigned char *formats();
extern "C" long *own_storage();
asm(".comm shared_storage, 24, 32");
extern "C" long shared_storage[3];

int main()
{
    if (names() != 118)
        return 1;
    if (second() != 5)
        return 2;
    if (dispatch(0) != 10 || dispatch(1) != 20 || dispatch(2) != 30)
        return 3;
    const unsigned char expected[] = {
        5, 0xac, 2, 0xc8, 1, 0xd4, 0x7d, 63, 0xc0, 0, 0xb8, 0x7e,
        0, 0, 0xc0, 0x3f, 0, 0, 0, 0, 0, 0x88, 0xa3, 0xc0,
    };
    const unsigned char *data = formats();
    for (unsigned i = 0; i < sizeof expected; ++i)
        if (data[i] != expected[i])
            return 10 + i;
    data += sizeof expected + 200;
    if (data[0] != 0x34 || data[1] != 0x12 || data[2] != 0x34 || data[3] != 0x12)
        return 4;
    long *storage = own_storage();
    if (own_storage() != storage || storage[0] != 0 || storage[1] != 2)
        return 5;
    if ((long)storage % 16 != 0 || (long)shared_storage % 32 != 0)
        return 6;
    return shared_storage[0] != 4 || shared_storage[2] != 0;
}
