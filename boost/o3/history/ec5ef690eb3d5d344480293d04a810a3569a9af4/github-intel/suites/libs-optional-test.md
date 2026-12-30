# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.306240 | 1.910747 | 1.111842 | 0.001706 | 0.001610 | 0.001529 |
| optional_test_assign.test | RUN | 0.160496 | 0.398900 | 0.515811 | 0.001386 | 0.001475 | 0.001503 |
| optional_test_swap.test | RUN | 0.172655 | 0.499288 | 0.552617 | 0.001478 | 0.001474 | 0.001369 |
| optional_test_constexpr.test | COMPILE | 0.115888 | 0.270957 | 0.322071 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.169332 | 0.644724 | 0.528098 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.112729 | 0.267946 | 0.321733 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.180578 | 0.515570 | 0.620272 | 0.001546 | 0.001498 | 0.001446 |
| optional_test_constructors.test | RUN | 0.372024 | 1.924409 | 1.588362 | 0.001494 | 0.001350 | 0.001368 |
| optional_test_convert_from_T.test | RUN | 0.169133 | 0.422327 | 0.540479 | 0.001637 | 0.001472 | 0.001546 |
| optional_test_convert_assign.test | RUN | 0.166252 | 0.402760 | 0.519814 | 0.001428 | 0.001297 | 0.001414 |
| optional_test_empty_braces.test | RUN | 0.155216 | 0.408913 | 0.530917 | 0.001642 | 0.001440 | 0.001466 |
| optional_test_make_optional.test | RUN | 0.224468 | 0.620048 | 0.803986 | 0.001626 | 0.001086 | 0.001430 |
| optional_test_flat_map.test | RUN | 0.239850 | 0.718328 | 0.907019 | 0.001622 | 0.001556 | 0.001061 |
| optional_test_hash.test | RUN | 0.201025 | 0.576092 | 0.659302 | 0.001287 | 0.001397 | 0.001416 |
| optional_test_map.test | RUN | 0.243188 | 0.701976 | 0.931653 | 0.001374 | 0.001433 | 0.001207 |
| optional_test_tie.test | RUN | 0.179748 | 0.451840 | 0.548521 | 0.001568 | 0.001323 | 0.001432 |
| optional_test_ranges_find.test | RUN | 0.158791 | 0.391289 | 0.493506 | 0.001595 | 0.001433 | 0.001413 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.215611 | 1.169925 | 0.727780 | 0.001467 | 0.001402 | 0.001456 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.173482 | 0.494358 | 0.530423 | 0.001546 | 0.001551 | 0.001376 |
| optional_test_ref_assign_const_int.test | RUN | 0.173133 | 0.505359 | 0.561354 | 0.001598 | 0.001374 | 0.001503 |
| optional_test_ref_converting_ctor.test | RUN | 0.197072 | 0.713206 | 0.615355 | 0.001485 | 0.001524 | 0.001343 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.166959 | 0.468976 | 0.548504 | 0.001400 | 0.001323 | 0.001429 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.157606 | 0.433024 | 0.528373 | 0.001602 | 0.001429 | 0.001439 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.160114 | 0.416785 | 0.492792 | 0.001571 | 0.001421 | 0.001390 |
| optional_test_ref_portable_minimum.test | RUN | 0.669882 | 2.359827 | 1.911364 | 0.001444 | 0.001542 | 0.001543 |
| optional_test_ref_move.test | RUN | 0.175009 | 0.442694 | 0.547275 | 0.001574 | 0.001656 | 0.001446 |
| optional_test_ref_to_val.test | RUN | 0.209752 | 0.920726 | 0.766866 | 0.001562 | 0.001423 | 0.001376 |
| optional_test_inplace_factory.test | RUN | 0.209558 | 0.838911 | 0.688191 | 0.001593 | 0.001566 | 0.001448 |
| optional_test_io.test | RUN | 0.198639 | 0.920672 | 0.719744 | 0.001544 | 0.001539 | 0.001446 |
| optional_test_move.test | RUN | 0.187913 | 0.630781 | 0.638017 | 0.001534 | 0.001544 | 0.001354 |
| optional_test_noexcept_move.test | RUN | 0.113983 | 0.266863 | 0.314627 | 0.000530 | 0.000587 | 0.001256 |
| optional_test_cmp_none.test | RUN | 0.164009 | 0.436808 | 0.518268 | 0.001681 | 0.001323 | 0.001412 |
| optional_test_value_access.test | RUN | 0.199011 | 0.725266 | 0.680755 | 0.001528 | 0.001486 | 0.001551 |
| optional_test_emplace.test | RUN | 0.194019 | 0.724979 | 0.698587 | 0.001596 | 0.001394 | 0.001432 |
| optional_test_minimum_requirements.test | RUN | 0.180397 | 0.566332 | 0.612184 | 0.001419 | 0.001501 | 0.001442 |
| optional_test_msvc_bug_workaround.test | RUN | 0.155774 | 0.397697 | 0.517893 | 0.001579 | 0.001414 | 0.001364 |
| optional_test_member_T.test | RUN | 0.156314 | 0.391504 | 0.496428 | 0.001391 | 0.001339 | 0.001481 |
| optional_test_tc_base.test | RUN | 0.156427 | 0.400490 | 0.506093 | 0.001384 | 0.001420 | 0.001356 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.121256 | 0.275863 | 0.338073 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.113388 | 0.272697 | 0.321071 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.105892 | 0.248367 | 0.292310 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.146004 | 0.351073 | 0.464693 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.104478 | 0.246527 | 0.296721 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.106966 | 0.252497 | 0.303638 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.109095 | 0.256645 | 0.304601 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.105495 | 0.246886 | 0.299349 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.104711 | 0.248208 | 0.296135 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.107830 | 0.246756 | 0.296222 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.106038 | 0.252035 | 0.297587 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.173379 | 0.395875 | 0.521795 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.174812 | 0.394860 | 0.519378 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.105285 | 0.249702 | 0.295861 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.106846 | 0.253605 | 0.301340 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.102192 | 0.240338 | 0.295088 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.107628 | 0.240510 | 0.300760 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.105562 | 0.250669 | 0.300914 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.103717 | 0.249847 | 0.301096 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.105858 | 0.246696 | 0.297368 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.103743 | 0.247062 | 0.296307 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.105387 | 0.249222 | 0.299402 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.104630 | 0.252450 | 0.299742 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.143443 | 0.326460 | 0.438494 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.113831 | 0.276799 | 0.366699 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.108822 | 0.256151 | 0.306786 | — | — | — |
| optional_test_static_properties.test | RUN | 0.249960 | 0.579952 | 0.777267 | 0.001596 | 0.001566 | 0.001431 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.113883 | 0.269880 | 0.319360 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.115595 | 0.276284 | 0.332773 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.108376 | 0.267105 | 0.307475 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.131017 | 0.334944 | 0.424515 | 0.001490 | 0.001552 | 0.001572 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.132749 | 0.344605 | 0.428659 | 0.001338 | 0.001489 | 0.001338 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.130445 | 0.334050 | 0.416187 | 0.001416 | 0.001418 | 0.001258 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.132770 | 0.346562 | 0.402600 | 0.001167 | 0.001540 | 0.001507 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.099639 | 0.236760 | 0.315529 | 0.001074 | 0.000995 | 0.000958 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.059830 | 0.183389 | 0.260197 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.998×, 1.002× | 0.998× |
| clang | 1.022× | 1.014×, 1.030× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001030s | 0.001009s | 0.001014s | byte equality observed |
| optional_test_assign.test | 10 | 0.000924s | 0.000971s | 0.000937s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000955s | 0.000930s | 0.000966s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000955s | 0.000951s | 0.000979s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000957s | 0.000937s | 0.000950s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000929s | 0.000921s | 0.000979s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000922s | 0.000937s | 0.000974s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000947s | 0.000990s | 0.000993s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000924s | 0.000981s | 0.000950s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000934s | 0.000907s | 0.000967s | byte equality observed |
| optional_test_hash.test | 10 | 0.000979s | 0.000948s | 0.000923s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000956s | 0.000990s | 0.000934s | byte equality observed |
| optional_test_io.test | 10 | 0.000972s | 0.000964s | 0.001004s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000916s | 0.000935s | 0.000973s | byte equality observed |
| optional_test_map.test | 10 | 0.000930s | 0.000966s | 0.000948s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000937s | 0.000940s | 0.000953s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000958s | 0.000966s | 0.000953s | byte equality observed |
| optional_test_move.test | 10 | 0.000968s | 0.001013s | 0.000947s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000954s | 0.000949s | 0.000991s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000419s | 0.000429s | 0.000977s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000963s | 0.000966s | 0.000927s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000989s | 0.000927s | 0.000983s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000969s | 0.000922s | 0.000962s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000977s | 0.000964s | 0.000978s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000945s | 0.000932s | 0.000968s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000940s | 0.000919s | 0.000984s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000954s | 0.000920s | 0.000930s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000971s | 0.000989s | 0.000944s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001009s | 0.000988s | 0.000990s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000964s | 0.000964s | 0.000985s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000971s | 0.000940s | 0.000944s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000969s | 0.000926s | 0.000966s | byte equality observed |
| optional_test_swap.test | 10 | 0.000943s | 0.000938s | 0.000999s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000958s | 0.000993s | 0.000952s | byte equality observed |
| optional_test_tie.test | 10 | 0.000940s | 0.000977s | 0.000977s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000961s | 0.000965s | 0.000999s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000912s | 0.000932s | 0.000952s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000927s | 0.000920s | 0.000936s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000923s | 0.000901s | 0.000965s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
