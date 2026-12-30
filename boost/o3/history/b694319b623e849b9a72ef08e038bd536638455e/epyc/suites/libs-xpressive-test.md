# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.653602 | 24.628455 | 16.856819 | 0.013830 | 0.016612 | 0.010996 |
| regress_u.test | RUN | 3.839162 | 24.485644 | 16.948530 | 0.014318 | 0.016747 | 0.011193 |
| c_traits.test | RUN | 3.594615 | 23.320374 | 16.253381 | 0.009466 | 0.014103 | 0.009237 |
| c_traits_u.test | RUN | 3.746552 | 24.199240 | 16.698668 | 0.011717 | 0.015578 | 0.009532 |
| test1.test | RUN | 1.409271 | 6.253602 | 5.049667 | 0.003644 | 0.004148 | 0.004208 |
| test2.test | RUN | 1.883632 | 8.414687 | 7.263984 | 0.003824 | 0.004522 | 0.003788 |
| test3.test | RUN | 1.881947 | 8.633605 | 7.476621 | 0.003482 | 0.004309 | 0.003560 |
| test4.test | RUN | 1.618647 | 6.979195 | 6.150855 | 0.003960 | 0.004427 | 0.004270 |
| test5.test | RUN | 1.706409 | 7.624045 | 6.640456 | 0.003721 | 0.003958 | 0.004218 |
| test6.test | RUN | 1.514687 | 6.424437 | 5.616130 | 0.003808 | 0.004438 | 0.004055 |
| test7.test | RUN | 1.451665 | 6.462554 | 5.611272 | 0.003417 | 0.004316 | 0.004232 |
| test8.test | RUN | 1.429185 | 6.322530 | 5.440687 | 0.004052 | 0.004194 | 0.003800 |
| test9.test | RUN | 1.556024 | 6.853836 | 6.165812 | 0.004329 | 0.003391 | 0.004016 |
| test10.test | RUN | 1.562687 | 6.526116 | 5.748998 | 0.003772 | 0.003974 | 0.003692 |
| test11.test | RUN | 1.504503 | 6.241886 | 5.751661 | 0.004191 | 0.004652 | 0.004282 |
| test1u.test | RUN | 1.396279 | 5.916421 | 5.026248 | 0.004243 | 0.004186 | 0.003816 |
| test2u.test | RUN | 1.932747 | 8.856293 | 7.674828 | 0.004082 | 0.004409 | 0.004352 |
| test3u.test | RUN | 1.925101 | 9.143771 | 7.858769 | 0.003786 | 0.004319 | 0.004210 |
| test4u.test | RUN | 1.626074 | 6.947626 | 6.095661 | 0.004367 | 0.004555 | 0.004138 |
| test5u.test | RUN | 1.728322 | 7.678923 | 6.855921 | 0.004114 | 0.004696 | 0.003797 |
| test6u.test | RUN | 1.605713 | 6.545750 | 5.982125 | 0.004007 | 0.004312 | 0.004074 |
| test7u.test | RUN | 1.539438 | 6.868452 | 6.073885 | 0.004254 | 0.004296 | 0.003650 |
| test8u.test | RUN | 1.490640 | 6.372419 | 5.585777 | 0.004443 | 0.004486 | 0.003816 |
| test9u.test | RUN | 1.648001 | 6.805849 | 6.197205 | 0.004290 | 0.004283 | 0.003922 |
| test10u.test | RUN | 1.596853 | 6.369119 | 5.611226 | 0.004051 | 0.004526 | 0.003807 |
| test11u.test | RUN | 1.612924 | 6.458114 | 5.827781 | 0.004255 | 0.004239 | 0.003508 |
| misc1.test | RUN | 2.795521 | 16.331787 | 12.366335 | 0.005437 | 0.005333 | 0.004431 |
| misc2.test | RUN | 2.881988 | 15.437189 | 12.026337 | 0.004549 | 0.004813 | 0.004373 |
| test_format.test | RUN | 2.997911 | 18.765540 | 13.585131 | 0.004201 | 0.004453 | 0.004028 |
| test_cycles.test | RUN | 1.377988 | 5.859582 | 4.508742 | 0.004331 | 0.004217 | 0.003571 |
| test_non_char.test | RUN | 2.399078 | 12.969072 | 10.093330 | 0.004596 | 0.004093 | 0.003447 |
| test_static.test | RUN | 1.234448 | 5.163287 | 4.004711 | 0.004212 | 0.004103 | 0.003868 |
| test_actions.test | RUN | 2.972685 | 15.594348 | 12.583930 | 0.005587 | 0.005838 | 0.005028 |
| test_assert.test | RUN | 1.694941 | 6.627227 | 5.910573 | 0.004742 | 0.004270 | 0.004144 |
| test_assert_with_placeholder.test | RUN | 1.639940 | 6.142835 | 5.288566 | 0.004462 | 0.003667 | 0.003886 |
| test_symbols.test | RUN | 3.141923 | 15.176299 | 14.183210 | 0.005561 | 0.005721 | 0.005387 |
| test_dynamic.test | RUN | 1.993757 | 9.967399 | 8.013019 | 0.004378 | 0.004601 | 0.003756 |
| test_dynamic_grammar.test | RUN | 2.086644 | 10.701821 | 8.259777 | 0.003810 | 0.004439 | 0.004221 |
| test_skip.test | RUN | 2.426587 | 11.319419 | 9.591798 | 0.004406 | 0.004272 | 0.004027 |
| multiple_defs.test | LINK | 3.868664 | 19.736327 | 16.090036 | — | — | — |
| test_basic_regex.test | COMPILE | 0.882711 | 1.639796 | 2.277049 | — | — | — |
| test_match_results.test | COMPILE | 0.586317 | 1.174886 | 1.490178 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.594089 | 1.160302 | 1.514488 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.891988 | 1.958519 | 2.214273 | — | — | — |
| test_regex_constants.test | COMPILE | 0.051155 | 0.080846 | 0.092503 | — | — | — |
| test_regex_error.test | COMPILE | 0.339487 | 0.627462 | 0.836843 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.580598 | 1.142931 | 1.506169 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.890962 | 1.894075 | 2.124147 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.553876 | 1.139777 | 1.500782 | — | — | — |
| test_regex_traits.test | COMPILE | 0.345673 | 0.595329 | 0.792030 | — | — | — |
| test_sub_match.test | COMPILE | 0.260452 | 0.503373 | 0.541099 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.104×† | 1.069×, 1.138× | 1.033× |
| clang | 0.918×† | 0.910×, 0.926× | 1.056× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.008344s | 0.012067s | 0.007471s | byte equality observed |
| c_traits_u.test | 2 | 0.008918s | 0.012442s | 0.008209s | byte equality observed |
| misc1.test | 7 | 0.003164s | 0.003070s | 0.003046s | byte equality observed |
| misc2.test | 8 | 0.002815s | 0.002716s | 0.002683s | byte equality observed |
| regress.test | 2 | 0.011346s | 0.013784s | 0.009590s | byte equality observed |
| regress_u.test | 2 | 0.011146s | 0.013934s | 0.009702s | byte equality observed |
| test1.test | 8 | 0.002444s | 0.002455s | 0.002392s | byte equality observed |
| test10.test | 9 | 0.002413s | 0.002354s | 0.002326s | byte equality observed |
| test10u.test | 9 | 0.002411s | 0.002363s | 0.002384s | byte equality observed |
| test11.test | 9 | 0.002424s | 0.002395s | 0.002336s | byte equality observed |
| test11u.test | 9 | 0.002459s | 0.002356s | 0.002379s | byte equality observed |
| test1u.test | 7 | 0.002489s | 0.002448s | 0.002401s | byte equality observed |
| test2.test | 8 | 0.002488s | 0.002533s | 0.002395s | byte equality observed |
| test2u.test | 7 | 0.002561s | 0.002537s | 0.002443s | byte equality observed |
| test3.test | 9 | 0.002556s | 0.002596s | 0.002381s | byte equality observed |
| test3u.test | 8 | 0.002516s | 0.002608s | 0.002398s | byte equality observed |
| test4.test | 9 | 0.002561s | 0.002463s | 0.002343s | byte equality observed |
| test4u.test | 9 | 0.002575s | 0.002517s | 0.002367s | byte equality observed |
| test5.test | 9 | 0.002559s | 0.002587s | 0.002369s | byte equality observed |
| test5u.test | 9 | 0.002548s | 0.002542s | 0.002352s | byte equality observed |
| test6.test | 9 | 0.002551s | 0.002536s | 0.002346s | byte equality observed |
| test6u.test | 9 | 0.002542s | 0.002439s | 0.002329s | byte equality observed |
| test7.test | 9 | 0.002450s | 0.002529s | 0.002309s | byte equality observed |
| test7u.test | 8 | 0.002483s | 0.002507s | 0.002367s | byte equality observed |
| test8.test | 8 | 0.002461s | 0.002471s | 0.002342s | byte equality observed |
| test8u.test | 9 | 0.002444s | 0.002504s | 0.002359s | byte equality observed |
| test9.test | 9 | 0.002550s | 0.002558s | 0.002332s | byte equality observed |
| test9u.test | 9 | 0.002549s | 0.002579s | 0.002416s | byte equality observed |
| test_actions.test | 4 | 0.003398s | 0.003364s | 0.003057s | byte equality observed |
| test_assert.test | 4 | 0.002781s | 0.002727s | 0.002531s | byte equality observed |
| test_assert_with_placeholder.test | 8 | 0.002408s | 0.002501s | 0.002364s | byte equality observed |
| test_cycles.test | 8 | 0.002459s | 0.002481s | 0.002429s | byte equality observed |
| test_dynamic.test | 8 | 0.002474s | 0.002452s | 0.002364s | byte equality observed |
| test_dynamic_grammar.test | 7 | 0.002646s | 0.002649s | 0.002548s | byte equality observed |
| test_format.test | 7 | 0.002528s | 0.002562s | 0.002450s | byte equality observed |
| test_non_char.test | 7 | 0.002551s | 0.002529s | 0.002462s | byte equality observed |
| test_skip.test | 8 | 0.002394s | 0.002361s | 0.002345s | byte equality observed |
| test_static.test | 9 | 0.002308s | 0.002300s | 0.002259s | byte equality observed |
| test_symbols.test | 7 | 0.002940s | 0.002924s | 0.002894s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
