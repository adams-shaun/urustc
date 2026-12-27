# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.693343 | 23.804750 | 20.491935 | 0.016219 | 0.019506 | 0.014039 |
| regress_u.test | RUN | 3.800930 | 24.237910 | 20.145148 | 0.016311 | 0.017882 | 0.014337 |
| c_traits.test | RUN | 3.647929 | 23.251966 | 19.461805 | 0.009797 | 0.015103 | 0.010827 |
| c_traits_u.test | RUN | 3.955846 | 24.198226 | 20.041197 | 0.011810 | 0.016233 | 0.012600 |
| test1.test | RUN | 1.430211 | 6.165602 | 6.333741 | 0.003432 | 0.003868 | 0.003812 |
| test2.test | RUN | 1.878709 | 8.751109 | 8.824665 | 0.003661 | 0.004312 | 0.003998 |
| test3.test | RUN | 1.873793 | 8.729645 | 9.082949 | 0.003728 | 0.004049 | 0.003654 |
| test4.test | RUN | 1.636483 | 7.214114 | 7.449525 | 0.003385 | 0.004061 | 0.003855 |
| test5.test | RUN | 1.722520 | 7.770721 | 7.983259 | 0.003737 | 0.003729 | 0.003733 |
| test6.test | RUN | 1.595221 | 6.594805 | 6.854959 | 0.003375 | 0.003575 | 0.004032 |
| test7.test | RUN | 1.539857 | 6.787507 | 6.948255 | 0.003749 | 0.003837 | 0.003860 |
| test8.test | RUN | 1.518358 | 6.464877 | 6.703902 | 0.003144 | 0.003811 | 0.003840 |
| test9.test | RUN | 1.650660 | 6.874771 | 7.633405 | 0.003676 | 0.003621 | 0.003730 |
| test10.test | RUN | 1.611236 | 6.704666 | 7.064070 | 0.003510 | 0.004033 | 0.003710 |
| test11.test | RUN | 1.570444 | 6.449372 | 6.984224 | 0.003645 | 0.003802 | 0.003714 |
| test1u.test | RUN | 1.459908 | 6.048090 | 6.121572 | 0.003596 | 0.003765 | 0.003777 |
| test2u.test | RUN | 1.944573 | 8.965672 | 9.262717 | 0.004068 | 0.003971 | 0.004039 |
| test3u.test | RUN | 1.993489 | 9.150886 | 9.451217 | 0.003425 | 0.003755 | 0.003938 |
| test4u.test | RUN | 1.716057 | 7.196054 | 7.509189 | 0.003657 | 0.004038 | 0.003973 |
| test5u.test | RUN | 1.804530 | 7.992890 | 8.365948 | 0.003874 | 0.004130 | 0.004053 |
| test6u.test | RUN | 1.675795 | 6.625795 | 7.121304 | 0.003845 | 0.003831 | 0.003897 |
| test7u.test | RUN | 1.592411 | 6.984567 | 7.191152 | 0.003634 | 0.004090 | 0.003853 |
| test8u.test | RUN | 1.541372 | 6.474636 | 6.780120 | 0.003629 | 0.004073 | 0.004042 |
| test9u.test | RUN | 1.661944 | 6.965869 | 7.671600 | 0.003622 | 0.003998 | 0.003872 |
| test10u.test | RUN | 1.647332 | 6.718317 | 7.097319 | 0.003764 | 0.003898 | 0.004008 |
| test11u.test | RUN | 1.647322 | 6.553618 | 7.382690 | 0.004085 | 0.004250 | 0.003526 |
| misc1.test | RUN | 2.926338 | 16.486404 | 15.163970 | 0.005012 | 0.005189 | 0.004693 |
| misc2.test | RUN | 2.873658 | 15.530364 | 14.549722 | 0.004465 | 0.004740 | 0.004585 |
| test_format.test | RUN | 3.005415 | 19.133766 | 16.561458 | 0.003797 | 0.003976 | 0.003928 |
| test_cycles.test | RUN | 1.381028 | 5.976668 | 5.747800 | 0.003847 | 0.003999 | 0.003855 |
| test_non_char.test | RUN | 2.439087 | 13.146566 | 12.467647 | 0.003790 | 0.004314 | 0.003948 |
| test_static.test | RUN | 1.275548 | 5.431429 | 5.185956 | 0.003899 | 0.003644 | 0.003720 |
| test_actions.test | RUN | 3.058055 | 16.226135 | 15.533996 | 0.005607 | 0.005000 | 0.005551 |
| test_assert.test | RUN | 1.813230 | 7.066364 | 7.466197 | 0.003705 | 0.004185 | 0.004095 |
| test_assert_with_placeholder.test | RUN | 1.689106 | 6.464806 | 6.688869 | 0.003825 | 0.003882 | 0.003567 |
| test_symbols.test | RUN | 3.179077 | 15.887895 | 17.374930 | 0.005366 | 0.005321 | 0.005725 |
| test_dynamic.test | RUN | 2.049906 | 10.504340 | 10.311021 | 0.003871 | 0.003863 | 0.003710 |
| test_dynamic_grammar.test | RUN | 2.155328 | 11.336117 | 10.219241 | 0.003533 | 0.004095 | 0.003755 |
| test_skip.test | RUN | 2.483030 | 11.578390 | 12.160429 | 0.003885 | 0.003668 | 0.003794 |
| multiple_defs.test | LINK | 3.993401 | 21.106214 | 20.221319 | — | — | — |
| test_basic_regex.test | COMPILE | 0.879444 | 1.815004 | 2.967991 | — | — | — |
| test_match_results.test | COMPILE | 0.610265 | 1.214365 | 2.051704 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.627925 | 1.232117 | 2.025480 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.903526 | 2.009731 | 2.895174 | — | — | — |
| test_regex_constants.test | COMPILE | 0.049383 | 0.086256 | 0.093709 | — | — | — |
| test_regex_error.test | COMPILE | 0.334959 | 0.671775 | 1.075943 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.599581 | 1.252769 | 1.920581 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.910521 | 1.980459 | 2.522985 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.571856 | 1.244866 | 1.774851 | — | — | — |
| test_regex_traits.test | COMPILE | 0.356434 | 0.687583 | 1.094053 | — | — | — |
| test_sub_match.test | COMPILE | 0.256213 | 0.560912 | 0.790446 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.100× | 1.099×, 1.102× | 0.997× |
| clang | 0.925× | 0.928×, 0.921× | 1.021× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.010009s | 0.014686s | 0.009372s | byte equality observed |
| c_traits_u.test | 2 | 0.011690s | 0.015594s | 0.009466s | byte equality observed |
| misc1.test | 7 | 0.003531s | 0.003425s | 0.003351s | byte equality observed |
| misc2.test | 8 | 0.003122s | 0.002990s | 0.002941s | byte equality observed |
| regress.test | 2 | 0.014520s | 0.017140s | 0.011629s | byte equality observed |
| regress_u.test | 2 | 0.014268s | 0.017788s | 0.012044s | byte equality observed |
| test1.test | 8 | 0.002733s | 0.002683s | 0.002618s | byte equality observed |
| test10.test | 8 | 0.002705s | 0.002624s | 0.002626s | byte equality observed |
| test10u.test | 7 | 0.002693s | 0.002657s | 0.002644s | byte equality observed |
| test11.test | 8 | 0.002696s | 0.002670s | 0.002568s | byte equality observed |
| test11u.test | 8 | 0.002727s | 0.002639s | 0.002618s | byte equality observed |
| test1u.test | 8 | 0.002646s | 0.002738s | 0.002630s | byte equality observed |
| test2.test | 8 | 0.002762s | 0.002715s | 0.002652s | byte equality observed |
| test2u.test | 8 | 0.002773s | 0.002798s | 0.002619s | byte equality observed |
| test3.test | 8 | 0.002704s | 0.002738s | 0.002635s | byte equality observed |
| test3u.test | 8 | 0.002732s | 0.002735s | 0.002620s | byte equality observed |
| test4.test | 8 | 0.002662s | 0.002707s | 0.002617s | byte equality observed |
| test4u.test | 8 | 0.002684s | 0.002633s | 0.002607s | byte equality observed |
| test5.test | 8 | 0.002715s | 0.002790s | 0.002606s | byte equality observed |
| test5u.test | 8 | 0.002723s | 0.002723s | 0.002662s | byte equality observed |
| test6.test | 8 | 0.002686s | 0.002674s | 0.002644s | byte equality observed |
| test6u.test | 8 | 0.002735s | 0.002730s | 0.002590s | byte equality observed |
| test7.test | 8 | 0.002707s | 0.002657s | 0.002601s | byte equality observed |
| test7u.test | 8 | 0.002672s | 0.002671s | 0.002646s | byte equality observed |
| test8.test | 8 | 0.002629s | 0.002618s | 0.002546s | byte equality observed |
| test8u.test | 8 | 0.002664s | 0.002645s | 0.002634s | byte equality observed |
| test9.test | 7 | 0.002658s | 0.002685s | 0.002640s | byte equality observed |
| test9u.test | 8 | 0.002664s | 0.002690s | 0.002606s | byte equality observed |
| test_actions.test | 7 | 0.003531s | 0.003515s | 0.003480s | byte equality observed |
| test_assert.test | 8 | 0.002835s | 0.002872s | 0.002792s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.002632s | 0.002585s | 0.002554s | byte equality observed |
| test_cycles.test | 8 | 0.002717s | 0.002677s | 0.002673s | byte equality observed |
| test_dynamic.test | 8 | 0.002661s | 0.002665s | 0.002633s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002826s | 0.002915s | 0.002756s | byte equality observed |
| test_format.test | 8 | 0.002763s | 0.002825s | 0.002768s | byte equality observed |
| test_non_char.test | 8 | 0.002757s | 0.002771s | 0.002723s | byte equality observed |
| test_skip.test | 8 | 0.002613s | 0.002529s | 0.002619s | byte equality observed |
| test_static.test | 8 | 0.002364s | 0.002458s | 0.002446s | byte equality observed |
| test_symbols.test | 7 | 0.003030s | 0.003110s | 0.002866s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
