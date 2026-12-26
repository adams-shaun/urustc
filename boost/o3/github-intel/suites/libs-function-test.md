# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.242822 | 1.373424 | 1.127671 | 0.001290 | 0.001252 | 0.001131 |
| function_test_no_rtti.test | RUN | 0.236644 | 1.346185 | 1.128704 | 0.001213 | 0.001312 | 0.001236 |
| function_n_test.test | RUN | 0.224982 | 1.113912 | 0.953955 | 0.001320 | 0.001402 | 0.001147 |
| allocator_test.test | RUN | 0.178138 | 0.613773 | 0.615769 | 0.001568 | 0.001377 | 0.001216 |
| stateless_test.test | RUN | 0.132771 | 0.326857 | 0.393499 | 0.001416 | 0.001212 | 0.001074 |
| lambda_test.test | RUN | 0.290187 | 0.808115 | 0.850691 | 0.001261 | 0.001404 | 0.001121 |
| function_test_fail1.test | COMPILE_FAIL | 0.099116 | 0.219817 | 0.264240 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.102890 | 0.219218 | 0.262880 | — | — | — |
| function_30.test | COMPILE | 0.105814 | 0.232941 | 0.273795 | — | — | — |
| function_30_repeat.test | COMPILE | 0.102913 | 0.231893 | 0.272156 | — | — | — |
| function_arith_cxx98.test | RUN | 0.140225 | 0.400805 | 0.429110 | 0.001678 | 0.001204 | 0.001207 |
| function_arith_portable.test | RUN | 0.135314 | 0.376770 | 0.398999 | 0.001133 | 0.001180 | 0.001174 |
| sum_avg_cxx98.test | RUN | 0.128979 | 0.317970 | 0.382576 | 0.001282 | 0.001112 | 0.001147 |
| sum_avg_portable.test | RUN | 0.129758 | 0.297555 | 0.364782 | 0.001362 | 0.001411 | 0.001193 |
| mem_fun_cxx98.test | RUN | 0.149028 | 0.465699 | 0.494028 | 0.001600 | 0.001272 | 0.001113 |
| mem_fun_portable.test | RUN | 0.147604 | 0.420168 | 0.463755 | 0.001118 | 0.001348 | 0.001058 |
| std_bind_cxx98.test | RUN | 0.136690 | 0.382139 | 0.412149 | 0.001150 | 0.001443 | 0.001085 |
| std_bind_portable.test | RUN | 0.140221 | 0.360393 | 0.389617 | 0.001445 | 0.001314 | 0.001193 |
| function_ref_cxx98.test | RUN | 0.130867 | 0.327238 | 0.381314 | 0.001251 | 0.001158 | 0.000990 |
| function_ref_portable.test | RUN | 0.130092 | 0.292447 | 0.361876 | 0.001253 | 0.001304 | 0.001073 |
| contains_test.test | RUN | 0.164097 | 0.624851 | 0.589849 | 0.001143 | 0.001299 | 0.001047 |
| contains2_test.test | RUN | 0.149987 | 0.449633 | 0.462250 | 0.001370 | 0.001309 | 0.001143 |
| nothrow_swap.test | RUN | 0.144880 | 0.419358 | 0.460598 | 0.001354 | 0.001282 | 0.001082 |
| rvalues_test.test | RUN | 0.160762 | 0.510986 | 0.527267 | 0.001180 | 0.001314 | 0.001046 |
| function_typeof_test.test | COMPILE | 0.105222 | 0.226856 | 0.270520 | — | — | — |
| result_arg_types_test.test | RUN | 0.148634 | 0.352801 | 0.466427 | 0.001234 | 0.001137 | 0.001106 |
| result_arg_n_types_test.test | RUN | 0.162383 | 0.393614 | 0.539391 | 0.001218 | 0.001284 | 0.001282 |
| test_bad_function_call_shared.test | RUN | 0.134797 | 0.321383 | 0.379078 | 0.001254 | 0.001262 | 0.001408 |
| test_bad_function_call_static.test | RUN | 0.131309 | 0.320001 | 0.376213 | 0.001293 | 0.001200 | 0.001215 |
| mixed_cxxstd_shared.test | RUN | 0.137094 | 0.387235 | 0.428098 | 0.001310 | 0.001060 | 0.001271 |
| mixed_cxxstd_static.test | RUN | 0.141499 | 0.388097 | 0.436099 | 0.001209 | 0.001186 | 0.001174 |
| mixed_cxxstd_shared_0x.test | RUN | 0.141655 | 0.388381 | 0.429954 | 0.001494 | 0.001529 | 0.001304 |
| mixed_cxxstd_static_0x.test | RUN | 0.141865 | 0.381587 | 0.429753 | 0.001405 | 0.001426 | 0.001181 |
| mixed_cxxstd_shared_14.test | RUN | 0.142608 | 0.382549 | 0.425807 | 0.001333 | 0.001252 | 0.001234 |
| mixed_cxxstd_static_14.test | RUN | 0.141702 | 0.390074 | 0.428012 | 0.001424 | 0.001269 | 0.001145 |
| return_function_shared.test | RUN | 0.139254 | 0.390206 | 0.421813 | 0.001393 | 0.001446 | 0.001253 |
| return_function_static.test | RUN | 0.142318 | 0.390372 | 0.422783 | 0.001227 | 0.001136 | 0.001238 |
| return_function_shared_0x.test | RUN | 0.138006 | 0.388067 | 0.429092 | 0.001282 | 0.001512 | 0.001319 |
| return_function_static_0x.test | RUN | 0.138124 | 0.389816 | 0.423182 | 0.001407 | 0.001346 | 0.001300 |
| return_function_shared_14.test | RUN | 0.136465 | 0.387713 | 0.425101 | 0.001255 | 0.001454 | 0.001337 |
| return_function_static_14.test | RUN | 0.137264 | 0.377995 | 0.430372 | 0.001383 | 0.001373 | 0.001207 |
| quick.test | RUN | 0.143405 | 0.387332 | 0.406842 | 0.001368 | 0.001281 | 0.001133 |
| issue_42.test | COMPILE | 0.108513 | 0.246770 | 0.292025 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.183856 | 0.530249 | 0.618411 | 0.001345 | 0.001315 | 0.001326 |
| contains_test_no_rtti.test | RUN | 0.167806 | 0.613289 | 0.599424 | 0.001237 | 0.001371 | 0.001087 |
| contains2_test_no_rtti.test | RUN | 0.148307 | 0.449059 | 0.469156 | 0.001431 | 0.001217 | 0.001127 |
| contains3_test.test | RUN | 0.139054 | 0.345337 | 0.410137 | 0.000938 | 0.001324 | 0.001131 |
| contains3_test_no_rtti.test | RUN | 0.102296 | 0.289531 | 0.288998 | 0.000990 | 0.000915 | 0.000890 |
| issue_53.test | COMPILE | 0.090811 | 0.194366 | 0.201179 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.981×, 1.001× | 1.011× |
| clang | 0.971× | 0.985×, 0.957× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000729s | 0.000724s | 0.000707s | byte equality observed |
| contains2_test.test | 10 | 0.000732s | 0.000735s | 0.000719s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000737s | 0.000735s | 0.000709s | byte equality observed |
| contains3_test.test | 10 | 0.000722s | 0.000721s | 0.000714s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000719s | 0.000718s | 0.000717s | byte equality observed |
| contains_test.test | 10 | 0.000731s | 0.000705s | 0.000713s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000735s | 0.000722s | 0.000714s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000729s | 0.000712s | 0.000719s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000756s | 0.000740s | 0.000726s | byte equality observed |
| function_arith_portable.test | 10 | 0.000742s | 0.000728s | 0.000712s | byte equality observed |
| function_n_test.test | 10 | 0.000749s | 0.000739s | 0.000710s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000708s | 0.000694s | 0.000693s | byte equality observed |
| function_ref_portable.test | 10 | 0.000718s | 0.000683s | 0.000679s | byte equality observed |
| function_test.test | 10 | 0.000780s | 0.000748s | 0.000756s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000777s | 0.000755s | 0.000745s | byte equality observed |
| lambda_test.test | 10 | 0.000778s | 0.000759s | 0.000714s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000788s | 0.000802s | 0.000718s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000808s | 0.000815s | 0.000725s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000846s | 0.000828s | 0.000776s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000860s | 0.000850s | 0.000763s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000850s | 0.000846s | 0.000797s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000801s | 0.000782s | 0.000708s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000797s | 0.000802s | 0.000716s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000806s | 0.000796s | 0.000746s | byte equality observed |
| nothrow_swap.test | 10 | 0.000809s | 0.000826s | 0.000804s | byte equality observed |
| quick.test | 10 | 0.000800s | 0.000788s | 0.000826s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000797s | 0.000758s | 0.000810s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000793s | 0.000797s | 0.000815s | byte equality observed |
| return_function_shared.test | 10 | 0.000835s | 0.000833s | 0.000852s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000838s | 0.000850s | 0.000842s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000846s | 0.000814s | 0.000826s | byte equality observed |
| return_function_static.test | 10 | 0.000771s | 0.000814s | 0.000820s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000780s | 0.000792s | 0.000814s | byte equality observed |
| return_function_static_14.test | 10 | 0.000808s | 0.000795s | 0.000828s | byte equality observed |
| rvalues_test.test | 10 | 0.000802s | 0.000777s | 0.000806s | byte equality observed |
| stateless_test.test | 10 | 0.000795s | 0.000786s | 0.000813s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000762s | 0.000768s | 0.000782s | byte equality observed |
| std_bind_portable.test | 10 | 0.000768s | 0.000766s | 0.000771s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000780s | 0.000775s | 0.000768s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000755s | 0.000755s | 0.000771s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000845s | 0.000829s | 0.000855s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000793s | 0.000802s | 0.000805s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
