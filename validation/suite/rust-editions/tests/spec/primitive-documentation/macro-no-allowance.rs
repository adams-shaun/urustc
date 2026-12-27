macro_rules! make{($m:meta)=>{#[$m]const _:()=();}}make!(rustc_doc_primitive="bool");
