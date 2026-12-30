# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.193943 | 1.187313 | 0.678126 | 0.001540 | 0.001798 | 0.001690 |
| optional_test_assign.test | RUN | 0.102669 | 0.257510 | 0.308180 | 0.001606 | 0.001610 | 0.001412 |
| optional_test_swap.test | RUN | 0.111256 | 0.321919 | 0.328801 | 0.001267 | 0.001654 | 0.001287 |
| optional_test_constexpr.test | COMPILE | 0.073962 | 0.172421 | 0.193059 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.116704 | 0.426558 | 0.331811 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.066732 | 0.169707 | 0.196304 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.119089 | 0.325552 | 0.371200 | 0.001444 | 0.001700 | 0.001683 |
| optional_test_constructors.test | RUN | 0.229989 | 1.163988 | 0.942787 | 0.001532 | 0.001613 | 0.001722 |
| optional_test_convert_from_T.test | RUN | 0.106963 | 0.270741 | 0.330290 | 0.001520 | 0.001628 | 0.001444 |
| optional_test_convert_assign.test | RUN | 0.110250 | 0.273446 | 0.319698 | 0.001419 | 0.001616 | 0.001636 |
| optional_test_empty_braces.test | RUN | 0.109611 | 0.255519 | 0.307005 | 0.001496 | 0.001749 | 0.001566 |
| optional_test_make_optional.test | RUN | 0.148555 | 0.401145 | 0.513215 | 0.001663 | 0.001619 | 0.001694 |
| optional_test_flat_map.test | RUN | 0.160460 | 0.471265 | 0.569186 | 0.001165 | 0.001699 | 0.001612 |
| optional_test_hash.test | RUN | 0.128396 | 0.382164 | 0.417245 | 0.001497 | 0.001641 | 0.001327 |
| optional_test_map.test | RUN | 0.164377 | 0.451702 | 0.591911 | 0.001470 | 0.001360 | 0.001341 |
| optional_test_tie.test | RUN | 0.115957 | 0.290524 | 0.359351 | 0.001425 | 0.001676 | 0.001423 |
| optional_test_ranges_find.test | RUN | 0.103855 | 0.252421 | 0.297725 | 0.001429 | 0.001624 | 0.001492 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.140195 | 0.759048 | 0.442190 | 0.001405 | 0.001421 | 0.001366 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.111586 | 0.314943 | 0.332321 | 0.001600 | 0.001660 | 0.001543 |
| optional_test_ref_assign_const_int.test | RUN | 0.108724 | 0.331696 | 0.352027 | 0.001374 | 0.001367 | 0.001359 |
| optional_test_ref_converting_ctor.test | RUN | 0.131095 | 0.458706 | 0.390024 | 0.001493 | 0.001589 | 0.001582 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.113378 | 0.299539 | 0.331263 | 0.001391 | 0.001586 | 0.001802 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.105614 | 0.275437 | 0.306501 | 0.001639 | 0.001524 | 0.001824 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.107364 | 0.275101 | 0.322375 | 0.001425 | 0.001327 | 0.001448 |
| optional_test_ref_portable_minimum.test | RUN | 0.380045 | 1.404358 | 1.145690 | 0.001417 | 0.001470 | 0.001444 |
| optional_test_ref_move.test | RUN | 0.117836 | 0.277430 | 0.324952 | 0.001542 | 0.001717 | 0.001627 |
| optional_test_ref_to_val.test | RUN | 0.141829 | 0.564861 | 0.476458 | 0.001406 | 0.001442 | 0.001525 |
| optional_test_inplace_factory.test | RUN | 0.140888 | 0.507897 | 0.445093 | 0.001321 | 0.001710 | 0.001376 |
| optional_test_io.test | RUN | 0.125175 | 0.580592 | 0.455414 | 0.001585 | 0.001545 | 0.001362 |
| optional_test_move.test | RUN | 0.123757 | 0.395595 | 0.393247 | 0.001464 | 0.001516 | 0.001780 |
| optional_test_noexcept_move.test | RUN | 0.081083 | 0.168928 | 0.219007 | 0.000685 | 0.000666 | 0.001445 |
| optional_test_cmp_none.test | RUN | 0.110655 | 0.282606 | 0.321437 | 0.001470 | 0.001677 | 0.001399 |
| optional_test_value_access.test | RUN | 0.133697 | 0.485675 | 0.423258 | 0.001776 | 0.001506 | 0.001664 |
| optional_test_emplace.test | RUN | 0.126698 | 0.471575 | 0.442432 | 0.001750 | 0.001198 | 0.001561 |
| optional_test_minimum_requirements.test | RUN | 0.123716 | 0.392671 | 0.387624 | 0.001525 | 0.001355 | 0.001436 |
| optional_test_msvc_bug_workaround.test | RUN | 0.110454 | 0.257903 | 0.326275 | 0.001339 | 0.001703 | 0.001682 |
| optional_test_member_T.test | RUN | 0.107870 | 0.247365 | 0.324191 | 0.001650 | 0.001444 | 0.001672 |
| optional_test_tc_base.test | RUN | 0.104738 | 0.257888 | 0.311122 | 0.001490 | 0.001415 | 0.001295 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.081586 | 0.172763 | 0.201187 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.076883 | 0.171510 | 0.195695 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.069369 | 0.162240 | 0.185816 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.092917 | 0.218899 | 0.284581 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.073739 | 0.157732 | 0.189045 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.073657 | 0.163245 | 0.191399 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.073241 | 0.165978 | 0.193824 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.069288 | 0.156817 | 0.185765 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.068087 | 0.158660 | 0.184121 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.071176 | 0.160552 | 0.184064 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.067594 | 0.160036 | 0.181461 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.114601 | 0.252136 | 0.315045 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.114658 | 0.253510 | 0.310677 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.069961 | 0.159262 | 0.179735 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.072284 | 0.162634 | 0.184710 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.069283 | 0.156949 | 0.181748 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.070058 | 0.154653 | 0.187508 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.068024 | 0.159818 | 0.186344 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.070476 | 0.159122 | 0.180016 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.072797 | 0.153794 | 0.185432 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.073012 | 0.153296 | 0.180212 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.070797 | 0.157571 | 0.178316 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.072976 | 0.157225 | 0.179502 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.097258 | 0.207858 | 0.268369 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.076933 | 0.172121 | 0.225026 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.073172 | 0.163349 | 0.177878 | — | — | — |
| optional_test_static_properties.test | RUN | 0.166546 | 0.367239 | 0.458262 | 0.001670 | 0.001652 | 0.001595 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.074395 | 0.178482 | 0.199579 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.077250 | 0.180201 | 0.206349 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.073155 | 0.173700 | 0.195246 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.087315 | 0.215835 | 0.269984 | 0.001275 | 0.001481 | 0.001419 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.084207 | 0.218603 | 0.261186 | 0.001321 | 0.001323 | 0.001215 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.084266 | 0.212036 | 0.251752 | 0.001717 | 0.001391 | 0.001234 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.091379 | 0.222413 | 0.261688 | 0.001682 | 0.001750 | 0.001319 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.065743 | 0.150458 | 0.205759 | 0.001238 | 0.001119 | 0.001102 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.051437 | 0.129464 | 0.194574 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.987×, 0.983× | 1.002× |
| clang | 1.013× | 1.014×, 1.012× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000979s | 0.000946s | 0.000986s | byte equality observed |
| optional_test_assign.test | 10 | 0.000915s | 0.000891s | 0.000919s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000913s | 0.000897s | 0.000951s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000939s | 0.000910s | 0.000921s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000913s | 0.000899s | 0.000924s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000913s | 0.000916s | 0.000957s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000910s | 0.000899s | 0.000908s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000929s | 0.000925s | 0.000969s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000912s | 0.000887s | 0.000914s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000895s | 0.000893s | 0.000919s | byte equality observed |
| optional_test_hash.test | 10 | 0.000921s | 0.000911s | 0.000914s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000934s | 0.000892s | 0.000922s | byte equality observed |
| optional_test_io.test | 10 | 0.000936s | 0.000905s | 0.000928s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000911s | 0.000893s | 0.000930s | byte equality observed |
| optional_test_map.test | 10 | 0.000932s | 0.000900s | 0.000910s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000925s | 0.000901s | 0.000926s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000943s | 0.000945s | 0.000932s | byte equality observed |
| optional_test_move.test | 10 | 0.000899s | 0.000910s | 0.000917s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000925s | 0.000894s | 0.000914s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000438s | 0.000426s | 0.000899s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000909s | 0.000896s | 0.000926s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000928s | 0.000894s | 0.000936s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000909s | 0.000883s | 0.000911s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000918s | 0.000920s | 0.000959s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000911s | 0.000878s | 0.000923s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000936s | 0.000869s | 0.000925s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000936s | 0.000922s | 0.000922s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000917s | 0.000882s | 0.000929s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000919s | 0.000880s | 0.000913s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000951s | 0.000915s | 0.000957s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000905s | 0.000901s | 0.000949s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000897s | 0.000882s | 0.000909s | byte equality observed |
| optional_test_swap.test | 10 | 0.000912s | 0.000878s | 0.000922s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000896s | 0.000862s | 0.000931s | byte equality observed |
| optional_test_tie.test | 10 | 0.000903s | 0.000910s | 0.000916s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000944s | 0.000926s | 0.000947s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000895s | 0.000878s | 0.000894s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000903s | 0.000876s | 0.000928s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000898s | 0.000895s | 0.000923s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
