// Keep the current category and pack dependence of an unqualified name.
typedef int Item;
namespace Api { typedef long Item; }
template<class... Ts> struct List {};
template<class... Ts> struct Row {
    List<Ts...> data;
    Item first;
    Api::Item second;
};
int pick(Item n) {
    int Item = n;
    return Item < 1 ? 0 : Item;
}
