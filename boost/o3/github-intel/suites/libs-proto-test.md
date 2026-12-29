# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.461361 | 1.181723 | 1.363298 | 0.002079 | 0.002305 | 0.002284 |
| constrained_ops.test | RUN | 0.508333 | 1.339866 | 1.533475 | 0.002232 | 0.002202 | 0.002248 |
| cpp-next_bug.test | RUN | 0.528782 | 1.429339 | 1.566415 | 0.002068 | 0.002030 | 0.001888 |
| deep_copy.test | RUN | 0.441643 | 1.289946 | 1.435965 | 0.002122 | 0.002013 | 0.001967 |
| display_expr.test | RUN | 0.533276 | 1.594852 | 1.678914 | 0.002430 | 0.001700 | 0.002118 |
| deduce_domain.test | RUN | 0.414201 | 1.101633 | 1.299649 | 0.002245 | 0.001978 | 0.002172 |
| env_var.test | RUN | 0.583254 | 2.718356 | 2.006775 | 0.002444 | 0.002440 | 0.002516 |
| examples.test | RUN | 0.541668 | 1.748964 | 1.932454 | 0.002320 | 0.001871 | 0.002273 |
| external_transforms.test | RUN | 0.535842 | 1.520963 | 1.691517 | 0.002253 | 0.002135 | 0.002240 |
| lambda.test | RUN | 0.513811 | 1.458449 | 1.745692 | 0.002307 | 0.002031 | 0.002138 |
| make_expr.test | RUN | 0.515389 | 2.385137 | 1.808252 | 0.002539 | 0.002674 | 0.002606 |
| matches.test | RUN | 0.480419 | 1.173893 | 1.499888 | 0.002040 | 0.001958 | 0.002128 |
| flatten.test | RUN | 0.875274 | 3.557650 | 3.690520 | 0.002542 | 0.002320 | 0.002252 |
| switch.test | RUN | 0.457376 | 1.206423 | 1.406287 | 0.002376 | 0.002110 | 0.002187 |
| toy_spirit.test | RUN | 0.523093 | 1.516383 | 1.795257 | 0.002479 | 0.002381 | 0.002274 |
| toy_spirit2.test | RUN | 0.552552 | 1.606954 | 1.967350 | 0.002175 | 0.002204 | 0.002070 |
| make.test | RUN | 0.453947 | 1.507480 | 1.377028 | 0.002361 | 0.002426 | 0.002264 |
| mem_ptr.test | RUN | 0.580596 | 2.533584 | 1.999681 | 0.002506 | 0.002460 | 0.002729 |
| mpl.test | RUN | 0.504440 | 1.282462 | 1.516507 | 0.002106 | 0.002396 | 0.002218 |
| noinvoke.test | RUN | 0.424719 | 1.046962 | 1.254198 | 0.002241 | 0.002170 | 0.002417 |
| pack_expansion.test | RUN | 0.482526 | 1.548690 | 1.554053 | 0.001788 | 0.002462 | 0.001688 |
| protect.test | RUN | 0.414334 | 0.987882 | 1.141760 | 0.001666 | 0.001579 | 0.001483 |
| bug2407.test | COMPILE | 0.367103 | 0.716925 | 0.932127 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985×† | 1.016×, 0.954× | 0.992× |
| clang | 0.966× | 0.959×, 0.974× | 1.027× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001331s | 0.001332s | 0.001293s | byte equality observed |
| constrained_ops.test | 10 | 0.001307s | 0.001292s | 0.001283s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001283s | 0.001290s | 0.001290s | byte equality observed |
| deduce_domain.test | 10 | 0.001324s | 0.001307s | 0.001261s | byte equality observed |
| deep_copy.test | 10 | 0.001321s | 0.001291s | 0.001275s | byte equality observed |
| display_expr.test | 10 | 0.001315s | 0.001283s | 0.001273s | byte equality observed |
| env_var.test | 10 | 0.001492s | 0.001444s | 0.001437s | byte equality observed |
| examples.test | 10 | 0.001343s | 0.001309s | 0.001272s | byte equality observed |
| external_transforms.test | 10 | 0.001314s | 0.001285s | 0.001303s | byte equality observed |
| flatten.test | 10 | 0.001366s | 0.001306s | 0.001376s | byte equality observed |
| lambda.test | 10 | 0.001336s | 0.001266s | 0.001289s | byte equality observed |
| make.test | 10 | 0.001398s | 0.001380s | 0.001380s | byte equality observed |
| make_expr.test | 10 | 0.001542s | 0.001524s | 0.001470s | byte equality observed |
| matches.test | 10 | 0.001350s | 0.001316s | 0.001275s | byte equality observed |
| mem_ptr.test | 10 | 0.001476s | 0.001457s | 0.001397s | byte equality observed |
| mpl.test | 10 | 0.001322s | 0.001309s | 0.001236s | byte equality observed |
| noinvoke.test | 10 | 0.001335s | 0.001305s | 0.001282s | byte equality observed |
| pack_expansion.test | 10 | 0.001337s | 0.001339s | 0.001290s | byte equality observed |
| protect.test | 10 | 0.001335s | 0.001332s | 0.001294s | byte equality observed |
| switch.test | 10 | 0.001319s | 0.001311s | 0.001256s | byte equality observed |
| toy_spirit.test | 10 | 0.001330s | 0.001279s | 0.001279s | byte equality observed |
| toy_spirit2.test | 10 | 0.001335s | 0.001282s | 0.001301s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
