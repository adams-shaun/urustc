# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.338753 | 1.849403 | 1.124848 | 0.002262 | 0.002208 | 0.002741 |
| optional_test_assign.test | RUN | 0.178203 | 0.411227 | 0.540383 | 0.002344 | 0.002400 | 0.001886 |
| optional_test_swap.test | RUN | 0.191044 | 0.493546 | 0.577304 | 0.001476 | 0.002420 | 0.001834 |
| optional_test_constexpr.test | COMPILE | 0.129003 | 0.283838 | 0.344773 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.196019 | 0.651490 | 0.574790 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.123154 | 0.275135 | 0.353594 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.200818 | 0.512662 | 0.663415 | 0.002241 | 0.002420 | 0.002417 |
| optional_test_constructors.test | RUN | 0.398391 | 1.843382 | 1.622480 | 0.002346 | 0.002152 | 0.002568 |
| optional_test_convert_from_T.test | RUN | 0.192244 | 0.429168 | 0.530401 | 0.002106 | 0.002044 | 0.002240 |
| optional_test_convert_assign.test | RUN | 0.178818 | 0.404607 | 0.571910 | 0.002128 | 0.002104 | 0.002361 |
| optional_test_empty_braces.test | RUN | 0.189069 | 0.401854 | 0.526267 | 0.002338 | 0.002267 | 0.002486 |
| optional_test_make_optional.test | RUN | 0.267942 | 0.630354 | 0.873150 | 0.002183 | 0.002126 | 0.002556 |
| optional_test_flat_map.test | RUN | 0.271829 | 0.756600 | 0.884272 | 0.002060 | 0.002212 | 0.002398 |
| optional_test_hash.test | RUN | 0.227822 | 0.596277 | 0.707550 | 0.001872 | 0.002124 | 0.002644 |
| optional_test_map.test | RUN | 0.274863 | 0.720648 | 0.966960 | 0.001803 | 0.001850 | 0.002202 |
| optional_test_tie.test | RUN | 0.201231 | 0.460252 | 0.546761 | 0.002061 | 0.002456 | 0.002200 |
| optional_test_ranges_find.test | RUN | 0.176814 | 0.428040 | 0.541213 | 0.002190 | 0.001930 | 0.001657 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.232587 | 1.158765 | 0.714271 | 0.002274 | 0.001920 | 0.002540 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.199680 | 0.493473 | 0.545905 | 0.001996 | 0.002079 | 0.002380 |
| optional_test_ref_assign_const_int.test | RUN | 0.201925 | 0.517384 | 0.604560 | 0.002119 | 0.002201 | 0.002367 |
| optional_test_ref_converting_ctor.test | RUN | 0.222432 | 0.708067 | 0.657712 | 0.001900 | 0.002622 | 0.001914 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.195518 | 0.459369 | 0.508484 | 0.002059 | 0.002319 | 0.002486 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.179973 | 0.448844 | 0.539979 | 0.002264 | 0.001637 | 0.002182 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.186804 | 0.438604 | 0.543136 | 0.002457 | 0.002388 | 0.002310 |
| optional_test_ref_portable_minimum.test | RUN | 0.713645 | 2.292333 | 1.896699 | 0.002078 | 0.002064 | 0.001873 |
| optional_test_ref_move.test | RUN | 0.191558 | 0.447484 | 0.583501 | 0.002442 | 0.002206 | 0.002380 |
| optional_test_ref_to_val.test | RUN | 0.245327 | 0.906850 | 0.772022 | 0.002523 | 0.002210 | 0.002228 |
| optional_test_inplace_factory.test | RUN | 0.246011 | 0.839473 | 0.688868 | 0.002320 | 0.002584 | 0.002493 |
| optional_test_io.test | RUN | 0.228731 | 0.934830 | 0.730712 | 0.002019 | 0.002134 | 0.002110 |
| optional_test_move.test | RUN | 0.218891 | 0.637681 | 0.613403 | 0.002202 | 0.002254 | 0.002208 |
| optional_test_noexcept_move.test | RUN | 0.130119 | 0.288891 | 0.337015 | 0.000739 | 0.000895 | 0.002344 |
| optional_test_cmp_none.test | RUN | 0.188293 | 0.438841 | 0.549265 | 0.002122 | 0.002510 | 0.002466 |
| optional_test_value_access.test | RUN | 0.222080 | 0.737790 | 0.705369 | 0.002311 | 0.002268 | 0.002569 |
| optional_test_emplace.test | RUN | 0.221360 | 0.730975 | 0.692586 | 0.002388 | 0.002463 | 0.002368 |
| optional_test_minimum_requirements.test | RUN | 0.205331 | 0.555195 | 0.637926 | 0.002325 | 0.001806 | 0.002148 |
| optional_test_msvc_bug_workaround.test | RUN | 0.187312 | 0.394599 | 0.534039 | 0.002118 | 0.002396 | 0.001909 |
| optional_test_member_T.test | RUN | 0.176524 | 0.406188 | 0.488305 | 0.001967 | 0.002060 | 0.002048 |
| optional_test_tc_base.test | RUN | 0.182354 | 0.415706 | 0.510612 | 0.002388 | 0.001976 | 0.002108 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.138640 | 0.278830 | 0.365105 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.130533 | 0.281084 | 0.316857 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.121820 | 0.248963 | 0.317408 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.167912 | 0.362721 | 0.475950 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.118019 | 0.257104 | 0.320482 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.120231 | 0.272926 | 0.323578 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.122612 | 0.262722 | 0.318200 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.125230 | 0.254018 | 0.331773 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.117484 | 0.254275 | 0.308350 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.126086 | 0.260851 | 0.335246 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.128194 | 0.248404 | 0.321383 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.199578 | 0.416613 | 0.528757 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.199257 | 0.416619 | 0.520130 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.119068 | 0.249409 | 0.325079 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.122289 | 0.266838 | 0.327468 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.116789 | 0.247646 | 0.314870 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.118991 | 0.253369 | 0.318101 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.120247 | 0.253203 | 0.298333 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.122092 | 0.257631 | 0.307196 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.120605 | 0.247182 | 0.305627 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.118013 | 0.249144 | 0.302454 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.116965 | 0.253154 | 0.295894 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.122151 | 0.265326 | 0.305907 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.165000 | 0.342732 | 0.457643 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.124326 | 0.271087 | 0.374062 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.126221 | 0.257625 | 0.310490 | — | — | — |
| optional_test_static_properties.test | RUN | 0.294930 | 0.567723 | 0.789759 | 0.002340 | 0.002449 | 0.002302 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.127400 | 0.276930 | 0.340705 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.128922 | 0.270915 | 0.344699 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.122207 | 0.256746 | 0.329320 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.146691 | 0.336499 | 0.401736 | 0.002252 | 0.002072 | 0.001995 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.143594 | 0.347497 | 0.441444 | 0.001686 | 0.002000 | 0.001580 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.143652 | 0.340417 | 0.443709 | 0.001828 | 0.001592 | 0.001509 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.138637 | 0.349050 | 0.410285 | 0.001767 | 0.001920 | 0.001798 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.103341 | 0.258101 | 0.329771 | 0.001714 | 0.001744 | 0.001634 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.090650 | 0.252904 | 0.309827 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.967×† | 0.910×, 1.025× | 1.004× |
| clang | 1.004× | 1.012×, 0.996× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001252s | 0.001207s | 0.001246s | byte equality observed |
| optional_test_assign.test | 10 | 0.001201s | 0.001151s | 0.001168s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001152s | 0.001156s | 0.001141s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001182s | 0.001151s | 0.001136s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001149s | 0.001140s | 0.001106s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001133s | 0.001138s | 0.001121s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001153s | 0.001151s | 0.001126s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001161s | 0.001183s | 0.001167s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001131s | 0.001143s | 0.001131s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001135s | 0.001137s | 0.001121s | byte equality observed |
| optional_test_hash.test | 10 | 0.001191s | 0.001120s | 0.001138s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001171s | 0.001135s | 0.001178s | byte equality observed |
| optional_test_io.test | 10 | 0.001197s | 0.001168s | 0.001162s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001199s | 0.001182s | 0.001151s | byte equality observed |
| optional_test_map.test | 10 | 0.001166s | 0.001137s | 0.001113s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001155s | 0.001126s | 0.001144s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001203s | 0.001155s | 0.001164s | byte equality observed |
| optional_test_move.test | 10 | 0.001163s | 0.001141s | 0.001146s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001152s | 0.001140s | 0.001131s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000555s | 0.000537s | 0.001118s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001179s | 0.001118s | 0.001121s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001148s | 0.001104s | 0.001131s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001144s | 0.001181s | 0.001126s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001175s | 0.001174s | 0.001149s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001228s | 0.001236s | 0.001110s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001204s | 0.001180s | 0.001115s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001191s | 0.001194s | 0.001097s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001203s | 0.001217s | 0.001092s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001214s | 0.001242s | 0.001083s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001224s | 0.001238s | 0.001166s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001198s | 0.001228s | 0.001095s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001140s | 0.001266s | 0.001102s | byte equality observed |
| optional_test_swap.test | 10 | 0.001152s | 0.001181s | 0.001115s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001171s | 0.001173s | 0.001117s | byte equality observed |
| optional_test_tie.test | 10 | 0.001212s | 0.001177s | 0.001122s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001238s | 0.001211s | 0.001142s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001160s | 0.001147s | 0.001077s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001215s | 0.001150s | 0.001126s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001177s | 0.001153s | 0.001106s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
