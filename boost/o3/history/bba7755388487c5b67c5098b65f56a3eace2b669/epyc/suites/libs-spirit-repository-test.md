# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.935465 | 5.519969 | 7.726998 | 0.002104 | 0.002052 | 0.001992 |
| qi_repo_confix.test | RUN | 2.029133 | 7.110617 | 8.253867 | 0.002164 | 0.002376 | 0.002445 |
| qi_repo_distinct.test | RUN | 1.479779 | 3.874185 | 5.388586 | 0.002188 | 0.002126 | 0.002086 |
| qi_repo_subrule.test | RUN | 4.424814 | 18.086238 | 22.673447 | 0.002192 | 0.001905 | 0.002142 |
| qi_repo_keywords.test | RUN | 4.115841 | 15.977065 | 20.838324 | 0.001636 | 0.001697 | 0.001456 |
| qi_repo_seek.test | RUN | 1.711948 | 6.110520 | 6.227840 | 0.001974 | 0.002350 | 0.002081 |
| karma_repo_confix.test | RUN | 1.540721 | 5.956952 | 6.108596 | 0.002143 | 0.002108 | 0.002138 |
| karma_repo_subrule.test | RUN | 2.235714 | 10.515236 | 9.645418 | 0.001587 | 0.001409 | 0.001551 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 0.993×, 1.013× | 1.002× |
| clang | 0.989× | 0.992×, 0.987× | 0.986× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001479s | 0.001501s | 0.001503s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001522s | 0.001515s | 0.001535s | byte equality observed |
| qi_repo_advance.test | 10 | 0.001474s | 0.001457s | 0.001493s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001665s | 0.001688s | 0.001659s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001467s | 0.001466s | 0.001447s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001664s | 0.001641s | 0.001621s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001456s | 0.001485s | 0.001437s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001537s | 0.001522s | 0.001559s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
