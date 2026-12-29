# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.196276 | 1.216614 | 0.690972 | 0.001861 | 0.001940 | 0.001821 |
| optional_test_assign.test | RUN | 0.106269 | 0.256085 | 0.303576 | 0.001620 | 0.001732 | 0.001733 |
| optional_test_swap.test | RUN | 0.115224 | 0.321977 | 0.351006 | 0.001541 | 0.001769 | 0.001496 |
| optional_test_constexpr.test | COMPILE | 0.077102 | 0.174413 | 0.202524 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.115231 | 0.432858 | 0.327070 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.078179 | 0.170623 | 0.198452 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.124206 | 0.350645 | 0.374432 | 0.001585 | 0.001842 | 0.001791 |
| optional_test_constructors.test | RUN | 0.246432 | 1.226794 | 1.007438 | 0.001551 | 0.001824 | 0.001791 |
| optional_test_convert_from_T.test | RUN | 0.119946 | 0.294025 | 0.348799 | 0.001747 | 0.001753 | 0.001632 |
| optional_test_convert_assign.test | RUN | 0.117990 | 0.293493 | 0.303550 | 0.001568 | 0.001758 | 0.001300 |
| optional_test_empty_braces.test | RUN | 0.120235 | 0.271353 | 0.344946 | 0.001779 | 0.001788 | 0.001551 |
| optional_test_make_optional.test | RUN | 0.159376 | 0.407719 | 0.527239 | 0.001630 | 0.001800 | 0.001547 |
| optional_test_flat_map.test | RUN | 0.169200 | 0.474725 | 0.592336 | 0.001557 | 0.001760 | 0.001619 |
| optional_test_hash.test | RUN | 0.140228 | 0.381625 | 0.439402 | 0.001570 | 0.001690 | 0.001690 |
| optional_test_map.test | RUN | 0.174372 | 0.463396 | 0.603103 | 0.001796 | 0.001614 | 0.001273 |
| optional_test_tie.test | RUN | 0.129506 | 0.296302 | 0.352860 | 0.001530 | 0.001702 | 0.001438 |
| optional_test_ranges_find.test | RUN | 0.110756 | 0.264066 | 0.313752 | 0.001461 | 0.001444 | 0.001422 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.147537 | 0.737187 | 0.451800 | 0.001610 | 0.001447 | 0.001759 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.123961 | 0.319062 | 0.355893 | 0.001612 | 0.001425 | 0.001583 |
| optional_test_ref_assign_const_int.test | RUN | 0.120911 | 0.331184 | 0.356709 | 0.001440 | 0.001527 | 0.001414 |
| optional_test_ref_converting_ctor.test | RUN | 0.137937 | 0.459125 | 0.372809 | 0.001613 | 0.001832 | 0.001571 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.122789 | 0.313107 | 0.354745 | 0.001537 | 0.001766 | 0.001668 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.119387 | 0.285999 | 0.331248 | 0.001547 | 0.001655 | 0.001588 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.116652 | 0.285398 | 0.331778 | 0.001568 | 0.001474 | 0.001472 |
| optional_test_ref_portable_minimum.test | RUN | 0.378122 | 1.529838 | 1.194325 | 0.001933 | 0.001754 | 0.001850 |
| optional_test_ref_move.test | RUN | 0.122427 | 0.294153 | 0.347481 | 0.001754 | 0.001763 | 0.001785 |
| optional_test_ref_to_val.test | RUN | 0.155681 | 0.596906 | 0.471801 | 0.001798 | 0.003729 | 0.001509 |
| optional_test_inplace_factory.test | RUN | 0.151010 | 0.537813 | 0.430005 | 0.001482 | 0.002171 | 0.001608 |
| optional_test_io.test | RUN | 0.153070 | 0.638703 | 0.478438 | 0.001536 | 0.001588 | 0.001677 |
| optional_test_move.test | RUN | 0.135956 | 0.405860 | 0.386035 | 0.001465 | 0.001420 | 0.001734 |
| optional_test_noexcept_move.test | RUN | 0.083514 | 0.181806 | 0.227177 | 0.000553 | 0.000750 | 0.001347 |
| optional_test_cmp_none.test | RUN | 0.119972 | 0.287385 | 0.335862 | 0.001764 | 0.001794 | 0.001697 |
| optional_test_value_access.test | RUN | 0.143480 | 0.486296 | 0.444923 | 0.001593 | 0.001870 | 0.001596 |
| optional_test_emplace.test | RUN | 0.139718 | 0.475162 | 0.442937 | 0.001642 | 0.001497 | 0.001532 |
| optional_test_minimum_requirements.test | RUN | 0.127824 | 0.385242 | 0.385612 | 0.001603 | 0.001488 | 0.001430 |
| optional_test_msvc_bug_workaround.test | RUN | 0.116011 | 0.264614 | 0.314927 | 0.001766 | 0.003492 | 0.001762 |
| optional_test_member_T.test | RUN | 0.114684 | 0.319262 | 0.325333 | 0.001646 | 0.001445 | 0.001416 |
| optional_test_tc_base.test | RUN | 0.115374 | 0.321657 | 0.335181 | 0.001726 | 0.001339 | 0.001436 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.092285 | 0.225831 | 0.212187 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.085987 | 0.180975 | 0.206839 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.077540 | 0.159834 | 0.185997 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.108543 | 0.212776 | 0.290534 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.079164 | 0.154548 | 0.184988 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.081527 | 0.156471 | 0.199241 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.084227 | 0.161078 | 0.189893 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.082012 | 0.150740 | 0.191576 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.081101 | 0.152288 | 0.180518 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.080577 | 0.154933 | 0.186125 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.083067 | 0.159871 | 0.189916 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.127448 | 0.245006 | 0.312814 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.124896 | 0.242018 | 0.311883 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.078371 | 0.153485 | 0.189406 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.083217 | 0.158290 | 0.191755 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.079049 | 0.151229 | 0.171370 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.079929 | 0.153183 | 0.177921 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.078513 | 0.150747 | 0.181361 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.076917 | 0.151347 | 0.175506 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.071667 | 0.150850 | 0.182725 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.072413 | 0.153118 | 0.182260 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.072157 | 0.144801 | 0.182861 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.072970 | 0.145946 | 0.177747 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.100244 | 0.200231 | 0.270734 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.079652 | 0.167659 | 0.225851 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.074329 | 0.153516 | 0.190271 | — | — | — |
| optional_test_static_properties.test | RUN | 0.181822 | 0.350833 | 0.454609 | 0.001634 | 0.001612 | 0.001638 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.081399 | 0.175832 | 0.191096 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.079738 | 0.177672 | 0.192529 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.077318 | 0.172910 | 0.186235 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.100268 | 0.213857 | 0.254390 | 0.001637 | 0.001393 | 0.001554 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.097417 | 0.220539 | 0.253396 | 0.001622 | 0.001316 | 0.001103 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.095623 | 0.217859 | 0.250554 | 0.001418 | 0.001475 | 0.001147 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.091902 | 0.233235 | 0.258114 | 0.001352 | 0.001255 | 0.001310 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.081792 | 0.140047 | 0.182319 | 0.001362 | 0.001212 | 0.001094 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.043041 | 0.134746 | 0.178347 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.992×, 0.988× | 0.997× |
| clang | 1.000×† | 1.028×, 0.973× | 1.029× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000950s | 0.000933s | 0.000932s | byte equality observed |
| optional_test_assign.test | 10 | 0.000868s | 0.000850s | 0.000870s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000872s | 0.000861s | 0.000845s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000883s | 0.000867s | 0.000880s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000875s | 0.000873s | 0.000863s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000874s | 0.000865s | 0.000856s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000911s | 0.000883s | 0.000855s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000917s | 0.000879s | 0.000858s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000865s | 0.000877s | 0.000868s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000879s | 0.000857s | 0.000871s | byte equality observed |
| optional_test_hash.test | 10 | 0.000871s | 0.000890s | 0.000871s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000868s | 0.000887s | 0.000868s | byte equality observed |
| optional_test_io.test | 10 | 0.000908s | 0.000876s | 0.000876s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000867s | 0.000853s | 0.000871s | byte equality observed |
| optional_test_map.test | 10 | 0.000878s | 0.000832s | 0.000883s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000901s | 0.000857s | 0.000881s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000898s | 0.000900s | 0.000881s | byte equality observed |
| optional_test_move.test | 10 | 0.000892s | 0.000865s | 0.000871s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000876s | 0.000900s | 0.000862s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000423s | 0.000416s | 0.000851s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000871s | 0.000873s | 0.000858s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000880s | 0.000860s | 0.000895s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000863s | 0.000867s | 0.000897s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000880s | 0.000856s | 0.000858s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000866s | 0.000873s | 0.000853s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000867s | 0.000867s | 0.000858s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000883s | 0.000856s | 0.000853s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000863s | 0.000883s | 0.000876s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000878s | 0.000863s | 0.000875s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000947s | 0.000915s | 0.000906s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000901s | 0.000865s | 0.000866s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000877s | 0.000877s | 0.000869s | byte equality observed |
| optional_test_swap.test | 10 | 0.000886s | 0.000876s | 0.000894s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000877s | 0.000852s | 0.000877s | byte equality observed |
| optional_test_tie.test | 10 | 0.000880s | 0.000865s | 0.000889s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000904s | 0.000906s | 0.000906s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000851s | 0.000839s | 0.000860s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000889s | 0.000870s | 0.000888s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000868s | 0.000874s | 0.000894s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
