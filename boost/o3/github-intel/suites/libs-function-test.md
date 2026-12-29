# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.233337 | 1.374939 | 1.086224 | 0.001159 | 0.001262 | 0.001324 |
| function_test_no_rtti.test | RUN | 0.228441 | 1.346679 | 1.081762 | 0.001169 | 0.001309 | 0.001103 |
| function_n_test.test | RUN | 0.215313 | 1.112952 | 0.918678 | 0.001361 | 0.001332 | 0.001234 |
| allocator_test.test | RUN | 0.172760 | 0.632595 | 0.598687 | 0.001482 | 0.001415 | 0.001157 |
| stateless_test.test | RUN | 0.127341 | 0.324433 | 0.383204 | 0.001230 | 0.001053 | 0.001140 |
| lambda_test.test | RUN | 0.276095 | 0.808888 | 0.831009 | 0.001255 | 0.001121 | 0.001227 |
| function_test_fail1.test | COMPILE_FAIL | 0.094181 | 0.221195 | 0.256299 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.098340 | 0.222393 | 0.263288 | — | — | — |
| function_30.test | COMPILE | 0.099963 | 0.228806 | 0.270459 | — | — | — |
| function_30_repeat.test | COMPILE | 0.100629 | 0.233114 | 0.270890 | — | — | — |
| function_arith_cxx98.test | RUN | 0.137927 | 0.403256 | 0.418959 | 0.001485 | 0.001127 | 0.001044 |
| function_arith_portable.test | RUN | 0.133322 | 0.375129 | 0.393589 | 0.001202 | 0.001344 | 0.001193 |
| sum_avg_cxx98.test | RUN | 0.132004 | 0.323641 | 0.381850 | 0.001226 | 0.001151 | 0.001214 |
| sum_avg_portable.test | RUN | 0.129824 | 0.299865 | 0.367139 | 0.001281 | 0.001177 | 0.001171 |
| mem_fun_cxx98.test | RUN | 0.146385 | 0.464260 | 0.469354 | 0.001300 | 0.001130 | 0.001134 |
| mem_fun_portable.test | RUN | 0.145583 | 0.423196 | 0.447321 | 0.001310 | 0.001279 | 0.001150 |
| std_bind_cxx98.test | RUN | 0.134595 | 0.385856 | 0.411397 | 0.001190 | 0.001467 | 0.001144 |
| std_bind_portable.test | RUN | 0.141864 | 0.345817 | 0.378181 | 0.001288 | 0.001361 | 0.001159 |
| function_ref_cxx98.test | RUN | 0.129984 | 0.322329 | 0.367361 | 0.001091 | 0.001424 | 0.001159 |
| function_ref_portable.test | RUN | 0.124213 | 0.293639 | 0.356681 | 0.001189 | 0.001212 | 0.001092 |
| contains_test.test | RUN | 0.158407 | 0.625327 | 0.583273 | 0.001169 | 0.001404 | 0.001196 |
| contains2_test.test | RUN | 0.146572 | 0.447621 | 0.458047 | 0.001322 | 0.001235 | 0.001134 |
| nothrow_swap.test | RUN | 0.144887 | 0.424471 | 0.446303 | 0.001318 | 0.001264 | 0.001135 |
| rvalues_test.test | RUN | 0.158060 | 0.520451 | 0.499289 | 0.001234 | 0.001319 | 0.001111 |
| function_typeof_test.test | COMPILE | 0.101820 | 0.232650 | 0.266514 | — | — | — |
| result_arg_types_test.test | RUN | 0.148217 | 0.373579 | 0.446488 | 0.001250 | 0.001272 | 0.001080 |
| result_arg_n_types_test.test | RUN | 0.156459 | 0.429656 | 0.536804 | 0.001172 | 0.001481 | 0.001194 |
| test_bad_function_call_shared.test | RUN | 0.138846 | 0.352055 | 0.385505 | 0.001387 | 0.001487 | 0.001292 |
| test_bad_function_call_static.test | RUN | 0.132628 | 0.343874 | 0.379531 | 0.001164 | 0.001214 | 0.001298 |
| mixed_cxxstd_shared.test | RUN | 0.141416 | 0.394859 | 0.429392 | 0.001483 | 0.001381 | 0.001385 |
| mixed_cxxstd_static.test | RUN | 0.135360 | 0.394073 | 0.437045 | 0.001211 | 0.001320 | 0.001037 |
| mixed_cxxstd_shared_0x.test | RUN | 0.133539 | 0.396970 | 0.435470 | 0.001450 | 0.001328 | 0.001410 |
| mixed_cxxstd_static_0x.test | RUN | 0.137922 | 0.387549 | 0.417835 | 0.001465 | 0.001196 | 0.001235 |
| mixed_cxxstd_shared_14.test | RUN | 0.137851 | 0.380981 | 0.425389 | 0.001252 | 0.001261 | 0.001289 |
| mixed_cxxstd_static_14.test | RUN | 0.141831 | 0.379675 | 0.425839 | 0.001238 | 0.001248 | 0.001288 |
| return_function_shared.test | RUN | 0.132484 | 0.378922 | 0.417778 | 0.001195 | 0.001342 | 0.001235 |
| return_function_static.test | RUN | 0.134748 | 0.383879 | 0.418374 | 0.001302 | 0.001319 | 0.001094 |
| return_function_shared_0x.test | RUN | 0.135610 | 0.386992 | 0.426080 | 0.000937 | 0.001324 | 0.001304 |
| return_function_static_0x.test | RUN | 0.135773 | 0.379099 | 0.416353 | 0.001240 | 0.001261 | 0.001175 |
| return_function_shared_14.test | RUN | 0.133991 | 0.391245 | 0.410575 | 0.001237 | 0.001318 | 0.001239 |
| return_function_static_14.test | RUN | 0.138858 | 0.387348 | 0.427038 | 0.001286 | 0.001360 | 0.001095 |
| quick.test | RUN | 0.142364 | 0.392096 | 0.421810 | 0.001340 | 0.001338 | 0.001104 |
| issue_42.test | COMPILE | 0.104733 | 0.246325 | 0.279006 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.203819 | 0.531101 | 0.602302 | 0.001021 | 0.001151 | 0.001005 |
| contains_test_no_rtti.test | RUN | 0.178494 | 0.611227 | 0.582202 | 0.001204 | 0.000894 | 0.001096 |
| contains2_test_no_rtti.test | RUN | 0.158424 | 0.447808 | 0.455440 | 0.001216 | 0.001252 | 0.000817 |
| contains3_test.test | RUN | 0.153062 | 0.350056 | 0.398448 | 0.000974 | 0.001472 | 0.001132 |
| contains3_test_no_rtti.test | RUN | 0.116246 | 0.295594 | 0.283254 | 0.000956 | 0.000967 | 0.000925 |
| issue_53.test | COMPILE | 0.102098 | 0.199992 | 0.193955 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.015× | 0.997×, 1.033× | 1.003× |
| clang | 1.006× | 1.011×, 1.000× | 1.026× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000814s | 0.000840s | 0.000810s | byte equality observed |
| contains2_test.test | 10 | 0.000842s | 0.000847s | 0.000847s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000835s | 0.000857s | 0.000803s | byte equality observed |
| contains3_test.test | 10 | 0.000821s | 0.000851s | 0.000843s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000825s | 0.000834s | 0.000817s | byte equality observed |
| contains_test.test | 10 | 0.000838s | 0.000844s | 0.000818s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000820s | 0.000826s | 0.000811s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000822s | 0.000837s | 0.000826s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000836s | 0.000844s | 0.000823s | byte equality observed |
| function_arith_portable.test | 10 | 0.000835s | 0.000843s | 0.000821s | byte equality observed |
| function_n_test.test | 10 | 0.000848s | 0.000861s | 0.000825s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000825s | 0.000827s | 0.000807s | byte equality observed |
| function_ref_portable.test | 10 | 0.000800s | 0.000810s | 0.000799s | byte equality observed |
| function_test.test | 10 | 0.000864s | 0.000888s | 0.000862s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000870s | 0.000893s | 0.000881s | byte equality observed |
| lambda_test.test | 10 | 0.000833s | 0.000835s | 0.000822s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000823s | 0.000821s | 0.000810s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000845s | 0.000840s | 0.000811s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000892s | 0.000914s | 0.000874s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000879s | 0.000953s | 0.000888s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000862s | 0.000901s | 0.000867s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000841s | 0.000844s | 0.000822s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000829s | 0.000865s | 0.000809s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000829s | 0.000828s | 0.000809s | byte equality observed |
| nothrow_swap.test | 10 | 0.000841s | 0.000840s | 0.000824s | byte equality observed |
| quick.test | 10 | 0.000822s | 0.000833s | 0.000823s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000818s | 0.000805s | 0.000861s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000804s | 0.000831s | 0.000830s | byte equality observed |
| return_function_shared.test | 10 | 0.000889s | 0.000902s | 0.000886s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000864s | 0.000886s | 0.000903s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000877s | 0.000884s | 0.000920s | byte equality observed |
| return_function_static.test | 10 | 0.000830s | 0.000820s | 0.000829s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000831s | 0.000853s | 0.000839s | byte equality observed |
| return_function_static_14.test | 10 | 0.000827s | 0.000811s | 0.000827s | byte equality observed |
| rvalues_test.test | 10 | 0.000808s | 0.000857s | 0.000827s | byte equality observed |
| stateless_test.test | 10 | 0.000809s | 0.000833s | 0.000859s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000817s | 0.000827s | 0.000806s | byte equality observed |
| std_bind_portable.test | 10 | 0.000813s | 0.000856s | 0.000817s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000825s | 0.000812s | 0.000821s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000797s | 0.000807s | 0.000809s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000897s | 0.000916s | 0.000910s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000852s | 0.000860s | 0.000864s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
