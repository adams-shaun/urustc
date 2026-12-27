# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.996450 | 5.585796 | 7.779397 | 0.002082 | 0.001924 | 0.002024 |
| qi_repo_confix.test | RUN | 2.120742 | 7.182836 | 8.224837 | 0.002352 | 0.002348 | 0.002191 |
| qi_repo_distinct.test | RUN | 1.496257 | 3.915042 | 5.352292 | 0.002698 | 0.002148 | 0.001966 |
| qi_repo_subrule.test | RUN | 4.520894 | 18.797753 | 22.600689 | 0.001596 | 0.002050 | 0.002127 |
| qi_repo_keywords.test | RUN | 4.249575 | 16.434934 | 19.122164 | 0.001778 | 0.001606 | 0.001578 |
| qi_repo_seek.test | RUN | 1.690444 | 6.111494 | 6.217665 | 0.002050 | 0.001965 | 0.002036 |
| karma_repo_confix.test | RUN | 1.588016 | 5.898806 | 6.186382 | 0.001692 | 0.001946 | 0.001736 |
| karma_repo_subrule.test | RUN | 2.280617 | 10.562034 | 11.946637 | 0.001710 | 0.001532 | 0.001419 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.008×, 1.003× | 0.982× |
| clang | 0.996× | 0.981×, 1.010× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001474s | 0.001485s | 0.001482s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001545s | 0.001528s | 0.001546s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001452s | 0.001440s | 0.001450s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001675s | 0.001670s | 0.001621s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001453s | 0.001440s | 0.001410s | byte equality observed |
| qi_repo_keywords.test | 7 | 0.001610s | 0.001661s | 0.001623s | byte equality observed |
| qi_repo_seek.test | 8 | 0.001452s | 0.001490s | 0.001461s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001549s | 0.001551s | 0.001546s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
