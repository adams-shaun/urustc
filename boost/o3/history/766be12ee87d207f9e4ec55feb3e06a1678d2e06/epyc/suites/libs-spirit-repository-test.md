# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.236682 | 3.670933 | 4.600874 | 0.002059 | 0.001906 | 0.001912 |
| qi_repo_confix.test | RUN | 1.322510 | 4.784469 | 4.996075 | 0.002277 | 0.002112 | 0.001998 |
| qi_repo_distinct.test | RUN | 0.949014 | 2.513897 | 2.994925 | 0.001821 | 0.001759 | 0.001789 |
| qi_repo_subrule.test | RUN | 3.007860 | 11.985678 | 14.808359 | 0.001690 | 0.001580 | 0.002044 |
| qi_repo_keywords.test | RUN | 2.944872 | 12.053022 | 13.687427 | 0.001714 | 0.001662 | 0.001531 |
| qi_repo_seek.test | RUN | 1.061119 | 3.844478 | 3.671274 | 0.001716 | 0.001842 | 0.001906 |
| karma_repo_confix.test | RUN | 0.971392 | 3.869016 | 3.807979 | 0.001791 | 0.001986 | 0.001874 |
| karma_repo_subrule.test | RUN | 1.715213 | 7.643279 | 7.258465 | 0.001447 | 0.001432 | 0.001581 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.965× | 0.959×, 0.972× | 0.956× |
| clang | 0.967× | 0.979×, 0.956× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000990s | 0.000989s | 0.000930s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001024s | 0.001001s | 0.000969s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000969s | 0.000950s | 0.000913s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001088s | 0.001066s | 0.001029s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000964s | 0.000934s | 0.000918s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001108s | 0.001092s | 0.001044s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000973s | 0.000951s | 0.000902s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001052s | 0.001016s | 0.001002s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
