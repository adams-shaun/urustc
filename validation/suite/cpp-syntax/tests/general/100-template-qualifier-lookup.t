// Class-template uses, special members and a nested name that hides a template.
struct Item {};
template<class T> struct Holder {
    Holder();
    ~Holder();
    operator T() const;
    static Holder<T> copy(T);
};
template<class T> Holder<T>::Holder() {}
template<class T> Holder<T>::~Holder() {}
template<class T> Holder<T>::operator T() const { return T(); }
template<class T> Holder<T> Holder<T>::copy(T) { return Holder<T>(); }
template<class T, class U> struct Pair {};
inline Pair<Item, Item> make_pair();
Holder<Holder<Item>> outer;
namespace Local {
    struct Holder {};
    Holder value;
}
namespace Api {
    template<class T> struct Box { Box(); };
}
inline Api::Box<Item> read();
template<class T> Api::Box<T>::Box() {}
namespace Alias = Api;
Alias::Box<Item> boxed;
