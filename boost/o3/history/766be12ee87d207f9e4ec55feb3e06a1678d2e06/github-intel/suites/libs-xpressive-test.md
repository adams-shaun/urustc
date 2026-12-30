# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.587838 | 22.939062 | 16.723641 | 0.013262 | 0.014493 | 0.011455 |
| regress_u.test | RUN | 3.768135 | 23.635301 | 17.004406 | 0.013431 | 0.015025 | 0.012231 |
| c_traits.test | RUN | 3.558032 | 22.640898 | 16.258220 | 0.009794 | 0.012368 | 0.009632 |
| c_traits_u.test | RUN | 3.715243 | 23.493897 | 16.869221 | 0.010861 | 0.016069 | 0.010477 |
| test1.test | RUN | 1.271177 | 5.712366 | 4.969721 | 0.002854 | 0.003056 | 0.002914 |
| test2.test | RUN | 1.705854 | 8.217514 | 7.152793 | 0.002828 | 0.003036 | 0.003020 |
| test3.test | RUN | 1.751688 | 8.323019 | 7.242579 | 0.003029 | 0.003122 | 0.002952 |
| test4.test | RUN | 1.505803 | 6.704387 | 5.877713 | 0.003017 | 0.003099 | 0.002843 |
| test5.test | RUN | 1.582833 | 7.393814 | 6.399113 | 0.002941 | 0.003120 | 0.002912 |
| test6.test | RUN | 1.410756 | 6.121513 | 5.371316 | 0.002654 | 0.002929 | 0.002927 |
| test7.test | RUN | 1.372548 | 6.266437 | 5.440750 | 0.002729 | 0.002990 | 0.003045 |
| test8.test | RUN | 1.346086 | 6.059235 | 5.242744 | 0.002775 | 0.003275 | 0.002946 |
| test9.test | RUN | 1.472178 | 6.612567 | 6.019948 | 0.003072 | 0.003047 | 0.002741 |
| test10.test | RUN | 1.457122 | 6.173365 | 5.503729 | 0.002763 | 0.002919 | 0.002746 |
| test11.test | RUN | 1.393008 | 6.033337 | 5.441189 | 0.002990 | 0.002990 | 0.002965 |
| test1u.test | RUN | 1.259064 | 5.654539 | 4.698011 | 0.003037 | 0.003123 | 0.002650 |
| test2u.test | RUN | 1.775618 | 8.450023 | 7.434392 | 0.003000 | 0.003037 | 0.003148 |
| test3u.test | RUN | 1.787038 | 8.689097 | 7.616175 | 0.002871 | 0.003136 | 0.003150 |
| test4u.test | RUN | 1.513317 | 6.700608 | 5.956486 | 0.003123 | 0.003197 | 0.002908 |
| test5u.test | RUN | 1.619020 | 7.402721 | 6.673589 | 0.002884 | 0.003202 | 0.003054 |
| test6u.test | RUN | 1.483380 | 6.209656 | 5.572904 | 0.003040 | 0.003178 | 0.003202 |
| test7u.test | RUN | 1.402752 | 6.502974 | 5.700468 | 0.003140 | 0.003061 | 0.003050 |
| test8u.test | RUN | 1.358842 | 6.051095 | 5.292400 | 0.002851 | 0.003064 | 0.002825 |
| test9u.test | RUN | 1.479542 | 6.575200 | 5.968178 | 0.003170 | 0.003185 | 0.003125 |
| test10u.test | RUN | 1.440232 | 6.175560 | 5.515344 | 0.003052 | 0.003146 | 0.003017 |
| test11u.test | RUN | 1.488976 | 6.188463 | 5.722599 | 0.002861 | 0.003171 | 0.002871 |
| misc1.test | RUN | 2.657930 | 15.914799 | 12.536013 | 0.003378 | 0.003606 | 0.003647 |
| misc2.test | RUN | 2.643882 | 14.884512 | 12.073608 | 0.003394 | 0.003202 | 0.003146 |
| test_format.test | RUN | 2.780912 | 18.482856 | 13.831911 | 0.003263 | 0.003181 | 0.003054 |
| test_cycles.test | RUN | 1.215903 | 5.548565 | 4.484586 | 0.003156 | 0.003100 | 0.002953 |
| test_non_char.test | RUN | 2.291127 | 12.731488 | 10.351348 | 0.003253 | 0.003309 | 0.003065 |
| test_static.test | RUN | 1.111197 | 4.977178 | 4.025126 | 0.002932 | 0.003053 | 0.002896 |
| test_actions.test | RUN | 2.712928 | 15.214657 | 12.593855 | 0.003808 | 0.003879 | 0.003518 |
| test_assert.test | RUN | 1.592806 | 6.556668 | 5.835229 | 0.002967 | 0.003146 | 0.003111 |
| test_assert_with_placeholder.test | RUN | 1.468430 | 5.944802 | 5.187354 | 0.002747 | 0.002819 | 0.002825 |
| test_symbols.test | RUN | 2.853440 | 14.888424 | 14.093974 | 0.003928 | 0.003586 | 0.003784 |
| test_dynamic.test | RUN | 1.874896 | 10.174693 | 8.276486 | 0.003044 | 0.003046 | 0.002969 |
| test_dynamic_grammar.test | RUN | 1.950149 | 10.786642 | 8.499796 | 0.003159 | 0.003215 | 0.003062 |
| test_skip.test | RUN | 2.248768 | 10.809018 | 9.777371 | 0.003068 | 0.003109 | 0.002891 |
| multiple_defs.test | LINK | 3.717520 | 19.597358 | 16.567699 | — | — | — |
| test_basic_regex.test | COMPILE | 0.730629 | 1.574868 | 2.072999 | — | — | — |
| test_match_results.test | COMPILE | 0.484838 | 1.108719 | 1.452871 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.501003 | 1.083405 | 1.412246 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.759014 | 1.733233 | 2.101441 | — | — | — |
| test_regex_constants.test | COMPILE | 0.040262 | 0.071649 | 0.068912 | — | — | — |
| test_regex_error.test | COMPILE | 0.272600 | 0.579959 | 0.752690 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.494411 | 1.094043 | 1.340860 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.713834 | 1.726427 | 1.767966 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.475908 | 1.095889 | 1.269294 | — | — | — |
| test_regex_traits.test | COMPILE | 0.274147 | 0.579914 | 0.710120 | — | — | — |
| test_sub_match.test | COMPILE | 0.237701 | 0.471087 | 0.547244 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.070× | 1.073×, 1.068× | 1.002× |
| clang | 0.971× | 0.958×, 0.984× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.008659s | 0.011017s | 0.008857s | byte equality observed |
| c_traits_u.test | 3 | 0.009523s | 0.011523s | 0.009240s | byte equality observed |
| misc1.test | 9 | 0.002574s | 0.002556s | 0.002558s | byte equality observed |
| misc2.test | 10 | 0.002325s | 0.002283s | 0.002294s | byte equality observed |
| regress.test | 2 | 0.011705s | 0.013379s | 0.010214s | byte equality observed |
| regress_u.test | 2 | 0.011925s | 0.013662s | 0.010578s | byte equality observed |
| test1.test | 9 | 0.002141s | 0.002071s | 0.002056s | byte equality observed |
| test10.test | 8 | 0.002093s | 0.002024s | 0.001993s | byte equality observed |
| test10u.test | 9 | 0.002086s | 0.002102s | 0.002019s | byte equality observed |
| test11.test | 10 | 0.002098s | 0.002112s | 0.002050s | byte equality observed |
| test11u.test | 10 | 0.002048s | 0.002079s | 0.002045s | byte equality observed |
| test1u.test | 10 | 0.002057s | 0.002092s | 0.002040s | byte equality observed |
| test2.test | 10 | 0.002146s | 0.002166s | 0.002073s | byte equality observed |
| test2u.test | 9 | 0.002184s | 0.002226s | 0.002119s | byte equality observed |
| test3.test | 10 | 0.002150s | 0.002176s | 0.002112s | byte equality observed |
| test3u.test | 10 | 0.002124s | 0.002198s | 0.002147s | byte equality observed |
| test4.test | 10 | 0.002107s | 0.002123s | 0.002032s | byte equality observed |
| test4u.test | 10 | 0.002087s | 0.002148s | 0.002062s | byte equality observed |
| test5.test | 10 | 0.002126s | 0.002106s | 0.002073s | byte equality observed |
| test5u.test | 10 | 0.002112s | 0.002145s | 0.002103s | byte equality observed |
| test6.test | 10 | 0.002099s | 0.002094s | 0.002028s | byte equality observed |
| test6u.test | 10 | 0.002106s | 0.002106s | 0.002059s | byte equality observed |
| test7.test | 10 | 0.002084s | 0.002143s | 0.002056s | byte equality observed |
| test7u.test | 9 | 0.002104s | 0.002104s | 0.002053s | byte equality observed |
| test8.test | 10 | 0.002066s | 0.002053s | 0.002072s | byte equality observed |
| test8u.test | 10 | 0.002104s | 0.002104s | 0.002025s | byte equality observed |
| test9.test | 9 | 0.002081s | 0.002085s | 0.002076s | byte equality observed |
| test9u.test | 10 | 0.002103s | 0.002111s | 0.002058s | byte equality observed |
| test_actions.test | 9 | 0.002501s | 0.002522s | 0.002450s | byte equality observed |
| test_assert.test | 10 | 0.002168s | 0.002195s | 0.002103s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002078s | 0.002069s | 0.001970s | byte equality observed |
| test_cycles.test | 10 | 0.002109s | 0.002084s | 0.002046s | byte equality observed |
| test_dynamic.test | 10 | 0.002083s | 0.002067s | 0.002032s | byte equality observed |
| test_dynamic_grammar.test | 9 | 0.002237s | 0.002215s | 0.002193s | byte equality observed |
| test_format.test | 10 | 0.002180s | 0.002183s | 0.002109s | byte equality observed |
| test_non_char.test | 10 | 0.002134s | 0.002133s | 0.002086s | byte equality observed |
| test_skip.test | 10 | 0.002046s | 0.002025s | 0.001963s | byte equality observed |
| test_static.test | 7 | 0.001998s | 0.002010s | 0.001984s | byte equality observed |
| test_symbols.test | 8 | 0.002162s | 0.002198s | 0.002175s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
