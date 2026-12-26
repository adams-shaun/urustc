# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.218424 | 1.342676 | 0.756450 | 0.001351 | 0.001314 | 0.001250 |
| optional_test_assign.test | RUN | 0.108375 | 0.276077 | 0.329300 | 0.001257 | 0.001448 | 0.001189 |
| optional_test_swap.test | RUN | 0.119312 | 0.349556 | 0.377127 | 0.001274 | 0.001292 | 0.001152 |
| optional_test_constexpr.test | COMPILE | 0.080007 | 0.185158 | 0.217258 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.119169 | 0.453713 | 0.361043 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.077652 | 0.186402 | 0.209622 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.125845 | 0.357584 | 0.416686 | 0.001200 | 0.001360 | 0.001125 |
| optional_test_constructors.test | RUN | 0.252837 | 1.320618 | 1.079199 | 0.000959 | 0.001289 | 0.001120 |
| optional_test_convert_from_T.test | RUN | 0.117940 | 0.292165 | 0.353351 | 0.001223 | 0.001282 | 0.001139 |
| optional_test_convert_assign.test | RUN | 0.112058 | 0.274213 | 0.350522 | 0.001202 | 0.001172 | 0.001303 |
| optional_test_empty_braces.test | RUN | 0.101074 | 0.280209 | 0.336872 | 0.001531 | 0.001341 | 0.001141 |
| optional_test_make_optional.test | RUN | 0.157806 | 0.433179 | 0.542910 | 0.001505 | 0.001152 | 0.001093 |
| optional_test_flat_map.test | RUN | 0.171460 | 0.506718 | 0.622211 | 0.001144 | 0.001147 | 0.001142 |
| optional_test_hash.test | RUN | 0.140442 | 0.407415 | 0.453072 | 0.001333 | 0.001322 | 0.001121 |
| optional_test_map.test | RUN | 0.175157 | 0.495454 | 0.639389 | 0.001142 | 0.001321 | 0.001095 |
| optional_test_tie.test | RUN | 0.127378 | 0.314237 | 0.357918 | 0.001303 | 0.001157 | 0.001184 |
| optional_test_ranges_find.test | RUN | 0.107647 | 0.269149 | 0.331414 | 0.001007 | 0.001225 | 0.001044 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.149583 | 0.802989 | 0.477082 | 0.001274 | 0.001137 | 0.001079 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.118988 | 0.338720 | 0.356496 | 0.001332 | 0.001308 | 0.001169 |
| optional_test_ref_assign_const_int.test | RUN | 0.120281 | 0.352793 | 0.374089 | 0.001425 | 0.001354 | 0.001119 |
| optional_test_ref_converting_ctor.test | RUN | 0.135384 | 0.493756 | 0.408593 | 0.001218 | 0.001430 | 0.001083 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.115597 | 0.324749 | 0.354163 | 0.001220 | 0.001111 | 0.001138 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.110185 | 0.296490 | 0.339258 | 0.001341 | 0.001267 | 0.001117 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.111299 | 0.290338 | 0.336657 | 0.001378 | 0.001177 | 0.001131 |
| optional_test_ref_portable_minimum.test | RUN | 0.410069 | 1.621619 | 1.236836 | 0.001021 | 0.001228 | 0.001078 |
| optional_test_ref_move.test | RUN | 0.124053 | 0.308650 | 0.363199 | 0.001152 | 0.001247 | 0.001193 |
| optional_test_ref_to_val.test | RUN | 0.151362 | 0.626376 | 0.507320 | 0.001469 | 0.001252 | 0.001325 |
| optional_test_inplace_factory.test | RUN | 0.148741 | 0.585935 | 0.463608 | 0.001252 | 0.001244 | 0.001157 |
| optional_test_io.test | RUN | 0.147136 | 0.647596 | 0.470266 | 0.001265 | 0.001264 | 0.001178 |
| optional_test_move.test | RUN | 0.127676 | 0.431251 | 0.417724 | 0.001266 | 0.001118 | 0.001047 |
| optional_test_noexcept_move.test | RUN | 0.080620 | 0.182920 | 0.216047 | 0.000562 | 0.000547 | 0.001055 |
| optional_test_cmp_none.test | RUN | 0.115059 | 0.297094 | 0.345143 | 0.001360 | 0.001227 | 0.001129 |
| optional_test_value_access.test | RUN | 0.138603 | 0.515562 | 0.454626 | 0.001394 | 0.000904 | 0.001231 |
| optional_test_emplace.test | RUN | 0.141114 | 0.500734 | 0.469578 | 0.001199 | 0.001127 | 0.001121 |
| optional_test_minimum_requirements.test | RUN | 0.123239 | 0.400580 | 0.412683 | 0.000999 | 0.001137 | 0.001108 |
| optional_test_msvc_bug_workaround.test | RUN | 0.112841 | 0.273981 | 0.331118 | 0.001302 | 0.001322 | 0.001229 |
| optional_test_member_T.test | RUN | 0.111644 | 0.271929 | 0.330086 | 0.001224 | 0.001153 | 0.001048 |
| optional_test_tc_base.test | RUN | 0.107982 | 0.274593 | 0.334252 | 0.001220 | 0.001267 | 0.001119 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.083831 | 0.189409 | 0.222008 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.075747 | 0.186417 | 0.210184 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.075043 | 0.168179 | 0.194827 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.092861 | 0.231613 | 0.303510 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.067092 | 0.167965 | 0.194422 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.073707 | 0.170156 | 0.198159 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.072713 | 0.168180 | 0.200303 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.067378 | 0.168748 | 0.196209 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.072000 | 0.166064 | 0.194531 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.073726 | 0.167996 | 0.195564 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.069954 | 0.166105 | 0.194424 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.118765 | 0.272060 | 0.331018 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.117686 | 0.266400 | 0.339901 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.068577 | 0.169709 | 0.195473 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.073880 | 0.171585 | 0.199319 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.069285 | 0.167785 | 0.195194 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.073896 | 0.167434 | 0.195564 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.072576 | 0.169519 | 0.196793 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.072646 | 0.163693 | 0.197426 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.071244 | 0.169579 | 0.198682 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.073621 | 0.168847 | 0.193828 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.073127 | 0.171513 | 0.199061 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.074020 | 0.170919 | 0.196202 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.098891 | 0.224672 | 0.287578 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.077693 | 0.189287 | 0.240910 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.073974 | 0.174274 | 0.202630 | — | — | — |
| optional_test_static_properties.test | RUN | 0.169199 | 0.386934 | 0.502323 | 0.001292 | 0.001336 | 0.001305 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.073113 | 0.185882 | 0.217360 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.079209 | 0.190897 | 0.218032 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.076480 | 0.178179 | 0.204002 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.086706 | 0.228808 | 0.280789 | 0.001138 | 0.001265 | 0.000918 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.093746 | 0.233658 | 0.278395 | 0.001295 | 0.001043 | 0.001057 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.087464 | 0.227442 | 0.276422 | 0.001387 | 0.001210 | 0.001104 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.089615 | 0.238950 | 0.278898 | 0.001001 | 0.000914 | 0.001214 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.082670 | 0.157425 | 0.200348 | 0.000972 | 0.000865 | 0.000820 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.049889 | 0.148646 | 0.161866 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.999×, 0.991× | 1.002× |
| clang | 1.014× | 1.017×, 1.011× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000836s | 0.000822s | 0.000828s | byte equality observed |
| optional_test_assign.test | 10 | 0.000780s | 0.000781s | 0.000781s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000797s | 0.000800s | 0.000787s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000792s | 0.000823s | 0.000801s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000808s | 0.000785s | 0.000795s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000782s | 0.000766s | 0.000800s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000798s | 0.000782s | 0.000798s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000806s | 0.000798s | 0.000813s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000781s | 0.000801s | 0.000812s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000794s | 0.000792s | 0.000802s | byte equality observed |
| optional_test_hash.test | 10 | 0.000801s | 0.000798s | 0.000831s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000817s | 0.000795s | 0.000793s | byte equality observed |
| optional_test_io.test | 10 | 0.000813s | 0.000799s | 0.000787s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000795s | 0.000798s | 0.000774s | byte equality observed |
| optional_test_map.test | 10 | 0.000773s | 0.000779s | 0.000781s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000797s | 0.000779s | 0.000823s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000821s | 0.000798s | 0.000834s | byte equality observed |
| optional_test_move.test | 10 | 0.000807s | 0.000819s | 0.000795s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000776s | 0.000773s | 0.000813s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000358s | 0.000359s | 0.000783s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000780s | 0.000767s | 0.000774s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000800s | 0.000786s | 0.000796s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000775s | 0.000811s | 0.000819s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000796s | 0.000818s | 0.000782s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000777s | 0.000803s | 0.000795s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000781s | 0.000797s | 0.000816s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000778s | 0.000797s | 0.000787s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000792s | 0.000778s | 0.000763s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000782s | 0.000792s | 0.000774s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000820s | 0.000794s | 0.000819s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000808s | 0.000795s | 0.000801s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000805s | 0.000763s | 0.000813s | byte equality observed |
| optional_test_swap.test | 10 | 0.000791s | 0.000781s | 0.000777s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000773s | 0.000808s | 0.000785s | byte equality observed |
| optional_test_tie.test | 10 | 0.000798s | 0.000769s | 0.000795s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000834s | 0.000790s | 0.000805s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000785s | 0.000749s | 0.000764s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000757s | 0.000760s | 0.000772s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000778s | 0.000778s | 0.000799s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
