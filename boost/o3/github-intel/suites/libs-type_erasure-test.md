# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.436526 | 1.783005 | 1.479612 | 0.002507 | 0.002393 | 0.002226 |
| test_increment.test | RUN | 0.425239 | 1.355185 | 1.294999 | 0.002276 | 0.002282 | 0.002025 |
| test_add.test | RUN | 0.547164 | 2.204437 | 1.949570 | 0.002334 | 0.002536 | 0.002353 |
| test_add_assign.test | RUN | 0.553124 | 2.363717 | 2.004497 | 0.002381 | 0.002499 | 0.002353 |
| test_callable.test | RUN | 0.938911 | 4.085221 | 4.470640 | 0.003382 | 0.003550 | 0.003331 |
| test_reference.test | RUN | 0.442546 | 1.633366 | 1.335287 | 0.002503 | 0.002336 | 0.002137 |
| test_construct.test | RUN | 1.931994 | 19.926101 | 13.597914 | 0.004348 | 0.004477 | 0.004090 |
| test_relaxed.test | RUN | 0.408969 | 1.158564 | 1.206239 | 0.002770 | 0.002378 | 0.002072 |
| test_assign.test | RUN | 5.470153 | 64.395279 | 46.814296 | 0.006727 | 0.004200 | 0.004382 |
| test_construct_ref.test | RUN | 0.522263 | 2.857540 | 1.960317 | 0.003162 | 0.002784 | 0.002525 |
| test_construct_cref.test | RUN | 0.626214 | 2.690892 | 2.546142 | 0.003015 | 0.003146 | 0.002866 |
| test_any_cast.test | RUN | 0.509498 | 2.779873 | 1.929094 | 0.002969 | 0.002810 | 0.002600 |
| test_binding_of.test | RUN | 0.393564 | 1.068327 | 1.126985 | 0.002446 | 0.002134 | 0.001997 |
| test_typeid_of.test | RUN | 0.424074 | 1.484264 | 1.341640 | 0.002499 | 0.002251 | 0.002198 |
| test_nested.test | RUN | 0.479950 | 1.520186 | 1.486298 | 0.002809 | 0.002363 | 0.002198 |
| test_less.test | RUN | 0.612640 | 2.942949 | 2.487853 | 0.002968 | 0.002833 | 0.002719 |
| test_equal.test | RUN | 0.562480 | 2.865840 | 2.021269 | 0.003024 | 0.002594 | 0.002462 |
| test_negate.test | RUN | 0.404738 | 1.118868 | 1.181147 | 0.002585 | 0.002283 | 0.002008 |
| test_dereference.test | RUN | 0.458924 | 1.479707 | 1.326309 | 0.002566 | 0.002495 | 0.002156 |
| test_subscript.test | RUN | 0.503954 | 1.668913 | 1.491985 | 0.002561 | 0.002412 | 0.002453 |
| test_forward_iterator.test | RUN | 0.547254 | 1.875441 | 1.604615 | 0.002361 | 0.002546 | 0.002196 |
| test_tuple.test | RUN | 0.482586 | 1.888353 | 1.542619 | 0.002539 | 0.002537 | 0.002209 |
| test_stream.test | RUN | 0.692261 | 3.138660 | 2.480887 | 0.003445 | 0.002721 | 0.002680 |
| test_deduced.test | RUN | 0.409223 | 1.098260 | 1.147116 | 0.002253 | 0.002395 | 0.002061 |
| test_same_type.test | RUN | 0.459133 | 1.528770 | 1.454347 | 0.002636 | 0.002060 | 0.002120 |
| test_member.test | RUN | 0.661354 | 3.041562 | 2.257498 | 0.003279 | 0.003040 | 0.003068 |
| test_null.test | RUN | 0.409062 | 1.428077 | 1.235687 | 0.002566 | 0.002509 | 0.002189 |
| test_free.test | RUN | 0.520878 | 2.495112 | 1.770191 | 0.002918 | 0.002496 | 0.002647 |
| test_is_empty.test | RUN | 0.402396 | 1.225604 | 1.105229 | 0.002303 | 0.002069 | 0.002184 |
| test_dynamic_any_cast.test | RUN | 0.780320 | 3.599544 | 3.438433 | 0.003107 | 0.003202 | 0.003015 |
| test_limits.test | RUN | 0.690125 | 2.496384 | 2.346847 | 0.002540 | 0.002427 | 0.002302 |
| test_param.test | COMPILE | 0.266364 | 0.665498 | 0.710464 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.256961 | 0.508252 | 0.623774 | — | — | — |
| test_sfinae.test | COMPILE | 0.264378 | 0.521586 | 0.656192 | — | — | — |
| test_interface_order.test | COMPILE | 0.253446 | 0.498514 | 0.649403 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.029299 | 0.047760 | 0.051205 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.245826 | 0.507555 | 0.605237 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.245840 | 0.508302 | 0.577857 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.244653 | 0.502557 | 0.593096 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.243279 | 0.496461 | 0.609921 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.240971 | 0.496033 | 0.572614 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.236322 | 0.486489 | 0.585120 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.243265 | 0.495691 | 0.603855 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.255769 | 0.509481 | 0.597507 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.240889 | 0.490836 | 0.577619 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.241305 | 0.472286 | 0.600075 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.243667 | 0.481226 | 0.589088 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.241036 | 0.498179 | 0.600392 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.244033 | 0.535246 | 0.624965 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.246588 | 0.528718 | 0.595495 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.248668 | 0.522384 | 0.618837 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.243245 | 0.503421 | 0.586880 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.244782 | 0.505977 | 0.604813 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.245983 | 0.506932 | 0.615603 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.249569 | 0.517504 | 0.627944 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.249870 | 0.507863 | 0.598115 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.245172 | 0.503256 | 0.620520 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.249051 | 0.520286 | 0.629308 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.221192 | 0.367788 | 0.625844 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.223310 | 0.459974 | 0.476420 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.967×, 0.983× | 0.995× |
| clang | 0.963× | 0.962×, 0.964× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001387s | 0.001359s | 0.001354s | byte equality observed |
| test_add_assign.test | 10 | 0.001405s | 0.001353s | 0.001358s | byte equality observed |
| test_any_cast.test | 10 | 0.001514s | 0.001447s | 0.001455s | byte equality observed |
| test_assign.test | 5 | 0.004092s | 0.003439s | 0.003848s | byte equality observed |
| test_binding.test | 10 | 0.001286s | 0.001317s | 0.001245s | byte equality observed |
| test_binding_of.test | 10 | 0.001244s | 0.001254s | 0.001212s | byte equality observed |
| test_callable.test | 9 | 0.001814s | 0.001743s | 0.001774s | byte equality observed |
| test_construct.test | 8 | 0.002289s | 0.002267s | 0.002264s | byte equality observed |
| test_construct_cref.test | 10 | 0.001679s | 0.001693s | 0.001629s | byte equality observed |
| test_construct_ref.test | 6 | 0.001542s | 0.001481s | 0.001471s | byte equality observed |
| test_deduced.test | 10 | 0.001275s | 0.001248s | 0.001243s | byte equality observed |
| test_dereference.test | 10 | 0.001302s | 0.001275s | 0.001264s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001678s | 0.001638s | 0.001634s | byte equality observed |
| test_equal.test | 10 | 0.001489s | 0.001457s | 0.001409s | byte equality observed |
| test_forward_iterator.test | 9 | 0.001298s | 0.001304s | 0.001278s | byte equality observed |
| test_free.test | 10 | 0.001474s | 0.001439s | 0.001396s | byte equality observed |
| test_increment.test | 10 | 0.001299s | 0.001264s | 0.001245s | byte equality observed |
| test_is_empty.test | 10 | 0.001287s | 0.001229s | 0.001243s | byte equality observed |
| test_less.test | 9 | 0.001529s | 0.001519s | 0.001504s | byte equality observed |
| test_limits.test | 10 | 0.001374s | 0.001339s | 0.001351s | byte equality observed |
| test_member.test | 8 | 0.001669s | 0.001649s | 0.001676s | byte equality observed |
| test_negate.test | 10 | 0.001255s | 0.001253s | 0.001211s | byte equality observed |
| test_nested.test | 10 | 0.001274s | 0.001266s | 0.001231s | byte equality observed |
| test_null.test | 10 | 0.001313s | 0.001291s | 0.001278s | byte equality observed |
| test_reference.test | 10 | 0.001337s | 0.001331s | 0.001295s | byte equality observed |
| test_relaxed.test | 10 | 0.001261s | 0.001278s | 0.001256s | byte equality observed |
| test_same_type.test | 10 | 0.001315s | 0.001302s | 0.001269s | byte equality observed |
| test_stream.test | 10 | 0.001613s | 0.001590s | 0.001559s | byte equality observed |
| test_subscript.test | 10 | 0.001345s | 0.001323s | 0.001291s | byte equality observed |
| test_tuple.test | 10 | 0.001331s | 0.001275s | 0.001265s | byte equality observed |
| test_typeid_of.test | 10 | 0.001352s | 0.001315s | 0.001274s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
