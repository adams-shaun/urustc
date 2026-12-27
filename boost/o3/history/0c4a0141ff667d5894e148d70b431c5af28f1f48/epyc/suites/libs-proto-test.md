# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.776956 | 1.893909 | 2.587527 | 0.003819 | 0.003626 | 0.003548 |
| constrained_ops.test | RUN | 0.841144 | 1.987841 | 2.864809 | 0.003696 | 0.003680 | 0.003730 |
| cpp-next_bug.test | RUN | 0.868460 | 2.149414 | 2.938169 | 0.003402 | 0.003552 | 0.003956 |
| deep_copy.test | RUN | 0.740826 | 1.943791 | 2.569893 | 0.003743 | 0.003642 | 0.003856 |
| display_expr.test | RUN | 0.882930 | 2.331535 | 2.904578 | 0.003597 | 0.003489 | 0.003552 |
| deduce_domain.test | RUN | 0.714228 | 1.672515 | 2.299778 | 0.003330 | 0.003264 | 0.003761 |
| env_var.test | RUN | 0.956260 | 3.925449 | 3.675467 | 0.004646 | 0.004485 | 0.004890 |
| examples.test | RUN | 0.909020 | 2.612306 | 3.441638 | 0.003696 | 0.003767 | 0.003796 |
| external_transforms.test | RUN | 0.884990 | 2.306381 | 3.089847 | 0.004174 | 0.003062 | 0.003845 |
| lambda.test | RUN | 0.863784 | 2.275861 | 3.124297 | 0.003395 | 0.003442 | 0.003942 |
| make_expr.test | RUN | 0.877643 | 3.647913 | 3.193490 | 0.005031 | 0.004854 | 0.005398 |
| matches.test | RUN | 0.784248 | 1.887028 | 2.686675 | 0.003581 | 0.003965 | 0.003859 |
| flatten.test | RUN | 1.405610 | 5.227892 | 6.405285 | 0.004169 | 0.004150 | 0.003546 |
| switch.test | RUN | 0.768094 | 1.916054 | 2.500630 | 0.003966 | 0.003568 | 0.003857 |
| toy_spirit.test | RUN | 0.864912 | 2.413191 | 3.265545 | 0.003459 | 0.004085 | 0.003876 |
| toy_spirit2.test | RUN | 0.914730 | 2.453745 | 3.469421 | 0.003569 | 0.003874 | 0.003834 |
| make.test | RUN | 0.758580 | 2.431686 | 2.566613 | 0.004179 | 0.004595 | 0.004418 |
| mem_ptr.test | RUN | 0.976198 | 3.967247 | 3.668448 | 0.004698 | 0.004465 | 0.003968 |
| mpl.test | RUN | 0.866248 | 2.016541 | 2.738903 | 0.003394 | 0.003959 | 0.003372 |
| noinvoke.test | RUN | 0.728176 | 1.721851 | 2.331237 | 0.003575 | 0.003602 | 0.003680 |
| pack_expansion.test | RUN | 0.900861 | 2.507187 | 2.831417 | 0.003750 | 0.002815 | 0.003038 |
| protect.test | RUN | 0.468199 | 1.791874 | 1.709154 | 0.002656 | 0.002749 | 0.002796 |
| bug2407.test | COMPILE | 0.634654 | 1.193248 | 1.485906 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.999×, 0.973× | 1.003× |
| clang | 0.987× | 0.987×, 0.986× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002118s | 0.002055s | 0.002071s | byte equality observed |
| constrained_ops.test | 9 | 0.002062s | 0.002061s | 0.002045s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002096s | 0.002051s | 0.001995s | byte equality observed |
| deduce_domain.test | 9 | 0.002034s | 0.002072s | 0.002023s | byte equality observed |
| deep_copy.test | 9 | 0.002100s | 0.002083s | 0.002062s | byte equality observed |
| display_expr.test | 9 | 0.002058s | 0.002042s | 0.002027s | byte equality observed |
| env_var.test | 7 | 0.002448s | 0.002455s | 0.002440s | byte equality observed |
| examples.test | 8 | 0.002100s | 0.002020s | 0.002065s | byte equality observed |
| external_transforms.test | 5 | 0.002102s | 0.002101s | 0.002072s | byte equality observed |
| flatten.test | 5 | 0.002252s | 0.002119s | 0.002187s | byte equality observed |
| lambda.test | 9 | 0.002072s | 0.002099s | 0.002003s | byte equality observed |
| make.test | 8 | 0.002262s | 0.002256s | 0.002229s | byte equality observed |
| make_expr.test | 7 | 0.002640s | 0.002605s | 0.002525s | byte equality observed |
| matches.test | 9 | 0.002034s | 0.002048s | 0.001967s | byte equality observed |
| mem_ptr.test | 8 | 0.002467s | 0.002463s | 0.002448s | byte equality observed |
| mpl.test | 9 | 0.002072s | 0.002031s | 0.002081s | byte equality observed |
| noinvoke.test | 9 | 0.002053s | 0.002088s | 0.001991s | byte equality observed |
| pack_expansion.test | 9 | 0.002141s | 0.002087s | 0.002140s | byte equality observed |
| protect.test | 7 | 0.002200s | 0.002125s | 0.002062s | byte equality observed |
| switch.test | 9 | 0.002044s | 0.002047s | 0.002151s | byte equality observed |
| toy_spirit.test | 9 | 0.002140s | 0.002047s | 0.002065s | byte equality observed |
| toy_spirit2.test | 9 | 0.002039s | 0.002062s | 0.002127s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
