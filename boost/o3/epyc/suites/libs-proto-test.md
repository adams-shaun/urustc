# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.757729 | 1.928625 | 2.603220 | 0.003964 | 0.003971 | 0.003919 |
| constrained_ops.test | RUN | 0.869282 | 1.973966 | 2.883333 | 0.003881 | 0.003969 | 0.003558 |
| cpp-next_bug.test | RUN | 0.865822 | 2.130637 | 2.973336 | 0.003306 | 0.003669 | 0.003785 |
| deep_copy.test | RUN | 0.764220 | 1.934752 | 2.500626 | 0.003817 | 0.003657 | 0.003980 |
| display_expr.test | RUN | 0.893773 | 2.315702 | 2.992768 | 0.003815 | 0.003648 | 0.003799 |
| deduce_domain.test | RUN | 0.699694 | 1.651317 | 2.328485 | 0.003806 | 0.003569 | 0.004122 |
| env_var.test | RUN | 0.946759 | 4.045065 | 3.680729 | 0.004818 | 0.004448 | 0.005028 |
| examples.test | RUN | 0.912090 | 2.568906 | 3.413629 | 0.003765 | 0.003562 | 0.003522 |
| external_transforms.test | RUN | 0.879659 | 2.192745 | 3.096876 | 0.003308 | 0.003513 | 0.003877 |
| lambda.test | RUN | 0.857416 | 2.250136 | 3.263709 | 0.003523 | 0.003850 | 0.003905 |
| make_expr.test | RUN | 0.858342 | 3.654804 | 3.342987 | 0.005058 | 0.005670 | 0.005438 |
| matches.test | RUN | 0.799523 | 1.850658 | 2.652132 | 0.003492 | 0.003932 | 0.004077 |
| flatten.test | RUN | 1.412230 | 5.284288 | 6.478940 | 0.003890 | 0.003931 | 0.004035 |
| switch.test | RUN | 0.752420 | 1.895690 | 2.604365 | 0.003867 | 0.003750 | 0.003985 |
| toy_spirit.test | RUN | 0.849662 | 2.351401 | 3.307368 | 0.003823 | 0.004037 | 0.003779 |
| toy_spirit2.test | RUN | 0.942923 | 2.451767 | 3.444975 | 0.003594 | 0.003865 | 0.003227 |
| make.test | RUN | 0.727651 | 2.321203 | 2.590054 | 0.004444 | 0.004176 | 0.003853 |
| mem_ptr.test | RUN | 0.948470 | 3.869754 | 3.669634 | 0.004309 | 0.004458 | 0.004373 |
| mpl.test | RUN | 0.835596 | 2.016912 | 2.829770 | 0.003369 | 0.003691 | 0.003644 |
| noinvoke.test | RUN | 0.714110 | 1.626698 | 2.340165 | 0.003521 | 0.004008 | 0.003575 |
| pack_expansion.test | RUN | 0.842133 | 2.520247 | 3.001846 | 0.004026 | 0.002754 | 0.004133 |
| protect.test | RUN | 0.523978 | 1.670120 | 1.610719 | 0.002775 | 0.002803 | 0.002704 |
| bug2407.test | COMPILE | 0.563621 | 1.078372 | 1.424409 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.980×, 0.987× | 0.990× |
| clang | 0.976× | 0.979×, 0.974× | 0.972× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002151s | 0.002049s | 0.002028s | byte equality observed |
| constrained_ops.test | 5 | 0.002055s | 0.001983s | 0.002069s | byte equality observed |
| cpp-next_bug.test | 8 | 0.002136s | 0.002113s | 0.002017s | byte equality observed |
| deduce_domain.test | 8 | 0.002089s | 0.002007s | 0.002029s | byte equality observed |
| deep_copy.test | 9 | 0.002083s | 0.002104s | 0.002048s | byte equality observed |
| display_expr.test | 9 | 0.002172s | 0.002112s | 0.002113s | byte equality observed |
| env_var.test | 6 | 0.002483s | 0.002456s | 0.002444s | byte equality observed |
| examples.test | 8 | 0.002054s | 0.002032s | 0.002055s | byte equality observed |
| external_transforms.test | 8 | 0.002169s | 0.002071s | 0.002097s | byte equality observed |
| flatten.test | 8 | 0.002184s | 0.002097s | 0.002081s | byte equality observed |
| lambda.test | 7 | 0.002129s | 0.002123s | 0.002089s | byte equality observed |
| make.test | 8 | 0.002310s | 0.002266s | 0.002232s | byte equality observed |
| make_expr.test | 8 | 0.002651s | 0.002580s | 0.002558s | byte equality observed |
| matches.test | 9 | 0.002024s | 0.001991s | 0.002015s | byte equality observed |
| mem_ptr.test | 8 | 0.002529s | 0.002444s | 0.002520s | byte equality observed |
| mpl.test | 9 | 0.002072s | 0.002039s | 0.002065s | byte equality observed |
| noinvoke.test | 9 | 0.002035s | 0.001998s | 0.002017s | byte equality observed |
| pack_expansion.test | 9 | 0.002184s | 0.002239s | 0.002116s | byte equality observed |
| protect.test | 9 | 0.002179s | 0.002134s | 0.002156s | byte equality observed |
| switch.test | 9 | 0.002091s | 0.002143s | 0.002026s | byte equality observed |
| toy_spirit.test | 8 | 0.002087s | 0.002095s | 0.002005s | byte equality observed |
| toy_spirit2.test | 7 | 0.002127s | 0.002059s | 0.002152s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
