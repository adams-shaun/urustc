extern "C" long table_target(long value)
{
    return value * 10;
}

extern "C" long call_attached(long), jump_attached(long), call_written(long), jump_written(long);

int main()
{
    return call_attached(3) != 31 || jump_attached(4) != 40 || call_written(5) != 52 || jump_written(6) != 60;
}
