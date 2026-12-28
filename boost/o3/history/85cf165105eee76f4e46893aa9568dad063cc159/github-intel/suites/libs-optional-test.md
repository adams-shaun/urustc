# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.208765 | 1.317137 | 0.769693 | 0.001235 | 0.001466 | 0.001412 |
| optional_test_assign.test | RUN | 0.101736 | 0.270459 | 0.333149 | 0.001275 | 0.001286 | 0.001333 |
| optional_test_swap.test | RUN | 0.112110 | 0.340128 | 0.382980 | 0.001126 | 0.001212 | 0.001167 |
| optional_test_constexpr.test | COMPILE | 0.073395 | 0.181179 | 0.218399 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.110495 | 0.451243 | 0.351130 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.071214 | 0.176189 | 0.209363 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.119439 | 0.348799 | 0.411443 | 0.001225 | 0.001428 | 0.001400 |
| optional_test_constructors.test | RUN | 0.250352 | 1.304267 | 1.088928 | 0.001189 | 0.001163 | 0.001453 |
| optional_test_convert_from_T.test | RUN | 0.104264 | 0.286322 | 0.362138 | 0.001118 | 0.001347 | 0.001312 |
| optional_test_convert_assign.test | RUN | 0.106800 | 0.270246 | 0.342150 | 0.001272 | 0.001228 | 0.001342 |
| optional_test_empty_braces.test | RUN | 0.098943 | 0.273256 | 0.340807 | 0.001188 | 0.001181 | 0.001334 |
| optional_test_make_optional.test | RUN | 0.147381 | 0.425761 | 0.552458 | 0.001234 | 0.001329 | 0.001309 |
| optional_test_flat_map.test | RUN | 0.158265 | 0.502136 | 0.627603 | 0.001205 | 0.001138 | 0.001348 |
| optional_test_hash.test | RUN | 0.127909 | 0.406684 | 0.467002 | 0.000849 | 0.001130 | 0.001232 |
| optional_test_map.test | RUN | 0.161537 | 0.479339 | 0.639886 | 0.001456 | 0.001064 | 0.001181 |
| optional_test_tie.test | RUN | 0.108765 | 0.309922 | 0.374382 | 0.001192 | 0.001142 | 0.001129 |
| optional_test_ranges_find.test | RUN | 0.100408 | 0.264116 | 0.330850 | 0.001089 | 0.001195 | 0.001237 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.138017 | 0.801492 | 0.493821 | 0.001093 | 0.001098 | 0.001306 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.107295 | 0.330806 | 0.366132 | 0.001370 | 0.001313 | 0.001261 |
| optional_test_ref_assign_const_int.test | RUN | 0.113977 | 0.346941 | 0.375498 | 0.001220 | 0.001195 | 0.001214 |
| optional_test_ref_converting_ctor.test | RUN | 0.126826 | 0.478561 | 0.407191 | 0.001289 | 0.001357 | 0.001240 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.108294 | 0.322109 | 0.360526 | 0.001087 | 0.001069 | 0.001322 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.098895 | 0.291553 | 0.345549 | 0.001369 | 0.001158 | 0.001283 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.104973 | 0.291238 | 0.338292 | 0.001247 | 0.001153 | 0.001319 |
| optional_test_ref_portable_minimum.test | RUN | 0.398667 | 1.591263 | 1.266950 | 0.001342 | 0.001127 | 0.001220 |
| optional_test_ref_move.test | RUN | 0.112616 | 0.305933 | 0.355613 | 0.001112 | 0.001368 | 0.001283 |
| optional_test_ref_to_val.test | RUN | 0.136005 | 0.624363 | 0.510177 | 0.001305 | 0.001138 | 0.001229 |
| optional_test_inplace_factory.test | RUN | 0.140054 | 0.580445 | 0.463616 | 0.001147 | 0.001298 | 0.001283 |
| optional_test_io.test | RUN | 0.131327 | 0.646315 | 0.480132 | 0.001162 | 0.001318 | 0.001206 |
| optional_test_move.test | RUN | 0.124559 | 0.423330 | 0.418206 | 0.001148 | 0.001176 | 0.001187 |
| optional_test_noexcept_move.test | RUN | 0.073084 | 0.182515 | 0.216774 | 0.000494 | 0.000518 | 0.001088 |
| optional_test_cmp_none.test | RUN | 0.105714 | 0.294450 | 0.351337 | 0.001213 | 0.001190 | 0.001352 |
| optional_test_value_access.test | RUN | 0.127692 | 0.510620 | 0.473625 | 0.001336 | 0.001335 | 0.001352 |
| optional_test_emplace.test | RUN | 0.130187 | 0.492739 | 0.465669 | 0.001379 | 0.001104 | 0.001417 |
| optional_test_minimum_requirements.test | RUN | 0.115563 | 0.390391 | 0.426331 | 0.001156 | 0.001202 | 0.001181 |
| optional_test_msvc_bug_workaround.test | RUN | 0.104363 | 0.264554 | 0.326567 | 0.001176 | 0.001088 | 0.001317 |
| optional_test_member_T.test | RUN | 0.102103 | 0.264779 | 0.328565 | 0.001094 | 0.001260 | 0.001108 |
| optional_test_tc_base.test | RUN | 0.101109 | 0.275993 | 0.341154 | 0.001340 | 0.001237 | 0.001222 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.074949 | 0.183306 | 0.230758 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.069201 | 0.179889 | 0.209160 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.062839 | 0.164564 | 0.192735 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.087802 | 0.232593 | 0.300780 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.063586 | 0.164683 | 0.195964 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.064190 | 0.167669 | 0.196656 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.069383 | 0.168021 | 0.200136 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.065538 | 0.161395 | 0.202277 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.063642 | 0.164009 | 0.195024 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.065671 | 0.164800 | 0.198396 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.065871 | 0.163886 | 0.196440 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.108566 | 0.264708 | 0.345744 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.111438 | 0.261891 | 0.344976 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.066351 | 0.165565 | 0.195068 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.067559 | 0.168585 | 0.203197 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.066295 | 0.162835 | 0.191169 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.066444 | 0.166086 | 0.198814 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.066809 | 0.165159 | 0.193789 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.065477 | 0.165652 | 0.202105 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.066787 | 0.164852 | 0.200615 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.065261 | 0.168657 | 0.193882 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.064947 | 0.168128 | 0.201082 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.064234 | 0.166524 | 0.198350 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.088501 | 0.211817 | 0.292318 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.070895 | 0.174471 | 0.240937 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.067737 | 0.167520 | 0.206963 | — | — | — |
| optional_test_static_properties.test | RUN | 0.155222 | 0.381041 | 0.509149 | 0.001094 | 0.001207 | 0.001294 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.069909 | 0.180700 | 0.220789 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.070531 | 0.183425 | 0.221729 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.067548 | 0.174221 | 0.209242 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.083431 | 0.224498 | 0.290100 | 0.001134 | 0.001355 | 0.001396 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.081953 | 0.228099 | 0.287306 | 0.001228 | 0.001282 | 0.001194 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.081234 | 0.228413 | 0.278488 | 0.001204 | 0.001059 | 0.001125 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.081816 | 0.232885 | 0.284765 | 0.000865 | 0.001305 | 0.000936 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.055214 | 0.148978 | 0.211807 | 0.000803 | 0.000865 | 0.000880 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.049589 | 0.143753 | 0.207350 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.999×, 1.003× | 0.995× |
| clang | 1.015× | 1.018×, 1.013× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000873s | 0.000850s | 0.000846s | byte equality observed |
| optional_test_assign.test | 10 | 0.000793s | 0.000804s | 0.000789s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000801s | 0.000784s | 0.000802s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000828s | 0.000776s | 0.000821s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000815s | 0.000789s | 0.000805s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000807s | 0.000805s | 0.000816s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000806s | 0.000829s | 0.000818s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000812s | 0.000801s | 0.000838s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000805s | 0.000798s | 0.000822s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000799s | 0.000802s | 0.000836s | byte equality observed |
| optional_test_hash.test | 10 | 0.000784s | 0.000774s | 0.000827s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000793s | 0.000786s | 0.000821s | byte equality observed |
| optional_test_io.test | 10 | 0.000804s | 0.000815s | 0.000829s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000807s | 0.000795s | 0.000802s | byte equality observed |
| optional_test_map.test | 10 | 0.000780s | 0.000834s | 0.000822s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000786s | 0.000826s | 0.000799s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000828s | 0.000840s | 0.000813s | byte equality observed |
| optional_test_move.test | 10 | 0.000787s | 0.000834s | 0.000762s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000790s | 0.000776s | 0.000788s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000364s | 0.000374s | 0.000766s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000796s | 0.000797s | 0.000793s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000791s | 0.000788s | 0.000768s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000783s | 0.000796s | 0.000779s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000818s | 0.000795s | 0.000807s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000808s | 0.000782s | 0.000811s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000796s | 0.000771s | 0.000827s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000804s | 0.000798s | 0.000814s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000822s | 0.000806s | 0.000795s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000803s | 0.000812s | 0.000790s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000842s | 0.000827s | 0.000826s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000801s | 0.000829s | 0.000813s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000781s | 0.000827s | 0.000812s | byte equality observed |
| optional_test_swap.test | 10 | 0.000818s | 0.000800s | 0.000830s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000799s | 0.000792s | 0.000819s | byte equality observed |
| optional_test_tie.test | 10 | 0.000815s | 0.000791s | 0.000798s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000834s | 0.000808s | 0.000808s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000759s | 0.000778s | 0.000752s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000769s | 0.000788s | 0.000790s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000792s | 0.000817s | 0.000761s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
