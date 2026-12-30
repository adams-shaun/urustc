# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.756316 | 1.749931 | 2.031779 | 0.004058 | 0.004552 | 0.004009 |
| constrained_ops.test | RUN | 0.827275 | 1.848659 | 2.293760 | 0.004000 | 0.004090 | 0.003714 |
| cpp-next_bug.test | RUN | 0.818958 | 2.064288 | 2.320169 | 0.003335 | 0.004106 | 0.003943 |
| deep_copy.test | RUN | 0.703233 | 1.717367 | 1.994093 | 0.003857 | 0.004265 | 0.003973 |
| display_expr.test | RUN | 0.834762 | 2.129905 | 2.389827 | 0.003623 | 0.003909 | 0.003760 |
| deduce_domain.test | RUN | 0.701146 | 1.544274 | 1.727057 | 0.003695 | 0.003719 | 0.003863 |
| env_var.test | RUN | 0.909383 | 3.767729 | 2.871968 | 0.005027 | 0.004857 | 0.005034 |
| examples.test | RUN | 0.881961 | 2.389232 | 2.791523 | 0.003165 | 0.003671 | 0.003688 |
| external_transforms.test | RUN | 0.839693 | 2.048645 | 2.509578 | 0.003634 | 0.003666 | 0.003605 |
| lambda.test | RUN | 0.851957 | 2.150351 | 2.455636 | 0.003874 | 0.004181 | 0.004123 |
| make_expr.test | RUN | 0.832394 | 3.389924 | 2.627065 | 0.005318 | 0.006003 | 0.005507 |
| matches.test | RUN | 0.758311 | 1.793002 | 2.195618 | 0.003988 | 0.003610 | 0.003946 |
| flatten.test | RUN | 1.394200 | 5.125769 | 5.265128 | 0.004542 | 0.004326 | 0.004080 |
| switch.test | RUN | 0.745567 | 1.737447 | 1.989751 | 0.004151 | 0.004144 | 0.003728 |
| toy_spirit.test | RUN | 0.812276 | 2.192258 | 2.585100 | 0.004008 | 0.004781 | 0.003918 |
| toy_spirit2.test | RUN | 0.883601 | 2.275459 | 2.779611 | 0.004296 | 0.004259 | 0.003980 |
| make.test | RUN | 0.771125 | 2.205525 | 2.031330 | 0.005243 | 0.004577 | 0.004556 |
| mem_ptr.test | RUN | 0.969506 | 3.692507 | 2.943532 | 0.004634 | 0.004901 | 0.004975 |
| mpl.test | RUN | 0.834926 | 1.837296 | 2.180364 | 0.003576 | 0.004329 | 0.004074 |
| noinvoke.test | RUN | 0.720944 | 1.587067 | 1.837463 | 0.003433 | 0.004023 | 0.003958 |
| pack_expansion.test | RUN | 0.881548 | 2.293130 | 2.283797 | 0.003312 | 0.004568 | 0.003159 |
| protect.test | RUN | 0.665798 | 1.623885 | 1.505071 | 0.003187 | 0.003131 | 0.003168 |
| bug2407.test | COMPILE | 0.452586 | 1.104973 | 1.261331 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004×† | 0.968×, 1.041× | 0.978× |
| clang | 1.008×† | 1.060×, 0.957× | 0.969× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 8 | 0.002138s | 0.002031s | 0.001970s | byte equality observed |
| constrained_ops.test | 10 | 0.002049s | 0.001981s | 0.001924s | byte equality observed |
| cpp-next_bug.test | 8 | 0.002060s | 0.001971s | 0.001978s | byte equality observed |
| deduce_domain.test | 9 | 0.002056s | 0.001989s | 0.002060s | byte equality observed |
| deep_copy.test | 8 | 0.002069s | 0.001954s | 0.001942s | byte equality observed |
| display_expr.test | 9 | 0.002123s | 0.002062s | 0.002042s | byte equality observed |
| env_var.test | 7 | 0.002549s | 0.002386s | 0.002464s | byte equality observed |
| examples.test | 9 | 0.002092s | 0.002093s | 0.002060s | byte equality observed |
| external_transforms.test | 9 | 0.002118s | 0.002070s | 0.002083s | byte equality observed |
| flatten.test | 9 | 0.002184s | 0.002122s | 0.002175s | byte equality observed |
| lambda.test | 9 | 0.002129s | 0.001936s | 0.002058s | byte equality observed |
| make.test | 8 | 0.002328s | 0.002236s | 0.002389s | byte equality observed |
| make_expr.test | 7 | 0.002660s | 0.002534s | 0.002789s | byte equality observed |
| matches.test | 8 | 0.002030s | 0.001992s | 0.002146s | byte equality observed |
| mem_ptr.test | 8 | 0.002465s | 0.002551s | 0.002461s | byte equality observed |
| mpl.test | 8 | 0.002028s | 0.002150s | 0.002034s | byte equality observed |
| noinvoke.test | 9 | 0.001957s | 0.002126s | 0.002032s | byte equality observed |
| pack_expansion.test | 9 | 0.002082s | 0.002172s | 0.002122s | byte equality observed |
| protect.test | 9 | 0.002066s | 0.002172s | 0.002053s | byte equality observed |
| switch.test | 9 | 0.002017s | 0.002114s | 0.001940s | byte equality observed |
| toy_spirit.test | 9 | 0.002008s | 0.002117s | 0.001945s | byte equality observed |
| toy_spirit2.test | 8 | 0.002033s | 0.002058s | 0.001987s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
