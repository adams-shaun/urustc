# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.572575 | 17.222231 | 11.981571 | 0.009195 | 0.010465 | 0.007921 |
| regress_u.test | RUN | 2.740607 | 17.686394 | 11.973195 | 0.009075 | 0.010922 | 0.008200 |
| c_traits.test | RUN | 2.587410 | 16.799730 | 11.414365 | 0.007127 | 0.008869 | 0.006759 |
| c_traits_u.test | RUN | 2.538298 | 17.487344 | 12.028146 | 0.008162 | 0.009908 | 0.007431 |
| test1.test | RUN | 0.925532 | 4.211055 | 3.424237 | 0.002055 | 0.002458 | 0.002059 |
| test2.test | RUN | 1.222878 | 6.097045 | 5.031650 | 0.002269 | 0.002657 | 0.002290 |
| test3.test | RUN | 1.244749 | 6.160165 | 5.182980 | 0.002164 | 0.002592 | 0.001988 |
| test4.test | RUN | 1.069654 | 4.965976 | 4.250286 | 0.002316 | 0.002312 | 0.002002 |
| test5.test | RUN | 1.159728 | 5.424278 | 4.553569 | 0.002261 | 0.002529 | 0.001813 |
| test6.test | RUN | 1.022262 | 4.542108 | 3.829487 | 0.002138 | 0.002696 | 0.001892 |
| test7.test | RUN | 0.988269 | 4.700795 | 3.883420 | 0.001990 | 0.002496 | 0.002048 |
| test8.test | RUN | 0.962572 | 4.499381 | 3.717814 | 0.002417 | 0.002324 | 0.001859 |
| test9.test | RUN | 1.073779 | 4.953715 | 4.253728 | 0.002208 | 0.002331 | 0.002059 |
| test10.test | RUN | 1.027907 | 4.665152 | 3.914294 | 0.002265 | 0.002385 | 0.001900 |
| test11.test | RUN | 0.991917 | 4.495611 | 3.884624 | 0.002298 | 0.002448 | 0.001896 |
| test1u.test | RUN | 0.915755 | 4.193850 | 3.355190 | 0.002185 | 0.002355 | 0.001941 |
| test2u.test | RUN | 1.286904 | 6.195786 | 5.293149 | 0.002358 | 0.002595 | 0.001978 |
| test3u.test | RUN | 1.302769 | 6.425360 | 5.410254 | 0.002128 | 0.002415 | 0.002077 |
| test4u.test | RUN | 1.099368 | 4.974956 | 4.249282 | 0.002338 | 0.002388 | 0.002061 |
| test5u.test | RUN | 1.191676 | 5.531102 | 4.718541 | 0.002036 | 0.002458 | 0.002129 |
| test6u.test | RUN | 1.072882 | 4.577246 | 3.949688 | 0.002334 | 0.002536 | 0.002041 |
| test7u.test | RUN | 1.037142 | 4.797735 | 4.035692 | 0.002367 | 0.002585 | 0.001934 |
| test8u.test | RUN | 0.970373 | 4.514030 | 3.742815 | 0.002094 | 0.002625 | 0.001958 |
| test9u.test | RUN | 1.069706 | 4.855802 | 4.238254 | 0.002368 | 0.002509 | 0.002099 |
| test10u.test | RUN | 1.053322 | 4.545560 | 3.914001 | 0.002106 | 0.002388 | 0.001895 |
| test11u.test | RUN | 1.046279 | 4.617278 | 4.103883 | 0.002335 | 0.002560 | 0.001897 |
| misc1.test | RUN | 1.894566 | 11.775975 | 8.994991 | 0.002625 | 0.002766 | 0.002436 |
| misc2.test | RUN | 1.923171 | 11.175421 | 8.619959 | 0.002384 | 0.002656 | 0.002062 |
| test_format.test | RUN | 2.044901 | 13.900596 | 9.994636 | 0.002377 | 0.002346 | 0.002113 |
| test_cycles.test | RUN | 0.878828 | 4.052958 | 3.148868 | 0.002205 | 0.002573 | 0.001874 |
| test_non_char.test | RUN | 1.640063 | 9.658292 | 7.261748 | 0.002205 | 0.002481 | 0.002076 |
| test_static.test | RUN | 0.813044 | 3.738787 | 2.751056 | 0.002249 | 0.002261 | 0.001876 |
| test_actions.test | RUN | 1.979593 | 11.441057 | 8.938022 | 0.003152 | 0.002803 | 0.002518 |
| test_assert.test | RUN | 1.130724 | 4.887452 | 4.071181 | 0.002253 | 0.002617 | 0.002123 |
| test_assert_with_placeholder.test | RUN | 1.052958 | 4.400248 | 3.722833 | 0.002102 | 0.002512 | 0.001914 |
| test_symbols.test | RUN | 2.078867 | 11.195306 | 9.975539 | 0.002487 | 0.002879 | 0.002384 |
| test_dynamic.test | RUN | 1.357384 | 7.550855 | 5.921972 | 0.002333 | 0.002304 | 0.002312 |
| test_dynamic_grammar.test | RUN | 1.402041 | 8.043629 | 6.018198 | 0.002225 | 0.002615 | 0.002008 |
| test_skip.test | RUN | 1.613263 | 8.243122 | 7.036508 | 0.002301 | 0.002387 | 0.001836 |
| multiple_defs.test | LINK | 2.675463 | 14.722957 | 11.750393 | — | — | — |
| test_basic_regex.test | COMPILE | 0.513079 | 1.128766 | 1.455176 | — | — | — |
| test_match_results.test | COMPILE | 0.337689 | 0.777436 | 1.007877 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.343398 | 0.765565 | 0.974372 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.522937 | 1.254771 | 1.488030 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027642 | 0.050355 | 0.051527 | — | — | — |
| test_regex_error.test | COMPILE | 0.192916 | 0.414262 | 0.528928 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.341072 | 0.773350 | 0.943535 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.484025 | 1.268696 | 1.336766 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.342790 | 0.776658 | 0.941803 | — | — | — |
| test_regex_traits.test | COMPILE | 0.196344 | 0.419126 | 0.497896 | — | — | — |
| test_sub_match.test | COMPILE | 0.157721 | 0.339247 | 0.386029 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.100× | 1.100×, 1.100× | 0.997× |
| clang | 0.984× | 0.983×, 0.986× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004806s | 0.006510s | 0.004770s | byte equality observed |
| c_traits_u.test | 3 | 0.005051s | 0.006650s | 0.005124s | byte equality observed |
| misc1.test | 10 | 0.001511s | 0.001505s | 0.001470s | byte equality observed |
| misc2.test | 10 | 0.001364s | 0.001384s | 0.001345s | byte equality observed |
| regress.test | 3 | 0.005771s | 0.007147s | 0.005421s | byte equality observed |
| regress_u.test | 3 | 0.005837s | 0.007498s | 0.005877s | byte equality observed |
| test1.test | 10 | 0.001261s | 0.001254s | 0.001247s | byte equality observed |
| test10.test | 10 | 0.001240s | 0.001240s | 0.001216s | byte equality observed |
| test10u.test | 10 | 0.001247s | 0.001239s | 0.001236s | byte equality observed |
| test11.test | 10 | 0.001269s | 0.001271s | 0.001238s | byte equality observed |
| test11u.test | 10 | 0.001259s | 0.001248s | 0.001226s | byte equality observed |
| test1u.test | 10 | 0.001256s | 0.001273s | 0.001249s | byte equality observed |
| test2.test | 9 | 0.001276s | 0.001279s | 0.001273s | byte equality observed |
| test2u.test | 10 | 0.001281s | 0.001310s | 0.001277s | byte equality observed |
| test3.test | 10 | 0.001273s | 0.001298s | 0.001268s | byte equality observed |
| test3u.test | 10 | 0.001289s | 0.001306s | 0.001280s | byte equality observed |
| test4.test | 10 | 0.001247s | 0.001286s | 0.001258s | byte equality observed |
| test4u.test | 10 | 0.001260s | 0.001272s | 0.001247s | byte equality observed |
| test5.test | 10 | 0.001301s | 0.001288s | 0.001256s | byte equality observed |
| test5u.test | 10 | 0.001288s | 0.001306s | 0.001237s | byte equality observed |
| test6.test | 10 | 0.001265s | 0.001262s | 0.001239s | byte equality observed |
| test6u.test | 10 | 0.001268s | 0.001256s | 0.001228s | byte equality observed |
| test7.test | 10 | 0.001262s | 0.001296s | 0.001241s | byte equality observed |
| test7u.test | 10 | 0.001245s | 0.001297s | 0.001233s | byte equality observed |
| test8.test | 10 | 0.001259s | 0.001265s | 0.001223s | byte equality observed |
| test8u.test | 10 | 0.001264s | 0.001272s | 0.001231s | byte equality observed |
| test9.test | 10 | 0.001261s | 0.001258s | 0.001235s | byte equality observed |
| test9u.test | 10 | 0.001273s | 0.001288s | 0.001228s | byte equality observed |
| test_actions.test | 10 | 0.001496s | 0.001538s | 0.001447s | byte equality observed |
| test_assert.test | 9 | 0.001323s | 0.001311s | 0.001343s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001274s | 0.001227s | 0.001241s | byte equality observed |
| test_cycles.test | 10 | 0.001256s | 0.001271s | 0.001286s | byte equality observed |
| test_dynamic.test | 10 | 0.001301s | 0.001285s | 0.001248s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001310s | 0.001321s | 0.001285s | byte equality observed |
| test_format.test | 10 | 0.001311s | 0.001302s | 0.001280s | byte equality observed |
| test_non_char.test | 10 | 0.001290s | 0.001273s | 0.001238s | byte equality observed |
| test_skip.test | 10 | 0.001237s | 0.001241s | 0.001223s | byte equality observed |
| test_static.test | 10 | 0.001211s | 0.001230s | 0.001197s | byte equality observed |
| test_symbols.test | 10 | 0.001434s | 0.001434s | 0.001429s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
