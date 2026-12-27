# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.465781 | 1.055226 | 1.167645 | 0.002942 | 0.002924 | 0.002604 |
| constrained_ops.test | RUN | 0.517894 | 1.097788 | 1.252677 | 0.002870 | 0.002768 | 0.002494 |
| cpp-next_bug.test | RUN | 0.526923 | 1.176181 | 1.287818 | 0.002670 | 0.005435 | 0.002602 |
| deep_copy.test | RUN | 0.462236 | 1.038991 | 1.173159 | 0.002765 | 0.003027 | 0.002492 |
| display_expr.test | RUN | 0.543460 | 1.281404 | 1.399133 | 0.003228 | 0.002636 | 0.002713 |
| deduce_domain.test | RUN | 0.436755 | 0.928470 | 1.018868 | 0.002942 | 0.002638 | 0.002416 |
| env_var.test | RUN | 0.570784 | 2.297247 | 1.657874 | 0.003650 | 0.003109 | 0.003481 |
| examples.test | RUN | 0.582911 | 1.475685 | 1.546055 | 0.003178 | 0.002833 | 0.002729 |
| external_transforms.test | RUN | 0.536854 | 1.259897 | 1.400459 | 0.002980 | 0.002422 | 0.002351 |
| lambda.test | RUN | 0.547154 | 1.268396 | 1.393390 | 0.003013 | 0.002648 | 0.002436 |
| make_expr.test | RUN | 0.555439 | 2.050664 | 1.475978 | 0.003866 | 0.003693 | 0.003652 |
| matches.test | RUN | 0.496434 | 1.033250 | 1.222873 | 0.002717 | 0.002887 | 0.002670 |
| flatten.test | RUN | 0.871321 | 3.011377 | 3.016120 | 0.002828 | 0.002930 | 0.003020 |
| switch.test | RUN | 0.493028 | 1.037482 | 1.137465 | 0.002974 | 0.002820 | 0.002448 |
| toy_spirit.test | RUN | 0.546587 | 1.351581 | 1.513201 | 0.003139 | 0.002759 | 0.002470 |
| toy_spirit2.test | RUN | 0.586993 | 1.383154 | 1.547491 | 0.002751 | 0.002769 | 0.002771 |
| make.test | RUN | 0.446883 | 1.305992 | 1.136284 | 0.003562 | 0.003178 | 0.003113 |
| mem_ptr.test | RUN | 0.564035 | 2.127825 | 1.694622 | 0.003427 | 0.003361 | 0.003265 |
| mpl.test | RUN | 0.504908 | 1.077966 | 1.253201 | 0.002488 | 0.002812 | 0.002451 |
| noinvoke.test | RUN | 0.436496 | 0.917904 | 1.040517 | 0.002913 | 0.002816 | 0.002805 |
| pack_expansion.test | RUN | 0.527038 | 1.343514 | 1.362351 | 0.002708 | 0.002392 | 0.002824 |
| protect.test | RUN | 0.316520 | 1.008421 | 0.882000 | 0.002476 | 0.002140 | 0.002220 |
| bug2407.test | COMPILE | 0.389364 | 0.600977 | 0.633637 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.012×, 0.999× | 1.015× |
| clang | 0.981× | 0.990×, 0.972× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001470s | 0.001446s | 0.001454s | byte equality observed |
| constrained_ops.test | 10 | 0.001476s | 0.001456s | 0.001474s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001441s | 0.001466s | 0.001414s | byte equality observed |
| deduce_domain.test | 10 | 0.001444s | 0.001434s | 0.001465s | byte equality observed |
| deep_copy.test | 10 | 0.001458s | 0.001420s | 0.001419s | byte equality observed |
| display_expr.test | 10 | 0.001467s | 0.001453s | 0.001414s | byte equality observed |
| env_var.test | 10 | 0.001733s | 0.001732s | 0.001720s | byte equality observed |
| examples.test | 10 | 0.001471s | 0.001472s | 0.001459s | byte equality observed |
| external_transforms.test | 10 | 0.001460s | 0.001493s | 0.001440s | byte equality observed |
| flatten.test | 10 | 0.001532s | 0.001581s | 0.001506s | byte equality observed |
| lambda.test | 10 | 0.001444s | 0.001465s | 0.001449s | byte equality observed |
| make.test | 10 | 0.001635s | 0.001655s | 0.001556s | byte equality observed |
| make_expr.test | 10 | 0.001856s | 0.001871s | 0.001847s | byte equality observed |
| matches.test | 10 | 0.001463s | 0.001477s | 0.001406s | byte equality observed |
| mem_ptr.test | 10 | 0.001750s | 0.001762s | 0.001696s | byte equality observed |
| mpl.test | 10 | 0.001463s | 0.001461s | 0.001446s | byte equality observed |
| noinvoke.test | 10 | 0.001479s | 0.001440s | 0.001454s | byte equality observed |
| pack_expansion.test | 10 | 0.001533s | 0.001490s | 0.001495s | byte equality observed |
| protect.test | 10 | 0.001513s | 0.001502s | 0.001470s | byte equality observed |
| switch.test | 10 | 0.001453s | 0.001452s | 0.001435s | byte equality observed |
| toy_spirit.test | 10 | 0.001448s | 0.001451s | 0.001438s | byte equality observed |
| toy_spirit2.test | 10 | 0.001460s | 0.001449s | 0.001455s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
