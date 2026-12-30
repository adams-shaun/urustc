# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.832913 | 17.667692 | 14.106375 | 0.011620 | 0.013815 | 0.009825 |
| regress_u.test | RUN | 2.975147 | 17.991001 | 14.052854 | 0.010310 | 0.013234 | 0.009943 |
| c_traits.test | RUN | 2.803444 | 17.166898 | 13.420203 | 0.008240 | 0.011500 | 0.008161 |
| c_traits_u.test | RUN | 2.946026 | 18.009031 | 13.933002 | 0.008467 | 0.012367 | 0.008726 |
| test1.test | RUN | 1.054432 | 4.516024 | 4.206049 | 0.003018 | 0.003247 | 0.003152 |
| test2.test | RUN | 1.447959 | 6.368831 | 6.006973 | 0.003019 | 0.003302 | 0.003257 |
| test3.test | RUN | 1.425568 | 6.451999 | 6.115372 | 0.002975 | 0.003294 | 0.003162 |
| test4.test | RUN | 1.232910 | 5.324510 | 5.059034 | 0.003103 | 0.003217 | 0.003133 |
| test5.test | RUN | 1.339200 | 5.667813 | 5.505769 | 0.003016 | 0.003346 | 0.003300 |
| test6.test | RUN | 1.183558 | 4.803647 | 4.691151 | 0.003007 | 0.003260 | 0.003402 |
| test7.test | RUN | 1.142940 | 4.936855 | 4.668826 | 0.002773 | 0.003233 | 0.003192 |
| test8.test | RUN | 1.133878 | 4.764461 | 4.586708 | 0.003103 | 0.003097 | 0.003196 |
| test9.test | RUN | 1.222169 | 5.253012 | 5.164728 | 0.003201 | 0.003486 | 0.002662 |
| test10.test | RUN | 1.196748 | 4.959364 | 4.775579 | 0.002770 | 0.003374 | 0.003080 |
| test11.test | RUN | 1.170915 | 4.709219 | 4.690090 | 0.003028 | 0.002996 | 0.003102 |
| test1u.test | RUN | 1.071516 | 4.442151 | 4.096811 | 0.002907 | 0.003236 | 0.002974 |
| test2u.test | RUN | 1.446252 | 6.686888 | 6.364717 | 0.003154 | 0.003468 | 0.003296 |
| test3u.test | RUN | 1.479119 | 6.889240 | 6.520536 | 0.003351 | 0.003267 | 0.003310 |
| test4u.test | RUN | 1.232837 | 5.146075 | 5.111703 | 0.003396 | 0.003196 | 0.003389 |
| test5u.test | RUN | 1.353998 | 5.791568 | 5.689596 | 0.003243 | 0.003425 | 0.003226 |
| test6u.test | RUN | 1.233878 | 4.975707 | 4.768821 | 0.003089 | 0.003279 | 0.003193 |
| test7u.test | RUN | 1.171948 | 5.182877 | 4.862656 | 0.003290 | 0.003276 | 0.003220 |
| test8u.test | RUN | 1.128119 | 4.705580 | 4.604568 | 0.003392 | 0.003279 | 0.003218 |
| test9u.test | RUN | 1.230618 | 5.146991 | 5.104514 | 0.003040 | 0.003309 | 0.003264 |
| test10u.test | RUN | 1.210521 | 4.892065 | 4.679512 | 0.003138 | 0.003296 | 0.003147 |
| test11u.test | RUN | 1.243702 | 4.926671 | 4.815320 | 0.003335 | 0.003343 | 0.003225 |
| misc1.test | RUN | 2.158210 | 12.209274 | 10.354381 | 0.004144 | 0.004292 | 0.004083 |
| misc2.test | RUN | 2.177343 | 11.638032 | 10.056861 | 0.003581 | 0.003808 | 0.003708 |
| test_format.test | RUN | 2.279480 | 14.098286 | 11.451512 | 0.003347 | 0.003511 | 0.003102 |
| test_cycles.test | RUN | 1.031362 | 4.389763 | 3.884843 | 0.003260 | 0.003294 | 0.002878 |
| test_non_char.test | RUN | 1.862677 | 9.941406 | 8.721664 | 0.003096 | 0.003488 | 0.003266 |
| test_static.test | RUN | 0.940087 | 3.979949 | 3.388894 | 0.003309 | 0.002996 | 0.003179 |
| test_actions.test | RUN | 2.212506 | 11.930587 | 10.958125 | 0.004447 | 0.004373 | 0.004395 |
| test_assert.test | RUN | 1.345922 | 5.154409 | 5.146425 | 0.003178 | 0.006759 | 0.003159 |
| test_assert_with_placeholder.test | RUN | 1.237940 | 4.774683 | 4.507666 | 0.003159 | 0.003141 | 0.002858 |
| test_symbols.test | RUN | 2.324285 | 11.640851 | 11.900462 | 0.004557 | 0.004683 | 0.004511 |
| test_dynamic.test | RUN | 1.530435 | 7.887554 | 6.939528 | 0.003319 | 0.003135 | 0.002977 |
| test_dynamic_grammar.test | RUN | 1.593586 | 8.506153 | 7.085979 | 0.003306 | 0.003670 | 0.003480 |
| test_skip.test | RUN | 1.818491 | 8.562826 | 8.324415 | 0.003212 | 0.003220 | 0.003266 |
| multiple_defs.test | LINK | 3.005811 | 15.619049 | 13.833076 | — | — | — |
| test_basic_regex.test | COMPILE | 0.669427 | 1.348488 | 1.924416 | — | — | — |
| test_match_results.test | COMPILE | 0.447321 | 0.923824 | 1.332348 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.433112 | 0.921296 | 1.311085 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.655240 | 1.484784 | 1.926548 | — | — | — |
| test_regex_constants.test | COMPILE | 0.039704 | 0.064111 | 0.066430 | — | — | — |
| test_regex_error.test | COMPILE | 0.253523 | 0.494848 | 0.695951 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.431075 | 0.903320 | 1.252900 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.647449 | 1.414362 | 1.694288 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.413700 | 0.876382 | 1.210857 | — | — | — |
| test_regex_traits.test | COMPILE | 0.254920 | 0.478993 | 0.651334 | — | — | — |
| test_sub_match.test | COMPILE | 0.189477 | 0.308937 | 0.313301 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.121× | 1.131×, 1.112× | 0.996× |
| clang | 0.954× | 0.946×, 0.963× | 0.987× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.007111s | 0.010286s | 0.006680s | byte equality observed |
| c_traits_u.test | 3 | 0.007594s | 0.010605s | 0.007051s | byte equality observed |
| misc1.test | 8 | 0.002683s | 0.002666s | 0.002592s | byte equality observed |
| misc2.test | 9 | 0.002350s | 0.002296s | 0.002305s | byte equality observed |
| regress.test | 3 | 0.009195s | 0.011261s | 0.008053s | byte equality observed |
| regress_u.test | 3 | 0.009025s | 0.011787s | 0.008470s | byte equality observed |
| test1.test | 10 | 0.002122s | 0.002068s | 0.002050s | byte equality observed |
| test10.test | 10 | 0.002070s | 0.002038s | 0.002010s | byte equality observed |
| test10u.test | 10 | 0.002062s | 0.002016s | 0.001994s | byte equality observed |
| test11.test | 10 | 0.002052s | 0.002016s | 0.002000s | byte equality observed |
| test11u.test | 10 | 0.002042s | 0.002059s | 0.002032s | byte equality observed |
| test1u.test | 10 | 0.002062s | 0.002092s | 0.002017s | byte equality observed |
| test2.test | 9 | 0.002085s | 0.002135s | 0.002071s | byte equality observed |
| test2u.test | 9 | 0.002083s | 0.002140s | 0.002039s | byte equality observed |
| test3.test | 10 | 0.002075s | 0.002159s | 0.002077s | byte equality observed |
| test3u.test | 10 | 0.002090s | 0.002160s | 0.002072s | byte equality observed |
| test4.test | 10 | 0.002071s | 0.002030s | 0.002036s | byte equality observed |
| test4u.test | 10 | 0.002061s | 0.002056s | 0.002010s | byte equality observed |
| test5.test | 10 | 0.002095s | 0.002092s | 0.002037s | byte equality observed |
| test5u.test | 10 | 0.002088s | 0.002082s | 0.002031s | byte equality observed |
| test6.test | 10 | 0.002090s | 0.002050s | 0.001989s | byte equality observed |
| test6u.test | 10 | 0.002045s | 0.002087s | 0.002014s | byte equality observed |
| test7.test | 10 | 0.002040s | 0.002073s | 0.001989s | byte equality observed |
| test7u.test | 10 | 0.002039s | 0.002099s | 0.001997s | byte equality observed |
| test8.test | 10 | 0.002039s | 0.002057s | 0.002006s | byte equality observed |
| test8u.test | 10 | 0.002038s | 0.002077s | 0.002001s | byte equality observed |
| test9.test | 10 | 0.002052s | 0.002067s | 0.002001s | byte equality observed |
| test9u.test | 10 | 0.002051s | 0.002048s | 0.002026s | byte equality observed |
| test_actions.test | 8 | 0.002657s | 0.002748s | 0.002658s | byte equality observed |
| test_assert.test | 9 | 0.002189s | 0.002201s | 0.002183s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002031s | 0.002017s | 0.001986s | byte equality observed |
| test_cycles.test | 10 | 0.002066s | 0.002041s | 0.002023s | byte equality observed |
| test_dynamic.test | 10 | 0.002061s | 0.002005s | 0.002024s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002196s | 0.002193s | 0.002173s | byte equality observed |
| test_format.test | 10 | 0.002128s | 0.002120s | 0.002080s | byte equality observed |
| test_non_char.test | 10 | 0.002133s | 0.002115s | 0.002072s | byte equality observed |
| test_skip.test | 10 | 0.001996s | 0.001961s | 0.001996s | byte equality observed |
| test_static.test | 7 | 0.001953s | 0.001906s | 0.002008s | byte equality observed |
| test_symbols.test | 8 | 0.002408s | 0.002427s | 0.002386s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
