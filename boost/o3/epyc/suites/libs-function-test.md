# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.388310 | 1.964660 | 1.936323 | 0.001267 | 0.001952 | 0.001892 |
| function_test_no_rtti.test | RUN | 0.381751 | 1.945274 | 1.988287 | 0.001833 | 0.001920 | 0.001767 |
| function_n_test.test | RUN | 0.358896 | 1.633063 | 1.693973 | 0.001758 | 0.001875 | 0.001950 |
| allocator_test.test | RUN | 0.280605 | 0.907458 | 1.172221 | 0.001813 | 0.001952 | 0.001981 |
| stateless_test.test | RUN | 0.217851 | 0.519196 | 0.750994 | 0.001832 | 0.001813 | 0.002050 |
| lambda_test.test | RUN | 0.455615 | 1.241820 | 1.617262 | 0.002006 | 0.001900 | 0.001918 |
| function_test_fail1.test | COMPILE_FAIL | 0.162699 | 0.350530 | 0.561929 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.172340 | 0.367553 | 0.544902 | — | — | — |
| function_30.test | COMPILE | 0.173684 | 0.365632 | 0.572288 | — | — | — |
| function_30_repeat.test | COMPILE | 0.175408 | 0.376416 | 0.574519 | — | — | — |
| function_arith_cxx98.test | RUN | 0.227344 | 0.617268 | 0.820278 | 0.001972 | 0.001607 | 0.001897 |
| function_arith_portable.test | RUN | 0.214352 | 0.577413 | 0.755905 | 0.001842 | 0.001826 | 0.002049 |
| sum_avg_cxx98.test | RUN | 0.215855 | 0.524437 | 0.766955 | 0.001750 | 0.001678 | 0.001934 |
| sum_avg_portable.test | RUN | 0.218355 | 0.463141 | 0.724417 | 0.001944 | 0.001946 | 0.002012 |
| mem_fun_cxx98.test | RUN | 0.247828 | 0.702145 | 0.936732 | 0.001898 | 0.001752 | 0.001656 |
| mem_fun_portable.test | RUN | 0.232846 | 0.644520 | 0.903486 | 0.001864 | 0.001852 | 0.001705 |
| std_bind_cxx98.test | RUN | 0.232981 | 0.604695 | 0.797747 | 0.001786 | 0.001492 | 0.002026 |
| std_bind_portable.test | RUN | 0.232155 | 0.544577 | 0.805495 | 0.001957 | 0.002042 | 0.001994 |
| function_ref_cxx98.test | RUN | 0.214864 | 0.526274 | 0.729474 | 0.001891 | 0.001788 | 0.001878 |
| function_ref_portable.test | RUN | 0.207763 | 0.453271 | 0.687201 | 0.002015 | 0.001912 | 0.001738 |
| contains_test.test | RUN | 0.272468 | 0.939909 | 1.102295 | 0.001908 | 0.002132 | 0.001701 |
| contains2_test.test | RUN | 0.250181 | 0.684500 | 0.875897 | 0.001970 | 0.002074 | 0.002052 |
| nothrow_swap.test | RUN | 0.235404 | 0.636497 | 0.829341 | 0.001780 | 0.001719 | 0.002022 |
| rvalues_test.test | RUN | 0.258937 | 0.783330 | 0.979606 | 0.002184 | 0.001851 | 0.002056 |
| function_typeof_test.test | COMPILE | 0.169316 | 0.360578 | 0.503943 | — | — | — |
| result_arg_types_test.test | RUN | 0.248843 | 0.561009 | 0.906354 | 0.001802 | 0.002029 | 0.002074 |
| result_arg_n_types_test.test | RUN | 0.255987 | 0.623817 | 1.038514 | 0.001976 | 0.001864 | 0.002036 |
| test_bad_function_call_shared.test | RUN | 0.218125 | 0.514433 | 0.787531 | 0.002184 | 0.002248 | 0.002079 |
| test_bad_function_call_static.test | RUN | 0.219841 | 0.513158 | 0.747958 | 0.001841 | 0.001954 | 0.002066 |
| mixed_cxxstd_shared.test | RUN | 0.226895 | 0.589794 | 0.862457 | 0.001955 | 0.002068 | 0.002276 |
| mixed_cxxstd_static.test | RUN | 0.227405 | 0.609511 | 0.867925 | 0.002045 | 0.001799 | 0.001868 |
| mixed_cxxstd_shared_0x.test | RUN | 0.225665 | 0.582266 | 0.804459 | 0.002171 | 0.002234 | 0.002228 |
| mixed_cxxstd_static_0x.test | RUN | 0.233894 | 0.596639 | 0.805791 | 0.002052 | 0.001780 | 0.002050 |
| mixed_cxxstd_shared_14.test | RUN | 0.228796 | 0.608466 | 0.847583 | 0.002198 | 0.002238 | 0.002211 |
| mixed_cxxstd_static_14.test | RUN | 0.226040 | 0.602797 | 0.796928 | 0.001905 | 0.001932 | 0.001974 |
| return_function_shared.test | RUN | 0.220985 | 0.587177 | 0.843890 | 0.001823 | 0.002260 | 0.002206 |
| return_function_static.test | RUN | 0.219606 | 0.601541 | 0.832686 | 0.001925 | 0.001816 | 0.001801 |
| return_function_shared_0x.test | RUN | 0.225841 | 0.614683 | 0.796497 | 0.002220 | 0.002233 | 0.002139 |
| return_function_static_0x.test | RUN | 0.228119 | 0.584450 | 0.782276 | 0.002065 | 0.001935 | 0.002058 |
| return_function_shared_14.test | RUN | 0.231058 | 0.601553 | 0.858880 | 0.002052 | 0.002089 | 0.002276 |
| return_function_static_14.test | RUN | 0.228120 | 0.600089 | 0.845384 | 0.001747 | 0.001937 | 0.002016 |
| quick.test | RUN | 0.240367 | 0.584869 | 0.808509 | 0.002046 | 0.002064 | 0.001921 |
| issue_42.test | COMPILE | 0.186243 | 0.393192 | 0.583557 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.299972 | 0.825877 | 1.198835 | 0.001942 | 0.001942 | 0.001850 |
| contains_test_no_rtti.test | RUN | 0.277548 | 0.933734 | 1.117596 | 0.001682 | 0.001625 | 0.001856 |
| contains2_test_no_rtti.test | RUN | 0.247611 | 0.698930 | 0.883048 | 0.001722 | 0.001974 | 0.001391 |
| contains3_test.test | RUN | 0.218611 | 0.539819 | 0.776529 | 0.002068 | 0.001718 | 0.001996 |
| contains3_test_no_rtti.test | RUN | 0.149759 | 0.432154 | 0.550450 | 0.001520 | 0.001328 | 0.001332 |
| issue_53.test | COMPILE | 0.155640 | 0.294784 | 0.410615 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.016×, 0.997× | 0.993× |
| clang | 1.015× | 1.013×, 1.017× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001116s | 0.001105s | 0.001112s | byte equality observed |
| contains2_test.test | 10 | 0.001099s | 0.001123s | 0.001083s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001098s | 0.001100s | 0.001084s | byte equality observed |
| contains3_test.test | 10 | 0.001098s | 0.001096s | 0.001084s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001099s | 0.001101s | 0.001129s | byte equality observed |
| contains_test.test | 10 | 0.001111s | 0.001142s | 0.001194s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001099s | 0.001166s | 0.001182s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001131s | 0.001219s | 0.001286s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001187s | 0.001251s | 0.001247s | byte equality observed |
| function_arith_portable.test | 10 | 0.001234s | 0.001252s | 0.001225s | byte equality observed |
| function_n_test.test | 10 | 0.001204s | 0.001213s | 0.001203s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001165s | 0.001181s | 0.001150s | byte equality observed |
| function_ref_portable.test | 10 | 0.001205s | 0.001185s | 0.001162s | byte equality observed |
| function_test.test | 10 | 0.001235s | 0.001214s | 0.001228s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001268s | 0.001239s | 0.001307s | byte equality observed |
| lambda_test.test | 10 | 0.001186s | 0.001234s | 0.001238s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001232s | 0.001233s | 0.001228s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001223s | 0.001159s | 0.001251s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001271s | 0.001261s | 0.001294s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001288s | 0.001272s | 0.001351s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001318s | 0.001337s | 0.001299s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001201s | 0.001202s | 0.001185s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001177s | 0.001219s | 0.001193s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001200s | 0.001197s | 0.001204s | byte equality observed |
| nothrow_swap.test | 10 | 0.001223s | 0.001193s | 0.001211s | byte equality observed |
| quick.test | 10 | 0.001214s | 0.001250s | 0.001242s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001216s | 0.001169s | 0.001188s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001151s | 0.001154s | 0.001177s | byte equality observed |
| return_function_shared.test | 10 | 0.001294s | 0.001289s | 0.001304s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001270s | 0.001335s | 0.001330s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001302s | 0.001291s | 0.001316s | byte equality observed |
| return_function_static.test | 10 | 0.001204s | 0.001182s | 0.001197s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001214s | 0.001202s | 0.001227s | byte equality observed |
| return_function_static_14.test | 10 | 0.001206s | 0.001242s | 0.001270s | byte equality observed |
| rvalues_test.test | 10 | 0.001220s | 0.001217s | 0.001260s | byte equality observed |
| stateless_test.test | 10 | 0.001237s | 0.001186s | 0.001249s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001185s | 0.001183s | 0.001204s | byte equality observed |
| std_bind_portable.test | 10 | 0.001133s | 0.001162s | 0.001194s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001176s | 0.001185s | 0.001184s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001160s | 0.001131s | 0.001213s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001306s | 0.001323s | 0.001312s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001199s | 0.001236s | 0.001244s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
