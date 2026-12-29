# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 2.583592 | 16.698148 | 12.342212 | 0.008960 | 0.010247 | 0.008017 |
| regress_u.test | RUN | 2.704859 | 17.093198 | 12.470039 | 0.009066 | 0.010841 | 0.008217 |
| c_traits.test | RUN | 2.572076 | 16.395392 | 12.036364 | 0.007298 | 0.008678 | 0.006980 |
| c_traits_u.test | RUN | 2.719033 | 17.149610 | 12.368665 | 0.007630 | 0.009832 | 0.007199 |
| test1.test | RUN | 0.891725 | 4.073553 | 3.592930 | 0.001968 | 0.002174 | 0.002256 |
| test2.test | RUN | 1.200026 | 5.910325 | 5.194017 | 0.002004 | 0.002234 | 0.002221 |
| test3.test | RUN | 1.190457 | 5.927555 | 5.313732 | 0.002189 | 0.002755 | 0.001975 |
| test4.test | RUN | 1.045443 | 4.856801 | 4.309109 | 0.002286 | 0.002176 | 0.002115 |
| test5.test | RUN | 1.106411 | 5.285678 | 4.687068 | 0.002247 | 0.002215 | 0.002050 |
| test6.test | RUN | 0.988418 | 4.420261 | 3.907550 | 0.002065 | 0.002147 | 0.001935 |
| test7.test | RUN | 0.950006 | 4.552293 | 3.936960 | 0.002190 | 0.002062 | 0.001911 |
| test8.test | RUN | 0.940845 | 4.366406 | 3.763089 | 0.002142 | 0.002090 | 0.001862 |
| test9.test | RUN | 1.018314 | 4.774446 | 4.265422 | 0.002124 | 0.002204 | 0.002011 |
| test10.test | RUN | 1.001207 | 4.496363 | 3.991766 | 0.001788 | 0.002179 | 0.001867 |
| test11.test | RUN | 0.959985 | 4.376880 | 3.881701 | 0.002100 | 0.002308 | 0.001875 |
| test1u.test | RUN | 0.895980 | 4.067838 | 3.361202 | 0.002322 | 0.002177 | 0.001907 |
| test2u.test | RUN | 1.220400 | 6.131557 | 5.194655 | 0.002114 | 0.002129 | 0.001883 |
| test3u.test | RUN | 1.240979 | 6.297026 | 5.373824 | 0.002055 | 0.002258 | 0.001943 |
| test4u.test | RUN | 1.054996 | 4.828698 | 4.141674 | 0.002205 | 0.002136 | 0.001912 |
| test5u.test | RUN | 1.139931 | 5.324748 | 4.645340 | 0.002182 | 0.002217 | 0.002062 |
| test6u.test | RUN | 1.030526 | 4.449482 | 3.901351 | 0.002163 | 0.002309 | 0.002029 |
| test7u.test | RUN | 0.992528 | 4.644999 | 4.019671 | 0.002125 | 0.002177 | 0.001838 |
| test8u.test | RUN | 0.947916 | 4.309534 | 3.803820 | 0.002175 | 0.002125 | 0.001967 |
| test9u.test | RUN | 1.019238 | 4.628761 | 4.308940 | 0.002074 | 0.002259 | 0.001915 |
| test10u.test | RUN | 1.017219 | 4.374876 | 3.870000 | 0.002321 | 0.002088 | 0.001874 |
| test11u.test | RUN | 1.016148 | 4.385500 | 4.058012 | 0.002334 | 0.002132 | 0.001960 |
| misc1.test | RUN | 1.893244 | 11.347848 | 9.024835 | 0.002666 | 0.002471 | 0.002206 |
| misc2.test | RUN | 1.877741 | 10.808038 | 8.688537 | 0.002463 | 0.002220 | 0.002217 |
| test_format.test | RUN | 2.037113 | 13.390574 | 10.040756 | 0.002330 | 0.002364 | 0.002059 |
| test_cycles.test | RUN | 0.849085 | 3.924067 | 3.156213 | 0.002123 | 0.002001 | 0.001902 |
| test_non_char.test | RUN | 1.639878 | 9.238391 | 7.411827 | 0.002327 | 0.002233 | 0.002108 |
| test_static.test | RUN | 0.774163 | 3.533814 | 2.825557 | 0.002054 | 0.002119 | 0.002151 |
| test_actions.test | RUN | 1.896290 | 10.878110 | 9.132282 | 0.002675 | 0.002646 | 0.002410 |
| test_assert.test | RUN | 1.093447 | 4.651983 | 4.121287 | 0.002212 | 0.002224 | 0.002078 |
| test_assert_with_placeholder.test | RUN | 1.031324 | 4.161863 | 3.716727 | 0.002048 | 0.002089 | 0.001812 |
| test_symbols.test | RUN | 2.005196 | 10.731030 | 10.175098 | 0.002475 | 0.002567 | 0.002522 |
| test_dynamic.test | RUN | 1.355855 | 7.359696 | 5.968628 | 0.002174 | 0.002264 | 0.002045 |
| test_dynamic_grammar.test | RUN | 1.392887 | 7.821211 | 6.079050 | 0.002234 | 0.002202 | 0.002360 |
| test_skip.test | RUN | 1.561060 | 7.830543 | 7.129819 | 0.002046 | 0.002118 | 0.002053 |
| multiple_defs.test | LINK | 2.623086 | 14.258604 | 12.063546 | — | — | — |
| test_basic_regex.test | COMPILE | 0.512419 | 1.119020 | 1.480187 | — | — | — |
| test_match_results.test | COMPILE | 0.342542 | 0.750352 | 1.037243 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.342994 | 0.752028 | 1.005145 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.520166 | 1.213996 | 1.511722 | — | — | — |
| test_regex_constants.test | COMPILE | 0.025439 | 0.047994 | 0.052957 | — | — | — |
| test_regex_error.test | COMPILE | 0.186962 | 0.402070 | 0.539229 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.339393 | 0.749855 | 0.961698 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.475965 | 1.211390 | 1.320817 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.318940 | 0.752625 | 0.955981 | — | — | — |
| test_regex_traits.test | COMPILE | 0.195946 | 0.405453 | 0.512759 | — | — | — |
| test_sub_match.test | COMPILE | 0.161418 | 0.327475 | 0.334262 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.103× | 1.105×, 1.100× | 1.003× |
| clang | 0.980× | 0.974×, 0.987× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 4 | 0.004760s | 0.006354s | 0.004864s | byte equality observed |
| c_traits_u.test | 3 | 0.005120s | 0.006802s | 0.005028s | byte equality observed |
| misc1.test | 10 | 0.001542s | 0.001556s | 0.001511s | byte equality observed |
| misc2.test | 10 | 0.001408s | 0.001383s | 0.001347s | byte equality observed |
| regress.test | 3 | 0.005887s | 0.007219s | 0.005383s | byte equality observed |
| regress_u.test | 3 | 0.005776s | 0.007538s | 0.005685s | byte equality observed |
| test1.test | 10 | 0.001272s | 0.001285s | 0.001283s | byte equality observed |
| test10.test | 10 | 0.001261s | 0.001310s | 0.001283s | byte equality observed |
| test10u.test | 10 | 0.001289s | 0.001267s | 0.001275s | byte equality observed |
| test11.test | 10 | 0.001289s | 0.001271s | 0.001253s | byte equality observed |
| test11u.test | 10 | 0.001302s | 0.001286s | 0.001261s | byte equality observed |
| test1u.test | 10 | 0.001290s | 0.001304s | 0.001253s | byte equality observed |
| test2.test | 10 | 0.001332s | 0.001331s | 0.001278s | byte equality observed |
| test2u.test | 10 | 0.001315s | 0.001336s | 0.001285s | byte equality observed |
| test3.test | 10 | 0.001315s | 0.001351s | 0.001288s | byte equality observed |
| test3u.test | 10 | 0.001306s | 0.001346s | 0.001304s | byte equality observed |
| test4.test | 10 | 0.001290s | 0.001297s | 0.001266s | byte equality observed |
| test4u.test | 10 | 0.001297s | 0.001299s | 0.001297s | byte equality observed |
| test5.test | 10 | 0.001300s | 0.001323s | 0.001278s | byte equality observed |
| test5u.test | 10 | 0.001289s | 0.001308s | 0.001278s | byte equality observed |
| test6.test | 10 | 0.001296s | 0.001307s | 0.001256s | byte equality observed |
| test6u.test | 10 | 0.001275s | 0.001285s | 0.001249s | byte equality observed |
| test7.test | 10 | 0.001286s | 0.001295s | 0.001259s | byte equality observed |
| test7u.test | 10 | 0.001298s | 0.001301s | 0.001276s | byte equality observed |
| test8.test | 10 | 0.001297s | 0.001305s | 0.001252s | byte equality observed |
| test8u.test | 10 | 0.001308s | 0.001306s | 0.001267s | byte equality observed |
| test9.test | 10 | 0.001291s | 0.001311s | 0.001284s | byte equality observed |
| test9u.test | 10 | 0.001291s | 0.001323s | 0.001300s | byte equality observed |
| test_actions.test | 10 | 0.001510s | 0.001542s | 0.001492s | byte equality observed |
| test_assert.test | 10 | 0.001336s | 0.001347s | 0.001335s | byte equality observed |
| test_assert_with_placeholder.test | 10 | 0.001262s | 0.001251s | 0.001269s | byte equality observed |
| test_cycles.test | 10 | 0.001278s | 0.001290s | 0.001294s | byte equality observed |
| test_dynamic.test | 10 | 0.001293s | 0.001291s | 0.001288s | byte equality observed |
| test_dynamic_grammar.test | 10 | 0.001345s | 0.001363s | 0.001308s | byte equality observed |
| test_format.test | 10 | 0.001325s | 0.001337s | 0.001325s | byte equality observed |
| test_non_char.test | 10 | 0.001321s | 0.001283s | 0.001297s | byte equality observed |
| test_skip.test | 10 | 0.001262s | 0.001304s | 0.001252s | byte equality observed |
| test_static.test | 10 | 0.001275s | 0.001246s | 0.001251s | byte equality observed |
| test_symbols.test | 10 | 0.001448s | 0.001468s | 0.001415s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
