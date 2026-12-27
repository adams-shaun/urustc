#![feature(allow_internal_unstable)]
#[allow_internal_unstable(rustc_attrs)]macro_rules! make{($m:meta)=>{#[$m]const _:()=();}}make!(rustc_doc_primitive="bool");
