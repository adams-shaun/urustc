extern "C" int lengths();
extern "C" long chained(int);
extern "C" int backwards(int);

int main()
{
    if (int failed = lengths())
        return failed;
    if (chained(0) != 6 || chained(1) != 6)
        return 4;
    return backwards(4) != 10;
}
