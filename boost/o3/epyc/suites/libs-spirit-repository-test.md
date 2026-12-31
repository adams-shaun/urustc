# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.909996 | 5.440635 | 7.631685 | 0.001950 | 0.002010 | 0.002012 |
| qi_repo_confix.test | RUN | 1.973518 | 7.033332 | 8.030292 | 0.002230 | 0.002364 | 0.002118 |
| qi_repo_distinct.test | RUN | 1.495286 | 3.811911 | 5.274454 | 0.002132 | 0.002082 | 0.001994 |
| qi_repo_subrule.test | RUN | 4.400994 | 17.636234 | 22.021010 | 0.002174 | 0.002184 | 0.002038 |
| qi_repo_keywords.test | RUN | 4.082894 | 16.964506 | 20.262750 | 0.001600 | 0.001526 | 0.001602 |
| qi_repo_seek.test | RUN | 1.618368 | 5.972056 | 6.077148 | 0.002000 | 0.002105 | 0.001948 |
| karma_repo_confix.test | RUN | 1.555486 | 5.862712 | 6.012459 | 0.001960 | 0.001941 | 0.001814 |
| karma_repo_subrule.test | RUN | 2.281936 | 9.192663 | 9.630643 | 0.001520 | 0.001615 | 0.001496 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.998×, 0.988× | 0.979× |
| clang | 0.995× | 1.001×, 0.989× | 0.978× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001478s | 0.001467s | 0.001458s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001493s | 0.001468s | 0.001508s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001435s | 0.001446s | 0.001435s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001644s | 0.001626s | 0.001661s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001433s | 0.001441s | 0.001434s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001624s | 0.001627s | 0.001587s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001446s | 0.001405s | 0.001419s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001527s | 0.001524s | 0.001560s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
