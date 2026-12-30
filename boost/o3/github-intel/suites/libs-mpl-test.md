# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.291410 | 0.856402 | 0.789767 | — | — | — |
| largest_int.test | COMPILE | 0.099407 | 0.245488 | 0.301853 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012264 | 0.030347 | 0.034742 | — | — | — |
| template_arity.test | COMPILE | 0.096183 | 0.245817 | 0.305982 | — | — | — |
| is_seq.test | COMPILE | 0.003812 | 0.010896 | 0.020888 | — | — | — |
| token_equal.test | COMPILE | 0.003658 | 0.011013 | 0.021646 | — | — | — |
| advance.test | COMPILE | 0.107484 | 0.276222 | 0.313789 | — | — | — |
| always.test | COMPILE | 0.108861 | 0.278564 | 0.331159 | — | — | — |
| apply.test | COMPILE | 0.110585 | 0.290214 | 0.348224 | — | — | — |
| apply_wrap.test | COMPILE | 0.102817 | 0.247630 | 0.292582 | — | — | — |
| arithmetic.test | COMPILE | 0.113080 | 0.282368 | 0.332435 | — | — | — |
| as_sequence.test | COMPILE | 0.117497 | 0.305877 | 0.348202 | — | — | — |
| assert.test | COMPILE | 0.026814 | 0.057159 | 0.065396 | — | — | — |
| at.test | COMPILE | 0.119808 | 0.303051 | 0.352615 | — | — | — |
| back.test | COMPILE | 0.111712 | 0.287858 | 0.330801 | — | — | — |
| bind.test | COMPILE | 0.109062 | 0.278087 | 0.323829 | — | — | — |
| bitwise.test | COMPILE | 0.109697 | 0.278544 | 0.328948 | — | — | — |
| bool.test | RUN | 0.102533 | 0.249816 | 0.301489 | 0.001427 | 0.001371 | 0.001151 |
| comparison.test | COMPILE | 0.111387 | 0.277379 | 0.325118 | — | — | — |
| contains.test | COMPILE | 0.130200 | 0.338109 | 0.389283 | — | — | — |
| copy.test | COMPILE | 0.162173 | 0.402266 | 0.475219 | — | — | — |
| copy_if.test | COMPILE | 0.137688 | 0.358565 | 0.427771 | — | — | — |
| count.test | COMPILE | 0.129221 | 0.333628 | 0.410207 | — | — | — |
| count_if.test | COMPILE | 0.141386 | 0.351785 | 0.413341 | — | — | — |
| deque.test | COMPILE | 0.129168 | 0.343141 | 0.398188 | — | — | — |
| distance.test | COMPILE | 0.124580 | 0.315523 | 0.366624 | — | — | — |
| empty.test | COMPILE | 0.104101 | 0.278990 | 0.324334 | — | — | — |
| equal.test | COMPILE | 0.126133 | 0.328296 | 0.371258 | — | — | — |
| erase.test | COMPILE | 0.142426 | 0.372081 | 0.433127 | — | — | — |
| erase_range.test | COMPILE | 0.134031 | 0.357772 | 0.412349 | — | — | — |
| eval_if.test | COMPILE | 0.101397 | 0.253025 | 0.301268 | — | — | — |
| filter_view.test | COMPILE | 0.137994 | 0.355441 | 0.404761 | — | — | — |
| find.test | COMPILE | 0.128630 | 0.340204 | 0.391887 | — | — | — |
| find_if.test | COMPILE | 0.137371 | 0.350435 | 0.402724 | — | — | — |
| fold.test | COMPILE | 0.141955 | 0.363565 | 0.425987 | — | — | — |
| for_each.test | RUN | 0.212104 | 0.529931 | 0.660325 | 0.001211 | 0.001334 | 0.001217 |
| front.test | COMPILE | 0.107320 | 0.288118 | 0.334541 | — | — | — |
| get_tag_def.test | COMPILE | 0.101479 | 0.253512 | 0.287551 | — | — | — |
| has_xxx.test | COMPILE | 0.110433 | 0.262131 | 0.328557 | — | — | — |
| identity.test | COMPILE | 0.114239 | 0.282990 | 0.328118 | — | — | — |
| if.test | COMPILE | 0.100018 | 0.249498 | 0.288134 | — | — | — |
| index_of.test | COMPILE | 0.129627 | 0.322693 | 0.372162 | — | — | — |
| inherit.test | COMPILE | 0.106606 | 0.254246 | 0.291278 | — | — | — |
| insert.test | COMPILE | 0.148831 | 0.381066 | 0.442116 | — | — | — |
| insert_range.test | COMPILE | 0.200520 | 0.519893 | 0.629307 | — | — | — |
| int.test | RUN | 0.099901 | 0.285959 | 0.319843 | 0.001272 | 0.001248 | 0.001122 |
| char.test | RUN | 0.105317 | 0.276409 | 0.323706 | 0.001145 | 0.001519 | 0.001180 |
| char_unsigned.test | RUN | 0.109169 | 0.282715 | 0.317210 | 0.001304 | 0.001444 | 0.001210 |
| integral_c.test | RUN | 0.121752 | 0.358505 | 0.395530 | 0.001167 | 0.001322 | 0.001203 |
| integral_c_unsigned.test | RUN | 0.122745 | 0.356356 | 0.395101 | 0.001210 | 0.001468 | 0.001033 |
| is_placeholder.test | COMPILE | 0.101749 | 0.256164 | 0.299383 | — | — | — |
| is_sequence.test | COMPILE | 0.117322 | 0.319542 | 0.347100 | — | — | — |
| iterator_tags.test | COMPILE | 0.104278 | 0.262717 | 0.293761 | — | — | — |
| joint_view.test | COMPILE | 0.137502 | 0.349998 | 0.399943 | — | — | — |
| lambda.test | COMPILE | 0.128073 | 0.329797 | 0.376962 | — | — | — |
| lambda_args.test | COMPILE | 0.121834 | 0.305072 | 0.375404 | — | — | — |
| list.test | COMPILE | 0.120265 | 0.321774 | 0.366623 | — | — | — |
| list_c.test | COMPILE | 0.124589 | 0.315174 | 0.371995 | — | — | — |
| logical.test | COMPILE | 0.104011 | 0.251274 | 0.296459 | — | — | — |
| lower_bound.test | COMPILE | 0.124856 | 0.330578 | 0.375710 | — | — | — |
| map.test | COMPILE | 0.152148 | 0.408873 | 0.473937 | — | — | — |
| max_element.test | COMPILE | 0.123480 | 0.314795 | 0.360142 | — | — | — |
| min_max.test | COMPILE | 0.104779 | 0.263490 | 0.308666 | — | — | — |
| multiset.test | COMPILE | 0.133079 | 0.354320 | 0.396263 | — | — | — |
| next.test | COMPILE | 0.102765 | 0.250491 | 0.293838 | — | — | — |
| no_has_xxx.test | COMPILE | 0.109984 | 0.272189 | 0.318586 | — | — | — |
| numeric_ops.test | COMPILE | 0.115760 | 0.304944 | 0.350881 | — | — | — |
| pair_view.test | COMPILE | 0.138063 | 0.356741 | 0.397986 | — | — | — |
| partition.test | COMPILE | 0.146703 | 0.385461 | 0.450108 | — | — | — |
| pop_front.test | COMPILE | 0.122350 | 0.312281 | 0.355534 | — | — | — |
| push_back.test | COMPILE | 0.108109 | 0.261387 | 0.309302 | — | — | — |
| push_front.test | COMPILE | 0.126605 | 0.317199 | 0.359921 | — | — | — |
| quote.test | COMPILE | 0.104617 | 0.252168 | 0.293072 | — | — | — |
| range_c.test | COMPILE | 0.130212 | 0.334872 | 0.375032 | — | — | — |
| remove.test | COMPILE | 0.137015 | 0.348158 | 0.394688 | — | — | — |
| remove_if.test | COMPILE | 0.138555 | 0.364567 | 0.412867 | — | — | — |
| replace.test | COMPILE | 0.147330 | 0.390418 | 0.437072 | — | — | — |
| replace_if.test | COMPILE | 0.150000 | 0.403968 | 0.449010 | — | — | — |
| reverse.test | COMPILE | 0.141113 | 0.365079 | 0.419888 | — | — | — |
| same_as.test | COMPILE | 0.111796 | 0.276444 | 0.314571 | — | — | — |
| set.test | COMPILE | 0.190658 | 0.521743 | 0.621392 | — | — | — |
| set_c.test | COMPILE | 0.140462 | 0.363850 | 0.425594 | — | — | — |
| single_view.test | COMPILE | 0.126614 | 0.328379 | 0.372048 | — | — | — |
| size.test | COMPILE | 0.120064 | 0.307697 | 0.351723 | — | — | — |
| size_t.test | RUN | 0.104830 | 0.289529 | 0.324091 | 0.001141 | 0.001295 | 0.001260 |
| sizeof.test | COMPILE | 0.096627 | 0.252233 | 0.280663 | — | — | — |
| sort.test | COMPILE | 0.160684 | 0.412284 | 0.469032 | — | — | — |
| stable_partition.test | COMPILE | 0.144725 | 0.391881 | 0.442264 | — | — | — |
| transform.test | COMPILE | 0.152327 | 0.419395 | 0.473484 | — | — | — |
| transform_view.test | COMPILE | 0.127805 | 0.338703 | 0.378851 | — | — | — |
| unique.test | COMPILE | 0.134702 | 0.351518 | 0.398230 | — | — | — |
| unpack_args.test | COMPILE | 0.125618 | 0.325098 | 0.372871 | — | — | — |
| upper_bound.test | COMPILE | 0.123818 | 0.320021 | 0.375192 | — | — | — |
| vector.test | COMPILE | 0.147366 | 0.384255 | 0.442095 | — | — | — |
| vector_c.test | COMPILE | 0.131256 | 0.324391 | 0.389105 | — | — | — |
| zip_view.test | COMPILE | 0.176409 | 0.495997 | 0.557601 | — | — | — |
| string.test | RUN | 0.296040 | 0.983711 | 0.839466 | 0.000974 | 0.000980 | 0.000829 |
| issue_69.test | RUN | 0.011893 | 0.036687 | 0.037319 | 0.000490 | 0.000623 | 0.001158 |
| issue_84.test | RUN | 0.028649 | 0.072180 | 0.070926 | 0.000369 | 0.000434 | 0.000850 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 0.985×, 1.028× | 1.002× |
| clang | 1.105× | 1.105×, 1.104× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000798s | 0.000799s | 0.000769s | byte equality observed |
| char.test | 10 | 0.000795s | 0.000791s | 0.000765s | byte equality observed |
| char_unsigned.test | 10 | 0.000779s | 0.000811s | 0.000785s | byte equality observed |
| for_each.test | 10 | 0.000798s | 0.000818s | 0.000790s | byte equality observed |
| int.test | 10 | 0.000778s | 0.000802s | 0.000765s | byte equality observed |
| integral_c.test | 10 | 0.000790s | 0.000806s | 0.000774s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000783s | 0.000770s | 0.000797s | byte equality observed |
| issue_69.test | 10 | 0.000358s | 0.000367s | 0.000741s | byte equality observed |
| issue_84.test | 10 | 0.000354s | 0.000362s | 0.000792s | byte equality observed |
| size_t.test | 10 | 0.000777s | 0.000786s | 0.000773s | byte equality observed |
| string.test | 10 | 0.000780s | 0.000794s | 0.000781s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
