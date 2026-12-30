# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.243951 | 1.465723 | 0.935613 | 0.001790 | 0.001715 | 0.001768 |
| optional_test_assign.test | RUN | 0.133173 | 0.311045 | 0.444233 | 0.001344 | 0.001675 | 0.001495 |
| optional_test_swap.test | RUN | 0.140934 | 0.391715 | 0.484120 | 0.001730 | 0.001686 | 0.001366 |
| optional_test_constexpr.test | COMPILE | 0.095295 | 0.213738 | 0.285302 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.138638 | 0.509436 | 0.478611 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.094411 | 0.214189 | 0.279565 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.153007 | 0.400465 | 0.543202 | 0.001570 | 0.001747 | 0.001666 |
| optional_test_constructors.test | RUN | 0.308725 | 1.474036 | 1.312062 | 0.001638 | 0.001654 | 0.001788 |
| optional_test_convert_from_T.test | RUN | 0.138834 | 0.326840 | 0.449124 | 0.001543 | 0.001834 | 0.001668 |
| optional_test_convert_assign.test | RUN | 0.143658 | 0.313983 | 0.468126 | 0.001485 | 0.001705 | 0.001599 |
| optional_test_empty_braces.test | RUN | 0.133271 | 0.320916 | 0.416764 | 0.001803 | 0.001828 | 0.001768 |
| optional_test_make_optional.test | RUN | 0.191136 | 0.488163 | 0.675879 | 0.001782 | 0.001618 | 0.001714 |
| optional_test_flat_map.test | RUN | 0.207455 | 0.578247 | 0.738063 | 0.001473 | 0.001536 | 0.001688 |
| optional_test_hash.test | RUN | 0.168265 | 0.477908 | 0.583886 | 0.001729 | 0.001786 | 0.001624 |
| optional_test_map.test | RUN | 0.213430 | 0.540117 | 0.806254 | 0.001546 | 0.001733 | 0.001550 |
| optional_test_tie.test | RUN | 0.151008 | 0.360106 | 0.429317 | 0.001686 | 0.001547 | 0.001600 |
| optional_test_ranges_find.test | RUN | 0.131692 | 0.317813 | 0.439577 | 0.001514 | 0.001670 | 0.001442 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.177770 | 0.881869 | 0.596762 | 0.001697 | 0.001519 | 0.001598 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.144175 | 0.387272 | 0.458891 | 0.001650 | 0.001512 | 0.001700 |
| optional_test_ref_assign_const_int.test | RUN | 0.145097 | 0.403079 | 0.493679 | 0.001551 | 0.001624 | 0.001788 |
| optional_test_ref_converting_ctor.test | RUN | 0.164543 | 0.556116 | 0.540175 | 0.001730 | 0.001772 | 0.001488 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.139710 | 0.372422 | 0.427516 | 0.001574 | 0.001745 | 0.001840 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.134330 | 0.350793 | 0.422890 | 0.001718 | 0.001402 | 0.001687 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.137088 | 0.329002 | 0.394354 | 0.001740 | 0.001650 | 0.001644 |
| optional_test_ref_portable_minimum.test | RUN | 0.537084 | 1.802996 | 1.565929 | 0.001586 | 0.001812 | 0.001454 |
| optional_test_ref_move.test | RUN | 0.146026 | 0.350501 | 0.487326 | 0.001819 | 0.001777 | 0.001619 |
| optional_test_ref_to_val.test | RUN | 0.182076 | 0.715007 | 0.630263 | 0.001515 | 0.001641 | 0.001463 |
| optional_test_inplace_factory.test | RUN | 0.183444 | 0.650015 | 0.585689 | 0.001707 | 0.001663 | 0.001678 |
| optional_test_io.test | RUN | 0.169430 | 0.723327 | 0.582589 | 0.001512 | 0.001597 | 0.001626 |
| optional_test_move.test | RUN | 0.161415 | 0.483224 | 0.527649 | 0.001698 | 0.001550 | 0.001488 |
| optional_test_noexcept_move.test | RUN | 0.100147 | 0.221514 | 0.302390 | 0.000577 | 0.000643 | 0.001544 |
| optional_test_cmp_none.test | RUN | 0.139449 | 0.337094 | 0.452418 | 0.001708 | 0.001766 | 0.001570 |
| optional_test_value_access.test | RUN | 0.166785 | 0.567455 | 0.569536 | 0.001838 | 0.001677 | 0.001705 |
| optional_test_emplace.test | RUN | 0.165175 | 0.560621 | 0.602729 | 0.001564 | 0.001285 | 0.001570 |
| optional_test_minimum_requirements.test | RUN | 0.151272 | 0.447570 | 0.539289 | 0.001520 | 0.001349 | 0.001682 |
| optional_test_msvc_bug_workaround.test | RUN | 0.136856 | 0.318572 | 0.403455 | 0.001721 | 0.001609 | 0.001665 |
| optional_test_member_T.test | RUN | 0.137169 | 0.311677 | 0.425068 | 0.001719 | 0.001512 | 0.001524 |
| optional_test_tc_base.test | RUN | 0.131704 | 0.317662 | 0.411536 | 0.001451 | 0.001803 | 0.001250 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.102115 | 0.219085 | 0.299948 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.097935 | 0.217714 | 0.265601 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.086114 | 0.196382 | 0.252708 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.124571 | 0.275946 | 0.402508 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.089209 | 0.201632 | 0.266431 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.089822 | 0.203186 | 0.268808 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.090328 | 0.197179 | 0.264637 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.090307 | 0.193553 | 0.257302 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.088934 | 0.198581 | 0.261848 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.090541 | 0.197221 | 0.261949 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.091685 | 0.197680 | 0.259111 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.146181 | 0.315987 | 0.435145 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.146672 | 0.318702 | 0.447779 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.088097 | 0.198379 | 0.264489 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.091152 | 0.199605 | 0.269576 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.090680 | 0.198603 | 0.245159 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.090593 | 0.198465 | 0.253158 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.089140 | 0.200016 | 0.262132 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.088959 | 0.197570 | 0.253781 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.091848 | 0.198067 | 0.257332 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.089097 | 0.198743 | 0.252460 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.087930 | 0.196931 | 0.256139 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.088191 | 0.196427 | 0.252965 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.123102 | 0.264759 | 0.379102 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.098755 | 0.223968 | 0.312032 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.092046 | 0.196669 | 0.263911 | — | — | — |
| optional_test_static_properties.test | RUN | 0.212453 | 0.453761 | 0.673836 | 0.001720 | 0.001594 | 0.001637 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.095360 | 0.221373 | 0.291915 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.096391 | 0.222153 | 0.286688 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.092424 | 0.211320 | 0.285721 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.111273 | 0.270806 | 0.374619 | 0.001658 | 0.001504 | 0.001583 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.109909 | 0.274387 | 0.381865 | 0.001552 | 0.001588 | 0.001283 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.108640 | 0.263501 | 0.349115 | 0.001394 | 0.001473 | 0.001402 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.111583 | 0.279481 | 0.350708 | 0.001792 | 0.001642 | 0.001263 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.088639 | 0.166167 | 0.263020 | 0.001306 | 0.001207 | 0.001176 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.049507 | 0.157121 | 0.253270 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.999×, 0.997× | 0.980× |
| clang | 1.014× | 1.011×, 1.016× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001036s | 0.001041s | 0.001026s | byte equality observed |
| optional_test_assign.test | 10 | 0.000981s | 0.000939s | 0.000971s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000969s | 0.000961s | 0.000969s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001032s | 0.000995s | 0.000985s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001013s | 0.000963s | 0.000960s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000974s | 0.000968s | 0.000955s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000963s | 0.000965s | 0.000981s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000977s | 0.000986s | 0.001027s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000958s | 0.000974s | 0.000961s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001002s | 0.001003s | 0.000962s | byte equality observed |
| optional_test_hash.test | 10 | 0.000996s | 0.000993s | 0.000978s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000990s | 0.001001s | 0.001012s | byte equality observed |
| optional_test_io.test | 7 | 0.000979s | 0.000995s | 0.000969s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000974s | 0.000994s | 0.000964s | byte equality observed |
| optional_test_map.test | 10 | 0.000972s | 0.000967s | 0.000967s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000984s | 0.000965s | 0.000965s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000979s | 0.001021s | 0.000998s | byte equality observed |
| optional_test_move.test | 10 | 0.000973s | 0.000983s | 0.000974s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000968s | 0.000950s | 0.000995s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000462s | 0.000462s | 0.000961s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000973s | 0.000971s | 0.000974s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000958s | 0.000967s | 0.001014s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000971s | 0.000997s | 0.000970s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000966s | 0.000991s | 0.000950s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000973s | 0.000988s | 0.000974s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000978s | 0.000960s | 0.000962s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000985s | 0.000991s | 0.000962s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000986s | 0.000972s | 0.000971s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000975s | 0.000990s | 0.000979s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001020s | 0.000975s | 0.001003s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000966s | 0.000968s | 0.000976s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000967s | 0.000971s | 0.000974s | byte equality observed |
| optional_test_swap.test | 10 | 0.000975s | 0.000994s | 0.001003s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000960s | 0.001011s | 0.000976s | byte equality observed |
| optional_test_tie.test | 10 | 0.000972s | 0.000983s | 0.000975s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000999s | 0.001000s | 0.001036s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000941s | 0.000947s | 0.000959s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000963s | 0.000977s | 0.000983s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000961s | 0.000966s | 0.000969s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
