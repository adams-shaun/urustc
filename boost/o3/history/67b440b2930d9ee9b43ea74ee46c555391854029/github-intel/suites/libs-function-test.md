# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.250055 | 1.368090 | 1.133999 | 0.001139 | 0.001164 | 0.001235 |
| function_test_no_rtti.test | RUN | 0.242004 | 1.347934 | 1.124399 | 0.001196 | 0.001334 | 0.001229 |
| function_n_test.test | RUN | 0.229074 | 1.117441 | 0.965526 | 0.001199 | 0.001295 | 0.001402 |
| allocator_test.test | RUN | 0.178451 | 0.622276 | 0.642251 | 0.001387 | 0.001413 | 0.001247 |
| stateless_test.test | RUN | 0.130677 | 0.332148 | 0.395292 | 0.001313 | 0.001272 | 0.001245 |
| lambda_test.test | RUN | 0.278288 | 0.821393 | 0.851453 | 0.001145 | 0.001451 | 0.001335 |
| function_test_fail1.test | COMPILE_FAIL | 0.098410 | 0.222821 | 0.267771 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.100795 | 0.224200 | 0.266158 | — | — | — |
| function_30.test | COMPILE | 0.102235 | 0.231887 | 0.280754 | — | — | — |
| function_30_repeat.test | COMPILE | 0.103939 | 0.234422 | 0.279366 | — | — | — |
| function_arith_cxx98.test | RUN | 0.135400 | 0.401314 | 0.426860 | 0.001268 | 0.001225 | 0.001157 |
| function_arith_portable.test | RUN | 0.134884 | 0.378412 | 0.404680 | 0.001264 | 0.001481 | 0.001220 |
| sum_avg_cxx98.test | RUN | 0.132539 | 0.321592 | 0.385462 | 0.001145 | 0.001135 | 0.001225 |
| sum_avg_portable.test | RUN | 0.132006 | 0.294129 | 0.372106 | 0.001180 | 0.001316 | 0.001280 |
| mem_fun_cxx98.test | RUN | 0.149597 | 0.463185 | 0.485355 | 0.001496 | 0.001127 | 0.001242 |
| mem_fun_portable.test | RUN | 0.147087 | 0.424090 | 0.447414 | 0.001184 | 0.001348 | 0.001293 |
| std_bind_cxx98.test | RUN | 0.138989 | 0.389508 | 0.423836 | 0.001119 | 0.001157 | 0.001246 |
| std_bind_portable.test | RUN | 0.135990 | 0.360029 | 0.390351 | 0.001298 | 0.001409 | 0.001321 |
| function_ref_cxx98.test | RUN | 0.128085 | 0.322666 | 0.381664 | 0.001433 | 0.001158 | 0.001259 |
| function_ref_portable.test | RUN | 0.127499 | 0.295308 | 0.365486 | 0.001265 | 0.001275 | 0.001175 |
| contains_test.test | RUN | 0.163955 | 0.629452 | 0.599255 | 0.001296 | 0.001192 | 0.001291 |
| contains2_test.test | RUN | 0.146558 | 0.454689 | 0.462630 | 0.001294 | 0.001274 | 0.001186 |
| nothrow_swap.test | RUN | 0.143162 | 0.427424 | 0.447611 | 0.001385 | 0.001278 | 0.001214 |
| rvalues_test.test | RUN | 0.159014 | 0.517944 | 0.519418 | 0.001346 | 0.001196 | 0.001201 |
| function_typeof_test.test | COMPILE | 0.104598 | 0.231484 | 0.265338 | — | — | — |
| result_arg_types_test.test | RUN | 0.146246 | 0.351180 | 0.455340 | 0.001153 | 0.001294 | 0.001237 |
| result_arg_n_types_test.test | RUN | 0.161035 | 0.392695 | 0.537507 | 0.001232 | 0.001268 | 0.001355 |
| test_bad_function_call_shared.test | RUN | 0.136021 | 0.322811 | 0.388738 | 0.001359 | 0.001482 | 0.001323 |
| test_bad_function_call_static.test | RUN | 0.131041 | 0.323128 | 0.375330 | 0.001282 | 0.001215 | 0.001332 |
| mixed_cxxstd_shared.test | RUN | 0.142255 | 0.393323 | 0.441887 | 0.001467 | 0.001344 | 0.001379 |
| mixed_cxxstd_static.test | RUN | 0.142029 | 0.388987 | 0.442808 | 0.001291 | 0.001231 | 0.001267 |
| mixed_cxxstd_shared_0x.test | RUN | 0.140328 | 0.392785 | 0.434989 | 0.001291 | 0.001565 | 0.001315 |
| mixed_cxxstd_static_0x.test | RUN | 0.141363 | 0.389264 | 0.441456 | 0.001304 | 0.001494 | 0.001241 |
| mixed_cxxstd_shared_14.test | RUN | 0.140308 | 0.390010 | 0.435135 | 0.001337 | 0.001296 | 0.001194 |
| mixed_cxxstd_static_14.test | RUN | 0.140792 | 0.391117 | 0.434058 | 0.001265 | 0.001460 | 0.001237 |
| return_function_shared.test | RUN | 0.133391 | 0.393477 | 0.424742 | 0.001338 | 0.001439 | 0.001454 |
| return_function_static.test | RUN | 0.137485 | 0.393420 | 0.424055 | 0.001405 | 0.001113 | 0.001181 |
| return_function_shared_0x.test | RUN | 0.138854 | 0.398638 | 0.434131 | 0.001246 | 0.001514 | 0.001141 |
| return_function_static_0x.test | RUN | 0.134791 | 0.389634 | 0.429982 | 0.001242 | 0.001247 | 0.001179 |
| return_function_shared_14.test | RUN | 0.138489 | 0.396608 | 0.424825 | 0.001352 | 0.001494 | 0.001197 |
| return_function_static_14.test | RUN | 0.136126 | 0.388236 | 0.425480 | 0.001161 | 0.001446 | 0.001309 |
| quick.test | RUN | 0.138468 | 0.395240 | 0.425469 | 0.001202 | 0.001183 | 0.001339 |
| issue_42.test | COMPILE | 0.101150 | 0.253891 | 0.294542 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.181074 | 0.543980 | 0.622290 | 0.001240 | 0.001371 | 0.001220 |
| contains_test_no_rtti.test | RUN | 0.166809 | 0.622682 | 0.601367 | 0.001178 | 0.000962 | 0.000935 |
| contains2_test_no_rtti.test | RUN | 0.145306 | 0.447291 | 0.473037 | 0.001316 | 0.001556 | 0.001203 |
| contains3_test.test | RUN | 0.132574 | 0.347943 | 0.415269 | 0.001171 | 0.001117 | 0.001170 |
| contains3_test_no_rtti.test | RUN | 0.092307 | 0.302641 | 0.288516 | 0.000970 | 0.000991 | 0.000863 |
| issue_53.test | COMPILE | 0.081925 | 0.217907 | 0.204412 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 1.001×, 0.980× | 1.007× |
| clang | 0.993× | 0.998×, 0.989× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000730s | 0.000733s | 0.000731s | byte equality observed |
| contains2_test.test | 10 | 0.000730s | 0.000724s | 0.000737s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000734s | 0.000713s | 0.000724s | byte equality observed |
| contains3_test.test | 10 | 0.000724s | 0.000728s | 0.000729s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000717s | 0.000722s | 0.000714s | byte equality observed |
| contains_test.test | 10 | 0.000728s | 0.000725s | 0.000724s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000723s | 0.000715s | 0.000725s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000727s | 0.000707s | 0.000719s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000728s | 0.000731s | 0.000728s | byte equality observed |
| function_arith_portable.test | 10 | 0.000744s | 0.000731s | 0.000729s | byte equality observed |
| function_n_test.test | 10 | 0.000738s | 0.000721s | 0.000734s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000709s | 0.000714s | 0.000718s | byte equality observed |
| function_ref_portable.test | 10 | 0.000711s | 0.000699s | 0.000730s | byte equality observed |
| function_test.test | 10 | 0.000768s | 0.000757s | 0.000763s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000784s | 0.000756s | 0.000760s | byte equality observed |
| lambda_test.test | 10 | 0.000773s | 0.000717s | 0.000719s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000788s | 0.000769s | 0.000729s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000801s | 0.000771s | 0.000717s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000836s | 0.000821s | 0.000775s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000842s | 0.000827s | 0.000766s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000829s | 0.000819s | 0.000781s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000794s | 0.000771s | 0.000796s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000781s | 0.000778s | 0.000789s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000786s | 0.000778s | 0.000809s | byte equality observed |
| nothrow_swap.test | 10 | 0.000786s | 0.000812s | 0.000801s | byte equality observed |
| quick.test | 10 | 0.000780s | 0.000832s | 0.000793s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000783s | 0.000795s | 0.000790s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000788s | 0.000780s | 0.000791s | byte equality observed |
| return_function_shared.test | 10 | 0.000853s | 0.000861s | 0.000820s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000872s | 0.000830s | 0.000848s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000844s | 0.000824s | 0.000840s | byte equality observed |
| return_function_static.test | 10 | 0.000797s | 0.000788s | 0.000811s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000796s | 0.000811s | 0.000781s | byte equality observed |
| return_function_static_14.test | 10 | 0.000781s | 0.000805s | 0.000806s | byte equality observed |
| rvalues_test.test | 10 | 0.000786s | 0.000811s | 0.000817s | byte equality observed |
| stateless_test.test | 10 | 0.000778s | 0.000774s | 0.000775s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000782s | 0.000767s | 0.000769s | byte equality observed |
| std_bind_portable.test | 10 | 0.000759s | 0.000764s | 0.000770s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000759s | 0.000789s | 0.000765s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000742s | 0.000753s | 0.000746s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000839s | 0.000832s | 0.000856s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000801s | 0.000781s | 0.000836s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
