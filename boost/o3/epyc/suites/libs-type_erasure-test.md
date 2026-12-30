# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.518249 | 2.014732 | 1.861324 | 0.003621 | 0.003309 | 0.003277 |
| test_increment.test | RUN | 0.510438 | 1.525854 | 1.605976 | 0.003017 | 0.003333 | 0.003161 |
| test_add.test | RUN | 0.675678 | 2.404720 | 2.379609 | 0.003462 | 0.003818 | 0.003675 |
| test_add_assign.test | RUN | 0.671854 | 2.563541 | 2.487412 | 0.003619 | 0.003813 | 0.003695 |
| test_callable.test | RUN | 1.091635 | 4.492352 | 5.347324 | 0.006007 | 0.006710 | 0.006242 |
| test_reference.test | RUN | 0.542667 | 1.801631 | 1.733361 | 0.003354 | 0.003734 | 0.003590 |
| test_construct.test | RUN | 2.171590 | 22.059158 | 15.592883 | 0.007991 | 0.007848 | 0.007883 |
| test_relaxed.test | RUN | 0.491889 | 1.297064 | 1.515521 | 0.003414 | 0.003110 | 0.003149 |
| test_assign.test | RUN | 5.703537 | 69.984201 | 52.246727 | 0.011918 | 0.007503 | 0.007712 |
| test_construct_ref.test | RUN | 0.663112 | 3.095214 | 2.368732 | 0.004766 | 0.004282 | 0.004833 |
| test_construct_cref.test | RUN | 0.716309 | 3.011816 | 3.026989 | 0.005711 | 0.005318 | 0.005555 |
| test_any_cast.test | RUN | 0.580146 | 3.022408 | 2.245401 | 0.004412 | 0.004370 | 0.004535 |
| test_binding_of.test | RUN | 0.478956 | 1.240397 | 1.396826 | 0.003090 | 0.003204 | 0.003136 |
| test_typeid_of.test | RUN | 0.504444 | 1.580329 | 1.629207 | 0.004106 | 0.003546 | 0.003740 |
| test_nested.test | RUN | 0.563538 | 1.684157 | 1.879525 | 0.003404 | 0.003288 | 0.003055 |
| test_less.test | RUN | 0.717886 | 3.246399 | 2.933638 | 0.004757 | 0.004412 | 0.004614 |
| test_equal.test | RUN | 0.722594 | 3.094460 | 2.478970 | 0.005318 | 0.003820 | 0.004443 |
| test_negate.test | RUN | 0.481283 | 1.215959 | 1.431784 | 0.003248 | 0.003059 | 0.002830 |
| test_dereference.test | RUN | 0.542674 | 1.580577 | 1.663932 | 0.003502 | 0.003148 | 0.003100 |
| test_subscript.test | RUN | 0.645146 | 1.696390 | 1.821491 | 0.003750 | 0.003578 | 0.003425 |
| test_forward_iterator.test | RUN | 0.718533 | 2.083405 | 1.835657 | 0.003442 | 0.003489 | 0.003503 |
| test_tuple.test | RUN | 0.634792 | 2.154693 | 1.926754 | 0.003623 | 0.003323 | 0.003441 |
| test_stream.test | RUN | 0.755473 | 3.383209 | 2.997332 | 0.005034 | 0.005065 | 0.004623 |
| test_deduced.test | RUN | 0.481905 | 1.144701 | 1.345860 | 0.003257 | 0.002901 | 0.003220 |
| test_same_type.test | RUN | 0.546473 | 1.662610 | 1.804353 | 0.003481 | 0.003236 | 0.003554 |
| test_member.test | RUN | 0.680387 | 3.311456 | 2.685909 | 0.005402 | 0.005416 | 0.005132 |
| test_null.test | RUN | 0.489939 | 1.649953 | 1.443986 | 0.003263 | 0.003470 | 0.003509 |
| test_free.test | RUN | 0.605766 | 2.755506 | 2.203615 | 0.004200 | 0.004126 | 0.004168 |
| test_is_empty.test | RUN | 0.471094 | 1.375146 | 1.455589 | 0.003352 | 0.003170 | 0.002973 |
| test_dynamic_any_cast.test | RUN | 0.891327 | 3.845147 | 4.060444 | 0.005183 | 0.004838 | 0.005448 |
| test_limits.test | RUN | 0.812017 | 2.769442 | 2.896230 | 0.003442 | 0.003529 | 0.003634 |
| test_param.test | COMPILE | 0.328135 | 0.786518 | 0.846339 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.324172 | 0.621621 | 0.749564 | — | — | — |
| test_sfinae.test | COMPILE | 0.324818 | 0.613424 | 0.818078 | — | — | — |
| test_interface_order.test | COMPILE | 0.316893 | 0.598825 | 0.719124 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.038201 | 0.062102 | 0.072602 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.294902 | 0.585037 | 0.756222 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.294366 | 0.579942 | 0.804071 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.297622 | 0.571731 | 0.672314 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.297612 | 0.570812 | 0.810138 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.293576 | 0.562205 | 0.678561 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.287489 | 0.574579 | 0.783459 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.295702 | 0.546808 | 0.784934 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.310862 | 0.618422 | 0.772146 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.298929 | 0.569672 | 0.796465 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.294390 | 0.504326 | 0.802885 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.297630 | 0.583316 | 0.677793 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.299877 | 0.554953 | 0.805724 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.301611 | 0.618672 | 0.734644 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.303062 | 0.631596 | 0.806910 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.306561 | 0.580668 | 0.821622 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.302465 | 0.583322 | 0.678739 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.296506 | 0.601998 | 0.814571 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.296326 | 0.585123 | 0.825437 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.302056 | 0.593256 | 0.775061 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.309008 | 0.604596 | 0.821866 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.298680 | 0.577110 | 0.826079 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.310290 | 0.587175 | 0.698850 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.288943 | 0.597765 | 0.821100 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.280784 | 0.485580 | 0.736217 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.022×† | 1.071×, 0.974× | 1.003× |
| clang | 0.972× | 0.974×, 0.971× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.002008s | 0.002030s | 0.001954s | byte equality observed |
| test_add_assign.test | 9 | 0.001978s | 0.001942s | 0.001973s | byte equality observed |
| test_any_cast.test | 8 | 0.002321s | 0.002314s | 0.002277s | byte equality observed |
| test_assign.test | 3 | 0.006348s | 0.005525s | 0.005765s | byte equality observed |
| test_binding.test | 9 | 0.001876s | 0.001797s | 0.001867s | byte equality observed |
| test_binding_of.test | 9 | 0.001678s | 0.001752s | 0.001667s | byte equality observed |
| test_callable.test | 6 | 0.003105s | 0.003094s | 0.003046s | byte equality observed |
| test_construct.test | 4 | 0.003984s | 0.004031s | 0.003976s | byte equality observed |
| test_construct_cref.test | 7 | 0.002780s | 0.002789s | 0.002712s | byte equality observed |
| test_construct_ref.test | 7 | 0.002502s | 0.002433s | 0.002418s | byte equality observed |
| test_deduced.test | 10 | 0.001685s | 0.001671s | 0.001671s | byte equality observed |
| test_dereference.test | 9 | 0.001845s | 0.001829s | 0.001830s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002712s | 0.002696s | 0.002748s | byte equality observed |
| test_equal.test | 7 | 0.002248s | 0.002294s | 0.002219s | byte equality observed |
| test_forward_iterator.test | 9 | 0.001852s | 0.001808s | 0.001806s | byte equality observed |
| test_free.test | 7 | 0.002231s | 0.002302s | 0.002251s | byte equality observed |
| test_increment.test | 7 | 0.001789s | 0.001759s | 0.001730s | byte equality observed |
| test_is_empty.test | 9 | 0.001760s | 0.001785s | 0.001729s | byte equality observed |
| test_less.test | 7 | 0.002463s | 0.002488s | 0.002431s | byte equality observed |
| test_limits.test | 9 | 0.001943s | 0.001957s | 0.001907s | byte equality observed |
| test_member.test | 6 | 0.002860s | 0.002831s | 0.002819s | byte equality observed |
| test_negate.test | 10 | 0.001715s | 0.001668s | 0.001675s | byte equality observed |
| test_nested.test | 9 | 0.001766s | 0.001758s | 0.001729s | byte equality observed |
| test_null.test | 7 | 0.001863s | 0.001844s | 0.001789s | byte equality observed |
| test_reference.test | 9 | 0.001917s | 0.001920s | 0.001912s | byte equality observed |
| test_relaxed.test | 9 | 0.001737s | 0.001688s | 0.001686s | byte equality observed |
| test_same_type.test | 9 | 0.001864s | 0.001833s | 0.001824s | byte equality observed |
| test_stream.test | 6 | 0.002655s | 0.002599s | 0.002618s | byte equality observed |
| test_subscript.test | 9 | 0.001904s | 0.001880s | 0.001866s | byte equality observed |
| test_tuple.test | 9 | 0.001953s | 0.001933s | 0.001862s | byte equality observed |
| test_typeid_of.test | 7 | 0.001975s | 0.001926s | 0.001905s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
