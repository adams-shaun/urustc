# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.302810 | 1.855660 | 1.034001 | 0.001824 | 0.001920 | 0.001825 |
| optional_test_assign.test | RUN | 0.155466 | 0.390021 | 0.469897 | 0.001662 | 0.001777 | 0.001658 |
| optional_test_swap.test | RUN | 0.168442 | 0.484142 | 0.513232 | 0.001499 | 0.001752 | 0.001478 |
| optional_test_constexpr.test | COMPILE | 0.111114 | 0.260965 | 0.298064 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.163908 | 0.635963 | 0.484623 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.106804 | 0.257538 | 0.296358 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.180344 | 0.497432 | 0.582448 | 0.001566 | 0.001768 | 0.001672 |
| optional_test_constructors.test | RUN | 0.374040 | 1.860132 | 1.485375 | 0.001514 | 0.001450 | 0.001704 |
| optional_test_convert_from_T.test | RUN | 0.160060 | 0.416138 | 0.501286 | 0.001669 | 0.001877 | 0.001625 |
| optional_test_convert_assign.test | RUN | 0.162472 | 0.387990 | 0.472278 | 0.001676 | 0.001440 | 0.001640 |
| optional_test_empty_braces.test | RUN | 0.158675 | 0.397045 | 0.483711 | 0.001744 | 0.001777 | 0.001730 |
| optional_test_make_optional.test | RUN | 0.224396 | 0.606822 | 0.761632 | 0.001745 | 0.001554 | 0.001726 |
| optional_test_flat_map.test | RUN | 0.241936 | 0.715432 | 0.849553 | 0.001778 | 0.001554 | 0.001604 |
| optional_test_hash.test | RUN | 0.200112 | 0.571139 | 0.632970 | 0.001306 | 0.001753 | 0.001688 |
| optional_test_map.test | RUN | 0.245874 | 0.684856 | 0.877539 | 0.001737 | 0.001741 | 0.001508 |
| optional_test_tie.test | RUN | 0.174858 | 0.443772 | 0.500528 | 0.001797 | 0.001599 | 0.001503 |
| optional_test_ranges_find.test | RUN | 0.153219 | 0.385390 | 0.445667 | 0.001570 | 0.001696 | 0.001392 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.213470 | 1.145097 | 0.666426 | 0.001736 | 0.001650 | 0.001695 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.166037 | 0.478569 | 0.505422 | 0.001666 | 0.001572 | 0.001687 |
| optional_test_ref_assign_const_int.test | RUN | 0.169015 | 0.498611 | 0.518434 | 0.001595 | 0.001827 | 0.001582 |
| optional_test_ref_converting_ctor.test | RUN | 0.199090 | 0.685496 | 0.540347 | 0.001598 | 0.001762 | 0.001480 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.163829 | 0.452041 | 0.494199 | 0.001544 | 0.001840 | 0.001640 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.159191 | 0.420943 | 0.464281 | 0.001870 | 0.001214 | 0.001612 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.159280 | 0.417746 | 0.452553 | 0.001860 | 0.001782 | 0.001603 |
| optional_test_ref_portable_minimum.test | RUN | 0.661733 | 2.248000 | 1.737777 | 0.001830 | 0.001709 | 0.001716 |
| optional_test_ref_move.test | RUN | 0.175641 | 0.435672 | 0.488862 | 0.001781 | 0.001730 | 0.001655 |
| optional_test_ref_to_val.test | RUN | 0.204571 | 0.893443 | 0.688934 | 0.001643 | 0.001536 | 0.001592 |
| optional_test_inplace_factory.test | RUN | 0.208990 | 0.812830 | 0.639686 | 0.001612 | 0.001704 | 0.001706 |
| optional_test_io.test | RUN | 0.201377 | 0.917611 | 0.671412 | 0.001686 | 0.001711 | 0.001616 |
| optional_test_move.test | RUN | 0.186197 | 0.610275 | 0.557941 | 0.001839 | 0.001839 | 0.001640 |
| optional_test_noexcept_move.test | RUN | 0.112584 | 0.252297 | 0.293090 | 0.000749 | 0.000847 | 0.001566 |
| optional_test_cmp_none.test | RUN | 0.164703 | 0.413205 | 0.480925 | 0.001668 | 0.001779 | 0.001665 |
| optional_test_value_access.test | RUN | 0.193559 | 0.720691 | 0.637326 | 0.001640 | 0.001663 | 0.001682 |
| optional_test_emplace.test | RUN | 0.195390 | 0.695024 | 0.639637 | 0.001542 | 0.001580 | 0.001717 |
| optional_test_minimum_requirements.test | RUN | 0.180270 | 0.556295 | 0.566666 | 0.001782 | 0.001850 | 0.001613 |
| optional_test_msvc_bug_workaround.test | RUN | 0.162888 | 0.388646 | 0.463106 | 0.001720 | 0.001564 | 0.001556 |
| optional_test_member_T.test | RUN | 0.154540 | 0.381871 | 0.462460 | 0.001565 | 0.001616 | 0.001604 |
| optional_test_tc_base.test | RUN | 0.157668 | 0.386299 | 0.456371 | 0.001640 | 0.001670 | 0.001674 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.118255 | 0.265983 | 0.311140 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.111991 | 0.261539 | 0.299979 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.103933 | 0.229541 | 0.271884 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.142898 | 0.329628 | 0.414757 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.104460 | 0.238105 | 0.266496 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.104925 | 0.239780 | 0.268163 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.106089 | 0.242236 | 0.272393 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.103636 | 0.237188 | 0.269862 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.103103 | 0.236350 | 0.265740 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.103768 | 0.234197 | 0.272273 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.103191 | 0.239706 | 0.269751 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.172704 | 0.382393 | 0.474287 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.169975 | 0.379475 | 0.467846 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.104270 | 0.240657 | 0.271843 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.104947 | 0.240429 | 0.277934 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.100901 | 0.232707 | 0.259557 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.103627 | 0.232804 | 0.261767 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.103070 | 0.240085 | 0.270036 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.103812 | 0.238931 | 0.268368 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.103243 | 0.236558 | 0.272210 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.102059 | 0.233472 | 0.267901 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.101087 | 0.238860 | 0.266768 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.102483 | 0.241692 | 0.264835 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.139806 | 0.315135 | 0.399202 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.111089 | 0.261206 | 0.332193 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.104783 | 0.243591 | 0.278233 | — | — | — |
| optional_test_static_properties.test | RUN | 0.236006 | 0.542503 | 0.701089 | 0.001630 | 0.001705 | 0.001675 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.109515 | 0.259120 | 0.298851 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.113169 | 0.262207 | 0.306252 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.105044 | 0.251854 | 0.285368 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.126745 | 0.325549 | 0.384618 | 0.001542 | 0.001582 | 0.001466 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.126868 | 0.326460 | 0.398548 | 0.001460 | 0.001345 | 0.001556 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.125526 | 0.326154 | 0.398074 | 0.001438 | 0.001567 | 0.001389 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.128920 | 0.333652 | 0.384388 | 0.001469 | 0.001812 | 0.001266 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.099225 | 0.189290 | 0.279294 | 0.001123 | 0.001174 | 0.001119 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.055156 | 0.200626 | 0.270609 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.999×, 0.998× | 1.018× |
| clang | 1.014× | 1.014×, 1.014× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001119s | 0.001088s | 0.001109s | byte equality observed |
| optional_test_assign.test | 10 | 0.001009s | 0.001030s | 0.001050s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001002s | 0.001045s | 0.000996s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001079s | 0.001049s | 0.001047s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001043s | 0.001020s | 0.001015s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001031s | 0.001037s | 0.001044s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001055s | 0.001067s | 0.001093s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001058s | 0.001049s | 0.001062s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001055s | 0.001052s | 0.001043s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001022s | 0.001009s | 0.001053s | byte equality observed |
| optional_test_hash.test | 10 | 0.001047s | 0.001044s | 0.001066s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001060s | 0.001054s | 0.001038s | byte equality observed |
| optional_test_io.test | 10 | 0.001066s | 0.001037s | 0.001056s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001021s | 0.001020s | 0.001046s | byte equality observed |
| optional_test_map.test | 10 | 0.001038s | 0.001028s | 0.001037s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001016s | 0.001039s | 0.001046s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001072s | 0.001074s | 0.001085s | byte equality observed |
| optional_test_move.test | 10 | 0.001036s | 0.001054s | 0.001046s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001051s | 0.001027s | 0.001030s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000480s | 0.000478s | 0.001014s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001025s | 0.001017s | 0.001059s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001040s | 0.001038s | 0.001010s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001010s | 0.001043s | 0.000998s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001044s | 0.001028s | 0.001025s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001021s | 0.001006s | 0.001073s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001017s | 0.001061s | 0.001039s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001027s | 0.001020s | 0.001048s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001038s | 0.001054s | 0.001037s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001035s | 0.001075s | 0.001025s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001089s | 0.001043s | 0.001105s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001057s | 0.001060s | 0.001047s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001014s | 0.001026s | 0.001026s | byte equality observed |
| optional_test_swap.test | 10 | 0.001051s | 0.001045s | 0.001028s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001044s | 0.001047s | 0.001003s | byte equality observed |
| optional_test_tie.test | 10 | 0.001045s | 0.001012s | 0.001041s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001075s | 0.001106s | 0.001075s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001023s | 0.001014s | 0.000987s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001027s | 0.001026s | 0.001029s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001038s | 0.001014s | 0.001032s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
