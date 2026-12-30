# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.207807 | 1.192320 | 0.679691 | 0.001589 | 0.001780 | 0.001547 |
| optional_test_assign.test | RUN | 0.110262 | 0.252338 | 0.310309 | 0.001498 | 0.001624 | 0.001679 |
| optional_test_swap.test | RUN | 0.120743 | 0.313268 | 0.329230 | 0.001584 | 0.001629 | 0.001479 |
| optional_test_constexpr.test | COMPILE | 0.079687 | 0.169334 | 0.195099 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.123184 | 0.420645 | 0.327186 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.072851 | 0.169190 | 0.197570 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.128608 | 0.331138 | 0.367155 | 0.001790 | 0.001750 | 0.001606 |
| optional_test_constructors.test | RUN | 0.255095 | 1.167357 | 1.001656 | 0.001575 | 0.001435 | 0.001656 |
| optional_test_convert_from_T.test | RUN | 0.118237 | 0.274871 | 0.338088 | 0.001749 | 0.001700 | 0.001335 |
| optional_test_convert_assign.test | RUN | 0.121854 | 0.269744 | 0.307574 | 0.001500 | 0.001419 | 0.001458 |
| optional_test_empty_braces.test | RUN | 0.113567 | 0.266265 | 0.309557 | 0.001816 | 0.001738 | 0.001775 |
| optional_test_make_optional.test | RUN | 0.160092 | 0.408363 | 0.510213 | 0.001768 | 0.001789 | 0.001444 |
| optional_test_flat_map.test | RUN | 0.172777 | 0.470372 | 0.580819 | 0.001535 | 0.001618 | 0.001470 |
| optional_test_hash.test | RUN | 0.141256 | 0.385756 | 0.431121 | 0.001498 | 0.001694 | 0.001590 |
| optional_test_map.test | RUN | 0.178900 | 0.460864 | 0.567848 | 0.001706 | 0.001396 | 0.001356 |
| optional_test_tie.test | RUN | 0.129365 | 0.288927 | 0.345685 | 0.001593 | 0.001691 | 0.001439 |
| optional_test_ranges_find.test | RUN | 0.111868 | 0.259585 | 0.305842 | 0.001544 | 0.001604 | 0.001280 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.147478 | 0.726529 | 0.441261 | 0.001606 | 0.001359 | 0.001514 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.120543 | 0.323665 | 0.344130 | 0.001498 | 0.001439 | 0.001446 |
| optional_test_ref_assign_const_int.test | RUN | 0.122965 | 0.325897 | 0.324790 | 0.001675 | 0.001528 | 0.001460 |
| optional_test_ref_converting_ctor.test | RUN | 0.137580 | 0.438577 | 0.370902 | 0.001464 | 0.001705 | 0.001515 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.120447 | 0.306132 | 0.327904 | 0.001525 | 0.001578 | 0.001604 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.113851 | 0.276117 | 0.321074 | 0.001586 | 0.001406 | 0.001655 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.115826 | 0.278648 | 0.302997 | 0.001812 | 0.001478 | 0.001401 |
| optional_test_ref_portable_minimum.test | RUN | 0.417310 | 1.460215 | 1.134645 | 0.001645 | 0.001560 | 0.001792 |
| optional_test_ref_move.test | RUN | 0.121739 | 0.284982 | 0.328236 | 0.001553 | 0.001746 | 0.001648 |
| optional_test_ref_to_val.test | RUN | 0.151664 | 0.582693 | 0.467584 | 0.001751 | 0.001624 | 0.001439 |
| optional_test_inplace_factory.test | RUN | 0.152519 | 0.520600 | 0.417300 | 0.001467 | 0.001836 | 0.001728 |
| optional_test_io.test | RUN | 0.145178 | 0.616210 | 0.444517 | 0.001532 | 0.001606 | 0.001481 |
| optional_test_move.test | RUN | 0.133554 | 0.414012 | 0.379032 | 0.001618 | 0.001193 | 0.001697 |
| optional_test_noexcept_move.test | RUN | 0.083386 | 0.190871 | 0.192504 | 0.000855 | 0.000526 | 0.001610 |
| optional_test_cmp_none.test | RUN | 0.115880 | 0.281257 | 0.306958 | 0.001570 | 0.001750 | 0.001653 |
| optional_test_value_access.test | RUN | 0.144300 | 0.478477 | 0.447366 | 0.001598 | 0.001458 | 0.001624 |
| optional_test_emplace.test | RUN | 0.143475 | 0.458974 | 0.454161 | 0.001748 | 0.001454 | 0.001476 |
| optional_test_minimum_requirements.test | RUN | 0.134916 | 0.382365 | 0.386035 | 0.001561 | 0.001668 | 0.001574 |
| optional_test_msvc_bug_workaround.test | RUN | 0.117130 | 0.258434 | 0.337219 | 0.001429 | 0.001718 | 0.001696 |
| optional_test_member_T.test | RUN | 0.115046 | 0.253551 | 0.314730 | 0.001476 | 0.001488 | 0.001349 |
| optional_test_tc_base.test | RUN | 0.117517 | 0.260586 | 0.308738 | 0.001412 | 0.001455 | 0.001694 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.086692 | 0.175030 | 0.208166 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.081107 | 0.170850 | 0.201283 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.075199 | 0.162548 | 0.185577 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.103323 | 0.216792 | 0.281706 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.073735 | 0.155844 | 0.188256 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.077350 | 0.162877 | 0.183549 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.076255 | 0.167404 | 0.194970 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.070805 | 0.154520 | 0.191324 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.075227 | 0.149252 | 0.176385 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.074825 | 0.150981 | 0.184065 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.075070 | 0.160944 | 0.182809 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.122947 | 0.247551 | 0.314394 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.122460 | 0.253829 | 0.318349 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.074327 | 0.155666 | 0.186215 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.077635 | 0.164175 | 0.195769 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.073230 | 0.154616 | 0.185896 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.075727 | 0.159291 | 0.195506 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.075682 | 0.161633 | 0.191851 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.078504 | 0.160505 | 0.194941 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.076466 | 0.156320 | 0.200369 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.074881 | 0.156553 | 0.191973 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.074494 | 0.160586 | 0.191845 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.075009 | 0.161060 | 0.193532 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.102374 | 0.212403 | 0.284579 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.082576 | 0.178053 | 0.231839 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.075645 | 0.158427 | 0.196881 | — | — | — |
| optional_test_static_properties.test | RUN | 0.178773 | 0.374333 | 0.485430 | 0.001818 | 0.001750 | 0.001616 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.080863 | 0.180325 | 0.209681 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.081836 | 0.180634 | 0.217528 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.077784 | 0.175163 | 0.202587 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.092279 | 0.228159 | 0.277820 | 0.001760 | 0.001702 | 0.001486 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.090911 | 0.225879 | 0.275529 | 0.001450 | 0.001264 | 0.001340 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.090267 | 0.225751 | 0.263822 | 0.001529 | 0.001185 | 0.001289 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.091082 | 0.231562 | 0.272885 | 0.001355 | 0.001458 | 0.001792 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.069854 | 0.187338 | 0.173089 | 0.001358 | 0.001153 | 0.001274 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.053539 | 0.181516 | 0.191627 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 1.024×, 1.004× | 1.043× |
| clang | 1.067× | 1.077×, 1.058× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000964s | 0.000973s | 0.001098s | byte equality observed |
| optional_test_assign.test | 10 | 0.000908s | 0.000908s | 0.000893s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000929s | 0.000907s | 0.000941s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000911s | 0.000912s | 0.000945s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000889s | 0.000909s | 0.001004s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000883s | 0.000932s | 0.001054s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000902s | 0.000909s | 0.001079s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000914s | 0.000937s | 0.000962s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000905s | 0.000936s | 0.000968s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000893s | 0.000903s | 0.000937s | byte equality observed |
| optional_test_hash.test | 10 | 0.000887s | 0.000923s | 0.000936s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000928s | 0.000923s | 0.000937s | byte equality observed |
| optional_test_io.test | 10 | 0.000923s | 0.000931s | 0.000894s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000897s | 0.000916s | 0.000909s | byte equality observed |
| optional_test_map.test | 10 | 0.000904s | 0.000908s | 0.000903s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000901s | 0.000907s | 0.000894s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000919s | 0.000935s | 0.000932s | byte equality observed |
| optional_test_move.test | 10 | 0.000907s | 0.000932s | 0.000913s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000899s | 0.000910s | 0.000906s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000434s | 0.000432s | 0.000902s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000890s | 0.000934s | 0.000915s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000885s | 0.000877s | 0.000910s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000890s | 0.000897s | 0.000904s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000893s | 0.000911s | 0.000906s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000894s | 0.000916s | 0.000925s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000887s | 0.000893s | 0.000885s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000903s | 0.000916s | 0.000907s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000902s | 0.000910s | 0.000931s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000905s | 0.000914s | 0.000914s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000940s | 0.000942s | 0.000934s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000891s | 0.000917s | 0.000900s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000898s | 0.000894s | 0.000887s | byte equality observed |
| optional_test_swap.test | 10 | 0.000900s | 0.000917s | 0.000907s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000891s | 0.000926s | 0.000885s | byte equality observed |
| optional_test_tie.test | 10 | 0.000895s | 0.000932s | 0.000891s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000929s | 0.000958s | 0.000930s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000869s | 0.000887s | 0.000875s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000902s | 0.000925s | 0.000906s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000877s | 0.000916s | 0.000887s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
