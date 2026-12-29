# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.441245 | 16.723997 | 13.073208 | 0.008592 | 0.010344 | 0.008609 |
| regress_u.test | RUN | 2.625202 | 17.624033 | 13.183035 | 0.009003 | 0.010842 | 0.009257 |
| c_traits.test | RUN | 2.497818 | 16.778256 | 12.533138 | 0.007193 | 0.008810 | 0.007704 |
| c_traits_u.test | RUN | 2.648177 | 17.495922 | 13.183293 | 0.007483 | 0.009568 | 0.007798 |
| test1.test | RUN | 0.918229 | 4.248017 | 3.793116 | 0.002232 | 0.002430 | 0.002582 |
| test2.test | RUN | 1.238767 | 6.059164 | 5.535006 | 0.002050 | 0.002338 | 0.002340 |
| test3.test | RUN | 1.215925 | 6.035770 | 5.557484 | 0.002260 | 0.002468 | 0.002349 |
| test4.test | RUN | 1.025194 | 4.864794 | 4.596757 | 0.002185 | 0.002238 | 0.002312 |
| test5.test | RUN | 1.087338 | 5.280294 | 4.964147 | 0.002312 | 0.002454 | 0.002563 |
| test6.test | RUN | 0.982908 | 4.352787 | 4.150558 | 0.002271 | 0.002340 | 0.002537 |
| test7.test | RUN | 0.970173 | 4.553871 | 4.099462 | 0.001952 | 0.002388 | 0.002449 |
| test8.test | RUN | 0.958697 | 4.404023 | 4.007059 | 0.002251 | 0.002238 | 0.002277 |
| test9.test | RUN | 1.042408 | 4.722355 | 4.545756 | 0.002277 | 0.002327 | 0.002324 |
| test10.test | RUN | 1.013115 | 4.449369 | 4.211234 | 0.002180 | 0.002340 | 0.002398 |
| test11.test | RUN | 0.985742 | 4.346182 | 4.099457 | 0.002010 | 0.002426 | 0.002449 |
| test1u.test | RUN | 0.906835 | 4.135801 | 3.536869 | 0.002246 | 0.002227 | 0.002402 |
| test2u.test | RUN | 1.259380 | 5.971743 | 5.576015 | 0.002396 | 0.002504 | 0.002410 |
| test3u.test | RUN | 1.254519 | 6.206019 | 5.759333 | 0.002171 | 0.002336 | 0.002639 |
| test4u.test | RUN | 1.056047 | 4.831356 | 4.445255 | 0.002189 | 0.002221 | 0.002419 |
| test5u.test | RUN | 1.150498 | 5.349307 | 4.968961 | 0.002272 | 0.002444 | 0.002509 |
| test6u.test | RUN | 1.045469 | 4.402238 | 4.211391 | 0.002583 | 0.002444 | 0.002257 |
| test7u.test | RUN | 0.986693 | 4.693661 | 4.318772 | 0.002220 | 0.002291 | 0.002300 |
| test8u.test | RUN | 0.941312 | 4.332835 | 3.961935 | 0.002241 | 0.002144 | 0.002265 |
| test9u.test | RUN | 1.024434 | 4.706706 | 4.502827 | 0.002078 | 0.002359 | 0.002488 |
| test10u.test | RUN | 1.002482 | 4.413555 | 4.177239 | 0.002256 | 0.002173 | 0.002377 |
| test11u.test | RUN | 1.017583 | 4.412602 | 4.332431 | 0.002265 | 0.002393 | 0.002186 |
| misc1.test | RUN | 1.885960 | 11.591859 | 9.637170 | 0.002965 | 0.002690 | 0.003009 |
| misc2.test | RUN | 1.874851 | 10.957379 | 9.412321 | 0.002277 | 0.002617 | 0.002386 |
| test_format.test | RUN | 1.998561 | 13.344589 | 10.721261 | 0.002357 | 0.002575 | 0.002411 |
| test_cycles.test | RUN | 0.835346 | 3.944017 | 3.451215 | 0.001911 | 0.002188 | 0.002417 |
| test_non_char.test | RUN | 1.588109 | 9.325471 | 8.016835 | 0.002401 | 0.002460 | 0.002373 |
| test_static.test | RUN | 0.773703 | 3.629591 | 2.967824 | 0.002406 | 0.002348 | 0.002277 |
| test_actions.test | RUN | 1.935937 | 11.478445 | 9.959948 | 0.002623 | 0.002953 | 0.002744 |
| test_assert.test | RUN | 1.103328 | 4.928136 | 4.415894 | 0.002435 | 0.002655 | 0.002568 |
| test_assert_with_placeholder.test | RUN | 1.062053 | 4.418985 | 4.012564 | 0.002293 | 0.002332 | 0.002529 |
| test_symbols.test | RUN | 2.070935 | 11.196955 | 10.829643 | 0.002640 | 0.002660 | 0.003226 |
| test_dynamic.test | RUN | 1.338146 | 7.345800 | 6.418542 | 0.002478 | 0.002358 | 0.002413 |
| test_dynamic_grammar.test | RUN | 1.364533 | 7.780157 | 6.354214 | 0.002432 | 0.002187 | 0.002512 |
| test_skip.test | RUN | 1.571708 | 7.967143 | 7.643888 | 0.001970 | 0.002149 | 0.002320 |
| multiple_defs.test | LINK | 2.608531 | 14.373529 | 12.808305 | — | — | — |
| test_basic_regex.test | COMPILE | 0.506315 | 1.102730 | 1.636287 | — | — | — |
| test_match_results.test | COMPILE | 0.335502 | 0.755282 | 1.046535 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.336799 | 0.762367 | 1.087693 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.509514 | 1.229302 | 1.565535 | — | — | — |
| test_regex_constants.test | COMPILE | 0.027822 | 0.049648 | 0.057155 | — | — | — |
| test_regex_error.test | COMPILE | 0.189757 | 0.405565 | 0.573706 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.333291 | 0.780322 | 1.012394 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.484026 | 1.268950 | 1.430565 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.335884 | 0.777053 | 0.921090 | — | — | — |
| test_regex_traits.test | COMPILE | 0.196140 | 0.413141 | 0.539180 | — | — | — |
| test_sub_match.test | COMPILE | 0.159185 | 0.326985 | 0.410129 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.058× | 1.080×, 1.035× | 1.022× |
| clang | 0.961× | 0.972×, 0.950× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.006484s | 0.008064s | 0.006273s | byte equality observed |
| c_traits_u.test | 3 | 0.006963s | 0.008409s | 0.006455s | byte equality observed |
| misc1.test | 10 | 0.001947s | 0.001831s | 0.001923s | byte equality observed |
| misc2.test | 10 | 0.001745s | 0.001647s | 0.001701s | byte equality observed |
| regress.test | 3 | 0.008025s | 0.009107s | 0.007001s | byte equality observed |
| regress_u.test | 3 | 0.007940s | 0.009366s | 0.007242s | byte equality observed |
| test1.test | 10 | 0.001597s | 0.001580s | 0.001477s | byte equality observed |
| test10.test | 10 | 0.001564s | 0.001505s | 0.001497s | byte equality observed |
| test10u.test | 10 | 0.001575s | 0.001493s | 0.001485s | byte equality observed |
| test11.test | 10 | 0.001567s | 0.001499s | 0.001512s | byte equality observed |
| test11u.test | 10 | 0.001573s | 0.001523s | 0.001575s | byte equality observed |
| test1u.test | 10 | 0.001589s | 0.001551s | 0.001571s | byte equality observed |
| test2.test | 10 | 0.001594s | 0.001576s | 0.001588s | byte equality observed |
| test2u.test | 10 | 0.001600s | 0.001596s | 0.001583s | byte equality observed |
| test3.test | 10 | 0.001637s | 0.001639s | 0.001562s | byte equality observed |
| test3u.test | 10 | 0.001626s | 0.001602s | 0.001596s | byte equality observed |
| test4.test | 10 | 0.001598s | 0.001569s | 0.001553s | byte equality observed |
| test4u.test | 10 | 0.001569s | 0.001555s | 0.001572s | byte equality observed |
| test5.test | 10 | 0.001582s | 0.001608s | 0.001554s | byte equality observed |
| test5u.test | 10 | 0.001584s | 0.001596s | 0.001563s | byte equality observed |
| test6.test | 10 | 0.001589s | 0.001556s | 0.001524s | byte equality observed |
| test6u.test | 10 | 0.001568s | 0.001552s | 0.001574s | byte equality observed |
| test7.test | 10 | 0.001575s | 0.001548s | 0.001533s | byte equality observed |
| test7u.test | 10 | 0.001600s | 0.001547s | 0.001552s | byte equality observed |
| test8.test | 10 | 0.001572s | 0.001539s | 0.001509s | byte equality observed |
| test8u.test | 10 | 0.001578s | 0.001528s | 0.001550s | byte equality observed |
| test9.test | 10 | 0.001549s | 0.001617s | 0.001580s | byte equality observed |
| test9u.test | 10 | 0.001566s | 0.001587s | 0.001583s | byte equality observed |
| test_actions.test | 10 | 0.001885s | 0.001901s | 0.001854s | byte equality observed |
| test_assert.test | 10 | 0.001637s | 0.001641s | 0.001598s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001559s | 0.001539s | 0.001525s | byte equality observed |
| test_cycles.test | 10 | 0.001618s | 0.001584s | 0.001549s | byte equality observed |
| test_dynamic.test | 10 | 0.001587s | 0.001510s | 0.001568s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001697s | 0.001621s | 0.001634s | byte equality observed |
| test_format.test | 10 | 0.001674s | 0.001654s | 0.001626s | byte equality observed |
| test_non_char.test | 10 | 0.001613s | 0.001557s | 0.001574s | byte equality observed |
| test_skip.test | 10 | 0.001553s | 0.001485s | 0.001525s | byte equality observed |
| test_static.test | 10 | 0.001484s | 0.001413s | 0.001494s | byte equality observed |
| test_symbols.test | 10 | 0.001649s | 0.001649s | 0.001629s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
