# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.366760 | 1.915322 | 1.613720 | 0.001582 | 0.001490 | 0.001347 |
| function_test_no_rtti.test | RUN | 0.367189 | 1.880053 | 1.610926 | 0.001573 | 0.001571 | 0.001519 |
| function_n_test.test | RUN | 0.340715 | 1.558914 | 1.358590 | 0.001623 | 0.001525 | 0.001511 |
| allocator_test.test | RUN | 0.264841 | 0.879129 | 0.897199 | 0.001732 | 0.001612 | 0.001427 |
| stateless_test.test | RUN | 0.199749 | 0.485071 | 0.591539 | 0.001746 | 0.001454 | 0.001331 |
| lambda_test.test | RUN | 0.420702 | 1.160064 | 1.268509 | 0.001570 | 0.001538 | 0.001376 |
| function_test_fail1.test | COMPILE_FAIL | 0.153989 | 0.317925 | 0.396416 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.155587 | 0.327335 | 0.409223 | — | — | — |
| function_30.test | COMPILE | 0.156944 | 0.341153 | 0.414767 | — | — | — |
| function_30_repeat.test | COMPILE | 0.156716 | 0.343149 | 0.426711 | — | — | — |
| function_arith_cxx98.test | RUN | 0.209798 | 0.579251 | 0.627839 | 0.001664 | 0.001392 | 0.001199 |
| function_arith_portable.test | RUN | 0.196586 | 0.539248 | 0.601839 | 0.001443 | 0.001642 | 0.001423 |
| sum_avg_cxx98.test | RUN | 0.201965 | 0.481052 | 0.570253 | 0.001502 | 0.001393 | 0.001351 |
| sum_avg_portable.test | RUN | 0.193543 | 0.434097 | 0.557916 | 0.001562 | 0.001590 | 0.001380 |
| mem_fun_cxx98.test | RUN | 0.223049 | 0.658966 | 0.710619 | 0.001748 | 0.001445 | 0.001335 |
| mem_fun_portable.test | RUN | 0.224050 | 0.600412 | 0.677597 | 0.001544 | 0.001483 | 0.001269 |
| std_bind_cxx98.test | RUN | 0.204825 | 0.558202 | 0.621852 | 0.001435 | 0.001572 | 0.001379 |
| std_bind_portable.test | RUN | 0.206486 | 0.520246 | 0.590989 | 0.001579 | 0.001594 | 0.001403 |
| function_ref_cxx98.test | RUN | 0.195950 | 0.475615 | 0.575604 | 0.001596 | 0.001401 | 0.001345 |
| function_ref_portable.test | RUN | 0.194879 | 0.430471 | 0.559285 | 0.001630 | 0.001461 | 0.001244 |
| contains_test.test | RUN | 0.244781 | 0.889492 | 0.881742 | 0.001508 | 0.001566 | 0.001441 |
| contains2_test.test | RUN | 0.222733 | 0.643199 | 0.695412 | 0.001676 | 0.001391 | 0.001373 |
| nothrow_swap.test | RUN | 0.215489 | 0.618817 | 0.651626 | 0.001715 | 0.001540 | 0.001536 |
| rvalues_test.test | RUN | 0.237370 | 0.733344 | 0.775468 | 0.001767 | 0.001606 | 0.001392 |
| function_typeof_test.test | COMPILE | 0.157518 | 0.340776 | 0.411958 | — | — | — |
| result_arg_types_test.test | RUN | 0.220458 | 0.517141 | 0.688797 | 0.001629 | 0.001505 | 0.001396 |
| result_arg_n_types_test.test | RUN | 0.237712 | 0.566160 | 0.803145 | 0.001582 | 0.001534 | 0.001420 |
| test_bad_function_call_shared.test | RUN | 0.200129 | 0.476374 | 0.590088 | 0.001815 | 0.001619 | 0.001459 |
| test_bad_function_call_static.test | RUN | 0.202421 | 0.472231 | 0.574714 | 0.001514 | 0.001558 | 0.001457 |
| mixed_cxxstd_shared.test | RUN | 0.220990 | 0.567659 | 0.648284 | 0.001620 | 0.001580 | 0.001531 |
| mixed_cxxstd_static.test | RUN | 0.212878 | 0.562145 | 0.650757 | 0.001745 | 0.001212 | 0.001380 |
| mixed_cxxstd_shared_0x.test | RUN | 0.212616 | 0.565405 | 0.651680 | 0.001754 | 0.001689 | 0.001630 |
| mixed_cxxstd_static_0x.test | RUN | 0.213776 | 0.558131 | 0.653081 | 0.001694 | 0.001554 | 0.001388 |
| mixed_cxxstd_shared_14.test | RUN | 0.213629 | 0.572373 | 0.654702 | 0.001940 | 0.001622 | 0.001612 |
| mixed_cxxstd_static_14.test | RUN | 0.211604 | 0.567163 | 0.653885 | 0.001757 | 0.001635 | 0.001442 |
| return_function_shared.test | RUN | 0.212163 | 0.569397 | 0.637696 | 0.001742 | 0.001746 | 0.001587 |
| return_function_static.test | RUN | 0.208569 | 0.570218 | 0.632527 | 0.001836 | 0.001523 | 0.001361 |
| return_function_shared_0x.test | RUN | 0.209348 | 0.561273 | 0.640485 | 0.001784 | 0.001670 | 0.001532 |
| return_function_static_0x.test | RUN | 0.212466 | 0.569456 | 0.629783 | 0.001770 | 0.001526 | 0.001442 |
| return_function_shared_14.test | RUN | 0.207375 | 0.570985 | 0.632993 | 0.001789 | 0.001529 | 0.001636 |
| return_function_static_14.test | RUN | 0.211906 | 0.553066 | 0.633102 | 0.001694 | 0.001554 | 0.001379 |
| quick.test | RUN | 0.204235 | 0.568718 | 0.625223 | 0.001694 | 0.001577 | 0.001392 |
| issue_42.test | COMPILE | 0.161937 | 0.366361 | 0.426756 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.275579 | 0.776769 | 0.916403 | 0.001541 | 0.001485 | 0.001356 |
| contains_test_no_rtti.test | RUN | 0.247415 | 0.879552 | 0.883016 | 0.001649 | 0.001428 | 0.001457 |
| contains2_test_no_rtti.test | RUN | 0.223686 | 0.656032 | 0.692713 | 0.001564 | 0.001014 | 0.001244 |
| contains3_test.test | RUN | 0.207844 | 0.506893 | 0.614380 | 0.001708 | 0.001431 | 0.001304 |
| contains3_test_no_rtti.test | RUN | 0.127825 | 0.414964 | 0.420465 | 0.001152 | 0.001040 | 0.000974 |
| issue_53.test | COMPILE | 0.113801 | 0.289864 | 0.293666 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.006×, 1.004× | 0.997× |
| clang | 0.990× | 0.996×, 0.984× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000903s | 0.000902s | 0.000892s | byte equality observed |
| contains2_test.test | 10 | 0.000896s | 0.000898s | 0.000878s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000893s | 0.000898s | 0.000887s | byte equality observed |
| contains3_test.test | 10 | 0.000885s | 0.000888s | 0.000881s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000892s | 0.000894s | 0.000888s | byte equality observed |
| contains_test.test | 10 | 0.000896s | 0.000903s | 0.000886s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000898s | 0.000955s | 0.000884s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000890s | 0.000989s | 0.000946s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000912s | 0.000994s | 0.000983s | byte equality observed |
| function_arith_portable.test | 10 | 0.000962s | 0.001005s | 0.000977s | byte equality observed |
| function_n_test.test | 10 | 0.000975s | 0.000962s | 0.000943s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000944s | 0.000965s | 0.000991s | byte equality observed |
| function_ref_portable.test | 10 | 0.000936s | 0.000905s | 0.000923s | byte equality observed |
| function_test.test | 10 | 0.000997s | 0.000989s | 0.000991s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001026s | 0.001020s | 0.001017s | byte equality observed |
| lambda_test.test | 10 | 0.000998s | 0.000972s | 0.000963s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000966s | 0.000967s | 0.000963s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000960s | 0.000951s | 0.001020s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001044s | 0.000998s | 0.001042s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001069s | 0.001011s | 0.001042s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001033s | 0.001018s | 0.001035s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000986s | 0.000946s | 0.000951s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000947s | 0.000973s | 0.000978s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000997s | 0.000985s | 0.000950s | byte equality observed |
| nothrow_swap.test | 10 | 0.000977s | 0.000946s | 0.000956s | byte equality observed |
| quick.test | 10 | 0.000942s | 0.000947s | 0.000947s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000973s | 0.000962s | 0.000929s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000958s | 0.000936s | 0.000940s | byte equality observed |
| return_function_shared.test | 10 | 0.001039s | 0.001027s | 0.001001s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001025s | 0.001016s | 0.001024s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001011s | 0.001043s | 0.001031s | byte equality observed |
| return_function_static.test | 10 | 0.000988s | 0.000948s | 0.000951s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000936s | 0.000933s | 0.000976s | byte equality observed |
| return_function_static_14.test | 10 | 0.000937s | 0.000949s | 0.000973s | byte equality observed |
| rvalues_test.test | 10 | 0.000972s | 0.000959s | 0.000956s | byte equality observed |
| stateless_test.test | 10 | 0.000926s | 0.000976s | 0.000939s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000940s | 0.000985s | 0.000966s | byte equality observed |
| std_bind_portable.test | 10 | 0.000946s | 0.000902s | 0.000907s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000930s | 0.000933s | 0.000935s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000961s | 0.000910s | 0.000924s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001012s | 0.001021s | 0.001027s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001023s | 0.000948s | 0.001052s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
