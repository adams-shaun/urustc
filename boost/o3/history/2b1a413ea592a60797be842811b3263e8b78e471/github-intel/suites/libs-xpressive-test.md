# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.626706 | 16.935318 | 11.953322 | 0.009339 | 0.010575 | 0.007822 |
| regress_u.test | RUN | 2.737257 | 17.377884 | 12.136386 | 0.009218 | 0.010889 | 0.008328 |
| c_traits.test | RUN | 2.644508 | 16.698919 | 11.590903 | 0.007422 | 0.009016 | 0.006688 |
| c_traits_u.test | RUN | 2.771240 | 17.245921 | 12.049783 | 0.008120 | 0.009492 | 0.007186 |
| test1.test | RUN | 0.939739 | 4.133663 | 3.498926 | 0.002070 | 0.002234 | 0.001994 |
| test2.test | RUN | 1.259659 | 6.053466 | 5.012540 | 0.002395 | 0.002367 | 0.001963 |
| test3.test | RUN | 1.250502 | 6.030006 | 5.094445 | 0.002324 | 0.002420 | 0.001947 |
| test4.test | RUN | 1.081222 | 4.933357 | 4.183690 | 0.002502 | 0.002288 | 0.001891 |
| test5.test | RUN | 1.154331 | 5.305306 | 4.447130 | 0.002365 | 0.002230 | 0.001925 |
| test6.test | RUN | 1.027172 | 4.443776 | 3.752995 | 0.002414 | 0.002227 | 0.001766 |
| test7.test | RUN | 0.989555 | 4.564137 | 3.872503 | 0.001977 | 0.002119 | 0.001842 |
| test8.test | RUN | 0.979568 | 4.375362 | 3.731391 | 0.001931 | 0.002333 | 0.002163 |
| test9.test | RUN | 1.071679 | 4.806173 | 4.111771 | 0.002241 | 0.002154 | 0.001964 |
| test10.test | RUN | 1.053477 | 4.493795 | 3.823091 | 0.002314 | 0.002281 | 0.001711 |
| test11.test | RUN | 1.009927 | 4.339698 | 3.803963 | 0.002030 | 0.002193 | 0.001972 |
| test1u.test | RUN | 0.931632 | 4.077802 | 3.309842 | 0.002818 | 0.002279 | 0.001936 |
| test2u.test | RUN | 1.317037 | 6.106848 | 5.192967 | 0.002536 | 0.002404 | 0.002123 |
| test3u.test | RUN | 1.308767 | 6.236055 | 5.332634 | 0.002341 | 0.002217 | 0.002011 |
| test4u.test | RUN | 1.114625 | 4.841384 | 4.236614 | 0.002278 | 0.002313 | 0.001847 |
| test5u.test | RUN | 1.171355 | 5.379634 | 4.759779 | 0.002402 | 0.002226 | 0.002053 |
| test6u.test | RUN | 1.087841 | 4.451193 | 3.985277 | 0.002447 | 0.002176 | 0.002032 |
| test7u.test | RUN | 1.046050 | 4.638128 | 4.082889 | 0.002404 | 0.002202 | 0.001902 |
| test8u.test | RUN | 0.991629 | 4.336559 | 3.744145 | 0.002322 | 0.002095 | 0.001953 |
| test9u.test | RUN | 1.091524 | 4.702751 | 4.253476 | 0.002485 | 0.002325 | 0.001925 |
| test10u.test | RUN | 1.070439 | 4.432460 | 3.916354 | 0.002562 | 0.002180 | 0.002046 |
| test11u.test | RUN | 1.063283 | 4.442663 | 4.096515 | 0.002353 | 0.002227 | 0.001879 |
| misc1.test | RUN | 2.013765 | 11.554151 | 8.936751 | 0.002783 | 0.002588 | 0.002509 |
| misc2.test | RUN | 1.940559 | 10.889450 | 8.635194 | 0.002957 | 0.002378 | 0.002226 |
| test_format.test | RUN | 2.074515 | 13.501412 | 9.920239 | 0.002447 | 0.002215 | 0.001946 |
| test_cycles.test | RUN | 0.900402 | 4.002365 | 3.150233 | 0.002280 | 0.002108 | 0.001956 |
| test_non_char.test | RUN | 1.685617 | 9.389859 | 7.347928 | 0.002468 | 0.002262 | 0.002071 |
| test_static.test | RUN | 0.812900 | 3.603798 | 2.780608 | 0.002393 | 0.002008 | 0.001962 |
| test_actions.test | RUN | 2.034330 | 11.148394 | 8.978173 | 0.002601 | 0.002680 | 0.002362 |
| test_assert.test | RUN | 1.159604 | 4.678620 | 4.045876 | 0.002314 | 0.002175 | 0.002092 |
| test_assert_with_placeholder.test | RUN | 1.086078 | 4.269765 | 3.703195 | 0.002114 | 0.002348 | 0.001928 |
| test_symbols.test | RUN | 2.123053 | 10.923205 | 10.148693 | 0.002914 | 0.002837 | 0.002584 |
| test_dynamic.test | RUN | 1.366274 | 7.465690 | 5.771784 | 0.002360 | 0.002224 | 0.001943 |
| test_dynamic_grammar.test | RUN | 1.425858 | 7.939423 | 6.015882 | 0.002233 | 0.002294 | 0.002182 |
| test_skip.test | RUN | 1.626636 | 7.976162 | 6.996604 | 0.002315 | 0.002141 | 0.002091 |
| multiple_defs.test | LINK | 2.693430 | 14.660628 | 11.791454 | — | — | — |
| test_basic_regex.test | COMPILE | 0.537743 | 1.111474 | 1.484962 | — | — | — |
| test_match_results.test | COMPILE | 0.361263 | 0.749316 | 1.004004 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.365901 | 0.761432 | 0.983147 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.548681 | 1.213560 | 1.489925 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027704 | 0.049168 | 0.051935 | — | — | — |
| test_regex_error.test | COMPILE | 0.197559 | 0.405439 | 0.512133 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.358791 | 0.757123 | 0.936697 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.514941 | 1.245352 | 1.297448 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.339148 | 0.770818 | 0.864444 | — | — | — |
| test_regex_traits.test | COMPILE | 0.206466 | 0.409841 | 0.500020 | — | — | — |
| test_sub_match.test | COMPILE | 0.171681 | 0.327889 | 0.330398 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.088× | 1.088×, 1.089× | 0.998× |
| clang | 0.974× | 0.977×, 0.972× | 0.986× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.004887s | 0.006510s | 0.004980s | byte equality observed |
| c_traits_u.test | 3 | 0.005172s | 0.006730s | 0.005147s | byte equality observed |
| misc1.test | 10 | 0.001486s | 0.001529s | 0.001454s | byte equality observed |
| misc2.test | 9 | 0.001365s | 0.001398s | 0.001360s | byte equality observed |
| regress.test | 2 | 0.005873s | 0.007290s | 0.005617s | byte equality observed |
| regress_u.test | 2 | 0.006201s | 0.007386s | 0.005751s | byte equality observed |
| test1.test | 10 | 0.001250s | 0.001279s | 0.001247s | byte equality observed |
| test10.test | 10 | 0.001247s | 0.001238s | 0.001257s | byte equality observed |
| test10u.test | 10 | 0.001262s | 0.001249s | 0.001257s | byte equality observed |
| test11.test | 10 | 0.001257s | 0.001263s | 0.001237s | byte equality observed |
| test11u.test | 10 | 0.001275s | 0.001291s | 0.001223s | byte equality observed |
| test1u.test | 10 | 0.001280s | 0.001263s | 0.001250s | byte equality observed |
| test2.test | 10 | 0.001285s | 0.001335s | 0.001284s | byte equality observed |
| test2u.test | 10 | 0.001301s | 0.001319s | 0.001275s | byte equality observed |
| test3.test | 10 | 0.001293s | 0.001312s | 0.001271s | byte equality observed |
| test3u.test | 10 | 0.001298s | 0.001315s | 0.001277s | byte equality observed |
| test4.test | 10 | 0.001270s | 0.001319s | 0.001265s | byte equality observed |
| test4u.test | 10 | 0.001279s | 0.001275s | 0.001263s | byte equality observed |
| test5.test | 10 | 0.001301s | 0.001287s | 0.001252s | byte equality observed |
| test5u.test | 10 | 0.001319s | 0.001299s | 0.001256s | byte equality observed |
| test6.test | 10 | 0.001277s | 0.001295s | 0.001250s | byte equality observed |
| test6u.test | 10 | 0.001257s | 0.001309s | 0.001224s | byte equality observed |
| test7.test | 10 | 0.001262s | 0.001261s | 0.001251s | byte equality observed |
| test7u.test | 10 | 0.001270s | 0.001286s | 0.001237s | byte equality observed |
| test8.test | 9 | 0.001260s | 0.001293s | 0.001226s | byte equality observed |
| test8u.test | 10 | 0.001259s | 0.001276s | 0.001227s | byte equality observed |
| test9.test | 10 | 0.001258s | 0.001285s | 0.001229s | byte equality observed |
| test9u.test | 9 | 0.001273s | 0.001291s | 0.001258s | byte equality observed |
| test_actions.test | 10 | 0.001502s | 0.001520s | 0.001479s | byte equality observed |
| test_assert.test | 10 | 0.001351s | 0.001302s | 0.001303s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001244s | 0.001268s | 0.001257s | byte equality observed |
| test_cycles.test | 10 | 0.001270s | 0.001260s | 0.001263s | byte equality observed |
| test_dynamic.test | 10 | 0.001302s | 0.001300s | 0.001247s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001325s | 0.001300s | 0.001300s | byte equality observed |
| test_format.test | 10 | 0.001333s | 0.001325s | 0.001297s | byte equality observed |
| test_non_char.test | 10 | 0.001307s | 0.001275s | 0.001247s | byte equality observed |
| test_skip.test | 10 | 0.001254s | 0.001232s | 0.001265s | byte equality observed |
| test_static.test | 10 | 0.001257s | 0.001210s | 0.001231s | byte equality observed |
| test_symbols.test | 10 | 0.001455s | 0.001424s | 0.001421s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
