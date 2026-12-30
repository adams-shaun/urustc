# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.368802 | 14.830906 | 11.181801 | 0.009823 | 0.011220 | 0.008055 |
| regress_u.test | RUN | 2.558940 | 15.379968 | 11.450837 | 0.008570 | 0.011199 | 0.008487 |
| c_traits.test | RUN | 2.376349 | 14.699456 | 10.845758 | 0.007033 | 0.009037 | 0.006970 |
| c_traits_u.test | RUN | 2.527585 | 15.252732 | 11.188874 | 0.007562 | 0.010297 | 0.007343 |
| test1.test | RUN | 0.881097 | 3.801159 | 3.237495 | 0.002813 | 0.003057 | 0.002960 |
| test2.test | RUN | 1.179656 | 5.261633 | 4.683875 | 0.003002 | 0.003067 | 0.002908 |
| test3.test | RUN | 1.176003 | 5.355913 | 4.833642 | 0.002706 | 0.003094 | 0.002967 |
| test4.test | RUN | 1.006337 | 4.456150 | 3.880017 | 0.002719 | 0.003009 | 0.003006 |
| test5.test | RUN | 1.061122 | 4.768155 | 4.270747 | 0.002860 | 0.002953 | 0.002981 |
| test6.test | RUN | 0.966595 | 3.979494 | 3.560987 | 0.002671 | 0.002971 | 0.002888 |
| test7.test | RUN | 0.938729 | 4.061726 | 3.561143 | 0.002751 | 0.003046 | 0.002890 |
| test8.test | RUN | 0.929372 | 3.919246 | 3.380026 | 0.002754 | 0.002913 | 0.002945 |
| test9.test | RUN | 1.007577 | 4.366587 | 3.935472 | 0.003063 | 0.003001 | 0.002618 |
| test10.test | RUN | 0.990620 | 4.083003 | 3.637181 | 0.002766 | 0.002835 | 0.002891 |
| test11.test | RUN | 0.963318 | 3.915671 | 3.533213 | 0.002483 | 0.002947 | 0.002412 |
| test1u.test | RUN | 0.883942 | 3.776860 | 3.085825 | 0.003171 | 0.002826 | 0.002621 |
| test2u.test | RUN | 1.210475 | 5.458653 | 4.829366 | 0.003046 | 0.002824 | 0.002914 |
| test3u.test | RUN | 1.228726 | 5.594283 | 4.996279 | 0.002854 | 0.003125 | 0.002868 |
| test4u.test | RUN | 1.054978 | 4.334294 | 3.794531 | 0.002808 | 0.003023 | 0.002898 |
| test5u.test | RUN | 1.087162 | 4.823659 | 4.270613 | 0.003052 | 0.002998 | 0.002843 |
| test6u.test | RUN | 0.987779 | 4.104567 | 3.550264 | 0.002861 | 0.003112 | 0.003038 |
| test7u.test | RUN | 0.988128 | 4.270682 | 3.709043 | 0.002618 | 0.003040 | 0.002858 |
| test8u.test | RUN | 0.921365 | 3.909718 | 3.393826 | 0.002689 | 0.003025 | 0.002837 |
| test9u.test | RUN | 1.035037 | 4.310019 | 3.841153 | 0.002939 | 0.003072 | 0.002870 |
| test10u.test | RUN | 0.972075 | 3.933689 | 3.604518 | 0.002852 | 0.003094 | 0.002857 |
| test11u.test | RUN | 1.007637 | 4.048784 | 3.756520 | 0.002784 | 0.003059 | 0.003067 |
| misc1.test | RUN | 1.832926 | 10.383011 | 8.163780 | 0.003717 | 0.003898 | 0.003453 |
| misc2.test | RUN | 1.854291 | 9.762125 | 7.943715 | 0.003228 | 0.003439 | 0.003366 |
| test_format.test | RUN | 1.889686 | 12.123638 | 9.155814 | 0.002950 | 0.003171 | 0.002901 |
| test_cycles.test | RUN | 0.869585 | 3.669661 | 2.963239 | 0.002994 | 0.003091 | 0.002830 |
| test_non_char.test | RUN | 1.524866 | 8.326141 | 6.800425 | 0.003245 | 0.003322 | 0.003120 |
| test_static.test | RUN | 0.756648 | 3.294025 | 2.604602 | 0.003051 | 0.002635 | 0.002870 |
| test_actions.test | RUN | 1.879704 | 9.912207 | 8.291389 | 0.003965 | 0.004048 | 0.003878 |
| test_assert.test | RUN | 1.056022 | 4.294091 | 3.788415 | 0.003117 | 0.003280 | 0.003145 |
| test_assert_with_placeholder.test | RUN | 1.018498 | 3.869038 | 3.434085 | 0.003010 | 0.002993 | 0.002897 |
| test_symbols.test | RUN | 1.971636 | 9.819743 | 9.345430 | 0.004132 | 0.004103 | 0.004095 |
| test_dynamic.test | RUN | 1.243273 | 6.676467 | 5.301762 | 0.003021 | 0.003116 | 0.002929 |
| test_dynamic_grammar.test | RUN | 1.316805 | 7.236396 | 5.594344 | 0.003354 | 0.003687 | 0.003222 |
| test_skip.test | RUN | 1.494498 | 7.404488 | 6.502570 | 0.003023 | 0.002856 | 0.002943 |
| multiple_defs.test | LINK | 2.462682 | 13.339748 | 10.888040 | — | — | — |
| test_basic_regex.test | COMPILE | 0.512585 | 1.045279 | 1.365991 | — | — | — |
| test_match_results.test | COMPILE | 0.361034 | 0.752389 | 0.942069 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.364707 | 0.730972 | 0.914839 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.522352 | 1.178255 | 1.379193 | — | — | — |
| test_regex_constants.test | COMPILE | 0.030964 | 0.053201 | 0.055080 | — | — | — |
| test_regex_error.test | COMPILE | 0.198129 | 0.383631 | 0.510219 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.341898 | 0.722362 | 0.870967 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.509788 | 1.186587 | 1.283038 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.346344 | 0.714342 | 0.866469 | — | — | — |
| test_regex_traits.test | COMPILE | 0.209212 | 0.393247 | 0.466954 | — | — | — |
| test_sub_match.test | COMPILE | 0.140840 | 0.319535 | 0.360587 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.086× | 1.089×, 1.083× | 1.001× |
| clang | 0.968× | 0.969×, 0.967× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.005945s | 0.008215s | 0.005855s | byte equality observed |
| c_traits_u.test | 3 | 0.006521s | 0.008645s | 0.006100s | byte equality observed |
| misc1.test | 8 | 0.002467s | 0.002410s | 0.002438s | byte equality observed |
| misc2.test | 10 | 0.002162s | 0.002087s | 0.002109s | byte equality observed |
| regress.test | 3 | 0.007530s | 0.009394s | 0.006727s | byte equality observed |
| regress_u.test | 3 | 0.007631s | 0.009382s | 0.007061s | byte equality observed |
| test1.test | 10 | 0.001893s | 0.001899s | 0.001821s | byte equality observed |
| test10.test | 10 | 0.001878s | 0.001845s | 0.001845s | byte equality observed |
| test10u.test | 10 | 0.001827s | 0.001825s | 0.001842s | byte equality observed |
| test11.test | 10 | 0.001820s | 0.001831s | 0.001850s | byte equality observed |
| test11u.test | 10 | 0.001838s | 0.001848s | 0.001839s | byte equality observed |
| test1u.test | 10 | 0.001870s | 0.001841s | 0.001825s | byte equality observed |
| test2.test | 10 | 0.001915s | 0.001927s | 0.001887s | byte equality observed |
| test2u.test | 10 | 0.001898s | 0.001914s | 0.001906s | byte equality observed |
| test3.test | 10 | 0.001893s | 0.001918s | 0.001889s | byte equality observed |
| test3u.test | 10 | 0.001916s | 0.001940s | 0.001896s | byte equality observed |
| test4.test | 10 | 0.001884s | 0.001886s | 0.001856s | byte equality observed |
| test4u.test | 10 | 0.001885s | 0.001865s | 0.001847s | byte equality observed |
| test5.test | 10 | 0.001903s | 0.001891s | 0.001868s | byte equality observed |
| test5u.test | 10 | 0.001860s | 0.001898s | 0.001911s | byte equality observed |
| test6.test | 10 | 0.001857s | 0.001867s | 0.001830s | byte equality observed |
| test6u.test | 7 | 0.001882s | 0.001884s | 0.001877s | byte equality observed |
| test7.test | 7 | 0.001897s | 0.001897s | 0.001885s | byte equality observed |
| test7u.test | 10 | 0.001886s | 0.001902s | 0.001887s | byte equality observed |
| test8.test | 8 | 0.001855s | 0.001861s | 0.001842s | byte equality observed |
| test8u.test | 10 | 0.001865s | 0.001862s | 0.001885s | byte equality observed |
| test9.test | 10 | 0.001866s | 0.001891s | 0.001870s | byte equality observed |
| test9u.test | 10 | 0.001857s | 0.001868s | 0.001862s | byte equality observed |
| test_actions.test | 9 | 0.002423s | 0.002439s | 0.002405s | byte equality observed |
| test_assert.test | 10 | 0.002000s | 0.001967s | 0.001958s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001849s | 0.001810s | 0.001838s | byte equality observed |
| test_cycles.test | 10 | 0.001900s | 0.001836s | 0.001854s | byte equality observed |
| test_dynamic.test | 10 | 0.001877s | 0.001827s | 0.001841s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002010s | 0.001963s | 0.001965s | byte equality observed |
| test_format.test | 10 | 0.001923s | 0.001903s | 0.001936s | byte equality observed |
| test_non_char.test | 10 | 0.001940s | 0.001890s | 0.001923s | byte equality observed |
| test_skip.test | 10 | 0.001849s | 0.001800s | 0.001816s | byte equality observed |
| test_static.test | 10 | 0.001757s | 0.001720s | 0.001768s | byte equality observed |
| test_symbols.test | 9 | 0.002289s | 0.002270s | 0.002258s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
