extern "C" int first();
extern "C" int second();
extern "C" int own_names();
extern "C" void probes();
extern "C" int hits_of_one();
extern "C" int total_hits;

int main()
{
    if (first() != 100 || second() != 101102 || first() != 103)
        return 1;
    probes();
    if (hits_of_one() != 2 || total_hits != 3)
        return 2;
    return own_names() != 7;
}
