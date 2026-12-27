# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.337070 | 1.997012 | 1.460377 | 0.002132 | 0.002054 | 0.002217 |
| optional_test_assign.test | RUN | 0.185017 | 0.433237 | 0.698620 | 0.001919 | 0.002006 | 0.001976 |
| optional_test_swap.test | RUN | 0.203290 | 0.531885 | 0.729737 | 0.001749 | 0.001924 | 0.001738 |
| optional_test_constexpr.test | COMPILE | 0.133399 | 0.294694 | 0.452098 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.191498 | 0.704941 | 0.733315 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.130111 | 0.296346 | 0.428762 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.218949 | 0.545199 | 0.798264 | 0.002155 | 0.001900 | 0.002114 |
| optional_test_constructors.test | RUN | 0.427029 | 2.054848 | 2.010816 | 0.001876 | 0.001923 | 0.002067 |
| optional_test_convert_from_T.test | RUN | 0.195370 | 0.472869 | 0.684130 | 0.001860 | 0.001989 | 0.002044 |
| optional_test_convert_assign.test | RUN | 0.202075 | 0.426239 | 0.732022 | 0.001847 | 0.001720 | 0.001920 |
| optional_test_empty_braces.test | RUN | 0.190777 | 0.448794 | 0.684857 | 0.001870 | 0.001958 | 0.002056 |
| optional_test_make_optional.test | RUN | 0.252763 | 0.674842 | 1.040316 | 0.001824 | 0.001798 | 0.002187 |
| optional_test_flat_map.test | RUN | 0.278623 | 0.774267 | 1.144112 | 0.001940 | 0.001728 | 0.001836 |
| optional_test_hash.test | RUN | 0.232271 | 0.614510 | 0.870099 | 0.002277 | 0.001956 | 0.001920 |
| optional_test_map.test | RUN | 0.276513 | 0.756213 | 1.191184 | 0.002044 | 0.001899 | 0.002181 |
| optional_test_tie.test | RUN | 0.211969 | 0.494087 | 0.712346 | 0.001937 | 0.001812 | 0.002084 |
| optional_test_ranges_find.test | RUN | 0.188998 | 0.438442 | 0.671087 | 0.001871 | 0.001692 | 0.001843 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.240200 | 1.256846 | 0.877118 | 0.002074 | 0.001894 | 0.002046 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.203007 | 0.517555 | 0.721412 | 0.001966 | 0.001944 | 0.002091 |
| optional_test_ref_assign_const_int.test | RUN | 0.195283 | 0.552865 | 0.704242 | 0.001856 | 0.001934 | 0.002117 |
| optional_test_ref_converting_ctor.test | RUN | 0.222890 | 0.758585 | 0.803003 | 0.001948 | 0.001870 | 0.001784 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.190911 | 0.511172 | 0.716783 | 0.002124 | 0.001763 | 0.002044 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.191064 | 0.481791 | 0.662044 | 0.002070 | 0.001789 | 0.002057 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.190753 | 0.456572 | 0.665578 | 0.001841 | 0.001938 | 0.002026 |
| optional_test_ref_portable_minimum.test | RUN | 0.652049 | 2.445370 | 2.401903 | 0.001941 | 0.002011 | 0.001692 |
| optional_test_ref_move.test | RUN | 0.197392 | 0.483490 | 0.748516 | 0.001971 | 0.001908 | 0.001911 |
| optional_test_ref_to_val.test | RUN | 0.236813 | 0.987507 | 0.978788 | 0.002036 | 0.001964 | 0.002028 |
| optional_test_inplace_factory.test | RUN | 0.233799 | 0.889346 | 0.896232 | 0.001729 | 0.001817 | 0.002222 |
| optional_test_io.test | RUN | 0.227460 | 0.971643 | 0.908487 | 0.002201 | 0.001938 | 0.001979 |
| optional_test_move.test | RUN | 0.211898 | 0.669152 | 0.801518 | 0.001732 | 0.001986 | 0.002094 |
| optional_test_noexcept_move.test | RUN | 0.138825 | 0.294409 | 0.443070 | 0.000729 | 0.000820 | 0.001633 |
| optional_test_cmp_none.test | RUN | 0.193380 | 0.468229 | 0.615685 | 0.002026 | 0.001950 | 0.002094 |
| optional_test_value_access.test | RUN | 0.231113 | 0.784181 | 0.905288 | 0.001906 | 0.002131 | 0.001901 |
| optional_test_emplace.test | RUN | 0.223834 | 0.784084 | 0.932805 | 0.001810 | 0.001756 | 0.001800 |
| optional_test_minimum_requirements.test | RUN | 0.213260 | 0.610911 | 0.779022 | 0.001894 | 0.002084 | 0.001934 |
| optional_test_msvc_bug_workaround.test | RUN | 0.190061 | 0.449639 | 0.678461 | 0.001906 | 0.001945 | 0.002051 |
| optional_test_member_T.test | RUN | 0.186367 | 0.426499 | 0.669677 | 0.001729 | 0.001720 | 0.001796 |
| optional_test_tc_base.test | RUN | 0.190594 | 0.435244 | 0.637675 | 0.001738 | 0.002045 | 0.001666 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.133534 | 0.310777 | 0.475456 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.137512 | 0.292406 | 0.441728 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.118914 | 0.264878 | 0.390042 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.176521 | 0.385516 | 0.625940 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.127388 | 0.279013 | 0.399923 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.118305 | 0.278235 | 0.427112 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.121003 | 0.287071 | 0.409775 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.126533 | 0.269057 | 0.390798 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.122522 | 0.283080 | 0.400555 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.125118 | 0.269633 | 0.405220 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.122942 | 0.284111 | 0.399021 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.201192 | 0.428627 | 0.686455 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.200083 | 0.444579 | 0.679272 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.116500 | 0.272683 | 0.411769 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.119666 | 0.286376 | 0.417328 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.122116 | 0.270317 | 0.406887 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.125383 | 0.271607 | 0.422733 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.122885 | 0.281000 | 0.418992 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.125072 | 0.278396 | 0.424394 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.125470 | 0.267708 | 0.417041 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.123240 | 0.272415 | 0.419608 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.122669 | 0.284562 | 0.415594 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.122636 | 0.285772 | 0.420516 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.169572 | 0.360325 | 0.590756 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.136379 | 0.301173 | 0.488232 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.127931 | 0.287565 | 0.435691 | — | — | — |
| optional_test_static_properties.test | RUN | 0.298216 | 0.630106 | 1.098840 | 0.001756 | 0.002129 | 0.002240 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.134060 | 0.295460 | 0.448926 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.137597 | 0.316509 | 0.478511 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.132233 | 0.293562 | 0.432809 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.153409 | 0.370843 | 0.585000 | 0.001881 | 0.001738 | 0.001906 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.152810 | 0.368030 | 0.589407 | 0.001567 | 0.002004 | 0.001740 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.153280 | 0.374581 | 0.537370 | 0.001616 | 0.001693 | 0.001894 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.152707 | 0.368377 | 0.538198 | 0.001504 | 0.001496 | 0.002156 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.115914 | 0.273398 | 0.360878 | 0.001578 | 0.001500 | 0.001398 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.082270 | 0.255888 | 0.355840 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.004×, 0.999× | 1.009× |
| clang | 1.012× | 1.015×, 1.010× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001240s | 0.001266s | 0.001256s | byte equality observed |
| optional_test_assign.test | 10 | 0.001158s | 0.001193s | 0.001166s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001176s | 0.001207s | 0.001146s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001193s | 0.001184s | 0.001211s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001232s | 0.001186s | 0.001190s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001183s | 0.001179s | 0.001191s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001219s | 0.001184s | 0.001216s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001213s | 0.001175s | 0.001208s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001177s | 0.001213s | 0.001183s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001209s | 0.001155s | 0.001185s | byte equality observed |
| optional_test_hash.test | 10 | 0.001193s | 0.001215s | 0.001192s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001192s | 0.001206s | 0.001167s | byte equality observed |
| optional_test_io.test | 10 | 0.001216s | 0.001216s | 0.001245s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001202s | 0.001257s | 0.001199s | byte equality observed |
| optional_test_map.test | 10 | 0.001200s | 0.001220s | 0.001208s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001188s | 0.001201s | 0.001218s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001252s | 0.001222s | 0.001240s | byte equality observed |
| optional_test_move.test | 10 | 0.001230s | 0.001220s | 0.001249s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001199s | 0.001189s | 0.001210s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000570s | 0.000553s | 0.001153s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001190s | 0.001139s | 0.001257s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001166s | 0.001185s | 0.001177s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001173s | 0.001197s | 0.001243s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001173s | 0.001207s | 0.001197s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001184s | 0.001200s | 0.001200s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001193s | 0.001195s | 0.001262s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001204s | 0.001198s | 0.001212s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001272s | 0.001181s | 0.001235s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001230s | 0.001152s | 0.001246s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001247s | 0.001191s | 0.001247s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001219s | 0.001197s | 0.001216s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001198s | 0.001197s | 0.001207s | byte equality observed |
| optional_test_swap.test | 10 | 0.001171s | 0.001152s | 0.001202s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001176s | 0.001213s | 0.001184s | byte equality observed |
| optional_test_tie.test | 10 | 0.001223s | 0.001163s | 0.001187s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001222s | 0.001221s | 0.001218s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001154s | 0.001218s | 0.001196s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001176s | 0.001223s | 0.001154s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001152s | 0.001194s | 0.001170s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
