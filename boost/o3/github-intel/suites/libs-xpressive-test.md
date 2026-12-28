# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.428188 | 16.806395 | 12.415754 | 0.008768 | 0.010392 | 0.008150 |
| regress_u.test | RUN | 2.570348 | 17.307286 | 12.688792 | 0.009247 | 0.010835 | 0.008665 |
| c_traits.test | RUN | 2.429854 | 16.688412 | 12.139415 | 0.007255 | 0.008854 | 0.006972 |
| c_traits_u.test | RUN | 2.579780 | 17.287061 | 12.618077 | 0.007919 | 0.009801 | 0.007676 |
| test1.test | RUN | 0.858458 | 4.088369 | 3.549536 | 0.002203 | 0.002306 | 0.002255 |
| test2.test | RUN | 1.169557 | 6.050091 | 5.276399 | 0.002195 | 0.002366 | 0.002323 |
| test3.test | RUN | 1.178966 | 6.022294 | 5.412188 | 0.002203 | 0.002292 | 0.002231 |
| test4.test | RUN | 1.018485 | 4.868454 | 4.382751 | 0.001995 | 0.002178 | 0.002252 |
| test5.test | RUN | 1.072082 | 5.254296 | 4.644173 | 0.002014 | 0.002352 | 0.002222 |
| test6.test | RUN | 0.955102 | 4.386752 | 3.934378 | 0.002039 | 0.002135 | 0.002257 |
| test7.test | RUN | 0.929464 | 4.541074 | 4.053091 | 0.002077 | 0.002260 | 0.002263 |
| test8.test | RUN | 0.913882 | 4.445382 | 3.957649 | 0.001972 | 0.002197 | 0.002277 |
| test9.test | RUN | 1.014237 | 4.715101 | 4.323839 | 0.001957 | 0.002135 | 0.002088 |
| test10.test | RUN | 0.977998 | 4.509359 | 3.975491 | 0.001911 | 0.002006 | 0.002211 |
| test11.test | RUN | 0.953845 | 4.391439 | 3.981230 | 0.002080 | 0.002136 | 0.001754 |
| test1u.test | RUN | 0.849385 | 4.125432 | 3.474778 | 0.002362 | 0.002360 | 0.002359 |
| test2u.test | RUN | 1.183848 | 6.068366 | 5.339919 | 0.002168 | 0.002461 | 0.002201 |
| test3u.test | RUN | 1.178097 | 6.243872 | 5.490939 | 0.002014 | 0.002204 | 0.002314 |
| test4u.test | RUN | 1.023080 | 4.903533 | 4.406439 | 0.002359 | 0.002384 | 0.002402 |
| test5u.test | RUN | 1.092272 | 5.401186 | 4.925813 | 0.002089 | 0.002357 | 0.002322 |
| test6u.test | RUN | 0.973559 | 4.532172 | 3.996298 | 0.002013 | 0.002441 | 0.002136 |
| test7u.test | RUN | 0.957148 | 4.710696 | 4.111265 | 0.002055 | 0.002402 | 0.002291 |
| test8u.test | RUN | 0.893760 | 4.410226 | 3.881412 | 0.001962 | 0.002195 | 0.002271 |
| test9u.test | RUN | 0.996508 | 4.713315 | 4.421238 | 0.002162 | 0.002376 | 0.002436 |
| test10u.test | RUN | 0.972265 | 4.496133 | 3.960808 | 0.002069 | 0.002091 | 0.002071 |
| test11u.test | RUN | 0.974112 | 4.467143 | 4.136858 | 0.002247 | 0.002248 | 0.002310 |
| misc1.test | RUN | 1.845267 | 11.711225 | 9.268454 | 0.002805 | 0.002722 | 0.002949 |
| misc2.test | RUN | 1.808997 | 11.028860 | 8.961705 | 0.002110 | 0.002456 | 0.002459 |
| test_format.test | RUN | 1.927671 | 13.511810 | 10.326134 | 0.002206 | 0.002242 | 0.002282 |
| test_cycles.test | RUN | 0.823971 | 3.955013 | 3.231655 | 0.002012 | 0.002202 | 0.002256 |
| test_non_char.test | RUN | 1.577920 | 9.421326 | 7.693902 | 0.002205 | 0.002395 | 0.002303 |
| test_static.test | RUN | 0.763416 | 3.666085 | 2.858147 | 0.002094 | 0.002108 | 0.002222 |
| test_actions.test | RUN | 1.904585 | 11.280261 | 9.415301 | 0.002663 | 0.002839 | 0.002966 |
| test_assert.test | RUN | 1.077588 | 4.749787 | 4.254095 | 0.002253 | 0.002157 | 0.002203 |
| test_assert_with_placeholder.test | RUN | 1.017681 | 4.388688 | 3.818645 | 0.002001 | 0.002162 | 0.001575 |
| test_symbols.test | RUN | 1.981749 | 10.854696 | 10.449918 | 0.002646 | 0.002894 | 0.002696 |
| test_dynamic.test | RUN | 1.276562 | 7.432578 | 6.030877 | 0.002035 | 0.002025 | 0.002216 |
| test_dynamic_grammar.test | RUN | 1.317600 | 7.955319 | 6.464782 | 0.002321 | 0.002290 | 0.002346 |
| test_skip.test | RUN | 1.532400 | 8.065864 | 7.428892 | 0.002244 | 0.002242 | 0.002058 |
| multiple_defs.test | LINK | 2.554775 | 14.591063 | 12.309179 | — | — | — |
| test_basic_regex.test | COMPILE | 0.492501 | 1.107087 | 1.508416 | — | — | — |
| test_match_results.test | COMPILE | 0.330405 | 0.751197 | 1.044026 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.329022 | 0.755429 | 1.041782 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.494840 | 1.231609 | 1.530492 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027312 | 0.049095 | 0.054426 | — | — | — |
| test_regex_error.test | COMPILE | 0.182682 | 0.398666 | 0.561605 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.328414 | 0.741473 | 0.976226 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.479369 | 1.234217 | 1.408493 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.329525 | 0.753723 | 0.981512 | — | — | — |
| test_regex_traits.test | COMPILE | 0.189879 | 0.407642 | 0.489796 | — | — | — |
| test_sub_match.test | COMPILE | 0.158526 | 0.279531 | 0.340476 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.091× | 1.085×, 1.097× | 1.003× |
| clang | 0.969× | 0.971×, 0.967× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004839s | 0.006504s | 0.004864s | byte equality observed |
| c_traits_u.test | 3 | 0.005202s | 0.006736s | 0.005110s | byte equality observed |
| misc1.test | 10 | 0.001534s | 0.001521s | 0.001476s | byte equality observed |
| misc2.test | 10 | 0.001382s | 0.001416s | 0.001368s | byte equality observed |
| regress.test | 3 | 0.005962s | 0.007265s | 0.005364s | byte equality observed |
| regress_u.test | 3 | 0.005941s | 0.007599s | 0.005751s | byte equality observed |
| test1.test | 10 | 0.001309s | 0.001303s | 0.001252s | byte equality observed |
| test10.test | 10 | 0.001262s | 0.001281s | 0.001246s | byte equality observed |
| test10u.test | 10 | 0.001279s | 0.001257s | 0.001234s | byte equality observed |
| test11.test | 10 | 0.001287s | 0.001249s | 0.001225s | byte equality observed |
| test11u.test | 10 | 0.001295s | 0.001294s | 0.001251s | byte equality observed |
| test1u.test | 10 | 0.001263s | 0.001257s | 0.001243s | byte equality observed |
| test2.test | 10 | 0.001301s | 0.001342s | 0.001289s | byte equality observed |
| test2u.test | 8 | 0.001318s | 0.001311s | 0.001284s | byte equality observed |
| test3.test | 10 | 0.001305s | 0.001326s | 0.001282s | byte equality observed |
| test3u.test | 10 | 0.001339s | 0.001335s | 0.001290s | byte equality observed |
| test4.test | 10 | 0.001269s | 0.001313s | 0.001269s | byte equality observed |
| test4u.test | 10 | 0.001292s | 0.001331s | 0.001253s | byte equality observed |
| test5.test | 10 | 0.001302s | 0.001311s | 0.001246s | byte equality observed |
| test5u.test | 10 | 0.001302s | 0.001336s | 0.001273s | byte equality observed |
| test6.test | 10 | 0.001303s | 0.001327s | 0.001275s | byte equality observed |
| test6u.test | 10 | 0.001286s | 0.001292s | 0.001254s | byte equality observed |
| test7.test | 10 | 0.001289s | 0.001272s | 0.001250s | byte equality observed |
| test7u.test | 10 | 0.001293s | 0.001292s | 0.001266s | byte equality observed |
| test8.test | 10 | 0.001271s | 0.001262s | 0.001232s | byte equality observed |
| test8u.test | 10 | 0.001260s | 0.001287s | 0.001246s | byte equality observed |
| test9.test | 10 | 0.001291s | 0.001294s | 0.001261s | byte equality observed |
| test9u.test | 10 | 0.001285s | 0.001299s | 0.001236s | byte equality observed |
| test_actions.test | 10 | 0.001514s | 0.001533s | 0.001471s | byte equality observed |
| test_assert.test | 10 | 0.001340s | 0.001337s | 0.001291s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001271s | 0.001280s | 0.001224s | byte equality observed |
| test_cycles.test | 10 | 0.001285s | 0.001287s | 0.001270s | byte equality observed |
| test_dynamic.test | 10 | 0.001283s | 0.001253s | 0.001257s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001330s | 0.001350s | 0.001300s | byte equality observed |
| test_format.test | 10 | 0.001341s | 0.001323s | 0.001300s | byte equality observed |
| test_non_char.test | 10 | 0.001293s | 0.001276s | 0.001249s | byte equality observed |
| test_skip.test | 10 | 0.001262s | 0.001258s | 0.001237s | byte equality observed |
| test_static.test | 9 | 0.001279s | 0.001223s | 0.001207s | byte equality observed |
| test_symbols.test | 10 | 0.001451s | 0.001450s | 0.001420s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
