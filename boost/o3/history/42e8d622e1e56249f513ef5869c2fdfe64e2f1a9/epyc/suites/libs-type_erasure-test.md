# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.711138 | 2.769507 | 2.826978 | 0.004457 | 0.004435 | 0.004191 |
| test_increment.test | RUN | 0.683211 | 2.067995 | 2.554187 | 0.004214 | 0.004014 | 0.004280 |
| test_add.test | RUN | 0.861746 | 3.270528 | 3.674244 | 0.004214 | 0.004637 | 0.004848 |
| test_add_assign.test | RUN | 0.932904 | 3.565201 | 3.851052 | 0.004846 | 0.004559 | 0.004792 |
| test_callable.test | RUN | 1.429149 | 5.892656 | 7.891392 | 0.007320 | 0.008296 | 0.008236 |
| test_reference.test | RUN | 0.723504 | 2.443976 | 2.562781 | 0.004145 | 0.004497 | 0.004288 |
| test_construct.test | RUN | 2.823776 | 27.645999 | 21.789441 | 0.010221 | 0.009677 | 0.010553 |
| test_relaxed.test | RUN | 0.685402 | 1.773993 | 2.274729 | 0.003771 | 0.003618 | 0.003844 |
| test_assign.test | RUN | 7.058275 | 85.564445 | 71.980670 | 0.015360 | 0.008408 | 0.009080 |
| test_construct_ref.test | RUN | 0.833608 | 4.237015 | 3.556223 | 0.006313 | 0.005837 | 0.006156 |
| test_construct_cref.test | RUN | 0.932352 | 4.002300 | 4.448452 | 0.006752 | 0.006154 | 0.006724 |
| test_any_cast.test | RUN | 0.836672 | 4.109074 | 3.520157 | 0.005534 | 0.005266 | 0.005862 |
| test_binding_of.test | RUN | 0.637663 | 1.674924 | 2.059063 | 0.003875 | 0.003642 | 0.003472 |
| test_typeid_of.test | RUN | 0.694189 | 2.312822 | 2.400602 | 0.004566 | 0.004047 | 0.004240 |
| test_nested.test | RUN | 0.742240 | 2.267929 | 2.852779 | 0.003959 | 0.003676 | 0.004082 |
| test_less.test | RUN | 0.937672 | 4.323995 | 4.185262 | 0.005555 | 0.005949 | 0.005742 |
| test_equal.test | RUN | 0.905338 | 4.261123 | 3.818041 | 0.005071 | 0.005018 | 0.005740 |
| test_negate.test | RUN | 0.686670 | 1.741509 | 2.085996 | 0.003624 | 0.003541 | 0.003575 |
| test_dereference.test | RUN | 0.718704 | 2.285478 | 2.364073 | 0.004040 | 0.004076 | 0.003628 |
| test_subscript.test | RUN | 0.752066 | 2.534782 | 2.673563 | 0.004183 | 0.004000 | 0.004203 |
| test_forward_iterator.test | RUN | 0.873187 | 2.679551 | 3.344611 | 0.004178 | 0.003704 | 0.004221 |
| test_tuple.test | RUN | 0.740928 | 2.656767 | 2.518824 | 0.004375 | 0.003773 | 0.004423 |
| test_stream.test | RUN | 1.001012 | 4.512927 | 4.410230 | 0.005932 | 0.006094 | 0.005569 |
| test_deduced.test | RUN | 0.676996 | 1.523694 | 2.007132 | 0.003714 | 0.003737 | 0.003868 |
| test_same_type.test | RUN | 0.701200 | 2.314355 | 2.644491 | 0.004169 | 0.003859 | 0.003927 |
| test_member.test | RUN | 0.981855 | 4.377733 | 4.179334 | 0.006596 | 0.006929 | 0.007381 |
| test_null.test | RUN | 0.666348 | 2.134005 | 2.060831 | 0.004581 | 0.004063 | 0.004414 |
| test_free.test | RUN | 0.821329 | 3.614404 | 3.231234 | 0.004818 | 0.004805 | 0.005512 |
| test_is_empty.test | RUN | 0.671585 | 1.839912 | 2.089136 | 0.003820 | 0.004309 | 0.004246 |
| test_dynamic_any_cast.test | RUN | 1.154581 | 5.280956 | 6.117245 | 0.006060 | 0.005944 | 0.007013 |
| test_limits.test | RUN | 1.091618 | 3.506475 | 3.921330 | 0.004299 | 0.003966 | 0.004493 |
| test_param.test | COMPILE | 0.469344 | 1.069343 | 1.474082 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.431247 | 0.864861 | 1.337408 | — | — | — |
| test_sfinae.test | COMPILE | 0.448167 | 0.848654 | 1.148397 | — | — | — |
| test_interface_order.test | COMPILE | 0.412552 | 0.825354 | 1.195968 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.049537 | 0.070484 | 0.096091 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.408661 | 0.701285 | 1.083913 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.406486 | 0.788317 | 1.170048 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.410266 | 0.803614 | 1.194615 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.409972 | 0.744218 | 1.025847 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.401888 | 0.790458 | 1.257796 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.389710 | 0.787172 | 1.184707 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.409534 | 0.789030 | 1.092580 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.426908 | 0.824101 | 1.262504 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.402613 | 0.781690 | 1.165836 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.399499 | 0.754536 | 1.036896 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.407239 | 0.800109 | 1.193753 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.406112 | 0.800424 | 1.223654 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.408292 | 0.783595 | 1.122102 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.406605 | 0.844689 | 1.250927 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.415853 | 0.861457 | 1.260392 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.409015 | 0.750416 | 1.018340 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.409260 | 0.814891 | 1.244804 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.408361 | 0.833645 | 1.257645 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.416266 | 0.778447 | 1.142532 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.419227 | 0.811349 | 1.232151 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.408263 | 0.791131 | 1.067340 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.406969 | 0.827628 | 1.254354 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.349133 | 0.711681 | 1.003590 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.322237 | 0.521668 | 0.782507 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.946×† | 0.932×, 0.959× | 1.062× |
| clang | 0.971× | 0.958×, 0.984× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.003011s | 0.002407s | 0.002941s | byte equality observed |
| test_add_assign.test | 8 | 0.002895s | 0.002466s | 0.002886s | byte equality observed |
| test_any_cast.test | 7 | 0.003506s | 0.002772s | 0.003515s | byte equality observed |
| test_assign.test | 3 | 0.010788s | 0.008342s | 0.009883s | byte equality observed |
| test_binding.test | 9 | 0.002802s | 0.002502s | 0.002702s | byte equality observed |
| test_binding_of.test | 9 | 0.002513s | 0.002383s | 0.002485s | byte equality observed |
| test_callable.test | 6 | 0.004803s | 0.004690s | 0.004726s | byte equality observed |
| test_construct.test | 4 | 0.006190s | 0.006046s | 0.006170s | byte equality observed |
| test_construct_cref.test | 6 | 0.004282s | 0.004185s | 0.004129s | byte equality observed |
| test_construct_ref.test | 6 | 0.003719s | 0.003686s | 0.003658s | byte equality observed |
| test_deduced.test | 8 | 0.002586s | 0.002521s | 0.002477s | byte equality observed |
| test_dereference.test | 8 | 0.002746s | 0.002773s | 0.002751s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004203s | 0.004212s | 0.004091s | byte equality observed |
| test_equal.test | 7 | 0.003469s | 0.003465s | 0.003370s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002810s | 0.002709s | 0.002710s | byte equality observed |
| test_free.test | 7 | 0.003409s | 0.003329s | 0.003299s | byte equality observed |
| test_increment.test | 8 | 0.002730s | 0.002662s | 0.002576s | byte equality observed |
| test_is_empty.test | 8 | 0.002708s | 0.002660s | 0.002607s | byte equality observed |
| test_less.test | 7 | 0.003804s | 0.003701s | 0.003738s | byte equality observed |
| test_limits.test | 8 | 0.002925s | 0.002911s | 0.002848s | byte equality observed |
| test_member.test | 6 | 0.004340s | 0.004241s | 0.004268s | byte equality observed |
| test_negate.test | 8 | 0.002565s | 0.002536s | 0.002498s | byte equality observed |
| test_nested.test | 9 | 0.002705s | 0.002684s | 0.002632s | byte equality observed |
| test_null.test | 8 | 0.002833s | 0.002706s | 0.002715s | byte equality observed |
| test_reference.test | 8 | 0.002934s | 0.002841s | 0.002848s | byte equality observed |
| test_relaxed.test | 8 | 0.002628s | 0.002591s | 0.002524s | byte equality observed |
| test_same_type.test | 8 | 0.002804s | 0.002744s | 0.002681s | byte equality observed |
| test_stream.test | 6 | 0.003938s | 0.003954s | 0.003900s | byte equality observed |
| test_subscript.test | 8 | 0.002878s | 0.002881s | 0.002805s | byte equality observed |
| test_tuple.test | 8 | 0.002920s | 0.002858s | 0.002882s | byte equality observed |
| test_typeid_of.test | 8 | 0.002877s | 0.002880s | 0.002905s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
