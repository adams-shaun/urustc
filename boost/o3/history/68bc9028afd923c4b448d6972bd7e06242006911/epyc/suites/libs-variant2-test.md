# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.096734 | 0.188640 | 0.228447 | 0.001576 | 0.000742 | 0.001439 |
| variant_size.test | RUN | 0.157955 | 0.466530 | 0.437734 | 0.001747 | 0.001677 | 0.001491 |
| variant_alternative.test | RUN | 0.215466 | 1.527370 | 0.806483 | 0.001743 | 0.001663 | 0.001386 |
| variant_holds_alternative.test | RUN | 0.155748 | 0.366376 | 0.458373 | 0.001435 | 0.001661 | 0.001410 |
| variant_holds_alternative_cx.test | COMPILE | 0.102091 | 0.209406 | 0.257167 | — | — | — |
| variant_get_by_index.test | RUN | 0.240789 | 1.714158 | 0.981398 | 0.001540 | 0.001768 | 0.001598 |
| variant_get_by_index_cx.test | COMPILE | 0.105979 | 0.208479 | 0.263260 | — | — | — |
| variant_get_by_type.test | RUN | 0.254278 | 1.837371 | 1.039507 | 0.001558 | 0.001491 | 0.001474 |
| variant_get_by_type_cx.test | COMPILE | 0.091124 | 0.193610 | 0.238755 | — | — | — |
| variant_default_construct.test | RUN | 0.227920 | 1.337435 | 0.804009 | 0.001677 | 0.001565 | 0.001672 |
| variant_default_construct_cx.test | COMPILE | 0.105485 | 0.202931 | 0.261920 | — | — | — |
| variant_copy_construct.test | RUN | 0.345341 | 2.159574 | 1.593011 | 0.001489 | 0.001514 | 0.001543 |
| variant_copy_construct_cx.test | COMPILE | 0.117696 | 0.229360 | 0.335937 | — | — | — |
| variant_move_construct.test | RUN | 0.329325 | 1.883232 | 1.450654 | 0.001450 | 0.001522 | 0.001546 |
| variant_move_construct_cx.test | COMPILE | 0.097924 | 0.194057 | 0.228371 | — | — | — |
| variant_value_construct.test | RUN | 0.197522 | 0.479912 | 0.622384 | 0.001497 | 0.001650 | 0.001576 |
| variant_value_construct_cx.test | COMPILE | 0.114684 | 0.216383 | 0.257997 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.184992 | 0.469667 | 0.579567 | 0.001523 | 0.001622 | 0.001240 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.103512 | 0.210870 | 0.267793 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.188401 | 0.462559 | 0.561106 | 0.001646 | 0.001564 | 0.001464 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.104050 | 0.216951 | 0.265117 | — | — | — |
| variant_copy_assign.test | RUN | 0.241213 | 1.485592 | 0.917712 | 0.001560 | 0.001700 | 0.001490 |
| variant_copy_assign_cx.test | COMPILE | 0.095706 | 0.184836 | 0.227136 | — | — | — |
| variant_move_assign.test | RUN | 0.239153 | 1.446064 | 0.914182 | 0.001374 | 0.001582 | 0.001135 |
| variant_move_assign_cx.test | COMPILE | 0.093602 | 0.186870 | 0.221731 | — | — | — |
| variant_value_assign.test | RUN | 0.189390 | 0.527523 | 0.632670 | 0.001409 | 0.001606 | 0.001064 |
| variant_value_assign_cx.test | COMPILE | 0.090366 | 0.176927 | 0.224721 | — | — | — |
| variant_emplace_index.test | RUN | 0.210303 | 0.593015 | 0.678787 | 0.001700 | 0.001647 | 0.001388 |
| variant_emplace_index_cx.test | COMPILE | 0.091965 | 0.181199 | 0.226097 | — | — | — |
| variant_emplace_type.test | RUN | 0.191630 | 0.513852 | 0.630359 | 0.001726 | 0.001640 | 0.001237 |
| variant_emplace_type_cx.test | COMPILE | 0.090870 | 0.175083 | 0.215202 | — | — | — |
| variant_swap.test | RUN | 0.199445 | 0.637589 | 0.642992 | 0.001631 | 0.001610 | 0.001462 |
| variant_eq_ne.test | RUN | 0.165908 | 0.403228 | 0.466641 | 0.001326 | 0.001405 | 0.001313 |
| variant_eq_ne_cx.test | COMPILE | 0.093487 | 0.178639 | 0.222044 | — | — | — |
| variant_lt_gt.test | RUN | 0.180393 | 0.447365 | 0.499794 | 0.001584 | 0.001696 | 0.001490 |
| variant_lt_gt_cx.test | COMPILE | 0.091605 | 0.188446 | 0.207924 | — | — | — |
| variant_destroy.test | RUN | 0.172603 | 0.445379 | 0.507753 | 0.001690 | 0.001650 | 0.001448 |
| variant_visit.test | RUN | 0.926273 | 3.479547 | 8.680580 | 0.001569 | 0.001517 | 0.001421 |
| variant_convert_construct.test | RUN | 0.212879 | 0.577702 | 0.713673 | 0.001942 | 0.001718 | 0.001495 |
| variant_subset.test | RUN | 0.215311 | 0.627820 | 0.783066 | 0.001853 | 0.001650 | 0.001421 |
| variant_valueless.test | RUN | 0.159796 | 0.411324 | 0.522935 | 0.001520 | 0.001628 | 0.001523 |
| variant_copy_construct_throw.test | RUN | 0.131899 | 0.301657 | 0.401033 | 0.001822 | 0.001799 | 0.001517 |
| variant_move_construct_throw.test | RUN | 0.130951 | 0.341302 | 0.360108 | 0.001694 | 0.001540 | 0.001329 |
| variant_convert_construct_throw.test | RUN | 0.136433 | 0.343059 | 0.368807 | 0.001686 | 0.001593 | 0.001460 |
| variant_copy_assign_throw.test | RUN | 0.138087 | 0.275818 | 0.358767 | 0.001717 | 0.001694 | 0.001430 |
| variant_move_assign_throw.test | RUN | 0.126806 | 0.284430 | 0.341037 | 0.001722 | 0.001714 | 0.001539 |
| variant_get_by_index_nx.test | RUN | 0.269771 | 1.397373 | 0.923695 | 0.001513 | 0.001505 | 0.001492 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.102764 | 0.217932 | 0.245482 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.287567 | 1.568447 | 0.987505 | 0.001468 | 0.001626 | 0.001580 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.095166 | 0.190574 | 0.214732 | — | — | — |
| variant_subset_nx.test | RUN | 0.239819 | 0.606523 | 0.768596 | 0.001674 | 0.001654 | 0.001489 |
| variant_hash.test | RUN | 0.217922 | 0.718110 | 0.669984 | 0.001796 | 0.001759 | 0.001572 |
| variant_trivial.test | RUN | 1.241905 | 4.031373 | 5.208897 | 0.001789 | 0.001704 | 0.001474 |
| variant_special.test | RUN | 1.220587 | 4.457150 | 5.470064 | 0.001734 | 0.001846 | 0.001534 |
| variant_visit_derived.test | RUN | 0.154722 | 0.379095 | 0.524983 | 0.001780 | 0.001731 | 0.001512 |
| variant_many_types.test | RUN | 1.214976 | 5.472073 | 7.506364 | 0.001560 | 0.001486 | 0.001268 |
| variant_visit_r.test | RUN | 0.523925 | 1.680141 | 2.908849 | 0.001665 | 0.001526 | 0.001503 |
| variant_derived_construct.test | COMPILE | 0.091731 | 0.195477 | 0.244652 | — | — | — |
| variant_visit_by_index.test | RUN | 0.203448 | 0.475794 | 0.626460 | 0.001548 | 0.001712 | 0.001260 |
| variant_ostream_insert.test | RUN | 0.145531 | 0.407594 | 0.449734 | 0.001515 | 0.001534 | 0.001376 |
| is_output_streamable.test | RUN | 0.177391 | 0.824968 | 0.656118 | 0.001763 | 0.001595 | 0.001466 |
| variant_json_value_from.test | RUN | 0.336597 | 0.644546 | 0.818111 | 0.001404 | 0.001732 | 0.001566 |
| variant_json_value_to.test | RUN | 0.345700 | 0.883869 | 1.066350 | 0.001668 | 0.001322 | 0.001468 |
| variant_uses_double_storage.test | COMPILE | 0.095816 | 0.206489 | 0.269657 | — | — | — |
| variant_derived_construct2.test | RUN | 0.133886 | 0.316815 | 0.376295 | 0.001473 | 0.001609 | 0.001301 |
| variant_visit_cx.test | COMPILE | 0.091851 | 0.193987 | 0.220509 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.091804 | 0.180145 | 0.211830 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.090662 | 0.181446 | 0.216225 | — | — | — |
| variant_index_type_126.test | RUN | 0.863503 | 1.791600 | 3.211161 | 0.001454 | 0.001704 | 0.001510 |
| variant_index_type_127.test | RUN | 0.831731 | 1.806075 | 3.255220 | 0.001566 | 0.001502 | 0.001584 |
| variant_index_type_128.test | RUN | 0.885950 | 1.849447 | 3.286561 | 0.001932 | 0.001567 | 0.001239 |
| variant_index_type_129.test | RUN | 0.850944 | 1.848102 | 3.253056 | 0.001836 | 0.001345 | 0.001400 |
| variant_index_type_254.test | RUN | 2.965963 | 6.787936 | 10.225683 | 0.001601 | 0.001884 | 0.001446 |
| variant_index_type_255.test | RUN | 2.983102 | 6.921231 | 10.466293 | 0.001499 | 0.001748 | 0.001245 |
| variant_index_type_256.test | RUN | 2.964867 | 7.060296 | 10.561863 | 0.001688 | 0.001547 | 0.001526 |
| variant_index_type_257.test | RUN | 2.992108 | 7.096722 | 10.682271 | 0.001549 | 0.001760 | 0.001324 |
| variant_default_construct_cx_2.test | COMPILE | 0.094082 | 0.203846 | 0.269139 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.103722 | 0.197029 | 0.208056 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.088823 | 0.199902 | 0.200886 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.086799 | 0.192108 | 0.215831 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.094106 | 0.193599 | 0.210477 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.091776 | 0.191864 | 0.208436 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.076863 | 0.151165 | 0.187566 | — | — | — |
| variant_issue_55.test | RUN | 0.135631 | 0.324527 | 0.316330 | 0.001329 | 0.001356 | 0.000995 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987×† | 0.957×, 1.017× | 0.930× |
| clang | 1.003× | 1.008×, 0.998× | 0.960× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000850s | 0.000845s | 0.000836s | byte equality observed |
| quick.test | 10 | 0.000823s | 0.000407s | 0.000822s | byte equality observed |
| variant_alternative.test | 10 | 0.000854s | 0.000871s | 0.000811s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000831s | 0.000840s | 0.000811s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000856s | 0.000874s | 0.000855s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000834s | 0.000841s | 0.000828s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000845s | 0.000846s | 0.000858s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000832s | 0.000849s | 0.000822s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000859s | 0.000859s | 0.000847s | byte equality observed |
| variant_default_construct.test | 10 | 0.000840s | 0.000840s | 0.000836s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000841s | 0.000862s | 0.000822s | byte equality observed |
| variant_destroy.test | 10 | 0.000863s | 0.000862s | 0.000855s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000852s | 0.000866s | 0.000841s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000854s | 0.000892s | 0.000846s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000853s | 0.000841s | 0.000827s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000882s | 0.000917s | 0.000877s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000847s | 0.000860s | 0.000834s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000861s | 0.000903s | 0.000856s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000835s | 0.000868s | 0.000832s | byte equality observed |
| variant_hash.test | 10 | 0.000858s | 0.000875s | 0.000857s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000852s | 0.000881s | 0.000852s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000846s | 0.000879s | 0.000847s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000857s | 0.000846s | 0.000838s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000844s | 0.000858s | 0.000849s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000861s | 0.000836s | 0.000853s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000846s | 0.000861s | 0.000829s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000848s | 0.000848s | 0.000869s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000858s | 0.000862s | 0.000855s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000863s | 0.000847s | 0.000845s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000840s | 0.000840s | 0.000866s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000862s | 0.000852s | 0.000868s | byte equality observed |
| variant_issue_55.test | 10 | 0.000878s | 0.000877s | 0.000850s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000904s | 0.000864s | 0.000873s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000882s | 0.000893s | 0.000891s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000837s | 0.000839s | 0.000862s | byte equality observed |
| variant_many_types.test | 10 | 0.000873s | 0.000844s | 0.000897s | byte equality observed |
| variant_move_assign.test | 10 | 0.000831s | 0.000883s | 0.000900s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000882s | 0.000854s | 0.000891s | byte equality observed |
| variant_move_construct.test | 10 | 0.000858s | 0.000851s | 0.000912s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000870s | 0.000858s | 0.000912s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000861s | 0.000838s | 0.000928s | byte equality observed |
| variant_size.test | 10 | 0.000860s | 0.000874s | 0.000895s | byte equality observed |
| variant_special.test | 10 | 0.000918s | 0.000909s | 0.000957s | byte equality observed |
| variant_subset.test | 10 | 0.000874s | 0.000892s | 0.000919s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000859s | 0.000841s | 0.000894s | byte equality observed |
| variant_swap.test | 10 | 0.000879s | 0.000879s | 0.000874s | byte equality observed |
| variant_trivial.test | 10 | 0.000920s | 0.000900s | 0.000892s | byte equality observed |
| variant_value_assign.test | 10 | 0.000891s | 0.000876s | 0.000888s | byte equality observed |
| variant_value_construct.test | 10 | 0.000886s | 0.000829s | 0.000873s | byte equality observed |
| variant_valueless.test | 10 | 0.000912s | 0.000888s | 0.000918s | byte equality observed |
| variant_visit.test | 10 | 0.000896s | 0.000907s | 0.000894s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000900s | 0.000861s | 0.000904s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000910s | 0.000874s | 0.000903s | byte equality observed |
| variant_visit_r.test | 10 | 0.000893s | 0.000881s | 0.000913s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
