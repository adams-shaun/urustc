# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.579851 | 2.434299 | 2.000377 | 0.003385 | 0.002918 | 0.002892 |
| test_increment.test | RUN | 0.559460 | 1.837711 | 1.754027 | 0.003081 | 0.003001 | 0.002619 |
| test_add.test | RUN | 0.725056 | 2.959258 | 2.639350 | 0.003176 | 0.003228 | 0.003022 |
| test_add_assign.test | RUN | 0.743246 | 3.153145 | 2.677115 | 0.003223 | 0.003060 | 0.002939 |
| test_callable.test | RUN | 1.200612 | 5.432796 | 5.804381 | 0.004485 | 0.004602 | 0.004501 |
| test_reference.test | RUN | 0.573404 | 2.230716 | 1.850892 | 0.003102 | 0.003054 | 0.002989 |
| test_construct.test | RUN | 2.447670 | 25.283630 | 17.841384 | 0.006012 | 0.005945 | 0.006083 |
| test_relaxed.test | RUN | 0.550679 | 1.574773 | 1.616993 | 0.002658 | 0.002934 | 0.002810 |
| test_assign.test | RUN | 6.624212 | 79.894579 | 60.955277 | 0.009952 | 0.005506 | 0.006185 |
| test_construct_ref.test | RUN | 0.706859 | 3.864204 | 2.649244 | 0.003860 | 0.003746 | 0.003643 |
| test_construct_cref.test | RUN | 0.811081 | 3.672635 | 3.345714 | 0.004271 | 0.004393 | 0.004165 |
| test_any_cast.test | RUN | 0.659558 | 3.753847 | 2.572921 | 0.003552 | 0.003652 | 0.003550 |
| test_binding_of.test | RUN | 0.531306 | 1.463041 | 1.511311 | 0.002870 | 0.002861 | 0.002558 |
| test_typeid_of.test | RUN | 0.559992 | 2.033335 | 1.746591 | 0.002950 | 0.003010 | 0.002856 |
| test_nested.test | RUN | 0.595979 | 2.055323 | 1.962959 | 0.002899 | 0.003039 | 0.002646 |
| test_less.test | RUN | 0.802161 | 4.010450 | 3.301086 | 0.003210 | 0.003827 | 0.003671 |
| test_equal.test | RUN | 0.734322 | 3.858843 | 2.730070 | 0.003625 | 0.003645 | 0.003314 |
| test_negate.test | RUN | 0.532220 | 1.517415 | 1.570272 | 0.003098 | 0.002861 | 0.002728 |
| test_dereference.test | RUN | 0.596680 | 1.966941 | 1.886474 | 0.003438 | 0.003181 | 0.002835 |
| test_subscript.test | RUN | 0.613153 | 2.241038 | 1.978519 | 0.003047 | 0.003292 | 0.002960 |
| test_forward_iterator.test | RUN | 0.697276 | 2.623914 | 2.403990 | 0.003025 | 0.003154 | 0.002691 |
| test_tuple.test | RUN | 0.638494 | 2.634101 | 2.069114 | 0.002953 | 0.003180 | 0.002978 |
| test_stream.test | RUN | 0.837051 | 4.244032 | 3.155206 | 0.004041 | 0.004008 | 0.003796 |
| test_deduced.test | RUN | 0.539104 | 1.538629 | 1.555872 | 0.003112 | 0.002938 | 0.002607 |
| test_same_type.test | RUN | 0.573296 | 2.082933 | 1.912929 | 0.003514 | 0.002936 | 0.002906 |
| test_member.test | RUN | 0.785475 | 4.074582 | 3.010227 | 0.004137 | 0.004482 | 0.004289 |
| test_null.test | RUN | 0.555457 | 1.993964 | 1.671854 | 0.003030 | 0.003054 | 0.002943 |
| test_free.test | RUN | 0.662642 | 3.325206 | 2.372098 | 0.003153 | 0.003626 | 0.003500 |
| test_is_empty.test | RUN | 0.523641 | 1.662568 | 1.555616 | 0.004439 | 0.002986 | 0.002837 |
| test_dynamic_any_cast.test | RUN | 1.010380 | 4.825574 | 4.430721 | 0.004079 | 0.004109 | 0.004008 |
| test_limits.test | RUN | 0.876710 | 3.259407 | 3.084581 | 0.003332 | 0.003482 | 0.003139 |
| test_param.test | COMPILE | 0.355843 | 0.955322 | 1.013658 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.348536 | 0.713319 | 0.875103 | — | — | — |
| test_sfinae.test | COMPILE | 0.343657 | 0.724880 | 0.904563 | — | — | — |
| test_interface_order.test | COMPILE | 0.333219 | 0.700381 | 0.884447 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.040487 | 0.063773 | 0.071066 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.316612 | 0.682178 | 0.818516 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.325128 | 0.690802 | 0.842198 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.320544 | 0.686059 | 0.843661 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.321497 | 0.686193 | 0.764540 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.322977 | 0.673236 | 0.830055 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.316584 | 0.672889 | 0.798412 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.323583 | 0.697330 | 0.780441 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.345726 | 0.724838 | 0.869760 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.316743 | 0.674583 | 0.751260 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.321345 | 0.683501 | 0.829827 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.322139 | 0.676409 | 0.755257 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.317124 | 0.691775 | 0.838774 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.319800 | 0.731737 | 0.851424 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.322799 | 0.714185 | 0.820793 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.321965 | 0.726627 | 0.879693 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.320425 | 0.699363 | 0.819719 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.327436 | 0.692551 | 0.838054 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.326219 | 0.688798 | 0.858100 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.339272 | 0.698781 | 0.868573 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.333824 | 0.709376 | 0.786737 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.324573 | 0.705028 | 0.861230 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.325736 | 0.711151 | 0.866861 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.290041 | 0.717242 | 0.782158 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.278682 | 0.523755 | 0.517691 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.925×† | 0.945×, 0.904× | 1.058× |
| clang | 1.009× | 1.009×, 1.009× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001858s | 0.001823s | 0.002178s | byte equality observed |
| test_add_assign.test | 10 | 0.001897s | 0.001810s | 0.002151s | byte equality observed |
| test_any_cast.test | 9 | 0.002215s | 0.002033s | 0.002488s | byte equality observed |
| test_assign.test | 4 | 0.006301s | 0.004726s | 0.006894s | byte equality observed |
| test_binding.test | 10 | 0.002056s | 0.001697s | 0.002080s | byte equality observed |
| test_binding_of.test | 9 | 0.002038s | 0.001624s | 0.001943s | byte equality observed |
| test_callable.test | 8 | 0.003129s | 0.002656s | 0.002967s | byte equality observed |
| test_construct.test | 6 | 0.003925s | 0.003343s | 0.003835s | byte equality observed |
| test_construct_cref.test | 8 | 0.002871s | 0.002583s | 0.002791s | byte equality observed |
| test_construct_ref.test | 8 | 0.002614s | 0.002405s | 0.002556s | byte equality observed |
| test_deduced.test | 10 | 0.002023s | 0.001976s | 0.001942s | byte equality observed |
| test_dereference.test | 10 | 0.002146s | 0.002069s | 0.002044s | byte equality observed |
| test_dynamic_any_cast.test | 9 | 0.002805s | 0.002747s | 0.002805s | byte equality observed |
| test_equal.test | 9 | 0.002431s | 0.002352s | 0.002340s | byte equality observed |
| test_forward_iterator.test | 10 | 0.002124s | 0.002056s | 0.002071s | byte equality observed |
| test_free.test | 9 | 0.002411s | 0.002346s | 0.002335s | byte equality observed |
| test_increment.test | 10 | 0.002083s | 0.001992s | 0.002009s | byte equality observed |
| test_is_empty.test | 10 | 0.002055s | 0.002052s | 0.002007s | byte equality observed |
| test_less.test | 8 | 0.002631s | 0.002557s | 0.002509s | byte equality observed |
| test_limits.test | 10 | 0.002212s | 0.002172s | 0.002118s | byte equality observed |
| test_member.test | 8 | 0.002816s | 0.002824s | 0.002788s | byte equality observed |
| test_negate.test | 10 | 0.002016s | 0.001991s | 0.001960s | byte equality observed |
| test_nested.test | 9 | 0.002094s | 0.002057s | 0.002031s | byte equality observed |
| test_null.test | 10 | 0.002115s | 0.002060s | 0.002046s | byte equality observed |
| test_reference.test | 10 | 0.002156s | 0.002132s | 0.002118s | byte equality observed |
| test_relaxed.test | 10 | 0.002054s | 0.002049s | 0.002005s | byte equality observed |
| test_same_type.test | 10 | 0.002091s | 0.002096s | 0.002062s | byte equality observed |
| test_stream.test | 8 | 0.002688s | 0.002691s | 0.002585s | byte equality observed |
| test_subscript.test | 10 | 0.002165s | 0.002123s | 0.002120s | byte equality observed |
| test_tuple.test | 10 | 0.002166s | 0.002123s | 0.002151s | byte equality observed |
| test_typeid_of.test | 9 | 0.002176s | 0.002175s | 0.002151s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
