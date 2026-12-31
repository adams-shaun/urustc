# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.335965 | 1.995604 | 1.374287 | 0.002090 | 0.001906 | 0.001962 |
| optional_test_assign.test | RUN | 0.179557 | 0.433011 | 0.682460 | 0.001785 | 0.001934 | 0.001829 |
| optional_test_swap.test | RUN | 0.188681 | 0.528815 | 0.732876 | 0.001570 | 0.001962 | 0.001865 |
| optional_test_constexpr.test | COMPILE | 0.127917 | 0.295340 | 0.446409 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.190619 | 0.716050 | 0.675989 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.124310 | 0.288111 | 0.408706 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.200917 | 0.563071 | 0.830852 | 0.001960 | 0.002071 | 0.001961 |
| optional_test_constructors.test | RUN | 0.420134 | 2.091660 | 2.010293 | 0.002022 | 0.001824 | 0.002042 |
| optional_test_convert_from_T.test | RUN | 0.179418 | 0.445285 | 0.707136 | 0.001876 | 0.001926 | 0.001751 |
| optional_test_convert_assign.test | RUN | 0.195904 | 0.456329 | 0.673974 | 0.001762 | 0.001512 | 0.001988 |
| optional_test_empty_braces.test | RUN | 0.184448 | 0.443201 | 0.710997 | 0.002076 | 0.002077 | 0.001883 |
| optional_test_make_optional.test | RUN | 0.258514 | 0.680132 | 1.042099 | 0.001438 | 0.002031 | 0.001746 |
| optional_test_flat_map.test | RUN | 0.265579 | 0.777231 | 1.155051 | 0.001543 | 0.001936 | 0.002016 |
| optional_test_hash.test | RUN | 0.226406 | 0.641364 | 0.829912 | 0.001808 | 0.002101 | 0.001976 |
| optional_test_map.test | RUN | 0.277977 | 0.770481 | 1.174339 | 0.001800 | 0.002032 | 0.001862 |
| optional_test_tie.test | RUN | 0.196993 | 0.497754 | 0.712422 | 0.001706 | 0.001823 | 0.001802 |
| optional_test_ranges_find.test | RUN | 0.178607 | 0.443045 | 0.637080 | 0.001798 | 0.001856 | 0.001954 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.240287 | 1.279093 | 0.922473 | 0.001936 | 0.001768 | 0.002040 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.197426 | 0.544005 | 0.705320 | 0.001900 | 0.001536 | 0.001866 |
| optional_test_ref_assign_const_int.test | RUN | 0.196865 | 0.551489 | 0.723620 | 0.001656 | 0.001734 | 0.001849 |
| optional_test_ref_converting_ctor.test | RUN | 0.228835 | 0.774038 | 0.731873 | 0.001862 | 0.002178 | 0.001928 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.193725 | 0.512122 | 0.673429 | 0.002026 | 0.001646 | 0.002086 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.183641 | 0.461718 | 0.691112 | 0.001815 | 0.001820 | 0.001936 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.180527 | 0.470310 | 0.632469 | 0.001834 | 0.001835 | 0.001976 |
| optional_test_ref_portable_minimum.test | RUN | 0.754082 | 2.458292 | 2.356466 | 0.002096 | 0.001970 | 0.001702 |
| optional_test_ref_move.test | RUN | 0.199513 | 0.483730 | 0.684963 | 0.002008 | 0.002070 | 0.002016 |
| optional_test_ref_to_val.test | RUN | 0.236536 | 0.976933 | 0.960815 | 0.002038 | 0.001804 | 0.001810 |
| optional_test_inplace_factory.test | RUN | 0.228113 | 0.902421 | 0.885655 | 0.001828 | 0.002094 | 0.001734 |
| optional_test_io.test | RUN | 0.223931 | 0.960437 | 0.886396 | 0.001754 | 0.001946 | 0.001711 |
| optional_test_move.test | RUN | 0.209947 | 0.664437 | 0.792000 | 0.001866 | 0.002055 | 0.001956 |
| optional_test_noexcept_move.test | RUN | 0.130396 | 0.296348 | 0.402630 | 0.000886 | 0.000913 | 0.001664 |
| optional_test_cmp_none.test | RUN | 0.186461 | 0.484056 | 0.635699 | 0.001845 | 0.001950 | 0.002076 |
| optional_test_value_access.test | RUN | 0.218271 | 0.791630 | 0.900237 | 0.001802 | 0.002082 | 0.001875 |
| optional_test_emplace.test | RUN | 0.225674 | 0.791253 | 0.915285 | 0.001989 | 0.001876 | 0.001837 |
| optional_test_minimum_requirements.test | RUN | 0.204201 | 0.638969 | 0.754677 | 0.001626 | 0.002180 | 0.002063 |
| optional_test_msvc_bug_workaround.test | RUN | 0.181648 | 0.432460 | 0.657989 | 0.001660 | 0.001731 | 0.002078 |
| optional_test_member_T.test | RUN | 0.182551 | 0.432219 | 0.677261 | 0.001730 | 0.001730 | 0.001961 |
| optional_test_tc_base.test | RUN | 0.180079 | 0.441767 | 0.688565 | 0.001720 | 0.001994 | 0.001868 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.136157 | 0.310706 | 0.413179 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.129986 | 0.305088 | 0.390917 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.112390 | 0.283401 | 0.371462 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.166194 | 0.391107 | 0.622122 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.120326 | 0.282284 | 0.420818 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.120252 | 0.284543 | 0.397993 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.122448 | 0.285938 | 0.427038 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.120329 | 0.276181 | 0.394347 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.118722 | 0.277102 | 0.405257 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.120983 | 0.275655 | 0.403712 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.119967 | 0.285863 | 0.404064 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.198274 | 0.436614 | 0.680850 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.198299 | 0.436434 | 0.661969 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.117313 | 0.272833 | 0.411432 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.119577 | 0.288030 | 0.409906 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.118897 | 0.272209 | 0.388877 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.124293 | 0.273225 | 0.396353 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.121239 | 0.279410 | 0.413627 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.121867 | 0.283568 | 0.409003 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.120997 | 0.271781 | 0.399583 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.117583 | 0.274288 | 0.402424 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.116472 | 0.274329 | 0.396983 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.120012 | 0.284613 | 0.396879 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.165931 | 0.358740 | 0.584182 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.128382 | 0.303618 | 0.482232 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.121266 | 0.277403 | 0.419245 | — | — | — |
| optional_test_static_properties.test | RUN | 0.281109 | 0.636723 | 1.059943 | 0.001907 | 0.001892 | 0.001961 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.129032 | 0.299057 | 0.444740 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.128448 | 0.305397 | 0.434696 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.122205 | 0.295425 | 0.423252 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.143100 | 0.369467 | 0.575850 | 0.001844 | 0.001800 | 0.001868 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.144630 | 0.375038 | 0.570435 | 0.001586 | 0.001794 | 0.001455 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.144677 | 0.360207 | 0.530050 | 0.001593 | 0.001718 | 0.001430 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.140722 | 0.379413 | 0.518176 | 0.001880 | 0.002117 | 0.002030 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.116629 | 0.260544 | 0.351505 | 0.001350 | 0.001501 | 0.001387 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.060649 | 0.213526 | 0.330580 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.011×, 0.987× | 1.008× |
| clang | 1.005× | 1.007×, 1.002× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001278s | 0.001278s | 0.001294s | byte equality observed |
| optional_test_assign.test | 10 | 0.001161s | 0.001206s | 0.001247s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001161s | 0.001184s | 0.001163s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001241s | 0.001275s | 0.001181s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001196s | 0.001198s | 0.001229s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001181s | 0.001203s | 0.001206s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001189s | 0.001236s | 0.001215s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001236s | 0.001237s | 0.001220s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001229s | 0.001197s | 0.001181s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001185s | 0.001198s | 0.001179s | byte equality observed |
| optional_test_hash.test | 10 | 0.001234s | 0.001215s | 0.001205s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001219s | 0.001224s | 0.001184s | byte equality observed |
| optional_test_io.test | 10 | 0.001214s | 0.001219s | 0.001229s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001214s | 0.001260s | 0.001237s | byte equality observed |
| optional_test_map.test | 10 | 0.001211s | 0.001202s | 0.001200s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001194s | 0.001172s | 0.001207s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001260s | 0.001253s | 0.001231s | byte equality observed |
| optional_test_move.test | 10 | 0.001252s | 0.001255s | 0.001182s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001203s | 0.001204s | 0.001151s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000567s | 0.000570s | 0.001194s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001178s | 0.001168s | 0.001173s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001170s | 0.001176s | 0.001170s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001200s | 0.001223s | 0.001230s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001247s | 0.001234s | 0.001201s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001245s | 0.001225s | 0.001217s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001177s | 0.001236s | 0.001214s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001222s | 0.001168s | 0.001201s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001216s | 0.001180s | 0.001201s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001238s | 0.001246s | 0.001196s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001238s | 0.001234s | 0.001196s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001210s | 0.001203s | 0.001229s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001208s | 0.001185s | 0.001236s | byte equality observed |
| optional_test_swap.test | 10 | 0.001197s | 0.001209s | 0.001231s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001208s | 0.001228s | 0.001206s | byte equality observed |
| optional_test_tie.test | 10 | 0.001175s | 0.001234s | 0.001188s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001232s | 0.001224s | 0.001209s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001203s | 0.001147s | 0.001234s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001177s | 0.001173s | 0.001139s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001187s | 0.001128s | 0.001170s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
