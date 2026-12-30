# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.601804 | 2.520506 | 2.067981 | 0.003280 | 0.003049 | 0.002955 |
| test_increment.test | RUN | 0.569020 | 1.878852 | 1.761661 | 0.002871 | 0.003121 | 0.002778 |
| test_add.test | RUN | 0.743457 | 3.056777 | 2.640185 | 0.003479 | 0.003415 | 0.003317 |
| test_add_assign.test | RUN | 0.760449 | 3.272664 | 2.775975 | 0.003312 | 0.003313 | 0.003233 |
| test_callable.test | RUN | 1.250137 | 5.601379 | 6.083101 | 0.004775 | 0.004965 | 0.004807 |
| test_reference.test | RUN | 0.596614 | 2.254541 | 1.890119 | 0.003246 | 0.003342 | 0.003160 |
| test_construct.test | RUN | 2.787927 | 26.594334 | 18.317768 | 0.006318 | 0.006199 | 0.006150 |
| test_relaxed.test | RUN | 0.552129 | 1.622948 | 1.666885 | 0.002942 | 0.003003 | 0.002894 |
| test_assign.test | RUN | 7.773706 | 86.524835 | 64.464224 | 0.009624 | 0.005800 | 0.006385 |
| test_construct_ref.test | RUN | 0.826559 | 4.078683 | 2.775836 | 0.003914 | 0.003976 | 0.003854 |
| test_construct_cref.test | RUN | 0.821162 | 3.673526 | 3.454449 | 0.004448 | 0.004403 | 0.004401 |
| test_any_cast.test | RUN | 0.667710 | 3.897555 | 2.723374 | 0.003784 | 0.003897 | 0.003795 |
| test_binding_of.test | RUN | 0.547546 | 1.507206 | 1.594649 | 0.002877 | 0.002968 | 0.002887 |
| test_typeid_of.test | RUN | 0.571820 | 2.162223 | 1.797252 | 0.003241 | 0.003192 | 0.003122 |
| test_nested.test | RUN | 0.649635 | 2.098557 | 2.080707 | 0.003552 | 0.003088 | 0.002863 |
| test_less.test | RUN | 0.846936 | 4.095706 | 3.431960 | 0.003917 | 0.004107 | 0.003774 |
| test_equal.test | RUN | 0.774882 | 3.923579 | 2.833474 | 0.003648 | 0.003813 | 0.003338 |
| test_negate.test | RUN | 0.642008 | 1.534611 | 1.671679 | 0.003084 | 0.002813 | 0.002852 |
| test_dereference.test | RUN | 0.597084 | 2.039889 | 1.969819 | 0.002941 | 0.003206 | 0.003064 |
| test_subscript.test | RUN | 0.621183 | 2.272865 | 2.054499 | 0.003223 | 0.003200 | 0.003043 |
| test_forward_iterator.test | RUN | 0.923462 | 2.620470 | 2.478124 | 0.003246 | 0.003167 | 0.003079 |
| test_tuple.test | RUN | 0.645243 | 2.629839 | 2.141958 | 0.003197 | 0.003304 | 0.003186 |
| test_stream.test | RUN | 0.846881 | 4.207262 | 3.208312 | 0.004074 | 0.004187 | 0.003796 |
| test_deduced.test | RUN | 0.535260 | 1.507123 | 1.624596 | 0.003088 | 0.002810 | 0.002923 |
| test_same_type.test | RUN | 0.652330 | 2.069675 | 1.989366 | 0.003251 | 0.002849 | 0.003125 |
| test_member.test | RUN | 0.807917 | 4.146075 | 3.261636 | 0.004563 | 0.004393 | 0.004337 |
| test_null.test | RUN | 0.564476 | 2.010551 | 1.569795 | 0.003132 | 0.003168 | 0.002866 |
| test_free.test | RUN | 0.691211 | 3.450792 | 2.424053 | 0.003586 | 0.003837 | 0.003618 |
| test_is_empty.test | RUN | 0.525973 | 1.709030 | 1.463563 | 0.003074 | 0.002929 | 0.002709 |
| test_dynamic_any_cast.test | RUN | 1.015635 | 4.933949 | 4.665054 | 0.004387 | 0.004278 | 0.004296 |
| test_limits.test | RUN | 0.912263 | 3.409785 | 3.176981 | 0.003051 | 0.003383 | 0.003271 |
| test_param.test | COMPILE | 0.343629 | 0.963049 | 0.958349 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.340980 | 0.723623 | 0.861915 | — | — | — |
| test_sfinae.test | COMPILE | 0.353822 | 0.730365 | 0.862198 | — | — | — |
| test_interface_order.test | COMPILE | 0.341801 | 0.718015 | 0.864800 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.040158 | 0.069053 | 0.073751 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.337195 | 0.701695 | 0.837172 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.329399 | 0.713995 | 0.841334 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.332577 | 0.707614 | 0.801245 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.329918 | 0.714821 | 0.851838 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.332912 | 0.684927 | 0.769538 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.318795 | 0.694529 | 0.809090 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.327568 | 0.723789 | 0.770842 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.344383 | 0.711262 | 0.875924 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.330183 | 0.700078 | 0.817947 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.329274 | 0.703657 | 0.813438 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.327091 | 0.700040 | 0.830553 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.325931 | 0.718925 | 0.847621 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.336016 | 0.747061 | 0.799777 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.335269 | 0.728378 | 0.873503 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.331004 | 0.754972 | 0.873686 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.326270 | 0.712819 | 0.770701 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.333976 | 0.700843 | 0.870488 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.330594 | 0.719034 | 0.873371 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.333001 | 0.713800 | 0.815447 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.336003 | 0.699881 | 0.870950 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.337115 | 0.714612 | 0.871634 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.336784 | 0.717737 | 0.860305 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.250590 | 0.726338 | 0.866728 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.239017 | 0.460320 | 0.756992 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.974× | 0.969×, 0.978× | 1.014× |
| clang | 0.978× | 0.963×, 0.993× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.002238s | 0.002070s | 0.002218s | byte equality observed |
| test_add_assign.test | 10 | 0.002301s | 0.002158s | 0.002208s | byte equality observed |
| test_any_cast.test | 9 | 0.002589s | 0.002403s | 0.002537s | byte equality observed |
| test_assign.test | 4 | 0.007294s | 0.006029s | 0.006885s | byte equality observed |
| test_binding.test | 10 | 0.002186s | 0.002148s | 0.002101s | byte equality observed |
| test_binding_of.test | 10 | 0.002069s | 0.002052s | 0.002011s | byte equality observed |
| test_callable.test | 8 | 0.003147s | 0.003143s | 0.003086s | byte equality observed |
| test_construct.test | 6 | 0.004124s | 0.004079s | 0.004020s | byte equality observed |
| test_construct_cref.test | 8 | 0.002916s | 0.002838s | 0.002800s | byte equality observed |
| test_construct_ref.test | 9 | 0.002664s | 0.002659s | 0.002606s | byte equality observed |
| test_deduced.test | 9 | 0.002084s | 0.002034s | 0.002000s | byte equality observed |
| test_dereference.test | 9 | 0.002175s | 0.002143s | 0.002110s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002881s | 0.002843s | 0.002837s | byte equality observed |
| test_equal.test | 9 | 0.002455s | 0.002437s | 0.002398s | byte equality observed |
| test_forward_iterator.test | 10 | 0.002191s | 0.002144s | 0.002119s | byte equality observed |
| test_free.test | 9 | 0.002457s | 0.002505s | 0.002419s | byte equality observed |
| test_increment.test | 10 | 0.002104s | 0.002089s | 0.002033s | byte equality observed |
| test_is_empty.test | 10 | 0.002120s | 0.002081s | 0.002097s | byte equality observed |
| test_less.test | 9 | 0.002674s | 0.002592s | 0.002578s | byte equality observed |
| test_limits.test | 10 | 0.002273s | 0.002287s | 0.002234s | byte equality observed |
| test_member.test | 7 | 0.002949s | 0.002938s | 0.002879s | byte equality observed |
| test_negate.test | 10 | 0.002053s | 0.002031s | 0.002017s | byte equality observed |
| test_nested.test | 10 | 0.002093s | 0.002105s | 0.002052s | byte equality observed |
| test_null.test | 10 | 0.002182s | 0.002096s | 0.002108s | byte equality observed |
| test_reference.test | 8 | 0.002198s | 0.002229s | 0.002155s | byte equality observed |
| test_relaxed.test | 10 | 0.002099s | 0.002048s | 0.002051s | byte equality observed |
| test_same_type.test | 10 | 0.002193s | 0.002162s | 0.002097s | byte equality observed |
| test_stream.test | 8 | 0.002812s | 0.002763s | 0.002677s | byte equality observed |
| test_subscript.test | 10 | 0.002199s | 0.002193s | 0.002191s | byte equality observed |
| test_tuple.test | 10 | 0.002202s | 0.002186s | 0.002135s | byte equality observed |
| test_typeid_of.test | 9 | 0.002206s | 0.002162s | 0.002173s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
