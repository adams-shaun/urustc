extern "C" unsigned char quoted_name[], odd_name[], written_name[];

int main()
{
    written_name[0]++;
    return quoted_name[0] != 1 || quoted_name[1] != 5 || odd_name[0] != 2 || odd_name[1] != 4 || written_name[0] != 4;
}
