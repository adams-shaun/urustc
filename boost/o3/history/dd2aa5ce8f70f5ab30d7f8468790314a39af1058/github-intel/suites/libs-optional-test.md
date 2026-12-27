# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.219977 | 1.376727 | 0.768704 | 0.001532 | 0.001636 | 0.001300 |
| optional_test_assign.test | RUN | 0.111631 | 0.282416 | 0.364122 | 0.001337 | 0.001455 | 0.001203 |
| optional_test_swap.test | RUN | 0.120517 | 0.353489 | 0.397696 | 0.001250 | 0.001205 | 0.001172 |
| optional_test_constexpr.test | COMPILE | 0.081794 | 0.190288 | 0.230670 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.123805 | 0.474742 | 0.369985 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.080941 | 0.191146 | 0.224366 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.134185 | 0.373550 | 0.444612 | 0.001353 | 0.001434 | 0.001332 |
| optional_test_constructors.test | RUN | 0.278022 | 1.394475 | 1.128764 | 0.000956 | 0.001254 | 0.001422 |
| optional_test_convert_from_T.test | RUN | 0.123514 | 0.309984 | 0.368869 | 0.001478 | 0.001528 | 0.001243 |
| optional_test_convert_assign.test | RUN | 0.122437 | 0.298301 | 0.359294 | 0.001224 | 0.001265 | 0.001238 |
| optional_test_empty_braces.test | RUN | 0.106415 | 0.285324 | 0.363215 | 0.001467 | 0.001450 | 0.001254 |
| optional_test_make_optional.test | RUN | 0.167834 | 0.447781 | 0.583343 | 0.001472 | 0.001244 | 0.001286 |
| optional_test_flat_map.test | RUN | 0.183044 | 0.529884 | 0.652013 | 0.001160 | 0.001340 | 0.001458 |
| optional_test_hash.test | RUN | 0.149158 | 0.425757 | 0.478014 | 0.001260 | 0.001330 | 0.001383 |
| optional_test_map.test | RUN | 0.184263 | 0.512999 | 0.658724 | 0.001242 | 0.001259 | 0.001166 |
| optional_test_tie.test | RUN | 0.131043 | 0.326214 | 0.381914 | 0.001449 | 0.001365 | 0.001151 |
| optional_test_ranges_find.test | RUN | 0.120278 | 0.284889 | 0.342828 | 0.001196 | 0.001280 | 0.001309 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.157349 | 0.857775 | 0.504591 | 0.001364 | 0.001366 | 0.001383 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.125492 | 0.366562 | 0.387912 | 0.001374 | 0.001556 | 0.001380 |
| optional_test_ref_assign_const_int.test | RUN | 0.125323 | 0.383428 | 0.394317 | 0.001246 | 0.001224 | 0.001329 |
| optional_test_ref_converting_ctor.test | RUN | 0.143590 | 0.543169 | 0.418007 | 0.001411 | 0.001475 | 0.001264 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.124139 | 0.331545 | 0.374742 | 0.001252 | 0.001261 | 0.001166 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.120214 | 0.307244 | 0.352696 | 0.001615 | 0.001242 | 0.001233 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.120711 | 0.302757 | 0.353863 | 0.001365 | 0.001301 | 0.001239 |
| optional_test_ref_portable_minimum.test | RUN | 0.442006 | 1.517924 | 1.280011 | 0.001411 | 0.001433 | 0.001301 |
| optional_test_ref_move.test | RUN | 0.130820 | 0.318999 | 0.373079 | 0.001337 | 0.001454 | 0.001314 |
| optional_test_ref_to_val.test | RUN | 0.155162 | 0.662061 | 0.519710 | 0.001262 | 0.001316 | 0.001197 |
| optional_test_inplace_factory.test | RUN | 0.160390 | 0.604006 | 0.469838 | 0.001419 | 0.001344 | 0.001214 |
| optional_test_io.test | RUN | 0.154408 | 0.525988 | 0.497488 | 0.001361 | 0.001402 | 0.001143 |
| optional_test_move.test | RUN | 0.144272 | 0.468749 | 0.443487 | 0.001467 | 0.001253 | 0.001163 |
| optional_test_noexcept_move.test | RUN | 0.082659 | 0.208769 | 0.221871 | 0.000529 | 0.000572 | 0.001208 |
| optional_test_cmp_none.test | RUN | 0.123716 | 0.319736 | 0.365584 | 0.001313 | 0.001381 | 0.001270 |
| optional_test_value_access.test | RUN | 0.148795 | 0.532195 | 0.482040 | 0.001412 | 0.001390 | 0.001306 |
| optional_test_emplace.test | RUN | 0.145970 | 0.525910 | 0.481297 | 0.001413 | 0.001530 | 0.001229 |
| optional_test_minimum_requirements.test | RUN | 0.131880 | 0.417598 | 0.443589 | 0.001279 | 0.001437 | 0.001289 |
| optional_test_msvc_bug_workaround.test | RUN | 0.117114 | 0.280938 | 0.348180 | 0.001342 | 0.001262 | 0.001408 |
| optional_test_member_T.test | RUN | 0.121113 | 0.284444 | 0.354607 | 0.001360 | 0.001369 | 0.001229 |
| optional_test_tc_base.test | RUN | 0.115695 | 0.285119 | 0.349515 | 0.001331 | 0.001339 | 0.001191 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.084495 | 0.194820 | 0.222537 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.079612 | 0.191042 | 0.212891 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.077396 | 0.174120 | 0.196554 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.107923 | 0.245542 | 0.313988 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.076527 | 0.176040 | 0.204587 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.077751 | 0.178004 | 0.208943 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.078960 | 0.177535 | 0.208093 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.077908 | 0.177656 | 0.207279 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.075548 | 0.177948 | 0.199489 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.076220 | 0.179628 | 0.195839 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.076233 | 0.174139 | 0.197266 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.130189 | 0.281193 | 0.356547 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.124319 | 0.278413 | 0.345416 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.076656 | 0.175133 | 0.205159 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.079313 | 0.178343 | 0.206177 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.077406 | 0.170654 | 0.197468 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.079148 | 0.173212 | 0.202439 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.078957 | 0.175523 | 0.203250 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.077975 | 0.176776 | 0.197143 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.077426 | 0.173147 | 0.206165 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.075710 | 0.172844 | 0.209420 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.075159 | 0.177339 | 0.202765 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.074351 | 0.178337 | 0.204331 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.105531 | 0.233458 | 0.298662 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.083297 | 0.195837 | 0.249517 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.078663 | 0.176835 | 0.208538 | — | — | — |
| optional_test_static_properties.test | RUN | 0.184866 | 0.409127 | 0.519199 | 0.001451 | 0.001267 | 0.001216 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.083148 | 0.191473 | 0.228422 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.083726 | 0.192984 | 0.229882 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.080913 | 0.183082 | 0.215113 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.096600 | 0.249958 | 0.293685 | 0.001209 | 0.001091 | 0.001359 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.095941 | 0.253269 | 0.294073 | 0.001352 | 0.001182 | 0.001132 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.095666 | 0.244941 | 0.294277 | 0.001184 | 0.001222 | 0.001076 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.097287 | 0.245165 | 0.297007 | 0.001610 | 0.001366 | 0.001429 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.066901 | 0.157846 | 0.198484 | 0.000910 | 0.001005 | 0.000818 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.060673 | 0.141012 | 0.187562 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977× | 0.966×, 0.989× | 0.988× |
| clang | 1.028× | 1.030×, 1.026× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000887s | 0.000875s | 0.000871s | byte equality observed |
| optional_test_assign.test | 10 | 0.000819s | 0.000826s | 0.000811s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000806s | 0.000800s | 0.000811s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000833s | 0.000804s | 0.000808s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000808s | 0.000815s | 0.000813s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000823s | 0.000795s | 0.000788s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000806s | 0.000783s | 0.000795s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000834s | 0.000829s | 0.000811s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000782s | 0.000798s | 0.000819s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000817s | 0.000801s | 0.000805s | byte equality observed |
| optional_test_hash.test | 10 | 0.000817s | 0.000792s | 0.000828s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000806s | 0.000820s | 0.000803s | byte equality observed |
| optional_test_io.test | 10 | 0.000815s | 0.000836s | 0.000843s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000807s | 0.000800s | 0.000837s | byte equality observed |
| optional_test_map.test | 10 | 0.000798s | 0.000824s | 0.000821s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000804s | 0.000811s | 0.000808s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000839s | 0.000814s | 0.000854s | byte equality observed |
| optional_test_move.test | 10 | 0.000819s | 0.000799s | 0.000802s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000826s | 0.000807s | 0.000814s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000382s | 0.000365s | 0.000769s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000811s | 0.000814s | 0.000797s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000819s | 0.000789s | 0.000809s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000813s | 0.000793s | 0.000809s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000815s | 0.000796s | 0.000822s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000813s | 0.000813s | 0.000830s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000794s | 0.000799s | 0.000820s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000810s | 0.000795s | 0.000806s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000803s | 0.000815s | 0.000795s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000839s | 0.000792s | 0.000822s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000844s | 0.000828s | 0.000842s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000815s | 0.000797s | 0.000813s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000800s | 0.000793s | 0.000817s | byte equality observed |
| optional_test_swap.test | 10 | 0.000807s | 0.000793s | 0.000807s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000799s | 0.000770s | 0.000813s | byte equality observed |
| optional_test_tie.test | 10 | 0.000819s | 0.000786s | 0.000807s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000833s | 0.000831s | 0.000859s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000790s | 0.000775s | 0.000790s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000813s | 0.000794s | 0.000822s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000788s | 0.000784s | 0.000803s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
