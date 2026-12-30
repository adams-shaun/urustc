# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.447398 | 1.315447 | 1.261983 | — | — | — |
| largest_int.test | COMPILE | 0.169109 | 0.364443 | 0.443113 | — | — | — |
| msvc_is_class.test | COMPILE | 0.018721 | 0.048715 | 0.055583 | — | — | — |
| template_arity.test | COMPILE | 0.164480 | 0.368390 | 0.434957 | — | — | — |
| is_seq.test | COMPILE | 0.006091 | 0.018437 | 0.037469 | — | — | — |
| token_equal.test | COMPILE | 0.006620 | 0.019118 | 0.035960 | — | — | — |
| advance.test | COMPILE | 0.187706 | 0.387725 | 0.512633 | — | — | — |
| always.test | COMPILE | 0.189344 | 0.406060 | 0.523617 | — | — | — |
| apply.test | COMPILE | 0.201057 | 0.419886 | 0.535615 | — | — | — |
| apply_wrap.test | COMPILE | 0.168066 | 0.377006 | 0.454142 | — | — | — |
| arithmetic.test | COMPILE | 0.181155 | 0.430420 | 0.554798 | — | — | — |
| as_sequence.test | COMPILE | 0.192641 | 0.464534 | 0.578470 | — | — | — |
| assert.test | COMPILE | 0.044396 | 0.085955 | 0.104485 | — | — | — |
| at.test | COMPILE | 0.198579 | 0.424589 | 0.568183 | — | — | — |
| back.test | COMPILE | 0.187296 | 0.413190 | 0.544987 | — | — | — |
| bind.test | COMPILE | 0.180710 | 0.391419 | 0.534004 | — | — | — |
| bitwise.test | COMPILE | 0.181032 | 0.397117 | 0.532685 | — | — | — |
| bool.test | RUN | 0.172885 | 0.377511 | 0.485916 | 0.001844 | 0.002179 | 0.002460 |
| comparison.test | COMPILE | 0.187019 | 0.426381 | 0.528365 | — | — | — |
| contains.test | COMPILE | 0.220987 | 0.500258 | 0.634077 | — | — | — |
| copy.test | COMPILE | 0.264257 | 0.598551 | 0.763303 | — | — | — |
| copy_if.test | COMPILE | 0.231250 | 0.529505 | 0.678602 | — | — | — |
| count.test | COMPILE | 0.222832 | 0.488211 | 0.636882 | — | — | — |
| count_if.test | COMPILE | 0.230486 | 0.524865 | 0.664144 | — | — | — |
| deque.test | COMPILE | 0.218607 | 0.508978 | 0.640679 | — | — | — |
| distance.test | COMPILE | 0.203195 | 0.456668 | 0.593847 | — | — | — |
| empty.test | COMPILE | 0.180164 | 0.403891 | 0.532032 | — | — | — |
| equal.test | COMPILE | 0.211276 | 0.456180 | 0.590920 | — | — | — |
| erase.test | COMPILE | 0.239714 | 0.547542 | 0.698340 | — | — | — |
| erase_range.test | COMPILE | 0.234806 | 0.519554 | 0.655855 | — | — | — |
| eval_if.test | COMPILE | 0.177436 | 0.373894 | 0.500123 | — | — | — |
| filter_view.test | COMPILE | 0.231641 | 0.518835 | 0.631831 | — | — | — |
| find.test | COMPILE | 0.219178 | 0.500690 | 0.615098 | — | — | — |
| find_if.test | COMPILE | 0.221388 | 0.501687 | 0.648060 | — | — | — |
| fold.test | COMPILE | 0.236629 | 0.529435 | 0.700293 | — | — | — |
| for_each.test | RUN | 0.353542 | 0.760028 | 1.061174 | 0.002124 | 0.002668 | 0.002466 |
| front.test | COMPILE | 0.184230 | 0.417922 | 0.546895 | — | — | — |
| get_tag_def.test | COMPILE | 0.164711 | 0.360558 | 0.445225 | — | — | — |
| has_xxx.test | COMPILE | 0.193482 | 0.412968 | 0.529877 | — | — | — |
| identity.test | COMPILE | 0.183998 | 0.416159 | 0.522828 | — | — | — |
| if.test | COMPILE | 0.171670 | 0.354297 | 0.447565 | — | — | — |
| index_of.test | COMPILE | 0.204504 | 0.457175 | 0.566835 | — | — | — |
| inherit.test | COMPILE | 0.170465 | 0.353161 | 0.471334 | — | — | — |
| insert.test | COMPILE | 0.234508 | 0.538584 | 0.693749 | — | — | — |
| insert_range.test | COMPILE | 0.324342 | 0.744111 | 0.991949 | — | — | — |
| int.test | RUN | 0.178486 | 0.406373 | 0.507322 | 0.001940 | 0.001959 | 0.002342 |
| char.test | RUN | 0.175693 | 0.423130 | 0.486443 | 0.002053 | 0.001732 | 0.002086 |
| char_unsigned.test | RUN | 0.174261 | 0.399058 | 0.493790 | 0.002260 | 0.002093 | 0.002493 |
| integral_c.test | RUN | 0.198417 | 0.497975 | 0.623826 | 0.001956 | 0.002418 | 0.002215 |
| integral_c_unsigned.test | RUN | 0.204354 | 0.492062 | 0.607137 | 0.002048 | 0.001678 | 0.002222 |
| is_placeholder.test | COMPILE | 0.172140 | 0.335640 | 0.415905 | — | — | — |
| is_sequence.test | COMPILE | 0.206638 | 0.440029 | 0.546741 | — | — | — |
| iterator_tags.test | COMPILE | 0.175694 | 0.384717 | 0.478407 | — | — | — |
| joint_view.test | COMPILE | 0.226650 | 0.503500 | 0.609464 | — | — | — |
| lambda.test | COMPILE | 0.210367 | 0.473795 | 0.570139 | — | — | — |
| lambda_args.test | COMPILE | 0.202440 | 0.426840 | 0.566752 | — | — | — |
| list.test | COMPILE | 0.207312 | 0.469476 | 0.581893 | — | — | — |
| list_c.test | COMPILE | 0.209363 | 0.460045 | 0.602196 | — | — | — |
| logical.test | COMPILE | 0.174121 | 0.354088 | 0.474189 | — | — | — |
| lower_bound.test | COMPILE | 0.218812 | 0.486329 | 0.562497 | — | — | — |
| map.test | COMPILE | 0.251574 | 0.596928 | 0.732860 | — | — | — |
| max_element.test | COMPILE | 0.205318 | 0.461453 | 0.584317 | — | — | — |
| min_max.test | COMPILE | 0.176856 | 0.372967 | 0.507919 | — | — | — |
| multiset.test | COMPILE | 0.221154 | 0.504837 | 0.617125 | — | — | — |
| next.test | COMPILE | 0.169767 | 0.361833 | 0.472160 | — | — | — |
| no_has_xxx.test | COMPILE | 0.184182 | 0.387220 | 0.530243 | — | — | — |
| numeric_ops.test | COMPILE | 0.200146 | 0.461650 | 0.575298 | — | — | — |
| pair_view.test | COMPILE | 0.230056 | 0.511777 | 0.637564 | — | — | — |
| partition.test | COMPILE | 0.245580 | 0.566456 | 0.695835 | — | — | — |
| pop_front.test | COMPILE | 0.202655 | 0.454739 | 0.583737 | — | — | — |
| push_back.test | COMPILE | 0.176995 | 0.384423 | 0.506021 | — | — | — |
| push_front.test | COMPILE | 0.206520 | 0.461527 | 0.576363 | — | — | — |
| quote.test | COMPILE | 0.178038 | 0.378803 | 0.463459 | — | — | — |
| range_c.test | COMPILE | 0.215723 | 0.508376 | 0.590047 | — | — | — |
| remove.test | COMPILE | 0.227596 | 0.517444 | 0.623070 | — | — | — |
| remove_if.test | COMPILE | 0.230209 | 0.526600 | 0.639431 | — | — | — |
| replace.test | COMPILE | 0.245622 | 0.562121 | 0.704655 | — | — | — |
| replace_if.test | COMPILE | 0.244316 | 0.589820 | 0.699191 | — | — | — |
| reverse.test | COMPILE | 0.238762 | 0.549995 | 0.660487 | — | — | — |
| same_as.test | COMPILE | 0.187635 | 0.425153 | 0.498261 | — | — | — |
| set.test | COMPILE | 0.322509 | 0.766130 | 1.024638 | — | — | — |
| set_c.test | COMPILE | 0.233562 | 0.536556 | 0.653024 | — | — | — |
| single_view.test | COMPILE | 0.214871 | 0.479563 | 0.580760 | — | — | — |
| size.test | COMPILE | 0.216900 | 0.465684 | 0.566425 | — | — | — |
| size_t.test | RUN | 0.194592 | 0.417942 | 0.527709 | 0.002059 | 0.002612 | 0.002414 |
| sizeof.test | COMPILE | 0.179160 | 0.360705 | 0.478715 | — | — | — |
| sort.test | COMPILE | 0.270654 | 0.605255 | 0.728747 | — | — | — |
| stable_partition.test | COMPILE | 0.256623 | 0.561176 | 0.695159 | — | — | — |
| transform.test | COMPILE | 0.263662 | 0.607981 | 0.738864 | — | — | — |
| transform_view.test | COMPILE | 0.219931 | 0.491655 | 0.607984 | — | — | — |
| unique.test | COMPILE | 0.229248 | 0.518594 | 0.628524 | — | — | — |
| unpack_args.test | COMPILE | 0.214010 | 0.495716 | 0.587270 | — | — | — |
| upper_bound.test | COMPILE | 0.223180 | 0.476466 | 0.631688 | — | — | — |
| vector.test | COMPILE | 0.258278 | 0.572775 | 0.740324 | — | — | — |
| vector_c.test | COMPILE | 0.232201 | 0.493350 | 0.613626 | — | — | — |
| zip_view.test | COMPILE | 0.310417 | 0.726441 | 0.881242 | — | — | — |
| string.test | RUN | 0.436342 | 1.422091 | 1.254571 | 0.002054 | 0.001898 | 0.001491 |
| issue_69.test | RUN | 0.021135 | 0.061349 | 0.067830 | 0.000792 | 0.000648 | 0.002171 |
| issue_84.test | RUN | 0.050089 | 0.107649 | 0.121272 | 0.000699 | 0.000713 | 0.001436 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.963×, 0.977× | 1.004× |
| clang | 1.069× | 1.058×, 1.080× | 1.046× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001153s | 0.001125s | 0.001109s | byte equality observed |
| char.test | 10 | 0.001145s | 0.001133s | 0.001149s | byte equality observed |
| char_unsigned.test | 10 | 0.001140s | 0.001185s | 0.001125s | byte equality observed |
| for_each.test | 10 | 0.001171s | 0.001179s | 0.001117s | byte equality observed |
| int.test | 10 | 0.001139s | 0.001178s | 0.001111s | byte equality observed |
| integral_c.test | 10 | 0.001199s | 0.001152s | 0.001142s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001192s | 0.001148s | 0.001156s | byte equality observed |
| issue_69.test | 10 | 0.000554s | 0.000532s | 0.001090s | byte equality observed |
| issue_84.test | 10 | 0.000559s | 0.000555s | 0.001107s | byte equality observed |
| size_t.test | 10 | 0.001177s | 0.001193s | 0.001105s | byte equality observed |
| string.test | 10 | 0.001170s | 0.001162s | 0.001137s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
