# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.217221 | 3.746031 | 4.286262 | 0.001363 | 0.001485 | 0.001262 |
| qi_repo_confix.test | RUN | 1.277595 | 4.980702 | 4.644018 | 0.001146 | 0.001616 | 0.001348 |
| qi_repo_distinct.test | RUN | 0.919996 | 2.610816 | 2.886927 | 0.001216 | 0.001380 | 0.001299 |
| qi_repo_subrule.test | RUN | 2.829394 | 13.452387 | 13.747957 | 0.001013 | 0.001648 | 0.001280 |
| qi_repo_keywords.test | RUN | 2.839741 | 11.393611 | 10.974849 | 0.001092 | 0.001115 | 0.000977 |
| qi_repo_seek.test | RUN | 1.012148 | 4.018632 | 3.458311 | 0.001224 | 0.001482 | 0.001192 |
| karma_repo_confix.test | RUN | 0.929282 | 3.994044 | 3.446710 | 0.001326 | 0.001548 | 0.001225 |
| karma_repo_subrule.test | RUN | 1.594931 | 8.154652 | 8.180547 | 0.001005 | 0.001025 | 0.000922 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.005×, 0.991× | 1.001× |
| clang | 1.005× | 1.000×, 1.009× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000804s | 0.000849s | 0.000821s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000822s | 0.000829s | 0.000840s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000776s | 0.000783s | 0.000779s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000829s | 0.000831s | 0.000820s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000800s | 0.000763s | 0.000809s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000905s | 0.000879s | 0.000881s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000793s | 0.000788s | 0.000822s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000844s | 0.000849s | 0.000856s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
