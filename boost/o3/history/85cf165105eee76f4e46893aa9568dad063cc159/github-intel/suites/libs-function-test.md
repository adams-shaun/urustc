# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.234398 | 1.320285 | 1.151010 | 0.001142 | 0.001153 | 0.001148 |
| function_test_no_rtti.test | RUN | 0.213280 | 1.306065 | 1.152554 | 0.001134 | 0.001219 | 0.001330 |
| function_n_test.test | RUN | 0.211639 | 1.093764 | 0.961783 | 0.001255 | 0.001293 | 0.001479 |
| allocator_test.test | RUN | 0.173468 | 0.603859 | 0.629324 | 0.001164 | 0.001330 | 0.001371 |
| stateless_test.test | RUN | 0.127582 | 0.319859 | 0.403299 | 0.001058 | 0.001112 | 0.001226 |
| lambda_test.test | RUN | 0.271606 | 0.792989 | 0.863391 | 0.001321 | 0.001276 | 0.001284 |
| function_test_fail1.test | COMPILE_FAIL | 0.092936 | 0.212939 | 0.267990 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.095885 | 0.213706 | 0.271444 | — | — | — |
| function_30.test | COMPILE | 0.096363 | 0.223113 | 0.278895 | — | — | — |
| function_30_repeat.test | COMPILE | 0.099015 | 0.229377 | 0.280014 | — | — | — |
| function_arith_cxx98.test | RUN | 0.127329 | 0.391352 | 0.423789 | 0.001367 | 0.001300 | 0.001141 |
| function_arith_portable.test | RUN | 0.125396 | 0.368618 | 0.413327 | 0.001262 | 0.001302 | 0.001250 |
| sum_avg_cxx98.test | RUN | 0.121413 | 0.315447 | 0.385168 | 0.001117 | 0.001172 | 0.001304 |
| sum_avg_portable.test | RUN | 0.124035 | 0.292195 | 0.375522 | 0.001218 | 0.001226 | 0.001107 |
| mem_fun_cxx98.test | RUN | 0.147298 | 0.467280 | 0.482887 | 0.001214 | 0.001268 | 0.001152 |
| mem_fun_portable.test | RUN | 0.139054 | 0.412600 | 0.451906 | 0.001117 | 0.001294 | 0.001212 |
| std_bind_cxx98.test | RUN | 0.131536 | 0.374793 | 0.420175 | 0.001063 | 0.001216 | 0.001187 |
| std_bind_portable.test | RUN | 0.132827 | 0.352403 | 0.391883 | 0.001197 | 0.001076 | 0.001186 |
| function_ref_cxx98.test | RUN | 0.125494 | 0.316659 | 0.372859 | 0.001108 | 0.001187 | 0.001287 |
| function_ref_portable.test | RUN | 0.122366 | 0.288730 | 0.372920 | 0.001207 | 0.001102 | 0.001282 |
| contains_test.test | RUN | 0.156969 | 0.612365 | 0.604147 | 0.001203 | 0.001217 | 0.001170 |
| contains2_test.test | RUN | 0.142145 | 0.436955 | 0.459745 | 0.001188 | 0.001215 | 0.001347 |
| nothrow_swap.test | RUN | 0.136435 | 0.413106 | 0.449041 | 0.001158 | 0.001220 | 0.001245 |
| rvalues_test.test | RUN | 0.153205 | 0.505953 | 0.528954 | 0.001200 | 0.001298 | 0.001261 |
| function_typeof_test.test | COMPILE | 0.099206 | 0.207191 | 0.273237 | — | — | — |
| result_arg_types_test.test | RUN | 0.142290 | 0.340539 | 0.463523 | 0.001199 | 0.001223 | 0.001193 |
| result_arg_n_types_test.test | RUN | 0.155658 | 0.384277 | 0.543037 | 0.001282 | 0.001310 | 0.001426 |
| test_bad_function_call_shared.test | RUN | 0.126381 | 0.317268 | 0.393635 | 0.001258 | 0.001396 | 0.001360 |
| test_bad_function_call_static.test | RUN | 0.125581 | 0.316348 | 0.397077 | 0.001193 | 0.001388 | 0.001222 |
| mixed_cxxstd_shared.test | RUN | 0.135906 | 0.389888 | 0.430451 | 0.000983 | 0.001403 | 0.001279 |
| mixed_cxxstd_static.test | RUN | 0.136468 | 0.378938 | 0.441439 | 0.001301 | 0.001276 | 0.001204 |
| mixed_cxxstd_shared_0x.test | RUN | 0.135987 | 0.377012 | 0.433115 | 0.001257 | 0.001336 | 0.001360 |
| mixed_cxxstd_static_0x.test | RUN | 0.136350 | 0.375143 | 0.438201 | 0.001170 | 0.001448 | 0.001098 |
| mixed_cxxstd_shared_14.test | RUN | 0.137012 | 0.401053 | 0.438052 | 0.001431 | 0.001573 | 0.001268 |
| mixed_cxxstd_static_14.test | RUN | 0.135386 | 0.381509 | 0.441418 | 0.001201 | 0.001226 | 0.001244 |
| return_function_shared.test | RUN | 0.134125 | 0.379335 | 0.422965 | 0.001396 | 0.001415 | 0.001420 |
| return_function_static.test | RUN | 0.136085 | 0.384771 | 0.438684 | 0.001191 | 0.001472 | 0.001317 |
| return_function_shared_0x.test | RUN | 0.134467 | 0.383464 | 0.436914 | 0.001474 | 0.001344 | 0.001473 |
| return_function_static_0x.test | RUN | 0.139869 | 0.379136 | 0.437006 | 0.001383 | 0.001227 | 0.001167 |
| return_function_shared_14.test | RUN | 0.129856 | 0.381031 | 0.422590 | 0.001402 | 0.001286 | 0.001196 |
| return_function_static_14.test | RUN | 0.133844 | 0.383713 | 0.435830 | 0.001016 | 0.001305 | 0.001430 |
| quick.test | RUN | 0.137716 | 0.380954 | 0.410097 | 0.001188 | 0.001172 | 0.001217 |
| issue_42.test | COMPILE | 0.103119 | 0.241752 | 0.298244 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.175297 | 0.528116 | 0.642705 | 0.001197 | 0.001273 | 0.001148 |
| contains_test_no_rtti.test | RUN | 0.159475 | 0.612909 | 0.600165 | 0.001337 | 0.001192 | 0.001106 |
| contains2_test_no_rtti.test | RUN | 0.143002 | 0.434820 | 0.473083 | 0.001205 | 0.001220 | 0.001019 |
| contains3_test.test | RUN | 0.131752 | 0.333702 | 0.417528 | 0.000872 | 0.001326 | 0.001093 |
| contains3_test_no_rtti.test | RUN | 0.110773 | 0.291520 | 0.284581 | 0.000875 | 0.000851 | 0.000932 |
| issue_53.test | COMPILE | 0.096469 | 0.194600 | 0.206760 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.991×, 1.013× | 1.017× |
| clang | 0.986× | 0.991×, 0.982× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000741s | 0.000751s | 0.000738s | byte equality observed |
| contains2_test.test | 10 | 0.000734s | 0.000738s | 0.000743s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000753s | 0.000741s | 0.000740s | byte equality observed |
| contains3_test.test | 10 | 0.000735s | 0.000728s | 0.000746s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000736s | 0.000732s | 0.000734s | byte equality observed |
| contains_test.test | 10 | 0.000731s | 0.000732s | 0.000736s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000736s | 0.000731s | 0.000727s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000729s | 0.000732s | 0.000726s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000746s | 0.000742s | 0.000741s | byte equality observed |
| function_arith_portable.test | 10 | 0.000747s | 0.000735s | 0.000750s | byte equality observed |
| function_n_test.test | 10 | 0.000756s | 0.000746s | 0.000737s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000706s | 0.000702s | 0.000710s | byte equality observed |
| function_ref_portable.test | 10 | 0.000713s | 0.000700s | 0.000711s | byte equality observed |
| function_test.test | 10 | 0.000769s | 0.000776s | 0.000774s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000759s | 0.000758s | 0.000769s | byte equality observed |
| lambda_test.test | 10 | 0.000734s | 0.000729s | 0.000755s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000739s | 0.000757s | 0.000745s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000818s | 0.000795s | 0.000726s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000849s | 0.000842s | 0.000766s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000858s | 0.000849s | 0.000776s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000862s | 0.000882s | 0.000778s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000824s | 0.000811s | 0.000810s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000811s | 0.000828s | 0.000816s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000834s | 0.000800s | 0.000783s | byte equality observed |
| nothrow_swap.test | 10 | 0.000824s | 0.000807s | 0.000793s | byte equality observed |
| quick.test | 10 | 0.000800s | 0.000823s | 0.000824s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000803s | 0.000838s | 0.000800s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000801s | 0.000827s | 0.000821s | byte equality observed |
| return_function_shared.test | 10 | 0.000848s | 0.000842s | 0.000844s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000840s | 0.000847s | 0.000888s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000863s | 0.000892s | 0.000837s | byte equality observed |
| return_function_static.test | 10 | 0.000806s | 0.000831s | 0.000788s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000806s | 0.000826s | 0.000798s | byte equality observed |
| return_function_static_14.test | 10 | 0.000816s | 0.000818s | 0.000785s | byte equality observed |
| rvalues_test.test | 10 | 0.000815s | 0.000831s | 0.000774s | byte equality observed |
| stateless_test.test | 10 | 0.000794s | 0.000788s | 0.000780s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000788s | 0.000787s | 0.000796s | byte equality observed |
| std_bind_portable.test | 10 | 0.000772s | 0.000787s | 0.000777s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000767s | 0.000784s | 0.000767s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000771s | 0.000789s | 0.000785s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.000877s | 0.000864s | 0.000838s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000846s | 0.000825s | 0.000822s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
