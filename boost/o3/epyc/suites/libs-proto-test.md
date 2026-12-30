# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.461173 | 1.106776 | 1.263062 | 0.002917 | 0.002897 | 0.002753 |
| constrained_ops.test | RUN | 0.519590 | 1.208466 | 1.415698 | 0.002904 | 0.002949 | 0.002962 |
| cpp-next_bug.test | RUN | 0.543766 | 1.258716 | 1.527999 | 0.002694 | 0.002705 | 0.002969 |
| deep_copy.test | RUN | 0.452492 | 1.095015 | 1.264928 | 0.002767 | 0.002677 | 0.003022 |
| display_expr.test | RUN | 0.535252 | 1.396568 | 1.528503 | 0.003144 | 0.002423 | 0.003281 |
| deduce_domain.test | RUN | 0.445363 | 0.942390 | 1.142521 | 0.002600 | 0.002568 | 0.003048 |
| env_var.test | RUN | 0.578415 | 2.361807 | 1.823965 | 0.003487 | 0.002918 | 0.003559 |
| examples.test | RUN | 0.570440 | 1.582367 | 1.775421 | 0.003485 | 0.002336 | 0.003056 |
| external_transforms.test | RUN | 0.593920 | 1.337501 | 1.570634 | 0.003075 | 0.002395 | 0.003131 |
| lambda.test | RUN | 0.579373 | 1.305552 | 1.576820 | 0.002587 | 0.002896 | 0.002586 |
| make_expr.test | RUN | 0.563161 | 2.132468 | 1.712200 | 0.003745 | 0.003835 | 0.003973 |
| matches.test | RUN | 0.485219 | 1.075573 | 1.370691 | 0.003079 | 0.002862 | 0.002755 |
| flatten.test | RUN | 0.891463 | 3.127314 | 3.405515 | 0.003228 | 0.003125 | 0.002848 |
| switch.test | RUN | 0.459718 | 1.085231 | 1.252898 | 0.003429 | 0.002887 | 0.003078 |
| toy_spirit.test | RUN | 0.528138 | 1.398116 | 1.680572 | 0.003075 | 0.003059 | 0.003101 |
| toy_spirit2.test | RUN | 0.570973 | 1.457824 | 1.816297 | 0.003044 | 0.002712 | 0.002831 |
| make.test | RUN | 0.455344 | 1.362043 | 1.319731 | 0.004227 | 0.003544 | 0.003618 |
| mem_ptr.test | RUN | 0.585799 | 2.345549 | 1.877772 | 0.003066 | 0.003480 | 0.003453 |
| mpl.test | RUN | 0.512422 | 1.129041 | 1.346537 | 0.002910 | 0.002974 | 0.003081 |
| noinvoke.test | RUN | 0.437539 | 0.973753 | 1.117625 | 0.002566 | 0.003098 | 0.003086 |
| pack_expansion.test | RUN | 0.480701 | 1.425907 | 1.477633 | 0.002557 | 0.002409 | 0.002470 |
| protect.test | RUN | 0.403815 | 1.101215 | 0.993896 | 0.002466 | 0.002275 | 0.002534 |
| bug2407.test | COMPILE | 0.375660 | 0.674616 | 0.769046 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.049×† | 1.095×, 1.003× | 1.027× |
| clang | 1.009× | 1.002×, 1.016× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001575s | 0.001640s | 0.001528s | byte equality observed |
| constrained_ops.test | 10 | 0.001534s | 0.001589s | 0.001536s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001534s | 0.001591s | 0.001554s | byte equality observed |
| deduce_domain.test | 10 | 0.001536s | 0.001663s | 0.001566s | byte equality observed |
| deep_copy.test | 10 | 0.001543s | 0.001624s | 0.001551s | byte equality observed |
| display_expr.test | 10 | 0.001534s | 0.001622s | 0.001579s | byte equality observed |
| env_var.test | 10 | 0.001907s | 0.001946s | 0.001894s | byte equality observed |
| examples.test | 10 | 0.001570s | 0.001623s | 0.001598s | byte equality observed |
| external_transforms.test | 10 | 0.001618s | 0.001644s | 0.001592s | byte equality observed |
| flatten.test | 10 | 0.001629s | 0.001713s | 0.001644s | byte equality observed |
| lambda.test | 10 | 0.001557s | 0.001608s | 0.001590s | byte equality observed |
| make.test | 10 | 0.001773s | 0.001806s | 0.001764s | byte equality observed |
| make_expr.test | 10 | 0.001980s | 0.002060s | 0.001999s | byte equality observed |
| matches.test | 10 | 0.001551s | 0.001602s | 0.001555s | byte equality observed |
| mem_ptr.test | 10 | 0.001839s | 0.001934s | 0.001856s | byte equality observed |
| mpl.test | 10 | 0.001587s | 0.001588s | 0.001567s | byte equality observed |
| noinvoke.test | 10 | 0.001602s | 0.001595s | 0.001585s | byte equality observed |
| pack_expansion.test | 10 | 0.001626s | 0.001667s | 0.001612s | byte equality observed |
| protect.test | 10 | 0.001605s | 0.001685s | 0.001640s | byte equality observed |
| switch.test | 10 | 0.001536s | 0.001602s | 0.001575s | byte equality observed |
| toy_spirit.test | 10 | 0.001561s | 0.001613s | 0.001557s | byte equality observed |
| toy_spirit2.test | 10 | 0.001581s | 0.001581s | 0.001562s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
