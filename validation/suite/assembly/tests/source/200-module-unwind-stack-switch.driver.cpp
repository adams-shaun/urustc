extern "C" long call_on_stack(long (*)(long), long, void*);

alignas(16) static unsigned char stack[1 << 16];

static long half(long value)
{
    if (value & 1)
        throw value;
    return value / 2;
}

static long attempt(long value)
{
    try {
        return call_on_stack(half, value, stack + sizeof stack);
    } catch (long odd) {
        return -odd;
    }
}

int main()
{
    return attempt(8) != 4 || attempt(5) != -5 || attempt(6) != 3;
}
