# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.095809 | 0.230097 | 0.284166 | 0.001168 | 0.000688 | 0.001218 |
| variant_size.test | RUN | 0.165644 | 0.546207 | 0.535337 | 0.001287 | 0.001484 | 0.001206 |
| variant_alternative.test | RUN | 0.211908 | 1.791444 | 0.948193 | 0.001420 | 0.001612 | 0.001032 |
| variant_holds_alternative.test | RUN | 0.155519 | 0.406206 | 0.526842 | 0.001236 | 0.001373 | 0.001082 |
| variant_holds_alternative_cx.test | COMPILE | 0.101874 | 0.234510 | 0.303260 | — | — | — |
| variant_get_by_index.test | RUN | 0.250524 | 1.944660 | 1.147564 | 0.001335 | 0.001608 | 0.001163 |
| variant_get_by_index_cx.test | COMPILE | 0.103765 | 0.240286 | 0.304773 | — | — | — |
| variant_get_by_type.test | RUN | 0.262637 | 2.111207 | 1.224118 | 0.001324 | 0.001343 | 0.001261 |
| variant_get_by_type_cx.test | COMPILE | 0.092897 | 0.215019 | 0.252444 | — | — | — |
| variant_default_construct.test | RUN | 0.249301 | 1.549561 | 1.007124 | 0.001148 | 0.001332 | 0.001106 |
| variant_default_construct_cx.test | COMPILE | 0.099796 | 0.227298 | 0.281616 | — | — | — |
| variant_copy_construct.test | RUN | 0.373804 | 2.560278 | 1.783308 | 0.001342 | 0.001266 | 0.001160 |
| variant_copy_construct_cx.test | COMPILE | 0.116431 | 0.262087 | 0.358507 | — | — | — |
| variant_move_construct.test | RUN | 0.350634 | 2.220261 | 1.619797 | 0.001270 | 0.001333 | 0.001032 |
| variant_move_construct_cx.test | COMPILE | 0.090260 | 0.211894 | 0.263431 | — | — | — |
| variant_value_construct.test | RUN | 0.198568 | 0.547302 | 0.679244 | 0.001222 | 0.001542 | 0.001068 |
| variant_value_construct_cx.test | COMPILE | 0.103298 | 0.250014 | 0.299238 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.197588 | 0.564559 | 0.671556 | 0.001366 | 0.001278 | 0.001136 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.106846 | 0.244411 | 0.297537 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.195784 | 0.552034 | 0.661976 | 0.001182 | 0.001412 | 0.001099 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.105082 | 0.246073 | 0.305048 | — | — | — |
| variant_copy_assign.test | RUN | 0.260071 | 1.775319 | 1.071456 | 0.001400 | 0.001339 | 0.001056 |
| variant_copy_assign_cx.test | COMPILE | 0.092418 | 0.211825 | 0.245144 | — | — | — |
| variant_move_assign.test | RUN | 0.261449 | 1.800271 | 1.061189 | 0.001371 | 0.001686 | 0.000998 |
| variant_move_assign_cx.test | COMPILE | 0.091490 | 0.212560 | 0.255737 | — | — | — |
| variant_value_assign.test | RUN | 0.200972 | 0.613768 | 0.732097 | 0.001265 | 0.001567 | 0.001043 |
| variant_value_assign_cx.test | COMPILE | 0.092053 | 0.210544 | 0.257529 | — | — | — |
| variant_emplace_index.test | RUN | 0.225079 | 0.734685 | 0.813236 | 0.001455 | 0.001280 | 0.001085 |
| variant_emplace_index_cx.test | COMPILE | 0.093405 | 0.207157 | 0.252579 | — | — | — |
| variant_emplace_type.test | RUN | 0.208261 | 0.622982 | 0.719981 | 0.001297 | 0.001548 | 0.001066 |
| variant_emplace_type_cx.test | COMPILE | 0.092586 | 0.214028 | 0.248638 | — | — | — |
| variant_swap.test | RUN | 0.211297 | 0.766613 | 0.780381 | 0.001249 | 0.001412 | 0.001081 |
| variant_eq_ne.test | RUN | 0.168148 | 0.462550 | 0.550052 | 0.001316 | 0.001471 | 0.001152 |
| variant_eq_ne_cx.test | COMPILE | 0.094494 | 0.208053 | 0.261362 | — | — | — |
| variant_lt_gt.test | RUN | 0.193838 | 0.520907 | 0.576014 | 0.001385 | 0.001594 | 0.001213 |
| variant_lt_gt_cx.test | COMPILE | 0.092269 | 0.214120 | 0.242038 | — | — | — |
| variant_destroy.test | RUN | 0.176901 | 0.532348 | 0.594740 | 0.001326 | 0.001516 | 0.001121 |
| variant_visit.test | RUN | 1.077503 | 4.116070 | 10.408884 | 0.001199 | 0.001298 | 0.001147 |
| variant_convert_construct.test | RUN | 0.225711 | 0.697388 | 0.850045 | 0.001313 | 0.001458 | 0.001197 |
| variant_subset.test | RUN | 0.222124 | 0.749092 | 0.884086 | 0.001461 | 0.001366 | 0.001164 |
| variant_valueless.test | RUN | 0.171760 | 0.491527 | 0.594006 | 0.001226 | 0.001463 | 0.001075 |
| variant_copy_construct_throw.test | RUN | 0.133992 | 0.353075 | 0.409131 | 0.001307 | 0.001496 | 0.001057 |
| variant_move_construct_throw.test | RUN | 0.133757 | 0.355316 | 0.410143 | 0.001516 | 0.001368 | 0.001107 |
| variant_convert_construct_throw.test | RUN | 0.140567 | 0.384663 | 0.434826 | 0.001414 | 0.001438 | 0.001065 |
| variant_copy_assign_throw.test | RUN | 0.133526 | 0.339821 | 0.409924 | 0.001376 | 0.001593 | 0.001106 |
| variant_move_assign_throw.test | RUN | 0.137103 | 0.336430 | 0.409668 | 0.001231 | 0.001609 | 0.001227 |
| variant_get_by_index_nx.test | RUN | 0.290032 | 1.671379 | 1.102988 | 0.001360 | 0.001364 | 0.001132 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.100372 | 0.244790 | 0.293088 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.299915 | 1.843402 | 1.179303 | 0.001340 | 0.001374 | 0.001116 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.092543 | 0.209119 | 0.253553 | — | — | — |
| variant_subset_nx.test | RUN | 0.236059 | 0.725678 | 0.902119 | 0.001346 | 0.001348 | 0.001171 |
| variant_hash.test | RUN | 0.235462 | 0.833502 | 0.806440 | 0.001332 | 0.001598 | 0.001245 |
| variant_trivial.test | RUN | 1.399968 | 4.775350 | 5.999188 | 0.001432 | 0.001677 | 0.001097 |
| variant_special.test | RUN | 1.368796 | 5.228808 | 6.431492 | 0.001573 | 0.001671 | 0.001135 |
| variant_visit_derived.test | RUN | 0.156734 | 0.431104 | 0.612394 | 0.001422 | 0.001578 | 0.001090 |
| variant_many_types.test | RUN | 1.348059 | 6.365919 | 8.680470 | 0.001004 | 0.001290 | 0.001158 |
| variant_visit_r.test | RUN | 0.556606 | 2.077938 | 3.417364 | 0.001340 | 0.001557 | 0.001065 |
| variant_derived_construct.test | COMPILE | 0.096346 | 0.224285 | 0.266706 | — | — | — |
| variant_visit_by_index.test | RUN | 0.237737 | 0.560888 | 0.792672 | 0.001215 | 0.001459 | 0.000971 |
| variant_ostream_insert.test | RUN | 0.155201 | 0.466814 | 0.496066 | 0.001255 | 0.001577 | 0.001198 |
| is_output_streamable.test | RUN | 0.193126 | 0.940071 | 0.767469 | 0.001226 | 0.001430 | 0.001111 |
| variant_json_value_from.test | RUN | 0.290226 | 0.776118 | 0.944703 | 0.001361 | 0.001496 | 0.001245 |
| variant_json_value_to.test | RUN | 0.368611 | 1.053482 | 1.263023 | 0.001331 | 0.001336 | 0.001107 |
| variant_uses_double_storage.test | COMPILE | 0.099440 | 0.222319 | 0.293027 | — | — | — |
| variant_derived_construct2.test | RUN | 0.139824 | 0.373132 | 0.450795 | 0.001153 | 0.001469 | 0.001082 |
| variant_visit_cx.test | COMPILE | 0.092544 | 0.210305 | 0.235088 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.091944 | 0.208327 | 0.254623 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.089526 | 0.207185 | 0.252333 | — | — | — |
| variant_index_type_126.test | RUN | 0.848883 | 2.016572 | 3.733681 | 0.001314 | 0.001450 | 0.001210 |
| variant_index_type_127.test | RUN | 0.864108 | 2.024185 | 3.769212 | 0.001483 | 0.001568 | 0.001136 |
| variant_index_type_128.test | RUN | 0.875890 | 2.105430 | 3.828417 | 0.001279 | 0.001306 | 0.001017 |
| variant_index_type_129.test | RUN | 0.866517 | 2.071988 | 3.833114 | 0.001268 | 0.001248 | 0.001054 |
| variant_index_type_254.test | RUN | 3.105316 | 8.137149 | 12.041531 | 0.001294 | 0.001319 | 0.001180 |
| variant_index_type_255.test | RUN | 3.125669 | 8.058955 | 12.358131 | 0.001236 | 0.001246 | 0.001071 |
| variant_index_type_256.test | RUN | 3.151455 | 8.395227 | 12.198002 | 0.001206 | 0.001528 | 0.001352 |
| variant_index_type_257.test | RUN | 3.191064 | 8.445345 | 12.642095 | 0.001162 | 0.001240 | 0.001136 |
| variant_default_construct_cx_2.test | COMPILE | 0.090167 | 0.206837 | 0.288385 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.091643 | 0.204917 | 0.246161 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.090123 | 0.204029 | 0.251982 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.092019 | 0.203284 | 0.246092 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.090438 | 0.208646 | 0.250278 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.088571 | 0.177721 | 0.239203 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.086914 | 0.182874 | 0.177710 | — | — | — |
| variant_issue_55.test | RUN | 0.135947 | 0.381989 | 0.407486 | 0.001006 | 0.001064 | 0.000809 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.982× | 0.982×, 0.983× | 1.010× |
| clang | 1.002× | 1.005×, 0.999× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000783s | 0.000793s | 0.000778s | byte equality observed |
| quick.test | 10 | 0.000773s | 0.000367s | 0.000743s | byte equality observed |
| variant_alternative.test | 10 | 0.000768s | 0.000798s | 0.000784s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000804s | 0.000784s | 0.000797s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000809s | 0.000804s | 0.000814s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000776s | 0.000790s | 0.000810s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000822s | 0.000807s | 0.000830s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000820s | 0.000784s | 0.000841s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000830s | 0.000816s | 0.000815s | byte equality observed |
| variant_default_construct.test | 10 | 0.000806s | 0.000766s | 0.000814s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000792s | 0.000780s | 0.000764s | byte equality observed |
| variant_destroy.test | 10 | 0.000813s | 0.000772s | 0.000791s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000802s | 0.000776s | 0.000797s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000803s | 0.000816s | 0.000765s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000769s | 0.000767s | 0.000820s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000808s | 0.000830s | 0.000845s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000787s | 0.000767s | 0.000790s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000803s | 0.000805s | 0.000797s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000819s | 0.000794s | 0.000799s | byte equality observed |
| variant_hash.test | 10 | 0.000801s | 0.000821s | 0.000780s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000788s | 0.000800s | 0.000792s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000823s | 0.000788s | 0.000815s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000814s | 0.000803s | 0.000816s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000792s | 0.000775s | 0.000775s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000827s | 0.000790s | 0.000783s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000772s | 0.000789s | 0.000808s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000784s | 0.000814s | 0.000796s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000789s | 0.000811s | 0.000799s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000791s | 0.000787s | 0.000777s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000777s | 0.000771s | 0.000766s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000790s | 0.000780s | 0.000773s | byte equality observed |
| variant_issue_55.test | 10 | 0.000794s | 0.000806s | 0.000800s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000839s | 0.000817s | 0.000814s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000830s | 0.000801s | 0.000822s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000775s | 0.000776s | 0.000788s | byte equality observed |
| variant_many_types.test | 10 | 0.000810s | 0.000817s | 0.000809s | byte equality observed |
| variant_move_assign.test | 10 | 0.000777s | 0.000826s | 0.000765s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000806s | 0.000804s | 0.000816s | byte equality observed |
| variant_move_construct.test | 10 | 0.000802s | 0.000803s | 0.000792s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000811s | 0.000796s | 0.000836s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000802s | 0.000830s | 0.000838s | byte equality observed |
| variant_size.test | 10 | 0.000787s | 0.000819s | 0.000794s | byte equality observed |
| variant_special.test | 10 | 0.000868s | 0.000831s | 0.000826s | byte equality observed |
| variant_subset.test | 10 | 0.000839s | 0.000817s | 0.000818s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000806s | 0.000776s | 0.000790s | byte equality observed |
| variant_swap.test | 10 | 0.000808s | 0.000795s | 0.000798s | byte equality observed |
| variant_trivial.test | 10 | 0.000801s | 0.000809s | 0.000808s | byte equality observed |
| variant_value_assign.test | 10 | 0.000774s | 0.000785s | 0.000784s | byte equality observed |
| variant_value_construct.test | 10 | 0.000776s | 0.000801s | 0.000801s | byte equality observed |
| variant_valueless.test | 10 | 0.000795s | 0.000827s | 0.000828s | byte equality observed |
| variant_visit.test | 10 | 0.000802s | 0.000808s | 0.000769s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000771s | 0.000763s | 0.000763s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000785s | 0.000783s | 0.000798s | byte equality observed |
| variant_visit_r.test | 10 | 0.000773s | 0.000756s | 0.000779s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
