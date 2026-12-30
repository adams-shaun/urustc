# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 2.102814 | 5.462942 | 6.442210 | 0.002344 | 0.002624 | 0.002326 |
| qi_repo_confix.test | RUN | 2.150020 | 6.987833 | 6.900044 | 0.002195 | 0.002733 | 0.002497 |
| qi_repo_distinct.test | RUN | 1.582435 | 3.779740 | 4.360296 | 0.002572 | 0.002482 | 0.001806 |
| qi_repo_subrule.test | RUN | 5.008818 | 18.976068 | 20.009145 | 0.002341 | 0.002611 | 0.002502 |
| qi_repo_keywords.test | RUN | 4.715354 | 17.859134 | 16.171386 | 0.002329 | 0.001924 | 0.001958 |
| qi_repo_seek.test | RUN | 1.693844 | 5.699775 | 5.362166 | 0.002424 | 0.002554 | 0.002318 |
| karma_repo_confix.test | RUN | 1.544708 | 5.773786 | 5.194049 | 0.002568 | 0.002406 | 0.002340 |
| karma_repo_subrule.test | RUN | 2.624284 | 9.857555 | 11.388600 | 0.002180 | 0.001892 | 0.001398 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.999×, 0.975× | 1.016× |
| clang | 1.053×† | 1.080×, 1.025× | 0.913× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001222s | 0.001321s | 0.001234s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001288s | 0.001394s | 0.001246s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001244s | 0.001304s | 0.001208s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001396s | 0.001490s | 0.001425s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001211s | 0.001304s | 0.001234s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001362s | 0.001474s | 0.001442s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001246s | 0.001295s | 0.001300s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001288s | 0.001341s | 0.001385s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
