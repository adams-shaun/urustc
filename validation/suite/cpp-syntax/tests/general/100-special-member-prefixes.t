// Ordinary fields share their first token with special member names.
typedef int Count;
struct Meter {
    Count value;
    explicit Meter(Count);
    ~Meter();
    operator int() const;
};
Meter::Meter(Count n) : value(n) {}
Meter::~Meter() {}
Meter::operator int() const { return value; }
template<class T> struct Box { Box(); T item; };
template<class T> Box<T>::Box() {}
