struct A { void f(); };
struct B : A {
    using A::f;
    using A::f;
    void f();
};
