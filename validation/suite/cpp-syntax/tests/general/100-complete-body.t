// The class and namespace each own their Index and its following use.
namespace API { typedef long Index; int read(const char *, int); }
struct Item {
public:
    typedef short Index;
    int key;
private:
    char tag;
};
Item::Index a;
API::Index b;
