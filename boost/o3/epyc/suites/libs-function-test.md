# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.382810 | 1.993582 | 1.957807 | 0.001834 | 0.002151 | 0.002251 |
| function_test_no_rtti.test | RUN | 0.380153 | 1.989919 | 1.983595 | 0.001856 | 0.002014 | 0.001714 |
| function_n_test.test | RUN | 0.357636 | 1.665644 | 1.664485 | 0.001848 | 0.002042 | 0.002006 |
| allocator_test.test | RUN | 0.290534 | 0.917401 | 1.172002 | 0.001950 | 0.001990 | 0.001934 |
| stateless_test.test | RUN | 0.227296 | 0.524497 | 0.744956 | 0.002048 | 0.001882 | 0.002010 |
| lambda_test.test | RUN | 0.479317 | 1.255307 | 1.657117 | 0.001986 | 0.001713 | 0.001716 |
| function_test_fail1.test | COMPILE_FAIL | 0.173085 | 0.356131 | 0.514155 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.172646 | 0.363414 | 0.562023 | — | — | — |
| function_30.test | COMPILE | 0.178247 | 0.384359 | 0.563161 | — | — | — |
| function_30_repeat.test | COMPILE | 0.184800 | 0.390672 | 0.548458 | — | — | — |
| function_arith_cxx98.test | RUN | 0.237225 | 0.623474 | 0.816236 | 0.002022 | 0.001828 | 0.002013 |
| function_arith_portable.test | RUN | 0.231588 | 0.588440 | 0.805213 | 0.001942 | 0.002106 | 0.002070 |
| sum_avg_cxx98.test | RUN | 0.216811 | 0.509598 | 0.773825 | 0.001807 | 0.001940 | 0.001982 |
| sum_avg_portable.test | RUN | 0.216699 | 0.472855 | 0.707369 | 0.002068 | 0.002066 | 0.001973 |
| mem_fun_cxx98.test | RUN | 0.251620 | 0.703735 | 0.888982 | 0.001942 | 0.001834 | 0.001949 |
| mem_fun_portable.test | RUN | 0.245673 | 0.642303 | 0.871862 | 0.001452 | 0.001900 | 0.001933 |
| std_bind_cxx98.test | RUN | 0.232308 | 0.599980 | 0.760523 | 0.002096 | 0.001772 | 0.001887 |
| std_bind_portable.test | RUN | 0.219950 | 0.563573 | 0.802131 | 0.001961 | 0.002052 | 0.001774 |
| function_ref_cxx98.test | RUN | 0.218047 | 0.515748 | 0.740246 | 0.001860 | 0.001854 | 0.001921 |
| function_ref_portable.test | RUN | 0.218661 | 0.481408 | 0.723612 | 0.002032 | 0.001712 | 0.001896 |
| contains_test.test | RUN | 0.275857 | 0.974541 | 1.104832 | 0.001934 | 0.001976 | 0.001906 |
| contains2_test.test | RUN | 0.250286 | 0.700453 | 0.877176 | 0.002091 | 0.001901 | 0.001804 |
| nothrow_swap.test | RUN | 0.247084 | 0.659924 | 0.854414 | 0.001980 | 0.001753 | 0.001953 |
| rvalues_test.test | RUN | 0.261784 | 0.795358 | 0.954457 | 0.002020 | 0.001852 | 0.001607 |
| function_typeof_test.test | COMPILE | 0.185303 | 0.367587 | 0.536838 | — | — | — |
| result_arg_types_test.test | RUN | 0.257660 | 0.574714 | 0.889549 | 0.002007 | 0.001842 | 0.001795 |
| result_arg_n_types_test.test | RUN | 0.263414 | 0.615256 | 1.043273 | 0.001936 | 0.001910 | 0.002038 |
| test_bad_function_call_shared.test | RUN | 0.220944 | 0.533479 | 0.783247 | 0.002044 | 0.002208 | 0.002078 |
| test_bad_function_call_static.test | RUN | 0.222415 | 0.519263 | 0.784448 | 0.001870 | 0.002014 | 0.001914 |
| mixed_cxxstd_shared.test | RUN | 0.239672 | 0.622195 | 0.791495 | 0.002154 | 0.002038 | 0.002137 |
| mixed_cxxstd_static.test | RUN | 0.229157 | 0.614809 | 0.858581 | 0.002010 | 0.001840 | 0.001926 |
| mixed_cxxstd_shared_0x.test | RUN | 0.229494 | 0.613332 | 0.859768 | 0.002327 | 0.002365 | 0.002190 |
| mixed_cxxstd_static_0x.test | RUN | 0.236977 | 0.606970 | 0.816366 | 0.001655 | 0.002018 | 0.001826 |
| mixed_cxxstd_shared_14.test | RUN | 0.244286 | 0.612794 | 0.852134 | 0.001992 | 0.002082 | 0.001848 |
| mixed_cxxstd_static_14.test | RUN | 0.234446 | 0.620913 | 0.816565 | 0.002037 | 0.002132 | 0.001763 |
| return_function_shared.test | RUN | 0.227064 | 0.612899 | 0.850878 | 0.002140 | 0.001918 | 0.002192 |
| return_function_static.test | RUN | 0.225000 | 0.617130 | 0.786796 | 0.002015 | 0.001859 | 0.001948 |
| return_function_shared_0x.test | RUN | 0.233292 | 0.613460 | 0.830668 | 0.002259 | 0.002170 | 0.001924 |
| return_function_static_0x.test | RUN | 0.237433 | 0.606494 | 0.801090 | 0.002144 | 0.001963 | 0.002004 |
| return_function_shared_14.test | RUN | 0.232260 | 0.615774 | 0.816676 | 0.002097 | 0.001961 | 0.001945 |
| return_function_static_14.test | RUN | 0.240568 | 0.606216 | 0.829534 | 0.001934 | 0.002034 | 0.001985 |
| quick.test | RUN | 0.238359 | 0.609333 | 0.844955 | 0.002079 | 0.002004 | 0.001854 |
| issue_42.test | COMPILE | 0.193653 | 0.400019 | 0.536861 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.309868 | 0.825089 | 1.170882 | 0.001918 | 0.002012 | 0.001862 |
| contains_test_no_rtti.test | RUN | 0.275925 | 0.943451 | 1.130013 | 0.001741 | 0.001816 | 0.001696 |
| contains2_test_no_rtti.test | RUN | 0.257359 | 0.696210 | 0.912262 | 0.001780 | 0.001795 | 0.001530 |
| contains3_test.test | RUN | 0.229077 | 0.568865 | 0.793593 | 0.001511 | 0.001919 | 0.001591 |
| contains3_test_no_rtti.test | RUN | 0.157505 | 0.445898 | 0.536125 | 0.001638 | 0.001460 | 0.001386 |
| issue_53.test | COMPILE | 0.144113 | 0.300724 | 0.387949 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.011× | 1.021×, 1.001× | 0.995× |
| clang | 1.001× | 1.007×, 0.996× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001112s | 0.001104s | 0.001108s | byte equality observed |
| contains2_test.test | 10 | 0.001110s | 0.001108s | 0.001096s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001110s | 0.001110s | 0.001097s | byte equality observed |
| contains3_test.test | 10 | 0.001106s | 0.001084s | 0.001100s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001099s | 0.001081s | 0.001172s | byte equality observed |
| contains_test.test | 10 | 0.001116s | 0.001095s | 0.001207s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001104s | 0.001108s | 0.001209s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001097s | 0.001166s | 0.001191s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001115s | 0.001194s | 0.001211s | byte equality observed |
| function_arith_portable.test | 10 | 0.001126s | 0.001238s | 0.001247s | byte equality observed |
| function_n_test.test | 10 | 0.001141s | 0.001238s | 0.001185s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001112s | 0.001183s | 0.001246s | byte equality observed |
| function_ref_portable.test | 10 | 0.001168s | 0.001136s | 0.001176s | byte equality observed |
| function_test.test | 10 | 0.001244s | 0.001241s | 0.001240s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001270s | 0.001238s | 0.001243s | byte equality observed |
| lambda_test.test | 10 | 0.001172s | 0.001240s | 0.001293s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001208s | 0.001203s | 0.001192s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001172s | 0.001199s | 0.001199s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001287s | 0.001279s | 0.001291s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001311s | 0.001317s | 0.001363s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001310s | 0.001300s | 0.001342s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001197s | 0.001182s | 0.001182s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001178s | 0.001199s | 0.001170s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001205s | 0.001165s | 0.001153s | byte equality observed |
| nothrow_swap.test | 10 | 0.001203s | 0.001180s | 0.001198s | byte equality observed |
| quick.test | 10 | 0.001193s | 0.001211s | 0.001203s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001208s | 0.001194s | 0.001172s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001173s | 0.001166s | 0.001205s | byte equality observed |
| return_function_shared.test | 10 | 0.001302s | 0.001272s | 0.001318s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001345s | 0.001305s | 0.001250s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001291s | 0.001314s | 0.001286s | byte equality observed |
| return_function_static.test | 10 | 0.001227s | 0.001194s | 0.001181s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001184s | 0.001201s | 0.001168s | byte equality observed |
| return_function_static_14.test | 10 | 0.001209s | 0.001226s | 0.001184s | byte equality observed |
| rvalues_test.test | 10 | 0.001214s | 0.001228s | 0.001226s | byte equality observed |
| stateless_test.test | 10 | 0.001244s | 0.001207s | 0.001195s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001157s | 0.001182s | 0.001200s | byte equality observed |
| std_bind_portable.test | 10 | 0.001153s | 0.001143s | 0.001182s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001185s | 0.001183s | 0.001155s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001146s | 0.001143s | 0.001181s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001347s | 0.001278s | 0.001290s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001204s | 0.001203s | 0.001260s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
