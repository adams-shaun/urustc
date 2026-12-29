# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.438410 | 1.790729 | 1.585026 | 0.002417 | 0.002247 | 0.002499 |
| test_increment.test | RUN | 0.421056 | 1.337322 | 1.361560 | 0.002414 | 0.002444 | 0.002484 |
| test_add.test | RUN | 0.522119 | 2.171359 | 2.015839 | 0.002446 | 0.002427 | 0.002406 |
| test_add_assign.test | RUN | 0.541415 | 2.318586 | 2.166892 | 0.002957 | 0.002523 | 0.002601 |
| test_callable.test | RUN | 0.938705 | 4.037292 | 4.676363 | 0.003588 | 0.003402 | 0.003713 |
| test_reference.test | RUN | 0.409685 | 1.628833 | 1.472599 | 0.002140 | 0.002508 | 0.002574 |
| test_construct.test | RUN | 1.840481 | 19.804271 | 14.384314 | 0.004031 | 0.004306 | 0.004581 |
| test_relaxed.test | RUN | 0.399654 | 1.145787 | 1.308073 | 0.002085 | 0.002119 | 0.002557 |
| test_assign.test | RUN | 5.252161 | 64.658927 | 51.415601 | 0.007231 | 0.004293 | 0.004860 |
| test_construct_ref.test | RUN | 0.506006 | 2.842355 | 2.134946 | 0.002724 | 0.002737 | 0.003165 |
| test_construct_cref.test | RUN | 0.587610 | 2.604675 | 2.574782 | 0.003002 | 0.003409 | 0.003365 |
| test_any_cast.test | RUN | 0.476807 | 2.723354 | 2.090699 | 0.002596 | 0.002640 | 0.002997 |
| test_binding_of.test | RUN | 0.371071 | 1.026516 | 1.217555 | 0.001609 | 0.002263 | 0.002210 |
| test_typeid_of.test | RUN | 0.413883 | 1.564170 | 1.365838 | 0.002299 | 0.002396 | 0.002561 |
| test_nested.test | RUN | 0.454875 | 1.515833 | 1.603425 | 0.002316 | 0.002397 | 0.002299 |
| test_less.test | RUN | 0.622348 | 2.876861 | 2.616122 | 0.002696 | 0.002695 | 0.002929 |
| test_equal.test | RUN | 0.547913 | 2.861671 | 2.137864 | 0.002580 | 0.002633 | 0.002847 |
| test_negate.test | RUN | 0.414119 | 1.124196 | 1.273963 | 0.002618 | 0.002163 | 0.002576 |
| test_dereference.test | RUN | 0.424737 | 1.476462 | 1.459935 | 0.002396 | 0.002184 | 0.002535 |
| test_subscript.test | RUN | 0.441999 | 1.654087 | 1.446321 | 0.002286 | 0.002381 | 0.002575 |
| test_forward_iterator.test | RUN | 0.552530 | 1.863100 | 1.916355 | 0.002122 | 0.002522 | 0.002599 |
| test_tuple.test | RUN | 0.477451 | 1.892865 | 1.568336 | 0.002544 | 0.002452 | 0.002486 |
| test_stream.test | RUN | 0.660847 | 3.211353 | 2.587750 | 0.003279 | 0.003014 | 0.003136 |
| test_deduced.test | RUN | 0.405806 | 1.122900 | 1.236683 | 0.002332 | 0.002503 | 0.002205 |
| test_same_type.test | RUN | 0.442218 | 1.543316 | 1.484949 | 0.002296 | 0.002322 | 0.002355 |
| test_member.test | RUN | 0.649483 | 3.048666 | 2.479904 | 0.003274 | 0.003177 | 0.003271 |
| test_null.test | RUN | 0.402050 | 1.451277 | 1.300402 | 0.002743 | 0.002545 | 0.002430 |
| test_free.test | RUN | 0.506481 | 2.457667 | 1.758149 | 0.002596 | 0.002734 | 0.002610 |
| test_is_empty.test | RUN | 0.375547 | 1.209831 | 1.214874 | 0.002338 | 0.002224 | 0.002370 |
| test_dynamic_any_cast.test | RUN | 0.759605 | 3.717991 | 3.615625 | 0.002907 | 0.003049 | 0.003317 |
| test_limits.test | RUN | 0.676187 | 2.503243 | 2.508437 | 0.002405 | 0.002224 | 0.002621 |
| test_param.test | COMPILE | 0.256254 | 0.693465 | 0.783077 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.251591 | 0.521180 | 0.659942 | — | — | — |
| test_sfinae.test | COMPILE | 0.248068 | 0.549059 | 0.711752 | — | — | — |
| test_interface_order.test | COMPILE | 0.238348 | 0.519827 | 0.699689 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.028812 | 0.050333 | 0.062411 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.227311 | 0.492511 | 0.624390 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.228577 | 0.504419 | 0.653782 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.230173 | 0.503989 | 0.624178 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.227021 | 0.495387 | 0.664304 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.231818 | 0.499786 | 0.636562 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.223470 | 0.482805 | 0.588103 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.232696 | 0.517387 | 0.646246 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.240791 | 0.530768 | 0.673796 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.235441 | 0.498929 | 0.586774 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.236138 | 0.517566 | 0.632362 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.235364 | 0.491683 | 0.621115 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.237382 | 0.509577 | 0.625959 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.232570 | 0.532539 | 0.655373 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.233244 | 0.531758 | 0.670074 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.230926 | 0.532535 | 0.632370 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.231117 | 0.489242 | 0.636183 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.234845 | 0.515695 | 0.655606 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.235713 | 0.514006 | 0.646569 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.238963 | 0.516005 | 0.665369 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.242067 | 0.512113 | 0.666333 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.239885 | 0.514503 | 0.639065 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.237935 | 0.527436 | 0.682178 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.223040 | 0.508394 | 0.487244 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.222116 | 0.497879 | 0.619360 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.982× | 0.986×, 0.978× | 1.001× |
| clang | 0.972× | 0.962×, 0.982× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001475s | 0.001448s | 0.001439s | byte equality observed |
| test_add_assign.test | 10 | 0.001443s | 0.001469s | 0.001440s | byte equality observed |
| test_any_cast.test | 10 | 0.001624s | 0.001624s | 0.001550s | byte equality observed |
| test_assign.test | 5 | 0.004160s | 0.003566s | 0.004061s | byte equality observed |
| test_binding.test | 10 | 0.001411s | 0.001342s | 0.001358s | byte equality observed |
| test_binding_of.test | 10 | 0.001340s | 0.001305s | 0.001266s | byte equality observed |
| test_callable.test | 10 | 0.001905s | 0.001891s | 0.001903s | byte equality observed |
| test_construct.test | 7 | 0.002448s | 0.002517s | 0.002377s | byte equality observed |
| test_construct_cref.test | 10 | 0.001822s | 0.001769s | 0.001744s | byte equality observed |
| test_construct_ref.test | 10 | 0.001621s | 0.001697s | 0.001608s | byte equality observed |
| test_deduced.test | 10 | 0.001310s | 0.001305s | 0.001284s | byte equality observed |
| test_dereference.test | 10 | 0.001406s | 0.001361s | 0.001398s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001763s | 0.001794s | 0.001768s | byte equality observed |
| test_equal.test | 10 | 0.001559s | 0.001539s | 0.001517s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001395s | 0.001386s | 0.001339s | byte equality observed |
| test_free.test | 10 | 0.001571s | 0.001576s | 0.001508s | byte equality observed |
| test_increment.test | 10 | 0.001358s | 0.001348s | 0.001321s | byte equality observed |
| test_is_empty.test | 10 | 0.001366s | 0.001381s | 0.001304s | byte equality observed |
| test_less.test | 10 | 0.001685s | 0.001708s | 0.001616s | byte equality observed |
| test_limits.test | 10 | 0.001450s | 0.001420s | 0.001417s | byte equality observed |
| test_member.test | 9 | 0.001841s | 0.001830s | 0.001770s | byte equality observed |
| test_negate.test | 10 | 0.001309s | 0.001289s | 0.001262s | byte equality observed |
| test_nested.test | 10 | 0.001342s | 0.001335s | 0.001282s | byte equality observed |
| test_null.test | 10 | 0.001409s | 0.001393s | 0.001372s | byte equality observed |
| test_reference.test | 9 | 0.001405s | 0.001414s | 0.001368s | byte equality observed |
| test_relaxed.test | 10 | 0.001353s | 0.001331s | 0.001308s | byte equality observed |
| test_same_type.test | 10 | 0.001396s | 0.001373s | 0.001331s | byte equality observed |
| test_stream.test | 9 | 0.001759s | 0.001722s | 0.001649s | byte equality observed |
| test_subscript.test | 10 | 0.001424s | 0.001382s | 0.001322s | byte equality observed |
| test_tuple.test | 10 | 0.001440s | 0.001364s | 0.001366s | byte equality observed |
| test_typeid_of.test | 10 | 0.001447s | 0.001386s | 0.001383s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
