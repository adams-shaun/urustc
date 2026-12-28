# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.170553 | 3.730333 | 4.358698 | 0.001221 | 0.001621 | 0.001353 |
| qi_repo_confix.test | RUN | 1.214872 | 4.875057 | 4.715994 | 0.001248 | 0.001480 | 0.001421 |
| qi_repo_distinct.test | RUN | 0.882097 | 2.578846 | 2.971854 | 0.001256 | 0.001493 | 0.001195 |
| qi_repo_subrule.test | RUN | 2.738086 | 13.143627 | 13.719820 | 0.000960 | 0.001458 | 0.001486 |
| qi_repo_keywords.test | RUN | 2.671730 | 12.625429 | 13.115422 | 0.000998 | 0.001138 | 0.000974 |
| qi_repo_seek.test | RUN | 0.987555 | 4.069295 | 3.463528 | 0.001171 | 0.001504 | 0.001284 |
| karma_repo_confix.test | RUN | 0.902356 | 3.976551 | 3.532167 | 0.001376 | 0.001481 | 0.001452 |
| karma_repo_subrule.test | RUN | 1.509307 | 6.844155 | 6.589999 | 0.000937 | 0.001076 | 0.001002 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.990×, 1.002× | 0.997× |
| clang | 0.990× | 0.982×, 0.999× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000824s | 0.000844s | 0.000840s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000859s | 0.000859s | 0.000830s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000833s | 0.000798s | 0.000795s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000852s | 0.000835s | 0.000852s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000795s | 0.000775s | 0.000785s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000916s | 0.000915s | 0.000910s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000806s | 0.000820s | 0.000810s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000840s | 0.000863s | 0.000848s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
