# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.352847 | 1.869604 | 1.532778 | 0.001727 | 0.001627 | 0.001537 |
| function_test_no_rtti.test | RUN | 0.346424 | 1.858523 | 1.569921 | 0.001720 | 0.001730 | 0.001451 |
| function_n_test.test | RUN | 0.320544 | 1.512495 | 1.284144 | 0.001580 | 0.001752 | 0.001669 |
| allocator_test.test | RUN | 0.249815 | 0.869349 | 0.862262 | 0.001776 | 0.001708 | 0.001693 |
| stateless_test.test | RUN | 0.187201 | 0.455773 | 0.543391 | 0.001673 | 0.001640 | 0.001681 |
| lambda_test.test | RUN | 0.394228 | 1.130913 | 1.157513 | 0.001711 | 0.001505 | 0.001528 |
| function_test_fail1.test | COMPILE_FAIL | 0.139780 | 0.299284 | 0.368901 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.142588 | 0.314295 | 0.373922 | — | — | — |
| function_30.test | COMPILE | 0.147455 | 0.320149 | 0.381927 | — | — | — |
| function_30_repeat.test | COMPILE | 0.145746 | 0.327694 | 0.386093 | — | — | — |
| function_arith_cxx98.test | RUN | 0.192165 | 0.558492 | 0.592708 | 0.001682 | 0.001704 | 0.001718 |
| function_arith_portable.test | RUN | 0.185272 | 0.533487 | 0.550011 | 0.001545 | 0.001627 | 0.001623 |
| sum_avg_cxx98.test | RUN | 0.187466 | 0.446660 | 0.515000 | 0.001629 | 0.001369 | 0.001618 |
| sum_avg_portable.test | RUN | 0.184155 | 0.414615 | 0.503846 | 0.001714 | 0.001770 | 0.001666 |
| mem_fun_cxx98.test | RUN | 0.213037 | 0.651121 | 0.662592 | 0.001625 | 0.001718 | 0.001683 |
| mem_fun_portable.test | RUN | 0.211047 | 0.580160 | 0.614046 | 0.001542 | 0.001171 | 0.001569 |
| std_bind_cxx98.test | RUN | 0.193143 | 0.525106 | 0.579001 | 0.001484 | 0.001763 | 0.001655 |
| std_bind_portable.test | RUN | 0.197597 | 0.498516 | 0.532845 | 0.001665 | 0.001714 | 0.001662 |
| function_ref_cxx98.test | RUN | 0.183650 | 0.451533 | 0.500896 | 0.001701 | 0.001681 | 0.001585 |
| function_ref_portable.test | RUN | 0.179875 | 0.408671 | 0.508223 | 0.001682 | 0.001640 | 0.001418 |
| contains_test.test | RUN | 0.234641 | 0.864418 | 0.821861 | 0.001600 | 0.001608 | 0.001499 |
| contains2_test.test | RUN | 0.205700 | 0.623025 | 0.623994 | 0.001726 | 0.001646 | 0.001663 |
| nothrow_swap.test | RUN | 0.202592 | 0.594403 | 0.606912 | 0.001610 | 0.001768 | 0.001643 |
| rvalues_test.test | RUN | 0.229634 | 0.707843 | 0.714288 | 0.001679 | 0.001750 | 0.001822 |
| function_typeof_test.test | COMPILE | 0.145293 | 0.315993 | 0.373035 | — | — | — |
| result_arg_types_test.test | RUN | 0.210483 | 0.487885 | 0.617177 | 0.001630 | 0.001626 | 0.001510 |
| result_arg_n_types_test.test | RUN | 0.218022 | 0.533129 | 0.754082 | 0.001518 | 0.001692 | 0.001704 |
| test_bad_function_call_shared.test | RUN | 0.184310 | 0.454445 | 0.552548 | 0.001634 | 0.001781 | 0.001734 |
| test_bad_function_call_static.test | RUN | 0.185223 | 0.455930 | 0.547880 | 0.001578 | 0.001797 | 0.001719 |
| mixed_cxxstd_shared.test | RUN | 0.199635 | 0.527940 | 0.590385 | 0.001735 | 0.001646 | 0.001886 |
| mixed_cxxstd_static.test | RUN | 0.197941 | 0.541030 | 0.592369 | 0.001698 | 0.001479 | 0.001526 |
| mixed_cxxstd_shared_0x.test | RUN | 0.195827 | 0.538041 | 0.606952 | 0.001990 | 0.001916 | 0.001822 |
| mixed_cxxstd_static_0x.test | RUN | 0.201635 | 0.539559 | 0.607605 | 0.001797 | 0.001790 | 0.001680 |
| mixed_cxxstd_shared_14.test | RUN | 0.197365 | 0.539556 | 0.601137 | 0.001870 | 0.001716 | 0.001734 |
| mixed_cxxstd_static_14.test | RUN | 0.198013 | 0.538896 | 0.598673 | 0.001754 | 0.001668 | 0.001718 |
| return_function_shared.test | RUN | 0.199026 | 0.542460 | 0.589250 | 0.001694 | 0.001913 | 0.001792 |
| return_function_static.test | RUN | 0.192305 | 0.547789 | 0.577513 | 0.001588 | 0.001746 | 0.001684 |
| return_function_shared_0x.test | RUN | 0.195580 | 0.555169 | 0.583679 | 0.001622 | 0.001918 | 0.001850 |
| return_function_static_0x.test | RUN | 0.197804 | 0.540458 | 0.572458 | 0.001710 | 0.001740 | 0.001645 |
| return_function_shared_14.test | RUN | 0.192057 | 0.549173 | 0.593378 | 0.001570 | 0.001617 | 0.001674 |
| return_function_static_14.test | RUN | 0.191881 | 0.541669 | 0.596832 | 0.001648 | 0.001762 | 0.001733 |
| quick.test | RUN | 0.196200 | 0.548764 | 0.587527 | 0.001704 | 0.001454 | 0.001554 |
| issue_42.test | COMPILE | 0.149975 | 0.348256 | 0.399612 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.259896 | 0.744185 | 0.847858 | 0.001622 | 0.001785 | 0.001524 |
| contains_test_no_rtti.test | RUN | 0.235643 | 0.856094 | 0.835451 | 0.001769 | 0.001725 | 0.001503 |
| contains2_test_no_rtti.test | RUN | 0.207631 | 0.619423 | 0.650842 | 0.001453 | 0.001591 | 0.001516 |
| contains3_test.test | RUN | 0.194056 | 0.481887 | 0.566947 | 0.001246 | 0.001688 | 0.001710 |
| contains3_test_no_rtti.test | RUN | 0.121458 | 0.403477 | 0.391567 | 0.001273 | 0.001254 | 0.001202 |
| issue_53.test | COMPILE | 0.106852 | 0.254690 | 0.277449 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.007×, 1.003× | 0.992× |
| clang | 0.991× | 0.991×, 0.990× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001001s | 0.001029s | 0.000987s | byte equality observed |
| contains2_test.test | 10 | 0.001001s | 0.001005s | 0.000973s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001011s | 0.001047s | 0.000967s | byte equality observed |
| contains3_test.test | 10 | 0.000996s | 0.001047s | 0.000974s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001008s | 0.001094s | 0.000997s | byte equality observed |
| contains_test.test | 10 | 0.001073s | 0.001063s | 0.001035s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001070s | 0.001055s | 0.000999s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001035s | 0.001083s | 0.001023s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001039s | 0.001060s | 0.001051s | byte equality observed |
| function_arith_portable.test | 10 | 0.001094s | 0.001094s | 0.001031s | byte equality observed |
| function_n_test.test | 10 | 0.001092s | 0.001066s | 0.001058s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001042s | 0.001007s | 0.001030s | byte equality observed |
| function_ref_portable.test | 10 | 0.001041s | 0.001003s | 0.001030s | byte equality observed |
| function_test.test | 10 | 0.001109s | 0.001102s | 0.001079s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001141s | 0.001077s | 0.001106s | byte equality observed |
| lambda_test.test | 10 | 0.001056s | 0.001065s | 0.001038s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001045s | 0.001043s | 0.001040s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001061s | 0.001059s | 0.001063s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001124s | 0.001152s | 0.001137s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001106s | 0.001110s | 0.001118s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001105s | 0.001112s | 0.001133s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001026s | 0.001049s | 0.001010s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001053s | 0.001037s | 0.001045s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001032s | 0.001064s | 0.001048s | byte equality observed |
| nothrow_swap.test | 10 | 0.001051s | 0.001077s | 0.001019s | byte equality observed |
| quick.test | 10 | 0.001093s | 0.001070s | 0.001036s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001047s | 0.001045s | 0.001052s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001042s | 0.001100s | 0.001035s | byte equality observed |
| return_function_shared.test | 10 | 0.001118s | 0.001106s | 0.001132s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001122s | 0.001176s | 0.001147s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001124s | 0.001107s | 0.001116s | byte equality observed |
| return_function_static.test | 10 | 0.001040s | 0.001037s | 0.001045s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001029s | 0.001047s | 0.001035s | byte equality observed |
| return_function_static_14.test | 10 | 0.001036s | 0.001065s | 0.001116s | byte equality observed |
| rvalues_test.test | 10 | 0.001031s | 0.001032s | 0.001023s | byte equality observed |
| stateless_test.test | 10 | 0.001041s | 0.001044s | 0.001047s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001047s | 0.001035s | 0.001024s | byte equality observed |
| std_bind_portable.test | 10 | 0.001011s | 0.000988s | 0.000984s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001001s | 0.001012s | 0.001015s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001015s | 0.001024s | 0.001011s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001143s | 0.001142s | 0.001110s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001104s | 0.001048s | 0.001037s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
