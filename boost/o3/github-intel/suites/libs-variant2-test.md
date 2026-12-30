# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.134162 | 0.309251 | 0.385004 | 0.001585 | 0.000806 | 0.001609 |
| variant_size.test | RUN | 0.233173 | 0.740838 | 0.740964 | 0.001705 | 0.001763 | 0.001670 |
| variant_alternative.test | RUN | 0.296961 | 2.461489 | 1.301193 | 0.001642 | 0.001721 | 0.001613 |
| variant_holds_alternative.test | RUN | 0.219308 | 0.557942 | 0.732091 | 0.001482 | 0.001691 | 0.001555 |
| variant_holds_alternative_cx.test | COMPILE | 0.140162 | 0.320957 | 0.408890 | — | — | — |
| variant_get_by_index.test | RUN | 0.351922 | 2.671471 | 1.587968 | 0.001858 | 0.001883 | 0.001820 |
| variant_get_by_index_cx.test | COMPILE | 0.144512 | 0.335219 | 0.424351 | — | — | — |
| variant_get_by_type.test | RUN | 0.364404 | 2.859284 | 1.723046 | 0.001785 | 0.001854 | 0.001440 |
| variant_get_by_type_cx.test | COMPILE | 0.129796 | 0.290343 | 0.356929 | — | — | — |
| variant_default_construct.test | RUN | 0.343240 | 2.082011 | 1.379846 | 0.001515 | 0.001724 | 0.001594 |
| variant_default_construct_cx.test | COMPILE | 0.142849 | 0.321972 | 0.420798 | — | — | — |
| variant_copy_construct.test | RUN | 0.539774 | 3.504495 | 2.522436 | 0.001790 | 0.001810 | 0.001714 |
| variant_copy_construct_cx.test | COMPILE | 0.163285 | 0.366854 | 0.481490 | — | — | — |
| variant_move_construct.test | RUN | 0.496000 | 3.003564 | 2.261983 | 0.001605 | 0.001618 | 0.001673 |
| variant_move_construct_cx.test | COMPILE | 0.130699 | 0.295204 | 0.365368 | — | — | — |
| variant_value_construct.test | RUN | 0.278361 | 0.743275 | 0.937230 | 0.001554 | 0.001738 | 0.001698 |
| variant_value_construct_cx.test | COMPILE | 0.146689 | 0.338013 | 0.443270 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.273723 | 0.756381 | 0.931924 | 0.001512 | 0.001806 | 0.001558 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.147210 | 0.331167 | 0.423473 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.278066 | 0.760186 | 0.933780 | 0.001696 | 0.001601 | 0.001680 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.147048 | 0.334999 | 0.437813 | — | — | — |
| variant_copy_assign.test | RUN | 0.361980 | 2.418071 | 1.515752 | 0.001750 | 0.001658 | 0.001715 |
| variant_copy_assign_cx.test | COMPILE | 0.130500 | 0.295872 | 0.356053 | — | — | — |
| variant_move_assign.test | RUN | 0.361512 | 2.418029 | 1.498826 | 0.001706 | 0.001673 | 0.001530 |
| variant_move_assign_cx.test | COMPILE | 0.129055 | 0.290916 | 0.357960 | — | — | — |
| variant_value_assign.test | RUN | 0.278328 | 0.837549 | 1.040219 | 0.001742 | 0.001755 | 0.001480 |
| variant_value_assign_cx.test | COMPILE | 0.130253 | 0.289954 | 0.361760 | — | — | — |
| variant_emplace_index.test | RUN | 0.310430 | 0.978971 | 1.146757 | 0.001558 | 0.001740 | 0.001640 |
| variant_emplace_index_cx.test | COMPILE | 0.129286 | 0.283797 | 0.345649 | — | — | — |
| variant_emplace_type.test | RUN | 0.285802 | 0.729412 | 1.012345 | 0.001732 | 0.001305 | 0.001400 |
| variant_emplace_type_cx.test | COMPILE | 0.123586 | 0.296729 | 0.351888 | — | — | — |
| variant_swap.test | RUN | 0.298373 | 0.944615 | 1.091049 | 0.001689 | 0.001766 | 0.001644 |
| variant_eq_ne.test | RUN | 0.232840 | 0.626582 | 0.786722 | 0.001555 | 0.001632 | 0.001692 |
| variant_eq_ne_cx.test | COMPILE | 0.129137 | 0.290323 | 0.337432 | — | — | — |
| variant_lt_gt.test | RUN | 0.266482 | 0.708273 | 0.828645 | 0.001754 | 0.001716 | 0.001682 |
| variant_lt_gt_cx.test | COMPILE | 0.126907 | 0.286119 | 0.361782 | — | — | — |
| variant_destroy.test | RUN | 0.246191 | 0.706491 | 0.843808 | 0.001551 | 0.001774 | 0.001704 |
| variant_visit.test | RUN | 1.472805 | 5.383371 | 14.310068 | 0.001838 | 0.001688 | 0.001718 |
| variant_convert_construct.test | RUN | 0.308377 | 0.932992 | 1.181536 | 0.001773 | 0.001725 | 0.001685 |
| variant_subset.test | RUN | 0.314561 | 0.993741 | 1.244321 | 0.001714 | 0.001765 | 0.001609 |
| variant_valueless.test | RUN | 0.237771 | 0.661219 | 0.830535 | 0.001792 | 0.001742 | 0.001754 |
| variant_copy_construct_throw.test | RUN | 0.183050 | 0.477448 | 0.577167 | 0.001437 | 0.001750 | 0.001773 |
| variant_move_construct_throw.test | RUN | 0.184837 | 0.480993 | 0.584226 | 0.001764 | 0.001836 | 0.001668 |
| variant_convert_construct_throw.test | RUN | 0.196981 | 0.526087 | 0.620326 | 0.001650 | 0.001829 | 0.001601 |
| variant_copy_assign_throw.test | RUN | 0.180530 | 0.462283 | 0.579876 | 0.001604 | 0.001790 | 0.001741 |
| variant_move_assign_throw.test | RUN | 0.182608 | 0.456768 | 0.590330 | 0.001550 | 0.001813 | 0.001678 |
| variant_get_by_index_nx.test | RUN | 0.401379 | 2.243719 | 1.538523 | 0.001615 | 0.001962 | 0.001563 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.147954 | 0.336162 | 0.422622 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.426214 | 2.559021 | 1.637758 | 0.001743 | 0.001474 | 0.001640 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.129836 | 0.297202 | 0.360202 | — | — | — |
| variant_subset_nx.test | RUN | 0.338478 | 0.988528 | 1.276397 | 0.001559 | 0.001548 | 0.001768 |
| variant_hash.test | RUN | 0.324299 | 1.137864 | 1.131674 | 0.001732 | 0.001898 | 0.001716 |
| variant_trivial.test | RUN | 1.919549 | 6.131672 | 8.331990 | 0.001762 | 0.001924 | 0.001764 |
| variant_special.test | RUN | 1.842850 | 6.565692 | 9.006078 | 0.001979 | 0.001879 | 0.001748 |
| variant_visit_derived.test | RUN | 0.219969 | 0.582087 | 0.864172 | 0.001780 | 0.001638 | 0.001692 |
| variant_many_types.test | RUN | 1.851529 | 8.499905 | 12.261191 | 0.001654 | 0.001728 | 0.001462 |
| variant_visit_r.test | RUN | 0.768219 | 2.769092 | 4.794306 | 0.001760 | 0.001612 | 0.001692 |
| variant_derived_construct.test | COMPILE | 0.137266 | 0.279537 | 0.384603 | — | — | — |
| variant_visit_by_index.test | RUN | 0.312645 | 0.736706 | 1.142760 | 0.001514 | 0.001782 | 0.001731 |
| variant_ostream_insert.test | RUN | 0.213125 | 0.632699 | 0.703733 | 0.001635 | 0.001758 | 0.001693 |
| is_output_streamable.test | RUN | 0.266414 | 1.331728 | 1.026874 | 0.001776 | 0.001808 | 0.001727 |
| variant_json_value_from.test | RUN | 0.406696 | 1.009206 | 1.320107 | 0.001831 | 0.001678 | 0.001746 |
| variant_json_value_to.test | RUN | 0.509560 | 1.424871 | 1.781671 | 0.001775 | 0.001734 | 0.001698 |
| variant_uses_double_storage.test | COMPILE | 0.140457 | 0.306836 | 0.420792 | — | — | — |
| variant_derived_construct2.test | RUN | 0.192300 | 0.505662 | 0.620982 | 0.001509 | 0.001752 | 0.001548 |
| variant_visit_cx.test | COMPILE | 0.129072 | 0.297209 | 0.359922 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.130267 | 0.299229 | 0.351992 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.132884 | 0.291214 | 0.339296 | — | — | — |
| variant_index_type_126.test | RUN | 1.120490 | 2.741750 | 5.166834 | 0.001724 | 0.001853 | 0.001565 |
| variant_index_type_127.test | RUN | 1.154012 | 2.779012 | 5.396822 | 0.001605 | 0.001778 | 0.001560 |
| variant_index_type_128.test | RUN | 1.157773 | 2.849910 | 5.386645 | 0.001642 | 0.001704 | 0.001494 |
| variant_index_type_129.test | RUN | 1.160724 | 2.808527 | 5.431275 | 0.001649 | 0.001612 | 0.001652 |
| variant_index_type_254.test | RUN | 4.173738 | 10.434876 | 16.771945 | 0.001777 | 0.001778 | 0.001744 |
| variant_index_type_255.test | RUN | 4.251926 | 10.578262 | 17.105820 | 0.001550 | 0.001572 | 0.001389 |
| variant_index_type_256.test | RUN | 4.191818 | 10.556487 | 17.094830 | 0.001541 | 0.001845 | 0.001703 |
| variant_index_type_257.test | RUN | 4.211659 | 10.624626 | 17.376497 | 0.001584 | 0.001754 | 0.001361 |
| variant_default_construct_cx_2.test | COMPILE | 0.130392 | 0.282273 | 0.370022 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.125944 | 0.290131 | 0.392162 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.128390 | 0.260744 | 0.361311 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.126888 | 0.219621 | 0.356333 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.128087 | 0.291685 | 0.325471 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.106067 | 0.285444 | 0.260521 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.116191 | 0.284163 | 0.326787 | — | — | — |
| variant_issue_55.test | RUN | 0.199382 | 0.510653 | 0.586503 | 0.001227 | 0.001166 | 0.001157 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.991×, 0.992× | 0.996× |
| clang | 0.996× | 0.993×, 0.998× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 9 | 0.001193s | 0.001200s | 0.001182s | byte equality observed |
| quick.test | 10 | 0.001166s | 0.000533s | 0.001172s | byte equality observed |
| variant_alternative.test | 10 | 0.001191s | 0.001219s | 0.001177s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001197s | 0.001215s | 0.001179s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001226s | 0.001226s | 0.001219s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001197s | 0.001215s | 0.001208s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001207s | 0.001203s | 0.001208s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001214s | 0.001203s | 0.001178s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001232s | 0.001217s | 0.001228s | byte equality observed |
| variant_default_construct.test | 10 | 0.001196s | 0.001203s | 0.001176s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001207s | 0.001191s | 0.001179s | byte equality observed |
| variant_destroy.test | 10 | 0.001187s | 0.001211s | 0.001176s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001196s | 0.001186s | 0.001209s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001215s | 0.001207s | 0.001207s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001170s | 0.001213s | 0.001190s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001257s | 0.001301s | 0.001258s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001204s | 0.001215s | 0.001194s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001262s | 0.001293s | 0.001215s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001203s | 0.001212s | 0.001197s | byte equality observed |
| variant_hash.test | 10 | 0.001196s | 0.001207s | 0.001179s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001189s | 0.001200s | 0.001202s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001194s | 0.001205s | 0.001188s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001192s | 0.001192s | 0.001198s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001194s | 0.001191s | 0.001201s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001193s | 0.001179s | 0.001171s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001202s | 0.001169s | 0.001174s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001196s | 0.001178s | 0.001179s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001193s | 0.001193s | 0.001202s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001201s | 0.001141s | 0.001191s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001194s | 0.001193s | 0.001185s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001204s | 0.001201s | 0.001195s | byte equality observed |
| variant_issue_55.test | 8 | 0.001198s | 0.001192s | 0.001221s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001237s | 0.001244s | 0.001193s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001233s | 0.001250s | 0.001206s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001199s | 0.001167s | 0.001183s | byte equality observed |
| variant_many_types.test | 10 | 0.001241s | 0.001241s | 0.001185s | byte equality observed |
| variant_move_assign.test | 10 | 0.001204s | 0.001217s | 0.001221s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001221s | 0.001228s | 0.001215s | byte equality observed |
| variant_move_construct.test | 10 | 0.001200s | 0.001211s | 0.001177s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001211s | 0.001232s | 0.001200s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001232s | 0.001210s | 0.001219s | byte equality observed |
| variant_size.test | 10 | 0.001181s | 0.001214s | 0.001198s | byte equality observed |
| variant_special.test | 10 | 0.001274s | 0.001255s | 0.001237s | byte equality observed |
| variant_subset.test | 10 | 0.001241s | 0.001220s | 0.001232s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001185s | 0.001198s | 0.001195s | byte equality observed |
| variant_swap.test | 10 | 0.001214s | 0.001214s | 0.001212s | byte equality observed |
| variant_trivial.test | 10 | 0.001234s | 0.001260s | 0.001200s | byte equality observed |
| variant_value_assign.test | 10 | 0.001201s | 0.001217s | 0.001181s | byte equality observed |
| variant_value_construct.test | 10 | 0.001196s | 0.001194s | 0.001186s | byte equality observed |
| variant_valueless.test | 10 | 0.001251s | 0.001258s | 0.001246s | byte equality observed |
| variant_visit.test | 10 | 0.001184s | 0.001220s | 0.001203s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001194s | 0.001171s | 0.001169s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001179s | 0.001185s | 0.001211s | byte equality observed |
| variant_visit_r.test | 10 | 0.001206s | 0.001210s | 0.001235s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
