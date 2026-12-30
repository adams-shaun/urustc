# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.310890 | 15.652371 | 11.414571 | 0.009118 | 0.011319 | 0.008192 |
| regress_u.test | RUN | 2.530105 | 16.472038 | 11.684220 | 0.008448 | 0.011342 | 0.008744 |
| c_traits.test | RUN | 2.342800 | 15.725703 | 11.196929 | 0.007113 | 0.009873 | 0.007352 |
| c_traits_u.test | RUN | 2.455034 | 16.057406 | 11.714995 | 0.006106 | 0.010217 | 0.007481 |
| test1.test | RUN | 0.910575 | 4.000051 | 3.234342 | 0.002383 | 0.003134 | 0.003280 |
| test2.test | RUN | 1.154126 | 5.690721 | 4.972862 | 0.002648 | 0.003344 | 0.003179 |
| test3.test | RUN | 1.149078 | 5.794131 | 4.855477 | 0.002712 | 0.003150 | 0.003030 |
| test4.test | RUN | 0.973227 | 4.775047 | 3.973199 | 0.002723 | 0.003255 | 0.002839 |
| test5.test | RUN | 1.089677 | 5.120157 | 4.242744 | 0.002726 | 0.003116 | 0.002940 |
| test6.test | RUN | 0.915156 | 4.293798 | 3.568915 | 0.002827 | 0.003225 | 0.002953 |
| test7.test | RUN | 0.912932 | 4.247683 | 3.549514 | 0.002763 | 0.002949 | 0.002676 |
| test8.test | RUN | 0.897169 | 4.035953 | 3.454589 | 0.002926 | 0.002904 | 0.002893 |
| test9.test | RUN | 0.972361 | 4.430159 | 3.884471 | 0.002861 | 0.002870 | 0.002966 |
| test10.test | RUN | 0.936249 | 4.123107 | 3.623472 | 0.002932 | 0.003028 | 0.002728 |
| test11.test | RUN | 0.936455 | 3.876388 | 3.638719 | 0.002642 | 0.002991 | 0.002844 |
| test1u.test | RUN | 0.871917 | 3.670997 | 3.131183 | 0.002519 | 0.003164 | 0.003057 |
| test2u.test | RUN | 1.178485 | 5.619559 | 4.977368 | 0.003195 | 0.003260 | 0.002990 |
| test3u.test | RUN | 1.221517 | 5.771711 | 5.079704 | 0.002746 | 0.003140 | 0.003105 |
| test4u.test | RUN | 1.016928 | 4.627245 | 3.930761 | 0.002875 | 0.003215 | 0.003104 |
| test5u.test | RUN | 1.126412 | 5.103273 | 4.522105 | 0.002842 | 0.003135 | 0.003084 |
| test6u.test | RUN | 0.983826 | 4.120633 | 3.775088 | 0.002984 | 0.003320 | 0.003051 |
| test7u.test | RUN | 0.943826 | 4.368167 | 3.762048 | 0.003119 | 0.003174 | 0.003044 |
| test8u.test | RUN | 0.901056 | 4.157176 | 3.536771 | 0.002822 | 0.003341 | 0.002917 |
| test9u.test | RUN | 0.983819 | 4.507835 | 4.033668 | 0.002954 | 0.003201 | 0.002871 |
| test10u.test | RUN | 0.982714 | 4.193145 | 3.675143 | 0.002978 | 0.003126 | 0.003092 |
| test11u.test | RUN | 0.970978 | 4.297019 | 3.865005 | 0.003084 | 0.003299 | 0.002938 |
| misc1.test | RUN | 1.765484 | 10.775372 | 8.793723 | 0.003777 | 0.003380 | 0.003865 |
| misc2.test | RUN | 1.787021 | 10.091553 | 8.341242 | 0.003344 | 0.003305 | 0.003417 |
| test_format.test | RUN | 1.850199 | 12.404302 | 9.654785 | 0.003046 | 0.005878 | 0.003097 |
| test_cycles.test | RUN | 0.842034 | 3.830166 | 3.008228 | 0.002865 | 0.002975 | 0.003073 |
| test_non_char.test | RUN | 1.476567 | 8.601176 | 7.146743 | 0.003077 | 0.003267 | 0.003067 |
| test_static.test | RUN | 0.755774 | 3.321821 | 2.716629 | 0.003057 | 0.002836 | 0.003599 |
| test_actions.test | RUN | 1.786247 | 10.241902 | 8.597445 | 0.004144 | 0.004055 | 0.003942 |
| test_assert.test | RUN | 1.049517 | 4.307542 | 3.822912 | 0.003047 | 0.002950 | 0.003230 |
| test_assert_with_placeholder.test | RUN | 1.004410 | 3.896482 | 3.525410 | 0.002980 | 0.002739 | 0.002927 |
| test_symbols.test | RUN | 1.915809 | 10.178146 | 9.695602 | 0.004004 | 0.004115 | 0.004188 |
| test_dynamic.test | RUN | 1.241958 | 6.955114 | 5.553858 | 0.002945 | 0.003305 | 0.003127 |
| test_dynamic_grammar.test | RUN | 1.316118 | 7.255361 | 5.822035 | 0.003038 | 0.003309 | 0.003219 |
| test_skip.test | RUN | 1.463274 | 7.711282 | 6.880045 | 0.002850 | 0.003194 | 0.002933 |
| multiple_defs.test | LINK | 2.420576 | 13.264217 | 11.620215 | — | — | — |
| test_basic_regex.test | COMPILE | 0.523495 | 1.011413 | 1.450062 | — | — | — |
| test_match_results.test | COMPILE | 0.348933 | 0.787174 | 0.940013 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.358612 | 0.743344 | 0.966709 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.503767 | 1.211168 | 1.452462 | — | — | — |
| test_regex_constants.test | COMPILE | 0.030715 | 0.053198 | 0.060774 | — | — | — |
| test_regex_error.test | COMPILE | 0.194345 | 0.401078 | 0.522381 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.333108 | 0.721330 | 0.911175 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.505035 | 1.193345 | 1.328212 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.333356 | 0.726510 | 0.913216 | — | — | — |
| test_regex_traits.test | COMPILE | 0.199548 | 0.388687 | 0.426338 | — | — | — |
| test_sub_match.test | COMPILE | 0.137360 | 0.313354 | 0.321814 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.115× | 1.140×, 1.090× | 1.012× |
| clang | 1.031×† | 1.004×, 1.057× | 1.021× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.005955s | 0.008321s | 0.005900s | byte equality observed |
| c_traits_u.test | 3 | 0.006380s | 0.008859s | 0.006416s | byte equality observed |
| misc1.test | 8 | 0.002422s | 0.002496s | 0.002423s | byte equality observed |
| misc2.test | 10 | 0.002112s | 0.002179s | 0.002139s | byte equality observed |
| regress.test | 3 | 0.007759s | 0.009828s | 0.006828s | byte equality observed |
| regress_u.test | 3 | 0.007876s | 0.009894s | 0.007159s | byte equality observed |
| test1.test | 10 | 0.001892s | 0.001991s | 0.001878s | byte equality observed |
| test10.test | 10 | 0.001825s | 0.001915s | 0.001851s | byte equality observed |
| test10u.test | 10 | 0.001857s | 0.001883s | 0.001873s | byte equality observed |
| test11.test | 10 | 0.001819s | 0.001895s | 0.001851s | byte equality observed |
| test11u.test | 10 | 0.001843s | 0.001901s | 0.001867s | byte equality observed |
| test1u.test | 10 | 0.001850s | 0.001963s | 0.001898s | byte equality observed |
| test2.test | 10 | 0.001866s | 0.001972s | 0.001929s | byte equality observed |
| test2u.test | 7 | 0.001914s | 0.001998s | 0.001943s | byte equality observed |
| test3.test | 8 | 0.001918s | 0.001990s | 0.001949s | byte equality observed |
| test3u.test | 10 | 0.001916s | 0.001998s | 0.002012s | byte equality observed |
| test4.test | 10 | 0.001851s | 0.001923s | 0.001940s | byte equality observed |
| test4u.test | 10 | 0.001878s | 0.001929s | 0.001932s | byte equality observed |
| test5.test | 10 | 0.001877s | 0.001923s | 0.001906s | byte equality observed |
| test5u.test | 9 | 0.001893s | 0.001971s | 0.001933s | byte equality observed |
| test6.test | 9 | 0.001842s | 0.001926s | 0.001902s | byte equality observed |
| test6u.test | 10 | 0.001858s | 0.001926s | 0.001913s | byte equality observed |
| test7.test | 10 | 0.001856s | 0.001939s | 0.001985s | byte equality observed |
| test7u.test | 10 | 0.001858s | 0.001929s | 0.001996s | byte equality observed |
| test8.test | 10 | 0.001866s | 0.001903s | 0.001968s | byte equality observed |
| test8u.test | 10 | 0.001841s | 0.001905s | 0.001871s | byte equality observed |
| test9.test | 6 | 0.001796s | 0.001967s | 0.001895s | byte equality observed |
| test9u.test | 8 | 0.001844s | 0.001957s | 0.001900s | byte equality observed |
| test_actions.test | 8 | 0.002399s | 0.002481s | 0.002435s | byte equality observed |
| test_assert.test | 10 | 0.001963s | 0.002075s | 0.001988s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.001822s | 0.001894s | 0.001844s | byte equality observed |
| test_cycles.test | 10 | 0.001873s | 0.001945s | 0.001882s | byte equality observed |
| test_dynamic.test | 10 | 0.001863s | 0.001896s | 0.001882s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001988s | 0.002017s | 0.002023s | byte equality observed |
| test_format.test | 10 | 0.001915s | 0.001962s | 0.001976s | byte equality observed |
| test_non_char.test | 10 | 0.001949s | 0.001962s | 0.001964s | byte equality observed |
| test_skip.test | 10 | 0.001807s | 0.001879s | 0.001881s | byte equality observed |
| test_static.test | 10 | 0.001764s | 0.001808s | 0.001747s | byte equality observed |
| test_symbols.test | 9 | 0.002270s | 0.002411s | 0.002353s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
