# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.241656 | 1.218526 | 1.013285 | 0.001312 | 0.001584 | 0.001366 |
| function_test_no_rtti.test | RUN | 0.237565 | 1.205086 | 1.012275 | 0.001545 | 0.001561 | 0.001611 |
| function_n_test.test | RUN | 0.217894 | 0.992060 | 0.846879 | 0.001426 | 0.001620 | 0.001758 |
| allocator_test.test | RUN | 0.172421 | 0.559942 | 0.575078 | 0.001807 | 0.001680 | 0.001604 |
| stateless_test.test | RUN | 0.142415 | 0.297577 | 0.365826 | 0.001812 | 0.001494 | 0.001674 |
| lambda_test.test | RUN | 0.296564 | 0.733621 | 0.772722 | 0.001783 | 0.001469 | 0.001532 |
| function_test_fail1.test | COMPILE_FAIL | 0.102827 | 0.206112 | 0.232834 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.112465 | 0.209628 | 0.250359 | — | — | — |
| function_30.test | COMPILE | 0.112111 | 0.211933 | 0.256839 | — | — | — |
| function_30_repeat.test | COMPILE | 0.112661 | 0.215743 | 0.259444 | — | — | — |
| function_arith_cxx98.test | RUN | 0.142759 | 0.369376 | 0.414523 | 0.001790 | 0.001454 | 0.001600 |
| function_arith_portable.test | RUN | 0.138126 | 0.343302 | 0.382226 | 0.001704 | 0.001528 | 0.001576 |
| sum_avg_cxx98.test | RUN | 0.137849 | 0.308033 | 0.338685 | 0.001505 | 0.001342 | 0.001648 |
| sum_avg_portable.test | RUN | 0.131600 | 0.275767 | 0.326674 | 0.001770 | 0.001842 | 0.001609 |
| mem_fun_cxx98.test | RUN | 0.152571 | 0.438269 | 0.446210 | 0.001783 | 0.001443 | 0.001680 |
| mem_fun_portable.test | RUN | 0.153263 | 0.397445 | 0.405442 | 0.001732 | 0.001693 | 0.001588 |
| std_bind_cxx98.test | RUN | 0.142534 | 0.354324 | 0.384084 | 0.001568 | 0.001334 | 0.001377 |
| std_bind_portable.test | RUN | 0.136892 | 0.339649 | 0.364325 | 0.001696 | 0.001808 | 0.002070 |
| function_ref_cxx98.test | RUN | 0.139511 | 0.313502 | 0.373715 | 0.001600 | 0.001588 | 0.001593 |
| function_ref_portable.test | RUN | 0.129970 | 0.278633 | 0.377283 | 0.001440 | 0.001660 | 0.001682 |
| contains_test.test | RUN | 0.167139 | 0.586299 | 0.561751 | 0.001648 | 0.001500 | 0.001633 |
| contains2_test.test | RUN | 0.154589 | 0.409633 | 0.420967 | 0.001551 | 0.001706 | 0.001474 |
| nothrow_swap.test | RUN | 0.145306 | 0.408238 | 0.402539 | 0.001779 | 0.001548 | 0.001624 |
| rvalues_test.test | RUN | 0.163362 | 0.486821 | 0.468832 | 0.001613 | 0.001610 | 0.001692 |
| function_typeof_test.test | COMPILE | 0.109131 | 0.221170 | 0.237226 | — | — | — |
| result_arg_types_test.test | RUN | 0.154414 | 0.337445 | 0.417319 | 0.001597 | 0.001696 | 0.001479 |
| result_arg_n_types_test.test | RUN | 0.165825 | 0.365149 | 0.487910 | 0.001764 | 0.001766 | 0.001472 |
| test_bad_function_call_shared.test | RUN | 0.137628 | 0.308708 | 0.337286 | 0.001740 | 0.001601 | 0.001496 |
| test_bad_function_call_static.test | RUN | 0.135769 | 0.304847 | 0.357018 | 0.001460 | 0.001815 | 0.001618 |
| mixed_cxxstd_shared.test | RUN | 0.146891 | 0.363935 | 0.377364 | 0.001820 | 0.001693 | 0.001736 |
| mixed_cxxstd_static.test | RUN | 0.146048 | 0.369092 | 0.380729 | 0.001605 | 0.001409 | 0.001422 |
| mixed_cxxstd_shared_0x.test | RUN | 0.143843 | 0.358371 | 0.393267 | 0.001940 | 0.001876 | 0.001860 |
| mixed_cxxstd_static_0x.test | RUN | 0.149163 | 0.357178 | 0.408821 | 0.001444 | 0.001542 | 0.001648 |
| mixed_cxxstd_shared_14.test | RUN | 0.147208 | 0.342266 | 0.382418 | 0.001958 | 0.001678 | 0.001639 |
| mixed_cxxstd_static_14.test | RUN | 0.143215 | 0.352598 | 0.392923 | 0.001561 | 0.001743 | 0.001605 |
| return_function_shared.test | RUN | 0.140244 | 0.357272 | 0.377134 | 0.001924 | 0.001834 | 0.001644 |
| return_function_static.test | RUN | 0.144810 | 0.370708 | 0.379247 | 0.001730 | 0.001554 | 0.001321 |
| return_function_shared_0x.test | RUN | 0.136932 | 0.365550 | 0.386420 | 0.001822 | 0.001938 | 0.001556 |
| return_function_static_0x.test | RUN | 0.149556 | 0.352771 | 0.391860 | 0.001651 | 0.001670 | 0.001528 |
| return_function_shared_14.test | RUN | 0.142014 | 0.357168 | 0.372886 | 0.001840 | 0.001825 | 0.001594 |
| return_function_static_14.test | RUN | 0.138911 | 0.357724 | 0.366725 | 0.001429 | 0.001692 | 0.001530 |
| quick.test | RUN | 0.141810 | 0.353912 | 0.374676 | 0.001838 | 0.001472 | 0.001513 |
| issue_42.test | COMPILE | 0.113365 | 0.230546 | 0.258235 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.184049 | 0.480740 | 0.554879 | 0.001523 | 0.001622 | 0.001414 |
| contains_test_no_rtti.test | RUN | 0.170018 | 0.554194 | 0.519228 | 0.001611 | 0.001585 | 0.001539 |
| contains2_test_no_rtti.test | RUN | 0.153316 | 0.424424 | 0.419364 | 0.001269 | 0.001273 | 0.001178 |
| contains3_test.test | RUN | 0.142848 | 0.318029 | 0.371773 | 0.001443 | 0.001438 | 0.001163 |
| contains3_test_no_rtti.test | RUN | 0.111533 | 0.295298 | 0.241359 | 0.001329 | 0.001177 | 0.001108 |
| issue_53.test | COMPILE | 0.098366 | 0.216528 | 0.179858 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.000×, 0.997× | 1.010× |
| clang | 1.010× | 1.011×, 1.010× | 1.024× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000911s | 0.000884s | 0.000910s | byte equality observed |
| contains2_test.test | 10 | 0.000924s | 0.000918s | 0.000920s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000908s | 0.000901s | 0.000945s | byte equality observed |
| contains3_test.test | 10 | 0.000901s | 0.000898s | 0.000931s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000930s | 0.000947s | 0.000908s | byte equality observed |
| contains_test.test | 10 | 0.000927s | 0.000941s | 0.000924s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000918s | 0.000923s | 0.000937s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000907s | 0.000903s | 0.000935s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000925s | 0.000912s | 0.000951s | byte equality observed |
| function_arith_portable.test | 10 | 0.000920s | 0.000929s | 0.000936s | byte equality observed |
| function_n_test.test | 10 | 0.000916s | 0.000907s | 0.000961s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000878s | 0.000874s | 0.000888s | byte equality observed |
| function_ref_portable.test | 10 | 0.000869s | 0.000868s | 0.000890s | byte equality observed |
| function_test.test | 10 | 0.000941s | 0.000947s | 0.000950s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000958s | 0.000925s | 0.000974s | byte equality observed |
| lambda_test.test | 10 | 0.000902s | 0.000900s | 0.000935s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000901s | 0.000885s | 0.000910s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000916s | 0.000887s | 0.000915s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000990s | 0.000978s | 0.001021s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000977s | 0.000988s | 0.001011s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000982s | 0.000982s | 0.001016s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000904s | 0.000905s | 0.000935s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000910s | 0.000900s | 0.000932s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000892s | 0.000904s | 0.000918s | byte equality observed |
| nothrow_swap.test | 10 | 0.000910s | 0.000899s | 0.000902s | byte equality observed |
| quick.test | 10 | 0.000907s | 0.000892s | 0.000908s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000926s | 0.000881s | 0.000943s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000907s | 0.000881s | 0.000918s | byte equality observed |
| return_function_shared.test | 10 | 0.001000s | 0.000981s | 0.001026s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000984s | 0.000998s | 0.000997s | byte equality observed |
| return_function_shared_14.test | 10 | 0.000988s | 0.000979s | 0.001027s | byte equality observed |
| return_function_static.test | 10 | 0.000899s | 0.000922s | 0.000888s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000923s | 0.000899s | 0.000909s | byte equality observed |
| return_function_static_14.test | 10 | 0.000906s | 0.000904s | 0.000923s | byte equality observed |
| rvalues_test.test | 10 | 0.000904s | 0.000902s | 0.000925s | byte equality observed |
| stateless_test.test | 10 | 0.000909s | 0.000907s | 0.000914s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000893s | 0.000879s | 0.000905s | byte equality observed |
| std_bind_portable.test | 10 | 0.000887s | 0.000890s | 0.000912s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000898s | 0.000899s | 0.000899s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000895s | 0.000873s | 0.000911s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001012s | 0.001008s | 0.001039s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000938s | 0.000921s | 0.000950s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
