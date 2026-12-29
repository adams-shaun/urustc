# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.320971 | 1.812722 | 1.518369 | 0.001157 | 0.001622 | 0.001543 |
| function_test_no_rtti.test | RUN | 0.320716 | 1.820449 | 1.518289 | 0.001495 | 0.001489 | 0.001502 |
| function_n_test.test | RUN | 0.302849 | 1.470802 | 1.261997 | 0.001555 | 0.001688 | 0.001599 |
| allocator_test.test | RUN | 0.238499 | 0.837776 | 0.826850 | 0.001622 | 0.001590 | 0.001492 |
| stateless_test.test | RUN | 0.179870 | 0.450973 | 0.520847 | 0.001689 | 0.001569 | 0.001370 |
| lambda_test.test | RUN | 0.385135 | 1.093171 | 1.143936 | 0.001624 | 0.001510 | 0.001472 |
| function_test_fail1.test | COMPILE_FAIL | 0.134930 | 0.300801 | 0.351895 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.137009 | 0.300056 | 0.359375 | — | — | — |
| function_30.test | COMPILE | 0.141721 | 0.312020 | 0.366786 | — | — | — |
| function_30_repeat.test | COMPILE | 0.136224 | 0.319479 | 0.370030 | — | — | — |
| function_arith_cxx98.test | RUN | 0.185859 | 0.550031 | 0.572599 | 0.001892 | 0.001388 | 0.001549 |
| function_arith_portable.test | RUN | 0.188965 | 0.512024 | 0.543498 | 0.001557 | 0.001531 | 0.001464 |
| sum_avg_cxx98.test | RUN | 0.173836 | 0.441453 | 0.512457 | 0.001540 | 0.001351 | 0.001545 |
| sum_avg_portable.test | RUN | 0.177420 | 0.398246 | 0.486756 | 0.001595 | 0.001498 | 0.001522 |
| mem_fun_cxx98.test | RUN | 0.202960 | 0.625755 | 0.658729 | 0.001730 | 0.001514 | 0.001374 |
| mem_fun_portable.test | RUN | 0.204987 | 0.574417 | 0.622507 | 0.001451 | 0.001040 | 0.001344 |
| std_bind_cxx98.test | RUN | 0.188451 | 0.515471 | 0.555297 | 0.001562 | 0.001768 | 0.001414 |
| std_bind_portable.test | RUN | 0.184271 | 0.492031 | 0.517955 | 0.001620 | 0.001716 | 0.001522 |
| function_ref_cxx98.test | RUN | 0.172714 | 0.445635 | 0.515113 | 0.001600 | 0.001543 | 0.001686 |
| function_ref_portable.test | RUN | 0.168932 | 0.403660 | 0.492960 | 0.001654 | 0.001446 | 0.001178 |
| contains_test.test | RUN | 0.218436 | 0.849357 | 0.803202 | 0.001620 | 0.001650 | 0.001526 |
| contains2_test.test | RUN | 0.191812 | 0.602695 | 0.623403 | 0.001600 | 0.001599 | 0.001538 |
| nothrow_swap.test | RUN | 0.187562 | 0.572024 | 0.592253 | 0.001710 | 0.001608 | 0.001503 |
| rvalues_test.test | RUN | 0.214610 | 0.703649 | 0.688167 | 0.001674 | 0.001561 | 0.001514 |
| function_typeof_test.test | COMPILE | 0.139770 | 0.317855 | 0.353872 | — | — | — |
| result_arg_types_test.test | RUN | 0.202837 | 0.497064 | 0.611918 | 0.001409 | 0.001602 | 0.001564 |
| result_arg_n_types_test.test | RUN | 0.223934 | 0.546945 | 0.739077 | 0.001555 | 0.001614 | 0.001508 |
| test_bad_function_call_shared.test | RUN | 0.182360 | 0.447866 | 0.537073 | 0.001646 | 0.001717 | 0.001602 |
| test_bad_function_call_static.test | RUN | 0.172166 | 0.435653 | 0.511595 | 0.001401 | 0.001560 | 0.001635 |
| mixed_cxxstd_shared.test | RUN | 0.190309 | 0.530666 | 0.596884 | 0.001639 | 0.001710 | 0.001635 |
| mixed_cxxstd_static.test | RUN | 0.185640 | 0.532238 | 0.591379 | 0.001590 | 0.001475 | 0.001405 |
| mixed_cxxstd_shared_0x.test | RUN | 0.183312 | 0.529669 | 0.589798 | 0.001548 | 0.001720 | 0.001688 |
| mixed_cxxstd_static_0x.test | RUN | 0.186179 | 0.516452 | 0.585405 | 0.001457 | 0.001496 | 0.001589 |
| mixed_cxxstd_shared_14.test | RUN | 0.197588 | 0.514775 | 0.573329 | 0.001858 | 0.001868 | 0.001620 |
| mixed_cxxstd_static_14.test | RUN | 0.194476 | 0.526516 | 0.588557 | 0.001486 | 0.001527 | 0.001547 |
| return_function_shared.test | RUN | 0.188385 | 0.528652 | 0.581305 | 0.001638 | 0.001698 | 0.001748 |
| return_function_static.test | RUN | 0.187644 | 0.526520 | 0.583306 | 0.001626 | 0.001453 | 0.001488 |
| return_function_shared_0x.test | RUN | 0.186318 | 0.534868 | 0.582828 | 0.001526 | 0.001808 | 0.001649 |
| return_function_static_0x.test | RUN | 0.179852 | 0.527023 | 0.574263 | 0.001572 | 0.001516 | 0.001536 |
| return_function_shared_14.test | RUN | 0.189098 | 0.535019 | 0.571871 | 0.001678 | 0.001804 | 0.001590 |
| return_function_static_14.test | RUN | 0.186121 | 0.531607 | 0.563424 | 0.001400 | 0.001514 | 0.001516 |
| quick.test | RUN | 0.187411 | 0.528543 | 0.552664 | 0.001808 | 0.001493 | 0.001456 |
| issue_42.test | COMPILE | 0.143383 | 0.334777 | 0.364485 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.247913 | 0.725827 | 0.853618 | 0.001462 | 0.001490 | 0.001590 |
| contains_test_no_rtti.test | RUN | 0.222353 | 0.838131 | 0.818856 | 0.001468 | 0.001541 | 0.001028 |
| contains2_test_no_rtti.test | RUN | 0.202770 | 0.600166 | 0.633266 | 0.001271 | 0.001474 | 0.001388 |
| contains3_test.test | RUN | 0.187767 | 0.469503 | 0.565132 | 0.001214 | 0.001541 | 0.001480 |
| contains3_test_no_rtti.test | RUN | 0.128530 | 0.373699 | 0.373132 | 0.001110 | 0.001294 | 0.001081 |
| issue_53.test | COMPILE | 0.112633 | 0.250785 | 0.273552 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.991×, 1.013× | 1.006× |
| clang | 0.990× | 0.986×, 0.993× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000985s | 0.001064s | 0.000966s | byte equality observed |
| contains2_test.test | 10 | 0.000990s | 0.001051s | 0.000975s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000975s | 0.001061s | 0.000979s | byte equality observed |
| contains3_test.test | 10 | 0.000962s | 0.001028s | 0.000966s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000989s | 0.001052s | 0.000980s | byte equality observed |
| contains_test.test | 10 | 0.001010s | 0.001040s | 0.001009s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.001063s | 0.001039s | 0.001080s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.001039s | 0.001053s | 0.000991s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001047s | 0.001071s | 0.001046s | byte equality observed |
| function_arith_portable.test | 10 | 0.001046s | 0.001070s | 0.001036s | byte equality observed |
| function_n_test.test | 9 | 0.001048s | 0.001016s | 0.001036s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.001011s | 0.001033s | 0.000993s | byte equality observed |
| function_ref_portable.test | 10 | 0.001014s | 0.001019s | 0.001006s | byte equality observed |
| function_test.test | 10 | 0.001081s | 0.001090s | 0.001080s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001099s | 0.001090s | 0.001107s | byte equality observed |
| lambda_test.test | 10 | 0.001029s | 0.001056s | 0.001041s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.001026s | 0.001052s | 0.001016s | byte equality observed |
| mem_fun_portable.test | 10 | 0.001072s | 0.001026s | 0.001008s | byte equality observed |
| mixed_cxxstd_shared.test | 8 | 0.001088s | 0.001095s | 0.001061s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 9 | 0.001099s | 0.001082s | 0.001135s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001114s | 0.001076s | 0.001110s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.001016s | 0.001009s | 0.000982s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.001064s | 0.001025s | 0.001013s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.001048s | 0.001037s | 0.000994s | byte equality observed |
| nothrow_swap.test | 10 | 0.001031s | 0.001006s | 0.001022s | byte equality observed |
| quick.test | 10 | 0.001016s | 0.000996s | 0.001005s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.001018s | 0.001021s | 0.001009s | byte equality observed |
| result_arg_types_test.test | 10 | 0.001010s | 0.001045s | 0.001016s | byte equality observed |
| return_function_shared.test | 10 | 0.001112s | 0.001100s | 0.001082s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001132s | 0.001125s | 0.001081s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001110s | 0.001160s | 0.001110s | byte equality observed |
| return_function_static.test | 10 | 0.001040s | 0.001013s | 0.001020s | byte equality observed |
| return_function_static_0x.test | 10 | 0.001017s | 0.001012s | 0.001040s | byte equality observed |
| return_function_static_14.test | 10 | 0.001027s | 0.001065s | 0.000992s | byte equality observed |
| rvalues_test.test | 10 | 0.001040s | 0.001051s | 0.001009s | byte equality observed |
| stateless_test.test | 10 | 0.001044s | 0.001054s | 0.001014s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.001017s | 0.000990s | 0.001005s | byte equality observed |
| std_bind_portable.test | 10 | 0.000988s | 0.001018s | 0.001002s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.001015s | 0.000969s | 0.000992s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000997s | 0.000981s | 0.000962s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001109s | 0.001108s | 0.001106s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.001061s | 0.001025s | 0.001055s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
