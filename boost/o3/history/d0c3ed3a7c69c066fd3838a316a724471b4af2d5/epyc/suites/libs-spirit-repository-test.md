# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.156006 | 3.429105 | 4.015294 | 0.001616 | 0.001860 | 0.001674 |
| qi_repo_confix.test | RUN | 1.260138 | 4.457971 | 4.385215 | 0.001990 | 0.001928 | 0.001744 |
| qi_repo_distinct.test | RUN | 0.884351 | 2.362461 | 2.691814 | 0.002192 | 0.001764 | 0.001671 |
| qi_repo_subrule.test | RUN | 2.996476 | 11.392069 | 11.253649 | 0.002044 | 0.001818 | 0.001483 |
| qi_repo_keywords.test | RUN | 2.881166 | 10.404926 | 11.511167 | 0.001664 | 0.001370 | 0.001248 |
| qi_repo_seek.test | RUN | 1.014285 | 3.524491 | 3.118134 | 0.001860 | 0.001737 | 0.001765 |
| karma_repo_confix.test | RUN | 0.932973 | 3.567851 | 3.172680 | 0.001609 | 0.001680 | 0.001632 |
| karma_repo_subrule.test | RUN | 1.597352 | 6.869604 | 6.917327 | 0.001586 | 0.001274 | 0.001272 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.995×, 1.000× | 1.017× |
| clang | 0.983× | 0.975×, 0.991× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000914s | 0.000903s | 0.000928s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000951s | 0.000919s | 0.000939s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000906s | 0.000884s | 0.000888s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001002s | 0.000994s | 0.001000s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000880s | 0.000877s | 0.000880s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000998s | 0.000982s | 0.000990s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000901s | 0.000882s | 0.000874s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000946s | 0.000945s | 0.000960s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
