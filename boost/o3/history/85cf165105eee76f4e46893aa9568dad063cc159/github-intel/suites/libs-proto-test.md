# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.416591 | 1.172901 | 1.313144 | 0.001983 | 0.002075 | 0.002066 |
| constrained_ops.test | RUN | 0.479239 | 1.270337 | 1.492118 | 0.001972 | 0.002006 | 0.001796 |
| cpp-next_bug.test | RUN | 0.486654 | 1.350434 | 1.520962 | 0.001825 | 0.002057 | 0.002289 |
| deep_copy.test | RUN | 0.418649 | 1.209283 | 1.385711 | 0.002111 | 0.002165 | 0.001915 |
| display_expr.test | RUN | 0.491777 | 1.485743 | 1.621920 | 0.002053 | 0.002000 | 0.001878 |
| deduce_domain.test | RUN | 0.397607 | 1.037852 | 1.192619 | 0.002060 | 0.002002 | 0.002053 |
| env_var.test | RUN | 0.540710 | 2.631517 | 2.006723 | 0.002093 | 0.002318 | 0.002366 |
| examples.test | RUN | 0.525051 | 1.632690 | 1.825297 | 0.001921 | 0.002009 | 0.002006 |
| external_transforms.test | RUN | 0.498265 | 1.416637 | 1.653250 | 0.002075 | 0.002086 | 0.002064 |
| lambda.test | RUN | 0.488279 | 1.425775 | 1.688898 | 0.001936 | 0.002239 | 0.002135 |
| make_expr.test | RUN | 0.490235 | 2.376841 | 1.781838 | 0.002298 | 0.002616 | 0.002580 |
| matches.test | RUN | 0.437062 | 1.174810 | 1.443226 | 0.001826 | 0.002216 | 0.002164 |
| flatten.test | RUN | 0.813821 | 3.513166 | 3.585093 | 0.001952 | 0.002382 | 0.002036 |
| switch.test | RUN | 0.418158 | 1.188093 | 1.370897 | 0.002167 | 0.002206 | 0.002024 |
| toy_spirit.test | RUN | 0.491967 | 1.499170 | 1.776541 | 0.002036 | 0.002237 | 0.002170 |
| toy_spirit2.test | RUN | 0.511138 | 1.593726 | 1.886642 | 0.001964 | 0.002361 | 0.002152 |
| make.test | RUN | 0.405852 | 1.542990 | 1.372834 | 0.002179 | 0.002300 | 0.002306 |
| mem_ptr.test | RUN | 0.538690 | 2.528448 | 1.980673 | 0.002496 | 0.002462 | 0.002422 |
| mpl.test | RUN | 0.471112 | 1.271311 | 1.488563 | 0.002220 | 0.002003 | 0.002192 |
| noinvoke.test | RUN | 0.404945 | 1.060177 | 1.204509 | 0.001920 | 0.002129 | 0.002196 |
| pack_expansion.test | RUN | 0.491832 | 1.521191 | 1.618407 | 0.001954 | 0.001493 | 0.002084 |
| protect.test | RUN | 0.354615 | 1.023489 | 0.891551 | 0.001516 | 0.001543 | 0.001545 |
| bug2407.test | COMPILE | 0.293309 | 0.745323 | 0.876088 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.000×, 1.000× | 0.998× |
| clang | 0.977× | 0.978×, 0.976× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001288s | 0.001281s | 0.001257s | byte equality observed |
| constrained_ops.test | 10 | 0.001273s | 0.001238s | 0.001235s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001234s | 0.001273s | 0.001232s | byte equality observed |
| deduce_domain.test | 10 | 0.001241s | 0.001247s | 0.001216s | byte equality observed |
| deep_copy.test | 10 | 0.001249s | 0.001258s | 0.001218s | byte equality observed |
| display_expr.test | 10 | 0.001277s | 0.001263s | 0.001243s | byte equality observed |
| env_var.test | 10 | 0.001379s | 0.001379s | 0.001331s | byte equality observed |
| examples.test | 10 | 0.001284s | 0.001265s | 0.001277s | byte equality observed |
| external_transforms.test | 10 | 0.001250s | 0.001252s | 0.001256s | byte equality observed |
| flatten.test | 10 | 0.001292s | 0.001283s | 0.001263s | byte equality observed |
| lambda.test | 10 | 0.001253s | 0.001241s | 0.001220s | byte equality observed |
| make.test | 10 | 0.001310s | 0.001318s | 0.001288s | byte equality observed |
| make_expr.test | 10 | 0.001417s | 0.001426s | 0.001370s | byte equality observed |
| matches.test | 10 | 0.001271s | 0.001264s | 0.001260s | byte equality observed |
| mem_ptr.test | 10 | 0.001383s | 0.001381s | 0.001350s | byte equality observed |
| mpl.test | 10 | 0.001269s | 0.001250s | 0.001217s | byte equality observed |
| noinvoke.test | 10 | 0.001239s | 0.001253s | 0.001246s | byte equality observed |
| pack_expansion.test | 10 | 0.001255s | 0.001262s | 0.001252s | byte equality observed |
| protect.test | 10 | 0.001255s | 0.001273s | 0.001209s | byte equality observed |
| switch.test | 10 | 0.001255s | 0.001260s | 0.001211s | byte equality observed |
| toy_spirit.test | 10 | 0.001258s | 0.001272s | 0.001202s | byte equality observed |
| toy_spirit2.test | 10 | 0.001265s | 0.001249s | 0.001229s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
