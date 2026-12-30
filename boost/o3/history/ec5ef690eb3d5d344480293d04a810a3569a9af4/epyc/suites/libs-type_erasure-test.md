# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.417474 | 1.636377 | 1.399779 | 0.003150 | 0.003225 | 0.003162 |
| test_increment.test | RUN | 0.426265 | 1.254457 | 1.144593 | 0.002537 | 0.003226 | 0.003091 |
| test_add.test | RUN | 0.511430 | 2.030152 | 1.756260 | 0.003371 | 0.003241 | 0.003234 |
| test_add_assign.test | RUN | 0.532434 | 2.131152 | 1.827290 | 0.003157 | 0.003485 | 0.003439 |
| test_callable.test | RUN | 0.885112 | 3.823941 | 4.089362 | 0.005584 | 0.005800 | 0.005710 |
| test_reference.test | RUN | 0.413217 | 1.521334 | 1.231039 | 0.003157 | 0.003557 | 0.003318 |
| test_construct.test | RUN | 1.692711 | 20.004910 | 12.333176 | 0.008293 | 0.007286 | 0.007216 |
| test_relaxed.test | RUN | 0.390980 | 1.086004 | 1.092837 | 0.003026 | 0.003065 | 0.002858 |
| test_assign.test | RUN | 4.584593 | 61.252708 | 45.827406 | 0.009630 | 0.007190 | 0.007381 |
| test_construct_ref.test | RUN | 0.531932 | 2.549901 | 1.810805 | 0.004220 | 0.004424 | 0.004054 |
| test_construct_cref.test | RUN | 0.584667 | 2.471727 | 2.317973 | 0.005081 | 0.005241 | 0.005024 |
| test_any_cast.test | RUN | 0.472389 | 2.491647 | 1.722644 | 0.004220 | 0.003910 | 0.003878 |
| test_binding_of.test | RUN | 0.392170 | 1.015507 | 1.039538 | 0.002860 | 0.002935 | 0.002925 |
| test_typeid_of.test | RUN | 0.413764 | 1.366619 | 1.192545 | 0.003413 | 0.003272 | 0.003204 |
| test_nested.test | RUN | 0.452721 | 1.363776 | 1.388578 | 0.003219 | 0.003113 | 0.003043 |
| test_less.test | RUN | 0.609363 | 2.658999 | 2.177653 | 0.005176 | 0.004528 | 0.004412 |
| test_equal.test | RUN | 0.548523 | 2.516768 | 1.948568 | 0.003888 | 0.004076 | 0.004030 |
| test_negate.test | RUN | 0.405788 | 1.008658 | 1.092154 | 0.002995 | 0.002814 | 0.003029 |
| test_dereference.test | RUN | 0.506648 | 1.339075 | 1.208495 | 0.003450 | 0.003372 | 0.002947 |
| test_subscript.test | RUN | 0.459748 | 1.441711 | 1.405609 | 0.003441 | 0.003237 | 0.003321 |
| test_forward_iterator.test | RUN | 0.534053 | 1.712575 | 1.450206 | 0.003384 | 0.003442 | 0.003328 |
| test_tuple.test | RUN | 0.467586 | 1.732453 | 1.447141 | 0.003649 | 0.003542 | 0.003322 |
| test_stream.test | RUN | 0.625088 | 2.902287 | 2.343317 | 0.004638 | 0.004616 | 0.004728 |
| test_deduced.test | RUN | 0.394482 | 1.088079 | 1.016692 | 0.003061 | 0.002680 | 0.003056 |
| test_same_type.test | RUN | 0.447907 | 1.349445 | 1.360780 | 0.003746 | 0.003263 | 0.003177 |
| test_member.test | RUN | 0.579618 | 2.803847 | 1.972001 | 0.005098 | 0.005178 | 0.004583 |
| test_null.test | RUN | 0.400827 | 1.336079 | 1.134304 | 0.003099 | 0.003095 | 0.003078 |
| test_free.test | RUN | 0.486544 | 2.308637 | 1.664329 | 0.003653 | 0.004281 | 0.004054 |
| test_is_empty.test | RUN | 0.375228 | 1.154170 | 1.075294 | 0.003102 | 0.003291 | 0.003027 |
| test_dynamic_any_cast.test | RUN | 0.681008 | 3.459301 | 3.207551 | 0.004651 | 0.004688 | 0.004555 |
| test_limits.test | RUN | 0.639608 | 2.311952 | 1.974218 | 0.003033 | 0.003325 | 0.003242 |
| test_param.test | COMPILE | 0.258164 | 0.615090 | 0.686199 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.252964 | 0.504874 | 0.654306 | — | — | — |
| test_sfinae.test | COMPILE | 0.248944 | 0.521071 | 0.636007 | — | — | — |
| test_interface_order.test | COMPILE | 0.246293 | 0.470188 | 0.556568 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.032992 | 0.052522 | 0.053726 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.230124 | 0.463526 | 0.546939 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.233581 | 0.463706 | 0.560063 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.232392 | 0.459620 | 0.553349 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.230744 | 0.463319 | 0.567458 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.228607 | 0.465642 | 0.502895 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.221543 | 0.453495 | 0.550395 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.231974 | 0.490025 | 0.579722 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.241960 | 0.505972 | 0.537998 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.231236 | 0.477518 | 0.577961 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.238139 | 0.455278 | 0.577402 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.235528 | 0.458799 | 0.503787 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.238898 | 0.474734 | 0.586736 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.230098 | 0.455437 | 0.523860 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.238137 | 0.488848 | 0.592168 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.231773 | 0.490550 | 0.595122 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.236724 | 0.467848 | 0.494597 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.236787 | 0.446718 | 0.580641 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.238030 | 0.478435 | 0.581799 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.239708 | 0.473593 | 0.516963 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.241271 | 0.455481 | 0.586160 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.232143 | 0.498658 | 0.594447 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.234551 | 0.478624 | 0.567541 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.215388 | 0.465268 | 0.586712 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.224232 | 0.458409 | 0.513302 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973× | 0.978×, 0.969× | 1.002× |
| clang | 0.979× | 0.978×, 0.979× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001889s | 0.001858s | 0.001853s | byte equality observed |
| test_add_assign.test | 10 | 0.001870s | 0.001795s | 0.001797s | byte equality observed |
| test_any_cast.test | 9 | 0.002141s | 0.002074s | 0.002072s | byte equality observed |
| test_assign.test | 4 | 0.005452s | 0.004837s | 0.005310s | byte equality observed |
| test_binding.test | 10 | 0.001731s | 0.001690s | 0.001662s | byte equality observed |
| test_binding_of.test | 10 | 0.001608s | 0.001558s | 0.001554s | byte equality observed |
| test_callable.test | 7 | 0.002874s | 0.002831s | 0.002809s | byte equality observed |
| test_construct.test | 6 | 0.003754s | 0.003802s | 0.003697s | byte equality observed |
| test_construct_cref.test | 7 | 0.002615s | 0.002601s | 0.002561s | byte equality observed |
| test_construct_ref.test | 8 | 0.002300s | 0.002247s | 0.002268s | byte equality observed |
| test_deduced.test | 10 | 0.001595s | 0.001594s | 0.001543s | byte equality observed |
| test_dereference.test | 10 | 0.001710s | 0.001662s | 0.001701s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002545s | 0.002482s | 0.002478s | byte equality observed |
| test_equal.test | 9 | 0.002122s | 0.002066s | 0.002046s | byte equality observed |
| test_forward_iterator.test | 8 | 0.001755s | 0.001662s | 0.001681s | byte equality observed |
| test_free.test | 8 | 0.002083s | 0.002070s | 0.002027s | byte equality observed |
| test_increment.test | 10 | 0.001664s | 0.001612s | 0.001635s | byte equality observed |
| test_is_empty.test | 10 | 0.001648s | 0.001622s | 0.001598s | byte equality observed |
| test_less.test | 8 | 0.002300s | 0.002236s | 0.002249s | byte equality observed |
| test_limits.test | 10 | 0.001839s | 0.001768s | 0.001783s | byte equality observed |
| test_member.test | 7 | 0.002640s | 0.002596s | 0.002594s | byte equality observed |
| test_negate.test | 8 | 0.001614s | 0.001560s | 0.001565s | byte equality observed |
| test_nested.test | 10 | 0.001661s | 0.001589s | 0.001606s | byte equality observed |
| test_null.test | 9 | 0.001738s | 0.001742s | 0.001703s | byte equality observed |
| test_reference.test | 9 | 0.001817s | 0.001752s | 0.001760s | byte equality observed |
| test_relaxed.test | 10 | 0.001642s | 0.001628s | 0.001607s | byte equality observed |
| test_same_type.test | 10 | 0.001723s | 0.001686s | 0.001679s | byte equality observed |
| test_stream.test | 8 | 0.002419s | 0.002371s | 0.002444s | byte equality observed |
| test_subscript.test | 10 | 0.001781s | 0.001735s | 0.001755s | byte equality observed |
| test_tuple.test | 10 | 0.001803s | 0.001746s | 0.001797s | byte equality observed |
| test_typeid_of.test | 10 | 0.001816s | 0.001764s | 0.001782s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
