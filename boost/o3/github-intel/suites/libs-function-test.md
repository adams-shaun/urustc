# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.240889 | 1.350558 | 1.135030 | 0.001264 | 0.001423 | 0.001221 |
| function_test_no_rtti.test | RUN | 0.239230 | 1.340743 | 1.140328 | 0.001115 | 0.001322 | 0.001242 |
| function_n_test.test | RUN | 0.228705 | 1.109697 | 0.957305 | 0.001286 | 0.001255 | 0.001314 |
| allocator_test.test | RUN | 0.180912 | 0.608163 | 0.627179 | 0.001558 | 0.001235 | 0.001413 |
| stateless_test.test | RUN | 0.137749 | 0.328791 | 0.404129 | 0.001377 | 0.001237 | 0.001168 |
| lambda_test.test | RUN | 0.297199 | 0.795721 | 0.869466 | 0.001467 | 0.001248 | 0.001314 |
| function_test_fail1.test | COMPILE_FAIL | 0.100111 | 0.219408 | 0.262570 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.103144 | 0.220007 | 0.268573 | — | — | — |
| function_30.test | COMPILE | 0.107319 | 0.224958 | 0.279704 | — | — | — |
| function_30_repeat.test | COMPILE | 0.107650 | 0.227259 | 0.280493 | — | — | — |
| function_arith_cxx98.test | RUN | 0.139035 | 0.389016 | 0.444306 | 0.001352 | 0.001042 | 0.001229 |
| function_arith_portable.test | RUN | 0.135477 | 0.367029 | 0.409878 | 0.001335 | 0.001375 | 0.001229 |
| sum_avg_cxx98.test | RUN | 0.129090 | 0.321982 | 0.386723 | 0.001161 | 0.001087 | 0.001502 |
| sum_avg_portable.test | RUN | 0.131635 | 0.295774 | 0.390356 | 0.001504 | 0.001146 | 0.001246 |
| mem_fun_cxx98.test | RUN | 0.159642 | 0.431619 | 0.490849 | 0.001343 | 0.001213 | 0.001275 |
| mem_fun_portable.test | RUN | 0.154296 | 0.402905 | 0.461875 | 0.001195 | 0.001165 | 0.001178 |
| std_bind_cxx98.test | RUN | 0.143774 | 0.376073 | 0.432686 | 0.001333 | 0.001146 | 0.001417 |
| std_bind_portable.test | RUN | 0.146085 | 0.239418 | 0.403325 | 0.001230 | 0.001100 | 0.001244 |
| function_ref_cxx98.test | RUN | 0.136233 | 0.316393 | 0.391362 | 0.001242 | 0.001178 | 0.001122 |
| function_ref_portable.test | RUN | 0.133270 | 0.281742 | 0.372318 | 0.001351 | 0.001180 | 0.001135 |
| contains_test.test | RUN | 0.171936 | 0.603257 | 0.607408 | 0.001319 | 0.001260 | 0.001120 |
| contains2_test.test | RUN | 0.153902 | 0.421863 | 0.471125 | 0.001173 | 0.001196 | 0.001288 |
| nothrow_swap.test | RUN | 0.151853 | 0.444068 | 0.448000 | 0.001368 | 0.001492 | 0.001197 |
| rvalues_test.test | RUN | 0.168014 | 0.550429 | 0.516864 | 0.001134 | 0.001115 | 0.001315 |
| function_typeof_test.test | COMPILE | 0.107346 | 0.244911 | 0.278889 | — | — | — |
| result_arg_types_test.test | RUN | 0.157759 | 0.387980 | 0.478902 | 0.001248 | 0.001258 | 0.001166 |
| result_arg_n_types_test.test | RUN | 0.170111 | 0.412456 | 0.554239 | 0.001249 | 0.001288 | 0.001297 |
| test_bad_function_call_shared.test | RUN | 0.141186 | 0.326880 | 0.391133 | 0.001504 | 0.001113 | 0.001538 |
| test_bad_function_call_static.test | RUN | 0.132116 | 0.323299 | 0.386306 | 0.001277 | 0.001218 | 0.001244 |
| mixed_cxxstd_shared.test | RUN | 0.147695 | 0.386603 | 0.445976 | 0.001454 | 0.001229 | 0.001452 |
| mixed_cxxstd_static.test | RUN | 0.147378 | 0.385863 | 0.448497 | 0.001122 | 0.001201 | 0.001280 |
| mixed_cxxstd_shared_0x.test | RUN | 0.145183 | 0.390491 | 0.430554 | 0.001290 | 0.001322 | 0.001487 |
| mixed_cxxstd_static_0x.test | RUN | 0.142587 | 0.372809 | 0.435203 | 0.001400 | 0.001350 | 0.001419 |
| mixed_cxxstd_shared_14.test | RUN | 0.143879 | 0.379680 | 0.442999 | 0.001467 | 0.001402 | 0.001481 |
| mixed_cxxstd_static_14.test | RUN | 0.139564 | 0.395149 | 0.447967 | 0.001250 | 0.001228 | 0.001201 |
| return_function_shared.test | RUN | 0.140433 | 0.400042 | 0.434552 | 0.001560 | 0.001304 | 0.001259 |
| return_function_static.test | RUN | 0.145270 | 0.391993 | 0.430117 | 0.001279 | 0.001215 | 0.001175 |
| return_function_shared_0x.test | RUN | 0.142127 | 0.395130 | 0.415829 | 0.001007 | 0.001366 | 0.001476 |
| return_function_static_0x.test | RUN | 0.143273 | 0.386539 | 0.425142 | 0.001328 | 0.001268 | 0.001322 |
| return_function_shared_14.test | RUN | 0.143946 | 0.394613 | 0.431637 | 0.001507 | 0.001232 | 0.001284 |
| return_function_static_14.test | RUN | 0.143985 | 0.390118 | 0.423480 | 0.001237 | 0.001340 | 0.001594 |
| quick.test | RUN | 0.143695 | 0.388067 | 0.434911 | 0.001282 | 0.001191 | 0.001238 |
| issue_42.test | COMPILE | 0.110449 | 0.252000 | 0.293499 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.184098 | 0.547167 | 0.640056 | 0.001006 | 0.001232 | 0.001289 |
| contains_test_no_rtti.test | RUN | 0.171298 | 0.630044 | 0.613650 | 0.001361 | 0.000956 | 0.000848 |
| contains2_test_no_rtti.test | RUN | 0.152099 | 0.465281 | 0.483819 | 0.001080 | 0.001418 | 0.001213 |
| contains3_test.test | RUN | 0.139095 | 0.359636 | 0.419839 | 0.001174 | 0.001234 | 0.001464 |
| contains3_test_no_rtti.test | RUN | 0.095473 | 0.307442 | 0.311258 | 0.001022 | 0.000950 | 0.000965 |
| issue_53.test | COMPILE | 0.086255 | 0.210245 | 0.208978 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.990×, 0.987× | 0.981× |
| clang | 1.000×† | 1.028×, 0.973× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000824s | 0.000778s | 0.000803s | byte equality observed |
| contains2_test.test | 10 | 0.000839s | 0.000801s | 0.000831s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000830s | 0.000811s | 0.000819s | byte equality observed |
| contains3_test.test | 10 | 0.000829s | 0.000786s | 0.000818s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000814s | 0.000763s | 0.000803s | byte equality observed |
| contains_test.test | 10 | 0.000820s | 0.000788s | 0.000780s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000820s | 0.000813s | 0.000802s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000810s | 0.000784s | 0.000798s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000842s | 0.000794s | 0.000813s | byte equality observed |
| function_arith_portable.test | 10 | 0.000830s | 0.000808s | 0.000822s | byte equality observed |
| function_n_test.test | 10 | 0.000810s | 0.000810s | 0.000829s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000791s | 0.000761s | 0.000786s | byte equality observed |
| function_ref_portable.test | 10 | 0.000801s | 0.000803s | 0.000785s | byte equality observed |
| function_test.test | 10 | 0.000851s | 0.000825s | 0.000848s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000855s | 0.000854s | 0.000854s | byte equality observed |
| lambda_test.test | 10 | 0.000824s | 0.000814s | 0.000820s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000815s | 0.000786s | 0.000794s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000822s | 0.000795s | 0.000801s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000859s | 0.000881s | 0.000855s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000855s | 0.000865s | 0.000880s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000858s | 0.000855s | 0.000866s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000811s | 0.000807s | 0.000815s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000823s | 0.000804s | 0.000813s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000828s | 0.000804s | 0.000796s | byte equality observed |
| nothrow_swap.test | 10 | 0.000817s | 0.000809s | 0.000819s | byte equality observed |
| quick.test | 10 | 0.000808s | 0.000810s | 0.000816s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000809s | 0.000797s | 0.000810s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000788s | 0.000830s | 0.000821s | byte equality observed |
| return_function_shared.test | 10 | 0.000873s | 0.000886s | 0.000860s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000870s | 0.000885s | 0.000880s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000869s | 0.000882s | 0.000887s | byte equality observed |
| return_function_static.test | 10 | 0.000824s | 0.000801s | 0.000831s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000816s | 0.000812s | 0.000807s | byte equality observed |
| return_function_static_14.test | 10 | 0.000812s | 0.000806s | 0.000801s | byte equality observed |
| rvalues_test.test | 10 | 0.000812s | 0.000814s | 0.000807s | byte equality observed |
| stateless_test.test | 10 | 0.000815s | 0.000817s | 0.000827s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000809s | 0.000805s | 0.000797s | byte equality observed |
| std_bind_portable.test | 10 | 0.000818s | 0.000809s | 0.000766s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000802s | 0.000797s | 0.000810s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000774s | 0.000813s | 0.000808s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000884s | 0.000895s | 0.000902s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000833s | 0.000827s | 0.000843s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
