# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.212700 | 3.489637 | 4.104786 | 0.001700 | 0.001765 | 0.001668 |
| qi_repo_confix.test | RUN | 1.271660 | 4.533744 | 4.487474 | 0.001585 | 0.002084 | 0.001855 |
| qi_repo_distinct.test | RUN | 0.926662 | 2.380670 | 2.708414 | 0.001866 | 0.001723 | 0.001842 |
| qi_repo_subrule.test | RUN | 2.952604 | 12.119879 | 13.272619 | 0.002033 | 0.001826 | 0.001882 |
| qi_repo_keywords.test | RUN | 2.756956 | 10.651609 | 12.608035 | 0.001632 | 0.001460 | 0.001434 |
| qi_repo_seek.test | RUN | 0.986116 | 3.657315 | 3.373057 | 0.001512 | 0.001786 | 0.001760 |
| karma_repo_confix.test | RUN | 0.914280 | 3.616586 | 3.364694 | 0.001753 | 0.001706 | 0.001927 |
| karma_repo_subrule.test | RUN | 1.532256 | 7.324210 | 6.156803 | 0.001372 | 0.001273 | 0.001450 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999×† | 1.025×, 0.974× | 1.015× |
| clang | 1.017× | 1.037×, 0.996× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.000924s | 0.000934s | 0.000929s | byte equality observed |
| karma_repo_subrule.test | 10 | 0.000967s | 0.000961s | 0.000996s | byte equality observed |
| qi_repo_advance.test | 10 | 0.000910s | 0.000912s | 0.000924s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001044s | 0.001056s | 0.001028s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.000892s | 0.000918s | 0.000908s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001032s | 0.001020s | 0.001032s | byte equality observed |
| qi_repo_seek.test | 10 | 0.000934s | 0.000922s | 0.000910s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.000957s | 0.000952s | 0.000983s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
