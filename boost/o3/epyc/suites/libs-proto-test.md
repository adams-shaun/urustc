# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.748563 | 1.881736 | 2.567059 | 0.003519 | 0.003911 | 0.003974 |
| constrained_ops.test | RUN | 0.840079 | 2.041098 | 2.866115 | 0.003268 | 0.003797 | 0.003692 |
| cpp-next_bug.test | RUN | 0.856444 | 2.128393 | 2.951797 | 0.003458 | 0.003846 | 0.004002 |
| deep_copy.test | RUN | 0.731632 | 1.888342 | 2.522247 | 0.003457 | 0.003734 | 0.003393 |
| display_expr.test | RUN | 0.873602 | 2.326076 | 3.016009 | 0.003985 | 0.003597 | 0.003517 |
| deduce_domain.test | RUN | 0.712796 | 1.603452 | 2.354895 | 0.003523 | 0.003739 | 0.003224 |
| env_var.test | RUN | 0.941327 | 3.975372 | 3.434689 | 0.004352 | 0.004400 | 0.004555 |
| examples.test | RUN | 0.893037 | 2.618975 | 3.477184 | 0.003610 | 0.003217 | 0.003856 |
| external_transforms.test | RUN | 0.887852 | 2.176415 | 3.085155 | 0.003665 | 0.003570 | 0.003644 |
| lambda.test | RUN | 0.875996 | 2.253644 | 3.084895 | 0.003502 | 0.003349 | 0.003693 |
| make_expr.test | RUN | 0.858164 | 3.628137 | 3.155139 | 0.004768 | 0.005280 | 0.004937 |
| matches.test | RUN | 0.806865 | 1.840035 | 2.714135 | 0.003650 | 0.003739 | 0.003331 |
| flatten.test | RUN | 1.386511 | 5.170663 | 6.332930 | 0.004065 | 0.003654 | 0.003885 |
| switch.test | RUN | 0.758253 | 1.828752 | 2.527152 | 0.003900 | 0.003615 | 0.003889 |
| toy_spirit.test | RUN | 0.884615 | 2.432488 | 3.260574 | 0.003762 | 0.003707 | 0.004076 |
| toy_spirit2.test | RUN | 0.900549 | 2.451797 | 3.416020 | 0.003479 | 0.003629 | 0.003455 |
| make.test | RUN | 0.748069 | 2.407439 | 2.500480 | 0.004552 | 0.003949 | 0.004311 |
| mem_ptr.test | RUN | 0.956347 | 3.668801 | 3.603442 | 0.004314 | 0.004552 | 0.004728 |
| mpl.test | RUN | 0.873386 | 1.980409 | 2.762401 | 0.003588 | 0.003558 | 0.003515 |
| noinvoke.test | RUN | 0.718132 | 1.713326 | 2.295557 | 0.003333 | 0.003844 | 0.004021 |
| pack_expansion.test | RUN | 0.886543 | 2.364227 | 3.052103 | 0.002981 | 0.002747 | 0.004066 |
| protect.test | RUN | 0.484725 | 1.691047 | 1.679357 | 0.002716 | 0.002873 | 0.002799 |
| bug2407.test | COMPILE | 0.624876 | 1.215026 | 1.545030 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.999×, 0.993× | 1.013× |
| clang | 0.983× | 0.980×, 0.986× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002028s | 0.002033s | 0.002047s | byte equality observed |
| constrained_ops.test | 9 | 0.002060s | 0.002063s | 0.002038s | byte equality observed |
| cpp-next_bug.test | 10 | 0.002094s | 0.001979s | 0.002057s | byte equality observed |
| deduce_domain.test | 10 | 0.002036s | 0.002051s | 0.001999s | byte equality observed |
| deep_copy.test | 9 | 0.002063s | 0.002057s | 0.001994s | byte equality observed |
| display_expr.test | 9 | 0.002005s | 0.001978s | 0.001984s | byte equality observed |
| env_var.test | 8 | 0.002460s | 0.002440s | 0.002419s | byte equality observed |
| examples.test | 9 | 0.002050s | 0.002045s | 0.002086s | byte equality observed |
| external_transforms.test | 8 | 0.002013s | 0.002023s | 0.001989s | byte equality observed |
| flatten.test | 9 | 0.002119s | 0.002110s | 0.002102s | byte equality observed |
| lambda.test | 9 | 0.002015s | 0.002060s | 0.001981s | byte equality observed |
| make.test | 8 | 0.002226s | 0.002259s | 0.002218s | byte equality observed |
| make_expr.test | 7 | 0.002596s | 0.002548s | 0.002472s | byte equality observed |
| matches.test | 10 | 0.001999s | 0.001948s | 0.002019s | byte equality observed |
| mem_ptr.test | 8 | 0.002431s | 0.002369s | 0.002403s | byte equality observed |
| mpl.test | 10 | 0.002064s | 0.002031s | 0.002031s | byte equality observed |
| noinvoke.test | 9 | 0.001988s | 0.001976s | 0.002030s | byte equality observed |
| pack_expansion.test | 9 | 0.002175s | 0.002062s | 0.002138s | byte equality observed |
| protect.test | 9 | 0.002097s | 0.002140s | 0.002124s | byte equality observed |
| switch.test | 9 | 0.002045s | 0.002142s | 0.002084s | byte equality observed |
| toy_spirit.test | 9 | 0.002069s | 0.002040s | 0.001987s | byte equality observed |
| toy_spirit2.test | 9 | 0.002086s | 0.002059s | 0.002002s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
