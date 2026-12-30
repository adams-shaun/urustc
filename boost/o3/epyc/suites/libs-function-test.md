# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.248778 | 1.290924 | 1.028583 | 0.001503 | 0.001777 | 0.001450 |
| function_test_no_rtti.test | RUN | 0.245208 | 1.259224 | 1.024655 | 0.001509 | 0.001774 | 0.001642 |
| function_n_test.test | RUN | 0.232385 | 1.058081 | 0.846864 | 0.001818 | 0.001758 | 0.001747 |
| allocator_test.test | RUN | 0.180935 | 0.601923 | 0.568180 | 0.001647 | 0.001828 | 0.001730 |
| stateless_test.test | RUN | 0.139436 | 0.330509 | 0.371759 | 0.001914 | 0.001500 | 0.001776 |
| lambda_test.test | RUN | 0.310302 | 0.803436 | 0.789690 | 0.001576 | 0.002431 | 0.001656 |
| function_test_fail1.test | COMPILE_FAIL | 0.106363 | 0.216694 | 0.242506 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.109771 | 0.219983 | 0.246409 | — | — | — |
| function_30.test | COMPILE | 0.112022 | 0.229476 | 0.263836 | — | — | — |
| function_30_repeat.test | COMPILE | 0.111319 | 0.219292 | 0.264452 | — | — | — |
| function_arith_cxx98.test | RUN | 0.149151 | 0.412947 | 0.394926 | 0.001821 | 0.001628 | 0.001529 |
| function_arith_portable.test | RUN | 0.145781 | 0.396194 | 0.397305 | 0.001701 | 0.001481 | 0.001802 |
| sum_avg_cxx98.test | RUN | 0.135639 | 0.367481 | 0.373687 | 0.001728 | 0.001625 | 0.001586 |
| sum_avg_portable.test | RUN | 0.137491 | 0.288632 | 0.332225 | 0.002671 | 0.001820 | 0.001696 |
| mem_fun_cxx98.test | RUN | 0.166044 | 0.449009 | 0.470329 | 0.001801 | 0.001416 | 0.001598 |
| mem_fun_portable.test | RUN | 0.157754 | 0.412753 | 0.440066 | 0.001694 | 0.001588 | 0.001554 |
| std_bind_cxx98.test | RUN | 0.150810 | 0.387381 | 0.405458 | 0.001467 | 0.001495 | 0.001612 |
| std_bind_portable.test | RUN | 0.141118 | 0.341756 | 0.387280 | 0.002144 | 0.001721 | 0.001702 |
| function_ref_cxx98.test | RUN | 0.135142 | 0.302397 | 0.348750 | 0.001730 | 0.001624 | 0.001557 |
| function_ref_portable.test | RUN | 0.137968 | 0.277239 | 0.341982 | 0.001562 | 0.001722 | 0.001561 |
| contains_test.test | RUN | 0.171737 | 0.571687 | 0.586611 | 0.001494 | 0.001794 | 0.001356 |
| contains2_test.test | RUN | 0.154089 | 0.425145 | 0.454301 | 0.001749 | 0.001586 | 0.001744 |
| nothrow_swap.test | RUN | 0.147768 | 0.397387 | 0.447303 | 0.001432 | 0.001764 | 0.001552 |
| rvalues_test.test | RUN | 0.165750 | 0.491981 | 0.512267 | 0.001717 | 0.001828 | 0.001477 |
| function_typeof_test.test | COMPILE | 0.104466 | 0.227482 | 0.268239 | — | — | — |
| result_arg_types_test.test | RUN | 0.156022 | 0.352787 | 0.438905 | 0.001509 | 0.001780 | 0.001295 |
| result_arg_n_types_test.test | RUN | 0.168767 | 0.379890 | 0.518780 | 0.001680 | 0.001676 | 0.001724 |
| test_bad_function_call_shared.test | RUN | 0.140265 | 0.317526 | 0.380093 | 0.001498 | 0.001667 | 0.001751 |
| test_bad_function_call_static.test | RUN | 0.140288 | 0.317502 | 0.371083 | 0.001558 | 0.001734 | 0.001516 |
| mixed_cxxstd_shared.test | RUN | 0.149116 | 0.386235 | 0.393710 | 0.001952 | 0.001576 | 0.001670 |
| mixed_cxxstd_static.test | RUN | 0.147441 | 0.377434 | 0.398643 | 0.001759 | 0.001454 | 0.001749 |
| mixed_cxxstd_shared_0x.test | RUN | 0.147020 | 0.380674 | 0.408651 | 0.002056 | 0.001956 | 0.001944 |
| mixed_cxxstd_static_0x.test | RUN | 0.159400 | 0.375153 | 0.387806 | 0.001848 | 0.001907 | 0.001510 |
| mixed_cxxstd_shared_14.test | RUN | 0.156699 | 0.373852 | 0.411532 | 0.002044 | 0.001870 | 0.001824 |
| mixed_cxxstd_static_14.test | RUN | 0.153948 | 0.376059 | 0.379450 | 0.001860 | 0.001683 | 0.001731 |
| return_function_shared.test | RUN | 0.150762 | 0.373961 | 0.404069 | 0.001790 | 0.001730 | 0.002032 |
| return_function_static.test | RUN | 0.157917 | 0.361670 | 0.398288 | 0.001571 | 0.001861 | 0.001650 |
| return_function_shared_0x.test | RUN | 0.152822 | 0.389498 | 0.392545 | 0.002042 | 0.001960 | 0.001871 |
| return_function_static_0x.test | RUN | 0.157333 | 0.392972 | 0.403813 | 0.001888 | 0.001723 | 0.001718 |
| return_function_shared_14.test | RUN | 0.159362 | 0.380230 | 0.381059 | 0.001930 | 0.001660 | 0.001486 |
| return_function_static_14.test | RUN | 0.167761 | 0.364663 | 0.400960 | 0.001696 | 0.001798 | 0.001764 |
| quick.test | RUN | 0.155214 | 0.379736 | 0.398989 | 0.001908 | 0.001794 | 0.001779 |
| issue_42.test | COMPILE | 0.120272 | 0.249178 | 0.251689 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.204699 | 0.511919 | 0.563946 | 0.001558 | 0.001687 | 0.001701 |
| contains_test_no_rtti.test | RUN | 0.178404 | 0.565882 | 0.562819 | 0.001456 | 0.000936 | 0.001550 |
| contains2_test_no_rtti.test | RUN | 0.161045 | 0.413612 | 0.449106 | 0.001676 | 0.001217 | 0.001422 |
| contains3_test.test | RUN | 0.156077 | 0.333648 | 0.375440 | 0.001641 | 0.001468 | 0.001314 |
| contains3_test_no_rtti.test | RUN | 0.108546 | 0.259825 | 0.280845 | 0.001342 | 0.001312 | 0.001263 |
| issue_53.test | COMPILE | 0.091062 | 0.190472 | 0.200623 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.941×† | 0.867×, 1.015× | 0.992× |
| clang | 0.986× | 1.004×, 0.969× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000971s | 0.000943s | 0.000905s | byte equality observed |
| contains2_test.test | 10 | 0.000949s | 0.000971s | 0.000933s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000957s | 0.000980s | 0.000926s | byte equality observed |
| contains3_test.test | 10 | 0.000942s | 0.000963s | 0.000923s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000969s | 0.000967s | 0.000918s | byte equality observed |
| contains_test.test | 10 | 0.000935s | 0.000974s | 0.000926s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000943s | 0.000941s | 0.000930s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000936s | 0.000959s | 0.000913s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000945s | 0.000960s | 0.000940s | byte equality observed |
| function_arith_portable.test | 10 | 0.000939s | 0.000965s | 0.000951s | byte equality observed |
| function_n_test.test | 10 | 0.000945s | 0.000946s | 0.000917s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000902s | 0.000943s | 0.000910s | byte equality observed |
| function_ref_portable.test | 10 | 0.000913s | 0.000930s | 0.000887s | byte equality observed |
| function_test.test | 10 | 0.000979s | 0.000993s | 0.000966s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000989s | 0.000999s | 0.000967s | byte equality observed |
| lambda_test.test | 10 | 0.000947s | 0.000951s | 0.000910s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000934s | 0.000962s | 0.000903s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000960s | 0.000927s | 0.000904s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001019s | 0.001044s | 0.001016s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001014s | 0.001026s | 0.001004s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001032s | 0.001015s | 0.000995s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000931s | 0.000958s | 0.000923s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000926s | 0.000941s | 0.000935s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000935s | 0.000975s | 0.000928s | byte equality observed |
| nothrow_swap.test | 10 | 0.000932s | 0.000953s | 0.000957s | byte equality observed |
| quick.test | 10 | 0.000946s | 0.000967s | 0.000892s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000919s | 0.000952s | 0.000909s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000955s | 0.000958s | 0.000911s | byte equality observed |
| return_function_shared.test | 10 | 0.001019s | 0.001034s | 0.000993s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001017s | 0.001018s | 0.000991s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001043s | 0.001024s | 0.001012s | byte equality observed |
| return_function_static.test | 10 | 0.000939s | 0.000956s | 0.000913s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000918s | 0.000943s | 0.000909s | byte equality observed |
| return_function_static_14.test | 10 | 0.000945s | 0.000946s | 0.000920s | byte equality observed |
| rvalues_test.test | 10 | 0.000962s | 0.000967s | 0.000910s | byte equality observed |
| stateless_test.test | 10 | 0.000930s | 0.000925s | 0.000917s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000916s | 0.000939s | 0.000874s | byte equality observed |
| std_bind_portable.test | 10 | 0.000902s | 0.000923s | 0.000880s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000908s | 0.000914s | 0.000880s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000917s | 0.000904s | 0.000908s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001056s | 0.001064s | 0.001014s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000950s | 0.000983s | 0.000966s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
