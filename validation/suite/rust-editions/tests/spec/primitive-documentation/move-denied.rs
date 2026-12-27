#![feature(rustc_attrs)]
#[rustc_doc_primitive="u64"]const _:()={struct Owned(u64);fn f()->u64{let v=Owned(7);let a=v;let b=v;a.0+b.0}};
