# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.091555 | 0.212819 | 0.277609 | 0.001209 | 0.000494 | 0.001161 |
| variant_size.test | RUN | 0.164509 | 0.531420 | 0.550344 | 0.001151 | 0.001197 | 0.001244 |
| variant_alternative.test | RUN | 0.208469 | 1.728095 | 0.952319 | 0.001407 | 0.001227 | 0.001250 |
| variant_holds_alternative.test | RUN | 0.151493 | 0.390434 | 0.514605 | 0.001167 | 0.001232 | 0.001219 |
| variant_holds_alternative_cx.test | COMPILE | 0.096540 | 0.222218 | 0.293363 | — | — | — |
| variant_get_by_index.test | RUN | 0.247748 | 1.901544 | 1.167457 | 0.001401 | 0.001267 | 0.001235 |
| variant_get_by_index_cx.test | COMPILE | 0.101853 | 0.230586 | 0.307601 | — | — | — |
| variant_get_by_type.test | RUN | 0.254584 | 2.048763 | 1.252362 | 0.001297 | 0.001211 | 0.001211 |
| variant_get_by_type_cx.test | COMPILE | 0.091125 | 0.203762 | 0.262904 | — | — | — |
| variant_default_construct.test | RUN | 0.240751 | 1.496398 | 0.998125 | 0.001191 | 0.001394 | 0.001305 |
| variant_default_construct_cx.test | COMPILE | 0.099770 | 0.206034 | 0.308738 | — | — | — |
| variant_copy_construct.test | RUN | 0.374957 | 2.478921 | 1.824708 | 0.001197 | 0.001109 | 0.001254 |
| variant_copy_construct_cx.test | COMPILE | 0.112569 | 0.245202 | 0.376142 | — | — | — |
| variant_move_construct.test | RUN | 0.343135 | 2.146367 | 1.667828 | 0.001292 | 0.001306 | 0.001180 |
| variant_move_construct_cx.test | COMPILE | 0.088111 | 0.204808 | 0.267673 | — | — | — |
| variant_value_construct.test | RUN | 0.191835 | 0.531363 | 0.678710 | 0.001263 | 0.001243 | 0.001237 |
| variant_value_construct_cx.test | COMPILE | 0.100723 | 0.234488 | 0.330332 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.193161 | 0.529986 | 0.712721 | 0.001329 | 0.001167 | 0.001116 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.101717 | 0.230928 | 0.313861 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.191792 | 0.533586 | 0.675726 | 0.001315 | 0.001298 | 0.001212 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.100651 | 0.234672 | 0.315964 | — | — | — |
| variant_copy_assign.test | RUN | 0.252656 | 1.732430 | 1.102439 | 0.001191 | 0.001198 | 0.001108 |
| variant_copy_assign_cx.test | COMPILE | 0.087778 | 0.202066 | 0.251419 | — | — | — |
| variant_move_assign.test | RUN | 0.252190 | 1.709285 | 1.090888 | 0.001244 | 0.001200 | 0.001116 |
| variant_move_assign_cx.test | COMPILE | 0.085867 | 0.197665 | 0.256529 | — | — | — |
| variant_value_assign.test | RUN | 0.192577 | 0.585246 | 0.752378 | 0.001164 | 0.001306 | 0.001119 |
| variant_value_assign_cx.test | COMPILE | 0.084968 | 0.195041 | 0.259141 | — | — | — |
| variant_emplace_index.test | RUN | 0.206994 | 0.695591 | 0.834759 | 0.001345 | 0.001145 | 0.001143 |
| variant_emplace_index_cx.test | COMPILE | 0.089249 | 0.204585 | 0.257989 | — | — | — |
| variant_emplace_type.test | RUN | 0.198513 | 0.591054 | 0.745684 | 0.001280 | 0.001320 | 0.001153 |
| variant_emplace_type_cx.test | COMPILE | 0.088108 | 0.195823 | 0.265403 | — | — | — |
| variant_swap.test | RUN | 0.206178 | 0.732885 | 0.804541 | 0.001228 | 0.001215 | 0.001207 |
| variant_eq_ne.test | RUN | 0.163957 | 0.440332 | 0.557313 | 0.001202 | 0.001173 | 0.001092 |
| variant_eq_ne_cx.test | COMPILE | 0.091193 | 0.203833 | 0.261218 | — | — | — |
| variant_lt_gt.test | RUN | 0.188040 | 0.496987 | 0.593436 | 0.001270 | 0.001213 | 0.001180 |
| variant_lt_gt_cx.test | COMPILE | 0.089472 | 0.196636 | 0.249807 | — | — | — |
| variant_destroy.test | RUN | 0.173049 | 0.488487 | 0.620792 | 0.001278 | 0.001269 | 0.001116 |
| variant_visit.test | RUN | 1.011195 | 3.805169 | 10.612226 | 0.001338 | 0.001249 | 0.001130 |
| variant_convert_construct.test | RUN | 0.217540 | 0.654602 | 0.875582 | 0.001339 | 0.001204 | 0.001266 |
| variant_subset.test | RUN | 0.220997 | 0.717934 | 0.905764 | 0.001336 | 0.001220 | 0.001090 |
| variant_valueless.test | RUN | 0.166168 | 0.440376 | 0.605019 | 0.001364 | 0.001350 | 0.001172 |
| variant_copy_construct_throw.test | RUN | 0.125002 | 0.332099 | 0.422965 | 0.001194 | 0.001202 | 0.001114 |
| variant_move_construct_throw.test | RUN | 0.129653 | 0.335697 | 0.419257 | 0.001238 | 0.001252 | 0.001180 |
| variant_convert_construct_throw.test | RUN | 0.134024 | 0.352676 | 0.447541 | 0.001330 | 0.001427 | 0.001144 |
| variant_copy_assign_throw.test | RUN | 0.127481 | 0.314775 | 0.419973 | 0.001236 | 0.001287 | 0.001075 |
| variant_move_assign_throw.test | RUN | 0.126195 | 0.311789 | 0.419786 | 0.001266 | 0.001270 | 0.001127 |
| variant_get_by_index_nx.test | RUN | 0.285746 | 1.608055 | 1.124878 | 0.001204 | 0.001349 | 0.001258 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.101599 | 0.225038 | 0.302532 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.293810 | 1.802207 | 1.207324 | 0.001312 | 0.001216 | 0.001259 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.088130 | 0.202720 | 0.245833 | — | — | — |
| variant_subset_nx.test | RUN | 0.231577 | 0.681047 | 0.922588 | 0.001293 | 0.001126 | 0.001139 |
| variant_hash.test | RUN | 0.226673 | 0.782847 | 0.832671 | 0.001314 | 0.001235 | 0.001357 |
| variant_trivial.test | RUN | 1.359345 | 4.602258 | 6.164476 | 0.001242 | 0.001274 | 0.001176 |
| variant_special.test | RUN | 1.330567 | 4.857293 | 6.642904 | 0.001348 | 0.001420 | 0.001173 |
| variant_visit_derived.test | RUN | 0.162479 | 0.423070 | 0.621418 | 0.001340 | 0.001180 | 0.001261 |
| variant_many_types.test | RUN | 1.300685 | 6.094032 | 8.635669 | 0.001152 | 0.001263 | 0.001372 |
| variant_visit_r.test | RUN | 0.562801 | 1.852915 | 3.465351 | 0.001393 | 0.001151 | 0.001218 |
| variant_derived_construct.test | COMPILE | 0.093431 | 0.208410 | 0.263146 | — | — | — |
| variant_visit_by_index.test | RUN | 0.214697 | 0.540121 | 0.816425 | 0.001411 | 0.001177 | 0.001149 |
| variant_ostream_insert.test | RUN | 0.153947 | 0.443307 | 0.549532 | 0.001162 | 0.001168 | 0.001186 |
| is_output_streamable.test | RUN | 0.186963 | 0.929352 | 0.740123 | 0.001200 | 0.001353 | 0.001171 |
| variant_json_value_from.test | RUN | 0.285617 | 0.729952 | 0.930631 | 0.001434 | 0.001195 | 0.001214 |
| variant_json_value_to.test | RUN | 0.364201 | 1.010700 | 1.278103 | 0.001398 | 0.001225 | 0.001397 |
| variant_uses_double_storage.test | COMPILE | 0.095988 | 0.211155 | 0.304992 | — | — | — |
| variant_derived_construct2.test | RUN | 0.133829 | 0.352666 | 0.463608 | 0.001177 | 0.001186 | 0.001112 |
| variant_visit_cx.test | COMPILE | 0.088267 | 0.204649 | 0.242302 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.086367 | 0.199577 | 0.254825 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.087367 | 0.199379 | 0.252291 | — | — | — |
| variant_index_type_126.test | RUN | 0.815039 | 1.949137 | 3.780339 | 0.001307 | 0.001308 | 0.001171 |
| variant_index_type_127.test | RUN | 0.823960 | 1.945820 | 3.830914 | 0.001172 | 0.001198 | 0.001240 |
| variant_index_type_128.test | RUN | 0.837854 | 1.949593 | 3.933750 | 0.001228 | 0.001210 | 0.001093 |
| variant_index_type_129.test | RUN | 0.845194 | 1.972588 | 3.868601 | 0.001228 | 0.001136 | 0.001223 |
| variant_index_type_254.test | RUN | 3.004795 | 7.687153 | 12.402054 | 0.001085 | 0.001252 | 0.001338 |
| variant_index_type_255.test | RUN | 3.041774 | 7.910358 | 12.570663 | 0.001390 | 0.001294 | 0.001080 |
| variant_index_type_256.test | RUN | 3.072671 | 7.988555 | 12.649499 | 0.001149 | 0.001200 | 0.001120 |
| variant_index_type_257.test | RUN | 3.105159 | 7.822372 | 12.726462 | 0.001399 | 0.001115 | 0.001062 |
| variant_default_construct_cx_2.test | COMPILE | 0.092445 | 0.191762 | 0.239111 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.088966 | 0.195925 | 0.258311 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.089007 | 0.197988 | 0.243529 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.089096 | 0.199991 | 0.257802 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.087509 | 0.198432 | 0.254842 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.088098 | 0.184919 | 0.253197 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.086339 | 0.197243 | 0.228213 | — | — | — |
| variant_issue_55.test | RUN | 0.132383 | 0.385969 | 0.407759 | 0.000906 | 0.000833 | 0.000874 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.002×, 1.000× | 1.003× |
| clang | 1.007× | 1.009×, 1.004× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000782s | 0.000824s | 0.000810s | byte equality observed |
| quick.test | 10 | 0.000761s | 0.000374s | 0.000780s | byte equality observed |
| variant_alternative.test | 10 | 0.000784s | 0.000847s | 0.000786s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000799s | 0.000854s | 0.000807s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000812s | 0.000859s | 0.000830s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000832s | 0.000839s | 0.000794s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000813s | 0.000853s | 0.000824s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000825s | 0.000847s | 0.000794s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000822s | 0.000812s | 0.000836s | byte equality observed |
| variant_default_construct.test | 10 | 0.000798s | 0.000819s | 0.000822s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000794s | 0.000795s | 0.000842s | byte equality observed |
| variant_destroy.test | 10 | 0.000811s | 0.000821s | 0.000833s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000818s | 0.000810s | 0.000817s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000812s | 0.000811s | 0.000831s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000806s | 0.000782s | 0.000823s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000853s | 0.000878s | 0.000827s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000790s | 0.000808s | 0.000801s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000836s | 0.000843s | 0.000828s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000814s | 0.000807s | 0.000818s | byte equality observed |
| variant_hash.test | 10 | 0.000813s | 0.000794s | 0.000804s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000818s | 0.000810s | 0.000814s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000806s | 0.000816s | 0.000833s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000810s | 0.000819s | 0.000823s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000804s | 0.000805s | 0.000800s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000789s | 0.000820s | 0.000828s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000808s | 0.000814s | 0.000812s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000805s | 0.000820s | 0.000811s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000787s | 0.000836s | 0.000843s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000790s | 0.000843s | 0.000802s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000811s | 0.000845s | 0.000823s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000829s | 0.000796s | 0.000841s | byte equality observed |
| variant_issue_55.test | 10 | 0.000825s | 0.000822s | 0.000835s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000831s | 0.000812s | 0.000838s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000848s | 0.000817s | 0.000828s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000782s | 0.000789s | 0.000799s | byte equality observed |
| variant_many_types.test | 10 | 0.000806s | 0.000818s | 0.000820s | byte equality observed |
| variant_move_assign.test | 10 | 0.000820s | 0.000835s | 0.000797s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000836s | 0.000831s | 0.000807s | byte equality observed |
| variant_move_construct.test | 10 | 0.000823s | 0.000811s | 0.000806s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000823s | 0.000847s | 0.000828s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000823s | 0.000832s | 0.000867s | byte equality observed |
| variant_size.test | 10 | 0.000789s | 0.000807s | 0.000823s | byte equality observed |
| variant_special.test | 10 | 0.000858s | 0.000855s | 0.000832s | byte equality observed |
| variant_subset.test | 10 | 0.000824s | 0.000860s | 0.000799s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000794s | 0.000806s | 0.000816s | byte equality observed |
| variant_swap.test | 10 | 0.000816s | 0.000804s | 0.000838s | byte equality observed |
| variant_trivial.test | 10 | 0.000847s | 0.000828s | 0.000836s | byte equality observed |
| variant_value_assign.test | 10 | 0.000812s | 0.000791s | 0.000854s | byte equality observed |
| variant_value_construct.test | 10 | 0.000798s | 0.000817s | 0.000808s | byte equality observed |
| variant_valueless.test | 10 | 0.000834s | 0.000862s | 0.000840s | byte equality observed |
| variant_visit.test | 10 | 0.000824s | 0.000824s | 0.000806s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000796s | 0.000776s | 0.000798s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000807s | 0.000811s | 0.000852s | byte equality observed |
| variant_visit_r.test | 10 | 0.000809s | 0.000808s | 0.000816s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
