# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.448158 | 1.559480 | 1.307531 | 0.003479 | 0.003172 | 0.003122 |
| test_increment.test | RUN | 0.434561 | 1.197018 | 1.150552 | 0.002998 | 0.002991 | 0.002972 |
| test_add.test | RUN | 0.512327 | 1.891958 | 1.745585 | 0.003462 | 0.003329 | 0.003166 |
| test_add_assign.test | RUN | 0.531002 | 2.038339 | 1.826617 | 0.003028 | 0.003397 | 0.003407 |
| test_callable.test | RUN | 0.958967 | 3.590176 | 4.051902 | 0.005671 | 0.005650 | 0.005901 |
| test_reference.test | RUN | 0.464584 | 1.395724 | 1.220149 | 0.003174 | 0.003066 | 0.003106 |
| test_construct.test | RUN | 1.678555 | 19.122156 | 11.853905 | 0.007078 | 0.006914 | 0.006229 |
| test_relaxed.test | RUN | 0.399609 | 1.033687 | 1.085090 | 0.002950 | 0.002971 | 0.002865 |
| test_assign.test | RUN | 4.260704 | 55.442806 | 39.229069 | 0.009437 | 0.006728 | 0.006974 |
| test_construct_ref.test | RUN | 0.498993 | 2.424057 | 1.769825 | 0.004281 | 0.004290 | 0.004137 |
| test_construct_cref.test | RUN | 0.589372 | 2.325350 | 2.156293 | 0.004635 | 0.004871 | 0.004810 |
| test_any_cast.test | RUN | 0.459201 | 2.388967 | 1.695886 | 0.003637 | 0.003720 | 0.003674 |
| test_binding_of.test | RUN | 0.385448 | 0.956881 | 0.998621 | 0.002996 | 0.003084 | 0.002602 |
| test_typeid_of.test | RUN | 0.406469 | 1.331132 | 1.142525 | 0.003519 | 0.003309 | 0.003150 |
| test_nested.test | RUN | 0.446560 | 1.261566 | 1.369863 | 0.003016 | 0.004245 | 0.002873 |
| test_less.test | RUN | 0.571893 | 2.619420 | 2.150463 | 0.004307 | 0.004570 | 0.004262 |
| test_equal.test | RUN | 0.548567 | 2.414381 | 1.759801 | 0.003662 | 0.003954 | 0.003602 |
| test_negate.test | RUN | 0.386060 | 1.005587 | 1.071549 | 0.002424 | 0.003018 | 0.002758 |
| test_dereference.test | RUN | 0.434152 | 1.329024 | 1.093076 | 0.003151 | 0.003121 | 0.002861 |
| test_subscript.test | RUN | 0.482311 | 1.448873 | 1.320830 | 0.003243 | 0.003365 | 0.002641 |
| test_forward_iterator.test | RUN | 0.540283 | 1.569290 | 1.344775 | 0.003192 | 0.003223 | 0.003072 |
| test_tuple.test | RUN | 0.491135 | 1.578856 | 1.342668 | 0.003344 | 0.003469 | 0.003156 |
| test_stream.test | RUN | 0.617850 | 2.655866 | 2.089698 | 0.004138 | 0.004358 | 0.004070 |
| test_deduced.test | RUN | 0.400511 | 0.968280 | 0.925897 | 0.002497 | 0.002856 | 0.002728 |
| test_same_type.test | RUN | 0.448496 | 1.303412 | 1.243901 | 0.002740 | 0.003016 | 0.002906 |
| test_member.test | RUN | 0.551929 | 2.575578 | 2.084176 | 0.004535 | 0.004840 | 0.004817 |
| test_null.test | RUN | 0.386517 | 1.196766 | 0.987687 | 0.002593 | 0.003046 | 0.002873 |
| test_free.test | RUN | 0.487084 | 2.118170 | 1.517401 | 0.003793 | 0.003882 | 0.003435 |
| test_is_empty.test | RUN | 0.371226 | 1.091631 | 0.943771 | 0.003120 | 0.002999 | 0.002930 |
| test_dynamic_any_cast.test | RUN | 0.689979 | 3.134283 | 3.078956 | 0.004384 | 0.004977 | 0.004118 |
| test_limits.test | RUN | 0.639145 | 2.206741 | 1.873350 | 0.003520 | 0.003447 | 0.002840 |
| test_param.test | COMPILE | 0.257532 | 0.582108 | 0.652008 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.252685 | 0.477733 | 0.570422 | — | — | — |
| test_sfinae.test | COMPILE | 0.255561 | 0.473510 | 0.627079 | — | — | — |
| test_interface_order.test | COMPILE | 0.251415 | 0.491653 | 0.567192 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.031811 | 0.047056 | 0.051630 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.243243 | 0.496682 | 0.473922 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.243389 | 0.450905 | 0.516992 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.245373 | 0.460095 | 0.514430 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.247454 | 0.450376 | 0.485044 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.248623 | 0.451488 | 0.505725 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.239511 | 0.451686 | 0.442170 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.241843 | 0.449895 | 0.506196 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.255851 | 0.463050 | 0.530109 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.242264 | 0.445520 | 0.447801 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.241375 | 0.424601 | 0.500111 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.235193 | 0.402923 | 0.458692 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.234084 | 0.453041 | 0.515485 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.247350 | 0.481588 | 0.521418 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.246936 | 0.456759 | 0.489108 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.247748 | 0.489704 | 0.538486 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.243963 | 0.461143 | 0.507886 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.243314 | 0.466422 | 0.505800 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.240892 | 0.454653 | 0.519873 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.242012 | 0.459188 | 0.515973 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.240069 | 0.463515 | 0.481932 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.242475 | 0.468524 | 0.538823 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.241997 | 0.445812 | 0.536508 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.197494 | 0.447784 | 0.495676 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.180227 | 0.386417 | 0.341045 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.989×, 0.984× | 1.012× |
| clang | 0.964× | 0.966×, 0.962× | 0.969× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001723s | 0.001691s | 0.001701s | byte equality observed |
| test_add_assign.test | 10 | 0.001707s | 0.001710s | 0.001627s | byte equality observed |
| test_any_cast.test | 9 | 0.001993s | 0.001916s | 0.001915s | byte equality observed |
| test_assign.test | 4 | 0.004942s | 0.004541s | 0.004837s | byte equality observed |
| test_binding.test | 10 | 0.001622s | 0.001574s | 0.001513s | byte equality observed |
| test_binding_of.test | 10 | 0.001457s | 0.001456s | 0.001417s | byte equality observed |
| test_callable.test | 7 | 0.002630s | 0.002607s | 0.002594s | byte equality observed |
| test_construct.test | 6 | 0.003441s | 0.003398s | 0.003406s | byte equality observed |
| test_construct_cref.test | 8 | 0.002355s | 0.002334s | 0.002330s | byte equality observed |
| test_construct_ref.test | 9 | 0.002085s | 0.002079s | 0.002044s | byte equality observed |
| test_deduced.test | 10 | 0.001480s | 0.001460s | 0.001413s | byte equality observed |
| test_dereference.test | 10 | 0.001587s | 0.001571s | 0.001519s | byte equality observed |
| test_dynamic_any_cast.test | 8 | 0.002307s | 0.002320s | 0.002275s | byte equality observed |
| test_equal.test | 9 | 0.001910s | 0.001907s | 0.001854s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001589s | 0.001584s | 0.001552s | byte equality observed |
| test_free.test | 9 | 0.001913s | 0.001945s | 0.001854s | byte equality observed |
| test_increment.test | 10 | 0.001518s | 0.001509s | 0.001477s | byte equality observed |
| test_is_empty.test | 10 | 0.001502s | 0.001530s | 0.001442s | byte equality observed |
| test_less.test | 9 | 0.002120s | 0.002102s | 0.002076s | byte equality observed |
| test_limits.test | 10 | 0.001670s | 0.001685s | 0.001629s | byte equality observed |
| test_member.test | 7 | 0.002446s | 0.002421s | 0.002356s | byte equality observed |
| test_negate.test | 10 | 0.001502s | 0.001493s | 0.001427s | byte equality observed |
| test_nested.test | 10 | 0.001528s | 0.001563s | 0.001466s | byte equality observed |
| test_null.test | 10 | 0.001596s | 0.001616s | 0.001580s | byte equality observed |
| test_reference.test | 10 | 0.001646s | 0.001675s | 0.001607s | byte equality observed |
| test_relaxed.test | 9 | 0.001530s | 0.001497s | 0.001458s | byte equality observed |
| test_same_type.test | 10 | 0.001594s | 0.001569s | 0.001552s | byte equality observed |
| test_stream.test | 9 | 0.002227s | 0.002253s | 0.002203s | byte equality observed |
| test_subscript.test | 10 | 0.001647s | 0.001659s | 0.001582s | byte equality observed |
| test_tuple.test | 10 | 0.001634s | 0.001687s | 0.001585s | byte equality observed |
| test_typeid_of.test | 10 | 0.001648s | 0.001637s | 0.001611s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
