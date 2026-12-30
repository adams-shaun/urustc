# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.098462 | 0.204541 | 0.250783 | 0.001683 | 0.000772 | 0.001586 |
| variant_size.test | RUN | 0.155484 | 0.534550 | 0.466393 | 0.001620 | 0.001730 | 0.001668 |
| variant_alternative.test | RUN | 0.208383 | 1.684854 | 0.910360 | 0.001421 | 0.001805 | 0.001334 |
| variant_holds_alternative.test | RUN | 0.149088 | 0.417129 | 0.553363 | 0.001398 | 0.001772 | 0.001690 |
| variant_holds_alternative_cx.test | COMPILE | 0.093548 | 0.235132 | 0.306953 | — | — | — |
| variant_get_by_index.test | RUN | 0.230944 | 1.840473 | 1.126177 | 0.001707 | 0.001834 | 0.001903 |
| variant_get_by_index_cx.test | COMPILE | 0.101733 | 0.230431 | 0.299975 | — | — | — |
| variant_get_by_type.test | RUN | 0.249603 | 1.985450 | 1.233978 | 0.001480 | 0.001928 | 0.001722 |
| variant_get_by_type_cx.test | COMPILE | 0.095489 | 0.213719 | 0.262496 | — | — | — |
| variant_default_construct.test | RUN | 0.241132 | 1.480210 | 0.968629 | 0.001666 | 0.001629 | 0.001720 |
| variant_default_construct_cx.test | COMPILE | 0.107680 | 0.217570 | 0.316795 | — | — | — |
| variant_copy_construct.test | RUN | 0.351740 | 2.515996 | 1.705291 | 0.001573 | 0.001578 | 0.001722 |
| variant_copy_construct_cx.test | COMPILE | 0.117065 | 0.289555 | 0.355119 | — | — | — |
| variant_move_construct.test | RUN | 0.337542 | 2.158387 | 1.535346 | 0.001369 | 0.001645 | 0.001735 |
| variant_move_construct_cx.test | COMPILE | 0.093754 | 0.229976 | 0.240601 | — | — | — |
| variant_value_construct.test | RUN | 0.188428 | 0.584212 | 0.637559 | 0.001245 | 0.001948 | 0.001726 |
| variant_value_construct_cx.test | COMPILE | 0.102940 | 0.250776 | 0.291654 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.183664 | 0.551633 | 0.654418 | 0.001587 | 0.001818 | 0.001640 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.102309 | 0.246300 | 0.296323 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.191603 | 0.553576 | 0.641484 | 0.001647 | 0.001698 | 0.001669 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.104034 | 0.258613 | 0.299152 | — | — | — |
| variant_copy_assign.test | RUN | 0.246645 | 1.685545 | 1.031549 | 0.001670 | 0.001866 | 0.001476 |
| variant_copy_assign_cx.test | COMPILE | 0.092403 | 0.218003 | 0.251018 | — | — | — |
| variant_move_assign.test | RUN | 0.230524 | 1.719210 | 1.037001 | 0.001418 | 0.001892 | 0.001596 |
| variant_move_assign_cx.test | COMPILE | 0.088971 | 0.213306 | 0.249273 | — | — | — |
| variant_value_assign.test | RUN | 0.186932 | 0.613741 | 0.739750 | 0.001659 | 0.001826 | 0.001636 |
| variant_value_assign_cx.test | COMPILE | 0.092880 | 0.213639 | 0.264699 | — | — | — |
| variant_emplace_index.test | RUN | 0.217502 | 0.701348 | 0.767309 | 0.001694 | 0.001382 | 0.001741 |
| variant_emplace_index_cx.test | COMPILE | 0.089236 | 0.208646 | 0.239692 | — | — | — |
| variant_emplace_type.test | RUN | 0.193948 | 0.593973 | 0.708121 | 0.001640 | 0.001822 | 0.001786 |
| variant_emplace_type_cx.test | COMPILE | 0.088765 | 0.218804 | 0.263297 | — | — | — |
| variant_swap.test | RUN | 0.196652 | 0.733506 | 0.758601 | 0.001629 | 0.001774 | 0.001854 |
| variant_eq_ne.test | RUN | 0.164370 | 0.446146 | 0.523634 | 0.001668 | 0.001817 | 0.001606 |
| variant_eq_ne_cx.test | COMPILE | 0.091271 | 0.212418 | 0.244234 | — | — | — |
| variant_lt_gt.test | RUN | 0.182834 | 0.523790 | 0.565158 | 0.001698 | 0.001828 | 0.001699 |
| variant_lt_gt_cx.test | COMPILE | 0.089482 | 0.214204 | 0.253372 | — | — | — |
| variant_destroy.test | RUN | 0.167064 | 0.495959 | 0.583133 | 0.001659 | 0.001828 | 0.001674 |
| variant_visit.test | RUN | 0.928367 | 3.905889 | 9.521087 | 0.001448 | 0.001814 | 0.001728 |
| variant_convert_construct.test | RUN | 0.205571 | 0.656276 | 0.799278 | 0.001692 | 0.001853 | 0.001642 |
| variant_subset.test | RUN | 0.216757 | 0.683478 | 0.848729 | 0.001544 | 0.001858 | 0.001572 |
| variant_valueless.test | RUN | 0.160910 | 0.466618 | 0.557079 | 0.001630 | 0.001694 | 0.001563 |
| variant_copy_construct_throw.test | RUN | 0.126485 | 0.340443 | 0.402823 | 0.001518 | 0.001784 | 0.001651 |
| variant_move_construct_throw.test | RUN | 0.129334 | 0.335711 | 0.384240 | 0.001492 | 0.001791 | 0.001804 |
| variant_convert_construct_throw.test | RUN | 0.138317 | 0.345054 | 0.431893 | 0.001668 | 0.001937 | 0.001838 |
| variant_copy_assign_throw.test | RUN | 0.120786 | 0.312901 | 0.380907 | 0.001708 | 0.001790 | 0.001628 |
| variant_move_assign_throw.test | RUN | 0.130758 | 0.321533 | 0.390160 | 0.001717 | 0.001700 | 0.001769 |
| variant_get_by_index_nx.test | RUN | 0.268356 | 1.570319 | 1.052245 | 0.001847 | 0.001877 | 0.001668 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.105260 | 0.237893 | 0.273737 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.289055 | 1.775905 | 1.095536 | 0.001798 | 0.001696 | 0.001722 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.097499 | 0.211933 | 0.243466 | — | — | — |
| variant_subset_nx.test | RUN | 0.243515 | 0.703346 | 0.838393 | 0.001762 | 0.001704 | 0.001672 |
| variant_hash.test | RUN | 0.243300 | 0.820064 | 0.703634 | 0.001763 | 0.001809 | 0.001716 |
| variant_trivial.test | RUN | 1.358066 | 4.644948 | 5.728405 | 0.001589 | 0.001884 | 0.001772 |
| variant_special.test | RUN | 1.318579 | 4.905856 | 5.990621 | 0.001984 | 0.002002 | 0.001717 |
| variant_visit_derived.test | RUN | 0.161746 | 0.410118 | 0.580091 | 0.001856 | 0.001956 | 0.001755 |
| variant_many_types.test | RUN | 1.262302 | 6.549413 | 8.263935 | 0.001790 | 0.001861 | 0.001506 |
| variant_visit_r.test | RUN | 0.526338 | 1.923234 | 3.063217 | 0.001760 | 0.001650 | 0.001822 |
| variant_derived_construct.test | COMPILE | 0.101208 | 0.204239 | 0.263834 | — | — | — |
| variant_visit_by_index.test | RUN | 0.207067 | 0.539141 | 0.728960 | 0.001406 | 0.001762 | 0.001610 |
| variant_ostream_insert.test | RUN | 0.148424 | 0.493167 | 0.509706 | 0.001395 | 0.001929 | 0.001421 |
| is_output_streamable.test | RUN | 0.179800 | 0.966121 | 0.690855 | 0.002926 | 0.001610 | 0.001621 |
| variant_json_value_from.test | RUN | 0.327095 | 0.752666 | 0.866621 | 0.001318 | 0.002028 | 0.001784 |
| variant_json_value_to.test | RUN | 0.345259 | 1.052637 | 1.192724 | 0.001700 | 0.001925 | 0.001728 |
| variant_uses_double_storage.test | COMPILE | 0.095439 | 0.221048 | 0.287437 | — | — | — |
| variant_derived_construct2.test | RUN | 0.130357 | 0.360642 | 0.404966 | 0.001089 | 0.002132 | 0.001574 |
| variant_visit_cx.test | COMPILE | 0.090832 | 0.225265 | 0.242460 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.087280 | 0.264469 | 0.256730 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.085567 | 0.214085 | 0.237583 | — | — | — |
| variant_index_type_126.test | RUN | 0.796787 | 2.078180 | 3.498226 | 0.001610 | 0.002142 | 0.001641 |
| variant_index_type_127.test | RUN | 0.800150 | 2.087891 | 3.524875 | 0.001625 | 0.001954 | 0.001480 |
| variant_index_type_128.test | RUN | 0.808745 | 2.168437 | 3.618608 | 0.001377 | 0.001711 | 0.001643 |
| variant_index_type_129.test | RUN | 0.818558 | 2.152101 | 3.511737 | 0.001651 | 0.001948 | 0.001674 |
| variant_index_type_254.test | RUN | 3.025433 | 7.689396 | 11.020841 | 0.001492 | 0.001630 | 0.001646 |
| variant_index_type_255.test | RUN | 3.004285 | 7.708523 | 11.271270 | 0.001343 | 0.001887 | 0.001353 |
| variant_index_type_256.test | RUN | 2.968000 | 7.896263 | 11.326186 | 0.001432 | 0.001691 | 0.001189 |
| variant_index_type_257.test | RUN | 2.982504 | 8.040977 | 11.329701 | 0.001485 | 0.001678 | 0.001377 |
| variant_default_construct_cx_2.test | COMPILE | 0.086557 | 0.207062 | 0.260213 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.088226 | 0.213514 | 0.232627 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.087296 | 0.192368 | 0.229779 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.087005 | 0.205030 | 0.208643 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.086949 | 0.191508 | 0.227421 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.087123 | 0.194277 | 0.224370 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.078409 | 0.162184 | 0.226868 | — | — | — |
| variant_issue_55.test | RUN | 0.115673 | 0.326994 | 0.407242 | 0.001113 | 0.001297 | 0.001091 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991×† | 1.036×, 0.945× | 1.016× |
| clang | 1.039×† | 1.013×, 1.064× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000968s | 0.001039s | 0.001006s | byte equality observed |
| quick.test | 10 | 0.000957s | 0.000492s | 0.000975s | byte equality observed |
| variant_alternative.test | 10 | 0.000947s | 0.001054s | 0.000994s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000964s | 0.001059s | 0.001015s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000991s | 0.001060s | 0.001041s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000989s | 0.001047s | 0.000989s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001002s | 0.001070s | 0.001032s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000977s | 0.001044s | 0.001022s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001011s | 0.001045s | 0.001016s | byte equality observed |
| variant_default_construct.test | 10 | 0.000991s | 0.001045s | 0.000990s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000991s | 0.001022s | 0.001012s | byte equality observed |
| variant_destroy.test | 10 | 0.000994s | 0.001023s | 0.001011s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001013s | 0.001045s | 0.001020s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000998s | 0.001039s | 0.001003s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001002s | 0.001038s | 0.001030s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001045s | 0.001100s | 0.001066s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001001s | 0.001053s | 0.000993s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001033s | 0.001079s | 0.001044s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001022s | 0.001038s | 0.001017s | byte equality observed |
| variant_hash.test | 10 | 0.000997s | 0.001035s | 0.001000s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000991s | 0.001035s | 0.001013s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001008s | 0.001046s | 0.001014s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000994s | 0.001034s | 0.001025s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000994s | 0.001025s | 0.001012s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001002s | 0.001020s | 0.001007s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001005s | 0.001035s | 0.001011s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000991s | 0.001006s | 0.000995s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000989s | 0.001014s | 0.001019s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000990s | 0.001030s | 0.001008s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000989s | 0.001010s | 0.001022s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001002s | 0.001001s | 0.000989s | byte equality observed |
| variant_issue_55.test | 10 | 0.001012s | 0.001023s | 0.001030s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001043s | 0.001056s | 0.001023s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001027s | 0.001066s | 0.001032s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000995s | 0.001005s | 0.000999s | byte equality observed |
| variant_many_types.test | 10 | 0.001037s | 0.001039s | 0.001048s | byte equality observed |
| variant_move_assign.test | 10 | 0.001010s | 0.001014s | 0.000993s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001023s | 0.001045s | 0.001035s | byte equality observed |
| variant_move_construct.test | 10 | 0.001017s | 0.001018s | 0.001028s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001027s | 0.001065s | 0.001043s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001034s | 0.001046s | 0.001037s | byte equality observed |
| variant_size.test | 10 | 0.001004s | 0.001033s | 0.001008s | byte equality observed |
| variant_special.test | 10 | 0.001107s | 0.001096s | 0.001085s | byte equality observed |
| variant_subset.test | 10 | 0.001028s | 0.001045s | 0.001033s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001017s | 0.001039s | 0.000997s | byte equality observed |
| variant_swap.test | 10 | 0.000993s | 0.001028s | 0.001021s | byte equality observed |
| variant_trivial.test | 10 | 0.001084s | 0.001086s | 0.001015s | byte equality observed |
| variant_value_assign.test | 10 | 0.001008s | 0.001016s | 0.001015s | byte equality observed |
| variant_value_construct.test | 10 | 0.001022s | 0.001043s | 0.000986s | byte equality observed |
| variant_valueless.test | 10 | 0.001027s | 0.001066s | 0.001024s | byte equality observed |
| variant_visit.test | 10 | 0.001028s | 0.001033s | 0.001028s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000978s | 0.000998s | 0.000991s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001010s | 0.001012s | 0.000994s | byte equality observed |
| variant_visit_r.test | 10 | 0.001031s | 0.001035s | 0.001024s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
