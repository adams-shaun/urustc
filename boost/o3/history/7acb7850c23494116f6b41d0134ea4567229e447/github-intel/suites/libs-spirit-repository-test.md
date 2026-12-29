# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.285948 | 3.704643 | 4.540963 | 0.001347 | 0.001282 | 0.001284 |
| qi_repo_confix.test | RUN | 1.311704 | 4.832397 | 5.004427 | 0.001446 | 0.001424 | 0.001499 |
| qi_repo_distinct.test | RUN | 0.962152 | 2.604691 | 3.086319 | 0.001428 | 0.001450 | 0.001433 |
| qi_repo_subrule.test | RUN | 2.880031 | 12.090402 | 13.246867 | 0.001073 | 0.001056 | 0.001146 |
| qi_repo_keywords.test | RUN | 2.889269 | 12.026393 | 13.257874 | 0.001124 | 0.001067 | 0.001115 |
| qi_repo_seek.test | RUN | 1.070219 | 3.948536 | 3.655817 | 0.001272 | 0.001290 | 0.001609 |
| karma_repo_confix.test | RUN | 0.954060 | 3.866032 | 3.671737 | 0.001482 | 0.001274 | 0.001420 |
| karma_repo_subrule.test | RUN | 1.595058 | 7.165748 | 7.640528 | 0.001052 | 0.000939 | 0.001099 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021×† | 1.050×, 0.992× | 1.012× |
| clang | 1.008×† | 0.971×, 1.044× | 1.034× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000865s | 0.000844s | 0.000862s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000873s | 0.000872s | 0.000877s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000823s | 0.000842s | 0.000824s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000884s | 0.000915s | 0.000890s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000835s | 0.000866s | 0.000818s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000955s | 0.000961s | 0.000934s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000827s | 0.000870s | 0.000838s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000863s | 0.000878s | 0.000909s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
