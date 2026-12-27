# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.385634 | 2.032882 | 1.977994 | 0.001948 | 0.001964 | 0.001828 |
| function_test_no_rtti.test | RUN | 0.379600 | 1.989356 | 1.983836 | 0.001667 | 0.002313 | 0.002154 |
| function_n_test.test | RUN | 0.353968 | 1.668497 | 1.676033 | 0.001862 | 0.002099 | 0.002132 |
| allocator_test.test | RUN | 0.287573 | 0.952506 | 1.171722 | 0.001960 | 0.002060 | 0.002108 |
| stateless_test.test | RUN | 0.225255 | 0.529756 | 0.732197 | 0.001920 | 0.002026 | 0.001874 |
| lambda_test.test | RUN | 0.491965 | 1.266806 | 1.671177 | 0.002029 | 0.002168 | 0.001894 |
| function_test_fail1.test | COMPILE_FAIL | 0.173884 | 0.359758 | 0.556979 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.176775 | 0.364534 | 0.536146 | — | — | — |
| function_30.test | COMPILE | 0.181156 | 0.390456 | 0.574348 | — | — | — |
| function_30_repeat.test | COMPILE | 0.185035 | 0.382058 | 0.573958 | — | — | — |
| function_arith_cxx98.test | RUN | 0.239444 | 0.637125 | 0.837667 | 0.001850 | 0.001804 | 0.002041 |
| function_arith_portable.test | RUN | 0.212662 | 0.593987 | 0.762975 | 0.001926 | 0.001784 | 0.001988 |
| sum_avg_cxx98.test | RUN | 0.228495 | 0.540558 | 0.720346 | 0.001708 | 0.001815 | 0.001822 |
| sum_avg_portable.test | RUN | 0.221082 | 0.479772 | 0.751439 | 0.001976 | 0.002095 | 0.002038 |
| mem_fun_cxx98.test | RUN | 0.249519 | 0.722860 | 0.924626 | 0.001933 | 0.001736 | 0.002092 |
| mem_fun_portable.test | RUN | 0.250227 | 0.664811 | 0.910315 | 0.001878 | 0.002036 | 0.001864 |
| std_bind_cxx98.test | RUN | 0.234865 | 0.616702 | 0.775289 | 0.001746 | 0.001713 | 0.002046 |
| std_bind_portable.test | RUN | 0.220858 | 0.559793 | 0.716755 | 0.001905 | 0.001966 | 0.002012 |
| function_ref_cxx98.test | RUN | 0.215143 | 0.519591 | 0.779509 | 0.002001 | 0.002062 | 0.002062 |
| function_ref_portable.test | RUN | 0.225826 | 0.476669 | 0.749365 | 0.001810 | 0.001872 | 0.001902 |
| contains_test.test | RUN | 0.281963 | 0.960399 | 1.075109 | 0.001876 | 0.002000 | 0.001782 |
| contains2_test.test | RUN | 0.242297 | 0.697183 | 0.891997 | 0.002151 | 0.002164 | 0.002041 |
| nothrow_swap.test | RUN | 0.250236 | 0.652808 | 0.895243 | 0.001839 | 0.001965 | 0.001927 |
| rvalues_test.test | RUN | 0.273587 | 0.802436 | 0.990148 | 0.001859 | 0.002138 | 0.001946 |
| function_typeof_test.test | COMPILE | 0.179142 | 0.373108 | 0.527799 | — | — | — |
| result_arg_types_test.test | RUN | 0.243831 | 0.561281 | 0.920140 | 0.001873 | 0.002145 | 0.001940 |
| result_arg_n_types_test.test | RUN | 0.269116 | 0.610088 | 1.031417 | 0.002370 | 0.002010 | 0.002032 |
| test_bad_function_call_shared.test | RUN | 0.229683 | 0.518714 | 0.767160 | 0.002020 | 0.002282 | 0.002383 |
| test_bad_function_call_static.test | RUN | 0.227321 | 0.514886 | 0.788990 | 0.002018 | 0.001794 | 0.002142 |
| mixed_cxxstd_shared.test | RUN | 0.234062 | 0.614687 | 0.832411 | 0.002014 | 0.001861 | 0.002338 |
| mixed_cxxstd_static.test | RUN | 0.229437 | 0.621380 | 0.873020 | 0.001905 | 0.001910 | 0.001824 |
| mixed_cxxstd_shared_0x.test | RUN | 0.229757 | 0.628369 | 0.861685 | 0.001898 | 0.002415 | 0.002126 |
| mixed_cxxstd_static_0x.test | RUN | 0.242226 | 0.624121 | 0.808237 | 0.001658 | 0.001793 | 0.002096 |
| mixed_cxxstd_shared_14.test | RUN | 0.249395 | 0.635454 | 0.881267 | 0.002148 | 0.001983 | 0.002337 |
| mixed_cxxstd_static_14.test | RUN | 0.250591 | 0.613092 | 0.841104 | 0.001710 | 0.001933 | 0.001992 |
| return_function_shared.test | RUN | 0.233413 | 0.603616 | 0.827336 | 0.001959 | 0.002276 | 0.002192 |
| return_function_static.test | RUN | 0.242175 | 0.615369 | 0.821670 | 0.002067 | 0.001976 | 0.001756 |
| return_function_shared_0x.test | RUN | 0.238712 | 0.634427 | 0.836121 | 0.002122 | 0.002336 | 0.002329 |
| return_function_static_0x.test | RUN | 0.225138 | 0.620576 | 0.873921 | 0.002014 | 0.002138 | 0.002032 |
| return_function_shared_14.test | RUN | 0.237403 | 0.630657 | 0.880292 | 0.002064 | 0.002264 | 0.002176 |
| return_function_static_14.test | RUN | 0.236832 | 0.629073 | 0.861470 | 0.001820 | 0.002044 | 0.001976 |
| quick.test | RUN | 0.242411 | 0.615312 | 0.801652 | 0.002090 | 0.001870 | 0.001888 |
| issue_42.test | COMPILE | 0.188432 | 0.407406 | 0.577891 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.307259 | 0.859767 | 1.171099 | 0.001881 | 0.001863 | 0.002023 |
| contains_test_no_rtti.test | RUN | 0.284668 | 0.958046 | 1.150264 | 0.001721 | 0.001792 | 0.001390 |
| contains2_test_no_rtti.test | RUN | 0.254243 | 0.712647 | 0.911148 | 0.001491 | 0.001517 | 0.001859 |
| contains3_test.test | RUN | 0.240974 | 0.584569 | 0.849105 | 0.002004 | 0.001603 | 0.001699 |
| contains3_test_no_rtti.test | RUN | 0.158975 | 0.436935 | 0.538645 | 0.001645 | 0.001628 | 0.001552 |
| issue_53.test | COMPILE | 0.122720 | 0.307506 | 0.395392 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 0.998×, 1.007× | 1.007× |
| clang | 0.996× | 1.002×, 0.990× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001139s | 0.001126s | 0.001137s | byte equality observed |
| contains2_test.test | 10 | 0.001131s | 0.001119s | 0.001114s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001129s | 0.001123s | 0.001125s | byte equality observed |
| contains3_test.test | 10 | 0.001119s | 0.001110s | 0.001125s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001124s | 0.001123s | 0.001195s | byte equality observed |
| contains_test.test | 10 | 0.001120s | 0.001175s | 0.001276s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001113s | 0.001218s | 0.001219s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001179s | 0.001237s | 0.001228s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001259s | 0.001303s | 0.001245s | byte equality observed |
| function_arith_portable.test | 10 | 0.001246s | 0.001232s | 0.001207s | byte equality observed |
| function_n_test.test | 10 | 0.001279s | 0.001255s | 0.001205s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001177s | 0.001208s | 0.001188s | byte equality observed |
| function_ref_portable.test | 10 | 0.001182s | 0.001174s | 0.001146s | byte equality observed |
| function_test.test | 10 | 0.001254s | 0.001256s | 0.001253s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001331s | 0.001267s | 0.001266s | byte equality observed |
| lambda_test.test | 10 | 0.001273s | 0.001228s | 0.001260s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001239s | 0.001202s | 0.001198s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001233s | 0.001298s | 0.001191s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001345s | 0.001316s | 0.001355s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001340s | 0.001312s | 0.001353s | byte equality observed |
| mixed_cxxstd_shared_14.test | 9 | 0.001339s | 0.001374s | 0.001300s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001196s | 0.001196s | 0.001187s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001241s | 0.001230s | 0.001282s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001270s | 0.001279s | 0.001250s | byte equality observed |
| nothrow_swap.test | 10 | 0.001236s | 0.001260s | 0.001233s | byte equality observed |
| quick.test | 10 | 0.001213s | 0.001237s | 0.001291s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001225s | 0.001196s | 0.001216s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001213s | 0.001179s | 0.001238s | byte equality observed |
| return_function_shared.test | 10 | 0.001301s | 0.001334s | 0.001355s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001314s | 0.001369s | 0.001282s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001301s | 0.001335s | 0.001275s | byte equality observed |
| return_function_static.test | 10 | 0.001274s | 0.001184s | 0.001219s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001218s | 0.001223s | 0.001230s | byte equality observed |
| return_function_static_14.test | 10 | 0.001208s | 0.001213s | 0.001200s | byte equality observed |
| rvalues_test.test | 10 | 0.001244s | 0.001274s | 0.001235s | byte equality observed |
| stateless_test.test | 10 | 0.001218s | 0.001233s | 0.001237s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001194s | 0.001216s | 0.001182s | byte equality observed |
| std_bind_portable.test | 10 | 0.001225s | 0.001157s | 0.001164s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001181s | 0.001195s | 0.001167s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001178s | 0.001140s | 0.001165s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001336s | 0.001364s | 0.001321s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001221s | 0.001203s | 0.001190s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
