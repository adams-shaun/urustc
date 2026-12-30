# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.732438 | 5.021811 | 5.918289 | 0.001658 | 0.001735 | 0.001671 |
| qi_repo_confix.test | RUN | 1.767554 | 6.694676 | 6.504233 | 0.001729 | 0.001972 | 0.001840 |
| qi_repo_distinct.test | RUN | 1.284115 | 3.580311 | 4.007124 | 0.001770 | 0.001767 | 0.001648 |
| qi_repo_subrule.test | RUN | 3.977679 | 17.495703 | 18.158513 | 0.001970 | 0.001982 | 0.001856 |
| qi_repo_keywords.test | RUN | 3.809101 | 14.843505 | 17.305789 | 0.001437 | 0.001464 | 0.001351 |
| qi_repo_seek.test | RUN | 1.438374 | 5.617642 | 4.773424 | 0.001843 | 0.001864 | 0.001654 |
| karma_repo_confix.test | RUN | 1.334512 | 5.487877 | 4.876354 | 0.001782 | 0.001810 | 0.001798 |
| karma_repo_subrule.test | RUN | 2.138098 | 10.237146 | 8.778708 | 0.001315 | 0.001314 | 0.001319 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986×† | 0.943×, 1.029× | 1.151× |
| clang | 1.022×† | 0.991×, 1.054× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001172s | 0.001129s | 0.001246s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001202s | 0.001073s | 0.001275s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001143s | 0.001124s | 0.001181s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001271s | 0.001163s | 0.001299s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001181s | 0.001062s | 0.001186s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001353s | 0.001217s | 0.001358s | byte equality observed |
| qi_repo_seek.test | 9 | 0.001202s | 0.001126s | 0.001199s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001287s | 0.001202s | 0.001314s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
