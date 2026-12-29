extern "C" long label_distance();
extern "C" long own_distance();
extern "C" int skipped_code(int);

int main()
{
    if (label_distance() != 4)
        return 1;
    if (own_distance() != 0)
        return 2;
    return skipped_code(5) != 7;
}
