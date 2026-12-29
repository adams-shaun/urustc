# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.487409 | 1.096968 | 1.209595 | 0.003028 | 0.002946 | 0.002462 |
| constrained_ops.test | RUN | 0.511936 | 1.244976 | 1.422646 | 0.002965 | 0.003006 | 0.002662 |
| cpp-next_bug.test | RUN | 0.526936 | 1.287689 | 1.435564 | 0.002959 | 0.002938 | 0.002521 |
| deep_copy.test | RUN | 0.457588 | 1.158931 | 1.201104 | 0.002986 | 0.002536 | 0.002598 |
| display_expr.test | RUN | 0.532205 | 1.483049 | 1.464146 | 0.002895 | 0.002609 | 0.002825 |
| deduce_domain.test | RUN | 0.432129 | 1.002026 | 1.094175 | 0.002587 | 0.002681 | 0.002800 |
| env_var.test | RUN | 0.570968 | 2.415697 | 1.732726 | 0.003393 | 0.003456 | 0.003496 |
| examples.test | RUN | 0.562109 | 1.577754 | 1.688391 | 0.002984 | 0.002518 | 0.002646 |
| external_transforms.test | RUN | 0.528169 | 1.304430 | 1.454044 | 0.002972 | 0.002636 | 0.002870 |
| lambda.test | RUN | 0.528785 | 1.326288 | 1.520797 | 0.002658 | 0.002761 | 0.002411 |
| make_expr.test | RUN | 0.519109 | 2.163995 | 1.590752 | 0.003439 | 0.003902 | 0.003752 |
| matches.test | RUN | 0.485845 | 1.096779 | 1.289926 | 0.002504 | 0.003000 | 0.002866 |
| flatten.test | RUN | 0.831063 | 3.268866 | 3.218506 | 0.003801 | 0.003092 | 0.002647 |
| switch.test | RUN | 0.453629 | 1.144831 | 1.209117 | 0.002907 | 0.003067 | 0.002541 |
| toy_spirit.test | RUN | 0.509330 | 1.495450 | 1.548226 | 0.003043 | 0.003043 | 0.002956 |
| toy_spirit2.test | RUN | 0.547688 | 1.504077 | 1.676727 | 0.002818 | 0.002913 | 0.002878 |
| make.test | RUN | 0.460544 | 1.423503 | 1.205902 | 0.003461 | 0.003202 | 0.003306 |
| mem_ptr.test | RUN | 0.568213 | 2.270626 | 1.727407 | 0.003345 | 0.003568 | 0.003566 |
| mpl.test | RUN | 0.510648 | 1.127381 | 1.276666 | 0.002642 | 0.002984 | 0.002660 |
| noinvoke.test | RUN | 0.423097 | 0.966660 | 1.077815 | 0.002760 | 0.002973 | 0.002907 |
| pack_expansion.test | RUN | 0.502281 | 1.385118 | 1.363254 | 0.002549 | 0.002494 | 0.003069 |
| protect.test | RUN | 0.367598 | 1.074859 | 0.949305 | 0.002241 | 0.002280 | 0.002338 |
| bug2407.test | COMPILE | 0.331699 | 0.769561 | 0.775593 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973×† | 0.912×, 1.034× | 1.022× |
| clang | 0.965× | 0.973×, 0.956× | 1.024× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001596s | 0.001542s | 0.001536s | byte equality observed |
| constrained_ops.test | 10 | 0.001531s | 0.001512s | 0.001496s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001567s | 0.001530s | 0.001511s | byte equality observed |
| deduce_domain.test | 10 | 0.001547s | 0.001516s | 0.001482s | byte equality observed |
| deep_copy.test | 10 | 0.001553s | 0.001575s | 0.001499s | byte equality observed |
| display_expr.test | 10 | 0.001564s | 0.001541s | 0.001502s | byte equality observed |
| env_var.test | 10 | 0.001827s | 0.001866s | 0.001807s | byte equality observed |
| examples.test | 10 | 0.001548s | 0.001574s | 0.001545s | byte equality observed |
| external_transforms.test | 10 | 0.001578s | 0.001543s | 0.001559s | byte equality observed |
| flatten.test | 10 | 0.001586s | 0.001581s | 0.001595s | byte equality observed |
| lambda.test | 10 | 0.001520s | 0.001503s | 0.001532s | byte equality observed |
| make.test | 10 | 0.001700s | 0.001708s | 0.001687s | byte equality observed |
| make_expr.test | 9 | 0.001936s | 0.001900s | 0.001919s | byte equality observed |
| matches.test | 10 | 0.001528s | 0.001513s | 0.001490s | byte equality observed |
| mem_ptr.test | 10 | 0.001848s | 0.001780s | 0.001767s | byte equality observed |
| mpl.test | 10 | 0.001534s | 0.001491s | 0.001488s | byte equality observed |
| noinvoke.test | 10 | 0.001558s | 0.001489s | 0.001475s | byte equality observed |
| pack_expansion.test | 10 | 0.001604s | 0.001523s | 0.001519s | byte equality observed |
| protect.test | 10 | 0.001587s | 0.001529s | 0.001546s | byte equality observed |
| switch.test | 10 | 0.001516s | 0.001504s | 0.001473s | byte equality observed |
| toy_spirit.test | 10 | 0.001553s | 0.001496s | 0.001509s | byte equality observed |
| toy_spirit2.test | 10 | 0.001528s | 0.001476s | 0.001513s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
