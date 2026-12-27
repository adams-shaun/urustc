# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.277489 | 3.852470 | 4.492928 | 0.001440 | 0.001463 | 0.001189 |
| qi_repo_confix.test | RUN | 1.386966 | 5.051968 | 4.889502 | 0.001302 | 0.001438 | 0.001186 |
| qi_repo_distinct.test | RUN | 0.985445 | 2.646443 | 3.018677 | 0.001674 | 0.001543 | 0.001220 |
| qi_repo_subrule.test | RUN | 2.974602 | 12.380442 | 12.577741 | 0.001057 | 0.001115 | 0.001052 |
| qi_repo_keywords.test | RUN | 2.961548 | 12.531394 | 12.880712 | 0.001164 | 0.001086 | 0.001075 |
| qi_repo_seek.test | RUN | 1.086277 | 4.156685 | 3.633676 | 0.001290 | 0.001586 | 0.001184 |
| karma_repo_confix.test | RUN | 0.996506 | 4.040215 | 3.646961 | 0.001462 | 0.001521 | 0.001312 |
| karma_repo_subrule.test | RUN | 1.668837 | 7.729380 | 7.835415 | 0.001024 | 0.000955 | 0.000961 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 0.991×, 1.016× | 0.991× |
| clang | 1.003× | 1.017×, 0.988× | 1.026× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000832s | 0.000819s | 0.000813s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000841s | 0.000860s | 0.000838s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000808s | 0.000831s | 0.000798s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000869s | 0.000872s | 0.000869s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000798s | 0.000830s | 0.000802s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000920s | 0.000920s | 0.000911s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000828s | 0.000815s | 0.000805s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000870s | 0.000875s | 0.000882s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
