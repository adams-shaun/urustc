// [namespace.udecl] excludes the inherited function hidden by the later member.
struct A { void f(); };
struct B : A {};
struct C : B {
    using A::f;
    using B::f;
    void f();
};
