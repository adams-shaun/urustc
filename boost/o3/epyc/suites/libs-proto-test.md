# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.737829 | 1.875745 | 2.534056 | 0.003655 | 0.003844 | 0.003794 |
| constrained_ops.test | RUN | 0.812212 | 1.963182 | 2.821492 | 0.003697 | 0.003508 | 0.003939 |
| cpp-next_bug.test | RUN | 0.844484 | 2.195366 | 2.924447 | 0.003525 | 0.003832 | 0.003819 |
| deep_copy.test | RUN | 0.703165 | 1.855332 | 2.460031 | 0.003524 | 0.003387 | 0.003733 |
| display_expr.test | RUN | 0.859885 | 2.312056 | 2.998103 | 0.003961 | 0.003824 | 0.003930 |
| deduce_domain.test | RUN | 0.677895 | 1.652464 | 2.177575 | 0.003717 | 0.003620 | 0.003778 |
| env_var.test | RUN | 0.922786 | 4.004653 | 3.493782 | 0.004207 | 0.004416 | 0.004581 |
| examples.test | RUN | 0.898843 | 2.542203 | 3.336556 | 0.003687 | 0.003520 | 0.003374 |
| external_transforms.test | RUN | 0.857559 | 2.256074 | 3.030766 | 0.003345 | 0.003397 | 0.003481 |
| lambda.test | RUN | 0.822540 | 2.228189 | 3.109115 | 0.003533 | 0.003539 | 0.003839 |
| make_expr.test | RUN | 0.828566 | 3.664235 | 3.132895 | 0.004852 | 0.005661 | 0.004654 |
| matches.test | RUN | 0.755172 | 1.865927 | 2.701486 | 0.003573 | 0.003453 | 0.003752 |
| flatten.test | RUN | 1.367488 | 5.250707 | 6.330574 | 0.003683 | 0.004147 | 0.003699 |
| switch.test | RUN | 0.739727 | 1.881684 | 2.504416 | 0.003829 | 0.003882 | 0.003399 |
| toy_spirit.test | RUN | 0.843748 | 2.399874 | 3.153540 | 0.003611 | 0.004035 | 0.003878 |
| toy_spirit2.test | RUN | 0.913783 | 2.466692 | 3.382194 | 0.003514 | 0.003693 | 0.003030 |
| make.test | RUN | 0.720010 | 2.288090 | 2.465306 | 0.004311 | 0.004590 | 0.004364 |
| mem_ptr.test | RUN | 0.927242 | 3.870895 | 3.542980 | 0.004319 | 0.004648 | 0.004806 |
| mpl.test | RUN | 0.801090 | 1.969363 | 2.694362 | 0.003092 | 0.003908 | 0.003251 |
| noinvoke.test | RUN | 0.678297 | 1.694914 | 2.277949 | 0.003185 | 0.003957 | 0.002379 |
| pack_expansion.test | RUN | 0.829739 | 2.346954 | 2.985757 | 0.004014 | 0.002825 | 0.004202 |
| protect.test | RUN | 0.445692 | 1.719319 | 1.657429 | 0.002538 | 0.002679 | 0.002639 |
| bug2407.test | COMPILE | 0.583850 | 1.178295 | 1.266150 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.996×, 0.990× | 0.998× |
| clang | 0.976× | 0.972×, 0.980× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002104s | 0.002118s | 0.002006s | byte equality observed |
| constrained_ops.test | 8 | 0.002096s | 0.001974s | 0.002050s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002033s | 0.002003s | 0.002060s | byte equality observed |
| deduce_domain.test | 9 | 0.002089s | 0.002038s | 0.001975s | byte equality observed |
| deep_copy.test | 9 | 0.002044s | 0.001940s | 0.002022s | byte equality observed |
| display_expr.test | 9 | 0.002112s | 0.002031s | 0.002030s | byte equality observed |
| env_var.test | 8 | 0.002394s | 0.002408s | 0.002447s | byte equality observed |
| examples.test | 10 | 0.002040s | 0.002004s | 0.001935s | byte equality observed |
| external_transforms.test | 9 | 0.002045s | 0.002063s | 0.002029s | byte equality observed |
| flatten.test | 9 | 0.002155s | 0.002114s | 0.002066s | byte equality observed |
| lambda.test | 9 | 0.002030s | 0.002015s | 0.001952s | byte equality observed |
| make.test | 8 | 0.002276s | 0.002274s | 0.002214s | byte equality observed |
| make_expr.test | 8 | 0.002594s | 0.002548s | 0.002494s | byte equality observed |
| matches.test | 7 | 0.002031s | 0.001980s | 0.002018s | byte equality observed |
| mem_ptr.test | 7 | 0.002417s | 0.002430s | 0.002375s | byte equality observed |
| mpl.test | 8 | 0.002028s | 0.001928s | 0.001972s | byte equality observed |
| noinvoke.test | 9 | 0.001999s | 0.001948s | 0.001943s | byte equality observed |
| pack_expansion.test | 7 | 0.002160s | 0.002139s | 0.002101s | byte equality observed |
| protect.test | 9 | 0.002082s | 0.002051s | 0.002053s | byte equality observed |
| switch.test | 9 | 0.002026s | 0.002134s | 0.002063s | byte equality observed |
| toy_spirit.test | 9 | 0.002042s | 0.002087s | 0.002054s | byte equality observed |
| toy_spirit2.test | 8 | 0.002026s | 0.001989s | 0.002012s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
