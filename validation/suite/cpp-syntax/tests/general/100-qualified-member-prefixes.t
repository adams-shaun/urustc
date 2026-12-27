// Specifiers and qualifications can precede either a type or a special member.
namespace Api {
    typedef int Count;
    struct Meter {
        static inline Api::Count read();
        explicit Meter(Count);
        virtual ~Meter();
        explicit operator Api::Count() const;
    };
}
inline Api::Count Api::Meter::read() { return 1; }
inline Api::Meter::Meter(Api::Count) {}
inline Api::Meter::~Meter() {}
inline Api::Meter::operator Api::Count() const { return read(); }
