# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.438856 | 1.120073 | 1.212482 | 0.002854 | 0.003021 | 0.002895 |
| constrained_ops.test | RUN | 0.484521 | 1.157729 | 1.405680 | 0.002945 | 0.002744 | 0.003101 |
| cpp-next_bug.test | RUN | 0.512165 | 1.263472 | 1.383724 | 0.003468 | 0.002787 | 0.002973 |
| deep_copy.test | RUN | 0.420144 | 1.170205 | 1.202415 | 0.002530 | 0.002979 | 0.002791 |
| display_expr.test | RUN | 0.498848 | 1.361282 | 1.470178 | 0.002827 | 0.002998 | 0.002595 |
| deduce_domain.test | RUN | 0.403717 | 0.965410 | 1.123508 | 0.002511 | 0.002653 | 0.002607 |
| env_var.test | RUN | 0.536551 | 2.404631 | 1.757760 | 0.003531 | 0.003449 | 0.003354 |
| examples.test | RUN | 0.528282 | 1.554994 | 1.671347 | 0.002886 | 0.002795 | 0.002802 |
| external_transforms.test | RUN | 0.514988 | 1.356551 | 1.468991 | 0.002506 | 0.002685 | 0.002573 |
| lambda.test | RUN | 0.497216 | 1.320945 | 1.470593 | 0.002736 | 0.003019 | 0.002921 |
| make_expr.test | RUN | 0.494790 | 2.103245 | 1.586794 | 0.003628 | 0.003967 | 0.003637 |
| matches.test | RUN | 0.450502 | 1.090803 | 1.277116 | 0.002634 | 0.003049 | 0.002932 |
| flatten.test | RUN | 0.816901 | 3.135954 | 3.167244 | 0.005286 | 0.003182 | 0.003018 |
| switch.test | RUN | 0.430426 | 1.100072 | 1.205818 | 0.003005 | 0.003014 | 0.002548 |
| toy_spirit.test | RUN | 0.505510 | 1.365141 | 1.587811 | 0.002802 | 0.002986 | 0.002886 |
| toy_spirit2.test | RUN | 0.518760 | 1.459855 | 1.684510 | 0.002522 | 0.002993 | 0.002752 |
| make.test | RUN | 0.471342 | 1.362666 | 1.181161 | 0.003305 | 0.003466 | 0.003253 |
| mem_ptr.test | RUN | 0.566496 | 2.330118 | 1.709662 | 0.003396 | 0.003646 | 0.003217 |
| mpl.test | RUN | 0.511622 | 1.151202 | 1.300477 | 0.002833 | 0.002959 | 0.002731 |
| noinvoke.test | RUN | 0.424085 | 0.986312 | 1.100939 | 0.002584 | 0.002968 | 0.002815 |
| pack_expansion.test | RUN | 0.454241 | 1.408278 | 1.420948 | 0.002437 | 0.003143 | 0.002856 |
| protect.test | RUN | 0.387656 | 1.020052 | 0.878420 | 0.002226 | 0.002307 | 0.002177 |
| bug2407.test | COMPILE | 0.351271 | 0.705974 | 0.721377 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.003×, 0.999× | 1.026× |
| clang | 0.983× | 0.994×, 0.972× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001626s | 0.001577s | 0.001572s | byte equality observed |
| constrained_ops.test | 10 | 0.001605s | 0.001533s | 0.001608s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001607s | 0.001553s | 0.001569s | byte equality observed |
| deduce_domain.test | 10 | 0.001583s | 0.001549s | 0.001579s | byte equality observed |
| deep_copy.test | 10 | 0.001612s | 0.001576s | 0.001550s | byte equality observed |
| display_expr.test | 10 | 0.001578s | 0.001559s | 0.001568s | byte equality observed |
| env_var.test | 10 | 0.001918s | 0.001915s | 0.001857s | byte equality observed |
| examples.test | 10 | 0.001591s | 0.001586s | 0.001581s | byte equality observed |
| external_transforms.test | 10 | 0.001652s | 0.001627s | 0.001589s | byte equality observed |
| flatten.test | 10 | 0.001667s | 0.001644s | 0.001656s | byte equality observed |
| lambda.test | 10 | 0.001594s | 0.001574s | 0.001567s | byte equality observed |
| make.test | 10 | 0.001758s | 0.001747s | 0.001779s | byte equality observed |
| make_expr.test | 9 | 0.002002s | 0.002000s | 0.002009s | byte equality observed |
| matches.test | 10 | 0.001592s | 0.001602s | 0.001576s | byte equality observed |
| mem_ptr.test | 10 | 0.001918s | 0.001895s | 0.001910s | byte equality observed |
| mpl.test | 10 | 0.001594s | 0.001549s | 0.001562s | byte equality observed |
| noinvoke.test | 10 | 0.001567s | 0.001598s | 0.001585s | byte equality observed |
| pack_expansion.test | 10 | 0.001649s | 0.001632s | 0.001609s | byte equality observed |
| protect.test | 10 | 0.001636s | 0.001613s | 0.001625s | byte equality observed |
| switch.test | 10 | 0.001619s | 0.001531s | 0.001567s | byte equality observed |
| toy_spirit.test | 10 | 0.001600s | 0.001593s | 0.001548s | byte equality observed |
| toy_spirit2.test | 10 | 0.001577s | 0.001554s | 0.001538s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
