// Omitted and named declarators share a parameter list with longer forms.
typedef int Item;
struct Element { int field; };
int read(Item, int n, Item *p, int = 0);
int named(int Item, int n = 1) { return Item + n; }
int call(int (*fn)(int), int (value)) { return fn(value); }
template<class... Ts> void items(Ts... values);
int refs(Item &, const Item &n, Item &&, Item &&m, Item * = 0);
int member(int Element::*p, int (*)(int), int (&ref)[3]);
