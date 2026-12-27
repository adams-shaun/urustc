# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.476393 | 1.403829 | 1.575024 | — | — | — |
| largest_int.test | COMPILE | 0.179599 | 0.397087 | 0.544114 | — | — | — |
| msvc_is_class.test | COMPILE | 0.021108 | 0.049404 | 0.056065 | — | — | — |
| template_arity.test | COMPILE | 0.169113 | 0.381540 | 0.542973 | — | — | — |
| is_seq.test | COMPILE | 0.006528 | 0.018327 | 0.031810 | — | — | — |
| token_equal.test | COMPILE | 0.005552 | 0.018272 | 0.032325 | — | — | — |
| advance.test | COMPILE | 0.191491 | 0.442423 | 0.642936 | — | — | — |
| always.test | COMPILE | 0.199627 | 0.459023 | 0.642527 | — | — | — |
| apply.test | COMPILE | 0.211475 | 0.448410 | 0.690413 | — | — | — |
| apply_wrap.test | COMPILE | 0.182285 | 0.397852 | 0.565120 | — | — | — |
| arithmetic.test | COMPILE | 0.196724 | 0.462256 | 0.652715 | — | — | — |
| as_sequence.test | COMPILE | 0.209901 | 0.495260 | 0.735511 | — | — | — |
| assert.test | COMPILE | 0.048281 | 0.097328 | 0.115644 | — | — | — |
| at.test | COMPILE | 0.208125 | 0.479640 | 0.673807 | — | — | — |
| back.test | COMPILE | 0.197159 | 0.459193 | 0.660825 | — | — | — |
| bind.test | COMPILE | 0.196498 | 0.453547 | 0.630776 | — | — | — |
| bitwise.test | COMPILE | 0.194272 | 0.455386 | 0.665884 | — | — | — |
| bool.test | RUN | 0.175648 | 0.391298 | 0.587767 | 0.001716 | 0.001672 | 0.001501 |
| comparison.test | COMPILE | 0.192427 | 0.446072 | 0.634703 | — | — | — |
| contains.test | COMPILE | 0.229351 | 0.557305 | 0.760777 | — | — | — |
| copy.test | COMPILE | 0.271744 | 0.668496 | 0.935229 | — | — | — |
| copy_if.test | COMPILE | 0.246618 | 0.562612 | 0.846986 | — | — | — |
| count.test | COMPILE | 0.239100 | 0.533455 | 0.793545 | — | — | — |
| count_if.test | COMPILE | 0.245510 | 0.570369 | 0.824916 | — | — | — |
| deque.test | COMPILE | 0.231508 | 0.551913 | 0.777839 | — | — | — |
| distance.test | COMPILE | 0.217307 | 0.493942 | 0.723013 | — | — | — |
| empty.test | COMPILE | 0.190208 | 0.442494 | 0.632237 | — | — | — |
| equal.test | COMPILE | 0.218873 | 0.522229 | 0.737923 | — | — | — |
| erase.test | COMPILE | 0.251883 | 0.611798 | 0.841741 | — | — | — |
| erase_range.test | COMPILE | 0.245823 | 0.568578 | 0.827719 | — | — | — |
| eval_if.test | COMPILE | 0.179396 | 0.428257 | 0.587930 | — | — | — |
| filter_view.test | COMPILE | 0.242841 | 0.585364 | 0.786268 | — | — | — |
| find.test | COMPILE | 0.240613 | 0.543235 | 0.790578 | — | — | — |
| find_if.test | COMPILE | 0.246194 | 0.582759 | 0.784987 | — | — | — |
| fold.test | COMPILE | 0.252410 | 0.580950 | 0.858538 | — | — | — |
| for_each.test | RUN | 0.371138 | 0.864869 | 1.300397 | 0.001941 | 0.002056 | 0.001874 |
| front.test | COMPILE | 0.204361 | 0.428319 | 0.681811 | — | — | — |
| get_tag_def.test | COMPILE | 0.188802 | 0.367794 | 0.583441 | — | — | — |
| has_xxx.test | COMPILE | 0.198859 | 0.452465 | 0.638322 | — | — | — |
| identity.test | COMPILE | 0.204708 | 0.457744 | 0.632928 | — | — | — |
| if.test | COMPILE | 0.181413 | 0.400601 | 0.592003 | — | — | — |
| index_of.test | COMPILE | 0.225910 | 0.525234 | 0.727131 | — | — | — |
| inherit.test | COMPILE | 0.184252 | 0.416813 | 0.595471 | — | — | — |
| insert.test | COMPILE | 0.264759 | 0.601582 | 0.894251 | — | — | — |
| insert_range.test | COMPILE | 0.357724 | 0.823413 | 1.302933 | — | — | — |
| int.test | RUN | 0.186088 | 0.439212 | 0.645147 | 0.001820 | 0.001712 | 0.001810 |
| char.test | RUN | 0.196028 | 0.438423 | 0.650749 | 0.001871 | 0.001854 | 0.001816 |
| char_unsigned.test | RUN | 0.193834 | 0.448198 | 0.669389 | 0.001709 | 0.002152 | 0.001951 |
| integral_c.test | RUN | 0.210018 | 0.587595 | 0.751031 | 0.001852 | 0.002062 | 0.002326 |
| integral_c_unsigned.test | RUN | 0.203446 | 0.584169 | 0.791804 | 0.001751 | 0.001940 | 0.002030 |
| is_placeholder.test | COMPILE | 0.180925 | 0.391761 | 0.610058 | — | — | — |
| is_sequence.test | COMPILE | 0.220040 | 0.492992 | 0.663186 | — | — | — |
| iterator_tags.test | COMPILE | 0.187196 | 0.423161 | 0.564371 | — | — | — |
| joint_view.test | COMPILE | 0.242554 | 0.560741 | 0.797736 | — | — | — |
| lambda.test | COMPILE | 0.229375 | 0.536343 | 0.747592 | — | — | — |
| lambda_args.test | COMPILE | 0.216024 | 0.490046 | 0.757266 | — | — | — |
| list.test | COMPILE | 0.221539 | 0.539492 | 0.729885 | — | — | — |
| list_c.test | COMPILE | 0.218652 | 0.517436 | 0.747763 | — | — | — |
| logical.test | COMPILE | 0.176807 | 0.420517 | 0.580508 | — | — | — |
| lower_bound.test | COMPILE | 0.229611 | 0.522280 | 0.753903 | — | — | — |
| map.test | COMPILE | 0.267534 | 0.666413 | 0.933073 | — | — | — |
| max_element.test | COMPILE | 0.215378 | 0.501946 | 0.724151 | — | — | — |
| min_max.test | COMPILE | 0.189342 | 0.433617 | 0.617568 | — | — | — |
| multiset.test | COMPILE | 0.233200 | 0.558864 | 0.767052 | — | — | — |
| next.test | COMPILE | 0.184967 | 0.420372 | 0.601774 | — | — | — |
| no_has_xxx.test | COMPILE | 0.197237 | 0.422112 | 0.657078 | — | — | — |
| numeric_ops.test | COMPILE | 0.212167 | 0.502844 | 0.702213 | — | — | — |
| pair_view.test | COMPILE | 0.239846 | 0.544687 | 0.803909 | — | — | — |
| partition.test | COMPILE | 0.261842 | 0.614806 | 0.884494 | — | — | — |
| pop_front.test | COMPILE | 0.212270 | 0.486252 | 0.728604 | — | — | — |
| push_back.test | COMPILE | 0.182187 | 0.429707 | 0.624395 | — | — | — |
| push_front.test | COMPILE | 0.215827 | 0.496528 | 0.725125 | — | — | — |
| quote.test | COMPILE | 0.180263 | 0.399814 | 0.612492 | — | — | — |
| range_c.test | COMPILE | 0.224501 | 0.535702 | 0.752572 | — | — | — |
| remove.test | COMPILE | 0.236394 | 0.553963 | 0.791075 | — | — | — |
| remove_if.test | COMPILE | 0.245275 | 0.580862 | 0.825806 | — | — | — |
| replace.test | COMPILE | 0.257283 | 0.604586 | 0.877074 | — | — | — |
| replace_if.test | COMPILE | 0.267020 | 0.641088 | 0.869121 | — | — | — |
| reverse.test | COMPILE | 0.254236 | 0.594085 | 0.825071 | — | — | — |
| same_as.test | COMPILE | 0.194728 | 0.448232 | 0.638737 | — | — | — |
| set.test | COMPILE | 0.336260 | 0.832140 | 1.257485 | — | — | — |
| set_c.test | COMPILE | 0.246700 | 0.585119 | 0.840121 | — | — | — |
| single_view.test | COMPILE | 0.229176 | 0.514380 | 0.731625 | — | — | — |
| size.test | COMPILE | 0.216498 | 0.500434 | 0.700856 | — | — | — |
| size_t.test | RUN | 0.191934 | 0.443566 | 0.662534 | 0.002034 | 0.002101 | 0.002056 |
| sizeof.test | COMPILE | 0.177835 | 0.385948 | 0.573369 | — | — | — |
| sort.test | COMPILE | 0.279478 | 0.658552 | 0.944278 | — | — | — |
| stable_partition.test | COMPILE | 0.265046 | 0.622540 | 0.856096 | — | — | — |
| transform.test | COMPILE | 0.283332 | 0.662615 | 0.941224 | — | — | — |
| transform_view.test | COMPILE | 0.234709 | 0.526070 | 0.757988 | — | — | — |
| unique.test | COMPILE | 0.243570 | 0.573918 | 0.787993 | — | — | — |
| unpack_args.test | COMPILE | 0.233154 | 0.528052 | 0.712152 | — | — | — |
| upper_bound.test | COMPILE | 0.229157 | 0.526233 | 0.750891 | — | — | — |
| vector.test | COMPILE | 0.258592 | 0.609950 | 0.880877 | — | — | — |
| vector_c.test | COMPILE | 0.231907 | 0.542917 | 0.787888 | — | — | — |
| zip_view.test | COMPILE | 0.322805 | 0.797305 | 1.015325 | — | — | — |
| string.test | RUN | 0.448319 | 1.366518 | 1.458841 | 0.001487 | 0.001415 | 0.001456 |
| issue_69.test | RUN | 0.024000 | 0.058238 | 0.068209 | 0.000803 | 0.000818 | 0.001962 |
| issue_84.test | RUN | 0.052133 | 0.119397 | 0.134149 | 0.000611 | 0.000642 | 0.001458 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.987×, 1.006× | 0.998× |
| clang | 1.090× | 1.108×, 1.073× | 0.967× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001239s | 0.001194s | 0.001222s | byte equality observed |
| char.test | 10 | 0.001287s | 0.001276s | 0.001240s | byte equality observed |
| char_unsigned.test | 10 | 0.001239s | 0.001257s | 0.001189s | byte equality observed |
| for_each.test | 10 | 0.001262s | 0.001269s | 0.001207s | byte equality observed |
| int.test | 10 | 0.001241s | 0.001292s | 0.001239s | byte equality observed |
| integral_c.test | 10 | 0.001229s | 0.001193s | 0.001253s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001224s | 0.001226s | 0.001201s | byte equality observed |
| issue_69.test | 10 | 0.000581s | 0.000588s | 0.001216s | byte equality observed |
| issue_84.test | 10 | 0.000569s | 0.000575s | 0.001198s | byte equality observed |
| size_t.test | 10 | 0.001240s | 0.001247s | 0.001179s | byte equality observed |
| string.test | 10 | 0.001207s | 0.001224s | 0.001249s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
