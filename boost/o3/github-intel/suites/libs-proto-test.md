# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.432980 | 1.157819 | 1.316767 | 0.002242 | 0.002100 | 0.001974 |
| constrained_ops.test | RUN | 0.497216 | 1.255753 | 1.477154 | 0.002104 | 0.001910 | 0.001995 |
| cpp-next_bug.test | RUN | 0.516284 | 1.342484 | 1.511728 | 0.001953 | 0.002026 | 0.002002 |
| deep_copy.test | RUN | 0.427363 | 1.179981 | 1.366083 | 0.002058 | 0.001855 | 0.002022 |
| display_expr.test | RUN | 0.515401 | 1.498682 | 1.652980 | 0.002116 | 0.001798 | 0.002157 |
| deduce_domain.test | RUN | 0.409648 | 1.018321 | 1.205753 | 0.002056 | 0.001824 | 0.002049 |
| env_var.test | RUN | 0.555201 | 2.559297 | 1.962206 | 0.002254 | 0.002191 | 0.002222 |
| examples.test | RUN | 0.534767 | 1.644510 | 1.849985 | 0.001946 | 0.001857 | 0.002113 |
| external_transforms.test | RUN | 0.513176 | 1.408932 | 1.636141 | 0.002047 | 0.001830 | 0.002020 |
| lambda.test | RUN | 0.502295 | 1.426207 | 1.628115 | 0.002008 | 0.002040 | 0.002066 |
| make_expr.test | RUN | 0.512267 | 2.394734 | 1.758849 | 0.002383 | 0.002576 | 0.002381 |
| matches.test | RUN | 0.451993 | 1.168930 | 1.423238 | 0.001871 | 0.002075 | 0.002102 |
| flatten.test | RUN | 0.841876 | 3.413535 | 3.565828 | 0.002023 | 0.002176 | 0.002093 |
| switch.test | RUN | 0.442884 | 1.176601 | 1.343621 | 0.002093 | 0.002001 | 0.001858 |
| toy_spirit.test | RUN | 0.504463 | 1.495609 | 1.732905 | 0.002072 | 0.002001 | 0.002070 |
| toy_spirit2.test | RUN | 0.544802 | 1.570959 | 1.902265 | 0.002088 | 0.001987 | 0.002019 |
| make.test | RUN | 0.431457 | 1.504489 | 1.341921 | 0.002342 | 0.002340 | 0.002219 |
| mem_ptr.test | RUN | 0.568016 | 2.484480 | 1.963418 | 0.002435 | 0.002266 | 0.002278 |
| mpl.test | RUN | 0.492486 | 1.217740 | 1.470034 | 0.002239 | 0.002185 | 0.001835 |
| noinvoke.test | RUN | 0.415375 | 1.053929 | 1.226063 | 0.001878 | 0.002145 | 0.001978 |
| pack_expansion.test | RUN | 0.512276 | 1.540541 | 1.627344 | 0.001611 | 0.002123 | 0.002206 |
| protect.test | RUN | 0.297599 | 1.053627 | 0.985695 | 0.001442 | 0.001452 | 0.001442 |
| bug2407.test | COMPILE | 0.367994 | 0.652599 | 0.874670 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.997×, 1.005× | 1.005× |
| clang | 0.981× | 0.975×, 0.986× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001275s | 0.001271s | 0.001266s | byte equality observed |
| constrained_ops.test | 10 | 0.001267s | 0.001291s | 0.001215s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001251s | 0.001259s | 0.001234s | byte equality observed |
| deduce_domain.test | 10 | 0.001242s | 0.001282s | 0.001199s | byte equality observed |
| deep_copy.test | 10 | 0.001255s | 0.001261s | 0.001240s | byte equality observed |
| display_expr.test | 10 | 0.001265s | 0.001286s | 0.001256s | byte equality observed |
| env_var.test | 10 | 0.001373s | 0.001376s | 0.001352s | byte equality observed |
| examples.test | 10 | 0.001334s | 0.001305s | 0.001242s | byte equality observed |
| external_transforms.test | 10 | 0.001274s | 0.001260s | 0.001256s | byte equality observed |
| flatten.test | 10 | 0.001294s | 0.001290s | 0.001269s | byte equality observed |
| lambda.test | 10 | 0.001272s | 0.001284s | 0.001241s | byte equality observed |
| make.test | 10 | 0.001321s | 0.001327s | 0.001314s | byte equality observed |
| make_expr.test | 10 | 0.001415s | 0.001452s | 0.001415s | byte equality observed |
| matches.test | 10 | 0.001285s | 0.001264s | 0.001235s | byte equality observed |
| mem_ptr.test | 10 | 0.001379s | 0.001376s | 0.001379s | byte equality observed |
| mpl.test | 10 | 0.001254s | 0.001305s | 0.001219s | byte equality observed |
| noinvoke.test | 10 | 0.001268s | 0.001228s | 0.001230s | byte equality observed |
| pack_expansion.test | 10 | 0.001281s | 0.001256s | 0.001242s | byte equality observed |
| protect.test | 10 | 0.001267s | 0.001274s | 0.001258s | byte equality observed |
| switch.test | 10 | 0.001262s | 0.001257s | 0.001263s | byte equality observed |
| toy_spirit.test | 10 | 0.001265s | 0.001229s | 0.001269s | byte equality observed |
| toy_spirit2.test | 10 | 0.001253s | 0.001254s | 0.001259s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
