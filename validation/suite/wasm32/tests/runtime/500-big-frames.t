// A frame can be larger than the stack that a module usually has: a link can
// ask for more. So a compiler accepts the function, and the test at its start
// finds out whether there is room.
extern "C" __attribute__((noinline)) int search(int from) {
    volatile char shelf[3 << 20];
    shelf[0] = 1;
    shelf[sizeof shelf - 1] = 2;
    return shelf[0] + shelf[sizeof shelf - 1] + from;
}

// The rest of the module works without it.
extern "C" int visit(int books) {
    if (books > 3) return search(books);
    return books;
}
