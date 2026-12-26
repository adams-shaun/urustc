# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.699269 | 24.409697 | 20.225676 | 0.016387 | 0.019758 | 0.013702 |
| regress_u.test | RUN | 3.931394 | 24.470308 | 20.188165 | 0.015547 | 0.018933 | 0.013575 |
| c_traits.test | RUN | 3.619706 | 23.448573 | 19.291639 | 0.011386 | 0.015282 | 0.010531 |
| c_traits_u.test | RUN | 3.810719 | 24.389042 | 19.811263 | 0.012248 | 0.018880 | 0.011564 |
| test1.test | RUN | 1.417470 | 6.280643 | 6.284643 | 0.003654 | 0.004197 | 0.003936 |
| test2.test | RUN | 1.881743 | 8.623905 | 8.726339 | 0.003571 | 0.004317 | 0.003471 |
| test3.test | RUN | 1.889799 | 8.688710 | 8.954824 | 0.003534 | 0.004157 | 0.003760 |
| test4.test | RUN | 1.664869 | 7.200716 | 7.509321 | 0.003732 | 0.004048 | 0.003939 |
| test5.test | RUN | 1.749866 | 7.792970 | 8.029000 | 0.003654 | 0.003881 | 0.003900 |
| test6.test | RUN | 1.597515 | 6.574011 | 6.801862 | 0.003736 | 0.004122 | 0.003902 |
| test7.test | RUN | 1.547364 | 6.676156 | 7.017908 | 0.003556 | 0.004117 | 0.003885 |
| test8.test | RUN | 1.500069 | 6.480860 | 6.661824 | 0.003552 | 0.003766 | 0.003980 |
| test9.test | RUN | 1.612976 | 7.102716 | 7.605861 | 0.003588 | 0.003968 | 0.003981 |
| test10.test | RUN | 1.595333 | 6.701984 | 6.983531 | 0.003298 | 0.004066 | 0.004000 |
| test11.test | RUN | 1.553351 | 6.482910 | 6.832993 | 0.003764 | 0.003856 | 0.004040 |
| test1u.test | RUN | 1.440075 | 6.033734 | 6.042864 | 0.003691 | 0.004131 | 0.003732 |
| test2u.test | RUN | 1.936981 | 9.070642 | 9.224490 | 0.003772 | 0.004003 | 0.003856 |
| test3u.test | RUN | 1.903603 | 9.173234 | 9.413026 | 0.003691 | 0.004001 | 0.004226 |
| test4u.test | RUN | 1.687704 | 7.175124 | 7.372335 | 0.003675 | 0.004122 | 0.003418 |
| test5u.test | RUN | 1.764445 | 8.120858 | 8.295918 | 0.003880 | 0.004156 | 0.004029 |
| test6u.test | RUN | 1.675399 | 6.744749 | 7.159338 | 0.003841 | 0.003903 | 0.003718 |
| test7u.test | RUN | 1.592944 | 6.887960 | 7.257005 | 0.003624 | 0.004038 | 0.003718 |
| test8u.test | RUN | 1.498212 | 6.493678 | 6.724148 | 0.003654 | 0.004045 | 0.003957 |
| test9u.test | RUN | 1.657000 | 7.093978 | 7.619613 | 0.003904 | 0.004005 | 0.003785 |
| test10u.test | RUN | 1.653577 | 6.641258 | 7.047360 | 0.003896 | 0.003947 | 0.003972 |
| test11u.test | RUN | 1.652348 | 6.609246 | 7.283388 | 0.004145 | 0.004204 | 0.004116 |
| misc1.test | RUN | 2.944234 | 16.763024 | 15.244068 | 0.005168 | 0.005267 | 0.005272 |
| misc2.test | RUN | 2.858847 | 15.676538 | 14.959676 | 0.004155 | 0.004688 | 0.004832 |
| test_format.test | RUN | 2.976139 | 19.285856 | 16.595197 | 0.004125 | 0.004301 | 0.004244 |
| test_cycles.test | RUN | 1.420076 | 6.117908 | 5.860573 | 0.003739 | 0.004368 | 0.003940 |
| test_non_char.test | RUN | 2.420670 | 13.669762 | 12.596582 | 0.004230 | 0.004266 | 0.004307 |
| test_static.test | RUN | 1.268126 | 5.563587 | 5.280478 | 0.004023 | 0.003776 | 0.003585 |
| test_actions.test | RUN | 2.908212 | 16.040839 | 15.984525 | 0.005386 | 0.005405 | 0.005392 |
| test_assert.test | RUN | 1.774186 | 7.051748 | 7.437073 | 0.004184 | 0.004525 | 0.004510 |
| test_assert_with_placeholder.test | RUN | 1.665461 | 6.439523 | 6.907956 | 0.003741 | 0.003810 | 0.003677 |
| test_symbols.test | RUN | 3.169138 | 15.836613 | 17.868178 | 0.005359 | 0.005379 | 0.005698 |
| test_dynamic.test | RUN | 2.019625 | 10.756687 | 10.158673 | 0.004010 | 0.003893 | 0.003490 |
| test_dynamic_grammar.test | RUN | 2.114747 | 11.251961 | 10.379385 | 0.004141 | 0.004096 | 0.004235 |
| test_skip.test | RUN | 2.469690 | 11.637782 | 12.327252 | 0.004027 | 0.004153 | 0.004154 |
| multiple_defs.test | LINK | 4.029886 | 21.208228 | 20.433480 | — | — | — |
| test_basic_regex.test | COMPILE | 0.909344 | 1.823794 | 2.912868 | — | — | — |
| test_match_results.test | COMPILE | 0.621683 | 1.229071 | 1.940278 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.594639 | 1.257437 | 1.970618 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.896440 | 2.029850 | 2.952901 | — | — | — |
| test_regex_constants.test | COMPILE | 0.052209 | 0.087036 | 0.096041 | — | — | — |
| test_regex_error.test | COMPILE | 0.343231 | 0.692498 | 1.085836 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.610268 | 1.270797 | 1.962209 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.845329 | 1.984291 | 2.659267 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.561528 | 1.244911 | 1.964736 | — | — | — |
| test_regex_traits.test | COMPILE | 0.365738 | 0.684791 | 1.050552 | — | — | — |
| test_sub_match.test | COMPILE | 0.260661 | 0.548041 | 0.502984 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.120× | 1.102×, 1.138× | 1.002× |
| clang | 0.930× | 0.916×, 0.943× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.009930s | 0.014685s | 0.009612s | byte equality observed |
| c_traits_u.test | 2 | 0.011193s | 0.015267s | 0.010214s | byte equality observed |
| misc1.test | 7 | 0.003543s | 0.003424s | 0.003397s | byte equality observed |
| misc2.test | 7 | 0.003086s | 0.002957s | 0.003082s | byte equality observed |
| regress.test | 2 | 0.014193s | 0.017751s | 0.011336s | byte equality observed |
| regress_u.test | 2 | 0.015054s | 0.017604s | 0.012101s | byte equality observed |
| test1.test | 8 | 0.002737s | 0.002696s | 0.002755s | byte equality observed |
| test10.test | 8 | 0.002671s | 0.002601s | 0.002708s | byte equality observed |
| test10u.test | 9 | 0.002695s | 0.002675s | 0.002647s | byte equality observed |
| test11.test | 8 | 0.002654s | 0.002587s | 0.002725s | byte equality observed |
| test11u.test | 9 | 0.002677s | 0.002693s | 0.002587s | byte equality observed |
| test1u.test | 8 | 0.002686s | 0.002727s | 0.002658s | byte equality observed |
| test2.test | 8 | 0.002684s | 0.002811s | 0.002683s | byte equality observed |
| test2u.test | 8 | 0.002734s | 0.002766s | 0.002678s | byte equality observed |
| test3.test | 8 | 0.002803s | 0.002814s | 0.002662s | byte equality observed |
| test3u.test | 8 | 0.002766s | 0.002762s | 0.002730s | byte equality observed |
| test4.test | 8 | 0.002759s | 0.002722s | 0.002631s | byte equality observed |
| test4u.test | 8 | 0.002675s | 0.002677s | 0.002705s | byte equality observed |
| test5.test | 8 | 0.002724s | 0.002733s | 0.002694s | byte equality observed |
| test5u.test | 8 | 0.002723s | 0.002689s | 0.002672s | byte equality observed |
| test6.test | 9 | 0.002685s | 0.002711s | 0.002640s | byte equality observed |
| test6u.test | 8 | 0.002716s | 0.002686s | 0.002658s | byte equality observed |
| test7.test | 8 | 0.002685s | 0.002659s | 0.002675s | byte equality observed |
| test7u.test | 9 | 0.002636s | 0.002719s | 0.002633s | byte equality observed |
| test8.test | 8 | 0.002658s | 0.002643s | 0.002602s | byte equality observed |
| test8u.test | 8 | 0.002699s | 0.002704s | 0.002682s | byte equality observed |
| test9.test | 8 | 0.002737s | 0.002695s | 0.002605s | byte equality observed |
| test9u.test | 8 | 0.002748s | 0.002660s | 0.002613s | byte equality observed |
| test_actions.test | 7 | 0.003622s | 0.003597s | 0.003442s | byte equality observed |
| test_assert.test | 8 | 0.002900s | 0.002925s | 0.002800s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.002688s | 0.002596s | 0.002609s | byte equality observed |
| test_cycles.test | 8 | 0.002716s | 0.002687s | 0.002722s | byte equality observed |
| test_dynamic.test | 8 | 0.002719s | 0.002608s | 0.002625s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002897s | 0.002852s | 0.002831s | byte equality observed |
| test_format.test | 8 | 0.002845s | 0.002761s | 0.002785s | byte equality observed |
| test_non_char.test | 8 | 0.002800s | 0.002726s | 0.002709s | byte equality observed |
| test_skip.test | 7 | 0.002631s | 0.002471s | 0.002647s | byte equality observed |
| test_static.test | 7 | 0.002532s | 0.002445s | 0.002400s | byte equality observed |
| test_symbols.test | 7 | 0.002851s | 0.003137s | 0.002724s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
