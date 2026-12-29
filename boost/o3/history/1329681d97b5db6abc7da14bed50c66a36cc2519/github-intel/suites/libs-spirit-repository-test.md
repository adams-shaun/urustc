# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.224691 | 3.599087 | 4.377372 | 0.001183 | 0.001219 | 0.001187 |
| qi_repo_confix.test | RUN | 1.291989 | 4.718488 | 4.725084 | 0.001293 | 0.001312 | 0.001363 |
| qi_repo_distinct.test | RUN | 0.932938 | 2.499369 | 2.937006 | 0.001351 | 0.001205 | 0.001329 |
| qi_repo_subrule.test | RUN | 2.816246 | 11.440029 | 13.996522 | 0.001047 | 0.000981 | 0.001482 |
| qi_repo_keywords.test | RUN | 2.771775 | 11.602031 | 11.489918 | 0.001055 | 0.001018 | 0.001016 |
| qi_repo_seek.test | RUN | 1.034772 | 3.881149 | 3.467439 | 0.001263 | 0.001329 | 0.001385 |
| karma_repo_confix.test | RUN | 0.942601 | 3.845486 | 3.502665 | 0.001228 | 0.001241 | 0.001406 |
| karma_repo_subrule.test | RUN | 1.576308 | 7.146425 | 7.948820 | 0.000988 | 0.000894 | 0.000952 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.991×, 1.005× | 0.970× |
| clang | 0.996× | 0.983×, 1.009× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000847s | 0.000853s | 0.000831s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000850s | 0.000868s | 0.000866s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000825s | 0.000820s | 0.000820s | byte equality observed |
| qi_repo_confix.test | 10 | 0.000848s | 0.000856s | 0.000838s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000797s | 0.000785s | 0.000779s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.000915s | 0.000902s | 0.000907s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000803s | 0.000791s | 0.000820s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000853s | 0.000842s | 0.000858s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
