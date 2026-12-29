# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.650737 | 4.904543 | 5.841062 | 0.001782 | 0.001620 | 0.001616 |
| qi_repo_confix.test | RUN | 1.728905 | 6.429843 | 6.324246 | 0.001816 | 0.001797 | 0.001670 |
| qi_repo_distinct.test | RUN | 1.235307 | 3.474293 | 3.932649 | 0.001835 | 0.001722 | 0.001569 |
| qi_repo_subrule.test | RUN | 3.904953 | 15.138381 | 17.884001 | 0.001842 | 0.001307 | 0.001780 |
| qi_repo_keywords.test | RUN | 3.694045 | 15.380915 | 14.721981 | 0.001433 | 0.001287 | 0.001346 |
| qi_repo_seek.test | RUN | 1.413399 | 5.323517 | 4.648521 | 0.001459 | 0.001729 | 0.001610 |
| karma_repo_confix.test | RUN | 1.292978 | 5.335380 | 4.638878 | 0.001672 | 0.001688 | 0.001690 |
| karma_repo_subrule.test | RUN | 1.938057 | 9.206551 | 10.233110 | 0.001286 | 0.001235 | 0.001186 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 1.001×, 0.978× | 1.018× |
| clang | 1.130× | 1.134×, 1.127× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001064s | 0.001043s | 0.001191s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001082s | 0.001098s | 0.001231s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001028s | 0.001037s | 0.001174s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001113s | 0.001098s | 0.001270s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001043s | 0.001008s | 0.001166s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001186s | 0.001179s | 0.001327s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001052s | 0.001034s | 0.001175s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001090s | 0.001107s | 0.001287s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
