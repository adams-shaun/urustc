# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.332255 | 2.045188 | 1.419113 | 0.002072 | 0.002133 | 0.002086 |
| optional_test_assign.test | RUN | 0.187148 | 0.436360 | 0.674656 | 0.002061 | 0.001884 | 0.001780 |
| optional_test_swap.test | RUN | 0.199186 | 0.540713 | 0.745567 | 0.001787 | 0.002066 | 0.001612 |
| optional_test_constexpr.test | COMPILE | 0.132144 | 0.298541 | 0.444819 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.198532 | 0.717082 | 0.720694 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.134473 | 0.304061 | 0.436689 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.216632 | 0.567125 | 0.850262 | 0.001968 | 0.002100 | 0.001958 |
| optional_test_constructors.test | RUN | 0.436295 | 2.046469 | 2.039654 | 0.001846 | 0.001848 | 0.002003 |
| optional_test_convert_from_T.test | RUN | 0.205168 | 0.464448 | 0.702415 | 0.002064 | 0.002177 | 0.002028 |
| optional_test_convert_assign.test | RUN | 0.196232 | 0.445769 | 0.722891 | 0.001868 | 0.001944 | 0.002012 |
| optional_test_empty_braces.test | RUN | 0.184750 | 0.449044 | 0.664198 | 0.001963 | 0.002116 | 0.002033 |
| optional_test_make_optional.test | RUN | 0.270139 | 0.665861 | 1.039807 | 0.001896 | 0.001720 | 0.001927 |
| optional_test_flat_map.test | RUN | 0.289844 | 0.799928 | 1.151870 | 0.001874 | 0.001726 | 0.001903 |
| optional_test_hash.test | RUN | 0.233550 | 0.659405 | 0.878375 | 0.001808 | 0.001942 | 0.002162 |
| optional_test_map.test | RUN | 0.282835 | 0.756194 | 1.174518 | 0.002122 | 0.001683 | 0.002049 |
| optional_test_tie.test | RUN | 0.205222 | 0.489630 | 0.703983 | 0.001878 | 0.001725 | 0.002043 |
| optional_test_ranges_find.test | RUN | 0.193183 | 0.447565 | 0.681048 | 0.002050 | 0.001884 | 0.001828 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.256285 | 1.248942 | 0.891123 | 0.001871 | 0.001802 | 0.001478 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.200509 | 0.534160 | 0.729560 | 0.002040 | 0.002012 | 0.002141 |
| optional_test_ref_assign_const_int.test | RUN | 0.210068 | 0.558610 | 0.719882 | 0.001937 | 0.001983 | 0.001948 |
| optional_test_ref_converting_ctor.test | RUN | 0.235489 | 0.780341 | 0.799751 | 0.001926 | 0.002158 | 0.002090 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.201918 | 0.508414 | 0.722537 | 0.001828 | 0.001865 | 0.002020 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.196130 | 0.472411 | 0.660405 | 0.001945 | 0.001760 | 0.002113 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.194561 | 0.481188 | 0.643356 | 0.002078 | 0.001932 | 0.002030 |
| optional_test_ref_portable_minimum.test | RUN | 0.671492 | 2.472850 | 2.438189 | 0.001849 | 0.001958 | 0.001735 |
| optional_test_ref_move.test | RUN | 0.204047 | 0.483498 | 0.716338 | 0.001955 | 0.001995 | 0.001861 |
| optional_test_ref_to_val.test | RUN | 0.259561 | 1.007111 | 0.977335 | 0.001658 | 0.001835 | 0.001842 |
| optional_test_inplace_factory.test | RUN | 0.247829 | 0.920667 | 0.895452 | 0.001929 | 0.001793 | 0.002116 |
| optional_test_io.test | RUN | 0.230711 | 1.001155 | 0.907747 | 0.001809 | 0.002112 | 0.002001 |
| optional_test_move.test | RUN | 0.225657 | 0.691591 | 0.763524 | 0.001965 | 0.002086 | 0.001680 |
| optional_test_noexcept_move.test | RUN | 0.140438 | 0.300727 | 0.415910 | 0.000935 | 0.000744 | 0.001830 |
| optional_test_cmp_none.test | RUN | 0.187644 | 0.471809 | 0.683032 | 0.001771 | 0.001855 | 0.001986 |
| optional_test_value_access.test | RUN | 0.234873 | 0.786978 | 0.876373 | 0.002210 | 0.002003 | 0.002058 |
| optional_test_emplace.test | RUN | 0.243824 | 0.779082 | 0.916973 | 0.001741 | 0.001921 | 0.001691 |
| optional_test_minimum_requirements.test | RUN | 0.209869 | 0.626912 | 0.821228 | 0.002022 | 0.001769 | 0.001740 |
| optional_test_msvc_bug_workaround.test | RUN | 0.187611 | 0.431367 | 0.641318 | 0.001869 | 0.001578 | 0.001968 |
| optional_test_member_T.test | RUN | 0.182652 | 0.431690 | 0.668004 | 0.002001 | 0.001747 | 0.002051 |
| optional_test_tc_base.test | RUN | 0.190075 | 0.451677 | 0.645786 | 0.001727 | 0.002112 | 0.001685 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.143810 | 0.284034 | 0.477118 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.128024 | 0.277513 | 0.410627 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.125048 | 0.275689 | 0.367734 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.174573 | 0.385798 | 0.617460 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.123505 | 0.288850 | 0.420217 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.125691 | 0.288601 | 0.425258 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.130120 | 0.293806 | 0.432777 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.129083 | 0.277746 | 0.405951 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.124283 | 0.276014 | 0.410708 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.123637 | 0.281325 | 0.416080 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.125889 | 0.274056 | 0.403684 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.206814 | 0.462442 | 0.692094 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.205989 | 0.449849 | 0.693641 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.124832 | 0.282874 | 0.415670 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.130210 | 0.294153 | 0.416427 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.126074 | 0.278262 | 0.404872 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.127156 | 0.274390 | 0.401615 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.125628 | 0.281605 | 0.407746 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.125020 | 0.283635 | 0.408309 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.125773 | 0.283319 | 0.409330 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.124492 | 0.282704 | 0.401219 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.124048 | 0.279662 | 0.394231 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.122829 | 0.289957 | 0.407307 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.172546 | 0.372920 | 0.591808 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.138325 | 0.315146 | 0.509916 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.126702 | 0.280168 | 0.412819 | — | — | — |
| optional_test_static_properties.test | RUN | 0.296810 | 0.641993 | 1.050687 | 0.002030 | 0.002174 | 0.002088 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.129698 | 0.307669 | 0.447650 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.131101 | 0.311335 | 0.458666 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.133547 | 0.308262 | 0.436328 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.153254 | 0.369415 | 0.570655 | 0.001684 | 0.001934 | 0.001598 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.154690 | 0.382090 | 0.579487 | 0.001901 | 0.001704 | 0.001618 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.155779 | 0.386005 | 0.541019 | 0.001656 | 0.001814 | 0.001349 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.151453 | 0.379501 | 0.533349 | 0.001540 | 0.002168 | 0.001467 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.116635 | 0.240795 | 0.401902 | 0.001523 | 0.001377 | 0.001460 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.085145 | 0.257942 | 0.398975 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.994×, 0.991× | 1.023× |
| clang | 1.015× | 1.024×, 1.007× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001308s | 0.001272s | 0.001270s | byte equality observed |
| optional_test_assign.test | 10 | 0.001234s | 0.001173s | 0.001218s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001254s | 0.001177s | 0.001179s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001247s | 0.001239s | 0.001177s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001288s | 0.001194s | 0.001247s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001191s | 0.001210s | 0.001216s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001185s | 0.001205s | 0.001265s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001262s | 0.001233s | 0.001253s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001248s | 0.001214s | 0.001247s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001267s | 0.001201s | 0.001213s | byte equality observed |
| optional_test_hash.test | 10 | 0.001237s | 0.001209s | 0.001289s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001223s | 0.001221s | 0.001240s | byte equality observed |
| optional_test_io.test | 10 | 0.001248s | 0.001247s | 0.001259s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001267s | 0.001249s | 0.001263s | byte equality observed |
| optional_test_map.test | 10 | 0.001208s | 0.001261s | 0.001186s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001185s | 0.001269s | 0.001247s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001246s | 0.001233s | 0.001219s | byte equality observed |
| optional_test_move.test | 9 | 0.001232s | 0.001237s | 0.001212s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001232s | 0.001219s | 0.001229s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000567s | 0.000605s | 0.001174s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001205s | 0.001269s | 0.001201s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001230s | 0.001227s | 0.001222s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001189s | 0.001226s | 0.001226s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001210s | 0.001200s | 0.001282s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001206s | 0.001211s | 0.001208s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001219s | 0.001200s | 0.001233s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001265s | 0.001187s | 0.001217s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001230s | 0.001197s | 0.001253s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001232s | 0.001240s | 0.001231s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001259s | 0.001258s | 0.001231s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001214s | 0.001211s | 0.001197s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001239s | 0.001246s | 0.001217s | byte equality observed |
| optional_test_swap.test | 10 | 0.001213s | 0.001224s | 0.001272s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001239s | 0.001216s | 0.001241s | byte equality observed |
| optional_test_tie.test | 10 | 0.001253s | 0.001232s | 0.001251s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001249s | 0.001261s | 0.001243s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001176s | 0.001157s | 0.001183s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001184s | 0.001205s | 0.001177s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001171s | 0.001192s | 0.001188s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
