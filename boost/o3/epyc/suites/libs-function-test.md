# libs/function/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| function_test.test | RUN | 0.283982 | 1.458305 | 1.323280 | 0.001299 | 0.001803 | 0.001668 |
| function_test_no_rtti.test | RUN | 0.279187 | 1.454942 | 1.363114 | 0.001568 | 0.001737 | 0.001543 |
| function_n_test.test | RUN | 0.265402 | 1.204843 | 1.136830 | 0.001658 | 0.001766 | 0.001722 |
| allocator_test.test | RUN | 0.208547 | 0.690077 | 0.785084 | 0.001771 | 0.001746 | 0.001620 |
| stateless_test.test | RUN | 0.161867 | 0.376697 | 0.501882 | 0.001777 | 0.001670 | 0.001637 |
| lambda_test.test | RUN | 0.345982 | 0.905730 | 1.105144 | 0.001528 | 0.001717 | 0.001567 |
| function_test_fail1.test | COMPILE_FAIL | 0.120579 | 0.252635 | 0.339054 | — | — | — |
| function_test_fail2.test | COMPILE_FAIL | 0.126210 | 0.266867 | 0.355159 | — | — | — |
| function_30.test | COMPILE | 0.128384 | 0.267164 | 0.363274 | — | — | — |
| function_30_repeat.test | COMPILE | 0.128984 | 0.268613 | 0.394334 | — | — | — |
| function_arith_cxx98.test | RUN | 0.162866 | 0.452661 | 0.547688 | 0.001536 | 0.001527 | 0.001384 |
| function_arith_portable.test | RUN | 0.159976 | 0.417694 | 0.528766 | 0.001418 | 0.001676 | 0.001763 |
| sum_avg_cxx98.test | RUN | 0.157055 | 0.380446 | 0.508204 | 0.001676 | 0.001662 | 0.001683 |
| sum_avg_portable.test | RUN | 0.158038 | 0.339477 | 0.463018 | 0.001676 | 0.001709 | 0.001642 |
| mem_fun_cxx98.test | RUN | 0.181377 | 0.519467 | 0.621994 | 0.001536 | 0.001576 | 0.001436 |
| mem_fun_portable.test | RUN | 0.180757 | 0.477574 | 0.592424 | 0.001387 | 0.001471 | 0.001603 |
| std_bind_cxx98.test | RUN | 0.167800 | 0.446239 | 0.523966 | 0.001524 | 0.001370 | 0.001728 |
| std_bind_portable.test | RUN | 0.169017 | 0.401089 | 0.505341 | 0.001732 | 0.001774 | 0.001608 |
| function_ref_cxx98.test | RUN | 0.161908 | 0.373573 | 0.497523 | 0.001517 | 0.001349 | 0.001526 |
| function_ref_portable.test | RUN | 0.156348 | 0.335825 | 0.486004 | 0.001622 | 0.001662 | 0.001471 |
| contains_test.test | RUN | 0.196443 | 0.687859 | 0.746196 | 0.001475 | 0.001946 | 0.001627 |
| contains2_test.test | RUN | 0.175328 | 0.490090 | 0.603177 | 0.001594 | 0.001693 | 0.001480 |
| nothrow_swap.test | RUN | 0.172244 | 0.475639 | 0.580843 | 0.001572 | 0.001899 | 0.001669 |
| rvalues_test.test | RUN | 0.196090 | 0.573739 | 0.663089 | 0.001757 | 0.001633 | 0.001638 |
| function_typeof_test.test | COMPILE | 0.125410 | 0.269410 | 0.369300 | — | — | — |
| result_arg_types_test.test | RUN | 0.178173 | 0.409722 | 0.613606 | 0.001628 | 0.001786 | 0.001668 |
| result_arg_n_types_test.test | RUN | 0.197525 | 0.443440 | 0.696879 | 0.001586 | 0.001797 | 0.001789 |
| test_bad_function_call_shared.test | RUN | 0.160955 | 0.373699 | 0.529636 | 0.001660 | 0.001907 | 0.001902 |
| test_bad_function_call_static.test | RUN | 0.160280 | 0.361548 | 0.497396 | 0.001584 | 0.001546 | 0.001684 |
| mixed_cxxstd_shared.test | RUN | 0.165787 | 0.445328 | 0.561506 | 0.001832 | 0.001640 | 0.001952 |
| mixed_cxxstd_static.test | RUN | 0.171265 | 0.438184 | 0.572896 | 0.001767 | 0.001677 | 0.001746 |
| mixed_cxxstd_shared_0x.test | RUN | 0.170281 | 0.439024 | 0.571311 | 0.001852 | 0.002011 | 0.001891 |
| mixed_cxxstd_static_0x.test | RUN | 0.170382 | 0.442117 | 0.572609 | 0.001572 | 0.001712 | 0.001675 |
| mixed_cxxstd_shared_14.test | RUN | 0.168971 | 0.432921 | 0.553155 | 0.001818 | 0.001886 | 0.001690 |
| mixed_cxxstd_static_14.test | RUN | 0.170687 | 0.433930 | 0.540807 | 0.001731 | 0.001841 | 0.001759 |
| return_function_shared.test | RUN | 0.168325 | 0.435515 | 0.552006 | 0.001629 | 0.001911 | 0.002004 |
| return_function_static.test | RUN | 0.167692 | 0.430654 | 0.563860 | 0.001619 | 0.001673 | 0.001674 |
| return_function_shared_0x.test | RUN | 0.167122 | 0.437876 | 0.517278 | 0.001890 | 0.001975 | 0.001796 |
| return_function_static_0x.test | RUN | 0.170758 | 0.430573 | 0.516756 | 0.001693 | 0.001814 | 0.001770 |
| return_function_shared_14.test | RUN | 0.169404 | 0.454950 | 0.556590 | 0.001736 | 0.001514 | 0.001704 |
| return_function_static_14.test | RUN | 0.163680 | 0.433774 | 0.534508 | 0.001542 | 0.001790 | 0.001657 |
| quick.test | RUN | 0.169461 | 0.441378 | 0.509258 | 0.001594 | 0.001645 | 0.001681 |
| issue_42.test | COMPILE | 0.135574 | 0.288609 | 0.360039 | — | — | — |
| fn_eq_bind_test.test | RUN | 0.222818 | 0.614225 | 0.764938 | 0.001595 | 0.001609 | 0.001444 |
| contains_test_no_rtti.test | RUN | 0.199876 | 0.676727 | 0.754349 | 0.001347 | 0.001542 | 0.001428 |
| contains2_test_no_rtti.test | RUN | 0.179339 | 0.505450 | 0.587733 | 0.001542 | 0.001600 | 0.001419 |
| contains3_test.test | RUN | 0.173192 | 0.412894 | 0.540008 | 0.001757 | 0.001724 | 0.001421 |
| contains3_test_no_rtti.test | RUN | 0.117167 | 0.307057 | 0.349922 | 0.001301 | 0.001256 | 0.001215 |
| issue_53.test | COMPILE | 0.101053 | 0.217968 | 0.252221 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 1.009×, 1.019× | 0.998× |
| clang | 1.002× | 1.004×, 0.999× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| allocator_test.test | 10 | 0.000924s | 0.000948s | 0.000938s | byte equality observed |
| contains2_test.test | 10 | 0.000918s | 0.000943s | 0.000930s | byte equality observed |
| contains2_test_no_rtti.test | 10 | 0.000920s | 0.000953s | 0.000942s | byte equality observed |
| contains3_test.test | 10 | 0.000920s | 0.000931s | 0.000948s | byte equality observed |
| contains3_test_no_rtti.test | 10 | 0.000932s | 0.000937s | 0.000964s | byte equality observed |
| contains_test.test | 10 | 0.000955s | 0.000964s | 0.000962s | byte equality observed |
| contains_test_no_rtti.test | 10 | 0.000960s | 0.000995s | 0.000956s | byte equality observed |
| fn_eq_bind_test.test | 10 | 0.000968s | 0.001016s | 0.000954s | byte equality observed |
| function_arith_cxx98.test | 10 | 0.001011s | 0.001009s | 0.000970s | byte equality observed |
| function_arith_portable.test | 10 | 0.000988s | 0.001020s | 0.001000s | byte equality observed |
| function_n_test.test | 10 | 0.001000s | 0.001001s | 0.000998s | byte equality observed |
| function_ref_cxx98.test | 10 | 0.000955s | 0.000956s | 0.000991s | byte equality observed |
| function_ref_portable.test | 10 | 0.000949s | 0.000944s | 0.000959s | byte equality observed |
| function_test.test | 10 | 0.001016s | 0.001019s | 0.001011s | byte equality observed |
| function_test_no_rtti.test | 10 | 0.001041s | 0.001054s | 0.001028s | byte equality observed |
| lambda_test.test | 10 | 0.000979s | 0.000971s | 0.000992s | byte equality observed |
| mem_fun_cxx98.test | 10 | 0.000987s | 0.000978s | 0.000993s | byte equality observed |
| mem_fun_portable.test | 10 | 0.000996s | 0.000988s | 0.001020s | byte equality observed |
| mixed_cxxstd_shared.test | 10 | 0.001066s | 0.001083s | 0.001065s | byte equality observed |
| mixed_cxxstd_shared_0x.test | 10 | 0.001076s | 0.001064s | 0.001106s | byte equality observed |
| mixed_cxxstd_shared_14.test | 10 | 0.001054s | 0.001070s | 0.001093s | byte equality observed |
| mixed_cxxstd_static.test | 10 | 0.000982s | 0.000970s | 0.000985s | byte equality observed |
| mixed_cxxstd_static_0x.test | 10 | 0.000973s | 0.000970s | 0.000995s | byte equality observed |
| mixed_cxxstd_static_14.test | 10 | 0.000962s | 0.000997s | 0.000980s | byte equality observed |
| nothrow_swap.test | 10 | 0.000967s | 0.000991s | 0.000973s | byte equality observed |
| quick.test | 10 | 0.000969s | 0.000981s | 0.000988s | byte equality observed |
| result_arg_n_types_test.test | 10 | 0.000951s | 0.000997s | 0.000998s | byte equality observed |
| result_arg_types_test.test | 10 | 0.000969s | 0.000970s | 0.000993s | byte equality observed |
| return_function_shared.test | 10 | 0.001053s | 0.001050s | 0.001059s | byte equality observed |
| return_function_shared_0x.test | 10 | 0.001056s | 0.001048s | 0.001057s | byte equality observed |
| return_function_shared_14.test | 10 | 0.001048s | 0.001052s | 0.001068s | byte equality observed |
| return_function_static.test | 10 | 0.000971s | 0.000960s | 0.000953s | byte equality observed |
| return_function_static_0x.test | 10 | 0.000974s | 0.000980s | 0.000968s | byte equality observed |
| return_function_static_14.test | 10 | 0.000997s | 0.000973s | 0.000982s | byte equality observed |
| rvalues_test.test | 10 | 0.000959s | 0.000993s | 0.000970s | byte equality observed |
| stateless_test.test | 10 | 0.000960s | 0.000967s | 0.000997s | byte equality observed |
| std_bind_cxx98.test | 10 | 0.000957s | 0.000961s | 0.000946s | byte equality observed |
| std_bind_portable.test | 10 | 0.000934s | 0.000936s | 0.000951s | byte equality observed |
| sum_avg_cxx98.test | 10 | 0.000976s | 0.000959s | 0.000968s | byte equality observed |
| sum_avg_portable.test | 10 | 0.000935s | 0.000991s | 0.000956s | byte equality observed |
| test_bad_function_call_shared.test | 10 | 0.001094s | 0.001081s | 0.001081s | byte equality observed |
| test_bad_function_call_static.test | 10 | 0.000988s | 0.001024s | 0.000982s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
