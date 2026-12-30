# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.478985 | 1.193280 | 1.364882 | 0.003260 | 0.003246 | 0.003186 |
| constrained_ops.test | RUN | 0.518224 | 1.293953 | 1.525599 | 0.003109 | 0.002813 | 0.003161 |
| cpp-next_bug.test | RUN | 0.543301 | 1.346104 | 1.625196 | 0.003227 | 0.003861 | 0.003227 |
| deep_copy.test | RUN | 0.473019 | 1.193389 | 1.339988 | 0.002692 | 0.003301 | 0.003121 |
| display_expr.test | RUN | 0.539212 | 1.500241 | 1.618458 | 0.002994 | 0.003310 | 0.002755 |
| deduce_domain.test | RUN | 0.439476 | 1.071276 | 1.219118 | 0.002274 | 0.003191 | 0.003314 |
| env_var.test | RUN | 0.592412 | 2.656254 | 1.959922 | 0.003613 | 0.003283 | 0.003853 |
| examples.test | RUN | 0.564648 | 1.711028 | 1.840623 | 0.002895 | 0.002881 | 0.003320 |
| external_transforms.test | RUN | 0.588100 | 1.442836 | 1.618194 | 0.002683 | 0.002931 | 0.003053 |
| lambda.test | RUN | 0.575928 | 1.479110 | 1.660777 | 0.002795 | 0.003347 | 0.003142 |
| make_expr.test | RUN | 0.570897 | 2.375005 | 1.793660 | 0.003829 | 0.004376 | 0.004099 |
| matches.test | RUN | 0.520342 | 1.194267 | 1.457968 | 0.003134 | 0.003265 | 0.002957 |
| flatten.test | RUN | 0.899755 | 3.768123 | 3.620517 | 0.003340 | 0.003698 | 0.003384 |
| switch.test | RUN | 0.478093 | 1.272909 | 1.341676 | 0.003274 | 0.003578 | 0.003001 |
| toy_spirit.test | RUN | 0.541807 | 1.623034 | 1.760532 | 0.003028 | 0.003543 | 0.003371 |
| toy_spirit2.test | RUN | 0.592727 | 1.729481 | 1.827021 | 0.003163 | 0.003391 | 0.003189 |
| make.test | RUN | 0.474717 | 1.621361 | 1.292571 | 0.004571 | 0.003739 | 0.003467 |
| mem_ptr.test | RUN | 0.617147 | 2.631416 | 1.939188 | 0.003323 | 0.003944 | 0.003516 |
| mpl.test | RUN | 0.534916 | 1.262236 | 1.431061 | 0.002872 | 0.003217 | 0.002939 |
| noinvoke.test | RUN | 0.469786 | 1.079882 | 1.192768 | 0.002524 | 0.003226 | 0.003044 |
| pack_expansion.test | RUN | 0.541546 | 1.599541 | 1.480942 | 0.002546 | 0.002661 | 0.002586 |
| protect.test | RUN | 0.336178 | 1.175292 | 1.023889 | 0.002592 | 0.002646 | 0.002518 |
| bug2407.test | COMPILE | 0.384908 | 0.804561 | 0.883696 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.980× | 0.981×, 0.979× | 1.049× |
| clang | 0.973×† | 0.995×, 0.950× | 1.102× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001700s | 0.001724s | 0.001586s | byte equality observed |
| constrained_ops.test | 10 | 0.001687s | 0.001717s | 0.001616s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001659s | 0.001686s | 0.001595s | byte equality observed |
| deduce_domain.test | 10 | 0.001705s | 0.001707s | 0.001556s | byte equality observed |
| deep_copy.test | 10 | 0.001705s | 0.001650s | 0.001583s | byte equality observed |
| display_expr.test | 10 | 0.001688s | 0.001656s | 0.001585s | byte equality observed |
| env_var.test | 9 | 0.001986s | 0.002051s | 0.001913s | byte equality observed |
| examples.test | 10 | 0.001632s | 0.001736s | 0.001598s | byte equality observed |
| external_transforms.test | 10 | 0.001667s | 0.001747s | 0.001655s | byte equality observed |
| flatten.test | 10 | 0.001719s | 0.001785s | 0.001653s | byte equality observed |
| lambda.test | 10 | 0.001664s | 0.001676s | 0.001580s | byte equality observed |
| make.test | 10 | 0.001872s | 0.001875s | 0.001818s | byte equality observed |
| make_expr.test | 8 | 0.002136s | 0.002104s | 0.002014s | byte equality observed |
| matches.test | 10 | 0.001692s | 0.001663s | 0.001583s | byte equality observed |
| mem_ptr.test | 9 | 0.002026s | 0.001994s | 0.001893s | byte equality observed |
| mpl.test | 10 | 0.001663s | 0.001650s | 0.001590s | byte equality observed |
| noinvoke.test | 10 | 0.001640s | 0.001654s | 0.001631s | byte equality observed |
| pack_expansion.test | 10 | 0.001705s | 0.001739s | 0.001644s | byte equality observed |
| protect.test | 10 | 0.001680s | 0.001734s | 0.001626s | byte equality observed |
| switch.test | 10 | 0.001656s | 0.001661s | 0.001567s | byte equality observed |
| toy_spirit.test | 10 | 0.001624s | 0.001682s | 0.001567s | byte equality observed |
| toy_spirit2.test | 10 | 0.001663s | 0.001711s | 0.001583s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
