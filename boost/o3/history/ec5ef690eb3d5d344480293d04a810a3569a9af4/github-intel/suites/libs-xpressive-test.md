# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.490778 | 22.538403 | 16.493272 | 0.014226 | 0.016677 | 0.011875 |
| regress_u.test | RUN | 3.626753 | 23.368510 | 16.906781 | 0.014116 | 0.017167 | 0.012189 |
| c_traits.test | RUN | 3.485219 | 22.205917 | 16.081988 | 0.010214 | 0.013690 | 0.009942 |
| c_traits_u.test | RUN | 3.587814 | 22.912118 | 16.715978 | 0.011091 | 0.014401 | 0.010492 |
| test1.test | RUN | 1.293337 | 5.701381 | 5.003987 | 0.002527 | 0.002797 | 0.002529 |
| test2.test | RUN | 1.737781 | 8.184306 | 7.242234 | 0.002646 | 0.002845 | 0.002424 |
| test3.test | RUN | 1.746815 | 8.240106 | 7.321235 | 0.002857 | 0.002843 | 0.002671 |
| test4.test | RUN | 1.483535 | 6.717652 | 6.068387 | 0.002983 | 0.002799 | 0.002644 |
| test5.test | RUN | 1.592653 | 7.325609 | 6.480505 | 0.002669 | 0.002971 | 0.002690 |
| test6.test | RUN | 1.418176 | 6.181240 | 5.575009 | 0.002848 | 0.002824 | 0.002610 |
| test7.test | RUN | 1.370728 | 6.215585 | 5.579219 | 0.002770 | 0.002807 | 0.002649 |
| test8.test | RUN | 1.364153 | 6.045974 | 5.362110 | 0.002556 | 0.002770 | 0.002677 |
| test9.test | RUN | 1.481393 | 6.629974 | 6.146623 | 0.002922 | 0.002834 | 0.002500 |
| test10.test | RUN | 1.435029 | 6.270730 | 5.640589 | 0.002892 | 0.002703 | 0.002742 |
| test11.test | RUN | 1.407051 | 5.981137 | 5.622128 | 0.002614 | 0.002743 | 0.002627 |
| test1u.test | RUN | 1.288801 | 5.622081 | 4.850800 | 0.002856 | 0.002768 | 0.002740 |
| test2u.test | RUN | 1.783569 | 8.421336 | 7.477650 | 0.002989 | 0.002992 | 0.002760 |
| test3u.test | RUN | 1.798921 | 8.684738 | 7.729771 | 0.002969 | 0.003009 | 0.002854 |
| test4u.test | RUN | 1.505969 | 6.652052 | 6.029105 | 0.002759 | 0.002690 | 0.002655 |
| test5u.test | RUN | 1.625538 | 7.420829 | 6.797873 | 0.002941 | 0.002910 | 0.002663 |
| test6u.test | RUN | 1.484989 | 6.180617 | 5.634292 | 0.002912 | 0.002900 | 0.002620 |
| test7u.test | RUN | 1.426365 | 6.441716 | 5.755784 | 0.002859 | 0.002759 | 0.002629 |
| test8u.test | RUN | 1.363857 | 6.016409 | 5.488810 | 0.002703 | 0.002944 | 0.002684 |
| test9u.test | RUN | 1.482232 | 6.548540 | 6.061768 | 0.002844 | 0.002888 | 0.002598 |
| test10u.test | RUN | 1.462897 | 6.117664 | 5.666676 | 0.002846 | 0.002817 | 0.002544 |
| test11u.test | RUN | 1.433158 | 6.151983 | 5.851969 | 0.002854 | 0.002727 | 0.002558 |
| misc1.test | RUN | 2.615470 | 15.515000 | 12.433958 | 0.003568 | 0.003536 | 0.003360 |
| misc2.test | RUN | 2.572243 | 14.777425 | 11.932372 | 0.003429 | 0.003185 | 0.002998 |
| test_format.test | RUN | 2.774744 | 18.029504 | 13.488758 | 0.003014 | 0.002871 | 0.002596 |
| test_cycles.test | RUN | 1.244729 | 5.494195 | 4.655297 | 0.002839 | 0.002726 | 0.002681 |
| test_non_char.test | RUN | 2.270473 | 12.568301 | 10.262831 | 0.003007 | 0.002935 | 0.002571 |
| test_static.test | RUN | 1.127999 | 5.039918 | 4.181340 | 0.002841 | 0.002777 | 0.002602 |
| test_actions.test | RUN | 2.683901 | 14.996997 | 12.587331 | 0.003635 | 0.003514 | 0.003360 |
| test_assert.test | RUN | 1.605826 | 6.582496 | 6.021065 | 0.002867 | 0.003034 | 0.002889 |
| test_assert_with_placeholder.test | RUN | 1.497451 | 6.053946 | 5.369447 | 0.002802 | 0.002641 | 0.002610 |
| test_symbols.test | RUN | 2.816402 | 14.604308 | 14.316210 | 0.003691 | 0.003617 | 0.003479 |
| test_dynamic.test | RUN | 1.871617 | 10.016257 | 8.276839 | 0.002946 | 0.002710 | 0.002750 |
| test_dynamic_grammar.test | RUN | 1.926598 | 10.757503 | 8.479651 | 0.003096 | 0.002980 | 0.002714 |
| test_skip.test | RUN | 2.220513 | 10.684569 | 9.896987 | 0.002966 | 0.002801 | 0.002614 |
| multiple_defs.test | LINK | 3.667389 | 19.740166 | 16.437676 | — | — | — |
| test_basic_regex.test | COMPILE | 0.765724 | 1.654588 | 2.273052 | — | — | — |
| test_match_results.test | COMPILE | 0.521933 | 1.127407 | 1.522240 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.508757 | 1.088010 | 1.576861 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.802918 | 1.746207 | 2.241887 | — | — | — |
| test_regex_constants.test | COMPILE | 0.041531 | 0.071286 | 0.075815 | — | — | — |
| test_regex_error.test | COMPILE | 0.278823 | 0.590303 | 0.809217 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.511290 | 1.079589 | 1.459152 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.735941 | 1.744218 | 2.132221 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.470028 | 1.112748 | 1.303297 | — | — | — |
| test_regex_traits.test | COMPILE | 0.295191 | 0.591083 | 0.795909 | — | — | — |
| test_sub_match.test | COMPILE | 0.244495 | 0.457004 | 0.591938 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.090× | 1.086×, 1.095× | 1.001× |
| clang | 0.951× | 0.950×, 0.952× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.009385s | 0.012644s | 0.008788s | byte equality observed |
| c_traits_u.test | 2 | 0.010065s | 0.013506s | 0.009513s | byte equality observed |
| misc1.test | 9 | 0.002587s | 0.002459s | 0.002576s | byte equality observed |
| misc2.test | 10 | 0.002280s | 0.002144s | 0.002263s | byte equality observed |
| regress.test | 2 | 0.013187s | 0.015040s | 0.010212s | byte equality observed |
| regress_u.test | 2 | 0.013011s | 0.015648s | 0.011511s | byte equality observed |
| test1.test | 10 | 0.002056s | 0.002050s | 0.001946s | byte equality observed |
| test10.test | 10 | 0.002018s | 0.002002s | 0.001985s | byte equality observed |
| test10u.test | 10 | 0.002022s | 0.001996s | 0.001949s | byte equality observed |
| test11.test | 10 | 0.002007s | 0.002001s | 0.001976s | byte equality observed |
| test11u.test | 10 | 0.002042s | 0.001999s | 0.002011s | byte equality observed |
| test1u.test | 8 | 0.002024s | 0.002032s | 0.002008s | byte equality observed |
| test2.test | 9 | 0.002070s | 0.002081s | 0.002050s | byte equality observed |
| test2u.test | 8 | 0.002091s | 0.002105s | 0.002029s | byte equality observed |
| test3.test | 8 | 0.002054s | 0.002138s | 0.002109s | byte equality observed |
| test3u.test | 8 | 0.002092s | 0.002059s | 0.002064s | byte equality observed |
| test4.test | 9 | 0.002075s | 0.002056s | 0.002006s | byte equality observed |
| test4u.test | 10 | 0.002056s | 0.002051s | 0.002053s | byte equality observed |
| test5.test | 10 | 0.002056s | 0.002072s | 0.001975s | byte equality observed |
| test5u.test | 10 | 0.002072s | 0.002084s | 0.002037s | byte equality observed |
| test6.test | 10 | 0.002054s | 0.002014s | 0.001941s | byte equality observed |
| test6u.test | 10 | 0.002013s | 0.002028s | 0.002018s | byte equality observed |
| test7.test | 8 | 0.002054s | 0.002048s | 0.001974s | byte equality observed |
| test7u.test | 9 | 0.001994s | 0.002058s | 0.002030s | byte equality observed |
| test8.test | 10 | 0.002029s | 0.002035s | 0.001992s | byte equality observed |
| test8u.test | 10 | 0.002056s | 0.002060s | 0.001993s | byte equality observed |
| test9.test | 10 | 0.002001s | 0.002026s | 0.002019s | byte equality observed |
| test9u.test | 10 | 0.002036s | 0.002076s | 0.002009s | byte equality observed |
| test_actions.test | 9 | 0.002512s | 0.002521s | 0.002414s | byte equality observed |
| test_assert.test | 10 | 0.002111s | 0.002080s | 0.002086s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002027s | 0.001973s | 0.001942s | byte equality observed |
| test_cycles.test | 10 | 0.002058s | 0.002076s | 0.002017s | byte equality observed |
| test_dynamic.test | 10 | 0.002002s | 0.001992s | 0.001976s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002145s | 0.002123s | 0.002137s | byte equality observed |
| test_format.test | 10 | 0.002127s | 0.002111s | 0.002066s | byte equality observed |
| test_non_char.test | 10 | 0.002106s | 0.002075s | 0.002034s | byte equality observed |
| test_skip.test | 10 | 0.001956s | 0.001950s | 0.001947s | byte equality observed |
| test_static.test | 10 | 0.001877s | 0.001778s | 0.001797s | byte equality observed |
| test_symbols.test | 10 | 0.002171s | 0.002252s | 0.002118s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
