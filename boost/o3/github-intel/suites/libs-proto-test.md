# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.639070 | 1.670959 | 1.821416 | 0.002328 | 0.003062 | 0.002913 |
| constrained_ops.test | RUN | 0.718376 | 1.790305 | 2.089335 | 0.003039 | 0.002891 | 0.002714 |
| cpp-next_bug.test | RUN | 0.736743 | 1.946987 | 2.153241 | 0.002758 | 0.003055 | 0.003062 |
| deep_copy.test | RUN | 0.623479 | 1.680585 | 1.882978 | 0.002881 | 0.002986 | 0.002708 |
| display_expr.test | RUN | 0.747025 | 2.162651 | 2.245588 | 0.002890 | 0.002996 | 0.002886 |
| deduce_domain.test | RUN | 0.588762 | 1.453349 | 1.681103 | 0.002686 | 0.003099 | 0.002780 |
| env_var.test | RUN | 0.794318 | 3.618648 | 2.700413 | 0.003161 | 0.003416 | 0.003300 |
| examples.test | RUN | 0.754679 | 2.359903 | 2.511870 | 0.002941 | 0.002983 | 0.002895 |
| external_transforms.test | RUN | 0.732285 | 2.010767 | 2.272773 | 0.002573 | 0.002972 | 0.002890 |
| lambda.test | RUN | 0.715557 | 2.061009 | 2.261090 | 0.002502 | 0.003090 | 0.002837 |
| make_expr.test | RUN | 0.719183 | 3.414546 | 2.418513 | 0.003182 | 0.003617 | 0.003497 |
| matches.test | RUN | 0.654956 | 1.675014 | 1.965793 | 0.002852 | 0.002902 | 0.003093 |
| flatten.test | RUN | 1.213285 | 4.806242 | 4.820209 | 0.003093 | 0.003033 | 0.002991 |
| switch.test | RUN | 0.629040 | 1.695316 | 1.838589 | 0.003018 | 0.002905 | 0.002767 |
| toy_spirit.test | RUN | 0.729519 | 2.157564 | 2.377379 | 0.002800 | 0.002972 | 0.002812 |
| toy_spirit2.test | RUN | 0.755180 | 2.262981 | 2.507660 | 0.002668 | 0.003053 | 0.002870 |
| make.test | RUN | 0.632008 | 2.185426 | 1.823569 | 0.003175 | 0.003082 | 0.003110 |
| mem_ptr.test | RUN | 0.797679 | 3.491136 | 2.746627 | 0.003392 | 0.003501 | 0.003321 |
| mpl.test | RUN | 0.694151 | 1.737241 | 2.010173 | 0.002825 | 0.003034 | 0.002701 |
| noinvoke.test | RUN | 0.586280 | 1.485305 | 1.678880 | 0.002957 | 0.003042 | 0.002796 |
| pack_expansion.test | RUN | 0.638237 | 2.209568 | 2.240766 | 0.002209 | 0.002224 | 0.002987 |
| protect.test | RUN | 0.547173 | 1.514415 | 1.211685 | 0.002146 | 0.002224 | 0.002067 |
| bug2407.test | COMPILE | 0.497938 | 1.002901 | 1.214801 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.990×, 0.984× | 1.009× |
| clang | 0.984× | 0.975×, 0.994× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001690s | 0.001667s | 0.001677s | byte equality observed |
| constrained_ops.test | 10 | 0.001678s | 0.001697s | 0.001646s | byte equality observed |
| cpp-next_bug.test | 9 | 0.001683s | 0.001619s | 0.001622s | byte equality observed |
| deduce_domain.test | 10 | 0.001661s | 0.001643s | 0.001633s | byte equality observed |
| deep_copy.test | 10 | 0.001681s | 0.001632s | 0.001605s | byte equality observed |
| display_expr.test | 10 | 0.001627s | 0.001642s | 0.001636s | byte equality observed |
| env_var.test | 10 | 0.001913s | 0.001909s | 0.001842s | byte equality observed |
| examples.test | 10 | 0.001689s | 0.001709s | 0.001630s | byte equality observed |
| external_transforms.test | 10 | 0.001693s | 0.001674s | 0.001662s | byte equality observed |
| flatten.test | 10 | 0.001743s | 0.001728s | 0.001680s | byte equality observed |
| lambda.test | 10 | 0.001646s | 0.001651s | 0.001632s | byte equality observed |
| make.test | 10 | 0.001798s | 0.001782s | 0.001790s | byte equality observed |
| make_expr.test | 9 | 0.001977s | 0.002000s | 0.001938s | byte equality observed |
| matches.test | 10 | 0.001671s | 0.001630s | 0.001613s | byte equality observed |
| mem_ptr.test | 10 | 0.001917s | 0.001921s | 0.001804s | byte equality observed |
| mpl.test | 10 | 0.001667s | 0.001662s | 0.001662s | byte equality observed |
| noinvoke.test | 10 | 0.001657s | 0.001635s | 0.001624s | byte equality observed |
| pack_expansion.test | 10 | 0.001705s | 0.001721s | 0.001678s | byte equality observed |
| protect.test | 10 | 0.001706s | 0.001759s | 0.001678s | byte equality observed |
| switch.test | 10 | 0.001656s | 0.001657s | 0.001705s | byte equality observed |
| toy_spirit.test | 10 | 0.001689s | 0.001652s | 0.001645s | byte equality observed |
| toy_spirit2.test | 10 | 0.001682s | 0.001661s | 0.001649s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
