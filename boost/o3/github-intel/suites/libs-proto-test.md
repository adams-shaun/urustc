# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.456897 | 1.209940 | 1.316167 | 0.002152 | 0.002190 | 0.001918 |
| constrained_ops.test | RUN | 0.515801 | 1.275617 | 1.458619 | 0.002219 | 0.002178 | 0.001954 |
| cpp-next_bug.test | RUN | 0.541784 | 1.372615 | 1.525193 | 0.002096 | 0.002006 | 0.001940 |
| deep_copy.test | RUN | 0.449664 | 1.204801 | 1.341683 | 0.002113 | 0.002372 | 0.001865 |
| display_expr.test | RUN | 0.543596 | 1.511772 | 1.616874 | 0.002119 | 0.002101 | 0.001911 |
| deduce_domain.test | RUN | 0.434030 | 1.060293 | 1.164816 | 0.002380 | 0.002015 | 0.001846 |
| env_var.test | RUN | 0.591413 | 2.645058 | 1.931805 | 0.002432 | 0.002541 | 0.002310 |
| examples.test | RUN | 0.572432 | 1.692648 | 1.810136 | 0.002070 | 0.002454 | 0.001752 |
| external_transforms.test | RUN | 0.544995 | 1.441027 | 1.605593 | 0.002227 | 0.002198 | 0.002015 |
| lambda.test | RUN | 0.538726 | 1.473357 | 1.608980 | 0.002138 | 0.002390 | 0.001844 |
| make_expr.test | RUN | 0.542261 | 2.413346 | 1.752896 | 0.002462 | 0.002770 | 0.002357 |
| matches.test | RUN | 0.480594 | 1.194739 | 1.402937 | 0.002318 | 0.002105 | 0.001920 |
| flatten.test | RUN | 0.890269 | 3.574496 | 3.483261 | 0.002446 | 0.002347 | 0.002037 |
| switch.test | RUN | 0.465748 | 1.198440 | 1.304377 | 0.002350 | 0.002136 | 0.002012 |
| toy_spirit.test | RUN | 0.539295 | 1.552958 | 1.704219 | 0.002449 | 0.002333 | 0.002074 |
| toy_spirit2.test | RUN | 0.566213 | 1.630490 | 1.861154 | 0.001963 | 0.002184 | 0.002066 |
| make.test | RUN | 0.457672 | 1.539188 | 1.333125 | 0.002471 | 0.002342 | 0.002061 |
| mem_ptr.test | RUN | 0.589784 | 2.581673 | 1.937127 | 0.002370 | 0.002635 | 0.002232 |
| mpl.test | RUN | 0.520093 | 1.247857 | 1.458763 | 0.002368 | 0.002239 | 0.002006 |
| noinvoke.test | RUN | 0.443331 | 1.071177 | 1.202943 | 0.002032 | 0.002352 | 0.001970 |
| pack_expansion.test | RUN | 0.534951 | 1.587634 | 1.604022 | 0.001732 | 0.002392 | 0.002064 |
| protect.test | RUN | 0.392798 | 1.076347 | 0.920134 | 0.001709 | 0.001629 | 0.001485 |
| bug2407.test | COMPILE | 0.280381 | 0.700377 | 0.857597 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.003×, 1.002× | 0.994× |
| clang | 0.977× | 0.985×, 0.969× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001281s | 0.001252s | 0.001222s | byte equality observed |
| constrained_ops.test | 10 | 0.001232s | 0.001248s | 0.001251s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001230s | 0.001260s | 0.001207s | byte equality observed |
| deduce_domain.test | 10 | 0.001245s | 0.001222s | 0.001203s | byte equality observed |
| deep_copy.test | 10 | 0.001236s | 0.001262s | 0.001222s | byte equality observed |
| display_expr.test | 10 | 0.001237s | 0.001218s | 0.001215s | byte equality observed |
| env_var.test | 10 | 0.001347s | 0.001363s | 0.001340s | byte equality observed |
| examples.test | 10 | 0.001286s | 0.001277s | 0.001261s | byte equality observed |
| external_transforms.test | 10 | 0.001244s | 0.001269s | 0.001218s | byte equality observed |
| flatten.test | 10 | 0.001275s | 0.001247s | 0.001228s | byte equality observed |
| lambda.test | 10 | 0.001231s | 0.001217s | 0.001228s | byte equality observed |
| make.test | 10 | 0.001292s | 0.001295s | 0.001254s | byte equality observed |
| make_expr.test | 10 | 0.001398s | 0.001384s | 0.001375s | byte equality observed |
| matches.test | 10 | 0.001269s | 0.001280s | 0.001223s | byte equality observed |
| mem_ptr.test | 10 | 0.001355s | 0.001325s | 0.001329s | byte equality observed |
| mpl.test | 10 | 0.001259s | 0.001234s | 0.001229s | byte equality observed |
| noinvoke.test | 10 | 0.001213s | 0.001241s | 0.001225s | byte equality observed |
| pack_expansion.test | 10 | 0.001254s | 0.001271s | 0.001220s | byte equality observed |
| protect.test | 10 | 0.001248s | 0.001258s | 0.001238s | byte equality observed |
| switch.test | 10 | 0.001237s | 0.001238s | 0.001226s | byte equality observed |
| toy_spirit.test | 10 | 0.001211s | 0.001218s | 0.001194s | byte equality observed |
| toy_spirit2.test | 10 | 0.001241s | 0.001231s | 0.001203s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
