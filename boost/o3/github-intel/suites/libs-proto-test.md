# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.653228 | 1.721539 | 1.941235 | 0.002742 | 0.002709 | 0.002554 |
| constrained_ops.test | RUN | 0.750405 | 1.851213 | 2.304322 | 0.002583 | 0.002750 | 0.002688 |
| cpp-next_bug.test | RUN | 0.761138 | 1.988958 | 2.284062 | 0.002432 | 0.002699 | 0.002687 |
| deep_copy.test | RUN | 0.644172 | 1.776834 | 1.916067 | 0.002545 | 0.002608 | 0.002506 |
| display_expr.test | RUN | 0.757656 | 2.177191 | 2.405614 | 0.002879 | 0.002766 | 0.002703 |
| deduce_domain.test | RUN | 0.613323 | 1.534890 | 1.762325 | 0.002734 | 0.002671 | 0.002123 |
| env_var.test | RUN | 0.832186 | 3.723061 | 2.899258 | 0.003153 | 0.003127 | 0.003057 |
| examples.test | RUN | 0.781932 | 2.396818 | 2.673656 | 0.002795 | 0.002620 | 0.002479 |
| external_transforms.test | RUN | 0.767673 | 2.103103 | 2.410338 | 0.002782 | 0.002663 | 0.002689 |
| lambda.test | RUN | 0.754417 | 2.107243 | 2.449181 | 0.002268 | 0.002617 | 0.002540 |
| make_expr.test | RUN | 0.754929 | 3.435002 | 2.536278 | 0.003465 | 0.003348 | 0.003223 |
| matches.test | RUN | 0.668514 | 1.723456 | 2.100717 | 0.002833 | 0.002829 | 0.002586 |
| flatten.test | RUN | 1.232441 | 4.793632 | 5.060880 | 0.002824 | 0.002834 | 0.002559 |
| switch.test | RUN | 0.650314 | 1.745392 | 1.980182 | 0.002808 | 0.002636 | 0.002550 |
| toy_spirit.test | RUN | 0.731438 | 2.186459 | 2.508222 | 0.002691 | 0.002816 | 0.002596 |
| toy_spirit2.test | RUN | 0.800676 | 2.314420 | 2.656656 | 0.002952 | 0.002675 | 0.002623 |
| make.test | RUN | 0.645668 | 2.202583 | 1.949794 | 0.003074 | 0.002930 | 0.002852 |
| mem_ptr.test | RUN | 0.849298 | 3.584833 | 2.913446 | 0.003182 | 0.003293 | 0.003124 |
| mpl.test | RUN | 0.736671 | 1.860443 | 2.176515 | 0.002591 | 0.002666 | 0.002527 |
| noinvoke.test | RUN | 0.619707 | 1.507712 | 1.796821 | 0.002590 | 0.002639 | 0.002495 |
| pack_expansion.test | RUN | 0.673387 | 2.308020 | 2.402899 | 0.002060 | 0.002803 | 0.002732 |
| protect.test | RUN | 0.533791 | 1.516964 | 1.200970 | 0.001998 | 0.001848 | 0.001723 |
| bug2407.test | COMPILE | 0.496831 | 1.151584 | 1.247960 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.994×, 0.984× | 0.990× |
| clang | 0.985× | 0.975×, 0.995× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001584s | 0.001569s | 0.001608s | byte equality observed |
| constrained_ops.test | 10 | 0.001494s | 0.001555s | 0.001599s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001511s | 0.001620s | 0.001524s | byte equality observed |
| deduce_domain.test | 10 | 0.001578s | 0.001492s | 0.001476s | byte equality observed |
| deep_copy.test | 10 | 0.001589s | 0.001590s | 0.001558s | byte equality observed |
| display_expr.test | 10 | 0.001548s | 0.001537s | 0.001625s | byte equality observed |
| env_var.test | 10 | 0.001759s | 0.001773s | 0.001744s | byte equality observed |
| examples.test | 9 | 0.001560s | 0.001549s | 0.001586s | byte equality observed |
| external_transforms.test | 10 | 0.001567s | 0.001561s | 0.001614s | byte equality observed |
| flatten.test | 10 | 0.001611s | 0.001587s | 0.001564s | byte equality observed |
| lambda.test | 10 | 0.001547s | 0.001507s | 0.001615s | byte equality observed |
| make.test | 10 | 0.001634s | 0.001609s | 0.001587s | byte equality observed |
| make_expr.test | 10 | 0.001822s | 0.001752s | 0.001822s | byte equality observed |
| matches.test | 10 | 0.001590s | 0.001564s | 0.001471s | byte equality observed |
| mem_ptr.test | 10 | 0.001746s | 0.001687s | 0.001701s | byte equality observed |
| mpl.test | 10 | 0.001557s | 0.001563s | 0.001525s | byte equality observed |
| noinvoke.test | 10 | 0.001610s | 0.001511s | 0.001460s | byte equality observed |
| pack_expansion.test | 10 | 0.001554s | 0.001552s | 0.001574s | byte equality observed |
| protect.test | 10 | 0.001590s | 0.001606s | 0.001525s | byte equality observed |
| switch.test | 10 | 0.001564s | 0.001522s | 0.001481s | byte equality observed |
| toy_spirit.test | 10 | 0.001536s | 0.001550s | 0.001475s | byte equality observed |
| toy_spirit2.test | 10 | 0.001539s | 0.001559s | 0.001582s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
