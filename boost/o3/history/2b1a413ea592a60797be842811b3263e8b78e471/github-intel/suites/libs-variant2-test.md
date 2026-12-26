# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.097660 | 0.220217 | 0.258051 | 0.001366 | 0.000547 | 0.001071 |
| variant_size.test | RUN | 0.168303 | 0.536786 | 0.516067 | 0.001469 | 0.001404 | 0.001077 |
| variant_alternative.test | RUN | 0.216463 | 1.740792 | 0.926730 | 0.001478 | 0.001369 | 0.001049 |
| variant_holds_alternative.test | RUN | 0.158379 | 0.395243 | 0.504341 | 0.001309 | 0.001221 | 0.001116 |
| variant_holds_alternative_cx.test | COMPILE | 0.102071 | 0.229107 | 0.285264 | — | — | — |
| variant_get_by_index.test | RUN | 0.257246 | 1.915015 | 1.143021 | 0.001394 | 0.001432 | 0.001281 |
| variant_get_by_index_cx.test | COMPILE | 0.104910 | 0.233674 | 0.302653 | — | — | — |
| variant_get_by_type.test | RUN | 0.266697 | 2.041391 | 1.222270 | 0.001526 | 0.001360 | 0.001182 |
| variant_get_by_type_cx.test | COMPILE | 0.092742 | 0.208568 | 0.244392 | — | — | — |
| variant_default_construct.test | RUN | 0.249242 | 1.505754 | 1.000755 | 0.001305 | 0.001212 | 0.001140 |
| variant_default_construct_cx.test | COMPILE | 0.102541 | 0.219461 | 0.284377 | — | — | — |
| variant_copy_construct.test | RUN | 0.389780 | 2.509834 | 1.789112 | 0.001235 | 0.001177 | 0.001135 |
| variant_copy_construct_cx.test | COMPILE | 0.118372 | 0.256697 | 0.350413 | — | — | — |
| variant_move_construct.test | RUN | 0.359670 | 2.150003 | 1.633453 | 0.001317 | 0.001278 | 0.001090 |
| variant_move_construct_cx.test | COMPILE | 0.094211 | 0.208948 | 0.251768 | — | — | — |
| variant_value_construct.test | RUN | 0.198369 | 0.537491 | 0.668094 | 0.001345 | 0.001314 | 0.001214 |
| variant_value_construct_cx.test | COMPILE | 0.108793 | 0.240764 | 0.302536 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.202912 | 0.539348 | 0.697768 | 0.001350 | 0.000895 | 0.001079 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.108388 | 0.234993 | 0.312591 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.203229 | 0.534272 | 0.660892 | 0.001461 | 0.001375 | 0.001094 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.108435 | 0.241339 | 0.316733 | — | — | — |
| variant_copy_assign.test | RUN | 0.267472 | 1.743587 | 1.085598 | 0.001393 | 0.001282 | 0.001146 |
| variant_copy_assign_cx.test | COMPILE | 0.093708 | 0.207690 | 0.243099 | — | — | — |
| variant_move_assign.test | RUN | 0.261402 | 1.738299 | 1.080637 | 0.000994 | 0.001316 | 0.001088 |
| variant_move_assign_cx.test | COMPILE | 0.095856 | 0.206238 | 0.246859 | — | — | — |
| variant_value_assign.test | RUN | 0.206216 | 0.603757 | 0.738413 | 0.001254 | 0.001316 | 0.001064 |
| variant_value_assign_cx.test | COMPILE | 0.095165 | 0.203860 | 0.256097 | — | — | — |
| variant_emplace_index.test | RUN | 0.228131 | 0.696108 | 0.818432 | 0.001211 | 0.001337 | 0.001079 |
| variant_emplace_index_cx.test | COMPILE | 0.093245 | 0.205769 | 0.245043 | — | — | — |
| variant_emplace_type.test | RUN | 0.208096 | 0.596316 | 0.723565 | 0.001328 | 0.001321 | 0.001083 |
| variant_emplace_type_cx.test | COMPILE | 0.095044 | 0.201042 | 0.248191 | — | — | — |
| variant_swap.test | RUN | 0.214926 | 0.739062 | 0.781379 | 0.001423 | 0.001358 | 0.001080 |
| variant_eq_ne.test | RUN | 0.166232 | 0.447326 | 0.560431 | 0.001462 | 0.001204 | 0.001089 |
| variant_eq_ne_cx.test | COMPILE | 0.093535 | 0.203650 | 0.249758 | — | — | — |
| variant_lt_gt.test | RUN | 0.191176 | 0.507874 | 0.590412 | 0.001337 | 0.001331 | 0.001156 |
| variant_lt_gt_cx.test | COMPILE | 0.094317 | 0.205209 | 0.253500 | — | — | — |
| variant_destroy.test | RUN | 0.182072 | 0.500983 | 0.606599 | 0.001287 | 0.001210 | 0.001075 |
| variant_visit.test | RUN | 1.104054 | 3.894234 | 10.274085 | 0.001651 | 0.001231 | 0.001165 |
| variant_convert_construct.test | RUN | 0.229431 | 0.661632 | 0.838515 | 0.001395 | 0.001350 | 0.001095 |
| variant_subset.test | RUN | 0.235559 | 0.742475 | 0.907144 | 0.001656 | 0.001525 | 0.001130 |
| variant_valueless.test | RUN | 0.174306 | 0.448879 | 0.582806 | 0.001483 | 0.001254 | 0.001213 |
| variant_copy_construct_throw.test | RUN | 0.139683 | 0.339631 | 0.420261 | 0.001413 | 0.001313 | 0.001104 |
| variant_move_construct_throw.test | RUN | 0.140765 | 0.337731 | 0.416085 | 0.001413 | 0.001404 | 0.001254 |
| variant_convert_construct_throw.test | RUN | 0.148421 | 0.363874 | 0.439503 | 0.001435 | 0.001228 | 0.001124 |
| variant_copy_assign_throw.test | RUN | 0.140035 | 0.320041 | 0.406988 | 0.001405 | 0.001430 | 0.001031 |
| variant_move_assign_throw.test | RUN | 0.139451 | 0.329281 | 0.412487 | 0.001325 | 0.001396 | 0.001003 |
| variant_get_by_index_nx.test | RUN | 0.296789 | 1.619096 | 1.092078 | 0.001260 | 0.001124 | 0.001131 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.104770 | 0.241146 | 0.300251 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.310250 | 1.792123 | 1.185972 | 0.001337 | 0.001314 | 0.001113 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.093002 | 0.201242 | 0.244433 | — | — | — |
| variant_subset_nx.test | RUN | 0.245316 | 0.696373 | 0.900833 | 0.001271 | 0.001254 | 0.000948 |
| variant_hash.test | RUN | 0.237910 | 0.796728 | 0.811724 | 0.001352 | 0.001444 | 0.001102 |
| variant_trivial.test | RUN | 1.408688 | 4.598722 | 6.015941 | 0.001372 | 0.001332 | 0.001169 |
| variant_special.test | RUN | 1.383785 | 5.023559 | 6.481633 | 0.001602 | 0.001447 | 0.001120 |
| variant_visit_derived.test | RUN | 0.164621 | 0.423169 | 0.605489 | 0.001450 | 0.001360 | 0.001154 |
| variant_many_types.test | RUN | 1.397856 | 6.116470 | 8.482741 | 0.001380 | 0.001274 | 0.001173 |
| variant_visit_r.test | RUN | 0.571754 | 1.969062 | 3.434386 | 0.001653 | 0.001437 | 0.001074 |
| variant_derived_construct.test | COMPILE | 0.098788 | 0.214776 | 0.266646 | — | — | — |
| variant_visit_by_index.test | RUN | 0.237938 | 0.541629 | 0.743588 | 0.001237 | 0.001221 | 0.001112 |
| variant_ostream_insert.test | RUN | 0.159137 | 0.453267 | 0.527665 | 0.001502 | 0.001211 | 0.001128 |
| is_output_streamable.test | RUN | 0.193216 | 0.944671 | 0.720458 | 0.001510 | 0.001162 | 0.001104 |
| variant_json_value_from.test | RUN | 0.300543 | 0.719951 | 0.989305 | 0.001403 | 0.001242 | 0.001177 |
| variant_json_value_to.test | RUN | 0.378542 | 1.025095 | 1.263480 | 0.001433 | 0.001262 | 0.001212 |
| variant_uses_double_storage.test | COMPILE | 0.102776 | 0.214875 | 0.285564 | — | — | — |
| variant_derived_construct2.test | RUN | 0.142068 | 0.354951 | 0.432743 | 0.001306 | 0.001241 | 0.001028 |
| variant_visit_cx.test | COMPILE | 0.096688 | 0.207135 | 0.254177 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.093525 | 0.205611 | 0.245524 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.093321 | 0.203729 | 0.252940 | — | — | — |
| variant_index_type_126.test | RUN | 0.863141 | 1.975512 | 3.697210 | 0.001405 | 0.001299 | 0.001096 |
| variant_index_type_127.test | RUN | 0.849932 | 1.982677 | 3.738793 | 0.001353 | 0.001228 | 0.001094 |
| variant_index_type_128.test | RUN | 0.896286 | 2.038754 | 3.745093 | 0.001313 | 0.001229 | 0.001245 |
| variant_index_type_129.test | RUN | 0.889812 | 1.957751 | 3.754539 | 0.001281 | 0.001398 | 0.001071 |
| variant_index_type_254.test | RUN | 3.103141 | 7.772565 | 12.050183 | 0.001296 | 0.001322 | 0.001207 |
| variant_index_type_255.test | RUN | 3.122330 | 7.892054 | 12.076873 | 0.001356 | 0.001240 | 0.001070 |
| variant_index_type_256.test | RUN | 3.169944 | 8.154518 | 12.574211 | 0.001401 | 0.001210 | 0.001009 |
| variant_index_type_257.test | RUN | 3.178347 | 8.239898 | 12.726399 | 0.001311 | 0.001148 | 0.001054 |
| variant_default_construct_cx_2.test | COMPILE | 0.087257 | 0.196327 | 0.256524 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.095200 | 0.214321 | 0.250367 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.093480 | 0.202575 | 0.250879 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.094549 | 0.196547 | 0.246189 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.093359 | 0.203912 | 0.251547 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.084770 | 0.171026 | 0.247065 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.089825 | 0.182010 | 0.197723 | — | — | — |
| variant_issue_55.test | RUN | 0.123575 | 0.379788 | 0.377093 | 0.001017 | 0.000875 | 0.000768 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.993×, 0.993× | 0.991× |
| clang | 0.986× | 0.995×, 0.978× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000783s | 0.000788s | 0.000767s | byte equality observed |
| quick.test | 10 | 0.000756s | 0.000357s | 0.000786s | byte equality observed |
| variant_alternative.test | 10 | 0.000782s | 0.000796s | 0.000779s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000807s | 0.000770s | 0.000790s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000836s | 0.000783s | 0.000817s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000807s | 0.000811s | 0.000776s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000835s | 0.000831s | 0.000824s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000800s | 0.000818s | 0.000800s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000810s | 0.000823s | 0.000824s | byte equality observed |
| variant_default_construct.test | 10 | 0.000820s | 0.000799s | 0.000814s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000796s | 0.000783s | 0.000801s | byte equality observed |
| variant_destroy.test | 10 | 0.000797s | 0.000796s | 0.000773s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000785s | 0.000797s | 0.000802s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000810s | 0.000792s | 0.000793s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000774s | 0.000812s | 0.000783s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000850s | 0.000838s | 0.000825s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000804s | 0.000819s | 0.000802s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000826s | 0.000857s | 0.000811s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000786s | 0.000832s | 0.000792s | byte equality observed |
| variant_hash.test | 10 | 0.000788s | 0.000811s | 0.000814s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000807s | 0.000783s | 0.000800s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000814s | 0.000774s | 0.000780s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000794s | 0.000796s | 0.000812s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000810s | 0.000791s | 0.000761s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000822s | 0.000794s | 0.000810s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000808s | 0.000783s | 0.000783s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000815s | 0.000773s | 0.000785s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000836s | 0.000822s | 0.000790s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000794s | 0.000822s | 0.000816s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000817s | 0.000828s | 0.000790s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000810s | 0.000831s | 0.000801s | byte equality observed |
| variant_issue_55.test | 10 | 0.000797s | 0.000833s | 0.000797s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000818s | 0.000832s | 0.000807s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000820s | 0.000844s | 0.000829s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000796s | 0.000776s | 0.000793s | byte equality observed |
| variant_many_types.test | 10 | 0.000806s | 0.000803s | 0.000790s | byte equality observed |
| variant_move_assign.test | 10 | 0.000794s | 0.000789s | 0.000750s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000828s | 0.000829s | 0.000830s | byte equality observed |
| variant_move_construct.test | 10 | 0.000816s | 0.000835s | 0.000806s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000816s | 0.000857s | 0.000850s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000828s | 0.000824s | 0.000837s | byte equality observed |
| variant_size.test | 10 | 0.000804s | 0.000795s | 0.000794s | byte equality observed |
| variant_special.test | 10 | 0.000872s | 0.000834s | 0.000814s | byte equality observed |
| variant_subset.test | 10 | 0.000839s | 0.000776s | 0.000807s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000785s | 0.000783s | 0.000808s | byte equality observed |
| variant_swap.test | 10 | 0.000786s | 0.000815s | 0.000806s | byte equality observed |
| variant_trivial.test | 10 | 0.000818s | 0.000842s | 0.000831s | byte equality observed |
| variant_value_assign.test | 10 | 0.000796s | 0.000796s | 0.000839s | byte equality observed |
| variant_value_construct.test | 10 | 0.000802s | 0.000760s | 0.000825s | byte equality observed |
| variant_valueless.test | 10 | 0.000807s | 0.000799s | 0.000794s | byte equality observed |
| variant_visit.test | 10 | 0.000794s | 0.000760s | 0.000765s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000797s | 0.000788s | 0.000776s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000790s | 0.000790s | 0.000785s | byte equality observed |
| variant_visit_r.test | 10 | 0.000758s | 0.000746s | 0.000752s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
