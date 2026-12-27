# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.598733 | 23.309819 | 19.520540 | 0.015207 | 0.019430 | 0.013501 |
| regress_u.test | RUN | 3.778361 | 23.911721 | 19.655750 | 0.014471 | 0.018157 | 0.013755 |
| c_traits.test | RUN | 3.490219 | 23.091680 | 18.908448 | 0.011095 | 0.015787 | 0.011189 |
| c_traits_u.test | RUN | 3.734899 | 23.741602 | 19.452212 | 0.011842 | 0.018146 | 0.012144 |
| test1.test | RUN | 1.392259 | 6.111291 | 6.073685 | 0.003867 | 0.003711 | 0.003646 |
| test2.test | RUN | 1.858573 | 8.476892 | 8.803650 | 0.003720 | 0.003992 | 0.003793 |
| test3.test | RUN | 1.858788 | 8.502378 | 8.763338 | 0.003967 | 0.003873 | 0.003741 |
| test4.test | RUN | 1.653581 | 7.061912 | 7.390738 | 0.003500 | 0.003936 | 0.003883 |
| test5.test | RUN | 1.740395 | 7.584058 | 7.740335 | 0.003709 | 0.004084 | 0.003558 |
| test6.test | RUN | 1.560320 | 6.348070 | 6.787336 | 0.003771 | 0.004017 | 0.003817 |
| test7.test | RUN | 1.524080 | 6.545005 | 6.746673 | 0.003605 | 0.003746 | 0.003652 |
| test8.test | RUN | 1.501534 | 6.346570 | 6.445720 | 0.003438 | 0.003657 | 0.003737 |
| test9.test | RUN | 1.635538 | 6.887083 | 7.394073 | 0.003768 | 0.004087 | 0.003483 |
| test10.test | RUN | 1.614078 | 6.584043 | 6.798692 | 0.003123 | 0.003909 | 0.003690 |
| test11.test | RUN | 1.554785 | 6.211676 | 6.807051 | 0.003466 | 0.003403 | 0.003673 |
| test1u.test | RUN | 1.458006 | 5.845012 | 6.013223 | 0.003469 | 0.003718 | 0.003751 |
| test2u.test | RUN | 1.942112 | 8.871662 | 9.039174 | 0.003911 | 0.003982 | 0.003922 |
| test3u.test | RUN | 1.927298 | 9.057186 | 9.284448 | 0.003713 | 0.003724 | 0.003993 |
| test4u.test | RUN | 1.683850 | 6.898810 | 7.439608 | 0.003877 | 0.003763 | 0.003599 |
| test5u.test | RUN | 1.761425 | 7.704292 | 8.147609 | 0.003298 | 0.004060 | 0.004106 |
| test6u.test | RUN | 1.678054 | 6.485146 | 6.894893 | 0.003858 | 0.003801 | 0.003744 |
| test7u.test | RUN | 1.603636 | 6.797344 | 7.016492 | 0.003263 | 0.004010 | 0.003842 |
| test8u.test | RUN | 1.525661 | 6.343725 | 6.576168 | 0.003620 | 0.003803 | 0.003714 |
| test9u.test | RUN | 1.651727 | 6.758075 | 7.387491 | 0.004059 | 0.003913 | 0.003792 |
| test10u.test | RUN | 1.628810 | 6.535373 | 6.836867 | 0.003621 | 0.003769 | 0.003506 |
| test11u.test | RUN | 1.664367 | 6.517277 | 7.154445 | 0.004047 | 0.003595 | 0.003967 |
| misc1.test | RUN | 2.897186 | 15.883469 | 14.635454 | 0.004782 | 0.005330 | 0.005207 |
| misc2.test | RUN | 2.846542 | 15.132750 | 14.121706 | 0.004460 | 0.004719 | 0.004380 |
| test_format.test | RUN | 2.970442 | 18.580699 | 16.002238 | 0.004023 | 0.004042 | 0.004003 |
| test_cycles.test | RUN | 1.402336 | 5.870855 | 5.613688 | 0.003607 | 0.003912 | 0.003791 |
| test_non_char.test | RUN | 2.485101 | 13.245012 | 12.179111 | 0.004271 | 0.004233 | 0.004095 |
| test_static.test | RUN | 1.334188 | 5.382521 | 5.133049 | 0.003815 | 0.003794 | 0.003564 |
| test_actions.test | RUN | 2.946144 | 15.815845 | 14.883133 | 0.005344 | 0.005593 | 0.005453 |
| test_assert.test | RUN | 1.827926 | 6.968762 | 7.168534 | 0.004105 | 0.003789 | 0.004286 |
| test_assert_with_placeholder.test | RUN | 1.731058 | 6.356688 | 6.591740 | 0.003799 | 0.003796 | 0.003746 |
| test_symbols.test | RUN | 3.256958 | 15.666337 | 16.883427 | 0.005267 | 0.005547 | 0.005601 |
| test_dynamic.test | RUN | 2.115791 | 10.558095 | 9.623778 | 0.003953 | 0.003575 | 0.003708 |
| test_dynamic_grammar.test | RUN | 2.087685 | 11.118215 | 10.283115 | 0.004227 | 0.003857 | 0.004108 |
| test_skip.test | RUN | 2.464343 | 11.538905 | 11.864740 | 0.004024 | 0.004004 | 0.003203 |
| multiple_defs.test | LINK | 4.053880 | 20.513195 | 19.247613 | — | — | — |
| test_basic_regex.test | COMPILE | 0.937580 | 1.809186 | 2.902015 | — | — | — |
| test_match_results.test | COMPILE | 0.617755 | 1.256673 | 1.809410 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.600286 | 1.217276 | 1.927041 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.907831 | 1.864529 | 2.825191 | — | — | — |
| test_regex_constants.test | COMPILE | 0.052491 | 0.078244 | 0.093399 | — | — | — |
| test_regex_error.test | COMPILE | 0.347437 | 0.632778 | 1.049634 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.596189 | 1.169458 | 1.902396 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.897144 | 1.880585 | 2.682775 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.578751 | 1.243213 | 1.660914 | — | — | — |
| test_regex_traits.test | COMPILE | 0.371363 | 0.670616 | 1.049585 | — | — | — |
| test_sub_match.test | COMPILE | 0.230659 | 0.535101 | 0.765219 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.109× | 1.098×, 1.120× | 1.009× |
| clang | 0.936× | 0.927×, 0.945× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.010181s | 0.015146s | 0.009490s | byte equality observed |
| c_traits_u.test | 2 | 0.011134s | 0.015396s | 0.010180s | byte equality observed |
| misc1.test | 7 | 0.003464s | 0.003278s | 0.003310s | byte equality observed |
| misc2.test | 8 | 0.003056s | 0.002874s | 0.002887s | byte equality observed |
| regress.test | 2 | 0.013625s | 0.017056s | 0.011543s | byte equality observed |
| regress_u.test | 2 | 0.014475s | 0.017599s | 0.011875s | byte equality observed |
| test1.test | 9 | 0.002615s | 0.002629s | 0.002599s | byte equality observed |
| test10.test | 9 | 0.002596s | 0.002562s | 0.002589s | byte equality observed |
| test10u.test | 7 | 0.002669s | 0.002655s | 0.002573s | byte equality observed |
| test11.test | 9 | 0.002623s | 0.002594s | 0.002512s | byte equality observed |
| test11u.test | 9 | 0.002621s | 0.002626s | 0.002512s | byte equality observed |
| test1u.test | 9 | 0.002642s | 0.002695s | 0.002614s | byte equality observed |
| test2.test | 8 | 0.002719s | 0.002768s | 0.002602s | byte equality observed |
| test2u.test | 8 | 0.002693s | 0.002697s | 0.002664s | byte equality observed |
| test3.test | 8 | 0.002670s | 0.002725s | 0.002607s | byte equality observed |
| test3u.test | 8 | 0.002684s | 0.002739s | 0.002636s | byte equality observed |
| test4.test | 9 | 0.002646s | 0.002652s | 0.002611s | byte equality observed |
| test4u.test | 9 | 0.002663s | 0.002570s | 0.002598s | byte equality observed |
| test5.test | 8 | 0.002628s | 0.002712s | 0.002613s | byte equality observed |
| test5u.test | 9 | 0.002698s | 0.002712s | 0.002553s | byte equality observed |
| test6.test | 9 | 0.002610s | 0.002677s | 0.002635s | byte equality observed |
| test6u.test | 9 | 0.002683s | 0.002627s | 0.002653s | byte equality observed |
| test7.test | 8 | 0.002632s | 0.002688s | 0.002530s | byte equality observed |
| test7u.test | 9 | 0.002706s | 0.002657s | 0.002638s | byte equality observed |
| test8.test | 8 | 0.002606s | 0.002640s | 0.002558s | byte equality observed |
| test8u.test | 9 | 0.002662s | 0.002645s | 0.002560s | byte equality observed |
| test9.test | 8 | 0.002640s | 0.002648s | 0.002568s | byte equality observed |
| test9u.test | 9 | 0.002652s | 0.002657s | 0.002619s | byte equality observed |
| test_actions.test | 7 | 0.003438s | 0.003480s | 0.003347s | byte equality observed |
| test_assert.test | 8 | 0.002838s | 0.002840s | 0.002785s | byte equality observed |
| test_assert_with_placeholder.test | 8 | 0.002595s | 0.002615s | 0.002595s | byte equality observed |
| test_cycles.test | 9 | 0.002648s | 0.002689s | 0.002558s | byte equality observed |
| test_dynamic.test | 8 | 0.002657s | 0.002528s | 0.002612s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002833s | 0.002822s | 0.002778s | byte equality observed |
| test_format.test | 8 | 0.002762s | 0.002684s | 0.002632s | byte equality observed |
| test_non_char.test | 8 | 0.002784s | 0.002719s | 0.002661s | byte equality observed |
| test_skip.test | 8 | 0.002589s | 0.002610s | 0.002536s | byte equality observed |
| test_static.test | 9 | 0.002334s | 0.002264s | 0.002391s | byte equality observed |
| test_symbols.test | 7 | 0.003132s | 0.003237s | 0.003174s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
