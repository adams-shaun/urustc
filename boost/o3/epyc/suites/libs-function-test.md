# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.242808 | 1.324245 | 1.059559 | 0.001740 | 0.001592 | 0.001516 |
| function_test_no_rtti.test | RUN | 0.236608 | 1.307136 | 1.077012 | 0.001511 | 0.001878 | 0.001397 |
| function_n_test.test | RUN | 0.229034 | 1.099148 | 0.917410 | 0.001623 | 0.001736 | 0.001572 |
| allocator_test.test | RUN | 0.186042 | 0.612291 | 0.599685 | 0.001771 | 0.001878 | 0.001888 |
| stateless_test.test | RUN | 0.138663 | 0.353210 | 0.380929 | 0.001801 | 0.001587 | 0.001780 |
| lambda_test.test | RUN | 0.292349 | 0.794926 | 0.853244 | 0.001872 | 0.001807 | 0.001662 |
| function_test_fail1.test | COMPILE_FAIL | 0.105712 | 0.221203 | 0.248687 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.108598 | 0.217818 | 0.239730 | — | — | — |
| function_30.test | COMPILE | 0.111949 | 0.224354 | 0.328343 | — | — | — |
| function_30_repeat.test | COMPILE | 0.108873 | 0.243388 | 0.311367 | — | — | — |
| function_arith_cxx98.test | RUN | 0.143389 | 0.387879 | 0.441106 | 0.002829 | 0.001930 | 0.001657 |
| function_arith_portable.test | RUN | 0.143200 | 0.366460 | 0.367155 | 0.001253 | 0.001714 | 0.001671 |
| sum_avg_cxx98.test | RUN | 0.137083 | 0.318203 | 0.367749 | 0.001241 | 0.001790 | 0.001626 |
| sum_avg_portable.test | RUN | 0.145589 | 0.287037 | 0.342434 | 0.001757 | 0.001586 | 0.001688 |
| mem_fun_cxx98.test | RUN | 0.157684 | 0.456580 | 0.453992 | 0.001628 | 0.001671 | 0.001639 |
| mem_fun_portable.test | RUN | 0.152920 | 0.401961 | 0.438633 | 0.001162 | 0.001852 | 0.001568 |
| std_bind_cxx98.test | RUN | 0.143129 | 0.395796 | 0.391115 | 0.001464 | 0.001754 | 0.001476 |
| std_bind_portable.test | RUN | 0.141455 | 0.354367 | 0.352660 | 0.001726 | 0.001817 | 0.001677 |
| function_ref_cxx98.test | RUN | 0.135902 | 0.325892 | 0.369072 | 0.001471 | 0.001814 | 0.001652 |
| function_ref_portable.test | RUN | 0.135525 | 0.304749 | 0.344175 | 0.001409 | 0.001408 | 0.001721 |
| contains_test.test | RUN | 0.168751 | 0.610915 | 0.579232 | 0.001432 | 0.001926 | 0.001794 |
| contains2_test.test | RUN | 0.150282 | 0.458623 | 0.456924 | 0.001817 | 0.001781 | 0.001465 |
| nothrow_swap.test | RUN | 0.149955 | 0.427011 | 0.409454 | 0.001876 | 0.001835 | 0.001774 |
| rvalues_test.test | RUN | 0.157750 | 0.533936 | 0.493200 | 0.001548 | 0.001694 | 0.001522 |
| function_typeof_test.test | COMPILE | 0.108778 | 0.232144 | 0.261629 | — | — | — |
| result_arg_types_test.test | RUN | 0.152191 | 0.347904 | 0.454175 | 0.001732 | 0.001734 | 0.001743 |
| result_arg_n_types_test.test | RUN | 0.170393 | 0.376017 | 0.507113 | 0.001698 | 0.001782 | 0.001762 |
| test_bad_function_call_shared.test | RUN | 0.137510 | 0.326318 | 0.369445 | 0.001416 | 0.001860 | 0.001994 |
| test_bad_function_call_static.test | RUN | 0.141324 | 0.323544 | 0.387347 | 0.001448 | 0.001937 | 0.001808 |
| mixed_cxxstd_shared.test | RUN | 0.147404 | 0.409059 | 0.399130 | 0.001850 | 0.001825 | 0.001780 |
| mixed_cxxstd_static.test | RUN | 0.137692 | 0.393930 | 0.422787 | 0.001546 | 0.001560 | 0.001766 |
| mixed_cxxstd_shared_0x.test | RUN | 0.142924 | 0.399669 | 0.418867 | 0.001613 | 0.001960 | 0.001796 |
| mixed_cxxstd_static_0x.test | RUN | 0.145714 | 0.395802 | 0.431398 | 0.001643 | 0.001948 | 0.001511 |
| mixed_cxxstd_shared_14.test | RUN | 0.142875 | 0.395982 | 0.424877 | 0.001901 | 0.001707 | 0.001760 |
| mixed_cxxstd_static_14.test | RUN | 0.138192 | 0.412237 | 0.442114 | 0.001725 | 0.001772 | 0.001512 |
| return_function_shared.test | RUN | 0.140903 | 0.393211 | 0.391314 | 0.001608 | 0.001968 | 0.001872 |
| return_function_static.test | RUN | 0.142748 | 0.390636 | 0.397957 | 0.001628 | 0.001790 | 0.001526 |
| return_function_shared_0x.test | RUN | 0.142933 | 0.416572 | 0.405642 | 0.001931 | 0.001652 | 0.001700 |
| return_function_static_0x.test | RUN | 0.148740 | 0.384638 | 0.392519 | 0.001375 | 0.001823 | 0.001696 |
| return_function_shared_14.test | RUN | 0.148123 | 0.378669 | 0.391011 | 0.001942 | 0.002148 | 0.001461 |
| return_function_static_14.test | RUN | 0.145847 | 0.385362 | 0.382603 | 0.001636 | 0.001823 | 0.001717 |
| quick.test | RUN | 0.139196 | 0.395000 | 0.382887 | 0.001836 | 0.001850 | 0.001432 |
| issue_42.test | COMPILE | 0.112996 | 0.254654 | 0.273133 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.186289 | 0.522564 | 0.588363 | 0.001572 | 0.001754 | 0.002330 |
| contains_test_no_rtti.test | RUN | 0.169649 | 0.593490 | 0.548272 | 0.001546 | 0.001246 | 0.001439 |
| contains2_test_no_rtti.test | RUN | 0.151012 | 0.447589 | 0.428856 | 0.001471 | 0.001543 | 0.001118 |
| contains3_test.test | RUN | 0.147662 | 0.344854 | 0.389512 | 0.001870 | 0.001651 | 0.001465 |
| contains3_test_no_rtti.test | RUN | 0.108199 | 0.289301 | 0.276969 | 0.001417 | 0.001333 | 0.001258 |
| issue_53.test | COMPILE | 0.104102 | 0.201565 | 0.213098 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.972×, 0.968× | 1.000× |
| clang | 1.014× | 1.010×, 1.018× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000860s | 0.000880s | 0.000878s | byte equality observed |
| contains2_test.test | 10 | 0.000854s | 0.000904s | 0.000889s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000872s | 0.000904s | 0.000917s | byte equality observed |
| contains3_test.test | 10 | 0.000893s | 0.000878s | 0.000910s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000872s | 0.000879s | 0.000918s | byte equality observed |
| contains_test.test | 10 | 0.000880s | 0.000869s | 0.000906s | byte equality observed |
| contains_test_no_rtti.test | 9 | 0.000914s | 0.000864s | 0.000917s | byte equality observed |
| fn_eq_bind_test.test | 9 | 0.000906s | 0.000848s | 0.000894s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000890s | 0.000876s | 0.000910s | byte equality observed |
| function_arith_portable.test | 10 | 0.000887s | 0.000856s | 0.000915s | byte equality observed |
| function_n_test.test | 10 | 0.000875s | 0.000907s | 0.000914s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000864s | 0.000850s | 0.000883s | byte equality observed |
| function_ref_portable.test | 10 | 0.000837s | 0.000842s | 0.000861s | byte equality observed |
| function_test.test | 10 | 0.000923s | 0.000905s | 0.000927s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000905s | 0.000913s | 0.000910s | byte equality observed |
| lambda_test.test | 10 | 0.000877s | 0.000852s | 0.000913s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000877s | 0.000863s | 0.000901s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000881s | 0.000852s | 0.000892s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000957s | 0.000944s | 0.000975s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000966s | 0.000928s | 0.000985s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000959s | 0.000940s | 0.001014s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000885s | 0.000881s | 0.000911s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000880s | 0.000864s | 0.000872s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000891s | 0.000870s | 0.000908s | byte equality observed |
| nothrow_swap.test | 10 | 0.000890s | 0.000849s | 0.000896s | byte equality observed |
| quick.test | 10 | 0.000875s | 0.000871s | 0.000903s | byte equality observed |
| result_arg_n_types_test.test | 9 | 0.000891s | 0.000878s | 0.000880s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000868s | 0.000840s | 0.000889s | byte equality observed |
| return_function_shared.test | 8 | 0.000955s | 0.000932s | 0.000976s | byte equality observed |
| return_function_shared_0x.test | 7 | 0.000958s | 0.000929s | 0.000984s | byte equality observed |
| return_function_shared_14.test | 7 | 0.000975s | 0.000925s | 0.000983s | byte equality observed |
| return_function_static.test | 8 | 0.000864s | 0.000861s | 0.000914s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000883s | 0.000854s | 0.000891s | byte equality observed |
| return_function_static_14.test | 10 | 0.000878s | 0.000837s | 0.000902s | byte equality observed |
| rvalues_test.test | 8 | 0.000883s | 0.000845s | 0.000874s | byte equality observed |
| stateless_test.test | 10 | 0.000879s | 0.000842s | 0.000897s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000874s | 0.000837s | 0.000865s | byte equality observed |
| std_bind_portable.test | 10 | 0.000861s | 0.000818s | 0.000861s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000860s | 0.000853s | 0.000870s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000856s | 0.000819s | 0.000857s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000987s | 0.000950s | 0.001006s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000885s | 0.000860s | 0.000936s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
