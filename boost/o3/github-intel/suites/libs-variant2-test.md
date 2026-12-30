# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.135861 | 0.314287 | 0.426902 | 0.001529 | 0.000623 | 0.001421 |
| variant_size.test | RUN | 0.238328 | 0.781461 | 0.825072 | 0.001573 | 0.001546 | 0.001480 |
| variant_alternative.test | RUN | 0.302794 | 2.433208 | 1.378618 | 0.001501 | 0.001505 | 0.001410 |
| variant_holds_alternative.test | RUN | 0.229825 | 0.590851 | 0.783994 | 0.001546 | 0.001539 | 0.001441 |
| variant_holds_alternative_cx.test | COMPILE | 0.145651 | 0.344268 | 0.442975 | — | — | — |
| variant_get_by_index.test | RUN | 0.361264 | 2.700410 | 1.678949 | 0.001715 | 0.001775 | 0.001561 |
| variant_get_by_index_cx.test | COMPILE | 0.150782 | 0.350393 | 0.470981 | — | — | — |
| variant_get_by_type.test | RUN | 0.372943 | 2.849998 | 1.809033 | 0.001680 | 0.001623 | 0.001492 |
| variant_get_by_type_cx.test | COMPILE | 0.137835 | 0.305468 | 0.403274 | — | — | — |
| variant_default_construct.test | RUN | 0.345364 | 2.144338 | 1.439127 | 0.001656 | 0.001424 | 0.001463 |
| variant_default_construct_cx.test | COMPILE | 0.147723 | 0.336890 | 0.460240 | — | — | — |
| variant_copy_construct.test | RUN | 0.553182 | 3.500423 | 2.580097 | 0.001702 | 0.001493 | 0.001452 |
| variant_copy_construct_cx.test | COMPILE | 0.168546 | 0.378474 | 0.566278 | — | — | — |
| variant_move_construct.test | RUN | 0.499574 | 3.083841 | 2.373525 | 0.001534 | 0.001366 | 0.001486 |
| variant_move_construct_cx.test | COMPILE | 0.133695 | 0.310096 | 0.407612 | — | — | — |
| variant_value_construct.test | RUN | 0.278745 | 0.776918 | 1.037047 | 0.001678 | 0.001520 | 0.001395 |
| variant_value_construct_cx.test | COMPILE | 0.157607 | 0.354310 | 0.491623 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.282171 | 0.786583 | 1.029043 | 0.001630 | 0.001399 | 0.001427 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.151821 | 0.356363 | 0.477307 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.287186 | 0.779605 | 1.021777 | 0.001178 | 0.001548 | 0.001553 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.154036 | 0.359698 | 0.470325 | — | — | — |
| variant_copy_assign.test | RUN | 0.368501 | 2.446631 | 1.603502 | 0.001554 | 0.001465 | 0.001412 |
| variant_copy_assign_cx.test | COMPILE | 0.136283 | 0.301844 | 0.386070 | — | — | — |
| variant_move_assign.test | RUN | 0.365144 | 2.462764 | 1.603983 | 0.001422 | 0.001478 | 0.001456 |
| variant_move_assign_cx.test | COMPILE | 0.130619 | 0.304622 | 0.389523 | — | — | — |
| variant_value_assign.test | RUN | 0.292107 | 0.880368 | 1.102932 | 0.001601 | 0.001610 | 0.001307 |
| variant_value_assign_cx.test | COMPILE | 0.132581 | 0.306859 | 0.395005 | — | — | — |
| variant_emplace_index.test | RUN | 0.320140 | 1.015502 | 1.255716 | 0.001522 | 0.001540 | 0.001386 |
| variant_emplace_index_cx.test | COMPILE | 0.136096 | 0.299510 | 0.378919 | — | — | — |
| variant_emplace_type.test | RUN | 0.294882 | 0.864070 | 1.102798 | 0.001609 | 0.001538 | 0.001412 |
| variant_emplace_type_cx.test | COMPILE | 0.136086 | 0.309484 | 0.389211 | — | — | — |
| variant_swap.test | RUN | 0.305968 | 1.062425 | 1.170808 | 0.001536 | 0.001454 | 0.001397 |
| variant_eq_ne.test | RUN | 0.248420 | 0.642141 | 0.854246 | 0.001428 | 0.001464 | 0.001393 |
| variant_eq_ne_cx.test | COMPILE | 0.132688 | 0.311100 | 0.382297 | — | — | — |
| variant_lt_gt.test | RUN | 0.277991 | 0.735866 | 0.899735 | 0.001588 | 0.001482 | 0.001435 |
| variant_lt_gt_cx.test | COMPILE | 0.135894 | 0.312693 | 0.378716 | — | — | — |
| variant_destroy.test | RUN | 0.260757 | 0.728310 | 0.919927 | 0.001686 | 0.001491 | 0.001460 |
| variant_visit.test | RUN | 1.536556 | 5.571055 | 14.739566 | 0.001612 | 0.001619 | 0.001481 |
| variant_convert_construct.test | RUN | 0.319626 | 0.960697 | 1.246224 | 0.001674 | 0.001561 | 0.001508 |
| variant_subset.test | RUN | 0.324154 | 1.024088 | 1.342780 | 0.001548 | 0.001599 | 0.001087 |
| variant_valueless.test | RUN | 0.253839 | 0.675144 | 0.917629 | 0.001687 | 0.001546 | 0.001485 |
| variant_copy_construct_throw.test | RUN | 0.190115 | 0.494799 | 0.623411 | 0.001707 | 0.001676 | 0.001433 |
| variant_move_construct_throw.test | RUN | 0.192021 | 0.490918 | 0.634976 | 0.001614 | 0.001441 | 0.001336 |
| variant_convert_construct_throw.test | RUN | 0.207844 | 0.542652 | 0.674981 | 0.001568 | 0.001498 | 0.001318 |
| variant_copy_assign_throw.test | RUN | 0.187408 | 0.481142 | 0.636930 | 0.001637 | 0.001516 | 0.001486 |
| variant_move_assign_throw.test | RUN | 0.187481 | 0.471706 | 0.642883 | 0.001603 | 0.001536 | 0.001484 |
| variant_get_by_index_nx.test | RUN | 0.416057 | 2.300907 | 1.630704 | 0.001423 | 0.001476 | 0.001360 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.147972 | 0.357018 | 0.458326 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.432160 | 2.562862 | 1.753258 | 0.001512 | 0.001406 | 0.001437 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.134378 | 0.312529 | 0.392334 | — | — | — |
| variant_subset_nx.test | RUN | 0.342557 | 0.998895 | 1.333457 | 0.001662 | 0.001425 | 0.001414 |
| variant_hash.test | RUN | 0.334172 | 1.147424 | 1.259143 | 0.001640 | 0.001585 | 0.001504 |
| variant_trivial.test | RUN | 1.954776 | 6.259807 | 9.072919 | 0.001616 | 0.001627 | 0.001492 |
| variant_special.test | RUN | 1.914869 | 6.602171 | 9.566675 | 0.001704 | 0.001608 | 0.001537 |
| variant_visit_derived.test | RUN | 0.228580 | 0.584323 | 0.921200 | 0.001660 | 0.001544 | 0.001423 |
| variant_many_types.test | RUN | 1.877040 | 8.610346 | 12.849364 | 0.001411 | 0.001510 | 0.001448 |
| variant_visit_r.test | RUN | 0.795286 | 2.760208 | 4.851813 | 0.001606 | 0.001507 | 0.001470 |
| variant_derived_construct.test | COMPILE | 0.145173 | 0.323574 | 0.411854 | — | — | — |
| variant_visit_by_index.test | RUN | 0.311946 | 0.824616 | 1.197659 | 0.001570 | 0.001485 | 0.001557 |
| variant_ostream_insert.test | RUN | 0.221217 | 0.647097 | 0.800550 | 0.001448 | 0.001613 | 0.001562 |
| is_output_streamable.test | RUN | 0.273663 | 1.330608 | 1.084049 | 0.001353 | 0.001484 | 0.001438 |
| variant_json_value_from.test | RUN | 0.430400 | 1.074371 | 1.413597 | 0.001752 | 0.001611 | 0.001497 |
| variant_json_value_to.test | RUN | 0.523460 | 1.477259 | 1.873762 | 0.001662 | 0.001173 | 0.001440 |
| variant_uses_double_storage.test | COMPILE | 0.149196 | 0.320578 | 0.466839 | — | — | — |
| variant_derived_construct2.test | RUN | 0.200049 | 0.520473 | 0.694161 | 0.001360 | 0.001560 | 0.001363 |
| variant_visit_cx.test | COMPILE | 0.133873 | 0.311246 | 0.386754 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.136199 | 0.300961 | 0.363082 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.137562 | 0.300912 | 0.380372 | — | — | — |
| variant_index_type_126.test | RUN | 1.259343 | 2.911016 | 5.923077 | 0.001423 | 0.001434 | 0.001396 |
| variant_index_type_127.test | RUN | 1.286350 | 2.961860 | 6.004173 | 0.001603 | 0.001480 | 0.001438 |
| variant_index_type_128.test | RUN | 1.238603 | 3.001454 | 6.053632 | 0.001522 | 0.001309 | 0.001381 |
| variant_index_type_129.test | RUN | 1.253048 | 2.986593 | 6.004426 | 0.001573 | 0.001447 | 0.001304 |
| variant_index_type_254.test | RUN | 4.302524 | 11.091977 | 18.565935 | 0.001537 | 0.001560 | 0.001460 |
| variant_index_type_255.test | RUN | 4.315185 | 11.146021 | 18.850904 | 0.001478 | 0.001506 | 0.001572 |
| variant_index_type_256.test | RUN | 4.360711 | 11.354039 | 18.910910 | 0.001594 | 0.001431 | 0.001436 |
| variant_index_type_257.test | RUN | 4.390055 | 11.501560 | 19.033814 | 0.001535 | 0.001507 | 0.001412 |
| variant_default_construct_cx_2.test | COMPILE | 0.135589 | 0.315100 | 0.384136 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.134190 | 0.299068 | 0.387280 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.131811 | 0.314299 | 0.391568 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.132897 | 0.303739 | 0.394437 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.133159 | 0.308671 | 0.391109 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.130742 | 0.279922 | 0.388379 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.086149 | 0.212427 | 0.346723 | — | — | — |
| variant_issue_55.test | RUN | 0.157872 | 0.459114 | 0.645101 | 0.001087 | 0.001006 | 0.000973 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.993×, 0.987× | 1.001× |
| clang | 0.995× | 0.991×, 1.000× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001122s | 0.001132s | 0.001118s | byte equality observed |
| quick.test | 10 | 0.001117s | 0.000487s | 0.001123s | byte equality observed |
| variant_alternative.test | 10 | 0.001129s | 0.001116s | 0.001118s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001154s | 0.001169s | 0.001142s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001158s | 0.001126s | 0.001189s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001126s | 0.001124s | 0.001132s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001165s | 0.001173s | 0.001160s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001145s | 0.001136s | 0.001146s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001166s | 0.001141s | 0.001179s | byte equality observed |
| variant_default_construct.test | 10 | 0.001141s | 0.001124s | 0.001121s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001144s | 0.001121s | 0.001137s | byte equality observed |
| variant_destroy.test | 10 | 0.001139s | 0.001120s | 0.001144s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001153s | 0.001142s | 0.001150s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001144s | 0.001147s | 0.001141s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001155s | 0.001121s | 0.001152s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001192s | 0.001259s | 0.001178s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001130s | 0.001162s | 0.001149s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001196s | 0.001221s | 0.001188s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001138s | 0.001138s | 0.001146s | byte equality observed |
| variant_hash.test | 10 | 0.001133s | 0.001154s | 0.001143s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001137s | 0.001149s | 0.001143s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001145s | 0.001156s | 0.001165s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001127s | 0.001117s | 0.001143s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001138s | 0.001135s | 0.001150s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001149s | 0.001130s | 0.001120s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001142s | 0.001139s | 0.001134s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001136s | 0.001120s | 0.001162s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001158s | 0.001120s | 0.001133s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001121s | 0.001137s | 0.001138s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001152s | 0.001123s | 0.001147s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001132s | 0.001138s | 0.001156s | byte equality observed |
| variant_issue_55.test | 10 | 0.001147s | 0.001160s | 0.001144s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001169s | 0.001168s | 0.001185s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001197s | 0.001152s | 0.001176s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001139s | 0.001152s | 0.001126s | byte equality observed |
| variant_many_types.test | 10 | 0.001157s | 0.001145s | 0.001163s | byte equality observed |
| variant_move_assign.test | 10 | 0.001158s | 0.001150s | 0.001124s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001156s | 0.001145s | 0.001159s | byte equality observed |
| variant_move_construct.test | 10 | 0.001149s | 0.001161s | 0.001161s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001167s | 0.001150s | 0.001147s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001165s | 0.001170s | 0.001151s | byte equality observed |
| variant_size.test | 10 | 0.001140s | 0.001144s | 0.001132s | byte equality observed |
| variant_special.test | 10 | 0.001215s | 0.001181s | 0.001184s | byte equality observed |
| variant_subset.test | 10 | 0.001184s | 0.001149s | 0.001159s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001122s | 0.001145s | 0.001141s | byte equality observed |
| variant_swap.test | 10 | 0.001144s | 0.001140s | 0.001137s | byte equality observed |
| variant_trivial.test | 10 | 0.001173s | 0.001158s | 0.001147s | byte equality observed |
| variant_value_assign.test | 10 | 0.001151s | 0.001140s | 0.001139s | byte equality observed |
| variant_value_construct.test | 10 | 0.001125s | 0.001127s | 0.001166s | byte equality observed |
| variant_valueless.test | 10 | 0.001178s | 0.001202s | 0.001188s | byte equality observed |
| variant_visit.test | 10 | 0.001161s | 0.001140s | 0.001150s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001130s | 0.001132s | 0.001136s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001146s | 0.001126s | 0.001147s | byte equality observed |
| variant_visit_r.test | 10 | 0.001172s | 0.001133s | 0.001142s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
