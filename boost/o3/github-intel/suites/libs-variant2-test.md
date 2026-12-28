# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.090026 | 0.219394 | 0.275046 | 0.001149 | 0.000666 | 0.001195 |
| variant_size.test | RUN | 0.158407 | 0.529734 | 0.532722 | 0.001195 | 0.001327 | 0.001321 |
| variant_alternative.test | RUN | 0.204980 | 1.763892 | 0.947619 | 0.001254 | 0.001416 | 0.001290 |
| variant_holds_alternative.test | RUN | 0.149957 | 0.397339 | 0.520143 | 0.001251 | 0.001419 | 0.001270 |
| variant_holds_alternative_cx.test | COMPILE | 0.095497 | 0.226922 | 0.293335 | — | — | — |
| variant_get_by_index.test | RUN | 0.242380 | 1.927352 | 1.162797 | 0.001305 | 0.001402 | 0.001342 |
| variant_get_by_index_cx.test | COMPILE | 0.096091 | 0.237376 | 0.310305 | — | — | — |
| variant_get_by_type.test | RUN | 0.255850 | 2.068283 | 1.248691 | 0.001289 | 0.001350 | 0.001214 |
| variant_get_by_type_cx.test | COMPILE | 0.085110 | 0.205057 | 0.265207 | — | — | — |
| variant_default_construct.test | RUN | 0.232517 | 1.513361 | 0.992573 | 0.001163 | 0.001270 | 0.001309 |
| variant_default_construct_cx.test | COMPILE | 0.093606 | 0.225854 | 0.309240 | — | — | — |
| variant_copy_construct.test | RUN | 0.366551 | 2.527092 | 1.867340 | 0.001159 | 0.001270 | 0.001398 |
| variant_copy_construct_cx.test | COMPILE | 0.104684 | 0.253494 | 0.352309 | — | — | — |
| variant_move_construct.test | RUN | 0.333737 | 2.158637 | 1.637505 | 0.001157 | 0.001154 | 0.001250 |
| variant_move_construct_cx.test | COMPILE | 0.085058 | 0.203596 | 0.259963 | — | — | — |
| variant_value_construct.test | RUN | 0.184563 | 0.534097 | 0.675170 | 0.001176 | 0.001276 | 0.001460 |
| variant_value_construct_cx.test | COMPILE | 0.094655 | 0.237948 | 0.320554 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.187868 | 0.538037 | 0.698494 | 0.001302 | 0.001247 | 0.001253 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.093608 | 0.235517 | 0.317915 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.179319 | 0.538026 | 0.686705 | 0.001195 | 0.001333 | 0.001223 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.097817 | 0.231512 | 0.316075 | — | — | — |
| variant_copy_assign.test | RUN | 0.247195 | 1.738800 | 1.105508 | 0.001178 | 0.001364 | 0.001282 |
| variant_copy_assign_cx.test | COMPILE | 0.082658 | 0.204875 | 0.252523 | — | — | — |
| variant_move_assign.test | RUN | 0.247060 | 1.720268 | 1.099098 | 0.001292 | 0.001416 | 0.001406 |
| variant_move_assign_cx.test | COMPILE | 0.085488 | 0.204705 | 0.251332 | — | — | — |
| variant_value_assign.test | RUN | 0.183327 | 0.601153 | 0.748647 | 0.001184 | 0.001298 | 0.001013 |
| variant_value_assign_cx.test | COMPILE | 0.085725 | 0.208373 | 0.257640 | — | — | — |
| variant_emplace_index.test | RUN | 0.213344 | 0.699918 | 0.814479 | 0.001199 | 0.001240 | 0.001261 |
| variant_emplace_index_cx.test | COMPILE | 0.087890 | 0.207942 | 0.262233 | — | — | — |
| variant_emplace_type.test | RUN | 0.191913 | 0.598380 | 0.745098 | 0.001341 | 0.001250 | 0.001251 |
| variant_emplace_type_cx.test | COMPILE | 0.083679 | 0.206335 | 0.261698 | — | — | — |
| variant_swap.test | RUN | 0.202684 | 0.745152 | 0.782626 | 0.001389 | 0.001292 | 0.001093 |
| variant_eq_ne.test | RUN | 0.156188 | 0.440413 | 0.569039 | 0.001430 | 0.001308 | 0.001172 |
| variant_eq_ne_cx.test | COMPILE | 0.089737 | 0.207476 | 0.256413 | — | — | — |
| variant_lt_gt.test | RUN | 0.182434 | 0.515525 | 0.591156 | 0.001356 | 0.001270 | 0.001151 |
| variant_lt_gt_cx.test | COMPILE | 0.086622 | 0.202500 | 0.256427 | — | — | — |
| variant_destroy.test | RUN | 0.171651 | 0.504689 | 0.619154 | 0.001294 | 0.001250 | 0.001078 |
| variant_visit.test | RUN | 1.026335 | 3.943511 | 10.601670 | 0.001217 | 0.001265 | 0.001300 |
| variant_convert_construct.test | RUN | 0.216543 | 0.686376 | 0.855266 | 0.001363 | 0.001385 | 0.001212 |
| variant_subset.test | RUN | 0.221245 | 0.706700 | 0.929390 | 0.001497 | 0.001220 | 0.001125 |
| variant_valueless.test | RUN | 0.165178 | 0.464560 | 0.599712 | 0.001158 | 0.001265 | 0.001262 |
| variant_copy_construct_throw.test | RUN | 0.127642 | 0.353193 | 0.428983 | 0.001147 | 0.001292 | 0.001302 |
| variant_move_construct_throw.test | RUN | 0.123332 | 0.347575 | 0.423597 | 0.001300 | 0.001328 | 0.001265 |
| variant_convert_construct_throw.test | RUN | 0.129853 | 0.375590 | 0.455980 | 0.001187 | 0.001223 | 0.001201 |
| variant_copy_assign_throw.test | RUN | 0.128016 | 0.328886 | 0.413368 | 0.001129 | 0.001297 | 0.001171 |
| variant_move_assign_throw.test | RUN | 0.127067 | 0.327092 | 0.419914 | 0.001120 | 0.001387 | 0.001330 |
| variant_get_by_index_nx.test | RUN | 0.280627 | 1.617851 | 1.104437 | 0.001260 | 0.001185 | 0.001254 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.098255 | 0.247482 | 0.310025 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.293080 | 1.827286 | 1.191101 | 0.001292 | 0.001299 | 0.001321 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.085653 | 0.209181 | 0.258993 | — | — | — |
| variant_subset_nx.test | RUN | 0.230153 | 0.691766 | 0.900368 | 0.001155 | 0.001243 | 0.001178 |
| variant_hash.test | RUN | 0.225517 | 0.803640 | 0.833846 | 0.001284 | 0.001303 | 0.001174 |
| variant_trivial.test | RUN | 1.336841 | 4.727342 | 6.241733 | 0.001253 | 0.001325 | 0.001268 |
| variant_special.test | RUN | 1.295777 | 4.953369 | 6.585301 | 0.001221 | 0.001500 | 0.001255 |
| variant_visit_derived.test | RUN | 0.150641 | 0.434535 | 0.617154 | 0.001341 | 0.001272 | 0.001131 |
| variant_many_types.test | RUN | 1.321452 | 6.124979 | 8.752865 | 0.001174 | 0.001186 | 0.001167 |
| variant_visit_r.test | RUN | 0.549950 | 1.933299 | 3.585484 | 0.001664 | 0.001225 | 0.001284 |
| variant_derived_construct.test | COMPILE | 0.087563 | 0.213072 | 0.279425 | — | — | — |
| variant_visit_by_index.test | RUN | 0.218849 | 0.558847 | 0.741617 | 0.001138 | 0.001249 | 0.001125 |
| variant_ostream_insert.test | RUN | 0.148719 | 0.451530 | 0.540169 | 0.001335 | 0.001274 | 0.001301 |
| is_output_streamable.test | RUN | 0.178975 | 0.933960 | 0.740142 | 0.001188 | 0.001413 | 0.001224 |
| variant_json_value_from.test | RUN | 0.284541 | 0.746941 | 1.001515 | 0.001281 | 0.001328 | 0.001271 |
| variant_json_value_to.test | RUN | 0.344328 | 1.017641 | 1.320154 | 0.001185 | 0.001272 | 0.001179 |
| variant_uses_double_storage.test | COMPILE | 0.094163 | 0.214467 | 0.303558 | — | — | — |
| variant_derived_construct2.test | RUN | 0.129857 | 0.362498 | 0.437009 | 0.001200 | 0.001297 | 0.001106 |
| variant_visit_cx.test | COMPILE | 0.087624 | 0.201689 | 0.251267 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.087603 | 0.202512 | 0.260763 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.084461 | 0.195102 | 0.247479 | — | — | — |
| variant_index_type_126.test | RUN | 0.806961 | 1.992442 | 3.814654 | 0.001186 | 0.001246 | 0.001156 |
| variant_index_type_127.test | RUN | 0.814832 | 1.981195 | 3.886055 | 0.001175 | 0.001120 | 0.001125 |
| variant_index_type_128.test | RUN | 0.826718 | 1.996882 | 3.936192 | 0.001197 | 0.001306 | 0.001134 |
| variant_index_type_129.test | RUN | 0.814913 | 2.012671 | 3.923384 | 0.001158 | 0.001171 | 0.001083 |
| variant_index_type_254.test | RUN | 2.962814 | 7.812549 | 12.579874 | 0.001169 | 0.001469 | 0.001341 |
| variant_index_type_255.test | RUN | 2.954521 | 8.041505 | 12.589397 | 0.001110 | 0.001169 | 0.001406 |
| variant_index_type_256.test | RUN | 3.018498 | 8.069120 | 12.809483 | 0.001196 | 0.001146 | 0.001097 |
| variant_index_type_257.test | RUN | 3.031628 | 8.210402 | 13.004062 | 0.001155 | 0.001423 | 0.001361 |
| variant_default_construct_cx_2.test | COMPILE | 0.089612 | 0.219411 | 0.249013 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.087602 | 0.213185 | 0.295538 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.085525 | 0.205647 | 0.263608 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.085980 | 0.205341 | 0.250331 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.083203 | 0.207852 | 0.250084 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.084954 | 0.148198 | 0.182879 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.062745 | 0.189243 | 0.223599 | — | — | — |
| variant_issue_55.test | RUN | 0.124356 | 0.394404 | 0.449941 | 0.000909 | 0.000960 | 0.000890 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.982×, 1.003× | 0.999× |
| clang | 1.002× | 1.004×, 0.999× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000820s | 0.000797s | 0.000790s | byte equality observed |
| quick.test | 10 | 0.000802s | 0.000358s | 0.000806s | byte equality observed |
| variant_alternative.test | 10 | 0.000780s | 0.000801s | 0.000808s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000801s | 0.000811s | 0.000802s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000831s | 0.000803s | 0.000809s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000814s | 0.000809s | 0.000812s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000820s | 0.000829s | 0.000842s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000815s | 0.000797s | 0.000806s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000788s | 0.000812s | 0.000829s | byte equality observed |
| variant_default_construct.test | 10 | 0.000806s | 0.000808s | 0.000819s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000785s | 0.000808s | 0.000773s | byte equality observed |
| variant_destroy.test | 10 | 0.000811s | 0.000831s | 0.000823s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000819s | 0.000802s | 0.000826s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000822s | 0.000823s | 0.000812s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000786s | 0.000781s | 0.000812s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000830s | 0.000854s | 0.000875s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000779s | 0.000783s | 0.000810s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000816s | 0.000825s | 0.000833s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000776s | 0.000790s | 0.000807s | byte equality observed |
| variant_hash.test | 10 | 0.000784s | 0.000787s | 0.000790s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000798s | 0.000786s | 0.000802s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000818s | 0.000806s | 0.000831s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000800s | 0.000792s | 0.000783s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000813s | 0.000798s | 0.000783s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000810s | 0.000801s | 0.000811s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000819s | 0.000778s | 0.000777s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000793s | 0.000764s | 0.000808s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000795s | 0.000808s | 0.000808s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000784s | 0.000782s | 0.000804s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000781s | 0.000791s | 0.000825s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000774s | 0.000809s | 0.000783s | byte equality observed |
| variant_issue_55.test | 10 | 0.000801s | 0.000835s | 0.000821s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000816s | 0.000854s | 0.000848s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000830s | 0.000863s | 0.000838s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000783s | 0.000831s | 0.000811s | byte equality observed |
| variant_many_types.test | 10 | 0.000813s | 0.000811s | 0.000816s | byte equality observed |
| variant_move_assign.test | 10 | 0.000822s | 0.000825s | 0.000827s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000808s | 0.000831s | 0.000806s | byte equality observed |
| variant_move_construct.test | 10 | 0.000800s | 0.000819s | 0.000794s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000805s | 0.000841s | 0.000791s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000810s | 0.000813s | 0.000818s | byte equality observed |
| variant_size.test | 10 | 0.000799s | 0.000794s | 0.000818s | byte equality observed |
| variant_special.test | 10 | 0.000857s | 0.000848s | 0.000852s | byte equality observed |
| variant_subset.test | 10 | 0.000835s | 0.000817s | 0.000835s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000797s | 0.000784s | 0.000779s | byte equality observed |
| variant_swap.test | 10 | 0.000789s | 0.000798s | 0.000786s | byte equality observed |
| variant_trivial.test | 10 | 0.000846s | 0.000858s | 0.000811s | byte equality observed |
| variant_value_assign.test | 10 | 0.000828s | 0.000808s | 0.000796s | byte equality observed |
| variant_value_construct.test | 10 | 0.000811s | 0.000817s | 0.000778s | byte equality observed |
| variant_valueless.test | 10 | 0.000852s | 0.000850s | 0.000817s | byte equality observed |
| variant_visit.test | 10 | 0.000817s | 0.000810s | 0.000788s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000816s | 0.000790s | 0.000824s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000806s | 0.000796s | 0.000782s | byte equality observed |
| variant_visit_r.test | 10 | 0.000780s | 0.000793s | 0.000771s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
