# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.703388 | 17.296354 | 13.270942 | 0.009595 | 0.011381 | 0.008796 |
| regress_u.test | RUN | 2.797381 | 17.907650 | 13.120599 | 0.009233 | 0.011578 | 0.008838 |
| c_traits.test | RUN | 2.653983 | 17.317624 | 12.945886 | 0.007904 | 0.009173 | 0.007211 |
| c_traits_u.test | RUN | 2.826587 | 17.941156 | 13.025052 | 0.007752 | 0.009484 | 0.007444 |
| test1.test | RUN | 0.954151 | 4.322334 | 3.800676 | 0.002413 | 0.002200 | 0.002468 |
| test2.test | RUN | 1.319385 | 6.248361 | 5.471116 | 0.002132 | 0.002568 | 0.002189 |
| test3.test | RUN | 1.312809 | 6.235109 | 5.492959 | 0.002461 | 0.002516 | 0.002034 |
| test4.test | RUN | 1.137559 | 5.073279 | 4.396988 | 0.002515 | 0.002340 | 0.002311 |
| test5.test | RUN | 1.206069 | 5.514427 | 4.798932 | 0.002295 | 0.002324 | 0.002236 |
| test6.test | RUN | 1.061829 | 4.562262 | 4.033111 | 0.002106 | 0.002502 | 0.002086 |
| test7.test | RUN | 1.025194 | 4.718892 | 4.069402 | 0.002174 | 0.002408 | 0.002292 |
| test8.test | RUN | 1.017319 | 4.450710 | 3.973581 | 0.002605 | 0.002499 | 0.002236 |
| test9.test | RUN | 1.106737 | 4.900415 | 4.469505 | 0.002366 | 0.002318 | 0.002396 |
| test10.test | RUN | 1.091808 | 4.635768 | 4.143987 | 0.002250 | 0.002350 | 0.002280 |
| test11.test | RUN | 1.054744 | 4.570968 | 4.089970 | 0.002268 | 0.002394 | 0.002414 |
| test1u.test | RUN | 0.955376 | 4.312054 | 3.578036 | 0.002371 | 0.002493 | 0.002445 |
| test2u.test | RUN | 1.350224 | 6.368584 | 5.536191 | 0.002509 | 0.002546 | 0.002520 |
| test3u.test | RUN | 1.377091 | 6.591494 | 5.722330 | 0.002343 | 0.002537 | 0.002472 |
| test4u.test | RUN | 1.159222 | 5.083159 | 4.412522 | 0.002658 | 0.002336 | 0.002508 |
| test5u.test | RUN | 1.251253 | 5.651755 | 4.972873 | 0.002440 | 0.002479 | 0.002454 |
| test6u.test | RUN | 1.132992 | 4.698620 | 4.191523 | 0.002313 | 0.002419 | 0.002334 |
| test7u.test | RUN | 1.104766 | 4.947808 | 4.325145 | 0.002366 | 0.002531 | 0.002253 |
| test8u.test | RUN | 1.047724 | 4.610855 | 3.927919 | 0.002358 | 0.002612 | 0.002492 |
| test9u.test | RUN | 1.117521 | 4.977276 | 4.538005 | 0.002258 | 0.002519 | 0.002485 |
| test10u.test | RUN | 1.083871 | 4.634526 | 4.161172 | 0.002263 | 0.002310 | 0.002464 |
| test11u.test | RUN | 1.099202 | 4.678913 | 4.355440 | 0.002292 | 0.002435 | 0.002359 |
| misc1.test | RUN | 2.042927 | 12.139256 | 9.380262 | 0.002319 | 0.003014 | 0.002752 |
| misc2.test | RUN | 1.995883 | 11.458088 | 9.149217 | 0.002471 | 0.002413 | 0.002499 |
| test_format.test | RUN | 2.105035 | 13.937327 | 10.509424 | 0.002335 | 0.002585 | 0.002247 |
| test_cycles.test | RUN | 0.923831 | 4.144337 | 3.282147 | 0.002446 | 0.002332 | 0.002177 |
| test_non_char.test | RUN | 1.761674 | 9.695116 | 7.822155 | 0.002612 | 0.002373 | 0.002213 |
| test_static.test | RUN | 0.861771 | 3.737802 | 2.876963 | 0.002308 | 0.002283 | 0.002119 |
| test_actions.test | RUN | 2.100875 | 11.481900 | 9.418120 | 0.002760 | 0.003099 | 0.002645 |
| test_assert.test | RUN | 1.177809 | 4.925838 | 4.277924 | 0.002300 | 0.002241 | 0.002470 |
| test_assert_with_placeholder.test | RUN | 1.110679 | 4.436791 | 3.889810 | 0.002187 | 0.002489 | 0.002098 |
| test_symbols.test | RUN | 2.197291 | 11.160963 | 10.723396 | 0.002909 | 0.002729 | 0.002848 |
| test_dynamic.test | RUN | 1.394820 | 7.555253 | 6.099572 | 0.002515 | 0.002377 | 0.002189 |
| test_dynamic_grammar.test | RUN | 1.486164 | 8.088617 | 6.437584 | 0.002501 | 0.002664 | 0.002525 |
| test_skip.test | RUN | 1.664798 | 8.244523 | 7.380272 | 0.002414 | 0.002326 | 0.002464 |
| multiple_defs.test | LINK | 2.787705 | 14.656089 | 12.549668 | — | — | — |
| test_basic_regex.test | COMPILE | 0.576918 | 1.146009 | 1.586571 | — | — | — |
| test_match_results.test | COMPILE | 0.370457 | 0.778099 | 1.074721 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.379721 | 0.796620 | 1.056122 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.578880 | 1.261104 | 1.599472 | — | — | — |
| test_regex_constants.test | COMPILE | 0.029668 | 0.050170 | 0.055355 | — | — | — |
| test_regex_error.test | COMPILE | 0.205790 | 0.416438 | 0.561046 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.371515 | 0.776156 | 1.026448 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.526905 | 1.276955 | 1.474340 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.372428 | 0.773140 | 0.878066 | — | — | — |
| test_regex_traits.test | COMPILE | 0.214479 | 0.407003 | 0.539625 | — | — | — |
| test_sub_match.test | COMPILE | 0.176239 | 0.325824 | 0.409478 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.036× | 1.042×, 1.031× | 0.994× |
| clang | 0.987× | 0.994×, 0.980× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 3 | 0.006451s | 0.007857s | 0.006404s | byte equality observed |
| c_traits_u.test | 3 | 0.006935s | 0.008204s | 0.006789s | byte equality observed |
| misc1.test | 9 | 0.001956s | 0.001863s | 0.001881s | byte equality observed |
| misc2.test | 10 | 0.001699s | 0.001614s | 0.001684s | byte equality observed |
| regress.test | 3 | 0.008077s | 0.008777s | 0.007408s | byte equality observed |
| regress_u.test | 3 | 0.008158s | 0.009299s | 0.007744s | byte equality observed |
| test1.test | 10 | 0.001542s | 0.001551s | 0.001519s | byte equality observed |
| test10.test | 10 | 0.001551s | 0.001475s | 0.001514s | byte equality observed |
| test10u.test | 10 | 0.001533s | 0.001492s | 0.001528s | byte equality observed |
| test11.test | 10 | 0.001538s | 0.001482s | 0.001524s | byte equality observed |
| test11u.test | 10 | 0.001561s | 0.001503s | 0.001564s | byte equality observed |
| test1u.test | 10 | 0.001524s | 0.001513s | 0.001557s | byte equality observed |
| test2.test | 10 | 0.001563s | 0.001589s | 0.001591s | byte equality observed |
| test2u.test | 10 | 0.001572s | 0.001601s | 0.001607s | byte equality observed |
| test3.test | 10 | 0.001599s | 0.001566s | 0.001600s | byte equality observed |
| test3u.test | 10 | 0.001600s | 0.001585s | 0.001581s | byte equality observed |
| test4.test | 10 | 0.001562s | 0.001539s | 0.001533s | byte equality observed |
| test4u.test | 7 | 0.001611s | 0.001565s | 0.001586s | byte equality observed |
| test5.test | 8 | 0.001555s | 0.001562s | 0.001566s | byte equality observed |
| test5u.test | 10 | 0.001596s | 0.001551s | 0.001602s | byte equality observed |
| test6.test | 10 | 0.001578s | 0.001532s | 0.001538s | byte equality observed |
| test6u.test | 10 | 0.001583s | 0.001501s | 0.001535s | byte equality observed |
| test7.test | 10 | 0.001568s | 0.001530s | 0.001561s | byte equality observed |
| test7u.test | 10 | 0.001558s | 0.001478s | 0.001550s | byte equality observed |
| test8.test | 8 | 0.001545s | 0.001506s | 0.001557s | byte equality observed |
| test8u.test | 10 | 0.001555s | 0.001542s | 0.001506s | byte equality observed |
| test9.test | 10 | 0.001567s | 0.001550s | 0.001527s | byte equality observed |
| test9u.test | 10 | 0.001568s | 0.001550s | 0.001559s | byte equality observed |
| test_actions.test | 10 | 0.001867s | 0.001827s | 0.001798s | byte equality observed |
| test_assert.test | 10 | 0.001601s | 0.001593s | 0.001603s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.001527s | 0.001506s | 0.001494s | byte equality observed |
| test_cycles.test | 10 | 0.001570s | 0.001538s | 0.001535s | byte equality observed |
| test_dynamic.test | 10 | 0.001557s | 0.001530s | 0.001501s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001631s | 0.001592s | 0.001597s | byte equality observed |
| test_format.test | 10 | 0.001618s | 0.001608s | 0.001585s | byte equality observed |
| test_non_char.test | 10 | 0.001562s | 0.001560s | 0.001563s | byte equality observed |
| test_skip.test | 10 | 0.001516s | 0.001490s | 0.001513s | byte equality observed |
| test_static.test | 10 | 0.001473s | 0.001395s | 0.001462s | byte equality observed |
| test_symbols.test | 10 | 0.001650s | 0.001645s | 0.001694s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
