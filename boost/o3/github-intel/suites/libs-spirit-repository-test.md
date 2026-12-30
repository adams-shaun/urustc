# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.746157 | 5.089278 | 6.247932 | 0.001548 | 0.001576 | 0.001438 |
| qi_repo_confix.test | RUN | 1.842816 | 6.790862 | 6.720375 | 0.001717 | 0.001640 | 0.001582 |
| qi_repo_distinct.test | RUN | 1.346396 | 3.649567 | 4.290453 | 0.001630 | 0.001586 | 0.001417 |
| qi_repo_subrule.test | RUN | 4.049839 | 15.539971 | 18.507294 | 0.001772 | 0.001155 | 0.001600 |
| qi_repo_keywords.test | RUN | 3.905457 | 15.642381 | 14.844745 | 0.001250 | 0.001180 | 0.001126 |
| qi_repo_seek.test | RUN | 1.457022 | 5.630056 | 4.989713 | 0.001522 | 0.001588 | 0.001428 |
| karma_repo_confix.test | RUN | 1.356445 | 5.474267 | 4.934778 | 0.001675 | 0.001549 | 0.001576 |
| karma_repo_subrule.test | RUN | 1.934303 | 9.513836 | 10.772678 | 0.001107 | 0.001114 | 0.001150 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.976×, 0.965× | 1.029× |
| clang | 0.993× | 0.983×, 1.004× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000990s | 0.000970s | 0.000967s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001015s | 0.001002s | 0.001033s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000976s | 0.000937s | 0.000974s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001021s | 0.001018s | 0.001025s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000977s | 0.000943s | 0.000921s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001117s | 0.001081s | 0.001054s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000951s | 0.000975s | 0.000956s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001001s | 0.001000s | 0.001009s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
