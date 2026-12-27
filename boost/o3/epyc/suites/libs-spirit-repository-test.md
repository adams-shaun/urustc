# libs/spirit/repository/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| qi_repo_advance.test | RUN | 1.937139 | 5.458611 | 7.942858 | 0.001929 | 0.001930 | 0.002065 |
| qi_repo_confix.test | RUN | 2.100829 | 7.079783 | 8.410993 | 0.002277 | 0.002391 | 0.001954 |
| qi_repo_distinct.test | RUN | 1.500213 | 3.849021 | 5.413205 | 0.002150 | 0.002148 | 0.002214 |
| qi_repo_subrule.test | RUN | 4.509692 | 18.086571 | 20.558888 | 0.002154 | 0.002246 | 0.001630 |
| qi_repo_keywords.test | RUN | 4.044134 | 16.954133 | 20.392267 | 0.001716 | 0.001523 | 0.001592 |
| qi_repo_seek.test | RUN | 1.716291 | 6.049904 | 6.352392 | 0.002018 | 0.002144 | 0.002080 |
| karma_repo_confix.test | RUN | 1.549645 | 5.917322 | 6.202011 | 0.001785 | 0.002224 | 0.001781 |
| karma_repo_subrule.test | RUN | 2.271725 | 9.109110 | 11.657032 | 0.001583 | 0.001443 | 0.001324 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.989×, 0.977× | 1.036× |
| clang | 1.001× | 0.984×, 1.019× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| karma_repo_confix.test | 10 | 0.001309s | 0.001250s | 0.001435s | byte equality observed |
| karma_repo_subrule.test | 9 | 0.001311s | 0.001250s | 0.001443s | byte equality observed |
| qi_repo_advance.test | 9 | 0.001333s | 0.001172s | 0.001441s | byte equality observed |
| qi_repo_confix.test | 10 | 0.001528s | 0.001354s | 0.001623s | byte equality observed |
| qi_repo_distinct.test | 10 | 0.001326s | 0.001164s | 0.001406s | byte equality observed |
| qi_repo_keywords.test | 10 | 0.001474s | 0.001366s | 0.001580s | byte equality observed |
| qi_repo_seek.test | 10 | 0.001321s | 0.001174s | 0.001419s | byte equality observed |
| qi_repo_subrule.test | 10 | 0.001463s | 0.001251s | 0.001500s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
