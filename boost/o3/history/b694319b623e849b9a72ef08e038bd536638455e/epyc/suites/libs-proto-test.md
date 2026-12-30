# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.546901 | 1.371732 | 1.687904 | 0.002879 | 0.003202 | 0.002936 |
| constrained_ops.test | RUN | 0.613172 | 1.487455 | 1.872539 | 0.003157 | 0.003195 | 0.003195 |
| cpp-next_bug.test | RUN | 0.627087 | 1.586395 | 1.937454 | 0.002612 | 0.003155 | 0.003063 |
| deep_copy.test | RUN | 0.543916 | 1.383655 | 1.682365 | 0.002513 | 0.002954 | 0.002850 |
| display_expr.test | RUN | 0.634526 | 1.687432 | 1.950642 | 0.003069 | 0.003063 | 0.003066 |
| deduce_domain.test | RUN | 0.526344 | 1.213684 | 1.518736 | 0.003080 | 0.002849 | 0.002782 |
| env_var.test | RUN | 0.695030 | 2.891162 | 2.437236 | 0.003610 | 0.003668 | 0.003844 |
| examples.test | RUN | 0.669084 | 1.873090 | 2.246877 | 0.002968 | 0.002946 | 0.002947 |
| external_transforms.test | RUN | 0.633012 | 1.596660 | 2.014216 | 0.003161 | 0.003094 | 0.003272 |
| lambda.test | RUN | 0.630769 | 1.629911 | 2.036014 | 0.002882 | 0.003080 | 0.002962 |
| make_expr.test | RUN | 0.624493 | 2.661274 | 2.179938 | 0.003975 | 0.004366 | 0.004314 |
| matches.test | RUN | 0.567320 | 1.362831 | 1.771572 | 0.002910 | 0.002690 | 0.003000 |
| flatten.test | RUN | 1.045765 | 3.902529 | 4.260374 | 0.003210 | 0.003469 | 0.003341 |
| switch.test | RUN | 0.566278 | 1.339593 | 1.706736 | 0.002858 | 0.003100 | 0.002873 |
| toy_spirit.test | RUN | 0.614372 | 1.722123 | 2.121225 | 0.003252 | 0.003250 | 0.003258 |
| toy_spirit2.test | RUN | 0.690009 | 1.814354 | 2.281286 | 0.003125 | 0.003239 | 0.003091 |
| make.test | RUN | 0.536333 | 1.707967 | 1.683857 | 0.003802 | 0.003702 | 0.003593 |
| mem_ptr.test | RUN | 0.668742 | 2.794283 | 2.413853 | 0.003712 | 0.004040 | 0.003477 |
| mpl.test | RUN | 0.635677 | 1.423978 | 1.795995 | 0.003009 | 0.003146 | 0.002694 |
| noinvoke.test | RUN | 0.544257 | 1.197916 | 1.532401 | 0.002774 | 0.003062 | 0.003016 |
| pack_expansion.test | RUN | 0.636218 | 1.814044 | 1.828394 | 0.002575 | 0.003973 | 0.003159 |
| protect.test | RUN | 0.493839 | 1.226008 | 1.107415 | 0.002424 | 0.002419 | 0.002355 |
| bug2407.test | COMPILE | 0.329583 | 0.910457 | 1.002841 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.983×, 0.996× | 1.008× |
| clang | 0.994× | 0.998×, 0.989× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001701s | 0.001696s | 0.001672s | byte equality observed |
| constrained_ops.test | 10 | 0.001706s | 0.001755s | 0.001717s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001667s | 0.001683s | 0.001645s | byte equality observed |
| deduce_domain.test | 10 | 0.001706s | 0.001649s | 0.001740s | byte equality observed |
| deep_copy.test | 10 | 0.001688s | 0.001680s | 0.001667s | byte equality observed |
| display_expr.test | 10 | 0.001689s | 0.001663s | 0.001689s | byte equality observed |
| env_var.test | 9 | 0.002052s | 0.002044s | 0.002039s | byte equality observed |
| examples.test | 10 | 0.001719s | 0.001671s | 0.001714s | byte equality observed |
| external_transforms.test | 9 | 0.001717s | 0.001705s | 0.001721s | byte equality observed |
| flatten.test | 10 | 0.001790s | 0.001754s | 0.001749s | byte equality observed |
| lambda.test | 10 | 0.001701s | 0.001723s | 0.001699s | byte equality observed |
| make.test | 9 | 0.001932s | 0.001969s | 0.001861s | byte equality observed |
| make_expr.test | 9 | 0.002199s | 0.002166s | 0.002158s | byte equality observed |
| matches.test | 9 | 0.001704s | 0.001694s | 0.001660s | byte equality observed |
| mem_ptr.test | 9 | 0.002039s | 0.002052s | 0.002017s | byte equality observed |
| mpl.test | 10 | 0.001703s | 0.001680s | 0.001660s | byte equality observed |
| noinvoke.test | 10 | 0.001672s | 0.001675s | 0.001690s | byte equality observed |
| pack_expansion.test | 10 | 0.001752s | 0.001735s | 0.001751s | byte equality observed |
| protect.test | 7 | 0.001751s | 0.001752s | 0.001780s | byte equality observed |
| switch.test | 10 | 0.001666s | 0.001667s | 0.001665s | byte equality observed |
| toy_spirit.test | 10 | 0.001678s | 0.001670s | 0.001703s | byte equality observed |
| toy_spirit2.test | 10 | 0.001701s | 0.001699s | 0.001707s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
