# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.441860 | 1.276464 | 1.274277 | — | — | — |
| largest_int.test | COMPILE | 0.149843 | 0.352149 | 0.432404 | — | — | — |
| msvc_is_class.test | COMPILE | 0.018046 | 0.043748 | 0.045769 | — | — | — |
| template_arity.test | COMPILE | 0.148893 | 0.352500 | 0.433824 | — | — | — |
| is_seq.test | COMPILE | 0.005284 | 0.013967 | 0.026145 | — | — | — |
| token_equal.test | COMPILE | 0.005266 | 0.014217 | 0.026050 | — | — | — |
| advance.test | COMPILE | 0.166205 | 0.387954 | 0.470572 | — | — | — |
| always.test | COMPILE | 0.167528 | 0.399273 | 0.496680 | — | — | — |
| apply.test | COMPILE | 0.179086 | 0.431199 | 0.522175 | — | — | — |
| apply_wrap.test | COMPILE | 0.156215 | 0.357224 | 0.449836 | — | — | — |
| arithmetic.test | COMPILE | 0.169543 | 0.400357 | 0.498742 | — | — | — |
| as_sequence.test | COMPILE | 0.181350 | 0.439310 | 0.530718 | — | — | — |
| assert.test | COMPILE | 0.040602 | 0.086701 | 0.089779 | — | — | — |
| at.test | COMPILE | 0.177844 | 0.438941 | 0.529262 | — | — | — |
| back.test | COMPILE | 0.168295 | 0.416544 | 0.507537 | — | — | — |
| bind.test | COMPILE | 0.164712 | 0.394236 | 0.481582 | — | — | — |
| bitwise.test | COMPILE | 0.165265 | 0.407833 | 0.500421 | — | — | — |
| bool.test | RUN | 0.153134 | 0.349675 | 0.454452 | 0.001464 | 0.001519 | 0.001360 |
| comparison.test | COMPILE | 0.166187 | 0.403036 | 0.499382 | — | — | — |
| contains.test | COMPILE | 0.197310 | 0.487928 | 0.584815 | — | — | — |
| copy.test | COMPILE | 0.236467 | 0.590599 | 0.720630 | — | — | — |
| copy_if.test | COMPILE | 0.209608 | 0.522536 | 0.641162 | — | — | — |
| count.test | COMPILE | 0.200978 | 0.481630 | 0.610419 | — | — | — |
| count_if.test | COMPILE | 0.209997 | 0.512809 | 0.622598 | — | — | — |
| deque.test | COMPILE | 0.200243 | 0.501570 | 0.598881 | — | — | — |
| distance.test | COMPILE | 0.187240 | 0.443213 | 0.556047 | — | — | — |
| empty.test | COMPILE | 0.163351 | 0.398906 | 0.492629 | — | — | — |
| equal.test | COMPILE | 0.188943 | 0.461833 | 0.561672 | — | — | — |
| erase.test | COMPILE | 0.216679 | 0.550314 | 0.657578 | — | — | — |
| erase_range.test | COMPILE | 0.206331 | 0.523827 | 0.627586 | — | — | — |
| eval_if.test | COMPILE | 0.153941 | 0.370635 | 0.454868 | — | — | — |
| filter_view.test | COMPILE | 0.206086 | 0.512271 | 0.614696 | — | — | — |
| find.test | COMPILE | 0.201960 | 0.495647 | 0.602361 | — | — | — |
| find_if.test | COMPILE | 0.207451 | 0.504485 | 0.613491 | — | — | — |
| fold.test | COMPILE | 0.213962 | 0.532475 | 0.657976 | — | — | — |
| for_each.test | RUN | 0.315745 | 0.764246 | 0.992257 | 0.001453 | 0.001478 | 0.001503 |
| front.test | COMPILE | 0.170919 | 0.418993 | 0.502954 | — | — | — |
| get_tag_def.test | COMPILE | 0.152197 | 0.355612 | 0.440705 | — | — | — |
| has_xxx.test | COMPILE | 0.166225 | 0.388331 | 0.495597 | — | — | — |
| identity.test | COMPILE | 0.171925 | 0.404794 | 0.488905 | — | — | — |
| if.test | COMPILE | 0.151995 | 0.357119 | 0.444682 | — | — | — |
| index_of.test | COMPILE | 0.190146 | 0.470879 | 0.571677 | — | — | — |
| inherit.test | COMPILE | 0.158189 | 0.371992 | 0.454201 | — | — | — |
| insert.test | COMPILE | 0.223544 | 0.563766 | 0.682576 | — | — | — |
| insert_range.test | COMPILE | 0.300954 | 0.756483 | 0.963674 | — | — | — |
| int.test | RUN | 0.157247 | 0.409405 | 0.487912 | 0.001682 | 0.001491 | 0.001313 |
| char.test | RUN | 0.159187 | 0.412316 | 0.488071 | 0.001612 | 0.001487 | 0.001330 |
| char_unsigned.test | RUN | 0.159492 | 0.402709 | 0.487951 | 0.001535 | 0.001519 | 0.001439 |
| integral_c.test | RUN | 0.175736 | 0.525138 | 0.601600 | 0.001558 | 0.001510 | 0.001487 |
| integral_c_unsigned.test | RUN | 0.182471 | 0.527656 | 0.598063 | 0.001697 | 0.001329 | 0.001317 |
| is_placeholder.test | COMPILE | 0.153358 | 0.358050 | 0.448434 | — | — | — |
| is_sequence.test | COMPILE | 0.181189 | 0.445509 | 0.534683 | — | — | — |
| iterator_tags.test | COMPILE | 0.159522 | 0.380567 | 0.448624 | — | — | — |
| joint_view.test | COMPILE | 0.206474 | 0.504987 | 0.615786 | — | — | — |
| lambda.test | COMPILE | 0.190894 | 0.464787 | 0.567072 | — | — | — |
| lambda_args.test | COMPILE | 0.183175 | 0.439628 | 0.571846 | — | — | — |
| list.test | COMPILE | 0.188162 | 0.468310 | 0.560569 | — | — | — |
| list_c.test | COMPILE | 0.190459 | 0.455320 | 0.574830 | — | — | — |
| logical.test | COMPILE | 0.153993 | 0.362603 | 0.450794 | — | — | — |
| lower_bound.test | COMPILE | 0.196525 | 0.476135 | 0.578122 | — | — | — |
| map.test | COMPILE | 0.231117 | 0.584350 | 0.716884 | — | — | — |
| max_element.test | COMPILE | 0.186843 | 0.454522 | 0.547849 | — | — | — |
| min_max.test | COMPILE | 0.159700 | 0.379346 | 0.468022 | — | — | — |
| multiset.test | COMPILE | 0.202002 | 0.504654 | 0.603819 | — | — | — |
| next.test | COMPILE | 0.155198 | 0.359063 | 0.450287 | — | — | — |
| no_has_xxx.test | COMPILE | 0.166272 | 0.390040 | 0.489442 | — | — | — |
| numeric_ops.test | COMPILE | 0.179322 | 0.448769 | 0.535263 | — | — | — |
| pair_view.test | COMPILE | 0.208714 | 0.501827 | 0.603479 | — | — | — |
| partition.test | COMPILE | 0.223135 | 0.556154 | 0.676722 | — | — | — |
| pop_front.test | COMPILE | 0.184912 | 0.452137 | 0.542745 | — | — | — |
| push_back.test | COMPILE | 0.155292 | 0.381637 | 0.465521 | — | — | — |
| push_front.test | COMPILE | 0.184150 | 0.444246 | 0.545590 | — | — | — |
| quote.test | COMPILE | 0.152622 | 0.359761 | 0.448882 | — | — | — |
| range_c.test | COMPILE | 0.194113 | 0.481781 | 0.578790 | — | — | — |
| remove.test | COMPILE | 0.204032 | 0.509528 | 0.601300 | — | — | — |
| remove_if.test | COMPILE | 0.208983 | 0.521696 | 0.636720 | — | — | — |
| replace.test | COMPILE | 0.226905 | 0.570326 | 0.671880 | — | — | — |
| replace_if.test | COMPILE | 0.226530 | 0.587098 | 0.687560 | — | — | — |
| reverse.test | COMPILE | 0.221342 | 0.543167 | 0.647334 | — | — | — |
| same_as.test | COMPILE | 0.162751 | 0.392312 | 0.482171 | — | — | — |
| set.test | COMPILE | 0.288974 | 0.763417 | 0.960612 | — | — | — |
| set_c.test | COMPILE | 0.213225 | 0.522593 | 0.643851 | — | — | — |
| single_view.test | COMPILE | 0.193585 | 0.470177 | 0.562320 | — | — | — |
| size.test | COMPILE | 0.184265 | 0.442079 | 0.537961 | — | — | — |
| size_t.test | RUN | 0.161714 | 0.416073 | 0.497927 | 0.001334 | 0.001504 | 0.001430 |
| sizeof.test | COMPILE | 0.152206 | 0.354942 | 0.442123 | — | — | — |
| sort.test | COMPILE | 0.238117 | 0.594808 | 0.727073 | — | — | — |
| stable_partition.test | COMPILE | 0.224715 | 0.555944 | 0.671608 | — | — | — |
| transform.test | COMPILE | 0.238382 | 0.605811 | 0.733595 | — | — | — |
| transform_view.test | COMPILE | 0.197264 | 0.474249 | 0.575701 | — | — | — |
| unique.test | COMPILE | 0.205951 | 0.506309 | 0.609088 | — | — | — |
| unpack_args.test | COMPILE | 0.191591 | 0.469084 | 0.559306 | — | — | — |
| upper_bound.test | COMPILE | 0.198422 | 0.473704 | 0.563080 | — | — | — |
| vector.test | COMPILE | 0.225374 | 0.566464 | 0.687501 | — | — | — |
| vector_c.test | COMPILE | 0.196903 | 0.472333 | 0.599350 | — | — | — |
| zip_view.test | COMPILE | 0.281360 | 0.700573 | 0.845900 | — | — | — |
| string.test | RUN | 0.397097 | 1.285299 | 1.183333 | 0.001111 | 0.001020 | 0.001020 |
| issue_69.test | RUN | 0.018621 | 0.054183 | 0.051912 | 0.000664 | 0.000718 | 0.001302 |
| issue_84.test | RUN | 0.044602 | 0.104421 | 0.087013 | 0.000522 | 0.000458 | 0.000997 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.003×, 0.993× | 1.007× |
| clang | 1.106× | 1.116×, 1.097× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000958s | 0.000955s | 0.000939s | byte equality observed |
| char.test | 10 | 0.000946s | 0.000931s | 0.000951s | byte equality observed |
| char_unsigned.test | 10 | 0.000978s | 0.000972s | 0.000966s | byte equality observed |
| for_each.test | 10 | 0.000968s | 0.000953s | 0.000957s | byte equality observed |
| int.test | 10 | 0.000954s | 0.000931s | 0.000959s | byte equality observed |
| integral_c.test | 10 | 0.000952s | 0.000946s | 0.000954s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000956s | 0.000969s | 0.000938s | byte equality observed |
| issue_69.test | 10 | 0.000434s | 0.000416s | 0.000982s | byte equality observed |
| issue_84.test | 10 | 0.000432s | 0.000411s | 0.000934s | byte equality observed |
| size_t.test | 10 | 0.000945s | 0.000949s | 0.000956s | byte equality observed |
| string.test | 10 | 0.000923s | 0.000972s | 0.000959s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
