# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.452899 | 4.151957 | 5.190225 | 0.001746 | 0.001795 | 0.001694 |
| qi_repo_confix.test | RUN | 1.514579 | 5.359163 | 5.600612 | 0.001934 | 0.002147 | 0.001877 |
| qi_repo_distinct.test | RUN | 1.103003 | 2.880560 | 3.557064 | 0.001852 | 0.001847 | 0.001696 |
| qi_repo_subrule.test | RUN | 3.436070 | 13.953562 | 15.902167 | 0.002004 | 0.001902 | 0.001785 |
| qi_repo_keywords.test | RUN | 3.305031 | 12.277266 | 13.265268 | 0.001604 | 0.001464 | 0.001406 |
| qi_repo_seek.test | RUN | 1.216850 | 4.341866 | 4.186102 | 0.001536 | 0.001702 | 0.001581 |
| karma_repo_confix.test | RUN | 1.117747 | 4.251159 | 4.195173 | 0.001758 | 0.001783 | 0.001621 |
| karma_repo_subrule.test | RUN | 1.811902 | 8.344714 | 8.768307 | 0.001416 | 0.001301 | 0.001316 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 1.003×, 0.991× | 1.014× |
| clang | 0.996× | 1.002×, 0.990× | 1.020× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001005s | 0.000999s | 0.001005s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.001016s | 0.001043s | 0.001030s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000978s | 0.000951s | 0.000979s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001123s | 0.001133s | 0.001113s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000985s | 0.000971s | 0.000971s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001134s | 0.001076s | 0.001092s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000960s | 0.000981s | 0.000981s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001032s | 0.001023s | 0.001049s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
