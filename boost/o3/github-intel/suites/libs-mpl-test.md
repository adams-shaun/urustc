# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.290746 | 0.857603 | 0.792439 | — | — | — |
| largest_int.test | COMPILE | 0.102358 | 0.239556 | 0.275867 | — | — | — |
| msvc_is_class.test | COMPILE | 0.009049 | 0.029789 | 0.033726 | — | — | — |
| template_arity.test | COMPILE | 0.098879 | 0.237705 | 0.269333 | — | — | — |
| is_seq.test | COMPILE | 0.004044 | 0.010600 | 0.019204 | — | — | — |
| token_equal.test | COMPILE | 0.004105 | 0.011142 | 0.019650 | — | — | — |
| advance.test | COMPILE | 0.111913 | 0.267903 | 0.310250 | — | — | — |
| always.test | COMPILE | 0.115601 | 0.279334 | 0.314039 | — | — | — |
| apply.test | COMPILE | 0.122904 | 0.295076 | 0.337379 | — | — | — |
| apply_wrap.test | COMPILE | 0.107169 | 0.248776 | 0.290733 | — | — | — |
| arithmetic.test | COMPILE | 0.115252 | 0.273936 | 0.316042 | — | — | — |
| as_sequence.test | COMPILE | 0.121906 | 0.303832 | 0.344097 | — | — | — |
| assert.test | COMPILE | 0.028011 | 0.057143 | 0.062374 | — | — | — |
| at.test | COMPILE | 0.122878 | 0.294036 | 0.342890 | — | — | — |
| back.test | COMPILE | 0.116644 | 0.283219 | 0.323163 | — | — | — |
| bind.test | COMPILE | 0.112653 | 0.275585 | 0.317336 | — | — | — |
| bitwise.test | COMPILE | 0.115171 | 0.278422 | 0.320688 | — | — | — |
| bool.test | RUN | 0.105901 | 0.247161 | 0.289340 | 0.001185 | 0.001271 | 0.001261 |
| comparison.test | COMPILE | 0.114100 | 0.274819 | 0.320180 | — | — | — |
| contains.test | COMPILE | 0.134275 | 0.336620 | 0.391080 | — | — | — |
| copy.test | COMPILE | 0.163174 | 0.399337 | 0.468286 | — | — | — |
| copy_if.test | COMPILE | 0.145654 | 0.358283 | 0.422618 | — | — | — |
| count.test | COMPILE | 0.138004 | 0.330220 | 0.395027 | — | — | — |
| count_if.test | COMPILE | 0.145931 | 0.351413 | 0.407598 | — | — | — |
| deque.test | COMPILE | 0.137348 | 0.335460 | 0.397372 | — | — | — |
| distance.test | COMPILE | 0.128819 | 0.307698 | 0.360245 | — | — | — |
| empty.test | COMPILE | 0.112783 | 0.273138 | 0.322321 | — | — | — |
| equal.test | COMPILE | 0.131987 | 0.318286 | 0.374168 | — | — | — |
| erase.test | COMPILE | 0.150321 | 0.373750 | 0.422595 | — | — | — |
| erase_range.test | COMPILE | 0.141349 | 0.350824 | 0.403989 | — | — | — |
| eval_if.test | COMPILE | 0.107997 | 0.254741 | 0.295496 | — | — | — |
| filter_view.test | COMPILE | 0.143611 | 0.352102 | 0.403627 | — | — | — |
| find.test | COMPILE | 0.138645 | 0.334659 | 0.387428 | — | — | — |
| find_if.test | COMPILE | 0.139027 | 0.354675 | 0.396341 | — | — | — |
| fold.test | COMPILE | 0.147715 | 0.358366 | 0.420659 | — | — | — |
| for_each.test | RUN | 0.220360 | 0.527758 | 0.665141 | 0.001277 | 0.001264 | 0.001093 |
| front.test | COMPILE | 0.116538 | 0.281162 | 0.328792 | — | — | — |
| get_tag_def.test | COMPILE | 0.103757 | 0.245968 | 0.290107 | — | — | — |
| has_xxx.test | COMPILE | 0.114036 | 0.266910 | 0.331698 | — | — | — |
| identity.test | COMPILE | 0.118633 | 0.279931 | 0.328142 | — | — | — |
| if.test | COMPILE | 0.104459 | 0.249104 | 0.291305 | — | — | — |
| index_of.test | COMPILE | 0.132729 | 0.323857 | 0.374014 | — | — | — |
| inherit.test | COMPILE | 0.110480 | 0.257286 | 0.301528 | — | — | — |
| insert.test | COMPILE | 0.156814 | 0.377702 | 0.438794 | — | — | — |
| insert_range.test | COMPILE | 0.214063 | 0.511258 | 0.629281 | — | — | — |
| int.test | RUN | 0.111637 | 0.274484 | 0.320537 | 0.001373 | 0.001209 | 0.001072 |
| char.test | RUN | 0.115150 | 0.275330 | 0.319068 | 0.001330 | 0.001066 | 0.001065 |
| char_unsigned.test | RUN | 0.119160 | 0.273989 | 0.316785 | 0.001277 | 0.001384 | 0.001200 |
| integral_c.test | RUN | 0.128886 | 0.353375 | 0.398723 | 0.001547 | 0.001395 | 0.001092 |
| integral_c_unsigned.test | RUN | 0.123557 | 0.350578 | 0.400680 | 0.001347 | 0.001285 | 0.001207 |
| is_placeholder.test | COMPILE | 0.111566 | 0.247877 | 0.283639 | — | — | — |
| is_sequence.test | COMPILE | 0.133474 | 0.307316 | 0.352224 | — | — | — |
| iterator_tags.test | COMPILE | 0.111239 | 0.258881 | 0.304592 | — | — | — |
| joint_view.test | COMPILE | 0.144552 | 0.343673 | 0.394827 | — | — | — |
| lambda.test | COMPILE | 0.134057 | 0.321405 | 0.368398 | — | — | — |
| lambda_args.test | COMPILE | 0.128862 | 0.307503 | 0.373080 | — | — | — |
| list.test | COMPILE | 0.130809 | 0.314137 | 0.360938 | — | — | — |
| list_c.test | COMPILE | 0.131219 | 0.305555 | 0.369345 | — | — | — |
| logical.test | COMPILE | 0.105349 | 0.244870 | 0.295359 | — | — | — |
| lower_bound.test | COMPILE | 0.135784 | 0.330157 | 0.377331 | — | — | — |
| map.test | COMPILE | 0.159371 | 0.402893 | 0.472095 | — | — | — |
| max_element.test | COMPILE | 0.130393 | 0.304848 | 0.355854 | — | — | — |
| min_max.test | COMPILE | 0.109667 | 0.267962 | 0.304323 | — | — | — |
| multiset.test | COMPILE | 0.137955 | 0.340737 | 0.393774 | — | — | — |
| next.test | COMPILE | 0.106855 | 0.249966 | 0.293678 | — | — | — |
| no_has_xxx.test | COMPILE | 0.112852 | 0.263871 | 0.323715 | — | — | — |
| numeric_ops.test | COMPILE | 0.123082 | 0.307388 | 0.339391 | — | — | — |
| pair_view.test | COMPILE | 0.144357 | 0.345624 | 0.397638 | — | — | — |
| partition.test | COMPILE | 0.154901 | 0.375806 | 0.440503 | — | — | — |
| pop_front.test | COMPILE | 0.124971 | 0.306090 | 0.355000 | — | — | — |
| push_back.test | COMPILE | 0.107834 | 0.258912 | 0.296753 | — | — | — |
| push_front.test | COMPILE | 0.126983 | 0.304211 | 0.358822 | — | — | — |
| quote.test | COMPILE | 0.105440 | 0.246391 | 0.296831 | — | — | — |
| range_c.test | COMPILE | 0.132013 | 0.332489 | 0.373321 | — | — | — |
| remove.test | COMPILE | 0.139357 | 0.347956 | 0.394238 | — | — | — |
| remove_if.test | COMPILE | 0.146152 | 0.362980 | 0.419357 | — | — | — |
| replace.test | COMPILE | 0.154807 | 0.392020 | 0.446317 | — | — | — |
| replace_if.test | COMPILE | 0.156903 | 0.395153 | 0.449323 | — | — | — |
| reverse.test | COMPILE | 0.144096 | 0.365664 | 0.421581 | — | — | — |
| same_as.test | COMPILE | 0.116375 | 0.267695 | 0.317395 | — | — | — |
| set.test | COMPILE | 0.200737 | 0.514346 | 0.630576 | — | — | — |
| set_c.test | COMPILE | 0.145315 | 0.353542 | 0.418051 | — | — | — |
| single_view.test | COMPILE | 0.133737 | 0.327197 | 0.377451 | — | — | — |
| size.test | COMPILE | 0.127025 | 0.306091 | 0.355531 | — | — | — |
| size_t.test | RUN | 0.113603 | 0.285643 | 0.325155 | 0.001331 | 0.001335 | 0.001262 |
| sizeof.test | COMPILE | 0.103259 | 0.250347 | 0.284769 | — | — | — |
| sort.test | COMPILE | 0.164569 | 0.404927 | 0.472693 | — | — | — |
| stable_partition.test | COMPILE | 0.155875 | 0.385389 | 0.439122 | — | — | — |
| transform.test | COMPILE | 0.166983 | 0.415545 | 0.477439 | — | — | — |
| transform_view.test | COMPILE | 0.136765 | 0.330803 | 0.381585 | — | — | — |
| unique.test | COMPILE | 0.142424 | 0.347020 | 0.397794 | — | — | — |
| unpack_args.test | COMPILE | 0.132185 | 0.318833 | 0.365380 | — | — | — |
| upper_bound.test | COMPILE | 0.136363 | 0.322077 | 0.372902 | — | — | — |
| vector.test | COMPILE | 0.155297 | 0.389343 | 0.450485 | — | — | — |
| vector_c.test | COMPILE | 0.133816 | 0.321184 | 0.393308 | — | — | — |
| zip_view.test | COMPILE | 0.188198 | 0.487997 | 0.559073 | — | — | — |
| string.test | RUN | 0.299861 | 0.950791 | 0.877021 | 0.001046 | 0.000925 | 0.000882 |
| issue_69.test | RUN | 0.012289 | 0.038018 | 0.038215 | 0.000551 | 0.000518 | 0.001107 |
| issue_84.test | RUN | 0.032362 | 0.070277 | 0.069513 | 0.000447 | 0.000398 | 0.000885 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.989×, 0.989× | 0.986× |
| clang | 1.099× | 1.101×, 1.097× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000777s | 0.000797s | 0.000785s | byte equality observed |
| char.test | 10 | 0.000772s | 0.000773s | 0.000785s | byte equality observed |
| char_unsigned.test | 10 | 0.000798s | 0.000806s | 0.000773s | byte equality observed |
| for_each.test | 10 | 0.000806s | 0.000800s | 0.000797s | byte equality observed |
| int.test | 10 | 0.000781s | 0.000794s | 0.000809s | byte equality observed |
| integral_c.test | 10 | 0.000787s | 0.000804s | 0.000800s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000785s | 0.000781s | 0.000757s | byte equality observed |
| issue_69.test | 10 | 0.000366s | 0.000353s | 0.000744s | byte equality observed |
| issue_84.test | 10 | 0.000355s | 0.000360s | 0.000775s | byte equality observed |
| size_t.test | 10 | 0.000792s | 0.000771s | 0.000765s | byte equality observed |
| string.test | 10 | 0.000794s | 0.000784s | 0.000780s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
