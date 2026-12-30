# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.632816 | 16.615660 | 11.599704 | 0.009853 | 0.011490 | 0.008130 |
| regress_u.test | RUN | 2.780584 | 16.999850 | 11.802445 | 0.008848 | 0.011660 | 0.008862 |
| c_traits.test | RUN | 2.602510 | 16.268291 | 11.163572 | 0.007292 | 0.010362 | 0.007924 |
| c_traits_u.test | RUN | 2.746651 | 16.965553 | 11.683444 | 0.007425 | 0.010915 | 0.007722 |
| test1.test | RUN | 0.976172 | 4.219964 | 3.349169 | 0.002763 | 0.003323 | 0.002988 |
| test2.test | RUN | 1.282457 | 5.937829 | 4.977571 | 0.003113 | 0.003334 | 0.003177 |
| test3.test | RUN | 1.289322 | 5.923147 | 5.096641 | 0.002906 | 0.003362 | 0.003303 |
| test4.test | RUN | 1.098597 | 4.886968 | 4.140353 | 0.003326 | 0.003222 | 0.003191 |
| test5.test | RUN | 1.162239 | 5.258459 | 4.566088 | 0.002676 | 0.003283 | 0.003198 |
| test6.test | RUN | 1.039560 | 4.470942 | 3.815241 | 0.003060 | 0.003105 | 0.003010 |
| test7.test | RUN | 0.995748 | 4.491145 | 3.824225 | 0.002953 | 0.003216 | 0.002967 |
| test8.test | RUN | 0.993178 | 4.343697 | 3.702637 | 0.002989 | 0.003303 | 0.003283 |
| test9.test | RUN | 1.068237 | 4.634668 | 4.227577 | 0.003335 | 0.003648 | 0.003112 |
| test10.test | RUN | 1.048643 | 4.455642 | 3.894429 | 0.002782 | 0.003217 | 0.002905 |
| test11.test | RUN | 1.035062 | 4.339552 | 3.865555 | 0.002885 | 0.003179 | 0.003197 |
| test1u.test | RUN | 0.956595 | 4.095407 | 3.334503 | 0.003200 | 0.003085 | 0.003320 |
| test2u.test | RUN | 1.290408 | 5.938924 | 5.294060 | 0.003357 | 0.003014 | 0.003317 |
| test3u.test | RUN | 1.306870 | 6.020882 | 5.394260 | 0.003115 | 0.003122 | 0.003313 |
| test4u.test | RUN | 1.124437 | 4.662669 | 4.261928 | 0.003427 | 0.003478 | 0.003142 |
| test5u.test | RUN | 1.169641 | 5.286052 | 4.804010 | 0.003278 | 0.003376 | 0.003306 |
| test6u.test | RUN | 1.095556 | 4.412552 | 3.992686 | 0.003325 | 0.003174 | 0.003222 |
| test7u.test | RUN | 1.072290 | 4.678296 | 4.010705 | 0.002855 | 0.003213 | 0.003069 |
| test8u.test | RUN | 1.000749 | 4.235723 | 3.765460 | 0.003048 | 0.003312 | 0.003002 |
| test9u.test | RUN | 1.110220 | 4.539156 | 4.227602 | 0.003259 | 0.003362 | 0.003176 |
| test10u.test | RUN | 1.082830 | 4.243779 | 3.916754 | 0.003186 | 0.003159 | 0.003183 |
| test11u.test | RUN | 1.041988 | 4.206404 | 4.072057 | 0.003367 | 0.003371 | 0.002996 |
| misc1.test | RUN | 1.902092 | 10.929590 | 9.089768 | 0.004069 | 0.004149 | 0.004191 |
| misc2.test | RUN | 1.959603 | 10.387095 | 8.794794 | 0.003917 | 0.003782 | 0.003950 |
| test_format.test | RUN | 1.983768 | 12.737857 | 10.454410 | 0.003768 | 0.003341 | 0.003362 |
| test_cycles.test | RUN | 0.936322 | 3.825329 | 3.214652 | 0.003293 | 0.003372 | 0.003064 |
| test_non_char.test | RUN | 1.666658 | 8.966307 | 7.926762 | 0.003246 | 0.003388 | 0.003373 |
| test_static.test | RUN | 0.862855 | 3.469445 | 3.007230 | 0.003318 | 0.002940 | 0.003236 |
| test_actions.test | RUN | 2.016238 | 10.627261 | 9.506353 | 0.004041 | 0.004338 | 0.004002 |
| test_assert.test | RUN | 1.152496 | 4.489741 | 4.194068 | 0.003522 | 0.004078 | 0.003436 |
| test_assert_with_placeholder.test | RUN | 1.088969 | 4.129670 | 3.836638 | 0.002922 | 0.003001 | 0.003138 |
| test_symbols.test | RUN | 2.159213 | 10.440216 | 10.491161 | 0.004878 | 0.003811 | 0.004365 |
| test_dynamic.test | RUN | 1.378219 | 7.021208 | 5.997636 | 0.003306 | 0.002982 | 0.003155 |
| test_dynamic_grammar.test | RUN | 1.433959 | 7.346794 | 6.308691 | 0.003681 | 0.003370 | 0.003522 |
| test_skip.test | RUN | 1.665329 | 7.575782 | 7.258676 | 0.003502 | 0.003331 | 0.003129 |
| multiple_defs.test | LINK | 2.754821 | 13.540873 | 11.888582 | — | — | — |
| test_basic_regex.test | COMPILE | 0.590289 | 1.076127 | 1.436251 | — | — | — |
| test_match_results.test | COMPILE | 0.407764 | 0.744222 | 0.998781 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.388863 | 0.733912 | 0.999736 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.550979 | 1.159115 | 1.461930 | — | — | — |
| test_regex_constants.test | COMPILE | 0.033605 | 0.052960 | 0.057507 | — | — | — |
| test_regex_error.test | COMPILE | 0.214896 | 0.371772 | 0.557636 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.374684 | 0.706982 | 0.929211 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.567396 | 1.171785 | 1.256119 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.368977 | 0.722133 | 0.919173 | — | — | — |
| test_regex_traits.test | COMPILE | 0.223649 | 0.391136 | 0.497437 | — | — | — |
| test_sub_match.test | COMPILE | 0.171073 | 0.250854 | 0.325883 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.065× | 1.077×, 1.053× | 0.975× |
| clang | 0.940× | 0.947×, 0.934× | 1.034× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.006324s | 0.008915s | 0.005861s | byte equality observed |
| c_traits_u.test | 3 | 0.006784s | 0.009224s | 0.006277s | byte equality observed |
| misc1.test | 5 | 0.002626s | 0.002594s | 0.002397s | byte equality observed |
| misc2.test | 7 | 0.002314s | 0.002314s | 0.002066s | byte equality observed |
| regress.test | 3 | 0.008006s | 0.010045s | 0.006835s | byte equality observed |
| regress_u.test | 3 | 0.008105s | 0.010176s | 0.006947s | byte equality observed |
| test1.test | 6 | 0.002083s | 0.002104s | 0.001853s | byte equality observed |
| test10.test | 5 | 0.002012s | 0.002105s | 0.001825s | byte equality observed |
| test10u.test | 6 | 0.001988s | 0.001994s | 0.001872s | byte equality observed |
| test11.test | 7 | 0.001944s | 0.001986s | 0.001844s | byte equality observed |
| test11u.test | 7 | 0.001951s | 0.001960s | 0.001827s | byte equality observed |
| test1u.test | 6 | 0.001997s | 0.002003s | 0.001856s | byte equality observed |
| test2.test | 7 | 0.002020s | 0.002026s | 0.001881s | byte equality observed |
| test2u.test | 7 | 0.002054s | 0.002052s | 0.001932s | byte equality observed |
| test3.test | 7 | 0.002010s | 0.002054s | 0.001922s | byte equality observed |
| test3u.test | 6 | 0.001989s | 0.002086s | 0.001882s | byte equality observed |
| test4.test | 7 | 0.001975s | 0.001977s | 0.001883s | byte equality observed |
| test4u.test | 7 | 0.002010s | 0.001976s | 0.001845s | byte equality observed |
| test5.test | 7 | 0.001955s | 0.001999s | 0.001872s | byte equality observed |
| test5u.test | 6 | 0.002001s | 0.002000s | 0.001875s | byte equality observed |
| test6.test | 6 | 0.001969s | 0.001979s | 0.001799s | byte equality observed |
| test6u.test | 8 | 0.001934s | 0.001954s | 0.001849s | byte equality observed |
| test7.test | 9 | 0.001966s | 0.001983s | 0.001822s | byte equality observed |
| test7u.test | 10 | 0.001952s | 0.001993s | 0.001838s | byte equality observed |
| test8.test | 10 | 0.001924s | 0.002002s | 0.001824s | byte equality observed |
| test8u.test | 10 | 0.001965s | 0.001957s | 0.001830s | byte equality observed |
| test9.test | 10 | 0.001990s | 0.001960s | 0.001863s | byte equality observed |
| test9u.test | 10 | 0.001982s | 0.001965s | 0.001838s | byte equality observed |
| test_actions.test | 8 | 0.002564s | 0.002564s | 0.002441s | byte equality observed |
| test_assert.test | 9 | 0.002100s | 0.002027s | 0.001975s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001942s | 0.001898s | 0.001811s | byte equality observed |
| test_cycles.test | 10 | 0.002029s | 0.001938s | 0.001837s | byte equality observed |
| test_dynamic.test | 10 | 0.002005s | 0.001948s | 0.001823s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.002106s | 0.002067s | 0.001955s | byte equality observed |
| test_format.test | 10 | 0.002048s | 0.002030s | 0.001914s | byte equality observed |
| test_non_char.test | 9 | 0.002050s | 0.001988s | 0.001874s | byte equality observed |
| test_skip.test | 10 | 0.001926s | 0.001879s | 0.001795s | byte equality observed |
| test_static.test | 9 | 0.001793s | 0.001792s | 0.001696s | byte equality observed |
| test_symbols.test | 7 | 0.002388s | 0.002370s | 0.002247s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
