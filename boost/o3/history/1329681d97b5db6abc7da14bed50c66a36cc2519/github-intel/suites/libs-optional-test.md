# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.213407 | 1.314966 | 0.767600 | 0.001296 | 0.001320 | 0.001283 |
| optional_test_assign.test | RUN | 0.105610 | 0.269704 | 0.331879 | 0.001271 | 0.001290 | 0.001275 |
| optional_test_swap.test | RUN | 0.117112 | 0.338177 | 0.373896 | 0.001217 | 0.001109 | 0.001059 |
| optional_test_constexpr.test | COMPILE | 0.076558 | 0.179434 | 0.215066 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.114829 | 0.451110 | 0.365310 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.071424 | 0.175163 | 0.213329 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.122963 | 0.346046 | 0.408031 | 0.001233 | 0.001250 | 0.001191 |
| optional_test_constructors.test | RUN | 0.250401 | 1.301825 | 1.086246 | 0.001222 | 0.001217 | 0.001108 |
| optional_test_convert_from_T.test | RUN | 0.111390 | 0.284566 | 0.366147 | 0.001405 | 0.001295 | 0.001105 |
| optional_test_convert_assign.test | RUN | 0.110525 | 0.267717 | 0.337416 | 0.001096 | 0.001109 | 0.001115 |
| optional_test_empty_braces.test | RUN | 0.105286 | 0.272660 | 0.340295 | 0.001183 | 0.001198 | 0.001121 |
| optional_test_make_optional.test | RUN | 0.147471 | 0.420337 | 0.551196 | 0.001342 | 0.001209 | 0.001103 |
| optional_test_flat_map.test | RUN | 0.164844 | 0.494914 | 0.618685 | 0.001194 | 0.001062 | 0.001198 |
| optional_test_hash.test | RUN | 0.136227 | 0.398270 | 0.462335 | 0.001021 | 0.001079 | 0.001129 |
| optional_test_map.test | RUN | 0.169892 | 0.473044 | 0.631382 | 0.001067 | 0.001113 | 0.001148 |
| optional_test_tie.test | RUN | 0.116419 | 0.309136 | 0.348609 | 0.001191 | 0.001127 | 0.001101 |
| optional_test_ranges_find.test | RUN | 0.106756 | 0.266427 | 0.331875 | 0.001192 | 0.001262 | 0.001096 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.147459 | 0.797556 | 0.478380 | 0.001155 | 0.001196 | 0.001213 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.114792 | 0.329376 | 0.365803 | 0.001360 | 0.001333 | 0.001105 |
| optional_test_ref_assign_const_int.test | RUN | 0.115907 | 0.341377 | 0.370597 | 0.001177 | 0.001099 | 0.001102 |
| optional_test_ref_converting_ctor.test | RUN | 0.136275 | 0.486305 | 0.410290 | 0.001326 | 0.001162 | 0.001143 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.114623 | 0.316787 | 0.366814 | 0.001149 | 0.001265 | 0.001182 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.110101 | 0.290305 | 0.333347 | 0.001321 | 0.001164 | 0.001036 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.108345 | 0.278877 | 0.328737 | 0.001145 | 0.001163 | 0.001101 |
| optional_test_ref_portable_minimum.test | RUN | 0.415167 | 1.610301 | 1.248657 | 0.001333 | 0.001442 | 0.001110 |
| optional_test_ref_move.test | RUN | 0.119830 | 0.304588 | 0.366857 | 0.001345 | 0.001165 | 0.001186 |
| optional_test_ref_to_val.test | RUN | 0.146723 | 0.617893 | 0.508590 | 0.001472 | 0.001256 | 0.001161 |
| optional_test_inplace_factory.test | RUN | 0.145514 | 0.577545 | 0.465485 | 0.001205 | 0.001210 | 0.001098 |
| optional_test_io.test | RUN | 0.141895 | 0.640280 | 0.471759 | 0.001212 | 0.001282 | 0.001230 |
| optional_test_move.test | RUN | 0.129726 | 0.422262 | 0.419583 | 0.001428 | 0.001093 | 0.001025 |
| optional_test_noexcept_move.test | RUN | 0.078762 | 0.179788 | 0.218689 | 0.000516 | 0.000516 | 0.000966 |
| optional_test_cmp_none.test | RUN | 0.111412 | 0.287726 | 0.349520 | 0.001248 | 0.001046 | 0.001146 |
| optional_test_value_access.test | RUN | 0.138350 | 0.505638 | 0.464420 | 0.001286 | 0.001212 | 0.001114 |
| optional_test_emplace.test | RUN | 0.135391 | 0.492749 | 0.470537 | 0.001400 | 0.001165 | 0.001137 |
| optional_test_minimum_requirements.test | RUN | 0.124304 | 0.388532 | 0.417601 | 0.001281 | 0.001158 | 0.001099 |
| optional_test_msvc_bug_workaround.test | RUN | 0.107212 | 0.272426 | 0.341355 | 0.001222 | 0.001276 | 0.001177 |
| optional_test_member_T.test | RUN | 0.107432 | 0.258561 | 0.323930 | 0.001117 | 0.001250 | 0.001069 |
| optional_test_tc_base.test | RUN | 0.107487 | 0.273340 | 0.338570 | 0.001184 | 0.001323 | 0.001041 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.080534 | 0.180395 | 0.224721 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.075370 | 0.177563 | 0.205528 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.070040 | 0.164121 | 0.193015 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.097204 | 0.226735 | 0.304066 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.069282 | 0.167511 | 0.196950 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.070495 | 0.164779 | 0.199691 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.072500 | 0.166986 | 0.199048 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.070783 | 0.161692 | 0.200455 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.069319 | 0.163216 | 0.192421 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.070594 | 0.160093 | 0.196158 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.070870 | 0.164680 | 0.193830 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.114201 | 0.261611 | 0.336892 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.115307 | 0.259442 | 0.336333 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.068550 | 0.162264 | 0.196573 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.071254 | 0.164315 | 0.198826 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.069323 | 0.160242 | 0.196557 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.070022 | 0.159382 | 0.198226 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.070429 | 0.161320 | 0.199329 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.071370 | 0.162067 | 0.196087 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.070581 | 0.159668 | 0.196569 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.068807 | 0.157027 | 0.193509 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.070156 | 0.163118 | 0.195829 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.068552 | 0.161432 | 0.192884 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.094921 | 0.214841 | 0.288150 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.074689 | 0.182849 | 0.239286 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.071213 | 0.162812 | 0.200505 | — | — | — |
| optional_test_static_properties.test | RUN | 0.165678 | 0.370863 | 0.503726 | 0.001287 | 0.001161 | 0.001112 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.072650 | 0.178629 | 0.219749 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.075551 | 0.182469 | 0.222050 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.072764 | 0.171361 | 0.206143 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.086098 | 0.221874 | 0.278281 | 0.001278 | 0.001148 | 0.001214 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.087165 | 0.225730 | 0.290634 | 0.001148 | 0.001090 | 0.001037 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.086561 | 0.223308 | 0.286885 | 0.001113 | 0.001181 | 0.001032 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.089667 | 0.229945 | 0.280210 | 0.001271 | 0.000837 | 0.001079 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.062513 | 0.146537 | 0.183453 | 0.000805 | 0.000820 | 0.000779 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.051438 | 0.136549 | 0.187612 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.991×, 0.996× | 0.994× |
| clang | 1.014× | 1.020×, 1.009× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000851s | 0.000850s | 0.000850s | byte equality observed |
| optional_test_assign.test | 10 | 0.000798s | 0.000798s | 0.000804s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000806s | 0.000787s | 0.000785s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000826s | 0.000809s | 0.000821s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000817s | 0.000829s | 0.000814s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000801s | 0.000815s | 0.000805s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000795s | 0.000796s | 0.000814s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000813s | 0.000798s | 0.000824s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000795s | 0.000809s | 0.000802s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000803s | 0.000809s | 0.000825s | byte equality observed |
| optional_test_hash.test | 10 | 0.000827s | 0.000819s | 0.000788s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000826s | 0.000805s | 0.000812s | byte equality observed |
| optional_test_io.test | 10 | 0.000840s | 0.000840s | 0.000821s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000798s | 0.000811s | 0.000811s | byte equality observed |
| optional_test_map.test | 10 | 0.000811s | 0.000828s | 0.000781s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000793s | 0.000801s | 0.000823s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000823s | 0.000796s | 0.000848s | byte equality observed |
| optional_test_move.test | 10 | 0.000811s | 0.000772s | 0.000819s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000808s | 0.000782s | 0.000833s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000374s | 0.000363s | 0.000780s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000821s | 0.000784s | 0.000779s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000812s | 0.000797s | 0.000782s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000824s | 0.000789s | 0.000786s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000834s | 0.000803s | 0.000799s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000820s | 0.000824s | 0.000807s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000807s | 0.000823s | 0.000810s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000811s | 0.000832s | 0.000811s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000809s | 0.000823s | 0.000805s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000809s | 0.000798s | 0.000831s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000833s | 0.000816s | 0.000855s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000802s | 0.000788s | 0.000812s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000801s | 0.000806s | 0.000786s | byte equality observed |
| optional_test_swap.test | 10 | 0.000833s | 0.000797s | 0.000806s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000790s | 0.000817s | 0.000793s | byte equality observed |
| optional_test_tie.test | 10 | 0.000812s | 0.000808s | 0.000792s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000837s | 0.000862s | 0.000822s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000781s | 0.000798s | 0.000772s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000778s | 0.000788s | 0.000809s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000796s | 0.000788s | 0.000803s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
