extern "C" {
long before_brackets(const long*);
long two_brackets(const long*, long);
int symbols(long);
int stores();
int indirect(long);
int thread_pointer();
}

int main()
{
    const long values[] = {1, 2, 3, 4, 5};
    if (before_brackets(values) != 234)
        return 1;
    if (two_brackets(values, 2) != 345)
        return 2;
    if (symbols(2) != 32131)
        return 3;
    if (stores() != 7)
        return 4;
    if (indirect(0) != 11 || indirect(1) != 22)
        return 5;
    return thread_pointer() != 1;
}
