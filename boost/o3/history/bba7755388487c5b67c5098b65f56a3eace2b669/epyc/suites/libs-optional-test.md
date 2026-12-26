# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.335430 | 2.025664 | 1.425974 | 0.002068 | 0.002292 | 0.002218 |
| optional_test_assign.test | RUN | 0.182957 | 0.436537 | 0.702060 | 0.002088 | 0.001926 | 0.001882 |
| optional_test_swap.test | RUN | 0.199706 | 0.533327 | 0.750563 | 0.001778 | 0.002012 | 0.001576 |
| optional_test_constexpr.test | COMPILE | 0.134238 | 0.297940 | 0.455267 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.196337 | 0.735793 | 0.734105 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.130706 | 0.290987 | 0.432172 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.211883 | 0.574033 | 0.844046 | 0.002041 | 0.002030 | 0.002044 |
| optional_test_constructors.test | RUN | 0.419407 | 2.096854 | 2.010316 | 0.002298 | 0.001648 | 0.002050 |
| optional_test_convert_from_T.test | RUN | 0.205051 | 0.456172 | 0.702768 | 0.002016 | 0.002074 | 0.001820 |
| optional_test_convert_assign.test | RUN | 0.186038 | 0.470205 | 0.691096 | 0.001830 | 0.001969 | 0.001836 |
| optional_test_empty_braces.test | RUN | 0.183980 | 0.441963 | 0.729011 | 0.002116 | 0.002090 | 0.002072 |
| optional_test_make_optional.test | RUN | 0.269736 | 0.680477 | 1.044043 | 0.001878 | 0.002030 | 0.002038 |
| optional_test_flat_map.test | RUN | 0.273479 | 0.770250 | 1.153579 | 0.002056 | 0.001924 | 0.002018 |
| optional_test_hash.test | RUN | 0.247337 | 0.647915 | 0.860257 | 0.001964 | 0.002020 | 0.002084 |
| optional_test_map.test | RUN | 0.284962 | 0.760032 | 1.231355 | 0.001897 | 0.002060 | 0.001887 |
| optional_test_tie.test | RUN | 0.206153 | 0.516721 | 0.686636 | 0.002040 | 0.001836 | 0.002264 |
| optional_test_ranges_find.test | RUN | 0.187504 | 0.428770 | 0.676712 | 0.001844 | 0.001880 | 0.001708 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.248140 | 1.255144 | 0.921143 | 0.001974 | 0.001898 | 0.001988 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.193265 | 0.543811 | 0.746004 | 0.001995 | 0.001714 | 0.001728 |
| optional_test_ref_assign_const_int.test | RUN | 0.206044 | 0.560655 | 0.718770 | 0.001777 | 0.001488 | 0.002176 |
| optional_test_ref_converting_ctor.test | RUN | 0.238101 | 0.752020 | 0.816171 | 0.001956 | 0.002255 | 0.002121 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.191349 | 0.526568 | 0.756605 | 0.001876 | 0.002045 | 0.002058 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.183879 | 0.489098 | 0.636638 | 0.001984 | 0.001732 | 0.002104 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.196933 | 0.471556 | 0.653873 | 0.001898 | 0.001835 | 0.002037 |
| optional_test_ref_portable_minimum.test | RUN | 0.685100 | 2.513181 | 2.368152 | 0.002100 | 0.001992 | 0.001928 |
| optional_test_ref_move.test | RUN | 0.199027 | 0.481262 | 0.725985 | 0.002166 | 0.002159 | 0.002100 |
| optional_test_ref_to_val.test | RUN | 0.246299 | 0.995298 | 0.983892 | 0.002008 | 0.001784 | 0.001872 |
| optional_test_inplace_factory.test | RUN | 0.237809 | 0.909631 | 0.894901 | 0.001788 | 0.001886 | 0.001922 |
| optional_test_io.test | RUN | 0.226346 | 0.973509 | 0.917405 | 0.001964 | 0.002079 | 0.001906 |
| optional_test_move.test | RUN | 0.223318 | 0.678202 | 0.809907 | 0.001725 | 0.002064 | 0.001986 |
| optional_test_noexcept_move.test | RUN | 0.139925 | 0.298593 | 0.408166 | 0.000782 | 0.000912 | 0.001956 |
| optional_test_cmp_none.test | RUN | 0.195619 | 0.486982 | 0.676662 | 0.001779 | 0.002054 | 0.002080 |
| optional_test_value_access.test | RUN | 0.230286 | 0.798602 | 0.897090 | 0.002154 | 0.001934 | 0.001830 |
| optional_test_emplace.test | RUN | 0.235271 | 0.785770 | 0.890141 | 0.001786 | 0.001504 | 0.001963 |
| optional_test_minimum_requirements.test | RUN | 0.210605 | 0.617938 | 0.833891 | 0.001686 | 0.001946 | 0.001961 |
| optional_test_msvc_bug_workaround.test | RUN | 0.193798 | 0.443354 | 0.673174 | 0.001943 | 0.001952 | 0.002126 |
| optional_test_member_T.test | RUN | 0.186973 | 0.446405 | 0.671037 | 0.002013 | 0.002012 | 0.002024 |
| optional_test_tc_base.test | RUN | 0.185663 | 0.429007 | 0.685577 | 0.001806 | 0.002032 | 0.001868 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.142119 | 0.313222 | 0.421399 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.138138 | 0.308396 | 0.437654 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.118371 | 0.275833 | 0.426593 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.174780 | 0.378759 | 0.632168 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.129095 | 0.279293 | 0.425944 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.131968 | 0.291630 | 0.410161 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.129870 | 0.281716 | 0.432173 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.132407 | 0.274225 | 0.416239 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.134323 | 0.281986 | 0.412418 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.130943 | 0.282907 | 0.411029 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.126416 | 0.288006 | 0.411191 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.208882 | 0.434214 | 0.700523 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.206271 | 0.431830 | 0.697478 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.124541 | 0.272901 | 0.407699 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.128236 | 0.290096 | 0.412084 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.124952 | 0.275939 | 0.393057 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.126122 | 0.273262 | 0.404766 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.127113 | 0.280804 | 0.413691 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.126606 | 0.287365 | 0.406458 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.127734 | 0.274428 | 0.399919 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.125028 | 0.277078 | 0.403396 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.125188 | 0.282377 | 0.416154 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.125259 | 0.288292 | 0.420360 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.173540 | 0.371029 | 0.592006 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.138526 | 0.297438 | 0.510254 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.130569 | 0.286827 | 0.429354 | — | — | — |
| optional_test_static_properties.test | RUN | 0.298277 | 0.638412 | 1.062180 | 0.001971 | 0.002123 | 0.001944 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.133278 | 0.300748 | 0.447429 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.134556 | 0.313911 | 0.464181 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.129264 | 0.295117 | 0.427163 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.156105 | 0.375389 | 0.536344 | 0.002082 | 0.002028 | 0.002088 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.156009 | 0.372243 | 0.589553 | 0.001715 | 0.001847 | 0.001840 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.155538 | 0.375780 | 0.588104 | 0.001877 | 0.001810 | 0.001679 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.156853 | 0.383085 | 0.533100 | 0.001563 | 0.001486 | 0.002108 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.102601 | 0.250750 | 0.389196 | 0.001532 | 0.001304 | 0.001484 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.072681 | 0.233844 | 0.368172 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.991×, 1.006× | 0.996× |
| clang | 1.014× | 1.015×, 1.012× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001289s | 0.001325s | 0.001290s | byte equality observed |
| optional_test_assign.test | 10 | 0.001250s | 0.001225s | 0.001239s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001188s | 0.001210s | 0.001196s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001224s | 0.001249s | 0.001215s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001199s | 0.001254s | 0.001246s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001217s | 0.001253s | 0.001196s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001220s | 0.001207s | 0.001209s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001222s | 0.001272s | 0.001262s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001210s | 0.001227s | 0.001286s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001238s | 0.001239s | 0.001233s | byte equality observed |
| optional_test_hash.test | 10 | 0.001258s | 0.001226s | 0.001260s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001245s | 0.001231s | 0.001264s | byte equality observed |
| optional_test_io.test | 10 | 0.001274s | 0.001248s | 0.001223s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001233s | 0.001185s | 0.001261s | byte equality observed |
| optional_test_map.test | 10 | 0.001236s | 0.001198s | 0.001243s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001229s | 0.001261s | 0.001265s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001236s | 0.001275s | 0.001256s | byte equality observed |
| optional_test_move.test | 10 | 0.001247s | 0.001249s | 0.001272s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001205s | 0.001219s | 0.001219s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000580s | 0.000589s | 0.001175s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001201s | 0.001249s | 0.001226s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001218s | 0.001217s | 0.001227s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001250s | 0.001168s | 0.001239s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001234s | 0.001173s | 0.001242s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001241s | 0.001181s | 0.001242s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001202s | 0.001213s | 0.001247s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001214s | 0.001193s | 0.001254s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001256s | 0.001245s | 0.001280s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001244s | 0.001293s | 0.001244s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001278s | 0.001208s | 0.001250s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001243s | 0.001232s | 0.001216s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001231s | 0.001220s | 0.001214s | byte equality observed |
| optional_test_swap.test | 10 | 0.001259s | 0.001249s | 0.001223s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001221s | 0.001224s | 0.001261s | byte equality observed |
| optional_test_tie.test | 10 | 0.001262s | 0.001204s | 0.001227s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001249s | 0.001242s | 0.001275s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001209s | 0.001255s | 0.001185s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001200s | 0.001173s | 0.001230s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001195s | 0.001196s | 0.001204s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
