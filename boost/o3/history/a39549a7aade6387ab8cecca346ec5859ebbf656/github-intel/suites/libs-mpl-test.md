# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.390442 | 1.239638 | 1.130382 | — | — | — |
| largest_int.test | COMPILE | 0.138796 | 0.329795 | 0.402937 | — | — | — |
| msvc_is_class.test | COMPILE | 0.016497 | 0.041174 | 0.044137 | — | — | — |
| template_arity.test | COMPILE | 0.132587 | 0.323455 | 0.404321 | — | — | — |
| is_seq.test | COMPILE | 0.005100 | 0.014448 | 0.026484 | — | — | — |
| token_equal.test | COMPILE | 0.005360 | 0.014926 | 0.026026 | — | — | — |
| advance.test | COMPILE | 0.149453 | 0.368779 | 0.427708 | — | — | — |
| always.test | COMPILE | 0.153483 | 0.384546 | 0.460791 | — | — | — |
| apply.test | COMPILE | 0.164031 | 0.405800 | 0.477952 | — | — | — |
| apply_wrap.test | COMPILE | 0.143235 | 0.345260 | 0.402610 | — | — | — |
| arithmetic.test | COMPILE | 0.155795 | 0.386575 | 0.449816 | — | — | — |
| as_sequence.test | COMPILE | 0.166786 | 0.422028 | 0.484260 | — | — | — |
| assert.test | COMPILE | 0.040019 | 0.078746 | 0.082149 | — | — | — |
| at.test | COMPILE | 0.167368 | 0.411768 | 0.480563 | — | — | — |
| back.test | COMPILE | 0.155846 | 0.395997 | 0.454171 | — | — | — |
| bind.test | COMPILE | 0.156230 | 0.377621 | 0.438627 | — | — | — |
| bitwise.test | COMPILE | 0.158647 | 0.389612 | 0.457208 | — | — | — |
| bool.test | RUN | 0.144960 | 0.345234 | 0.403605 | 0.001546 | 0.001482 | 0.001613 |
| comparison.test | COMPILE | 0.154990 | 0.382212 | 0.445196 | — | — | — |
| contains.test | COMPILE | 0.187169 | 0.466542 | 0.527869 | — | — | — |
| copy.test | COMPILE | 0.221811 | 0.571655 | 0.645156 | — | — | — |
| copy_if.test | COMPILE | 0.193403 | 0.503176 | 0.579213 | — | — | — |
| count.test | COMPILE | 0.186435 | 0.462731 | 0.544580 | — | — | — |
| count_if.test | COMPILE | 0.193318 | 0.483422 | 0.560252 | — | — | — |
| deque.test | COMPILE | 0.184098 | 0.473899 | 0.543007 | — | — | — |
| distance.test | COMPILE | 0.169609 | 0.433209 | 0.501230 | — | — | — |
| empty.test | COMPILE | 0.150956 | 0.380399 | 0.437789 | — | — | — |
| equal.test | COMPILE | 0.170884 | 0.427614 | 0.501549 | — | — | — |
| erase.test | COMPILE | 0.186834 | 0.514134 | 0.592688 | — | — | — |
| erase_range.test | COMPILE | 0.187136 | 0.495991 | 0.556259 | — | — | — |
| eval_if.test | COMPILE | 0.140204 | 0.346779 | 0.409896 | — | — | — |
| filter_view.test | COMPILE | 0.190690 | 0.482220 | 0.548038 | — | — | — |
| find.test | COMPILE | 0.194673 | 0.473822 | 0.540429 | — | — | — |
| find_if.test | COMPILE | 0.195580 | 0.473952 | 0.554428 | — | — | — |
| fold.test | COMPILE | 0.209072 | 0.512110 | 0.586167 | — | — | — |
| for_each.test | RUN | 0.305130 | 0.719329 | 0.903458 | 0.001517 | 0.001701 | 0.001610 |
| front.test | COMPILE | 0.149270 | 0.410473 | 0.467276 | — | — | — |
| get_tag_def.test | COMPILE | 0.144571 | 0.338433 | 0.393197 | — | — | — |
| has_xxx.test | COMPILE | 0.162167 | 0.373928 | 0.434641 | — | — | — |
| identity.test | COMPILE | 0.153832 | 0.390722 | 0.445049 | — | — | — |
| if.test | COMPILE | 0.143931 | 0.338254 | 0.388981 | — | — | — |
| index_of.test | COMPILE | 0.174764 | 0.444607 | 0.508885 | — | — | — |
| inherit.test | COMPILE | 0.140473 | 0.353576 | 0.405456 | — | — | — |
| insert.test | COMPILE | 0.205785 | 0.532739 | 0.619725 | — | — | — |
| insert_range.test | COMPILE | 0.271931 | 0.715174 | 0.864058 | — | — | — |
| int.test | RUN | 0.143500 | 0.386403 | 0.440514 | 0.001540 | 0.001366 | 0.001441 |
| char.test | RUN | 0.148430 | 0.387633 | 0.440163 | 0.001512 | 0.001568 | 0.001416 |
| char_unsigned.test | RUN | 0.147175 | 0.378551 | 0.435187 | 0.001613 | 0.001654 | 0.001573 |
| integral_c.test | RUN | 0.162545 | 0.485761 | 0.551745 | 0.001474 | 0.001734 | 0.001507 |
| integral_c_unsigned.test | RUN | 0.169881 | 0.485955 | 0.541733 | 0.001479 | 0.001406 | 0.001440 |
| is_placeholder.test | COMPILE | 0.146124 | 0.333559 | 0.389212 | — | — | — |
| is_sequence.test | COMPILE | 0.173791 | 0.416101 | 0.490642 | — | — | — |
| iterator_tags.test | COMPILE | 0.150376 | 0.362430 | 0.421556 | — | — | — |
| joint_view.test | COMPILE | 0.186823 | 0.472927 | 0.554198 | — | — | — |
| lambda.test | COMPILE | 0.179839 | 0.438673 | 0.522604 | — | — | — |
| lambda_args.test | COMPILE | 0.165652 | 0.407694 | 0.516063 | — | — | — |
| list.test | COMPILE | 0.175572 | 0.445644 | 0.510048 | — | — | — |
| list_c.test | COMPILE | 0.177805 | 0.434110 | 0.532362 | — | — | — |
| logical.test | COMPILE | 0.142491 | 0.342411 | 0.415001 | — | — | — |
| lower_bound.test | COMPILE | 0.182083 | 0.435785 | 0.523866 | — | — | — |
| map.test | COMPILE | 0.209993 | 0.559594 | 0.658334 | — | — | — |
| max_element.test | COMPILE | 0.173044 | 0.419723 | 0.480838 | — | — | — |
| min_max.test | COMPILE | 0.151707 | 0.363161 | 0.428310 | — | — | — |
| multiset.test | COMPILE | 0.183584 | 0.472925 | 0.546659 | — | — | — |
| next.test | COMPILE | 0.140526 | 0.343383 | 0.392722 | — | — | — |
| no_has_xxx.test | COMPILE | 0.152902 | 0.360512 | 0.438966 | — | — | — |
| numeric_ops.test | COMPILE | 0.166183 | 0.415804 | 0.488774 | — | — | — |
| pair_view.test | COMPILE | 0.195342 | 0.474383 | 0.561577 | — | — | — |
| partition.test | COMPILE | 0.209336 | 0.525716 | 0.624063 | — | — | — |
| pop_front.test | COMPILE | 0.172573 | 0.414348 | 0.501771 | — | — | — |
| push_back.test | COMPILE | 0.151256 | 0.357818 | 0.442770 | — | — | — |
| push_front.test | COMPILE | 0.175796 | 0.426683 | 0.510410 | — | — | — |
| quote.test | COMPILE | 0.146395 | 0.337723 | 0.413822 | — | — | — |
| range_c.test | COMPILE | 0.178508 | 0.458227 | 0.532680 | — | — | — |
| remove.test | COMPILE | 0.188667 | 0.473954 | 0.549149 | — | — | — |
| remove_if.test | COMPILE | 0.195593 | 0.492220 | 0.569675 | — | — | — |
| replace.test | COMPILE | 0.208765 | 0.530690 | 0.615365 | — | — | — |
| replace_if.test | COMPILE | 0.207227 | 0.554714 | 0.617079 | — | — | — |
| reverse.test | COMPILE | 0.200238 | 0.504954 | 0.589260 | — | — | — |
| same_as.test | COMPILE | 0.153367 | 0.364899 | 0.429558 | — | — | — |
| set.test | COMPILE | 0.259977 | 0.710653 | 0.863020 | — | — | — |
| set_c.test | COMPILE | 0.191104 | 0.501514 | 0.581286 | — | — | — |
| single_view.test | COMPILE | 0.175052 | 0.448014 | 0.511776 | — | — | — |
| size.test | COMPILE | 0.165534 | 0.418603 | 0.483664 | — | — | — |
| size_t.test | RUN | 0.148342 | 0.390557 | 0.453981 | 0.001521 | 0.001552 | 0.001517 |
| sizeof.test | COMPILE | 0.139058 | 0.337385 | 0.385416 | — | — | — |
| sort.test | COMPILE | 0.213046 | 0.553113 | 0.653164 | — | — | — |
| stable_partition.test | COMPILE | 0.205834 | 0.532625 | 0.595907 | — | — | — |
| transform.test | COMPILE | 0.221518 | 0.565881 | 0.654641 | — | — | — |
| transform_view.test | COMPILE | 0.185039 | 0.455679 | 0.526426 | — | — | — |
| unique.test | COMPILE | 0.196319 | 0.468895 | 0.538521 | — | — | — |
| unpack_args.test | COMPILE | 0.177758 | 0.445319 | 0.505827 | — | — | — |
| upper_bound.test | COMPILE | 0.189183 | 0.441454 | 0.517587 | — | — | — |
| vector.test | COMPILE | 0.207278 | 0.536369 | 0.616376 | — | — | — |
| vector_c.test | COMPILE | 0.183625 | 0.434974 | 0.538009 | — | — | — |
| zip_view.test | COMPILE | 0.245853 | 0.670164 | 0.760403 | — | — | — |
| string.test | RUN | 0.372808 | 1.250156 | 1.172530 | 0.001194 | 0.001164 | 0.001055 |
| issue_69.test | RUN | 0.017633 | 0.049826 | 0.049628 | 0.000581 | 0.000699 | 0.001521 |
| issue_84.test | RUN | 0.042838 | 0.103194 | 0.092869 | 0.000554 | 0.000660 | 0.001128 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.003×, 0.997× | 1.018× |
| clang | 1.127× | 1.120×, 1.134× | 0.981× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001027s | 0.001022s | 0.001032s | byte equality observed |
| char.test | 10 | 0.001014s | 0.001011s | 0.001034s | byte equality observed |
| char_unsigned.test | 10 | 0.001007s | 0.000995s | 0.001027s | byte equality observed |
| for_each.test | 10 | 0.001023s | 0.001022s | 0.001048s | byte equality observed |
| int.test | 10 | 0.001014s | 0.000992s | 0.001025s | byte equality observed |
| integral_c.test | 10 | 0.000986s | 0.001008s | 0.001021s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001007s | 0.001020s | 0.001016s | byte equality observed |
| issue_69.test | 10 | 0.000461s | 0.000485s | 0.000976s | byte equality observed |
| issue_84.test | 10 | 0.000458s | 0.000450s | 0.000989s | byte equality observed |
| size_t.test | 10 | 0.001001s | 0.001004s | 0.001024s | byte equality observed |
| string.test | 10 | 0.000991s | 0.001059s | 0.001063s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
