// A type can end at the delimiter or carry its own declarator.
template<class... Ts> struct List {};
typedef int I;
List<I, List<I>, I *, I (*)(I), I [3]> objects;
template<class... Ts> using More = List<I, Ts...>;
template<int N> struct Extent {};
Extent<I(3)> count;
typedef List<I> Single;
static_assert(sizeof(I) == sizeof(int), "size");
