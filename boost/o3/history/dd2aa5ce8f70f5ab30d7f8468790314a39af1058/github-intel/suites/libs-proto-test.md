# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.481227 | 1.239957 | 1.381799 | 0.002244 | 0.002351 | 0.001934 |
| constrained_ops.test | RUN | 0.548700 | 1.318361 | 1.573813 | 0.002316 | 0.002205 | 0.002062 |
| cpp-next_bug.test | RUN | 0.555530 | 1.434871 | 1.617746 | 0.002365 | 0.002161 | 0.002242 |
| deep_copy.test | RUN | 0.494336 | 1.268346 | 1.428205 | 0.002266 | 0.002165 | 0.002064 |
| display_expr.test | RUN | 0.574668 | 1.535896 | 1.704234 | 0.002222 | 0.002132 | 0.002290 |
| deduce_domain.test | RUN | 0.456099 | 1.081248 | 1.241619 | 0.002283 | 0.002108 | 0.002207 |
| env_var.test | RUN | 0.617918 | 2.703103 | 2.018933 | 0.002667 | 0.002581 | 0.002497 |
| examples.test | RUN | 0.589229 | 1.694293 | 1.927136 | 0.002334 | 0.002312 | 0.002173 |
| external_transforms.test | RUN | 0.597884 | 1.469909 | 1.699898 | 0.002273 | 0.002272 | 0.002050 |
| lambda.test | RUN | 0.555200 | 1.513475 | 1.736958 | 0.002375 | 0.002484 | 0.001852 |
| make_expr.test | RUN | 0.570381 | 2.484575 | 1.815560 | 0.002711 | 0.003008 | 0.002528 |
| matches.test | RUN | 0.517397 | 1.226895 | 1.467520 | 0.002431 | 0.002288 | 0.002097 |
| flatten.test | RUN | 0.963589 | 3.671353 | 3.606759 | 0.002472 | 0.002464 | 0.001991 |
| switch.test | RUN | 0.500425 | 1.219447 | 1.383416 | 0.002482 | 0.002286 | 0.002286 |
| toy_spirit.test | RUN | 0.553794 | 1.582520 | 1.761896 | 0.002232 | 0.002480 | 0.002413 |
| toy_spirit2.test | RUN | 0.592461 | 1.641070 | 1.874385 | 0.002101 | 0.002168 | 0.002130 |
| make.test | RUN | 0.491632 | 1.574709 | 1.386080 | 0.002602 | 0.002401 | 0.002328 |
| mem_ptr.test | RUN | 0.612862 | 2.582044 | 2.002656 | 0.002278 | 0.002675 | 0.002370 |
| mpl.test | RUN | 0.537817 | 1.301876 | 1.538776 | 0.002211 | 0.002423 | 0.002221 |
| noinvoke.test | RUN | 0.473739 | 1.062208 | 1.259098 | 0.002231 | 0.002523 | 0.002147 |
| pack_expansion.test | RUN | 0.497930 | 1.575223 | 1.557062 | 0.001781 | 0.002372 | 0.002220 |
| protect.test | RUN | 0.454164 | 1.038208 | 0.999687 | 0.001725 | 0.001652 | 0.001578 |
| bug2407.test | COMPILE | 0.414138 | 0.728905 | 0.780471 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983×† | 0.957×, 1.009× | 0.964× |
| clang | 0.996× | 0.985×, 1.008× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.001330s | 0.001300s | 0.001286s | byte equality observed |
| constrained_ops.test | 10 | 0.001298s | 0.001336s | 0.001276s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001270s | 0.001266s | 0.001233s | byte equality observed |
| deduce_domain.test | 10 | 0.001258s | 0.001272s | 0.001246s | byte equality observed |
| deep_copy.test | 10 | 0.001282s | 0.001274s | 0.001223s | byte equality observed |
| display_expr.test | 10 | 0.001308s | 0.001278s | 0.001244s | byte equality observed |
| env_var.test | 10 | 0.001422s | 0.001400s | 0.001414s | byte equality observed |
| examples.test | 10 | 0.001316s | 0.001266s | 0.001283s | byte equality observed |
| external_transforms.test | 10 | 0.001283s | 0.001282s | 0.001337s | byte equality observed |
| flatten.test | 10 | 0.001323s | 0.001298s | 0.001309s | byte equality observed |
| lambda.test | 10 | 0.001267s | 0.001247s | 0.001289s | byte equality observed |
| make.test | 10 | 0.001366s | 0.001345s | 0.001361s | byte equality observed |
| make_expr.test | 10 | 0.001496s | 0.001481s | 0.001485s | byte equality observed |
| matches.test | 10 | 0.001282s | 0.001257s | 0.001272s | byte equality observed |
| mem_ptr.test | 10 | 0.001446s | 0.001417s | 0.001414s | byte equality observed |
| mpl.test | 10 | 0.001266s | 0.001249s | 0.001281s | byte equality observed |
| noinvoke.test | 10 | 0.001261s | 0.001260s | 0.001263s | byte equality observed |
| pack_expansion.test | 10 | 0.001326s | 0.001334s | 0.001297s | byte equality observed |
| protect.test | 10 | 0.001298s | 0.001273s | 0.001321s | byte equality observed |
| switch.test | 10 | 0.001271s | 0.001255s | 0.001287s | byte equality observed |
| toy_spirit.test | 10 | 0.001285s | 0.001273s | 0.001307s | byte equality observed |
| toy_spirit2.test | 10 | 0.001297s | 0.001248s | 0.001312s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
