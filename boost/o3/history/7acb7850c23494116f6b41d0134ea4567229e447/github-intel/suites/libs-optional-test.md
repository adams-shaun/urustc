# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.214708 | 1.336158 | 0.769770 | 0.001491 | 0.001463 | 0.001317 |
| optional_test_assign.test | RUN | 0.107289 | 0.277976 | 0.349782 | 0.001368 | 0.001402 | 0.001218 |
| optional_test_swap.test | RUN | 0.116368 | 0.345752 | 0.382650 | 0.001189 | 0.001178 | 0.001143 |
| optional_test_constexpr.test | COMPILE | 0.076826 | 0.186891 | 0.217256 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.117001 | 0.452296 | 0.369875 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.078527 | 0.179463 | 0.224307 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.123078 | 0.353141 | 0.433200 | 0.001411 | 0.001249 | 0.001306 |
| optional_test_constructors.test | RUN | 0.272810 | 1.349007 | 1.103923 | 0.001193 | 0.001392 | 0.001168 |
| optional_test_convert_from_T.test | RUN | 0.114285 | 0.288742 | 0.369913 | 0.001572 | 0.001274 | 0.001293 |
| optional_test_convert_assign.test | RUN | 0.116680 | 0.273965 | 0.361761 | 0.001300 | 0.001249 | 0.001188 |
| optional_test_empty_braces.test | RUN | 0.109767 | 0.274704 | 0.343165 | 0.001350 | 0.001459 | 0.001227 |
| optional_test_make_optional.test | RUN | 0.156520 | 0.430646 | 0.561818 | 0.001598 | 0.001157 | 0.001329 |
| optional_test_flat_map.test | RUN | 0.170667 | 0.507717 | 0.663269 | 0.001238 | 0.001411 | 0.001422 |
| optional_test_hash.test | RUN | 0.137070 | 0.414673 | 0.501785 | 0.001308 | 0.001350 | 0.001343 |
| optional_test_map.test | RUN | 0.179402 | 0.493609 | 0.679908 | 0.001416 | 0.001325 | 0.001274 |
| optional_test_tie.test | RUN | 0.121864 | 0.307059 | 0.398077 | 0.001241 | 0.001269 | 0.001381 |
| optional_test_ranges_find.test | RUN | 0.108696 | 0.262824 | 0.348142 | 0.001260 | 0.001210 | 0.001288 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.148723 | 0.794956 | 0.511902 | 0.001348 | 0.001137 | 0.001298 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.118068 | 0.340943 | 0.387560 | 0.001167 | 0.001421 | 0.001218 |
| optional_test_ref_assign_const_int.test | RUN | 0.118451 | 0.349924 | 0.394638 | 0.001494 | 0.001271 | 0.001291 |
| optional_test_ref_converting_ctor.test | RUN | 0.135838 | 0.493668 | 0.432354 | 0.001365 | 0.001314 | 0.001279 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.125748 | 0.325260 | 0.388886 | 0.001348 | 0.001194 | 0.001561 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.114871 | 0.294424 | 0.368444 | 0.001377 | 0.001160 | 0.001336 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.114265 | 0.285317 | 0.360095 | 0.001321 | 0.001019 | 0.001187 |
| optional_test_ref_portable_minimum.test | RUN | 0.418671 | 1.612238 | 1.303656 | 0.001259 | 0.001202 | 0.001106 |
| optional_test_ref_move.test | RUN | 0.130056 | 0.309807 | 0.385022 | 0.001447 | 0.001398 | 0.001324 |
| optional_test_ref_to_val.test | RUN | 0.145362 | 0.634371 | 0.528802 | 0.001177 | 0.001526 | 0.001186 |
| optional_test_inplace_factory.test | RUN | 0.153701 | 0.570166 | 0.485959 | 0.001242 | 0.001246 | 0.001175 |
| optional_test_io.test | RUN | 0.143584 | 0.635115 | 0.492727 | 0.001327 | 0.001367 | 0.001364 |
| optional_test_move.test | RUN | 0.133434 | 0.435074 | 0.432916 | 0.001228 | 0.001239 | 0.001409 |
| optional_test_noexcept_move.test | RUN | 0.082132 | 0.185822 | 0.226994 | 0.000453 | 0.000547 | 0.001401 |
| optional_test_cmp_none.test | RUN | 0.113018 | 0.301212 | 0.376026 | 0.001385 | 0.001294 | 0.001165 |
| optional_test_value_access.test | RUN | 0.142576 | 0.512002 | 0.491417 | 0.001458 | 0.001536 | 0.001308 |
| optional_test_emplace.test | RUN | 0.147399 | 0.497322 | 0.481464 | 0.001156 | 0.001171 | 0.001314 |
| optional_test_minimum_requirements.test | RUN | 0.129362 | 0.391777 | 0.437512 | 0.001334 | 0.001461 | 0.001288 |
| optional_test_msvc_bug_workaround.test | RUN | 0.114234 | 0.275095 | 0.345507 | 0.001238 | 0.001345 | 0.001358 |
| optional_test_member_T.test | RUN | 0.120309 | 0.266185 | 0.342133 | 0.001378 | 0.001400 | 0.001201 |
| optional_test_tc_base.test | RUN | 0.112352 | 0.271010 | 0.344863 | 0.001295 | 0.001189 | 0.001127 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.087998 | 0.189568 | 0.229211 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.080136 | 0.178442 | 0.223353 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.073940 | 0.168410 | 0.196719 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.099596 | 0.234470 | 0.318540 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.071461 | 0.169125 | 0.202332 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.073657 | 0.168213 | 0.208215 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.075311 | 0.170221 | 0.207384 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.072929 | 0.163986 | 0.203259 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.070952 | 0.164860 | 0.197118 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.070339 | 0.165867 | 0.203914 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.071078 | 0.168447 | 0.196943 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.121979 | 0.263153 | 0.356991 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.115595 | 0.270504 | 0.353919 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.076567 | 0.169942 | 0.202980 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.073576 | 0.171343 | 0.208095 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.071479 | 0.165858 | 0.219639 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.072552 | 0.167270 | 0.221328 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.072607 | 0.167292 | 0.213195 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.073732 | 0.166296 | 0.217130 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.071491 | 0.164396 | 0.222165 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.070088 | 0.164958 | 0.219569 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.069900 | 0.166790 | 0.228544 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.070536 | 0.169205 | 0.228197 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.098357 | 0.221954 | 0.311333 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.077571 | 0.187781 | 0.256721 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.073721 | 0.169195 | 0.213249 | — | — | — |
| optional_test_static_properties.test | RUN | 0.168231 | 0.391459 | 0.531297 | 0.001268 | 0.001150 | 0.001274 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.076212 | 0.183366 | 0.226011 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.076210 | 0.186940 | 0.228134 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.073474 | 0.178645 | 0.212828 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.087943 | 0.232104 | 0.298302 | 0.001339 | 0.001256 | 0.001022 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.088410 | 0.228891 | 0.294085 | 0.001101 | 0.000943 | 0.001283 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.086091 | 0.223837 | 0.287752 | 0.000974 | 0.001149 | 0.001273 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.093413 | 0.235187 | 0.295385 | 0.001275 | 0.000930 | 0.001382 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.061702 | 0.152647 | 0.204571 | 0.000893 | 0.000885 | 0.000867 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.043516 | 0.145634 | 0.170761 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977× | 0.999×, 0.955× | 0.994× |
| clang | 1.012× | 1.016×, 1.008× | 1.031× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000892s | 0.000855s | 0.000914s | byte equality observed |
| optional_test_assign.test | 10 | 0.000809s | 0.000818s | 0.000843s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000824s | 0.000801s | 0.000847s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000836s | 0.000840s | 0.000834s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000818s | 0.000797s | 0.000824s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000816s | 0.000801s | 0.000848s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000838s | 0.000813s | 0.000832s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000839s | 0.000834s | 0.000845s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000801s | 0.000820s | 0.000851s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000813s | 0.000818s | 0.000833s | byte equality observed |
| optional_test_hash.test | 10 | 0.000811s | 0.000840s | 0.000834s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000817s | 0.000822s | 0.000818s | byte equality observed |
| optional_test_io.test | 10 | 0.000854s | 0.000842s | 0.000851s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000821s | 0.000807s | 0.000811s | byte equality observed |
| optional_test_map.test | 10 | 0.000826s | 0.000832s | 0.000827s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000836s | 0.000801s | 0.000843s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000857s | 0.000832s | 0.000851s | byte equality observed |
| optional_test_move.test | 10 | 0.000833s | 0.000803s | 0.000846s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000829s | 0.000807s | 0.000827s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000387s | 0.000355s | 0.000807s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000816s | 0.000803s | 0.000821s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000827s | 0.000815s | 0.000847s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000815s | 0.000812s | 0.000821s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000819s | 0.000807s | 0.000805s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000818s | 0.000797s | 0.000816s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000815s | 0.000804s | 0.000808s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000830s | 0.000798s | 0.000809s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000830s | 0.000787s | 0.000804s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000834s | 0.000803s | 0.000794s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000861s | 0.000801s | 0.000839s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000835s | 0.000787s | 0.000809s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000805s | 0.000775s | 0.000820s | byte equality observed |
| optional_test_swap.test | 10 | 0.000829s | 0.000788s | 0.000807s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000820s | 0.000794s | 0.000799s | byte equality observed |
| optional_test_tie.test | 10 | 0.000838s | 0.000808s | 0.000804s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000881s | 0.000845s | 0.000848s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000790s | 0.000816s | 0.000788s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000821s | 0.000824s | 0.000793s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000812s | 0.000824s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
