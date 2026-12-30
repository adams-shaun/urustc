# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.218919 | 1.277339 | 1.032993 | 0.001388 | 0.001848 | 0.001325 |
| function_test_no_rtti.test | RUN | 0.217880 | 1.269932 | 1.039535 | 0.001374 | 0.001675 | 0.001448 |
| function_n_test.test | RUN | 0.202867 | 1.053245 | 0.856503 | 0.001398 | 0.001716 | 0.001883 |
| allocator_test.test | RUN | 0.163560 | 0.583686 | 0.574781 | 0.001592 | 0.001848 | 0.001684 |
| stateless_test.test | RUN | 0.127054 | 0.334961 | 0.383267 | 0.001725 | 0.001526 | 0.001679 |
| lambda_test.test | RUN | 0.272048 | 0.809009 | 0.800881 | 0.001627 | 0.001648 | 0.001550 |
| function_test_fail1.test | COMPILE_FAIL | 0.095443 | 0.243825 | 0.237458 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.095517 | 0.244286 | 0.252103 | — | — | — |
| function_30.test | COMPILE | 0.099544 | 0.257430 | 0.257417 | — | — | — |
| function_30_repeat.test | COMPILE | 0.100906 | 0.218371 | 0.256819 | — | — | — |
| function_arith_cxx98.test | RUN | 0.128090 | 0.379922 | 0.402162 | 0.001644 | 0.001382 | 0.001658 |
| function_arith_portable.test | RUN | 0.127594 | 0.354220 | 0.391711 | 0.001869 | 0.001562 | 0.001730 |
| sum_avg_cxx98.test | RUN | 0.121130 | 0.315369 | 0.368743 | 0.001434 | 0.001596 | 0.001635 |
| sum_avg_portable.test | RUN | 0.133039 | 0.278810 | 0.329839 | 0.001743 | 0.001709 | 0.001705 |
| mem_fun_cxx98.test | RUN | 0.165433 | 0.440162 | 0.442229 | 0.001664 | 0.001408 | 0.001535 |
| mem_fun_portable.test | RUN | 0.144985 | 0.389813 | 0.452045 | 0.001147 | 0.001346 | 0.001548 |
| std_bind_cxx98.test | RUN | 0.139699 | 0.373938 | 0.420857 | 0.001211 | 0.001369 | 0.001525 |
| std_bind_portable.test | RUN | 0.137584 | 0.337782 | 0.371762 | 0.001646 | 0.001822 | 0.001608 |
| function_ref_cxx98.test | RUN | 0.123522 | 0.305640 | 0.357988 | 0.001565 | 0.001478 | 0.001763 |
| function_ref_portable.test | RUN | 0.123480 | 0.281444 | 0.351353 | 0.001379 | 0.001339 | 0.001707 |
| contains_test.test | RUN | 0.155177 | 0.582080 | 0.525614 | 0.001455 | 0.001674 | 0.001752 |
| contains2_test.test | RUN | 0.146511 | 0.412874 | 0.434972 | 0.001662 | 0.001553 | 0.001500 |
| nothrow_swap.test | RUN | 0.138424 | 0.383458 | 0.412367 | 0.001689 | 0.001615 | 0.001963 |
| rvalues_test.test | RUN | 0.152299 | 0.468413 | 0.480122 | 0.001445 | 0.001508 | 0.003124 |
| function_typeof_test.test | COMPILE | 0.102862 | 0.216020 | 0.266142 | — | — | — |
| result_arg_types_test.test | RUN | 0.141959 | 0.327139 | 0.517796 | 0.001474 | 0.001461 | 0.001618 |
| result_arg_n_types_test.test | RUN | 0.152993 | 0.356025 | 0.559267 | 0.001552 | 0.001877 | 0.001766 |
| test_bad_function_call_shared.test | RUN | 0.124955 | 0.307753 | 0.360830 | 0.001635 | 0.002076 | 0.001672 |
| test_bad_function_call_static.test | RUN | 0.129403 | 0.325221 | 0.350034 | 0.001365 | 0.001793 | 0.001698 |
| mixed_cxxstd_shared.test | RUN | 0.146081 | 0.380174 | 0.404976 | 0.001574 | 0.001682 | 0.001537 |
| mixed_cxxstd_static.test | RUN | 0.134579 | 0.375011 | 0.395455 | 0.001588 | 0.001724 | 0.001376 |
| mixed_cxxstd_shared_0x.test | RUN | 0.136568 | 0.372330 | 0.396896 | 0.001733 | 0.002026 | 0.001959 |
| mixed_cxxstd_static_0x.test | RUN | 0.133758 | 0.371543 | 0.402843 | 0.001504 | 0.001764 | 0.001852 |
| mixed_cxxstd_shared_14.test | RUN | 0.137320 | 0.381960 | 0.402519 | 0.001685 | 0.001695 | 0.001660 |
| mixed_cxxstd_static_14.test | RUN | 0.136739 | 0.369384 | 0.401389 | 0.001513 | 0.001520 | 0.001805 |
| return_function_shared.test | RUN | 0.135336 | 0.358733 | 0.410743 | 0.001756 | 0.001852 | 0.001852 |
| return_function_static.test | RUN | 0.136321 | 0.371157 | 0.394775 | 0.001639 | 0.001623 | 0.001376 |
| return_function_shared_0x.test | RUN | 0.132861 | 0.387087 | 0.385555 | 0.001793 | 0.001602 | 0.001844 |
| return_function_static_0x.test | RUN | 0.134457 | 0.355847 | 0.400633 | 0.001532 | 0.001642 | 0.001684 |
| return_function_shared_14.test | RUN | 0.136306 | 0.352580 | 0.384256 | 0.001669 | 0.001493 | 0.001888 |
| return_function_static_14.test | RUN | 0.135860 | 0.366577 | 0.406501 | 0.001412 | 0.001722 | 0.001456 |
| quick.test | RUN | 0.139015 | 0.355221 | 0.374731 | 0.001645 | 0.001485 | 0.001398 |
| issue_42.test | COMPILE | 0.104977 | 0.237568 | 0.281235 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.177602 | 0.493717 | 0.583355 | 0.001618 | 0.001465 | 0.001644 |
| contains_test_no_rtti.test | RUN | 0.162111 | 0.553981 | 0.546915 | 0.001316 | 0.001638 | 0.001638 |
| contains2_test_no_rtti.test | RUN | 0.144220 | 0.415699 | 0.435768 | 0.001357 | 0.001282 | 0.001234 |
| contains3_test.test | RUN | 0.138029 | 0.323806 | 0.390900 | 0.001637 | 0.001468 | 0.001430 |
| contains3_test_no_rtti.test | RUN | 0.111895 | 0.266974 | 0.258701 | 0.001166 | 0.001163 | 0.001323 |
| issue_53.test | COMPILE | 0.101235 | 0.187463 | 0.205319 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.022× | 1.009×, 1.036× | 1.023× |
| clang | 0.981×† | 1.017×, 0.946× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000917s | 0.000927s | 0.000900s | byte equality observed |
| contains2_test.test | 10 | 0.000909s | 0.000919s | 0.000911s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000912s | 0.000912s | 0.000915s | byte equality observed |
| contains3_test.test | 10 | 0.000904s | 0.000878s | 0.000900s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000902s | 0.000920s | 0.000920s | byte equality observed |
| contains_test.test | 10 | 0.000922s | 0.000952s | 0.000908s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000941s | 0.000964s | 0.000903s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000922s | 0.000906s | 0.000915s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.000927s | 0.000968s | 0.000926s | byte equality observed |
| function_arith_portable.test | 10 | 0.000944s | 0.000946s | 0.000927s | byte equality observed |
| function_n_test.test | 10 | 0.000912s | 0.000933s | 0.000941s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000888s | 0.000936s | 0.000891s | byte equality observed |
| function_ref_portable.test | 10 | 0.000911s | 0.000927s | 0.000904s | byte equality observed |
| function_test.test | 10 | 0.000937s | 0.001002s | 0.000959s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.000961s | 0.000998s | 0.000947s | byte equality observed |
| lambda_test.test | 10 | 0.000897s | 0.000955s | 0.000901s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000913s | 0.000965s | 0.000929s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000922s | 0.000929s | 0.000900s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.000998s | 0.000996s | 0.000998s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.000985s | 0.001010s | 0.001027s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.000987s | 0.000998s | 0.001032s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000934s | 0.000938s | 0.000906s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000912s | 0.000921s | 0.000899s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000903s | 0.000922s | 0.000910s | byte equality observed |
| nothrow_swap.test | 10 | 0.000918s | 0.000891s | 0.000890s | byte equality observed |
| quick.test | 10 | 0.000904s | 0.000894s | 0.000914s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000919s | 0.000891s | 0.000900s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000907s | 0.000906s | 0.000900s | byte equality observed |
| return_function_shared.test | 10 | 0.000982s | 0.001004s | 0.001004s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.000999s | 0.000994s | 0.000968s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001006s | 0.000999s | 0.000999s | byte equality observed |
| return_function_static.test | 10 | 0.000920s | 0.000923s | 0.000909s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000933s | 0.000922s | 0.000904s | byte equality observed |
| return_function_static_14.test | 10 | 0.000911s | 0.000933s | 0.000899s | byte equality observed |
| rvalues_test.test | 10 | 0.000926s | 0.000913s | 0.000914s | byte equality observed |
| stateless_test.test | 10 | 0.000912s | 0.000907s | 0.000892s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000898s | 0.000890s | 0.000871s | byte equality observed |
| std_bind_portable.test | 10 | 0.000901s | 0.000895s | 0.000871s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000871s | 0.000893s | 0.000871s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000882s | 0.000903s | 0.000874s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001001s | 0.001037s | 0.001033s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000930s | 0.000934s | 0.000921s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
