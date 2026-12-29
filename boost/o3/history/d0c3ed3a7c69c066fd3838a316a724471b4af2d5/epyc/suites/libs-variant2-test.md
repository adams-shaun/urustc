# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.104535 | 0.209236 | 0.259306 | 0.001682 | 0.000730 | 0.001791 |
| variant_size.test | RUN | 0.168250 | 0.493322 | 0.501697 | 0.001972 | 0.001752 | 0.001828 |
| variant_alternative.test | RUN | 0.221987 | 1.586773 | 0.918969 | 0.001784 | 0.001826 | 0.002428 |
| variant_holds_alternative.test | RUN | 0.160288 | 0.354252 | 0.543306 | 0.001612 | 0.001616 | 0.001623 |
| variant_holds_alternative_cx.test | COMPILE | 0.107936 | 0.211532 | 0.286240 | — | — | — |
| variant_get_by_index.test | RUN | 0.253077 | 1.738586 | 1.133362 | 0.001766 | 0.001854 | 0.001736 |
| variant_get_by_index_cx.test | COMPILE | 0.111245 | 0.216123 | 0.308806 | — | — | — |
| variant_get_by_type.test | RUN | 0.294111 | 1.882479 | 1.212142 | 0.001607 | 0.001591 | 0.001816 |
| variant_get_by_type_cx.test | COMPILE | 0.097674 | 0.197528 | 0.264543 | — | — | — |
| variant_default_construct.test | RUN | 0.329841 | 1.356686 | 0.998666 | 0.001949 | 0.001346 | 0.001796 |
| variant_default_construct_cx.test | COMPILE | 0.138941 | 0.216682 | 0.303988 | — | — | — |
| variant_copy_construct.test | RUN | 0.362095 | 2.377344 | 1.809951 | 0.001484 | 0.001742 | 0.001840 |
| variant_copy_construct_cx.test | COMPILE | 0.114295 | 0.234298 | 0.358259 | — | — | — |
| variant_move_construct.test | RUN | 0.333502 | 1.955237 | 1.589032 | 0.001641 | 0.001566 | 0.002004 |
| variant_move_construct_cx.test | COMPILE | 0.090863 | 0.197622 | 0.244413 | — | — | — |
| variant_value_construct.test | RUN | 0.183688 | 0.529477 | 0.661644 | 0.001491 | 0.001807 | 0.001914 |
| variant_value_construct_cx.test | COMPILE | 0.107726 | 0.226204 | 0.332773 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.196525 | 0.496434 | 0.693374 | 0.001787 | 0.001491 | 0.001417 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.108082 | 0.241998 | 0.321118 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.195592 | 0.513707 | 0.653077 | 0.001669 | 0.001745 | 0.001729 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.106293 | 0.229471 | 0.305910 | — | — | — |
| variant_copy_assign.test | RUN | 0.260239 | 1.544029 | 1.043683 | 0.001610 | 0.001490 | 0.001841 |
| variant_copy_assign_cx.test | COMPILE | 0.096232 | 0.195322 | 0.255602 | — | — | — |
| variant_move_assign.test | RUN | 0.245666 | 1.555465 | 1.048737 | 0.001686 | 0.001854 | 0.001624 |
| variant_move_assign_cx.test | COMPILE | 0.093251 | 0.200714 | 0.250474 | — | — | — |
| variant_value_assign.test | RUN | 0.189230 | 0.549447 | 0.732601 | 0.001571 | 0.001710 | 0.001593 |
| variant_value_assign_cx.test | COMPILE | 0.093416 | 0.192330 | 0.260005 | — | — | — |
| variant_emplace_index.test | RUN | 0.221454 | 0.632816 | 0.768625 | 0.001769 | 0.001477 | 0.001694 |
| variant_emplace_index_cx.test | COMPILE | 0.093733 | 0.193367 | 0.249003 | — | — | — |
| variant_emplace_type.test | RUN | 0.203526 | 0.551479 | 0.710066 | 0.001808 | 0.001545 | 0.001597 |
| variant_emplace_type_cx.test | COMPILE | 0.095292 | 0.203334 | 0.247414 | — | — | — |
| variant_swap.test | RUN | 0.214324 | 0.675892 | 0.749038 | 0.001466 | 0.001420 | 0.001749 |
| variant_eq_ne.test | RUN | 0.178872 | 0.397405 | 0.518633 | 0.001794 | 0.001632 | 0.001624 |
| variant_eq_ne_cx.test | COMPILE | 0.104448 | 0.189624 | 0.256364 | — | — | — |
| variant_lt_gt.test | RUN | 0.193950 | 0.473913 | 0.569598 | 0.002446 | 0.001615 | 0.001500 |
| variant_lt_gt_cx.test | COMPILE | 0.101420 | 0.188183 | 0.231803 | — | — | — |
| variant_destroy.test | RUN | 0.182777 | 0.462112 | 0.567609 | 0.001804 | 0.001712 | 0.001766 |
| variant_visit.test | RUN | 1.037451 | 3.459745 | 10.049324 | 0.001676 | 0.001706 | 0.001733 |
| variant_convert_construct.test | RUN | 0.229417 | 0.598080 | 0.796880 | 0.002446 | 0.001730 | 0.001782 |
| variant_subset.test | RUN | 0.246836 | 0.650849 | 0.853195 | 0.001816 | 0.001674 | 0.001758 |
| variant_valueless.test | RUN | 0.191389 | 0.404434 | 0.585737 | 0.001440 | 0.001733 | 0.001678 |
| variant_copy_construct_throw.test | RUN | 0.132706 | 0.311135 | 0.410402 | 0.001877 | 0.001726 | 0.001731 |
| variant_move_construct_throw.test | RUN | 0.137396 | 0.293512 | 0.384826 | 0.001726 | 0.001688 | 0.001760 |
| variant_convert_construct_throw.test | RUN | 0.144929 | 0.338422 | 0.435307 | 0.001423 | 0.001700 | 0.001866 |
| variant_copy_assign_throw.test | RUN | 0.139305 | 0.296201 | 0.395751 | 0.001780 | 0.001623 | 0.001752 |
| variant_move_assign_throw.test | RUN | 0.138819 | 0.302870 | 0.392821 | 0.001863 | 0.001703 | 0.001994 |
| variant_get_by_index_nx.test | RUN | 0.281269 | 1.398731 | 1.080101 | 0.001883 | 0.001532 | 0.001811 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.108463 | 0.228360 | 0.287988 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.299504 | 1.576868 | 1.134992 | 0.001657 | 0.001502 | 0.001792 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.096797 | 0.195387 | 0.254693 | — | — | — |
| variant_subset_nx.test | RUN | 0.242518 | 0.603775 | 0.894974 | 0.001828 | 0.001566 | 0.001745 |
| variant_hash.test | RUN | 0.225450 | 0.703566 | 0.789119 | 0.001722 | 0.001728 | 0.001754 |
| variant_trivial.test | RUN | 1.306993 | 3.926470 | 6.256657 | 0.001973 | 0.001537 | 0.001834 |
| variant_special.test | RUN | 1.291248 | 4.116762 | 6.455326 | 0.001618 | 0.001740 | 0.001739 |
| variant_visit_derived.test | RUN | 0.158708 | 0.363097 | 0.602152 | 0.001951 | 0.001688 | 0.001834 |
| variant_many_types.test | RUN | 1.281454 | 5.531113 | 8.610343 | 0.001546 | 0.001572 | 0.001620 |
| variant_visit_r.test | RUN | 0.501525 | 1.659425 | 3.402077 | 0.001749 | 0.001498 | 0.001754 |
| variant_derived_construct.test | COMPILE | 0.103901 | 0.179168 | 0.260065 | — | — | — |
| variant_visit_by_index.test | RUN | 0.218529 | 0.442080 | 0.779026 | 0.001435 | 0.001590 | 0.001766 |
| variant_ostream_insert.test | RUN | 0.160990 | 0.379627 | 0.451594 | 0.001440 | 0.001426 | 0.001555 |
| is_output_streamable.test | RUN | 0.190684 | 0.783305 | 0.721947 | 0.001705 | 0.001514 | 0.001820 |
| variant_json_value_from.test | RUN | 0.294914 | 0.681514 | 0.896643 | 0.001605 | 0.001596 | 0.001866 |
| variant_json_value_to.test | RUN | 0.365716 | 0.884593 | 1.278475 | 0.001914 | 0.001610 | 0.001747 |
| variant_uses_double_storage.test | COMPILE | 0.102114 | 0.191906 | 0.301949 | — | — | — |
| variant_derived_construct2.test | RUN | 0.142117 | 0.326144 | 0.420319 | 0.001444 | 0.001606 | 0.001568 |
| variant_visit_cx.test | COMPILE | 0.095126 | 0.185855 | 0.275214 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.092963 | 0.194539 | 0.249766 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.088704 | 0.187128 | 0.238835 | — | — | — |
| variant_index_type_126.test | RUN | 0.872589 | 1.775310 | 3.747420 | 0.001620 | 0.001699 | 0.001775 |
| variant_index_type_127.test | RUN | 0.888546 | 1.792019 | 3.836745 | 0.001657 | 0.001591 | 0.001616 |
| variant_index_type_128.test | RUN | 0.896216 | 1.798568 | 3.804151 | 0.001540 | 0.001522 | 0.001297 |
| variant_index_type_129.test | RUN | 0.899866 | 1.814223 | 3.827436 | 0.001784 | 0.001582 | 0.001778 |
| variant_index_type_254.test | RUN | 3.122300 | 6.769801 | 11.868264 | 0.001700 | 0.001628 | 0.001798 |
| variant_index_type_255.test | RUN | 3.034284 | 6.805693 | 12.006892 | 0.001636 | 0.001580 | 0.001620 |
| variant_index_type_256.test | RUN | 3.143655 | 6.968948 | 12.077044 | 0.001392 | 0.001245 | 0.001419 |
| variant_index_type_257.test | RUN | 3.075730 | 6.947444 | 12.162799 | 0.001620 | 0.001239 | 0.001309 |
| variant_default_construct_cx_2.test | COMPILE | 0.091225 | 0.191930 | 0.236299 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.094463 | 0.179397 | 0.234839 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.092380 | 0.192657 | 0.243896 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.090106 | 0.177036 | 0.221860 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.088427 | 0.178389 | 0.240969 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.090013 | 0.171720 | 0.237722 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.066368 | 0.132111 | 0.236988 | — | — | — |
| variant_issue_55.test | RUN | 0.124300 | 0.298980 | 0.379053 | 0.001278 | 0.001121 | 0.001208 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.033× | 1.038×, 1.029× | 1.048× |
| clang | 1.027×† | 1.084×, 0.969× | 0.986× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000880s | 0.000951s | 0.000952s | byte equality observed |
| quick.test | 10 | 0.000842s | 0.000439s | 0.000913s | byte equality observed |
| variant_alternative.test | 10 | 0.000884s | 0.000927s | 0.000953s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000875s | 0.000939s | 0.000931s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000901s | 0.000976s | 0.000959s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000887s | 0.000943s | 0.000949s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000907s | 0.000938s | 0.000952s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000899s | 0.000943s | 0.000966s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000902s | 0.000946s | 0.000976s | byte equality observed |
| variant_default_construct.test | 10 | 0.000884s | 0.000939s | 0.000959s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000866s | 0.000916s | 0.000964s | byte equality observed |
| variant_destroy.test | 10 | 0.000877s | 0.000950s | 0.000952s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000873s | 0.000934s | 0.000941s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000868s | 0.000917s | 0.000939s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000865s | 0.000928s | 0.000940s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000905s | 0.001000s | 0.001012s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000868s | 0.000909s | 0.000946s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000912s | 0.000996s | 0.000974s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000875s | 0.000922s | 0.000941s | byte equality observed |
| variant_hash.test | 10 | 0.000868s | 0.000935s | 0.000944s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000885s | 0.000952s | 0.000958s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000914s | 0.000957s | 0.000928s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000910s | 0.000965s | 0.000927s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000884s | 0.000934s | 0.000925s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000860s | 0.000919s | 0.000944s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000880s | 0.000950s | 0.000951s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000905s | 0.000935s | 0.000972s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000882s | 0.000948s | 0.000961s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000894s | 0.000906s | 0.000980s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000880s | 0.000928s | 0.000984s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000893s | 0.000916s | 0.000965s | byte equality observed |
| variant_issue_55.test | 10 | 0.000884s | 0.000956s | 0.000980s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000927s | 0.000977s | 0.001002s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000923s | 0.000983s | 0.001008s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000906s | 0.000957s | 0.000973s | byte equality observed |
| variant_many_types.test | 10 | 0.000923s | 0.000972s | 0.001007s | byte equality observed |
| variant_move_assign.test | 10 | 0.000901s | 0.000976s | 0.000999s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000889s | 0.000958s | 0.000999s | byte equality observed |
| variant_move_construct.test | 10 | 0.000926s | 0.000949s | 0.000987s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000921s | 0.000970s | 0.001017s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000918s | 0.000987s | 0.000996s | byte equality observed |
| variant_size.test | 10 | 0.000898s | 0.000941s | 0.000969s | byte equality observed |
| variant_special.test | 10 | 0.001012s | 0.000996s | 0.001053s | byte equality observed |
| variant_subset.test | 10 | 0.000965s | 0.000955s | 0.001015s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000945s | 0.000943s | 0.000976s | byte equality observed |
| variant_swap.test | 10 | 0.000962s | 0.000951s | 0.000974s | byte equality observed |
| variant_trivial.test | 10 | 0.001020s | 0.000993s | 0.000999s | byte equality observed |
| variant_value_assign.test | 10 | 0.000962s | 0.000940s | 0.000975s | byte equality observed |
| variant_value_construct.test | 10 | 0.000951s | 0.000954s | 0.000987s | byte equality observed |
| variant_valueless.test | 10 | 0.000986s | 0.000960s | 0.000998s | byte equality observed |
| variant_visit.test | 10 | 0.000972s | 0.000956s | 0.001006s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000964s | 0.000922s | 0.000964s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000980s | 0.000921s | 0.000968s | byte equality observed |
| variant_visit_r.test | 10 | 0.000964s | 0.000930s | 0.001001s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
