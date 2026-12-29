extern "C" {
void numbers(int*);
long addresses(long);
int widths();
int distances();
}

int main()
{
    int values[7];
    numbers(values);
    const int expected[] = {24, 4, -4, 10, 8, 9, 20};
    for (int i = 0; i < 7; ++i)
        if (values[i] != expected[i])
            return i + 1;
    if (addresses(1) != 420)
        return 8;
    if (widths() != 710)
        return 9;
    return distances() == 21 ? 0 : 10;
}
