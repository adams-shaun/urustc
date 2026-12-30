# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.104742 | 0.208978 | 0.258644 | 0.001612 | 0.000821 | 0.001624 |
| variant_size.test | RUN | 0.183415 | 0.511896 | 0.488357 | 0.001791 | 0.001752 | 0.001515 |
| variant_alternative.test | RUN | 0.219438 | 1.656666 | 0.843764 | 0.001898 | 0.001966 | 0.001378 |
| variant_holds_alternative.test | RUN | 0.168294 | 0.395742 | 0.488176 | 0.001944 | 0.001865 | 0.001649 |
| variant_holds_alternative_cx.test | COMPILE | 0.119302 | 0.239122 | 0.270260 | — | — | — |
| variant_get_by_index.test | RUN | 0.264334 | 1.897659 | 1.053820 | 0.001808 | 0.001756 | 0.001774 |
| variant_get_by_index_cx.test | COMPILE | 0.117828 | 0.250326 | 0.285498 | — | — | — |
| variant_get_by_type.test | RUN | 0.261187 | 1.993013 | 1.145240 | 0.001744 | 0.001668 | 0.001780 |
| variant_get_by_type_cx.test | COMPILE | 0.102889 | 0.220354 | 0.256166 | — | — | — |
| variant_default_construct.test | RUN | 0.246868 | 1.490913 | 0.947892 | 0.001608 | 0.001501 | 0.001800 |
| variant_default_construct_cx.test | COMPILE | 0.118250 | 0.223943 | 0.295977 | — | — | — |
| variant_copy_construct.test | RUN | 0.380917 | 2.507269 | 1.773777 | 0.001847 | 0.001822 | 0.001734 |
| variant_copy_construct_cx.test | COMPILE | 0.119966 | 0.254865 | 0.379988 | — | — | — |
| variant_move_construct.test | RUN | 0.322817 | 2.068967 | 1.628190 | 0.001891 | 0.001970 | 0.001735 |
| variant_move_construct_cx.test | COMPILE | 0.098650 | 0.207589 | 0.259164 | — | — | — |
| variant_value_construct.test | RUN | 0.208106 | 0.561592 | 0.676632 | 0.001924 | 0.002010 | 0.001839 |
| variant_value_construct_cx.test | COMPILE | 0.117444 | 0.254175 | 0.304135 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.207456 | 0.570635 | 0.668965 | 0.001705 | 0.001429 | 0.001357 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.115011 | 0.238910 | 0.313385 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.213210 | 0.555837 | 0.660035 | 0.001962 | 0.001836 | 0.001485 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.119949 | 0.243983 | 0.310887 | — | — | — |
| variant_copy_assign.test | RUN | 0.281821 | 1.707657 | 1.059893 | 0.001739 | 0.001484 | 0.001584 |
| variant_copy_assign_cx.test | COMPILE | 0.112316 | 0.224115 | 0.250524 | — | — | — |
| variant_move_assign.test | RUN | 0.276308 | 1.696692 | 1.024665 | 0.001526 | 0.001598 | 0.001569 |
| variant_move_assign_cx.test | COMPILE | 0.101025 | 0.217489 | 0.247426 | — | — | — |
| variant_value_assign.test | RUN | 0.213558 | 0.621988 | 0.732370 | 0.001798 | 0.001700 | 0.001358 |
| variant_value_assign_cx.test | COMPILE | 0.098618 | 0.205366 | 0.267276 | — | — | — |
| variant_emplace_index.test | RUN | 0.230115 | 0.691181 | 0.788205 | 0.001532 | 0.001803 | 0.001656 |
| variant_emplace_index_cx.test | COMPILE | 0.106868 | 0.211163 | 0.261835 | — | — | — |
| variant_emplace_type.test | RUN | 0.232719 | 0.580225 | 0.711924 | 0.001828 | 0.001846 | 0.001841 |
| variant_emplace_type_cx.test | COMPILE | 0.111053 | 0.215476 | 0.266788 | — | — | — |
| variant_swap.test | RUN | 0.233059 | 0.724710 | 0.752955 | 0.001914 | 0.001971 | 0.001729 |
| variant_eq_ne.test | RUN | 0.179432 | 0.459694 | 0.517203 | 0.001624 | 0.002108 | 0.001652 |
| variant_eq_ne_cx.test | COMPILE | 0.102003 | 0.226504 | 0.229826 | — | — | — |
| variant_lt_gt.test | RUN | 0.216434 | 0.532289 | 0.572840 | 0.001787 | 0.001884 | 0.001583 |
| variant_lt_gt_cx.test | COMPILE | 0.102553 | 0.215264 | 0.255049 | — | — | — |
| variant_destroy.test | RUN | 0.188030 | 0.505430 | 0.559298 | 0.001761 | 0.001920 | 0.001714 |
| variant_visit.test | RUN | 1.049902 | 3.726759 | 9.556946 | 0.001861 | 0.001774 | 0.001458 |
| variant_convert_construct.test | RUN | 0.234043 | 0.659477 | 0.798839 | 0.001849 | 0.002017 | 0.001744 |
| variant_subset.test | RUN | 0.228935 | 0.716774 | 0.842087 | 0.001634 | 0.001614 | 0.001820 |
| variant_valueless.test | RUN | 0.176629 | 0.458755 | 0.557110 | 0.001937 | 0.001754 | 0.001636 |
| variant_copy_construct_throw.test | RUN | 0.140683 | 0.320311 | 0.416599 | 0.001901 | 0.001737 | 0.001718 |
| variant_move_construct_throw.test | RUN | 0.142476 | 0.320744 | 0.415391 | 0.001750 | 0.001654 | 0.001571 |
| variant_convert_construct_throw.test | RUN | 0.151267 | 0.345630 | 0.413758 | 0.001808 | 0.001568 | 0.001521 |
| variant_copy_assign_throw.test | RUN | 0.148470 | 0.320339 | 0.386826 | 0.001783 | 0.001914 | 0.001777 |
| variant_move_assign_throw.test | RUN | 0.137288 | 0.313599 | 0.369606 | 0.002008 | 0.001892 | 0.001731 |
| variant_get_by_index_nx.test | RUN | 0.293112 | 1.525651 | 1.024807 | 0.001530 | 0.001824 | 0.001808 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.109130 | 0.246251 | 0.272804 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.305842 | 1.718180 | 1.073530 | 0.001693 | 0.001848 | 0.001670 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.100944 | 0.191969 | 0.246525 | — | — | — |
| variant_subset_nx.test | RUN | 0.249212 | 0.694555 | 0.863709 | 0.001784 | 0.001773 | 0.001601 |
| variant_hash.test | RUN | 0.242504 | 0.773109 | 0.745490 | 0.001968 | 0.001848 | 0.001665 |
| variant_trivial.test | RUN | 1.434121 | 4.466261 | 5.695461 | 0.001617 | 0.001898 | 0.001632 |
| variant_special.test | RUN | 1.356319 | 4.864563 | 6.017408 | 0.001990 | 0.001999 | 0.001792 |
| variant_visit_derived.test | RUN | 0.174072 | 0.419018 | 0.578686 | 0.002127 | 0.001834 | 0.001626 |
| variant_many_types.test | RUN | 1.338455 | 6.076661 | 8.189184 | 0.001972 | 0.001569 | 0.001467 |
| variant_visit_r.test | RUN | 0.610014 | 1.779877 | 3.156493 | 0.001697 | 0.001920 | 0.001655 |
| variant_derived_construct.test | COMPILE | 0.106193 | 0.214252 | 0.247631 | — | — | — |
| variant_visit_by_index.test | RUN | 0.227905 | 0.556424 | 0.758028 | 0.001712 | 0.001813 | 0.001521 |
| variant_ostream_insert.test | RUN | 0.164675 | 0.462873 | 0.443178 | 0.002032 | 0.001786 | 0.001572 |
| is_output_streamable.test | RUN | 0.201591 | 0.886755 | 0.674775 | 0.001490 | 0.001753 | 0.001685 |
| variant_json_value_from.test | RUN | 0.335690 | 0.776189 | 0.857184 | 0.001998 | 0.001933 | 0.001726 |
| variant_json_value_to.test | RUN | 0.397589 | 1.003232 | 1.095477 | 0.001964 | 0.001898 | 0.001604 |
| variant_uses_double_storage.test | COMPILE | 0.116116 | 0.216985 | 0.270338 | — | — | — |
| variant_derived_construct2.test | RUN | 0.150343 | 0.374188 | 0.394465 | 0.001753 | 0.001748 | 0.001382 |
| variant_visit_cx.test | COMPILE | 0.103703 | 0.205072 | 0.243323 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.103467 | 0.223749 | 0.227605 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.105101 | 0.196733 | 0.228463 | — | — | — |
| variant_index_type_126.test | RUN | 0.936908 | 2.039959 | 3.442866 | 0.001806 | 0.001717 | 0.001324 |
| variant_index_type_127.test | RUN | 0.921589 | 2.091709 | 3.462305 | 0.001483 | 0.001794 | 0.001499 |
| variant_index_type_128.test | RUN | 0.940900 | 2.138008 | 3.547411 | 0.001561 | 0.001668 | 0.001474 |
| variant_index_type_129.test | RUN | 0.963519 | 2.094091 | 3.514104 | 0.001787 | 0.001788 | 0.001728 |
| variant_index_type_254.test | RUN | 3.288969 | 7.583021 | 11.729071 | 0.001580 | 0.001896 | 0.001754 |
| variant_index_type_255.test | RUN | 3.185798 | 7.755964 | 11.760423 | 0.001799 | 0.002042 | 0.001866 |
| variant_index_type_256.test | RUN | 3.236355 | 7.846078 | 11.935642 | 0.001786 | 0.001904 | 0.001334 |
| variant_index_type_257.test | RUN | 3.283014 | 7.995549 | 11.941117 | 0.001431 | 0.001508 | 0.001785 |
| variant_default_construct_cx_2.test | COMPILE | 0.102805 | 0.223122 | 0.226625 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.100192 | 0.215425 | 0.226867 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.106525 | 0.212011 | 0.252323 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.095859 | 0.206434 | 0.249153 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.098331 | 0.214597 | 0.251352 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.087895 | 0.203979 | 0.239302 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.081094 | 0.193679 | 0.181184 | — | — | — |
| variant_issue_55.test | RUN | 0.141327 | 0.379506 | 0.384759 | 0.001476 | 0.001384 | 0.001325 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.976× | 0.987×, 0.965× | 0.985× |
| clang | 0.967× | 0.970×, 0.963× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001076s | 0.001061s | 0.001023s | byte equality observed |
| quick.test | 10 | 0.001040s | 0.000493s | 0.001001s | byte equality observed |
| variant_alternative.test | 10 | 0.001057s | 0.001064s | 0.001004s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001070s | 0.001027s | 0.001011s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001103s | 0.001098s | 0.001022s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001049s | 0.001052s | 0.000988s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001083s | 0.001081s | 0.001026s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001056s | 0.001072s | 0.001029s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001094s | 0.001084s | 0.001040s | byte equality observed |
| variant_default_construct.test | 10 | 0.001075s | 0.001075s | 0.000998s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001045s | 0.001056s | 0.001029s | byte equality observed |
| variant_destroy.test | 10 | 0.001046s | 0.001051s | 0.001004s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001057s | 0.001058s | 0.001009s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001062s | 0.001045s | 0.001007s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001064s | 0.001048s | 0.001036s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001122s | 0.001097s | 0.001064s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001065s | 0.001063s | 0.001008s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001104s | 0.001109s | 0.001053s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001062s | 0.001042s | 0.001004s | byte equality observed |
| variant_hash.test | 10 | 0.001039s | 0.001038s | 0.001004s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001050s | 0.001047s | 0.001010s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001063s | 0.001028s | 0.001012s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001048s | 0.001041s | 0.001000s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001046s | 0.001049s | 0.000988s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001059s | 0.001035s | 0.001007s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001032s | 0.001045s | 0.001005s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001052s | 0.001017s | 0.000994s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001058s | 0.001041s | 0.001004s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001054s | 0.001025s | 0.001012s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001057s | 0.001051s | 0.001000s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001062s | 0.001058s | 0.001006s | byte equality observed |
| variant_issue_55.test | 10 | 0.001076s | 0.001056s | 0.001017s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001100s | 0.001094s | 0.001044s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001093s | 0.001094s | 0.001047s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001053s | 0.001074s | 0.001008s | byte equality observed |
| variant_many_types.test | 10 | 0.001115s | 0.001098s | 0.001046s | byte equality observed |
| variant_move_assign.test | 10 | 0.001072s | 0.001097s | 0.001014s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001068s | 0.001110s | 0.001021s | byte equality observed |
| variant_move_construct.test | 10 | 0.001056s | 0.001094s | 0.001010s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001074s | 0.001107s | 0.001029s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001074s | 0.001087s | 0.001027s | byte equality observed |
| variant_size.test | 10 | 0.001027s | 0.001068s | 0.000987s | byte equality observed |
| variant_special.test | 10 | 0.001189s | 0.001180s | 0.001084s | byte equality observed |
| variant_subset.test | 10 | 0.001081s | 0.001090s | 0.001039s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001066s | 0.001056s | 0.001004s | byte equality observed |
| variant_swap.test | 10 | 0.001055s | 0.001050s | 0.000993s | byte equality observed |
| variant_trivial.test | 10 | 0.001139s | 0.001146s | 0.001041s | byte equality observed |
| variant_value_assign.test | 10 | 0.001052s | 0.001066s | 0.000996s | byte equality observed |
| variant_value_construct.test | 10 | 0.001066s | 0.001064s | 0.001012s | byte equality observed |
| variant_valueless.test | 10 | 0.001100s | 0.001108s | 0.001040s | byte equality observed |
| variant_visit.test | 10 | 0.001062s | 0.001061s | 0.001020s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001052s | 0.001041s | 0.001001s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001054s | 0.001060s | 0.001005s | byte equality observed |
| variant_visit_r.test | 10 | 0.001078s | 0.001075s | 0.001036s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
