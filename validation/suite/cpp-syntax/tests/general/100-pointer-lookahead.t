// A plain name must stop immediately. Keep looking for a member pointer.
namespace Api {
    struct Item { int x; int read(int); };
    template<class T> struct Cell { T value; };
}
int variable;
int Api::Item::*data = &Api::Item::x;
int (Api::Item::*method)(int) = &Api::Item::read;
int Api::Cell<int>::*member = &Api::Cell<int>::value;
