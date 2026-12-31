// A call that ends a function is a jump: the callee returns to the caller. This holds
// for each way through the function, also where the ways meet in one return. A result
// that nobody asked for may stay in its register.
extern "C" {
void release(void*);
int told(int);
struct Stock {
    char* from;
    unsigned long bytes;
    void** free;
};

// What lies in the stock goes back to its list. The rest came from elsewhere.
void give(const Stock* s, void* p, unsigned long list) {
    if ((unsigned long)((char*)p - s->from) < s->bytes) {
        *(void**)p = s->free[list];
        s->free[list] = p;
    } else {
        release(p);
    }
}
void tell(int kind, int* count) {
    if (kind > 3)
        *count += 1;
    else if (kind != 0)
        told(kind);
}
// Here the return hands over something else.
int counted(int kind) {
    if (kind > 3) told(kind);
    return kind;
}
}
