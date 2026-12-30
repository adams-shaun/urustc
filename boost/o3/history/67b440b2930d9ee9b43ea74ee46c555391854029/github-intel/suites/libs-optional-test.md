# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.214330 | 1.364729 | 0.750841 | 0.001256 | 0.001331 | 0.001265 |
| optional_test_assign.test | RUN | 0.105522 | 0.282590 | 0.335772 | 0.001284 | 0.001311 | 0.001175 |
| optional_test_swap.test | RUN | 0.118309 | 0.353209 | 0.368586 | 0.001226 | 0.001443 | 0.001156 |
| optional_test_constexpr.test | COMPILE | 0.077867 | 0.188102 | 0.215826 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.115363 | 0.455348 | 0.350454 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.076688 | 0.187070 | 0.207774 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.124082 | 0.362404 | 0.411582 | 0.001175 | 0.001406 | 0.001245 |
| optional_test_constructors.test | RUN | 0.254566 | 1.355252 | 1.071128 | 0.001140 | 0.001404 | 0.001130 |
| optional_test_convert_from_T.test | RUN | 0.115503 | 0.294532 | 0.364069 | 0.001307 | 0.001406 | 0.001291 |
| optional_test_convert_assign.test | RUN | 0.112030 | 0.282949 | 0.336081 | 0.001014 | 0.001235 | 0.001065 |
| optional_test_empty_braces.test | RUN | 0.109671 | 0.287162 | 0.334404 | 0.001195 | 0.001571 | 0.001190 |
| optional_test_make_optional.test | RUN | 0.154615 | 0.440330 | 0.555188 | 0.001326 | 0.001318 | 0.001377 |
| optional_test_flat_map.test | RUN | 0.167210 | 0.522557 | 0.598169 | 0.001145 | 0.001245 | 0.001112 |
| optional_test_hash.test | RUN | 0.138486 | 0.413848 | 0.446133 | 0.001193 | 0.001253 | 0.001103 |
| optional_test_map.test | RUN | 0.174660 | 0.501279 | 0.638197 | 0.001255 | 0.001264 | 0.001017 |
| optional_test_tie.test | RUN | 0.119287 | 0.315248 | 0.359220 | 0.001094 | 0.001192 | 0.001224 |
| optional_test_ranges_find.test | RUN | 0.109744 | 0.271413 | 0.331179 | 0.001230 | 0.001560 | 0.001062 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.148899 | 0.825325 | 0.477563 | 0.001256 | 0.001201 | 0.001139 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.120783 | 0.345691 | 0.362887 | 0.001426 | 0.001454 | 0.001122 |
| optional_test_ref_assign_const_int.test | RUN | 0.118760 | 0.360304 | 0.365453 | 0.001294 | 0.001381 | 0.001096 |
| optional_test_ref_converting_ctor.test | RUN | 0.137889 | 0.500026 | 0.400284 | 0.001141 | 0.001414 | 0.001072 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.116544 | 0.333155 | 0.359607 | 0.001105 | 0.001289 | 0.001201 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.110537 | 0.304216 | 0.342114 | 0.001644 | 0.001290 | 0.001153 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.109852 | 0.294836 | 0.332320 | 0.001282 | 0.001212 | 0.001151 |
| optional_test_ref_portable_minimum.test | RUN | 0.467490 | 1.655203 | 1.234912 | 0.001079 | 0.001373 | 0.001202 |
| optional_test_ref_move.test | RUN | 0.120174 | 0.319889 | 0.351834 | 0.001157 | 0.001436 | 0.001228 |
| optional_test_ref_to_val.test | RUN | 0.148025 | 0.646685 | 0.499512 | 0.001389 | 0.001237 | 0.001178 |
| optional_test_inplace_factory.test | RUN | 0.147043 | 0.590667 | 0.461708 | 0.001202 | 0.001350 | 0.001161 |
| optional_test_io.test | RUN | 0.139628 | 0.656510 | 0.475363 | 0.001254 | 0.001625 | 0.001248 |
| optional_test_move.test | RUN | 0.129283 | 0.435897 | 0.412939 | 0.001173 | 0.001361 | 0.001063 |
| optional_test_noexcept_move.test | RUN | 0.078318 | 0.190123 | 0.213844 | 0.000469 | 0.000570 | 0.001178 |
| optional_test_cmp_none.test | RUN | 0.111828 | 0.307436 | 0.335910 | 0.001344 | 0.001390 | 0.001193 |
| optional_test_value_access.test | RUN | 0.137746 | 0.529136 | 0.463310 | 0.001266 | 0.001330 | 0.001134 |
| optional_test_emplace.test | RUN | 0.138060 | 0.510682 | 0.468798 | 0.001212 | 0.001305 | 0.001089 |
| optional_test_minimum_requirements.test | RUN | 0.126739 | 0.406030 | 0.396345 | 0.000959 | 0.001163 | 0.001139 |
| optional_test_msvc_bug_workaround.test | RUN | 0.109121 | 0.281019 | 0.329531 | 0.001286 | 0.001360 | 0.001131 |
| optional_test_member_T.test | RUN | 0.108998 | 0.279073 | 0.327892 | 0.001245 | 0.001225 | 0.001105 |
| optional_test_tc_base.test | RUN | 0.112006 | 0.279906 | 0.332542 | 0.001278 | 0.001290 | 0.001132 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.082921 | 0.191356 | 0.213820 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.079379 | 0.186275 | 0.206016 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.072446 | 0.172212 | 0.196349 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.097996 | 0.241508 | 0.304934 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.070926 | 0.173506 | 0.197792 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.073053 | 0.172496 | 0.198325 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.073386 | 0.176886 | 0.198143 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.070992 | 0.170503 | 0.196058 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.071209 | 0.170983 | 0.193769 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.067175 | 0.170316 | 0.195533 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.070984 | 0.174148 | 0.190941 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.119248 | 0.273380 | 0.338600 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.117385 | 0.275832 | 0.336304 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.071320 | 0.170418 | 0.190469 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.072930 | 0.176978 | 0.197567 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.070287 | 0.168939 | 0.191067 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.072571 | 0.170334 | 0.195084 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.072875 | 0.173917 | 0.197191 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.071456 | 0.172700 | 0.193648 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.071937 | 0.171323 | 0.191508 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.071317 | 0.171302 | 0.194010 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.070539 | 0.174412 | 0.195584 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.071411 | 0.174647 | 0.196875 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.098147 | 0.231270 | 0.287487 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.076564 | 0.189020 | 0.237132 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.072592 | 0.176860 | 0.202005 | — | — | — |
| optional_test_static_properties.test | RUN | 0.168076 | 0.391914 | 0.506331 | 0.001245 | 0.001500 | 0.001096 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.073586 | 0.193401 | 0.215320 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.077254 | 0.193409 | 0.217581 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.074027 | 0.184097 | 0.204621 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.090047 | 0.235695 | 0.275783 | 0.001255 | 0.001215 | 0.001174 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.089096 | 0.237295 | 0.279541 | 0.001250 | 0.001180 | 0.001040 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.086932 | 0.233401 | 0.279505 | 0.000953 | 0.001271 | 0.000997 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.090906 | 0.242883 | 0.269612 | 0.001142 | 0.001500 | 0.001276 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.058951 | 0.155585 | 0.202542 | 0.000821 | 0.000943 | 0.000834 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.044199 | 0.143466 | 0.164716 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 1.010×, 0.977× | 0.999× |
| clang | 1.015× | 1.019×, 1.012× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000833s | 0.000846s | 0.000850s | byte equality observed |
| optional_test_assign.test | 10 | 0.000793s | 0.000789s | 0.000769s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000782s | 0.000768s | 0.000780s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000796s | 0.000788s | 0.000803s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000791s | 0.000772s | 0.000810s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000786s | 0.000764s | 0.000788s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000789s | 0.000787s | 0.000780s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000808s | 0.000816s | 0.000783s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000771s | 0.000786s | 0.000801s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000797s | 0.000782s | 0.000772s | byte equality observed |
| optional_test_hash.test | 10 | 0.000798s | 0.000760s | 0.000811s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000791s | 0.000776s | 0.000773s | byte equality observed |
| optional_test_io.test | 10 | 0.000804s | 0.000806s | 0.000791s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000778s | 0.000792s | 0.000765s | byte equality observed |
| optional_test_map.test | 10 | 0.000801s | 0.000798s | 0.000797s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000772s | 0.000815s | 0.000805s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000786s | 0.000814s | 0.000814s | byte equality observed |
| optional_test_move.test | 10 | 0.000790s | 0.000772s | 0.000825s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000774s | 0.000763s | 0.000789s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000371s | 0.000371s | 0.000780s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000776s | 0.000786s | 0.000780s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000782s | 0.000775s | 0.000794s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000782s | 0.000793s | 0.000798s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000793s | 0.000760s | 0.000792s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000789s | 0.000779s | 0.000772s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000780s | 0.000755s | 0.000799s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000784s | 0.000773s | 0.000788s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000798s | 0.000781s | 0.000782s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000799s | 0.000762s | 0.000781s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000835s | 0.000783s | 0.000827s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000801s | 0.000793s | 0.000754s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000808s | 0.000769s | 0.000779s | byte equality observed |
| optional_test_swap.test | 10 | 0.000805s | 0.000797s | 0.000789s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000800s | 0.000768s | 0.000800s | byte equality observed |
| optional_test_tie.test | 10 | 0.000772s | 0.000762s | 0.000838s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000802s | 0.000818s | 0.000814s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000746s | 0.000769s | 0.000777s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000761s | 0.000787s | 0.000776s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000770s | 0.000779s | 0.000769s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
