# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.225748 | 1.273252 | 0.920436 | 0.001476 | 0.001599 | 0.001480 |
| function_test_no_rtti.test | RUN | 0.222879 | 1.260237 | 0.919193 | 0.001462 | 0.001716 | 0.001309 |
| function_n_test.test | RUN | 0.214816 | 1.026578 | 0.781563 | 0.001517 | 0.001658 | 0.001296 |
| allocator_test.test | RUN | 0.174268 | 0.588501 | 0.524118 | 0.001700 | 0.001856 | 0.001631 |
| stateless_test.test | RUN | 0.137936 | 0.320956 | 0.332798 | 0.001716 | 0.001400 | 0.001584 |
| lambda_test.test | RUN | 0.292307 | 0.761687 | 0.718250 | 0.001758 | 0.001481 | 0.001403 |
| function_test_fail1.test | COMPILE_FAIL | 0.104731 | 0.211285 | 0.224306 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.106500 | 0.214232 | 0.222952 | — | — | — |
| function_30.test | COMPILE | 0.107879 | 0.223217 | 0.231795 | — | — | — |
| function_30_repeat.test | COMPILE | 0.102268 | 0.225322 | 0.242168 | — | — | — |
| function_arith_cxx98.test | RUN | 0.131352 | 0.385297 | 0.363286 | 0.001671 | 0.001770 | 0.001358 |
| function_arith_portable.test | RUN | 0.128418 | 0.357729 | 0.353421 | 0.001280 | 0.001636 | 0.001627 |
| sum_avg_cxx98.test | RUN | 0.125227 | 0.322033 | 0.341785 | 0.001322 | 0.001720 | 0.001514 |
| sum_avg_portable.test | RUN | 0.129086 | 0.294853 | 0.311358 | 0.001647 | 0.001694 | 0.001590 |
| mem_fun_cxx98.test | RUN | 0.140433 | 0.452243 | 0.400362 | 0.001737 | 0.001466 | 0.001540 |
| mem_fun_portable.test | RUN | 0.137582 | 0.404795 | 0.369723 | 0.001370 | 0.001636 | 0.001580 |
| std_bind_cxx98.test | RUN | 0.130824 | 0.387879 | 0.365531 | 0.001694 | 0.001686 | 0.001498 |
| std_bind_portable.test | RUN | 0.173267 | 0.343983 | 0.344745 | 0.001728 | 0.001765 | 0.001330 |
| function_ref_cxx98.test | RUN | 0.129727 | 0.310247 | 0.306060 | 0.001602 | 0.001736 | 0.001430 |
| function_ref_portable.test | RUN | 0.128409 | 0.283313 | 0.312109 | 0.001402 | 0.001494 | 0.001434 |
| contains_test.test | RUN | 0.160217 | 0.588431 | 0.490867 | 0.001390 | 0.001807 | 0.001314 |
| contains2_test.test | RUN | 0.152801 | 0.435793 | 0.387322 | 0.001854 | 0.001874 | 0.001162 |
| nothrow_swap.test | RUN | 0.151257 | 0.411325 | 0.371087 | 0.001648 | 0.001680 | 0.001318 |
| rvalues_test.test | RUN | 0.164795 | 0.486708 | 0.419194 | 0.001457 | 0.001474 | 0.001577 |
| function_typeof_test.test | COMPILE | 0.115896 | 0.214369 | 0.234182 | — | — | — |
| result_arg_types_test.test | RUN | 0.153433 | 0.340942 | 0.379539 | 0.001635 | 0.001724 | 0.001285 |
| result_arg_n_types_test.test | RUN | 0.163414 | 0.367047 | 0.463087 | 0.001468 | 0.001677 | 0.001511 |
| test_bad_function_call_shared.test | RUN | 0.142968 | 0.321290 | 0.323563 | 0.001703 | 0.001843 | 0.001713 |
| test_bad_function_call_static.test | RUN | 0.134848 | 0.317341 | 0.312042 | 0.001735 | 0.001794 | 0.001320 |
| mixed_cxxstd_shared.test | RUN | 0.148314 | 0.374820 | 0.369466 | 0.001634 | 0.001638 | 0.001426 |
| mixed_cxxstd_static.test | RUN | 0.144951 | 0.369945 | 0.373941 | 0.001762 | 0.001578 | 0.001351 |
| mixed_cxxstd_shared_0x.test | RUN | 0.145730 | 0.378653 | 0.361352 | 0.001967 | 0.002044 | 0.001471 |
| mixed_cxxstd_static_0x.test | RUN | 0.141375 | 0.368609 | 0.374696 | 0.001748 | 0.001954 | 0.001636 |
| mixed_cxxstd_shared_14.test | RUN | 0.142091 | 0.376138 | 0.379083 | 0.001606 | 0.001636 | 0.001771 |
| mixed_cxxstd_static_14.test | RUN | 0.140311 | 0.368342 | 0.367264 | 0.001736 | 0.001930 | 0.001391 |
| return_function_shared.test | RUN | 0.139499 | 0.373697 | 0.359863 | 0.001581 | 0.002030 | 0.001572 |
| return_function_static.test | RUN | 0.145202 | 0.375450 | 0.346567 | 0.001520 | 0.001589 | 0.003648 |
| return_function_shared_0x.test | RUN | 0.142576 | 0.380282 | 0.373184 | 0.001640 | 0.001855 | 0.001601 |
| return_function_static_0x.test | RUN | 0.139488 | 0.363890 | 0.397786 | 0.001658 | 0.001662 | 0.001336 |
| return_function_shared_14.test | RUN | 0.139479 | 0.378542 | 0.360155 | 0.001585 | 0.001738 | 0.001470 |
| return_function_static_14.test | RUN | 0.140970 | 0.362556 | 0.351760 | 0.001796 | 0.001512 | 0.001522 |
| quick.test | RUN | 0.143971 | 0.348470 | 0.361208 | 0.001798 | 0.001537 | 0.001310 |
| issue_42.test | COMPILE | 0.113498 | 0.227216 | 0.232133 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.182529 | 0.490624 | 0.529140 | 0.001525 | 0.001699 | 0.001378 |
| contains_test_no_rtti.test | RUN | 0.172454 | 0.562585 | 0.498219 | 0.001558 | 0.001536 | 0.001469 |
| contains2_test_no_rtti.test | RUN | 0.156839 | 0.417461 | 0.384748 | 0.001370 | 0.001468 | 0.001366 |
| contains3_test.test | RUN | 0.148847 | 0.336335 | 0.347214 | 0.001860 | 0.001717 | 0.001493 |
| contains3_test_no_rtti.test | RUN | 0.112349 | 0.260613 | 0.240327 | 0.001357 | 0.001336 | 0.000999 |
| issue_53.test | COMPILE | 0.090967 | 0.181229 | 0.173462 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.985×, 1.019× | 1.011× |
| clang | 0.945×† | 0.916×, 0.973× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000823s | 0.000848s | 0.000816s | byte equality observed |
| contains2_test.test | 10 | 0.000830s | 0.000845s | 0.000834s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000856s | 0.000865s | 0.000830s | byte equality observed |
| contains3_test.test | 10 | 0.000832s | 0.000847s | 0.000842s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000855s | 0.000852s | 0.000827s | byte equality observed |
| contains_test.test | 10 | 0.000857s | 0.000843s | 0.000831s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000853s | 0.000868s | 0.000853s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000835s | 0.000850s | 0.000861s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000868s | 0.000863s | 0.000852s | byte equality observed |
| function_arith_portable.test | 10 | 0.000870s | 0.000870s | 0.000854s | byte equality observed |
| function_n_test.test | 10 | 0.000855s | 0.000860s | 0.000855s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000821s | 0.000816s | 0.000830s | byte equality observed |
| function_ref_portable.test | 10 | 0.000834s | 0.000849s | 0.000813s | byte equality observed |
| function_test.test | 10 | 0.000894s | 0.000902s | 0.000857s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000877s | 0.000873s | 0.000866s | byte equality observed |
| lambda_test.test | 10 | 0.000852s | 0.000858s | 0.000825s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000845s | 0.000857s | 0.000826s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000825s | 0.000860s | 0.000830s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000900s | 0.000924s | 0.000908s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000903s | 0.000934s | 0.000907s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000907s | 0.000926s | 0.000919s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000835s | 0.000853s | 0.000822s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000844s | 0.000832s | 0.000831s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000832s | 0.000853s | 0.000845s | byte equality observed |
| nothrow_swap.test | 10 | 0.000848s | 0.000854s | 0.000840s | byte equality observed |
| quick.test | 10 | 0.000867s | 0.000832s | 0.000813s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000829s | 0.000837s | 0.000820s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000848s | 0.000833s | 0.000828s | byte equality observed |
| return_function_shared.test | 10 | 0.000941s | 0.000912s | 0.000927s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000909s | 0.000916s | 0.000920s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000906s | 0.000909s | 0.000906s | byte equality observed |
| return_function_static.test | 10 | 0.000857s | 0.000828s | 0.000855s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000852s | 0.000829s | 0.000840s | byte equality observed |
| return_function_static_14.test | 10 | 0.000857s | 0.000837s | 0.000835s | byte equality observed |
| rvalues_test.test | 10 | 0.000865s | 0.000829s | 0.000829s | byte equality observed |
| stateless_test.test | 10 | 0.000845s | 0.000838s | 0.000852s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000822s | 0.000812s | 0.000807s | byte equality observed |
| std_bind_portable.test | 10 | 0.000813s | 0.000812s | 0.000808s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000826s | 0.000816s | 0.000836s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000810s | 0.000799s | 0.000821s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000939s | 0.000924s | 0.000942s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000842s | 0.000844s | 0.000854s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
