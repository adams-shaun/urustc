# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.195043 | 3.110354 | 3.764615 | 0.001744 | 0.001534 | 0.001694 |
| qi_repo_confix.test | RUN | 1.247786 | 4.061747 | 4.105076 | 0.001695 | 0.001792 | 0.001816 |
| qi_repo_distinct.test | RUN | 0.901961 | 2.168195 | 2.493531 | 0.001820 | 0.001548 | 0.001588 |
| qi_repo_subrule.test | RUN | 2.813652 | 9.782591 | 10.808148 | 0.002084 | 0.001366 | 0.001376 |
| qi_repo_keywords.test | RUN | 2.697782 | 10.021619 | 11.034088 | 0.001604 | 0.001312 | 0.001227 |
| qi_repo_seek.test | RUN | 1.026837 | 3.259930 | 3.085770 | 0.001560 | 0.001684 | 0.001556 |
| karma_repo_confix.test | RUN | 0.912684 | 3.327983 | 3.100826 | 0.001816 | 0.001652 | 0.001609 |
| karma_repo_subrule.test | RUN | 1.563280 | 6.239620 | 6.561752 | 0.001428 | 0.001184 | 0.001255 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 0.996×, 1.018× | 0.988× |
| clang | 1.006× | 1.024×, 0.988× | 0.962× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000889s | 0.000879s | 0.000906s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000882s | 0.000899s | 0.000898s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000851s | 0.000852s | 0.000853s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000957s | 0.000963s | 0.000976s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000840s | 0.000846s | 0.000848s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000966s | 0.000962s | 0.000992s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000856s | 0.000853s | 0.000844s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000901s | 0.000908s | 0.000918s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
