// An atomic operation keeps other threads from seeing half of it. It says nothing
// about loads and stores elsewhere in the function, unless it orders them.
extern "C" {
typedef unsigned long word;
struct Node {
    word first, second, third, fourth;
    word count;
};

word counted(Node* n, word a) {
    __atomic_store_n(&n->count, a, __ATOMIC_RELAXED);
    const word x = n->first, y = n->second;
    n->third = x + a;
    n->fourth = y + a;
    return x ^ y;
}
// What was written before must be seen by whoever reads the flag.
void published(Node* n, word a) {
    n->first = a;
    __atomic_store_n(&n->count, 1, __ATOMIC_RELEASE);
    n->second = a;
}
}
