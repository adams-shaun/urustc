extern "C" {
extern __thread int counter;
int* general_dynamic();
int local_dynamic();
int* initial_exec();
int* local_exec();
int sums();
}

int main()
{
    if (counter != 100)
        return 1;
    if (general_dynamic() != &counter || initial_exec() != &counter || local_exec() != &counter)
        return 2;
    if (local_dynamic() != 30)
        return 3;
    counter = 7;
    if (sums() != 37)
        return 4;
    return sums() != 42;
}
