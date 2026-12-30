# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.222294 | 1.243013 | 0.763824 | 0.001830 | 0.002046 | 0.001940 |
| optional_test_assign.test | RUN | 0.119495 | 0.269850 | 0.335636 | 0.001995 | 0.001888 | 0.001598 |
| optional_test_swap.test | RUN | 0.128631 | 0.340778 | 0.369114 | 0.001770 | 0.001854 | 0.001392 |
| optional_test_constexpr.test | COMPILE | 0.088428 | 0.183264 | 0.214647 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.126285 | 0.439029 | 0.371304 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.082805 | 0.182052 | 0.233408 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.138378 | 0.355116 | 0.432328 | 0.001592 | 0.001750 | 0.001862 |
| optional_test_constructors.test | RUN | 0.269123 | 1.246748 | 1.083023 | 0.001913 | 0.001836 | 0.001905 |
| optional_test_convert_from_T.test | RUN | 0.131774 | 0.288480 | 0.370791 | 0.001866 | 0.001645 | 0.001830 |
| optional_test_convert_assign.test | RUN | 0.129277 | 0.293617 | 0.330705 | 0.001565 | 0.001720 | 0.001856 |
| optional_test_empty_braces.test | RUN | 0.123206 | 0.271459 | 0.337104 | 0.001825 | 0.001830 | 0.001784 |
| optional_test_make_optional.test | RUN | 0.169969 | 0.423582 | 0.545727 | 0.001734 | 0.001354 | 0.001741 |
| optional_test_flat_map.test | RUN | 0.176760 | 0.498809 | 0.626252 | 0.001627 | 0.001710 | 0.001543 |
| optional_test_hash.test | RUN | 0.154415 | 0.392342 | 0.469006 | 0.001476 | 0.001670 | 0.001688 |
| optional_test_map.test | RUN | 0.184910 | 0.488271 | 0.648610 | 0.001837 | 0.001881 | 0.001689 |
| optional_test_tie.test | RUN | 0.137237 | 0.311576 | 0.386510 | 0.001813 | 0.001728 | 0.001914 |
| optional_test_ranges_find.test | RUN | 0.123564 | 0.271869 | 0.340190 | 0.001617 | 0.001556 | 0.001561 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.159111 | 0.787856 | 0.480167 | 0.001776 | 0.001803 | 0.001853 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.133759 | 0.341514 | 0.369292 | 0.001811 | 0.001860 | 0.001498 |
| optional_test_ref_assign_const_int.test | RUN | 0.136402 | 0.350357 | 0.346059 | 0.001704 | 0.001528 | 0.002252 |
| optional_test_ref_converting_ctor.test | RUN | 0.149763 | 0.471599 | 0.401793 | 0.001597 | 0.001860 | 0.002476 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.131157 | 0.321892 | 0.371877 | 0.001842 | 0.001666 | 0.002188 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.127238 | 0.288649 | 0.348661 | 0.001854 | 0.001402 | 0.001696 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.123622 | 0.295490 | 0.371302 | 0.001722 | 0.001426 | 0.001520 |
| optional_test_ref_portable_minimum.test | RUN | 0.434206 | 1.575692 | 1.263987 | 0.001800 | 0.001868 | 0.001578 |
| optional_test_ref_move.test | RUN | 0.132889 | 0.316724 | 0.352619 | 0.001880 | 0.001832 | 0.001816 |
| optional_test_ref_to_val.test | RUN | 0.165153 | 0.636063 | 0.522524 | 0.001478 | 0.001584 | 0.001717 |
| optional_test_inplace_factory.test | RUN | 0.158577 | 0.587160 | 0.480074 | 0.001548 | 0.001572 | 0.001484 |
| optional_test_io.test | RUN | 0.154578 | 0.661373 | 0.480035 | 0.001568 | 0.001838 | 0.001446 |
| optional_test_move.test | RUN | 0.141952 | 0.453604 | 0.427167 | 0.001695 | 0.001549 | 0.001919 |
| optional_test_noexcept_move.test | RUN | 0.087313 | 0.191554 | 0.235783 | 0.000748 | 0.000923 | 0.001653 |
| optional_test_cmp_none.test | RUN | 0.127149 | 0.303103 | 0.363382 | 0.001652 | 0.001792 | 0.001702 |
| optional_test_value_access.test | RUN | 0.162486 | 0.502205 | 0.483629 | 0.002105 | 0.001665 | 0.001691 |
| optional_test_emplace.test | RUN | 0.151868 | 0.488317 | 0.502510 | 0.001916 | 0.001518 | 0.001803 |
| optional_test_minimum_requirements.test | RUN | 0.139874 | 0.394429 | 0.443057 | 0.001587 | 0.001553 | 0.001760 |
| optional_test_msvc_bug_workaround.test | RUN | 0.128005 | 0.274654 | 0.352325 | 0.001700 | 0.001825 | 0.001719 |
| optional_test_member_T.test | RUN | 0.121871 | 0.269931 | 0.339634 | 0.001923 | 0.001759 | 0.001889 |
| optional_test_tc_base.test | RUN | 0.129600 | 0.280482 | 0.314357 | 0.001597 | 0.001616 | 0.001758 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.092254 | 0.193611 | 0.229075 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.087638 | 0.192489 | 0.220623 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.083163 | 0.174146 | 0.195569 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.112216 | 0.240461 | 0.319307 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.081709 | 0.172149 | 0.201827 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.083344 | 0.173496 | 0.207704 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.079502 | 0.180756 | 0.206782 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.079737 | 0.172128 | 0.201135 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.078544 | 0.169395 | 0.198074 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.080710 | 0.168902 | 0.203039 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.080065 | 0.175965 | 0.205266 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.129263 | 0.270419 | 0.338271 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.129147 | 0.272310 | 0.339270 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.078897 | 0.168528 | 0.197198 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.081252 | 0.176768 | 0.204418 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.080424 | 0.167901 | 0.196079 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.081441 | 0.169686 | 0.208299 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.078800 | 0.171084 | 0.200241 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.080198 | 0.170599 | 0.205373 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.082645 | 0.170715 | 0.199865 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.081097 | 0.172140 | 0.190681 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.079288 | 0.163727 | 0.199377 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.082382 | 0.163040 | 0.201877 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.111471 | 0.221821 | 0.293372 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.088411 | 0.187863 | 0.252916 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.082285 | 0.169923 | 0.211332 | — | — | — |
| optional_test_static_properties.test | RUN | 0.188261 | 0.396946 | 0.509520 | 0.001827 | 0.001745 | 0.001916 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.085796 | 0.188490 | 0.229880 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.087227 | 0.195524 | 0.231855 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.083816 | 0.180217 | 0.217879 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.095253 | 0.224869 | 0.292192 | 0.001659 | 0.001147 | 0.001828 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.096145 | 0.225612 | 0.278183 | 0.001495 | 0.001548 | 0.001543 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.099566 | 0.229000 | 0.285441 | 0.001568 | 0.001550 | 0.001452 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.098497 | 0.239870 | 0.282239 | 0.001586 | 0.001438 | 0.001880 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.082577 | 0.162190 | 0.199829 | 0.001344 | 0.001259 | 0.001400 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.057910 | 0.152724 | 0.192388 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989×† | 0.987×, 0.990× | 1.109× |
| clang | 1.018× | 1.037×, 0.999× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001000s | 0.001049s | 0.000970s | byte equality observed |
| optional_test_assign.test | 10 | 0.000929s | 0.000961s | 0.000921s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000915s | 0.000938s | 0.000968s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000951s | 0.000946s | 0.000942s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000935s | 0.000940s | 0.000931s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000940s | 0.000929s | 0.000912s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000943s | 0.000947s | 0.000936s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000961s | 0.000993s | 0.000936s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000956s | 0.000942s | 0.000908s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000941s | 0.000974s | 0.000920s | byte equality observed |
| optional_test_hash.test | 10 | 0.000960s | 0.000962s | 0.000910s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000940s | 0.000953s | 0.000902s | byte equality observed |
| optional_test_io.test | 10 | 0.000946s | 0.000986s | 0.000949s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000922s | 0.000957s | 0.000921s | byte equality observed |
| optional_test_map.test | 10 | 0.000943s | 0.000937s | 0.000937s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000923s | 0.000953s | 0.000936s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000962s | 0.000987s | 0.000950s | byte equality observed |
| optional_test_move.test | 10 | 0.000935s | 0.000958s | 0.000932s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000948s | 0.000959s | 0.000906s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000447s | 0.000461s | 0.000898s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000911s | 0.000974s | 0.000916s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000930s | 0.000943s | 0.000909s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000938s | 0.000966s | 0.000917s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000935s | 0.000968s | 0.000905s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000947s | 0.000940s | 0.000901s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000953s | 0.000945s | 0.000919s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000948s | 0.000942s | 0.000946s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000946s | 0.000938s | 0.000918s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000941s | 0.000963s | 0.000902s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000981s | 0.000988s | 0.000951s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000946s | 0.000968s | 0.000930s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000931s | 0.000951s | 0.000918s | byte equality observed |
| optional_test_swap.test | 10 | 0.000938s | 0.000949s | 0.000917s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000943s | 0.000958s | 0.000934s | byte equality observed |
| optional_test_tie.test | 10 | 0.000948s | 0.000949s | 0.000939s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000970s | 0.000986s | 0.000968s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000899s | 0.000927s | 0.000921s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000941s | 0.000926s | 0.000898s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000954s | 0.000950s | 0.000932s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
