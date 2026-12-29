# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.347039 | 14.470197 | 11.939412 | 0.009159 | 0.010583 | 0.008379 |
| regress_u.test | RUN | 2.502810 | 14.860929 | 11.922546 | 0.009014 | 0.010979 | 0.008662 |
| c_traits.test | RUN | 2.332121 | 14.139145 | 11.506597 | 0.006896 | 0.008953 | 0.007109 |
| c_traits_u.test | RUN | 2.511334 | 14.589522 | 11.906298 | 0.006909 | 0.009476 | 0.007925 |
| test1.test | RUN | 0.856790 | 3.679049 | 3.487903 | 0.002608 | 0.002965 | 0.002954 |
| test2.test | RUN | 1.100760 | 5.044299 | 4.892415 | 0.002901 | 0.002716 | 0.003068 |
| test3.test | RUN | 1.098415 | 5.055387 | 5.009611 | 0.002761 | 0.003122 | 0.002904 |
| test4.test | RUN | 0.972528 | 4.141972 | 4.191426 | 0.002860 | 0.002864 | 0.002970 |
| test5.test | RUN | 1.018854 | 4.523364 | 4.305156 | 0.002679 | 0.002653 | 0.003062 |
| test6.test | RUN | 0.949879 | 3.791937 | 3.638796 | 0.003085 | 0.002714 | 0.002863 |
| test7.test | RUN | 0.923264 | 3.905231 | 3.657162 | 0.002732 | 0.002885 | 0.002888 |
| test8.test | RUN | 0.885704 | 3.792343 | 3.538578 | 0.002692 | 0.002909 | 0.002940 |
| test9.test | RUN | 1.030082 | 4.138582 | 4.034622 | 0.003001 | 0.002882 | 0.002762 |
| test10.test | RUN | 0.965586 | 3.925015 | 3.759137 | 0.002759 | 0.002857 | 0.003127 |
| test11.test | RUN | 0.938109 | 3.763425 | 3.681038 | 0.002752 | 0.002974 | 0.002990 |
| test1u.test | RUN | 0.868868 | 3.553718 | 3.154801 | 0.003031 | 0.002922 | 0.003068 |
| test2u.test | RUN | 1.196212 | 5.290992 | 5.124592 | 0.003202 | 0.002971 | 0.003290 |
| test3u.test | RUN | 1.203191 | 5.455669 | 5.215729 | 0.002681 | 0.002951 | 0.003067 |
| test4u.test | RUN | 1.003816 | 4.228944 | 4.097157 | 0.003171 | 0.002822 | 0.002948 |
| test5u.test | RUN | 1.098231 | 4.618399 | 4.635026 | 0.002987 | 0.002936 | 0.003063 |
| test6u.test | RUN | 0.993882 | 3.893790 | 3.768419 | 0.003183 | 0.002961 | 0.002892 |
| test7u.test | RUN | 0.936630 | 4.020620 | 3.762996 | 0.003092 | 0.002681 | 0.002974 |
| test8u.test | RUN | 0.902525 | 3.705488 | 3.565572 | 0.002774 | 0.002834 | 0.003107 |
| test9u.test | RUN | 1.010533 | 4.029111 | 4.207078 | 0.003156 | 0.002759 | 0.002874 |
| test10u.test | RUN | 0.984242 | 3.771209 | 3.823606 | 0.003115 | 0.002906 | 0.002941 |
| test11u.test | RUN | 1.000371 | 3.827395 | 3.937530 | 0.003503 | 0.002800 | 0.002923 |
| misc1.test | RUN | 1.894253 | 9.591748 | 8.701363 | 0.003876 | 0.003648 | 0.003774 |
| misc2.test | RUN | 1.898160 | 9.256432 | 8.278819 | 0.003623 | 0.003299 | 0.003404 |
| test_format.test | RUN | 1.938027 | 11.292917 | 9.528239 | 0.003312 | 0.003007 | 0.003066 |
| test_cycles.test | RUN | 0.885883 | 3.358348 | 3.030886 | 0.002934 | 0.002941 | 0.003140 |
| test_non_char.test | RUN | 1.527828 | 7.913257 | 7.107210 | 0.003488 | 0.002991 | 0.003254 |
| test_static.test | RUN | 0.754031 | 3.086626 | 2.635677 | 0.003215 | 0.002927 | 0.003104 |
| test_actions.test | RUN | 1.903812 | 9.333966 | 8.647285 | 0.004758 | 0.004081 | 0.003971 |
| test_assert.test | RUN | 1.051594 | 4.057923 | 3.775608 | 0.003382 | 0.002943 | 0.003112 |
| test_assert_with_placeholder.test | RUN | 1.034925 | 3.603990 | 3.458835 | 0.008584 | 0.002878 | 0.002907 |
| test_symbols.test | RUN | 2.141114 | 9.221241 | 9.582328 | 0.003957 | 0.003881 | 0.004188 |
| test_dynamic.test | RUN | 1.375253 | 6.308570 | 5.521859 | 0.003256 | 0.002905 | 0.003254 |
| test_dynamic_grammar.test | RUN | 1.301777 | 6.562264 | 5.683145 | 0.003134 | 0.003083 | 0.003125 |
| test_skip.test | RUN | 1.511551 | 6.861084 | 6.740886 | 0.003054 | 0.002555 | 0.003014 |
| multiple_defs.test | LINK | 2.467979 | 12.150422 | 11.283222 | — | — | — |
| test_basic_regex.test | COMPILE | 0.498703 | 0.994078 | 1.420373 | — | — | — |
| test_match_results.test | COMPILE | 0.339951 | 0.660645 | 0.930424 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.340244 | 0.650408 | 0.947227 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.539271 | 1.054456 | 1.407159 | — | — | — |
| test_regex_constants.test | COMPILE | 0.031432 | 0.045725 | 0.055292 | — | — | — |
| test_regex_error.test | COMPILE | 0.197441 | 0.332258 | 0.522954 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.362316 | 0.637793 | 0.890189 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.529682 | 1.049797 | 1.286161 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.346833 | 0.640901 | 0.913673 | — | — | — |
| test_regex_traits.test | COMPILE | 0.213328 | 0.333552 | 0.464631 | — | — | — |
| test_sub_match.test | COMPILE | 0.167948 | 0.225527 | 0.363682 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.069×† | 1.063×, 1.075× | 1.175× |
| clang | 0.967× | 0.973×, 0.960× | 0.974× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.005957s | 0.007261s | 0.005700s | byte equality observed |
| c_traits_u.test | 3 | 0.006374s | 0.007446s | 0.005967s | byte equality observed |
| misc1.test | 9 | 0.002363s | 0.002159s | 0.002226s | byte equality observed |
| misc2.test | 9 | 0.002025s | 0.001950s | 0.002038s | byte equality observed |
| regress.test | 3 | 0.007072s | 0.008491s | 0.006242s | byte equality observed |
| regress_u.test | 3 | 0.007273s | 0.008520s | 0.006696s | byte equality observed |
| test1.test | 9 | 0.001809s | 0.001742s | 0.001756s | byte equality observed |
| test10.test | 10 | 0.001776s | 0.001725s | 0.001795s | byte equality observed |
| test10u.test | 10 | 0.001740s | 0.001743s | 0.001751s | byte equality observed |
| test11.test | 10 | 0.001801s | 0.001752s | 0.001765s | byte equality observed |
| test11u.test | 10 | 0.001779s | 0.001753s | 0.001790s | byte equality observed |
| test1u.test | 10 | 0.001762s | 0.001789s | 0.001797s | byte equality observed |
| test2.test | 10 | 0.001836s | 0.001844s | 0.001867s | byte equality observed |
| test2u.test | 10 | 0.001800s | 0.001861s | 0.001879s | byte equality observed |
| test3.test | 10 | 0.001794s | 0.001856s | 0.001812s | byte equality observed |
| test3u.test | 10 | 0.001812s | 0.001900s | 0.001857s | byte equality observed |
| test4.test | 10 | 0.001792s | 0.001825s | 0.001791s | byte equality observed |
| test4u.test | 10 | 0.001809s | 0.001816s | 0.001781s | byte equality observed |
| test5.test | 10 | 0.001796s | 0.001828s | 0.001835s | byte equality observed |
| test5u.test | 10 | 0.001819s | 0.001835s | 0.001790s | byte equality observed |
| test6.test | 10 | 0.001788s | 0.001788s | 0.001798s | byte equality observed |
| test6u.test | 10 | 0.001798s | 0.001803s | 0.001790s | byte equality observed |
| test7.test | 10 | 0.001779s | 0.001790s | 0.001772s | byte equality observed |
| test7u.test | 10 | 0.001774s | 0.001783s | 0.001769s | byte equality observed |
| test8.test | 10 | 0.001777s | 0.001809s | 0.001757s | byte equality observed |
| test8u.test | 10 | 0.001812s | 0.001790s | 0.001770s | byte equality observed |
| test9.test | 10 | 0.001766s | 0.001790s | 0.001762s | byte equality observed |
| test9u.test | 10 | 0.001774s | 0.001776s | 0.001781s | byte equality observed |
| test_actions.test | 9 | 0.002308s | 0.002332s | 0.002343s | byte equality observed |
| test_assert.test | 10 | 0.001896s | 0.001881s | 0.001875s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001757s | 0.001744s | 0.001727s | byte equality observed |
| test_cycles.test | 9 | 0.001795s | 0.001758s | 0.001771s | byte equality observed |
| test_dynamic.test | 10 | 0.001790s | 0.001772s | 0.001760s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001912s | 0.001860s | 0.001917s | byte equality observed |
| test_format.test | 10 | 0.001862s | 0.001862s | 0.001867s | byte equality observed |
| test_non_char.test | 10 | 0.001849s | 0.001835s | 0.001855s | byte equality observed |
| test_skip.test | 10 | 0.001777s | 0.001736s | 0.001752s | byte equality observed |
| test_static.test | 10 | 0.001684s | 0.001683s | 0.001695s | byte equality observed |
| test_symbols.test | 9 | 0.002128s | 0.002208s | 0.002173s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
