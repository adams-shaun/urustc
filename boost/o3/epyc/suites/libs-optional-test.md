# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.201525 | 1.090047 | 0.674387 | 0.001654 | 0.001682 | 0.001651 |
| optional_test_assign.test | RUN | 0.112084 | 0.240397 | 0.297658 | 0.001638 | 0.001566 | 0.001496 |
| optional_test_swap.test | RUN | 0.117673 | 0.303287 | 0.316474 | 0.001782 | 0.001488 | 0.001175 |
| optional_test_constexpr.test | COMPILE | 0.080251 | 0.161136 | 0.185280 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.124360 | 0.385029 | 0.341685 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.080112 | 0.160490 | 0.185810 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.129028 | 0.309192 | 0.354804 | 0.001777 | 0.001597 | 0.001650 |
| optional_test_constructors.test | RUN | 0.251150 | 1.080827 | 0.948657 | 0.001571 | 0.001468 | 0.001676 |
| optional_test_convert_from_T.test | RUN | 0.121154 | 0.254809 | 0.321570 | 0.001828 | 0.001694 | 0.001525 |
| optional_test_convert_assign.test | RUN | 0.119887 | 0.243077 | 0.326165 | 0.001671 | 0.001539 | 0.001649 |
| optional_test_empty_braces.test | RUN | 0.116673 | 0.242501 | 0.294454 | 0.001498 | 0.001481 | 0.001663 |
| optional_test_make_optional.test | RUN | 0.161977 | 0.371047 | 0.495921 | 0.001676 | 0.001446 | 0.001661 |
| optional_test_flat_map.test | RUN | 0.169939 | 0.437559 | 0.574419 | 0.001546 | 0.001671 | 0.001316 |
| optional_test_hash.test | RUN | 0.146183 | 0.366317 | 0.391561 | 0.001490 | 0.001431 | 0.001592 |
| optional_test_map.test | RUN | 0.169815 | 0.417573 | 0.572920 | 0.001706 | 0.001484 | 0.001309 |
| optional_test_tie.test | RUN | 0.128511 | 0.264686 | 0.321058 | 0.001675 | 0.001490 | 0.001467 |
| optional_test_ranges_find.test | RUN | 0.117448 | 0.239052 | 0.287304 | 0.001536 | 0.001340 | 0.001513 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.143962 | 0.672654 | 0.406217 | 0.001521 | 0.001424 | 0.001342 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.119998 | 0.294940 | 0.301486 | 0.001741 | 0.001576 | 0.001423 |
| optional_test_ref_assign_const_int.test | RUN | 0.125706 | 0.297041 | 0.318117 | 0.001702 | 0.001580 | 0.001338 |
| optional_test_ref_converting_ctor.test | RUN | 0.145090 | 0.409320 | 0.341247 | 0.001535 | 0.001576 | 0.001426 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.124704 | 0.276716 | 0.286925 | 0.001450 | 0.001364 | 0.001611 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.113393 | 0.250865 | 0.306697 | 0.001530 | 0.001310 | 0.001377 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.118307 | 0.258789 | 0.294322 | 0.001695 | 0.001451 | 0.001403 |
| optional_test_ref_portable_minimum.test | RUN | 0.362751 | 1.320508 | 1.074811 | 0.001643 | 0.001580 | 0.001489 |
| optional_test_ref_move.test | RUN | 0.123595 | 0.264245 | 0.322938 | 0.001594 | 0.001594 | 0.001416 |
| optional_test_ref_to_val.test | RUN | 0.155910 | 0.527982 | 0.445001 | 0.001457 | 0.001413 | 0.001667 |
| optional_test_inplace_factory.test | RUN | 0.149424 | 0.482793 | 0.403625 | 0.001761 | 0.001368 | 0.001377 |
| optional_test_io.test | RUN | 0.147445 | 0.543788 | 0.432581 | 0.001720 | 0.001446 | 0.001692 |
| optional_test_move.test | RUN | 0.139160 | 0.372075 | 0.381201 | 0.001725 | 0.001340 | 0.001591 |
| optional_test_noexcept_move.test | RUN | 0.080381 | 0.164199 | 0.205153 | 0.000647 | 0.000545 | 0.001471 |
| optional_test_cmp_none.test | RUN | 0.116550 | 0.259083 | 0.313882 | 0.001532 | 0.001609 | 0.001642 |
| optional_test_value_access.test | RUN | 0.141717 | 0.433980 | 0.429708 | 0.001788 | 0.001565 | 0.001538 |
| optional_test_emplace.test | RUN | 0.140278 | 0.437293 | 0.406848 | 0.001608 | 0.001435 | 0.001283 |
| optional_test_minimum_requirements.test | RUN | 0.138993 | 0.350216 | 0.351713 | 0.001624 | 0.001389 | 0.001329 |
| optional_test_msvc_bug_workaround.test | RUN | 0.116624 | 0.235029 | 0.297157 | 0.001414 | 0.001540 | 0.001508 |
| optional_test_member_T.test | RUN | 0.117678 | 0.235811 | 0.287438 | 0.001561 | 0.001403 | 0.001252 |
| optional_test_tc_base.test | RUN | 0.118053 | 0.243489 | 0.280326 | 0.001404 | 0.001502 | 0.001343 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.091882 | 0.171348 | 0.191177 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.084187 | 0.167641 | 0.180437 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.077175 | 0.148853 | 0.158801 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.104056 | 0.208346 | 0.253180 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.076202 | 0.150069 | 0.162565 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.076928 | 0.150776 | 0.168530 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.079441 | 0.154984 | 0.169150 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.075666 | 0.148058 | 0.169438 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.075325 | 0.151342 | 0.167199 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.074956 | 0.147595 | 0.164144 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.077191 | 0.155074 | 0.168771 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.122324 | 0.235427 | 0.292131 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.121850 | 0.231706 | 0.295356 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.076204 | 0.151018 | 0.163781 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.077714 | 0.153129 | 0.170748 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.076131 | 0.146385 | 0.155892 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.075529 | 0.147380 | 0.174854 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.076615 | 0.152710 | 0.169474 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.077689 | 0.150059 | 0.169478 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.076975 | 0.147274 | 0.172285 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.074692 | 0.147472 | 0.174877 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.074139 | 0.152675 | 0.173089 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.075993 | 0.152777 | 0.167717 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.100203 | 0.195115 | 0.244247 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.080155 | 0.166571 | 0.206014 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.077169 | 0.155484 | 0.167671 | — | — | — |
| optional_test_static_properties.test | RUN | 0.174940 | 0.344490 | 0.433042 | 0.001825 | 0.001463 | 0.001420 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.078311 | 0.165320 | 0.191330 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.079518 | 0.168510 | 0.188559 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.076067 | 0.160262 | 0.185751 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.095462 | 0.206347 | 0.256773 | 0.001227 | 0.001458 | 0.001510 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.091089 | 0.205066 | 0.256835 | 0.001622 | 0.001301 | 0.001267 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.090171 | 0.205568 | 0.248364 | 0.001724 | 0.001189 | 0.001286 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.095210 | 0.212480 | 0.247464 | 0.001324 | 0.001183 | 0.001568 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.078028 | 0.142849 | 0.168777 | 0.001291 | 0.001109 | 0.001085 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.057895 | 0.133829 | 0.151074 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.013× | 1.035×, 0.991× | 1.007× |
| clang | 0.999×† | 1.030×, 0.969× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000898s | 0.000886s | 0.000910s | byte equality observed |
| optional_test_assign.test | 10 | 0.000843s | 0.000842s | 0.000828s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000837s | 0.000834s | 0.000850s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000862s | 0.000830s | 0.000844s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000832s | 0.000862s | 0.000842s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000834s | 0.000836s | 0.000850s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000824s | 0.000849s | 0.000845s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000853s | 0.000850s | 0.000838s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000841s | 0.000848s | 0.000855s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000835s | 0.000858s | 0.000820s | byte equality observed |
| optional_test_hash.test | 10 | 0.000834s | 0.000831s | 0.000828s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000844s | 0.000863s | 0.000832s | byte equality observed |
| optional_test_io.test | 10 | 0.000850s | 0.000868s | 0.000850s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000834s | 0.000868s | 0.000854s | byte equality observed |
| optional_test_map.test | 10 | 0.000839s | 0.000856s | 0.000851s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000857s | 0.000887s | 0.000857s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000864s | 0.000871s | 0.000860s | byte equality observed |
| optional_test_move.test | 10 | 0.000859s | 0.000872s | 0.000840s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000840s | 0.000867s | 0.000836s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000407s | 0.000404s | 0.000812s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000834s | 0.000827s | 0.000837s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000826s | 0.000852s | 0.000845s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000835s | 0.000827s | 0.000868s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000845s | 0.000850s | 0.000829s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000829s | 0.000846s | 0.000815s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000859s | 0.000825s | 0.000825s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000832s | 0.000842s | 0.000830s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000851s | 0.000844s | 0.000836s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000851s | 0.000838s | 0.000837s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000895s | 0.000873s | 0.000863s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000852s | 0.000843s | 0.000854s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000835s | 0.000845s | 0.000835s | byte equality observed |
| optional_test_swap.test | 10 | 0.000836s | 0.000827s | 0.000833s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000843s | 0.000842s | 0.000836s | byte equality observed |
| optional_test_tie.test | 10 | 0.000848s | 0.000833s | 0.000810s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000872s | 0.000853s | 0.000845s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000826s | 0.000819s | 0.000829s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000829s | 0.000835s | 0.000843s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000836s | 0.000816s | 0.000833s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
