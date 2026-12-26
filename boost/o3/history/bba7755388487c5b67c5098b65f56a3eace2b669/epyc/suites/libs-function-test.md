# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.379987 | 1.947577 | 2.033052 | 0.001917 | 0.001976 | 0.001512 |
| function_test_no_rtti.test | RUN | 0.376787 | 2.016109 | 2.025985 | 0.001746 | 0.001834 | 0.001962 |
| function_n_test.test | RUN | 0.357819 | 1.621224 | 1.723319 | 0.001944 | 0.001767 | 0.001928 |
| allocator_test.test | RUN | 0.290698 | 0.955685 | 1.210446 | 0.002084 | 0.001949 | 0.002025 |
| stateless_test.test | RUN | 0.225149 | 0.521793 | 0.764096 | 0.002030 | 0.001798 | 0.002104 |
| lambda_test.test | RUN | 0.481147 | 1.267226 | 1.616027 | 0.001843 | 0.001950 | 0.002144 |
| function_test_fail1.test | COMPILE_FAIL | 0.166919 | 0.356206 | 0.544893 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.176179 | 0.363853 | 0.552198 | — | — | — |
| function_30.test | COMPILE | 0.185099 | 0.384999 | 0.591326 | — | — | — |
| function_30_repeat.test | COMPILE | 0.178366 | 0.375185 | 0.580859 | — | — | — |
| function_arith_cxx98.test | RUN | 0.223163 | 0.647246 | 0.835435 | 0.001980 | 0.001880 | 0.002136 |
| function_arith_portable.test | RUN | 0.225880 | 0.586256 | 0.802174 | 0.001707 | 0.001804 | 0.002052 |
| sum_avg_cxx98.test | RUN | 0.223367 | 0.533036 | 0.785819 | 0.001694 | 0.001881 | 0.001914 |
| sum_avg_portable.test | RUN | 0.202097 | 0.477295 | 0.706756 | 0.002008 | 0.002096 | 0.002058 |
| mem_fun_cxx98.test | RUN | 0.252791 | 0.715908 | 0.871634 | 0.001836 | 0.001760 | 0.002181 |
| mem_fun_portable.test | RUN | 0.246974 | 0.677887 | 0.918012 | 0.001758 | 0.002090 | 0.002104 |
| std_bind_cxx98.test | RUN | 0.236090 | 0.627346 | 0.812696 | 0.001858 | 0.001700 | 0.001888 |
| std_bind_portable.test | RUN | 0.229424 | 0.562412 | 0.761759 | 0.001997 | 0.002076 | 0.001780 |
| function_ref_cxx98.test | RUN | 0.223097 | 0.526510 | 0.751746 | 0.001844 | 0.001896 | 0.002027 |
| function_ref_portable.test | RUN | 0.223234 | 0.472686 | 0.724392 | 0.001924 | 0.001719 | 0.002213 |
| contains_test.test | RUN | 0.281962 | 0.945376 | 1.123714 | 0.001769 | 0.002335 | 0.001873 |
| contains2_test.test | RUN | 0.249104 | 0.690287 | 0.895276 | 0.002046 | 0.002178 | 0.002110 |
| nothrow_swap.test | RUN | 0.235187 | 0.668213 | 0.850781 | 0.001793 | 0.001900 | 0.002231 |
| rvalues_test.test | RUN | 0.269521 | 0.784903 | 0.993825 | 0.001938 | 0.002200 | 0.001599 |
| function_typeof_test.test | COMPILE | 0.173515 | 0.372310 | 0.530559 | — | — | — |
| result_arg_types_test.test | RUN | 0.244798 | 0.564021 | 0.928801 | 0.001706 | 0.001988 | 0.002051 |
| result_arg_n_types_test.test | RUN | 0.265408 | 0.613884 | 1.028891 | 0.001962 | 0.001943 | 0.001911 |
| test_bad_function_call_shared.test | RUN | 0.227216 | 0.528291 | 0.790067 | 0.002204 | 0.002240 | 0.002440 |
| test_bad_function_call_static.test | RUN | 0.235845 | 0.521099 | 0.755049 | 0.001717 | 0.002097 | 0.001922 |
| mixed_cxxstd_shared.test | RUN | 0.244212 | 0.623520 | 0.850638 | 0.001986 | 0.002196 | 0.002207 |
| mixed_cxxstd_static.test | RUN | 0.239747 | 0.622240 | 0.891231 | 0.001787 | 0.001876 | 0.001687 |
| mixed_cxxstd_shared_0x.test | RUN | 0.235467 | 0.606889 | 0.845731 | 0.001840 | 0.002401 | 0.002348 |
| mixed_cxxstd_static_0x.test | RUN | 0.234394 | 0.614709 | 0.889533 | 0.001768 | 0.001807 | 0.001942 |
| mixed_cxxstd_shared_14.test | RUN | 0.237548 | 0.621637 | 0.830844 | 0.002020 | 0.002157 | 0.002351 |
| mixed_cxxstd_static_14.test | RUN | 0.235416 | 0.618532 | 0.868447 | 0.001776 | 0.001926 | 0.001938 |
| return_function_shared.test | RUN | 0.229805 | 0.600300 | 0.830036 | 0.001995 | 0.002302 | 0.002314 |
| return_function_static.test | RUN | 0.230786 | 0.605698 | 0.865049 | 0.001822 | 0.001874 | 0.001905 |
| return_function_shared_0x.test | RUN | 0.229385 | 0.625840 | 0.832163 | 0.001926 | 0.002288 | 0.002304 |
| return_function_static_0x.test | RUN | 0.231883 | 0.602118 | 0.807695 | 0.002073 | 0.002110 | 0.002093 |
| return_function_shared_14.test | RUN | 0.222097 | 0.612464 | 0.868431 | 0.002135 | 0.002010 | 0.002264 |
| return_function_static_14.test | RUN | 0.237627 | 0.614831 | 0.849257 | 0.001228 | 0.002033 | 0.002020 |
| quick.test | RUN | 0.242453 | 0.627159 | 0.843725 | 0.001970 | 0.001831 | 0.002075 |
| issue_42.test | COMPILE | 0.171871 | 0.403382 | 0.577307 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.312281 | 0.866710 | 1.232619 | 0.001710 | 0.001950 | 0.001733 |
| contains_test_no_rtti.test | RUN | 0.277315 | 0.943890 | 1.128188 | 0.002100 | 0.001806 | 0.001694 |
| contains2_test_no_rtti.test | RUN | 0.251590 | 0.685836 | 0.922003 | 0.001866 | 0.001818 | 0.001413 |
| contains3_test.test | RUN | 0.244110 | 0.547208 | 0.819590 | 0.001492 | 0.002012 | 0.001738 |
| contains3_test_no_rtti.test | RUN | 0.155243 | 0.439098 | 0.559333 | 0.001378 | 0.001429 | 0.001413 |
| issue_53.test | COMPILE | 0.142604 | 0.322656 | 0.428216 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.988×, 0.997× | 1.006× |
| clang | 1.004× | 0.992×, 1.016× | 0.979× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001137s | 0.001103s | 0.001157s | byte equality observed |
| contains2_test.test | 10 | 0.001131s | 0.001109s | 0.001132s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001123s | 0.001149s | 0.001167s | byte equality observed |
| contains3_test.test | 10 | 0.001137s | 0.001158s | 0.001200s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001105s | 0.001122s | 0.001229s | byte equality observed |
| contains_test.test | 10 | 0.001137s | 0.001110s | 0.001236s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001132s | 0.001111s | 0.001261s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001117s | 0.001194s | 0.001253s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001247s | 0.001237s | 0.001246s | byte equality observed |
| function_arith_portable.test | 10 | 0.001279s | 0.001240s | 0.001286s | byte equality observed |
| function_n_test.test | 10 | 0.001223s | 0.001209s | 0.001218s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001247s | 0.001177s | 0.001249s | byte equality observed |
| function_ref_portable.test | 10 | 0.001193s | 0.001171s | 0.001174s | byte equality observed |
| function_test.test | 10 | 0.001272s | 0.001291s | 0.001306s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001269s | 0.001302s | 0.001305s | byte equality observed |
| lambda_test.test | 10 | 0.001248s | 0.001227s | 0.001242s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001256s | 0.001255s | 0.001265s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001223s | 0.001179s | 0.001289s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001320s | 0.001336s | 0.001329s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001381s | 0.001330s | 0.001364s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001317s | 0.001334s | 0.001396s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001266s | 0.001236s | 0.001215s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001219s | 0.001207s | 0.001306s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001244s | 0.001191s | 0.001256s | byte equality observed |
| nothrow_swap.test | 10 | 0.001261s | 0.001226s | 0.001231s | byte equality observed |
| quick.test | 10 | 0.001252s | 0.001234s | 0.001217s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001216s | 0.001238s | 0.001219s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001249s | 0.001223s | 0.001189s | byte equality observed |
| return_function_shared.test | 10 | 0.001331s | 0.001343s | 0.001323s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001320s | 0.001369s | 0.001352s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001348s | 0.001367s | 0.001331s | byte equality observed |
| return_function_static.test | 10 | 0.001257s | 0.001191s | 0.001245s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001233s | 0.001184s | 0.001230s | byte equality observed |
| return_function_static_14.test | 10 | 0.001256s | 0.001200s | 0.001229s | byte equality observed |
| rvalues_test.test | 10 | 0.001259s | 0.001268s | 0.001245s | byte equality observed |
| stateless_test.test | 10 | 0.001253s | 0.001210s | 0.001243s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001188s | 0.001193s | 0.001183s | byte equality observed |
| std_bind_portable.test | 10 | 0.001175s | 0.001175s | 0.001279s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001229s | 0.001206s | 0.001163s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001216s | 0.001212s | 0.001245s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001349s | 0.001315s | 0.001384s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001284s | 0.001252s | 0.001223s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
