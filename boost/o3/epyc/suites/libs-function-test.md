# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.380136 | 1.905827 | 1.585434 | 0.002470 | 0.002412 | 0.002290 |
| function_test_no_rtti.test | RUN | 0.381902 | 1.912595 | 1.578093 | 0.001725 | 0.001914 | 0.001626 |
| function_n_test.test | RUN | 0.365029 | 1.600849 | 1.367473 | 0.002142 | 0.002250 | 0.001967 |
| allocator_test.test | RUN | 0.286471 | 0.886970 | 0.923651 | 0.002545 | 0.002342 | 0.002472 |
| stateless_test.test | RUN | 0.225480 | 0.493120 | 0.585470 | 0.002342 | 0.002320 | 0.002130 |
| lambda_test.test | RUN | 0.469545 | 1.182179 | 1.302524 | 0.002440 | 0.002136 | 0.002328 |
| function_test_fail1.test | COMPILE_FAIL | 0.165015 | 0.342274 | 0.431763 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.168761 | 0.336288 | 0.398725 | — | — | — |
| function_30.test | COMPILE | 0.174703 | 0.344302 | 0.441131 | — | — | — |
| function_30_repeat.test | COMPILE | 0.174238 | 0.349670 | 0.425272 | — | — | — |
| function_arith_cxx98.test | RUN | 0.241701 | 0.594252 | 0.652279 | 0.002393 | 0.001942 | 0.002258 |
| function_arith_portable.test | RUN | 0.235152 | 0.556691 | 0.624855 | 0.002167 | 0.002138 | 0.002142 |
| sum_avg_cxx98.test | RUN | 0.231667 | 0.497585 | 0.602483 | 0.002528 | 0.002373 | 0.001855 |
| sum_avg_portable.test | RUN | 0.212093 | 0.444433 | 0.514273 | 0.002498 | 0.002262 | 0.002270 |
| mem_fun_cxx98.test | RUN | 0.250001 | 0.685001 | 0.725925 | 0.002457 | 0.001960 | 0.002442 |
| mem_fun_portable.test | RUN | 0.257127 | 0.626448 | 0.730229 | 0.002056 | 0.002368 | 0.002066 |
| std_bind_cxx98.test | RUN | 0.239537 | 0.579809 | 0.618699 | 0.002262 | 0.002225 | 0.001838 |
| std_bind_portable.test | RUN | 0.233209 | 0.520681 | 0.566250 | 0.002204 | 0.002516 | 0.002232 |
| function_ref_cxx98.test | RUN | 0.238208 | 0.499102 | 0.541991 | 0.002502 | 0.002436 | 0.002398 |
| function_ref_portable.test | RUN | 0.217844 | 0.460946 | 0.527146 | 0.002100 | 0.001845 | 0.001987 |
| contains_test.test | RUN | 0.274923 | 0.925152 | 0.828038 | 0.002208 | 0.002097 | 0.001672 |
| contains2_test.test | RUN | 0.247935 | 0.670557 | 0.716526 | 0.002406 | 0.002414 | 0.002193 |
| nothrow_swap.test | RUN | 0.248640 | 0.640042 | 0.664137 | 0.002314 | 0.002083 | 0.002253 |
| rvalues_test.test | RUN | 0.253641 | 0.765391 | 0.725282 | 0.002320 | 0.002520 | 0.001918 |
| function_typeof_test.test | COMPILE | 0.182805 | 0.347281 | 0.380813 | — | — | — |
| result_arg_types_test.test | RUN | 0.262927 | 0.535708 | 0.728711 | 0.001901 | 0.002380 | 0.002189 |
| result_arg_n_types_test.test | RUN | 0.276184 | 0.598730 | 0.822679 | 0.002154 | 0.002266 | 0.001828 |
| test_bad_function_call_shared.test | RUN | 0.225989 | 0.512051 | 0.567526 | 0.002678 | 0.002552 | 0.002498 |
| test_bad_function_call_static.test | RUN | 0.223278 | 0.481847 | 0.613724 | 0.002172 | 0.002315 | 0.002268 |
| mixed_cxxstd_shared.test | RUN | 0.247474 | 0.583631 | 0.597587 | 0.002128 | 0.002482 | 0.001996 |
| mixed_cxxstd_static.test | RUN | 0.232888 | 0.580907 | 0.688384 | 0.002272 | 0.002197 | 0.002022 |
| mixed_cxxstd_shared_0x.test | RUN | 0.241859 | 0.588696 | 0.641688 | 0.002648 | 0.002794 | 0.002308 |
| mixed_cxxstd_static_0x.test | RUN | 0.245712 | 0.577455 | 0.634603 | 0.002538 | 0.002136 | 0.001988 |
| mixed_cxxstd_shared_14.test | RUN | 0.255284 | 0.589018 | 0.661247 | 0.002613 | 0.002050 | 0.002262 |
| mixed_cxxstd_static_14.test | RUN | 0.246761 | 0.568926 | 0.626764 | 0.002406 | 0.002643 | 0.002176 |
| return_function_shared.test | RUN | 0.235877 | 0.589531 | 0.620257 | 0.002260 | 0.002626 | 0.001744 |
| return_function_static.test | RUN | 0.241075 | 0.598029 | 0.647629 | 0.002434 | 0.002116 | 0.002024 |
| return_function_shared_0x.test | RUN | 0.229520 | 0.574478 | 0.606910 | 0.002441 | 0.002248 | 0.001910 |
| return_function_static_0x.test | RUN | 0.245086 | 0.560826 | 0.648937 | 0.002482 | 0.002226 | 0.001865 |
| return_function_shared_14.test | RUN | 0.246448 | 0.548880 | 0.599460 | 0.002572 | 0.002249 | 0.002244 |
| return_function_static_14.test | RUN | 0.237290 | 0.558772 | 0.664747 | 0.002148 | 0.002518 | 0.002322 |
| quick.test | RUN | 0.219396 | 0.548033 | 0.584753 | 0.002380 | 0.002378 | 0.002194 |
| issue_42.test | COMPILE | 0.182070 | 0.350471 | 0.450694 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.310741 | 0.763290 | 0.885000 | 0.002228 | 0.002196 | 0.002008 |
| contains_test_no_rtti.test | RUN | 0.283643 | 0.783785 | 0.890862 | 0.001886 | 0.002322 | 0.001716 |
| contains2_test_no_rtti.test | RUN | 0.252195 | 0.632014 | 0.688297 | 0.002282 | 0.002030 | 0.001661 |
| contains3_test.test | RUN | 0.239211 | 0.492734 | 0.634280 | 0.002216 | 0.002514 | 0.001822 |
| contains3_test_no_rtti.test | RUN | 0.160294 | 0.404922 | 0.417403 | 0.001968 | 0.001650 | 0.001648 |
| issue_53.test | COMPILE | 0.141362 | 0.279606 | 0.308007 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.033×† | 1.069×, 0.998× | 1.007× |
| clang | 1.025× | 1.023×, 1.027× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.001133s | 0.001092s | 0.001086s | byte equality observed |
| contains2_test.test | 10 | 0.001121s | 0.001108s | 0.001119s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.001112s | 0.001098s | 0.001083s | byte equality observed |
| contains3_test.test | 10 | 0.001087s | 0.001123s | 0.001084s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.001096s | 0.001160s | 0.001094s | byte equality observed |
| contains_test.test | 10 | 0.001113s | 0.001191s | 0.001128s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001105s | 0.001179s | 0.001135s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001104s | 0.001168s | 0.001108s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001223s | 0.001186s | 0.001147s | byte equality observed |
| function_arith_portable.test | 10 | 0.001213s | 0.001201s | 0.001143s | byte equality observed |
| function_n_test.test | 10 | 0.001157s | 0.001152s | 0.001146s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001100s | 0.001150s | 0.001157s | byte equality observed |
| function_ref_portable.test | 10 | 0.001104s | 0.001142s | 0.001129s | byte equality observed |
| function_test.test | 10 | 0.001178s | 0.001225s | 0.001171s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001195s | 0.001203s | 0.001221s | byte equality observed |
| lambda_test.test | 10 | 0.001141s | 0.001183s | 0.001175s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001145s | 0.001175s | 0.001168s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001153s | 0.001127s | 0.001171s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001230s | 0.001269s | 0.001264s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001227s | 0.001237s | 0.001268s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001227s | 0.001265s | 0.001290s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001108s | 0.001099s | 0.001157s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001118s | 0.001120s | 0.001162s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001130s | 0.001166s | 0.001152s | byte equality observed |
| nothrow_swap.test | 10 | 0.001111s | 0.001153s | 0.001238s | byte equality observed |
| quick.test | 10 | 0.001113s | 0.001148s | 0.001217s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001101s | 0.001138s | 0.001161s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001108s | 0.001104s | 0.001189s | byte equality observed |
| return_function_shared.test | 10 | 0.001236s | 0.001266s | 0.001278s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001209s | 0.001276s | 0.001275s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001244s | 0.001273s | 0.001278s | byte equality observed |
| return_function_static.test | 10 | 0.001152s | 0.001159s | 0.001151s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001164s | 0.001139s | 0.001161s | byte equality observed |
| return_function_static_14.test | 10 | 0.001138s | 0.001107s | 0.001139s | byte equality observed |
| rvalues_test.test | 10 | 0.001139s | 0.001186s | 0.001169s | byte equality observed |
| stateless_test.test | 10 | 0.001145s | 0.001195s | 0.001156s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001117s | 0.001161s | 0.001206s | byte equality observed |
| std_bind_portable.test | 10 | 0.001114s | 0.001211s | 0.001156s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001091s | 0.001188s | 0.001157s | byte equality observed |
| sum_avg_portable.test | 10 | 0.001103s | 0.001153s | 0.001191s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001254s | 0.001284s | 0.001265s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001153s | 0.001210s | 0.001184s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
