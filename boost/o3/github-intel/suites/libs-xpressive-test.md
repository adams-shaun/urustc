# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.470743 | 22.268748 | 16.283393 | 0.013067 | 0.013313 | 0.010985 |
| regress_u.test | RUN | 3.668368 | 22.826818 | 16.531237 | 0.013003 | 0.014160 | 0.011554 |
| c_traits.test | RUN | 3.520529 | 21.928787 | 15.785943 | 0.009592 | 0.012404 | 0.009695 |
| c_traits_u.test | RUN | 3.710893 | 22.578453 | 16.303604 | 0.010759 | 0.013275 | 0.010058 |
| test1.test | RUN | 1.225017 | 5.510108 | 4.737132 | 0.003186 | 0.002760 | 0.002820 |
| test2.test | RUN | 1.655715 | 7.936899 | 6.831271 | 0.002928 | 0.003091 | 0.002863 |
| test3.test | RUN | 1.652097 | 8.021955 | 6.990202 | 0.002670 | 0.002893 | 0.002789 |
| test4.test | RUN | 1.446544 | 6.502192 | 5.772834 | 0.003018 | 0.002979 | 0.002969 |
| test5.test | RUN | 1.516472 | 7.086388 | 6.255568 | 0.002985 | 0.003089 | 0.002781 |
| test6.test | RUN | 1.334158 | 5.859821 | 5.200989 | 0.002864 | 0.002860 | 0.002803 |
| test7.test | RUN | 1.335843 | 6.072022 | 5.316017 | 0.002698 | 0.002760 | 0.002709 |
| test8.test | RUN | 1.317133 | 5.885092 | 5.044715 | 0.002466 | 0.002889 | 0.002807 |
| test9.test | RUN | 1.403887 | 6.393328 | 5.865975 | 0.002857 | 0.002821 | 0.002681 |
| test10.test | RUN | 1.374551 | 6.084115 | 5.315892 | 0.002715 | 0.002704 | 0.002630 |
| test11.test | RUN | 1.330914 | 5.772045 | 5.271167 | 0.002750 | 0.002772 | 0.002751 |
| test1u.test | RUN | 1.242614 | 5.492542 | 4.583391 | 0.002818 | 0.002912 | 0.002695 |
| test2u.test | RUN | 1.670899 | 8.232162 | 7.135667 | 0.002886 | 0.003120 | 0.002876 |
| test3u.test | RUN | 1.715872 | 8.358985 | 7.375358 | 0.002782 | 0.002942 | 0.002856 |
| test4u.test | RUN | 1.429438 | 6.484335 | 5.716997 | 0.002845 | 0.002943 | 0.002687 |
| test5u.test | RUN | 1.552914 | 7.224509 | 6.468929 | 0.003038 | 0.003085 | 0.002810 |
| test6u.test | RUN | 1.374825 | 6.014912 | 5.364505 | 0.002989 | 0.002823 | 0.002738 |
| test7u.test | RUN | 1.364649 | 6.344254 | 5.559410 | 0.002845 | 0.002874 | 0.002680 |
| test8u.test | RUN | 1.289718 | 5.844546 | 5.117089 | 0.002749 | 0.002839 | 0.002781 |
| test9u.test | RUN | 1.396375 | 6.350858 | 5.821318 | 0.002955 | 0.002896 | 0.002814 |
| test10u.test | RUN | 1.392525 | 5.957752 | 5.369780 | 0.002934 | 0.003032 | 0.002780 |
| test11u.test | RUN | 1.414387 | 5.989129 | 5.511540 | 0.003137 | 0.002864 | 0.002822 |
| misc1.test | RUN | 2.605001 | 15.228034 | 12.178886 | 0.003748 | 0.003363 | 0.003373 |
| misc2.test | RUN | 2.580707 | 14.419175 | 11.783542 | 0.003041 | 0.003359 | 0.003038 |
| test_format.test | RUN | 2.780472 | 18.029911 | 13.456408 | 0.003098 | 0.002844 | 0.003060 |
| test_cycles.test | RUN | 1.167466 | 5.361301 | 4.302132 | 0.002677 | 0.002856 | 0.002956 |
| test_non_char.test | RUN | 2.244546 | 12.514607 | 10.050561 | 0.002829 | 0.003037 | 0.002818 |
| test_static.test | RUN | 1.075808 | 4.900579 | 3.793603 | 0.003016 | 0.002855 | 0.002692 |
| test_actions.test | RUN | 2.567108 | 14.712065 | 12.322701 | 0.002642 | 0.003623 | 0.003483 |
| test_assert.test | RUN | 1.494877 | 6.306771 | 5.578435 | 0.003106 | 0.003099 | 0.002935 |
| test_assert_with_placeholder.test | RUN | 1.412694 | 5.811767 | 5.064458 | 0.002948 | 0.002744 | 0.002673 |
| test_symbols.test | RUN | 2.745287 | 14.360735 | 13.893170 | 0.003924 | 0.003550 | 0.003536 |
| test_dynamic.test | RUN | 1.833421 | 9.852549 | 7.965966 | 0.002905 | 0.002892 | 0.002688 |
| test_dynamic_grammar.test | RUN | 1.939156 | 10.579051 | 8.294148 | 0.002998 | 0.003131 | 0.002878 |
| test_skip.test | RUN | 2.129604 | 10.479445 | 9.525688 | 0.002764 | 0.002897 | 0.002721 |
| multiple_defs.test | LINK | 3.623114 | 19.538872 | 15.854286 | — | — | — |
| test_basic_regex.test | COMPILE | 0.721223 | 1.536380 | 2.032197 | — | — | — |
| test_match_results.test | COMPILE | 0.491720 | 1.033733 | 1.305816 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.485639 | 1.023940 | 1.346410 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.736842 | 1.639842 | 2.023053 | — | — | — |
| test_regex_constants.test | COMPILE | 0.041268 | 0.065702 | 0.070089 | — | — | — |
| test_regex_error.test | COMPILE | 0.266373 | 0.546072 | 0.697423 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.482098 | 1.029014 | 1.307125 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.683753 | 1.651831 | 1.898847 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.471889 | 1.048520 | 1.310540 | — | — | — |
| test_regex_traits.test | COMPILE | 0.268384 | 0.551897 | 0.689872 | — | — | — |
| test_sub_match.test | COMPILE | 0.233571 | 0.448874 | 0.422777 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.065× | 1.065×, 1.065× | 1.005× |
| clang | 0.962× | 0.945×, 0.980× | 0.979× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.008464s | 0.010988s | 0.008571s | byte equality observed |
| c_traits_u.test | 2 | 0.009400s | 0.011654s | 0.009198s | byte equality observed |
| misc1.test | 9 | 0.002614s | 0.002509s | 0.002427s | byte equality observed |
| misc2.test | 10 | 0.002331s | 0.002229s | 0.002157s | byte equality observed |
| regress.test | 3 | 0.011448s | 0.012961s | 0.009868s | byte equality observed |
| regress_u.test | 3 | 0.011181s | 0.012881s | 0.010242s | byte equality observed |
| test1.test | 10 | 0.002088s | 0.002045s | 0.001980s | byte equality observed |
| test10.test | 10 | 0.002030s | 0.002059s | 0.001993s | byte equality observed |
| test10u.test | 10 | 0.002016s | 0.002041s | 0.001988s | byte equality observed |
| test11.test | 10 | 0.002035s | 0.002058s | 0.001982s | byte equality observed |
| test11u.test | 10 | 0.002034s | 0.002033s | 0.002018s | byte equality observed |
| test1u.test | 10 | 0.002051s | 0.002099s | 0.001977s | byte equality observed |
| test2.test | 9 | 0.002126s | 0.002117s | 0.002055s | byte equality observed |
| test2u.test | 9 | 0.002111s | 0.002175s | 0.002054s | byte equality observed |
| test3.test | 10 | 0.002094s | 0.002184s | 0.002026s | byte equality observed |
| test3u.test | 9 | 0.002109s | 0.002127s | 0.002058s | byte equality observed |
| test4.test | 10 | 0.002075s | 0.002060s | 0.001970s | byte equality observed |
| test4u.test | 10 | 0.002059s | 0.002076s | 0.002009s | byte equality observed |
| test5.test | 10 | 0.002099s | 0.002131s | 0.002054s | byte equality observed |
| test5u.test | 9 | 0.002087s | 0.002090s | 0.002087s | byte equality observed |
| test6.test | 10 | 0.002050s | 0.002079s | 0.002029s | byte equality observed |
| test6u.test | 10 | 0.002089s | 0.002064s | 0.002007s | byte equality observed |
| test7.test | 10 | 0.002066s | 0.002080s | 0.001979s | byte equality observed |
| test7u.test | 10 | 0.002074s | 0.002064s | 0.001987s | byte equality observed |
| test8.test | 10 | 0.002076s | 0.002044s | 0.002020s | byte equality observed |
| test8u.test | 10 | 0.002031s | 0.002057s | 0.001990s | byte equality observed |
| test9.test | 10 | 0.002042s | 0.002087s | 0.001992s | byte equality observed |
| test9u.test | 10 | 0.002058s | 0.002048s | 0.001969s | byte equality observed |
| test_actions.test | 9 | 0.002469s | 0.002440s | 0.002435s | byte equality observed |
| test_assert.test | 10 | 0.002159s | 0.002146s | 0.002056s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.002036s | 0.002033s | 0.001955s | byte equality observed |
| test_cycles.test | 8 | 0.002115s | 0.002049s | 0.002052s | byte equality observed |
| test_dynamic.test | 9 | 0.002065s | 0.001995s | 0.001972s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002175s | 0.002155s | 0.002161s | byte equality observed |
| test_format.test | 10 | 0.002171s | 0.002150s | 0.002031s | byte equality observed |
| test_non_char.test | 10 | 0.002097s | 0.002084s | 0.002048s | byte equality observed |
| test_skip.test | 10 | 0.002018s | 0.001992s | 0.001964s | byte equality observed |
| test_static.test | 10 | 0.001886s | 0.001896s | 0.001778s | byte equality observed |
| test_symbols.test | 9 | 0.002152s | 0.002179s | 0.002106s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
