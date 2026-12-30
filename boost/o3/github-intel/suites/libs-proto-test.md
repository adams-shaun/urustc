# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.431816 | 1.212265 | 1.316265 | 0.002046 | 0.002422 | 0.002094 |
| constrained_ops.test | RUN | 0.494530 | 1.283727 | 1.460287 | 0.002040 | 0.002302 | 0.001983 |
| cpp-next_bug.test | RUN | 0.497706 | 1.414349 | 1.509630 | 0.001963 | 0.002127 | 0.001870 |
| deep_copy.test | RUN | 0.440625 | 1.226951 | 1.346325 | 0.002021 | 0.002590 | 0.001832 |
| display_expr.test | RUN | 0.517532 | 1.524030 | 1.645350 | 0.001878 | 0.002011 | 0.001876 |
| deduce_domain.test | RUN | 0.408878 | 1.093900 | 1.164286 | 0.001982 | 0.001886 | 0.001953 |
| env_var.test | RUN | 0.561442 | 2.676583 | 1.938322 | 0.002120 | 0.002531 | 0.002292 |
| examples.test | RUN | 0.529827 | 1.743484 | 1.784648 | 0.002019 | 0.002267 | 0.001911 |
| external_transforms.test | RUN | 0.519162 | 1.465826 | 1.603584 | 0.002233 | 0.002217 | 0.001922 |
| lambda.test | RUN | 0.505624 | 1.502397 | 1.614905 | 0.002033 | 0.002328 | 0.002032 |
| make_expr.test | RUN | 0.506058 | 2.461167 | 1.734564 | 0.002300 | 0.002743 | 0.002354 |
| matches.test | RUN | 0.456709 | 1.215865 | 1.403306 | 0.002005 | 0.002300 | 0.001937 |
| flatten.test | RUN | 0.842123 | 3.615146 | 3.453574 | 0.002092 | 0.002402 | 0.001906 |
| switch.test | RUN | 0.441888 | 1.232190 | 1.317764 | 0.002002 | 0.002267 | 0.001991 |
| toy_spirit.test | RUN | 0.499071 | 1.543538 | 1.711122 | 0.001961 | 0.002227 | 0.001954 |
| toy_spirit2.test | RUN | 0.544954 | 1.643927 | 1.810749 | 0.001971 | 0.002456 | 0.001910 |
| make.test | RUN | 0.431503 | 1.587807 | 1.325484 | 0.002322 | 0.002433 | 0.002362 |
| mem_ptr.test | RUN | 0.567113 | 2.569792 | 1.944527 | 0.002321 | 0.002604 | 0.002332 |
| mpl.test | RUN | 0.488539 | 1.290689 | 1.433439 | 0.002048 | 0.002146 | 0.001957 |
| noinvoke.test | RUN | 0.416862 | 1.062647 | 1.192491 | 0.002144 | 0.002463 | 0.001918 |
| pack_expansion.test | RUN | 0.507458 | 1.609474 | 1.544995 | 0.001594 | 0.002378 | 0.001528 |
| protect.test | RUN | 0.386542 | 1.012878 | 0.973170 | 0.001475 | 0.001631 | 0.001452 |
| bug2407.test | COMPILE | 0.280416 | 0.788079 | 0.784210 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.998×, 1.005× | 0.990× |
| clang | 0.988× | 0.985×, 0.991× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001286s | 0.001250s | 0.001237s | byte equality observed |
| constrained_ops.test | 10 | 0.001246s | 0.001249s | 0.001256s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001230s | 0.001219s | 0.001233s | byte equality observed |
| deduce_domain.test | 10 | 0.001225s | 0.001237s | 0.001228s | byte equality observed |
| deep_copy.test | 10 | 0.001230s | 0.001218s | 0.001269s | byte equality observed |
| display_expr.test | 10 | 0.001208s | 0.001249s | 0.001199s | byte equality observed |
| env_var.test | 10 | 0.001381s | 0.001325s | 0.001367s | byte equality observed |
| examples.test | 10 | 0.001265s | 0.001311s | 0.001215s | byte equality observed |
| external_transforms.test | 10 | 0.001255s | 0.001208s | 0.001218s | byte equality observed |
| flatten.test | 10 | 0.001266s | 0.001275s | 0.001220s | byte equality observed |
| lambda.test | 10 | 0.001223s | 0.001259s | 0.001211s | byte equality observed |
| make.test | 10 | 0.001299s | 0.001315s | 0.001309s | byte equality observed |
| make_expr.test | 10 | 0.001394s | 0.001399s | 0.001397s | byte equality observed |
| matches.test | 10 | 0.001269s | 0.001260s | 0.001209s | byte equality observed |
| mem_ptr.test | 10 | 0.001350s | 0.001368s | 0.001339s | byte equality observed |
| mpl.test | 10 | 0.001265s | 0.001231s | 0.001202s | byte equality observed |
| noinvoke.test | 10 | 0.001242s | 0.001229s | 0.001208s | byte equality observed |
| pack_expansion.test | 10 | 0.001252s | 0.001276s | 0.001220s | byte equality observed |
| protect.test | 10 | 0.001227s | 0.001251s | 0.001229s | byte equality observed |
| switch.test | 10 | 0.001241s | 0.001242s | 0.001224s | byte equality observed |
| toy_spirit.test | 10 | 0.001217s | 0.001216s | 0.001207s | byte equality observed |
| toy_spirit2.test | 10 | 0.001237s | 0.001233s | 0.001203s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
