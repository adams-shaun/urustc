# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.097856 | 0.196758 | 0.250101 | 0.001551 | 0.000829 | 0.001543 |
| variant_size.test | RUN | 0.163208 | 0.487841 | 0.488045 | 0.001680 | 0.001796 | 0.001509 |
| variant_alternative.test | RUN | 0.210904 | 1.581157 | 0.837208 | 0.001709 | 0.001710 | 0.001445 |
| variant_holds_alternative.test | RUN | 0.159442 | 0.375672 | 0.493317 | 0.001365 | 0.001722 | 0.001667 |
| variant_holds_alternative_cx.test | COMPILE | 0.102484 | 0.212552 | 0.274503 | — | — | — |
| variant_get_by_index.test | RUN | 0.236808 | 1.710842 | 1.034089 | 0.001658 | 0.001715 | 0.001627 |
| variant_get_by_index_cx.test | COMPILE | 0.103921 | 0.227000 | 0.279195 | — | — | — |
| variant_get_by_type.test | RUN | 0.261668 | 1.837448 | 1.114150 | 0.001579 | 0.001588 | 0.001519 |
| variant_get_by_type_cx.test | COMPILE | 0.092289 | 0.196379 | 0.233562 | — | — | — |
| variant_default_construct.test | RUN | 0.224283 | 1.358962 | 0.909607 | 0.001556 | 0.001511 | 0.001516 |
| variant_default_construct_cx.test | COMPILE | 0.105939 | 0.209604 | 0.274258 | — | — | — |
| variant_copy_construct.test | RUN | 0.343842 | 2.264207 | 1.668429 | 0.001504 | 0.001407 | 0.001612 |
| variant_copy_construct_cx.test | COMPILE | 0.108744 | 0.244946 | 0.316014 | — | — | — |
| variant_move_construct.test | RUN | 0.320767 | 1.936164 | 1.455789 | 0.001430 | 0.001511 | 0.001528 |
| variant_move_construct_cx.test | COMPILE | 0.089986 | 0.197651 | 0.221727 | — | — | — |
| variant_value_construct.test | RUN | 0.188257 | 0.506100 | 0.610621 | 0.001254 | 0.001754 | 0.001575 |
| variant_value_construct_cx.test | COMPILE | 0.103482 | 0.233250 | 0.301231 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.189059 | 0.513479 | 0.626842 | 0.001661 | 0.001585 | 0.001540 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.103276 | 0.239694 | 0.278691 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.189579 | 0.491473 | 0.595175 | 0.001576 | 0.001700 | 0.001511 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.101943 | 0.225289 | 0.288609 | — | — | — |
| variant_copy_assign.test | RUN | 0.240449 | 1.575850 | 0.989916 | 0.001793 | 0.001722 | 0.001389 |
| variant_copy_assign_cx.test | COMPILE | 0.091534 | 0.196940 | 0.236541 | — | — | — |
| variant_move_assign.test | RUN | 0.244415 | 1.555423 | 0.965598 | 0.001621 | 0.001676 | 0.001575 |
| variant_move_assign_cx.test | COMPILE | 0.088517 | 0.194575 | 0.235976 | — | — | — |
| variant_value_assign.test | RUN | 0.189892 | 0.562196 | 0.670970 | 0.001541 | 0.001755 | 0.001252 |
| variant_value_assign_cx.test | COMPILE | 0.093797 | 0.202540 | 0.237865 | — | — | — |
| variant_emplace_index.test | RUN | 0.218715 | 0.656165 | 0.744856 | 0.001682 | 0.001716 | 0.001648 |
| variant_emplace_index_cx.test | COMPILE | 0.092435 | 0.194283 | 0.234658 | — | — | — |
| variant_emplace_type.test | RUN | 0.197260 | 0.575551 | 0.652899 | 0.001559 | 0.001440 | 0.001643 |
| variant_emplace_type_cx.test | COMPILE | 0.090281 | 0.192228 | 0.237677 | — | — | — |
| variant_swap.test | RUN | 0.202853 | 0.692352 | 0.706694 | 0.001579 | 0.001690 | 0.001380 |
| variant_eq_ne.test | RUN | 0.165282 | 0.432577 | 0.508796 | 0.001768 | 0.001577 | 0.001602 |
| variant_eq_ne_cx.test | COMPILE | 0.091457 | 0.192140 | 0.229095 | — | — | — |
| variant_lt_gt.test | RUN | 0.184139 | 0.475439 | 0.523991 | 0.001691 | 0.001691 | 0.001553 |
| variant_lt_gt_cx.test | COMPILE | 0.095255 | 0.202222 | 0.219816 | — | — | — |
| variant_destroy.test | RUN | 0.175227 | 0.471583 | 0.558330 | 0.001638 | 0.001715 | 0.001591 |
| variant_visit.test | RUN | 0.979823 | 3.668243 | 9.240687 | 0.001541 | 0.001858 | 0.001548 |
| variant_convert_construct.test | RUN | 0.216200 | 0.617939 | 0.762379 | 0.001705 | 0.001712 | 0.001601 |
| variant_subset.test | RUN | 0.211709 | 0.666325 | 0.816956 | 0.001776 | 0.001838 | 0.001595 |
| variant_valueless.test | RUN | 0.165632 | 0.439514 | 0.535204 | 0.001578 | 0.001749 | 0.001471 |
| variant_copy_construct_throw.test | RUN | 0.135142 | 0.328114 | 0.380635 | 0.001692 | 0.001826 | 0.001628 |
| variant_move_construct_throw.test | RUN | 0.137668 | 0.331827 | 0.377468 | 0.001819 | 0.001807 | 0.001477 |
| variant_convert_construct_throw.test | RUN | 0.138726 | 0.352834 | 0.397200 | 0.001584 | 0.001706 | 0.001514 |
| variant_copy_assign_throw.test | RUN | 0.133305 | 0.306182 | 0.388658 | 0.001554 | 0.001665 | 0.001562 |
| variant_move_assign_throw.test | RUN | 0.136920 | 0.324555 | 0.361072 | 0.001740 | 0.001806 | 0.001554 |
| variant_get_by_index_nx.test | RUN | 0.280922 | 1.472985 | 0.994068 | 0.001816 | 0.001578 | 0.001528 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.099994 | 0.232978 | 0.255750 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.287068 | 1.669947 | 1.041969 | 0.001618 | 0.001627 | 0.001671 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.092827 | 0.205688 | 0.232844 | — | — | — |
| variant_subset_nx.test | RUN | 0.237765 | 0.666759 | 0.814366 | 0.001780 | 0.001840 | 0.001449 |
| variant_hash.test | RUN | 0.224792 | 0.745902 | 0.748287 | 0.001680 | 0.001784 | 0.001622 |
| variant_trivial.test | RUN | 1.248341 | 4.177680 | 5.585150 | 0.001524 | 0.001915 | 0.001590 |
| variant_special.test | RUN | 1.212465 | 4.298070 | 5.851748 | 0.001853 | 0.002014 | 0.001734 |
| variant_visit_derived.test | RUN | 0.149932 | 0.384641 | 0.551287 | 0.001708 | 0.001790 | 0.001495 |
| variant_many_types.test | RUN | 1.215836 | 5.908305 | 7.970700 | 0.001441 | 0.001880 | 0.001642 |
| variant_visit_r.test | RUN | 0.493150 | 1.765838 | 3.091637 | 0.001982 | 0.001678 | 0.001636 |
| variant_derived_construct.test | COMPILE | 0.093373 | 0.189992 | 0.246048 | — | — | — |
| variant_visit_by_index.test | RUN | 0.207011 | 0.485018 | 0.672739 | 0.001417 | 0.001614 | 0.001423 |
| variant_ostream_insert.test | RUN | 0.155152 | 0.422643 | 0.491393 | 0.001621 | 0.001671 | 0.001379 |
| is_output_streamable.test | RUN | 0.184043 | 0.851520 | 0.667267 | 0.001648 | 0.001763 | 0.001629 |
| variant_json_value_from.test | RUN | 0.294062 | 0.703345 | 0.868435 | 0.001465 | 0.001824 | 0.001660 |
| variant_json_value_to.test | RUN | 0.359164 | 0.956084 | 1.168961 | 0.001745 | 0.001872 | 0.001305 |
| variant_uses_double_storage.test | COMPILE | 0.101140 | 0.213168 | 0.277451 | — | — | — |
| variant_derived_construct2.test | RUN | 0.134293 | 0.338797 | 0.401517 | 0.001472 | 0.001691 | 0.001553 |
| variant_visit_cx.test | COMPILE | 0.088159 | 0.208176 | 0.240425 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.090136 | 0.210421 | 0.224102 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.089672 | 0.205902 | 0.224551 | — | — | — |
| variant_index_type_126.test | RUN | 0.821154 | 1.944089 | 3.320140 | 0.001711 | 0.001751 | 0.001584 |
| variant_index_type_127.test | RUN | 0.828288 | 1.944730 | 3.379277 | 0.001503 | 0.001536 | 0.001506 |
| variant_index_type_128.test | RUN | 0.846005 | 1.986095 | 3.476472 | 0.001411 | 0.001824 | 0.001326 |
| variant_index_type_129.test | RUN | 0.838691 | 1.968031 | 3.444075 | 0.001718 | 0.001826 | 0.001516 |
| variant_index_type_254.test | RUN | 2.990402 | 7.212526 | 10.985899 | 0.001574 | 0.001462 | 0.001428 |
| variant_index_type_255.test | RUN | 2.911741 | 7.228447 | 11.054479 | 0.001484 | 0.001684 | 0.001616 |
| variant_index_type_256.test | RUN | 2.957663 | 7.348004 | 11.218518 | 0.001544 | 0.001705 | 0.001469 |
| variant_index_type_257.test | RUN | 3.033973 | 7.409377 | 11.185905 | 0.001709 | 0.001494 | 0.001428 |
| variant_default_construct_cx_2.test | COMPILE | 0.084454 | 0.188797 | 0.235265 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.085613 | 0.182613 | 0.220966 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.089255 | 0.191922 | 0.233848 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.089584 | 0.184521 | 0.227474 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.088132 | 0.185025 | 0.222548 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.088404 | 0.183397 | 0.202258 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.086809 | 0.142712 | 0.200581 | — | — | — |
| variant_issue_55.test | RUN | 0.122959 | 0.326495 | 0.334513 | 0.001185 | 0.001167 | 0.001158 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.957× | 0.939×, 0.975× | 1.001× |
| clang | 0.993× | 0.980×, 1.007× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001002s | 0.000910s | 0.001019s | byte equality observed |
| quick.test | 10 | 0.000987s | 0.000431s | 0.001005s | byte equality observed |
| variant_alternative.test | 10 | 0.001008s | 0.000921s | 0.001014s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001024s | 0.000923s | 0.001032s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001045s | 0.000954s | 0.001039s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001009s | 0.000905s | 0.001035s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001022s | 0.000920s | 0.001031s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001025s | 0.000913s | 0.001017s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001027s | 0.000933s | 0.001042s | byte equality observed |
| variant_default_construct.test | 10 | 0.001011s | 0.000914s | 0.001023s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001017s | 0.000944s | 0.001029s | byte equality observed |
| variant_destroy.test | 10 | 0.001025s | 0.000914s | 0.001014s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001018s | 0.000941s | 0.001028s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001014s | 0.000930s | 0.001007s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001004s | 0.000970s | 0.001017s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001078s | 0.001019s | 0.001076s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001023s | 0.000956s | 0.001030s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001065s | 0.001014s | 0.001083s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001032s | 0.000966s | 0.001035s | byte equality observed |
| variant_hash.test | 10 | 0.001014s | 0.000989s | 0.001030s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001027s | 0.000996s | 0.001022s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001028s | 0.000986s | 0.001011s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001017s | 0.000997s | 0.000979s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001024s | 0.001007s | 0.001010s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001047s | 0.000997s | 0.001021s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001032s | 0.000987s | 0.001024s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001022s | 0.000967s | 0.000996s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001021s | 0.000995s | 0.000997s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001035s | 0.001004s | 0.001012s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001023s | 0.000986s | 0.001005s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001033s | 0.001005s | 0.000999s | byte equality observed |
| variant_issue_55.test | 10 | 0.001033s | 0.001026s | 0.001018s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001056s | 0.001020s | 0.001051s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001061s | 0.001057s | 0.001056s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001021s | 0.000997s | 0.001009s | byte equality observed |
| variant_many_types.test | 10 | 0.001075s | 0.001038s | 0.001051s | byte equality observed |
| variant_move_assign.test | 10 | 0.001054s | 0.001026s | 0.001007s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001047s | 0.001011s | 0.001042s | byte equality observed |
| variant_move_construct.test | 10 | 0.001037s | 0.000999s | 0.001009s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001047s | 0.001033s | 0.001034s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001034s | 0.001034s | 0.001029s | byte equality observed |
| variant_size.test | 10 | 0.001001s | 0.000986s | 0.001012s | byte equality observed |
| variant_special.test | 10 | 0.001117s | 0.001073s | 0.001080s | byte equality observed |
| variant_subset.test | 10 | 0.001050s | 0.001057s | 0.001041s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001012s | 0.001028s | 0.001038s | byte equality observed |
| variant_swap.test | 10 | 0.001031s | 0.001012s | 0.001007s | byte equality observed |
| variant_trivial.test | 10 | 0.001079s | 0.001043s | 0.001037s | byte equality observed |
| variant_value_assign.test | 10 | 0.001023s | 0.001023s | 0.001027s | byte equality observed |
| variant_value_construct.test | 10 | 0.001001s | 0.001016s | 0.001010s | byte equality observed |
| variant_valueless.test | 10 | 0.001054s | 0.001068s | 0.001044s | byte equality observed |
| variant_visit.test | 10 | 0.001034s | 0.001024s | 0.001022s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000998s | 0.000992s | 0.001011s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001022s | 0.001008s | 0.001021s | byte equality observed |
| variant_visit_r.test | 10 | 0.001017s | 0.000981s | 0.001020s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
