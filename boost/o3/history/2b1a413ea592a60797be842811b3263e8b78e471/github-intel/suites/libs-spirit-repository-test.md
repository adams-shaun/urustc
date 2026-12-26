# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.263413 | 3.660670 | 4.303894 | 0.001630 | 0.001346 | 0.001172 |
| qi_repo_confix.test | RUN | 1.328830 | 4.799279 | 4.639178 | 0.001391 | 0.001493 | 0.001204 |
| qi_repo_distinct.test | RUN | 0.949234 | 2.553776 | 2.906133 | 0.001431 | 0.001334 | 0.001294 |
| qi_repo_subrule.test | RUN | 3.028042 | 11.887172 | 12.287475 | 0.001716 | 0.001043 | 0.000977 |
| qi_repo_keywords.test | RUN | 2.976780 | 11.991184 | 12.374313 | 0.001228 | 0.001008 | 0.000955 |
| qi_repo_seek.test | RUN | 1.050637 | 3.999028 | 3.428113 | 0.001226 | 0.001375 | 0.001146 |
| karma_repo_confix.test | RUN | 0.964392 | 4.019073 | 3.428410 | 0.001410 | 0.001386 | 0.001264 |
| karma_repo_subrule.test | RUN | 1.569052 | 7.457030 | 7.107445 | 0.001168 | 0.000948 | 0.000996 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.003×, 1.004× | 1.016× |
| clang | 0.994× | 1.001×, 0.988× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000814s | 0.000810s | 0.000827s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000841s | 0.000845s | 0.000849s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000816s | 0.000816s | 0.000798s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000842s | 0.000867s | 0.000861s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000775s | 0.000814s | 0.000777s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000890s | 0.000873s | 0.000882s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000818s | 0.000796s | 0.000798s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000842s | 0.000835s | 0.000857s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
