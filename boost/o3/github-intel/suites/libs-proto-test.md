# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.620217 | 1.626528 | 1.761288 | 0.002652 | 0.002767 | 0.002592 |
| constrained_ops.test | RUN | 0.683627 | 1.761313 | 1.993408 | 0.002730 | 0.002903 | 0.002700 |
| cpp-next_bug.test | RUN | 0.699786 | 1.897405 | 2.073452 | 0.002769 | 0.002884 | 0.002416 |
| deep_copy.test | RUN | 0.589333 | 1.635888 | 1.832985 | 0.002574 | 0.002787 | 0.002606 |
| display_expr.test | RUN | 0.716721 | 2.075302 | 2.208932 | 0.002612 | 0.002310 | 0.002721 |
| deduce_domain.test | RUN | 0.557236 | 1.412310 | 1.598549 | 0.003091 | 0.002834 | 0.002655 |
| env_var.test | RUN | 0.758008 | 3.561580 | 2.617173 | 0.003288 | 0.003302 | 0.003145 |
| examples.test | RUN | 0.746857 | 2.308793 | 2.494016 | 0.002722 | 0.002786 | 0.002701 |
| external_transforms.test | RUN | 0.712971 | 1.956771 | 2.194792 | 0.002854 | 0.002678 | 0.002607 |
| lambda.test | RUN | 0.702128 | 1.974602 | 2.251096 | 0.002728 | 0.002627 | 0.002639 |
| make_expr.test | RUN | 0.697563 | 3.266081 | 2.335779 | 0.003232 | 0.003514 | 0.003286 |
| matches.test | RUN | 0.623015 | 1.636915 | 1.921532 | 0.002689 | 0.002931 | 0.002713 |
| flatten.test | RUN | 1.141907 | 4.646512 | 4.746728 | 0.003021 | 0.003030 | 0.002768 |
| switch.test | RUN | 0.621604 | 1.632630 | 1.794899 | 0.003018 | 0.002723 | 0.002797 |
| toy_spirit.test | RUN | 0.701339 | 2.097473 | 2.309211 | 0.002979 | 0.002848 | 0.002834 |
| toy_spirit2.test | RUN | 0.742779 | 2.193764 | 2.487263 | 0.002783 | 0.002568 | 0.002603 |
| make.test | RUN | 0.591351 | 2.100452 | 1.822162 | 0.003130 | 0.003092 | 0.003123 |
| mem_ptr.test | RUN | 0.779553 | 3.388975 | 2.671096 | 0.003111 | 0.003413 | 0.003342 |
| mpl.test | RUN | 0.684530 | 1.775090 | 2.016294 | 0.002742 | 0.002939 | 0.002629 |
| noinvoke.test | RUN | 0.580627 | 1.436754 | 1.653459 | 0.002689 | 0.002875 | 0.002586 |
| pack_expansion.test | RUN | 0.697066 | 2.161146 | 2.233071 | 0.002115 | 0.002718 | 0.002772 |
| protect.test | RUN | 0.502522 | 1.411928 | 1.352604 | 0.002135 | 0.002134 | 0.001909 |
| bug2407.test | COMPILE | 0.359987 | 1.048546 | 0.982638 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.998×, 0.997× | 1.010× |
| clang | 0.976× | 0.970×, 0.981× | 1.020× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.001683s | 0.001631s | 0.001614s | byte equality observed |
| constrained_ops.test | 10 | 0.001675s | 0.001612s | 0.001595s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001664s | 0.001656s | 0.001591s | byte equality observed |
| deduce_domain.test | 10 | 0.001633s | 0.001628s | 0.001586s | byte equality observed |
| deep_copy.test | 10 | 0.001657s | 0.001664s | 0.001557s | byte equality observed |
| display_expr.test | 10 | 0.001638s | 0.001660s | 0.001604s | byte equality observed |
| env_var.test | 10 | 0.001850s | 0.001867s | 0.001824s | byte equality observed |
| examples.test | 10 | 0.001626s | 0.001723s | 0.001642s | byte equality observed |
| external_transforms.test | 9 | 0.001631s | 0.001651s | 0.001618s | byte equality observed |
| flatten.test | 10 | 0.001683s | 0.001727s | 0.001635s | byte equality observed |
| lambda.test | 10 | 0.001641s | 0.001625s | 0.001590s | byte equality observed |
| make.test | 10 | 0.001789s | 0.001708s | 0.001770s | byte equality observed |
| make_expr.test | 10 | 0.001931s | 0.001970s | 0.001921s | byte equality observed |
| matches.test | 10 | 0.001643s | 0.001596s | 0.001623s | byte equality observed |
| mem_ptr.test | 10 | 0.001860s | 0.001884s | 0.001822s | byte equality observed |
| mpl.test | 10 | 0.001621s | 0.001614s | 0.001583s | byte equality observed |
| noinvoke.test | 10 | 0.001620s | 0.001607s | 0.001638s | byte equality observed |
| pack_expansion.test | 10 | 0.001667s | 0.001675s | 0.001603s | byte equality observed |
| protect.test | 10 | 0.001658s | 0.001654s | 0.001629s | byte equality observed |
| switch.test | 9 | 0.001640s | 0.001642s | 0.001609s | byte equality observed |
| toy_spirit.test | 10 | 0.001626s | 0.001639s | 0.001586s | byte equality observed |
| toy_spirit2.test | 10 | 0.001640s | 0.001613s | 0.001568s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
