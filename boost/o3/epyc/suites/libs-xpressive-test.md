# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.218234 | 14.945668 | 10.749284 | 0.009240 | 0.010648 | 0.007469 |
| regress_u.test | RUN | 2.403149 | 15.761615 | 10.860130 | 0.008356 | 0.011089 | 0.007837 |
| c_traits.test | RUN | 2.258327 | 14.957220 | 10.491790 | 0.007029 | 0.009510 | 0.006552 |
| c_traits_u.test | RUN | 2.404927 | 15.553355 | 10.763928 | 0.007138 | 0.009899 | 0.007076 |
| test1.test | RUN | 0.861804 | 3.865947 | 2.949175 | 0.002614 | 0.003175 | 0.002692 |
| test2.test | RUN | 1.145887 | 5.450825 | 4.621776 | 0.002311 | 0.003108 | 0.003008 |
| test3.test | RUN | 1.133136 | 5.473476 | 4.506653 | 0.002550 | 0.003350 | 0.002887 |
| test4.test | RUN | 1.000248 | 4.499579 | 3.689803 | 0.002821 | 0.003198 | 0.002771 |
| test5.test | RUN | 1.035840 | 4.819630 | 3.982156 | 0.002532 | 0.003087 | 0.002831 |
| test6.test | RUN | 0.997233 | 4.166429 | 3.347131 | 0.002689 | 0.002988 | 0.002917 |
| test7.test | RUN | 0.967479 | 4.181430 | 3.341210 | 0.002826 | 0.002954 | 0.002724 |
| test8.test | RUN | 0.955193 | 4.019962 | 3.240955 | 0.002952 | 0.002787 | 0.002664 |
| test9.test | RUN | 1.038789 | 4.244706 | 3.699617 | 0.003007 | 0.003223 | 0.002492 |
| test10.test | RUN | 1.007311 | 4.016264 | 3.388303 | 0.002638 | 0.002946 | 0.002634 |
| test11.test | RUN | 0.978112 | 3.861509 | 3.367273 | 0.003076 | 0.002956 | 0.002462 |
| test1u.test | RUN | 0.901421 | 3.582462 | 2.917884 | 0.002995 | 0.002890 | 0.002524 |
| test2u.test | RUN | 1.207185 | 5.395855 | 4.638648 | 0.003015 | 0.003259 | 0.002486 |
| test3u.test | RUN | 1.147196 | 5.556771 | 4.779908 | 0.002623 | 0.003000 | 0.002864 |
| test4u.test | RUN | 0.998108 | 4.403834 | 3.769531 | 0.003047 | 0.003239 | 0.002774 |
| test5u.test | RUN | 1.054243 | 4.819294 | 4.196816 | 0.002705 | 0.003091 | 0.002869 |
| test6u.test | RUN | 0.968719 | 4.015934 | 3.380200 | 0.002930 | 0.003058 | 0.002794 |
| test7u.test | RUN | 0.957955 | 4.226585 | 3.460495 | 0.002836 | 0.003130 | 0.002801 |
| test8u.test | RUN | 0.913862 | 3.956216 | 3.317815 | 0.002613 | 0.003126 | 0.002536 |
| test9u.test | RUN | 0.970970 | 4.326121 | 3.749068 | 0.002988 | 0.002939 | 0.002721 |
| test10u.test | RUN | 0.960437 | 4.075972 | 3.458936 | 0.002984 | 0.003113 | 0.002724 |
| test11u.test | RUN | 0.964854 | 4.035074 | 3.600353 | 0.003095 | 0.003304 | 0.002769 |
| misc1.test | RUN | 1.712111 | 10.733104 | 7.938845 | 0.004023 | 0.004059 | 0.003643 |
| misc2.test | RUN | 1.707833 | 10.193809 | 7.677650 | 0.003527 | 0.003475 | 0.003254 |
| test_format.test | RUN | 1.811260 | 12.477506 | 8.831762 | 0.003058 | 0.002991 | 0.002738 |
| test_cycles.test | RUN | 0.836690 | 3.744466 | 2.750548 | 0.002840 | 0.003083 | 0.002859 |
| test_non_char.test | RUN | 1.507562 | 8.879031 | 6.510802 | 0.003235 | 0.003291 | 0.002771 |
| test_static.test | RUN | 0.753472 | 3.369171 | 2.476911 | 0.003071 | 0.003016 | 0.002769 |
| test_actions.test | RUN | 1.860517 | 10.549987 | 7.982003 | 0.003786 | 0.003948 | 0.003467 |
| test_assert.test | RUN | 1.072346 | 4.399691 | 3.447046 | 0.003315 | 0.003080 | 0.002970 |
| test_assert_with_placeholder.test | RUN | 1.042093 | 4.078200 | 3.189064 | 0.002812 | 0.003078 | 0.002669 |
| test_symbols.test | RUN | 2.005509 | 10.155855 | 8.780334 | 0.003926 | 0.004074 | 0.004000 |
| test_dynamic.test | RUN | 1.262637 | 6.971111 | 4.927696 | 0.003000 | 0.003090 | 0.002727 |
| test_dynamic_grammar.test | RUN | 1.301440 | 7.269850 | 5.280156 | 0.002617 | 0.003415 | 0.002822 |
| test_skip.test | RUN | 1.507209 | 7.422502 | 6.181832 | 0.003150 | 0.002892 | 0.002901 |
| multiple_defs.test | LINK | 2.435207 | 13.117223 | 10.466602 | — | — | — |
| test_basic_regex.test | COMPILE | 0.521303 | 1.021975 | 1.313999 | — | — | — |
| test_match_results.test | COMPILE | 0.369425 | 0.747693 | 0.881089 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.368855 | 0.719780 | 0.896393 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.522976 | 1.185548 | 1.265902 | — | — | — |
| test_regex_constants.test | COMPILE | 0.031584 | 0.050844 | 0.046467 | — | — | — |
| test_regex_error.test | COMPILE | 0.199507 | 0.393228 | 0.466330 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.354012 | 0.702378 | 0.820194 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.520229 | 1.150884 | 1.215957 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.332083 | 0.701445 | 0.814114 | — | — | — |
| test_regex_traits.test | COMPILE | 0.206296 | 0.382110 | 0.440514 | — | — | — |
| test_sub_match.test | COMPILE | 0.158472 | 0.313863 | 0.274140 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.081× | 1.098×, 1.063× | 0.973× |
| clang | 0.989×† | 1.024×, 0.954× | 0.952× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.005324s | 0.006630s | 0.005094s | byte equality observed |
| c_traits_u.test | 3 | 0.005458s | 0.007137s | 0.005604s | byte equality observed |
| misc1.test | 9 | 0.002155s | 0.002001s | 0.002159s | byte equality observed |
| misc2.test | 10 | 0.001941s | 0.001782s | 0.001936s | byte equality observed |
| regress.test | 3 | 0.006635s | 0.008511s | 0.006143s | byte equality observed |
| regress_u.test | 3 | 0.006787s | 0.008753s | 0.006443s | byte equality observed |
| test1.test | 10 | 0.001671s | 0.001642s | 0.001702s | byte equality observed |
| test10.test | 10 | 0.001703s | 0.001666s | 0.001662s | byte equality observed |
| test10u.test | 10 | 0.001672s | 0.001691s | 0.001664s | byte equality observed |
| test11.test | 10 | 0.001697s | 0.001651s | 0.001666s | byte equality observed |
| test11u.test | 10 | 0.001714s | 0.001713s | 0.001668s | byte equality observed |
| test1u.test | 10 | 0.001710s | 0.001701s | 0.001659s | byte equality observed |
| test2.test | 10 | 0.001771s | 0.001759s | 0.001673s | byte equality observed |
| test2u.test | 10 | 0.001761s | 0.001747s | 0.001739s | byte equality observed |
| test3.test | 10 | 0.001734s | 0.001708s | 0.001718s | byte equality observed |
| test3u.test | 10 | 0.001771s | 0.001805s | 0.001712s | byte equality observed |
| test4.test | 10 | 0.001725s | 0.001724s | 0.001664s | byte equality observed |
| test4u.test | 10 | 0.001732s | 0.001711s | 0.001666s | byte equality observed |
| test5.test | 10 | 0.001766s | 0.001706s | 0.001706s | byte equality observed |
| test5u.test | 10 | 0.001752s | 0.001758s | 0.001704s | byte equality observed |
| test6.test | 10 | 0.001715s | 0.001737s | 0.001655s | byte equality observed |
| test6u.test | 10 | 0.001709s | 0.001704s | 0.001662s | byte equality observed |
| test7.test | 10 | 0.001708s | 0.001728s | 0.001654s | byte equality observed |
| test7u.test | 10 | 0.001715s | 0.001792s | 0.001668s | byte equality observed |
| test8.test | 10 | 0.001699s | 0.001746s | 0.001657s | byte equality observed |
| test8u.test | 10 | 0.001712s | 0.001718s | 0.001639s | byte equality observed |
| test9.test | 7 | 0.001736s | 0.001779s | 0.001657s | byte equality observed |
| test9u.test | 7 | 0.001696s | 0.001676s | 0.001688s | byte equality observed |
| test_actions.test | 9 | 0.002207s | 0.002273s | 0.002156s | byte equality observed |
| test_assert.test | 10 | 0.001821s | 0.001816s | 0.001779s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001672s | 0.001678s | 0.001636s | byte equality observed |
| test_cycles.test | 10 | 0.001722s | 0.001722s | 0.001674s | byte equality observed |
| test_dynamic.test | 10 | 0.001680s | 0.001711s | 0.001649s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001838s | 0.001820s | 0.001782s | byte equality observed |
| test_format.test | 10 | 0.001780s | 0.001764s | 0.001757s | byte equality observed |
| test_non_char.test | 9 | 0.001774s | 0.001768s | 0.001719s | byte equality observed |
| test_skip.test | 10 | 0.001662s | 0.001659s | 0.001607s | byte equality observed |
| test_static.test | 10 | 0.001589s | 0.001636s | 0.001561s | byte equality observed |
| test_symbols.test | 9 | 0.002098s | 0.002130s | 0.002085s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
