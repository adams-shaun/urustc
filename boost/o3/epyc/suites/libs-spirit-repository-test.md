# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.126931 | 3.428354 | 3.847815 | 0.001703 | 0.001872 | 0.001604 |
| qi_repo_confix.test | RUN | 1.177786 | 4.441911 | 4.141843 | 0.001708 | 0.001812 | 0.001765 |
| qi_repo_distinct.test | RUN | 0.864952 | 2.376015 | 2.591403 | 0.001848 | 0.001668 | 0.001620 |
| qi_repo_subrule.test | RUN | 2.678950 | 10.971027 | 10.706575 | 0.001583 | 0.001487 | 0.001727 |
| qi_repo_keywords.test | RUN | 2.636678 | 11.224562 | 11.058481 | 0.001333 | 0.001559 | 0.001425 |
| qi_repo_seek.test | RUN | 0.984345 | 3.592375 | 3.067295 | 0.001396 | 0.001760 | 0.001736 |
| karma_repo_confix.test | RUN | 0.897215 | 3.554366 | 3.110033 | 0.001476 | 0.001779 | 0.001623 |
| karma_repo_subrule.test | RUN | 1.516612 | 7.155533 | 6.572550 | 0.001286 | 0.001193 | 0.001166 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.006×, 0.990× | 1.006× |
| clang | 1.000× | 1.004×, 0.997× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000946s | 0.000946s | 0.000956s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000966s | 0.000956s | 0.000973s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000905s | 0.000906s | 0.000906s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001047s | 0.001041s | 0.001040s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000910s | 0.000915s | 0.000929s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001052s | 0.001015s | 0.001056s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000939s | 0.000948s | 0.000916s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000983s | 0.000962s | 0.000994s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
