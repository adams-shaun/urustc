# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.235409 | 1.377874 | 1.124055 | 0.001186 | 0.001354 | 0.001095 |
| function_test_no_rtti.test | RUN | 0.234088 | 1.354908 | 1.134793 | 0.001093 | 0.001406 | 0.001064 |
| function_n_test.test | RUN | 0.223273 | 1.118087 | 0.940624 | 0.001228 | 0.001448 | 0.001094 |
| allocator_test.test | RUN | 0.176406 | 0.624383 | 0.621405 | 0.001410 | 0.001262 | 0.001065 |
| stateless_test.test | RUN | 0.132468 | 0.326207 | 0.387919 | 0.001232 | 0.001135 | 0.000971 |
| lambda_test.test | RUN | 0.277739 | 0.810750 | 0.839320 | 0.001235 | 0.001119 | 0.001128 |
| function_test_fail1.test | COMPILE_FAIL | 0.096851 | 0.217854 | 0.258077 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.101650 | 0.218850 | 0.263724 | — | — | — |
| function_30.test | COMPILE | 0.104276 | 0.233340 | 0.267966 | — | — | — |
| function_30_repeat.test | COMPILE | 0.102977 | 0.231511 | 0.277210 | — | — | — |
| function_arith_cxx98.test | RUN | 0.134525 | 0.400546 | 0.419232 | 0.001470 | 0.000999 | 0.001055 |
| function_arith_portable.test | RUN | 0.137758 | 0.368726 | 0.395083 | 0.001286 | 0.001221 | 0.001050 |
| sum_avg_cxx98.test | RUN | 0.129828 | 0.326526 | 0.372131 | 0.001079 | 0.001184 | 0.001045 |
| sum_avg_portable.test | RUN | 0.131965 | 0.295120 | 0.360362 | 0.001205 | 0.001363 | 0.001036 |
| mem_fun_cxx98.test | RUN | 0.147429 | 0.467953 | 0.478102 | 0.001322 | 0.001201 | 0.001036 |
| mem_fun_portable.test | RUN | 0.148211 | 0.429647 | 0.441200 | 0.001089 | 0.001341 | 0.001068 |
| std_bind_cxx98.test | RUN | 0.137355 | 0.382086 | 0.417732 | 0.001238 | 0.001177 | 0.001016 |
| std_bind_portable.test | RUN | 0.133321 | 0.364236 | 0.378285 | 0.001278 | 0.001508 | 0.000983 |
| function_ref_cxx98.test | RUN | 0.126842 | 0.326634 | 0.360524 | 0.001409 | 0.001134 | 0.001013 |
| function_ref_portable.test | RUN | 0.129591 | 0.296643 | 0.355469 | 0.001285 | 0.001183 | 0.000968 |
| contains_test.test | RUN | 0.164169 | 0.631496 | 0.586036 | 0.001256 | 0.001308 | 0.001017 |
| contains2_test.test | RUN | 0.137791 | 0.449886 | 0.450025 | 0.001356 | 0.001244 | 0.001113 |
| nothrow_swap.test | RUN | 0.142217 | 0.428175 | 0.434214 | 0.001322 | 0.001375 | 0.000992 |
| rvalues_test.test | RUN | 0.156692 | 0.516867 | 0.508813 | 0.001192 | 0.001218 | 0.001023 |
| function_typeof_test.test | COMPILE | 0.102135 | 0.223813 | 0.249738 | — | — | — |
| result_arg_types_test.test | RUN | 0.146878 | 0.353667 | 0.453557 | 0.001508 | 0.001338 | 0.001063 |
| result_arg_n_types_test.test | RUN | 0.158919 | 0.394452 | 0.544611 | 0.001170 | 0.001413 | 0.000991 |
| test_bad_function_call_shared.test | RUN | 0.133755 | 0.320833 | 0.387006 | 0.001311 | 0.001322 | 0.001182 |
| test_bad_function_call_static.test | RUN | 0.129684 | 0.319914 | 0.372613 | 0.001322 | 0.001214 | 0.001057 |
| mixed_cxxstd_shared.test | RUN | 0.141173 | 0.383170 | 0.422927 | 0.001501 | 0.001578 | 0.001187 |
| mixed_cxxstd_static.test | RUN | 0.139407 | 0.383649 | 0.432225 | 0.001256 | 0.001298 | 0.001117 |
| mixed_cxxstd_shared_0x.test | RUN | 0.140042 | 0.383521 | 0.420776 | 0.001443 | 0.001432 | 0.001115 |
| mixed_cxxstd_static_0x.test | RUN | 0.141854 | 0.383987 | 0.430382 | 0.001343 | 0.001445 | 0.001106 |
| mixed_cxxstd_shared_14.test | RUN | 0.139604 | 0.389852 | 0.419005 | 0.001262 | 0.001292 | 0.001122 |
| mixed_cxxstd_static_14.test | RUN | 0.136738 | 0.383404 | 0.426537 | 0.001205 | 0.001248 | 0.001038 |
| return_function_shared.test | RUN | 0.137386 | 0.386144 | 0.424045 | 0.001331 | 0.001461 | 0.001048 |
| return_function_static.test | RUN | 0.137513 | 0.388544 | 0.421152 | 0.001322 | 0.001190 | 0.000994 |
| return_function_shared_0x.test | RUN | 0.142781 | 0.391631 | 0.420280 | 0.001319 | 0.001311 | 0.001149 |
| return_function_static_0x.test | RUN | 0.136468 | 0.386429 | 0.421443 | 0.001300 | 0.001278 | 0.001060 |
| return_function_shared_14.test | RUN | 0.136342 | 0.388124 | 0.418154 | 0.001258 | 0.001321 | 0.001217 |
| return_function_static_14.test | RUN | 0.137206 | 0.387276 | 0.425163 | 0.001302 | 0.001182 | 0.001029 |
| quick.test | RUN | 0.140614 | 0.387594 | 0.410676 | 0.001213 | 0.001143 | 0.000958 |
| issue_42.test | COMPILE | 0.106383 | 0.250506 | 0.278478 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.178959 | 0.532155 | 0.617057 | 0.001139 | 0.001282 | 0.001093 |
| contains_test_no_rtti.test | RUN | 0.162970 | 0.617211 | 0.593795 | 0.001100 | 0.001170 | 0.000766 |
| contains2_test_no_rtti.test | RUN | 0.146313 | 0.448577 | 0.460885 | 0.001185 | 0.001377 | 0.001011 |
| contains3_test.test | RUN | 0.139755 | 0.347842 | 0.405169 | 0.001143 | 0.001168 | 0.001044 |
| contains3_test_no_rtti.test | RUN | 0.096413 | 0.288136 | 0.301599 | 0.000846 | 0.000935 | 0.000780 |
| issue_53.test | COMPILE | 0.081893 | 0.203374 | 0.227925 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.984×, 0.982× | 1.003× |
| clang | 0.985× | 0.977×, 0.992× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000743s | 0.000721s | 0.000754s | byte equality observed |
| contains2_test.test | 10 | 0.000735s | 0.000733s | 0.000734s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000742s | 0.000723s | 0.000729s | byte equality observed |
| contains3_test.test | 10 | 0.000737s | 0.000735s | 0.000725s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000733s | 0.000733s | 0.000722s | byte equality observed |
| contains_test.test | 10 | 0.000735s | 0.000741s | 0.000731s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000742s | 0.000736s | 0.000723s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000723s | 0.000738s | 0.000723s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000740s | 0.000745s | 0.000738s | byte equality observed |
| function_arith_portable.test | 10 | 0.000737s | 0.000740s | 0.000737s | byte equality observed |
| function_n_test.test | 10 | 0.000749s | 0.000734s | 0.000722s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000718s | 0.000710s | 0.000705s | byte equality observed |
| function_ref_portable.test | 10 | 0.000720s | 0.000708s | 0.000723s | byte equality observed |
| function_test.test | 10 | 0.000780s | 0.000758s | 0.000770s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000782s | 0.000762s | 0.000751s | byte equality observed |
| lambda_test.test | 10 | 0.000737s | 0.000738s | 0.000733s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000750s | 0.000739s | 0.000738s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000786s | 0.000725s | 0.000718s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000879s | 0.000839s | 0.000776s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000864s | 0.000878s | 0.000769s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000874s | 0.000858s | 0.000772s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000805s | 0.000799s | 0.000750s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000820s | 0.000801s | 0.000774s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000802s | 0.000788s | 0.000809s | byte equality observed |
| nothrow_swap.test | 10 | 0.000797s | 0.000824s | 0.000816s | byte equality observed |
| quick.test | 10 | 0.000807s | 0.000792s | 0.000788s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000801s | 0.000794s | 0.000814s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000801s | 0.000810s | 0.000802s | byte equality observed |
| return_function_shared.test | 10 | 0.000858s | 0.000852s | 0.000834s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000883s | 0.000883s | 0.000848s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000856s | 0.000862s | 0.000866s | byte equality observed |
| return_function_static.test | 10 | 0.000809s | 0.000816s | 0.000791s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000806s | 0.000820s | 0.000829s | byte equality observed |
| return_function_static_14.test | 10 | 0.000815s | 0.000812s | 0.000854s | byte equality observed |
| rvalues_test.test | 10 | 0.000818s | 0.000801s | 0.000832s | byte equality observed |
| stateless_test.test | 10 | 0.000814s | 0.000770s | 0.000802s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000813s | 0.000773s | 0.000756s | byte equality observed |
| std_bind_portable.test | 10 | 0.000798s | 0.000778s | 0.000784s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000797s | 0.000795s | 0.000808s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000770s | 0.000780s | 0.000765s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000873s | 0.000858s | 0.000860s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000842s | 0.000824s | 0.000831s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
