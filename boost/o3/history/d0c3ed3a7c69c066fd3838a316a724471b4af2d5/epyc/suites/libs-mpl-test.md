# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.266227 | 0.827081 | 0.766908 | — | — | — |
| largest_int.test | COMPILE | 0.103125 | 0.233837 | 0.264017 | — | — | — |
| msvc_is_class.test | COMPILE | 0.013583 | 0.033549 | 0.033370 | — | — | — |
| template_arity.test | COMPILE | 0.110703 | 0.231734 | 0.261125 | — | — | — |
| is_seq.test | COMPILE | 0.004450 | 0.013041 | 0.025436 | — | — | — |
| token_equal.test | COMPILE | 0.004761 | 0.012546 | 0.025696 | — | — | — |
| advance.test | COMPILE | 0.120637 | 0.251119 | 0.300922 | — | — | — |
| always.test | COMPILE | 0.122596 | 0.257181 | 0.315365 | — | — | — |
| apply.test | COMPILE | 0.126147 | 0.271360 | 0.325653 | — | — | — |
| apply_wrap.test | COMPILE | 0.119500 | 0.294593 | 0.270717 | — | — | — |
| arithmetic.test | COMPILE | 0.127440 | 0.320670 | 0.307946 | — | — | — |
| as_sequence.test | COMPILE | 0.128775 | 0.349685 | 0.332197 | — | — | — |
| assert.test | COMPILE | 0.031603 | 0.061866 | 0.068698 | — | — | — |
| at.test | COMPILE | 0.132306 | 0.306871 | 0.328559 | — | — | — |
| back.test | COMPILE | 0.122050 | 0.293387 | 0.307369 | — | — | — |
| bind.test | COMPILE | 0.120711 | 0.278867 | 0.303233 | — | — | — |
| bitwise.test | COMPILE | 0.121812 | 0.280278 | 0.314209 | — | — | — |
| bool.test | RUN | 0.116563 | 0.254804 | 0.280397 | 0.001992 | 0.001766 | 0.001484 |
| comparison.test | COMPILE | 0.122513 | 0.278918 | 0.309708 | — | — | — |
| contains.test | COMPILE | 0.147334 | 0.336727 | 0.367349 | — | — | — |
| copy.test | COMPILE | 0.174840 | 0.408316 | 0.462695 | — | — | — |
| copy_if.test | COMPILE | 0.151255 | 0.362504 | 0.402476 | — | — | — |
| count.test | COMPILE | 0.149464 | 0.341863 | 0.368786 | — | — | — |
| count_if.test | COMPILE | 0.151224 | 0.353007 | 0.398912 | — | — | — |
| deque.test | COMPILE | 0.151508 | 0.348012 | 0.372066 | — | — | — |
| distance.test | COMPILE | 0.145208 | 0.301904 | 0.352129 | — | — | — |
| empty.test | COMPILE | 0.123634 | 0.270585 | 0.301257 | — | — | — |
| equal.test | COMPILE | 0.141819 | 0.312710 | 0.361996 | — | — | — |
| erase.test | COMPILE | 0.161090 | 0.370304 | 0.414665 | — | — | — |
| erase_range.test | COMPILE | 0.150050 | 0.339428 | 0.389945 | — | — | — |
| eval_if.test | COMPILE | 0.117879 | 0.253415 | 0.272006 | — | — | — |
| filter_view.test | COMPILE | 0.151729 | 0.342358 | 0.387388 | — | — | — |
| find.test | COMPILE | 0.147660 | 0.327318 | 0.373099 | — | — | — |
| find_if.test | COMPILE | 0.151347 | 0.348625 | 0.388623 | — | — | — |
| fold.test | COMPILE | 0.153863 | 0.349951 | 0.399292 | — | — | — |
| for_each.test | RUN | 0.238568 | 0.527420 | 0.637274 | 0.001990 | 0.001510 | 0.001745 |
| front.test | COMPILE | 0.125707 | 0.285932 | 0.318447 | — | — | — |
| get_tag_def.test | COMPILE | 0.120919 | 0.242122 | 0.279239 | — | — | — |
| has_xxx.test | COMPILE | 0.129376 | 0.263811 | 0.321109 | — | — | — |
| identity.test | COMPILE | 0.130408 | 0.279215 | 0.308574 | — | — | — |
| if.test | COMPILE | 0.122822 | 0.241774 | 0.263957 | — | — | — |
| index_of.test | COMPILE | 0.151555 | 0.313883 | 0.351212 | — | — | — |
| inherit.test | COMPILE | 0.129144 | 0.247531 | 0.277886 | — | — | — |
| insert.test | COMPILE | 0.173286 | 0.372424 | 0.418518 | — | — | — |
| insert_range.test | COMPILE | 0.239465 | 0.483460 | 0.606377 | — | — | — |
| int.test | RUN | 0.122635 | 0.276707 | 0.298912 | 0.001822 | 0.001525 | 0.001420 |
| char.test | RUN | 0.137191 | 0.278662 | 0.311822 | 0.001972 | 0.001380 | 0.001527 |
| char_unsigned.test | RUN | 0.119178 | 0.277078 | 0.292786 | 0.001706 | 0.001782 | 0.001733 |
| integral_c.test | RUN | 0.130466 | 0.336105 | 0.366486 | 0.001767 | 0.001684 | 0.001571 |
| integral_c_unsigned.test | RUN | 0.132183 | 0.339670 | 0.382044 | 0.001784 | 0.001414 | 0.001472 |
| is_placeholder.test | COMPILE | 0.115644 | 0.235685 | 0.278379 | — | — | — |
| is_sequence.test | COMPILE | 0.134587 | 0.293477 | 0.340079 | — | — | — |
| iterator_tags.test | COMPILE | 0.122064 | 0.253251 | 0.288074 | — | — | — |
| joint_view.test | COMPILE | 0.153292 | 0.337192 | 0.376399 | — | — | — |
| lambda.test | COMPILE | 0.139520 | 0.312759 | 0.350342 | — | — | — |
| lambda_args.test | COMPILE | 0.135226 | 0.292548 | 0.356652 | — | — | — |
| list.test | COMPILE | 0.144231 | 0.320750 | 0.343396 | — | — | — |
| list_c.test | COMPILE | 0.142421 | 0.303840 | 0.358216 | — | — | — |
| logical.test | COMPILE | 0.119574 | 0.245882 | 0.276236 | — | — | — |
| lower_bound.test | COMPILE | 0.147231 | 0.310450 | 0.348896 | — | — | — |
| map.test | COMPILE | 0.173543 | 0.387623 | 0.440593 | — | — | — |
| max_element.test | COMPILE | 0.143450 | 0.300751 | 0.345809 | — | — | — |
| min_max.test | COMPILE | 0.123110 | 0.263239 | 0.282118 | — | — | — |
| multiset.test | COMPILE | 0.149533 | 0.346355 | 0.377839 | — | — | — |
| next.test | COMPILE | 0.118742 | 0.246614 | 0.289965 | — | — | — |
| no_has_xxx.test | COMPILE | 0.124842 | 0.256300 | 0.307812 | — | — | — |
| numeric_ops.test | COMPILE | 0.137003 | 0.287250 | 0.324397 | — | — | — |
| pair_view.test | COMPILE | 0.157578 | 0.333488 | 0.374761 | — | — | — |
| partition.test | COMPILE | 0.164277 | 0.360620 | 0.412365 | — | — | — |
| pop_front.test | COMPILE | 0.136468 | 0.296695 | 0.329975 | — | — | — |
| push_back.test | COMPILE | 0.118905 | 0.254085 | 0.290361 | — | — | — |
| push_front.test | COMPILE | 0.140591 | 0.300611 | 0.344445 | — | — | — |
| quote.test | COMPILE | 0.116787 | 0.238419 | 0.283130 | — | — | — |
| range_c.test | COMPILE | 0.140923 | 0.319669 | 0.360116 | — | — | — |
| remove.test | COMPILE | 0.151239 | 0.332912 | 0.365355 | — | — | — |
| remove_if.test | COMPILE | 0.158389 | 0.338243 | 0.391915 | — | — | — |
| replace.test | COMPILE | 0.157614 | 0.359445 | 0.421010 | — | — | — |
| replace_if.test | COMPILE | 0.157680 | 0.362692 | 0.413258 | — | — | — |
| reverse.test | COMPILE | 0.152139 | 0.345718 | 0.388345 | — | — | — |
| same_as.test | COMPILE | 0.123365 | 0.262299 | 0.297162 | — | — | — |
| set.test | COMPILE | 0.197660 | 0.480868 | 0.600270 | — | — | — |
| set_c.test | COMPILE | 0.149126 | 0.332371 | 0.382241 | — | — | — |
| single_view.test | COMPILE | 0.132751 | 0.315990 | 0.359870 | — | — | — |
| size.test | COMPILE | 0.127885 | 0.301126 | 0.333289 | — | — | — |
| size_t.test | RUN | 0.116680 | 0.272122 | 0.295179 | 0.001583 | 0.001630 | 0.001776 |
| sizeof.test | COMPILE | 0.110214 | 0.237421 | 0.276628 | — | — | — |
| sort.test | COMPILE | 0.169383 | 0.391111 | 0.438968 | — | — | — |
| stable_partition.test | COMPILE | 0.158848 | 0.376137 | 0.413397 | — | — | — |
| transform.test | COMPILE | 0.172785 | 0.395869 | 0.446962 | — | — | — |
| transform_view.test | COMPILE | 0.145896 | 0.308127 | 0.353014 | — | — | — |
| unique.test | COMPILE | 0.149607 | 0.322461 | 0.375141 | — | — | — |
| unpack_args.test | COMPILE | 0.142829 | 0.304535 | 0.348256 | — | — | — |
| upper_bound.test | COMPILE | 0.144369 | 0.303949 | 0.375727 | — | — | — |
| vector.test | COMPILE | 0.162850 | 0.357701 | 0.440056 | — | — | — |
| vector_c.test | COMPILE | 0.142308 | 0.308551 | 0.377347 | — | — | — |
| zip_view.test | COMPILE | 0.192756 | 0.459607 | 0.551162 | — | — | — |
| string.test | RUN | 0.286345 | 0.878487 | 0.809912 | 0.001442 | 0.001288 | 0.001248 |
| issue_69.test | RUN | 0.015496 | 0.038858 | 0.042113 | 0.000776 | 0.000682 | 0.001602 |
| issue_84.test | RUN | 0.036152 | 0.077286 | 0.074680 | 0.000698 | 0.000666 | 0.001292 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989×† | 0.962×, 1.016× | 1.028× |
| clang | 1.065× | 1.088×, 1.041× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000892s | 0.000874s | 0.000864s | byte equality observed |
| char.test | 10 | 0.000860s | 0.000852s | 0.000868s | byte equality observed |
| char_unsigned.test | 10 | 0.000885s | 0.000836s | 0.000866s | byte equality observed |
| for_each.test | 10 | 0.000893s | 0.000886s | 0.000875s | byte equality observed |
| int.test | 10 | 0.000877s | 0.000864s | 0.000875s | byte equality observed |
| integral_c.test | 10 | 0.000885s | 0.000861s | 0.000862s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000882s | 0.000864s | 0.000864s | byte equality observed |
| issue_69.test | 10 | 0.000414s | 0.000412s | 0.000837s | byte equality observed |
| issue_84.test | 10 | 0.000417s | 0.000406s | 0.000843s | byte equality observed |
| size_t.test | 10 | 0.000863s | 0.000867s | 0.000858s | byte equality observed |
| string.test | 10 | 0.000868s | 0.000862s | 0.000871s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
