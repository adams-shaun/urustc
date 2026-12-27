# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.312367 | 0.895032 | 0.847215 | — | — | — |
| largest_int.test | COMPILE | 0.107492 | 0.259198 | 0.286363 | — | — | — |
| msvc_is_class.test | COMPILE | 0.013072 | 0.032072 | 0.037213 | — | — | — |
| template_arity.test | COMPILE | 0.111390 | 0.256221 | 0.284534 | — | — | — |
| is_seq.test | COMPILE | 0.004201 | 0.011640 | 0.022276 | — | — | — |
| token_equal.test | COMPILE | 0.004204 | 0.011585 | 0.023412 | — | — | — |
| advance.test | COMPILE | 0.121648 | 0.282926 | 0.343243 | — | — | — |
| always.test | COMPILE | 0.123709 | 0.289021 | 0.346850 | — | — | — |
| apply.test | COMPILE | 0.133232 | 0.303910 | 0.357352 | — | — | — |
| apply_wrap.test | COMPILE | 0.111020 | 0.257022 | 0.303203 | — | — | — |
| arithmetic.test | COMPILE | 0.121158 | 0.291772 | 0.330914 | — | — | — |
| as_sequence.test | COMPILE | 0.128429 | 0.314216 | 0.354636 | — | — | — |
| assert.test | COMPILE | 0.029795 | 0.059348 | 0.070150 | — | — | — |
| at.test | COMPILE | 0.129815 | 0.310099 | 0.357216 | — | — | — |
| back.test | COMPILE | 0.125915 | 0.299703 | 0.337550 | — | — | — |
| bind.test | COMPILE | 0.120514 | 0.281889 | 0.322793 | — | — | — |
| bitwise.test | COMPILE | 0.122949 | 0.286143 | 0.339662 | — | — | — |
| bool.test | RUN | 0.112795 | 0.252693 | 0.303437 | 0.001328 | 0.001308 | 0.001113 |
| comparison.test | COMPILE | 0.122247 | 0.285612 | 0.325919 | — | — | — |
| contains.test | COMPILE | 0.143960 | 0.343520 | 0.396625 | — | — | — |
| copy.test | COMPILE | 0.173012 | 0.410630 | 0.489458 | — | — | — |
| copy_if.test | COMPILE | 0.153729 | 0.363830 | 0.439630 | — | — | — |
| count.test | COMPILE | 0.142636 | 0.340113 | 0.414900 | — | — | — |
| count_if.test | COMPILE | 0.154550 | 0.354732 | 0.434144 | — | — | — |
| deque.test | COMPILE | 0.144343 | 0.348481 | 0.419555 | — | — | — |
| distance.test | COMPILE | 0.132313 | 0.320570 | 0.378084 | — | — | — |
| empty.test | COMPILE | 0.117034 | 0.284330 | 0.325654 | — | — | — |
| equal.test | COMPILE | 0.138581 | 0.327889 | 0.377251 | — | — | — |
| erase.test | COMPILE | 0.161693 | 0.387017 | 0.446733 | — | — | — |
| erase_range.test | COMPILE | 0.151527 | 0.372957 | 0.414514 | — | — | — |
| eval_if.test | COMPILE | 0.111462 | 0.264661 | 0.304659 | — | — | — |
| filter_view.test | COMPILE | 0.148604 | 0.363432 | 0.411687 | — | — | — |
| find.test | COMPILE | 0.144846 | 0.355576 | 0.407570 | — | — | — |
| find_if.test | COMPILE | 0.148544 | 0.362205 | 0.418814 | — | — | — |
| fold.test | COMPILE | 0.156379 | 0.373715 | 0.447456 | — | — | — |
| for_each.test | RUN | 0.230099 | 0.541594 | 0.699049 | 0.001425 | 0.001414 | 0.001150 |
| front.test | COMPILE | 0.122981 | 0.295561 | 0.350751 | — | — | — |
| get_tag_def.test | COMPILE | 0.109395 | 0.253566 | 0.306368 | — | — | — |
| has_xxx.test | COMPILE | 0.119796 | 0.279068 | 0.347381 | — | — | — |
| identity.test | COMPILE | 0.124605 | 0.293213 | 0.346868 | — | — | — |
| if.test | COMPILE | 0.112505 | 0.260250 | 0.310488 | — | — | — |
| index_of.test | COMPILE | 0.143815 | 0.331030 | 0.394579 | — | — | — |
| inherit.test | COMPILE | 0.116599 | 0.267760 | 0.317883 | — | — | — |
| insert.test | COMPILE | 0.166610 | 0.395409 | 0.464067 | — | — | — |
| insert_range.test | COMPILE | 0.223110 | 0.534927 | 0.661775 | — | — | — |
| int.test | RUN | 0.119573 | 0.285441 | 0.335770 | 0.001321 | 0.001202 | 0.001350 |
| char.test | RUN | 0.117399 | 0.281673 | 0.334726 | 0.001383 | 0.001288 | 0.001281 |
| char_unsigned.test | RUN | 0.118288 | 0.286614 | 0.338322 | 0.001227 | 0.001560 | 0.001346 |
| integral_c.test | RUN | 0.130333 | 0.370595 | 0.422293 | 0.001337 | 0.001518 | 0.001404 |
| integral_c_unsigned.test | RUN | 0.134961 | 0.368305 | 0.410688 | 0.001179 | 0.001369 | 0.001187 |
| is_placeholder.test | COMPILE | 0.110186 | 0.255875 | 0.310900 | — | — | — |
| is_sequence.test | COMPILE | 0.136107 | 0.324160 | 0.373488 | — | — | — |
| iterator_tags.test | COMPILE | 0.114157 | 0.275504 | 0.315901 | — | — | — |
| joint_view.test | COMPILE | 0.149869 | 0.369107 | 0.432785 | — | — | — |
| lambda.test | COMPILE | 0.137698 | 0.335442 | 0.393911 | — | — | — |
| lambda_args.test | COMPILE | 0.135352 | 0.319427 | 0.408463 | — | — | — |
| list.test | COMPILE | 0.139917 | 0.339304 | 0.397985 | — | — | — |
| list_c.test | COMPILE | 0.135805 | 0.328460 | 0.400896 | — | — | — |
| logical.test | COMPILE | 0.112317 | 0.267433 | 0.302417 | — | — | — |
| lower_bound.test | COMPILE | 0.145196 | 0.340034 | 0.390613 | — | — | — |
| map.test | COMPILE | 0.168303 | 0.428539 | 0.488392 | — | — | — |
| max_element.test | COMPILE | 0.136793 | 0.322233 | 0.388734 | — | — | — |
| min_max.test | COMPILE | 0.117712 | 0.275232 | 0.328985 | — | — | — |
| multiset.test | COMPILE | 0.148076 | 0.361478 | 0.410843 | — | — | — |
| next.test | COMPILE | 0.110971 | 0.262624 | 0.306843 | — | — | — |
| no_has_xxx.test | COMPILE | 0.120381 | 0.283532 | 0.336001 | — | — | — |
| numeric_ops.test | COMPILE | 0.132495 | 0.320596 | 0.365863 | — | — | — |
| pair_view.test | COMPILE | 0.151499 | 0.363865 | 0.422368 | — | — | — |
| partition.test | COMPILE | 0.163409 | 0.395944 | 0.469559 | — | — | — |
| pop_front.test | COMPILE | 0.133521 | 0.324316 | 0.371971 | — | — | — |
| push_back.test | COMPILE | 0.114824 | 0.270318 | 0.321149 | — | — | — |
| push_front.test | COMPILE | 0.133973 | 0.331029 | 0.378282 | — | — | — |
| quote.test | COMPILE | 0.113667 | 0.267985 | 0.313416 | — | — | — |
| range_c.test | COMPILE | 0.139736 | 0.345736 | 0.399004 | — | — | — |
| remove.test | COMPILE | 0.145657 | 0.362010 | 0.411752 | — | — | — |
| remove_if.test | COMPILE | 0.154844 | 0.382481 | 0.447079 | — | — | — |
| replace.test | COMPILE | 0.167539 | 0.414584 | 0.463751 | — | — | — |
| replace_if.test | COMPILE | 0.163524 | 0.416694 | 0.468501 | — | — | — |
| reverse.test | COMPILE | 0.156273 | 0.385436 | 0.443161 | — | — | — |
| same_as.test | COMPILE | 0.124511 | 0.276170 | 0.333522 | — | — | — |
| set.test | COMPILE | 0.209633 | 0.537367 | 0.660102 | — | — | — |
| set_c.test | COMPILE | 0.154543 | 0.371467 | 0.444450 | — | — | — |
| single_view.test | COMPILE | 0.139910 | 0.349839 | 0.397657 | — | — | — |
| size.test | COMPILE | 0.135316 | 0.333235 | 0.368901 | — | — | — |
| size_t.test | RUN | 0.120748 | 0.298582 | 0.340153 | 0.001240 | 0.001385 | 0.001139 |
| sizeof.test | COMPILE | 0.111081 | 0.259279 | 0.296217 | — | — | — |
| sort.test | COMPILE | 0.177261 | 0.429685 | 0.499281 | — | — | — |
| stable_partition.test | COMPILE | 0.162635 | 0.404998 | 0.468522 | — | — | — |
| transform.test | COMPILE | 0.174070 | 0.428613 | 0.498543 | — | — | — |
| transform_view.test | COMPILE | 0.143287 | 0.343810 | 0.402049 | — | — | — |
| unique.test | COMPILE | 0.150187 | 0.350499 | 0.414029 | — | — | — |
| unpack_args.test | COMPILE | 0.139012 | 0.336315 | 0.377996 | — | — | — |
| upper_bound.test | COMPILE | 0.142781 | 0.337934 | 0.385542 | — | — | — |
| vector.test | COMPILE | 0.161654 | 0.402841 | 0.457410 | — | — | — |
| vector_c.test | COMPILE | 0.145074 | 0.334288 | 0.407055 | — | — | — |
| zip_view.test | COMPILE | 0.202845 | 0.499872 | 0.578288 | — | — | — |
| string.test | RUN | 0.301491 | 1.004184 | 0.921391 | 0.000910 | 0.000953 | 0.000922 |
| issue_69.test | RUN | 0.013711 | 0.038876 | 0.041304 | 0.000460 | 0.000511 | 0.001284 |
| issue_84.test | RUN | 0.033266 | 0.074713 | 0.076217 | 0.000388 | 0.000428 | 0.000909 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.988×, 0.995× | 1.016× |
| clang | 1.095× | 1.121×, 1.070× | 1.020× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000815s | 0.000806s | 0.000819s | byte equality observed |
| char.test | 10 | 0.000797s | 0.000812s | 0.000804s | byte equality observed |
| char_unsigned.test | 10 | 0.000811s | 0.000806s | 0.000800s | byte equality observed |
| for_each.test | 10 | 0.000821s | 0.000823s | 0.000807s | byte equality observed |
| int.test | 10 | 0.000808s | 0.000812s | 0.000788s | byte equality observed |
| integral_c.test | 10 | 0.000820s | 0.000773s | 0.000818s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000819s | 0.000801s | 0.000804s | byte equality observed |
| issue_69.test | 10 | 0.000369s | 0.000376s | 0.000776s | byte equality observed |
| issue_84.test | 10 | 0.000372s | 0.000369s | 0.000786s | byte equality observed |
| size_t.test | 10 | 0.000811s | 0.000802s | 0.000793s | byte equality observed |
| string.test | 10 | 0.000817s | 0.000787s | 0.000794s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
