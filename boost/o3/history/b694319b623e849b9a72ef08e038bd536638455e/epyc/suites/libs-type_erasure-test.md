# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.733192 | 2.692459 | 2.208148 | 0.004734 | 0.004709 | 0.004672 |
| test_increment.test | RUN | 0.734771 | 2.050728 | 1.990516 | 0.004657 | 0.004605 | 0.003902 |
| test_add.test | RUN | 0.895428 | 3.238590 | 2.907814 | 0.004937 | 0.005183 | 0.004959 |
| test_add_assign.test | RUN | 0.930991 | 3.473278 | 2.999888 | 0.004651 | 0.005095 | 0.005040 |
| test_callable.test | RUN | 1.551198 | 6.166780 | 6.759415 | 0.007503 | 0.008068 | 0.008618 |
| test_reference.test | RUN | 0.745337 | 2.376837 | 2.063803 | 0.004334 | 0.005028 | 0.004752 |
| test_construct.test | RUN | 3.011168 | 32.423543 | 19.516163 | 0.009549 | 0.010450 | 0.008961 |
| test_relaxed.test | RUN | 0.673990 | 1.806894 | 1.870678 | 0.004451 | 0.004284 | 0.004398 |
| test_assign.test | RUN | 8.200523 | 113.048674 | 71.691563 | 0.014655 | 0.009316 | 0.009358 |
| test_construct_ref.test | RUN | 0.857439 | 4.094241 | 3.126949 | 0.006232 | 0.006173 | 0.005836 |
| test_construct_cref.test | RUN | 0.947884 | 3.777373 | 3.649374 | 0.007367 | 0.007124 | 0.007102 |
| test_any_cast.test | RUN | 0.807076 | 3.992579 | 3.022251 | 0.005243 | 0.005723 | 0.005572 |
| test_binding_of.test | RUN | 0.652120 | 1.601197 | 1.760109 | 0.004563 | 0.004144 | 0.003999 |
| test_typeid_of.test | RUN | 0.682110 | 2.240962 | 1.944160 | 0.004723 | 0.004556 | 0.004558 |
| test_nested.test | RUN | 0.758762 | 2.174988 | 2.126038 | 0.004621 | 0.004454 | 0.004265 |
| test_less.test | RUN | 0.993883 | 4.235734 | 3.678641 | 0.006398 | 0.006057 | 0.005775 |
| test_equal.test | RUN | 0.963536 | 4.011760 | 2.954413 | 0.005533 | 0.004862 | 0.006020 |
| test_negate.test | RUN | 0.655765 | 1.558787 | 1.828349 | 0.003939 | 0.003707 | 0.003477 |
| test_dereference.test | RUN | 0.755795 | 2.114167 | 2.214863 | 0.004843 | 0.004134 | 0.004094 |
| test_subscript.test | RUN | 0.838480 | 2.412625 | 2.337438 | 0.004656 | 0.004566 | 0.003900 |
| test_forward_iterator.test | RUN | 0.886158 | 2.771359 | 2.766489 | 0.004816 | 0.004542 | 0.004510 |
| test_tuple.test | RUN | 0.813359 | 2.764902 | 1.975026 | 0.005083 | 0.004373 | 0.004499 |
| test_stream.test | RUN | 1.062208 | 4.404546 | 3.722731 | 0.006682 | 0.005878 | 0.007112 |
| test_deduced.test | RUN | 0.688155 | 1.524102 | 1.843667 | 0.004070 | 0.003819 | 0.004008 |
| test_same_type.test | RUN | 0.770275 | 2.143089 | 1.993994 | 0.004648 | 0.004466 | 0.003777 |
| test_member.test | RUN | 0.990923 | 4.078889 | 3.221832 | 0.007381 | 0.006708 | 0.006418 |
| test_null.test | RUN | 0.691223 | 1.872251 | 1.919020 | 0.004846 | 0.003979 | 0.004544 |
| test_free.test | RUN | 0.816488 | 3.542538 | 2.741954 | 0.005649 | 0.005383 | 0.004626 |
| test_is_empty.test | RUN | 0.646250 | 1.788729 | 1.812379 | 0.004610 | 0.004485 | 0.003741 |
| test_dynamic_any_cast.test | RUN | 1.212830 | 5.106871 | 5.269336 | 0.006699 | 0.006431 | 0.007497 |
| test_limits.test | RUN | 1.092233 | 3.562122 | 3.267924 | 0.004382 | 0.004578 | 0.004400 |
| test_param.test | COMPILE | 0.449465 | 1.016955 | 1.211560 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.421442 | 0.802837 | 1.050816 | — | — | — |
| test_sfinae.test | COMPILE | 0.444405 | 0.807979 | 1.089291 | — | — | — |
| test_interface_order.test | COMPILE | 0.449683 | 0.758866 | 0.953874 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.054589 | 0.076184 | 0.093100 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.438667 | 0.746233 | 0.855469 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.415252 | 0.762229 | 0.919501 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.405192 | 0.718422 | 0.852839 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.410937 | 0.752900 | 0.974088 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.414272 | 0.777569 | 0.981171 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.395937 | 0.714712 | 0.782973 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.415271 | 0.757921 | 0.934414 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.423960 | 0.793730 | 1.037010 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.398491 | 0.680138 | 0.977847 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.401090 | 0.750364 | 0.853041 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.401266 | 0.696951 | 0.987795 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.412604 | 0.762693 | 0.999963 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.416434 | 0.783782 | 0.862128 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.417188 | 0.742295 | 1.029800 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.417150 | 0.785250 | 1.046901 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.408388 | 0.761339 | 0.828058 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.400055 | 0.765314 | 1.029197 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.406591 | 0.771270 | 0.940500 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.433363 | 0.808537 | 1.041222 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.429942 | 0.798572 | 1.039754 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.411048 | 0.743552 | 0.885486 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.400050 | 0.766889 | 1.049561 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.387742 | 0.730271 | 0.749146 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.286309 | 0.628234 | 0.873521 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.948×† | 0.943×, 0.953× | 1.053× |
| clang | 1.058×† | 1.097×, 1.020× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.002604s | 0.002717s | 0.002715s | byte equality observed |
| test_add_assign.test | 8 | 0.002516s | 0.002600s | 0.002714s | byte equality observed |
| test_any_cast.test | 6 | 0.002817s | 0.003107s | 0.003253s | byte equality observed |
| test_assign.test | 3 | 0.007741s | 0.007678s | 0.008884s | byte equality observed |
| test_binding.test | 8 | 0.002233s | 0.002415s | 0.002539s | byte equality observed |
| test_binding_of.test | 8 | 0.002085s | 0.002302s | 0.002375s | byte equality observed |
| test_callable.test | 5 | 0.003851s | 0.004287s | 0.004224s | byte equality observed |
| test_construct.test | 4 | 0.004913s | 0.005690s | 0.005657s | byte equality observed |
| test_construct_cref.test | 5 | 0.003405s | 0.003862s | 0.003861s | byte equality observed |
| test_construct_ref.test | 7 | 0.003063s | 0.003390s | 0.003383s | byte equality observed |
| test_deduced.test | 8 | 0.002123s | 0.002340s | 0.002326s | byte equality observed |
| test_dereference.test | 8 | 0.002409s | 0.002520s | 0.002529s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.003558s | 0.003697s | 0.003770s | byte equality observed |
| test_equal.test | 6 | 0.002935s | 0.002966s | 0.003023s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002439s | 0.002538s | 0.002490s | byte equality observed |
| test_free.test | 7 | 0.002944s | 0.003118s | 0.003074s | byte equality observed |
| test_increment.test | 8 | 0.002323s | 0.002427s | 0.002411s | byte equality observed |
| test_is_empty.test | 8 | 0.002319s | 0.002433s | 0.002389s | byte equality observed |
| test_less.test | 6 | 0.003233s | 0.003474s | 0.003427s | byte equality observed |
| test_limits.test | 7 | 0.002650s | 0.002680s | 0.002638s | byte equality observed |
| test_member.test | 5 | 0.003891s | 0.004047s | 0.003976s | byte equality observed |
| test_negate.test | 9 | 0.002363s | 0.002334s | 0.002296s | byte equality observed |
| test_nested.test | 8 | 0.002471s | 0.002411s | 0.002393s | byte equality observed |
| test_null.test | 8 | 0.002556s | 0.002527s | 0.002491s | byte equality observed |
| test_reference.test | 7 | 0.002672s | 0.002656s | 0.002617s | byte equality observed |
| test_relaxed.test | 8 | 0.002378s | 0.002358s | 0.002350s | byte equality observed |
| test_same_type.test | 7 | 0.002537s | 0.002560s | 0.002487s | byte equality observed |
| test_stream.test | 6 | 0.003645s | 0.003583s | 0.003593s | byte equality observed |
| test_subscript.test | 7 | 0.002649s | 0.002648s | 0.002583s | byte equality observed |
| test_tuple.test | 8 | 0.002669s | 0.002655s | 0.002616s | byte equality observed |
| test_typeid_of.test | 7 | 0.002666s | 0.002628s | 0.002617s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
