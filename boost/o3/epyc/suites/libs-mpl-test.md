# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.480041 | 1.383217 | 1.567690 | — | — | — |
| largest_int.test | COMPILE | 0.176827 | 0.384916 | 0.533091 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020746 | 0.048819 | 0.055819 | — | — | — |
| template_arity.test | COMPILE | 0.177032 | 0.370486 | 0.539544 | — | — | — |
| is_seq.test | COMPILE | 0.005881 | 0.016106 | 0.033074 | — | — | — |
| token_equal.test | COMPILE | 0.005427 | 0.018018 | 0.033488 | — | — | — |
| advance.test | COMPILE | 0.191134 | 0.428299 | 0.628948 | — | — | — |
| always.test | COMPILE | 0.194158 | 0.443099 | 0.626484 | — | — | — |
| apply.test | COMPILE | 0.213151 | 0.435175 | 0.693736 | — | — | — |
| apply_wrap.test | COMPILE | 0.177399 | 0.386472 | 0.577134 | — | — | — |
| arithmetic.test | COMPILE | 0.195627 | 0.451828 | 0.619399 | — | — | — |
| as_sequence.test | COMPILE | 0.209424 | 0.492713 | 0.697011 | — | — | — |
| assert.test | COMPILE | 0.048929 | 0.096100 | 0.121125 | — | — | — |
| at.test | COMPILE | 0.206940 | 0.471879 | 0.689741 | — | — | — |
| back.test | COMPILE | 0.199408 | 0.454909 | 0.659853 | — | — | — |
| bind.test | COMPILE | 0.193960 | 0.442214 | 0.647239 | — | — | — |
| bitwise.test | COMPILE | 0.193524 | 0.444115 | 0.647276 | — | — | — |
| bool.test | RUN | 0.174306 | 0.389110 | 0.583410 | 0.001828 | 0.001976 | 0.001904 |
| comparison.test | COMPILE | 0.190965 | 0.432412 | 0.635485 | — | — | — |
| contains.test | COMPILE | 0.229648 | 0.537033 | 0.751875 | — | — | — |
| copy.test | COMPILE | 0.276702 | 0.643173 | 0.941661 | — | — | — |
| copy_if.test | COMPILE | 0.246831 | 0.563143 | 0.828708 | — | — | — |
| count.test | COMPILE | 0.234727 | 0.528671 | 0.789527 | — | — | — |
| count_if.test | COMPILE | 0.249514 | 0.561172 | 0.827213 | — | — | — |
| deque.test | COMPILE | 0.238094 | 0.543325 | 0.756769 | — | — | — |
| distance.test | COMPILE | 0.214858 | 0.485258 | 0.715596 | — | — | — |
| empty.test | COMPILE | 0.191327 | 0.425932 | 0.634798 | — | — | — |
| equal.test | COMPILE | 0.226806 | 0.517665 | 0.734541 | — | — | — |
| erase.test | COMPILE | 0.260586 | 0.596929 | 0.864864 | — | — | — |
| erase_range.test | COMPILE | 0.242267 | 0.552589 | 0.800296 | — | — | — |
| eval_if.test | COMPILE | 0.185696 | 0.415636 | 0.616820 | — | — | — |
| filter_view.test | COMPILE | 0.246239 | 0.567684 | 0.803266 | — | — | — |
| find.test | COMPILE | 0.236996 | 0.527632 | 0.789107 | — | — | — |
| find_if.test | COMPILE | 0.241858 | 0.562950 | 0.796157 | — | — | — |
| fold.test | COMPILE | 0.252083 | 0.566253 | 0.849958 | — | — | — |
| for_each.test | RUN | 0.371079 | 0.847869 | 1.340931 | 0.001868 | 0.001986 | 0.001883 |
| front.test | COMPILE | 0.199348 | 0.451799 | 0.673033 | — | — | — |
| get_tag_def.test | COMPILE | 0.179446 | 0.402994 | 0.601033 | — | — | — |
| has_xxx.test | COMPILE | 0.198340 | 0.443117 | 0.677973 | — | — | — |
| identity.test | COMPILE | 0.195013 | 0.442197 | 0.672692 | — | — | — |
| if.test | COMPILE | 0.180789 | 0.400901 | 0.611680 | — | — | — |
| index_of.test | COMPILE | 0.230905 | 0.509222 | 0.743601 | — | — | — |
| inherit.test | COMPILE | 0.188312 | 0.410145 | 0.609479 | — | — | — |
| insert.test | COMPILE | 0.257368 | 0.596115 | 0.860832 | — | — | — |
| insert_range.test | COMPILE | 0.355178 | 0.820927 | 1.289367 | — | — | — |
| int.test | RUN | 0.186385 | 0.439602 | 0.652029 | 0.001810 | 0.001802 | 0.001832 |
| char.test | RUN | 0.192306 | 0.441025 | 0.658070 | 0.001778 | 0.001598 | 0.001672 |
| char_unsigned.test | RUN | 0.194975 | 0.443469 | 0.644467 | 0.001794 | 0.002090 | 0.002046 |
| integral_c.test | RUN | 0.205781 | 0.566575 | 0.786890 | 0.001814 | 0.001941 | 0.002073 |
| integral_c_unsigned.test | RUN | 0.211658 | 0.565429 | 0.752736 | 0.001843 | 0.001970 | 0.002138 |
| is_placeholder.test | COMPILE | 0.171791 | 0.394050 | 0.611406 | — | — | — |
| is_sequence.test | COMPILE | 0.217848 | 0.476104 | 0.676009 | — | — | — |
| iterator_tags.test | COMPILE | 0.182177 | 0.405470 | 0.548693 | — | — | — |
| joint_view.test | COMPILE | 0.238112 | 0.544773 | 0.795565 | — | — | — |
| lambda.test | COMPILE | 0.222688 | 0.508841 | 0.746980 | — | — | — |
| lambda_args.test | COMPILE | 0.219530 | 0.494866 | 0.765921 | — | — | — |
| list.test | COMPILE | 0.223544 | 0.518365 | 0.734926 | — | — | — |
| list_c.test | COMPILE | 0.225605 | 0.479139 | 0.761269 | — | — | — |
| logical.test | COMPILE | 0.188075 | 0.383991 | 0.581531 | — | — | — |
| lower_bound.test | COMPILE | 0.229183 | 0.518862 | 0.750495 | — | — | — |
| map.test | COMPILE | 0.267958 | 0.650472 | 0.930145 | — | — | — |
| max_element.test | COMPILE | 0.222258 | 0.482604 | 0.713777 | — | — | — |
| min_max.test | COMPILE | 0.192882 | 0.425366 | 0.625859 | — | — | — |
| multiset.test | COMPILE | 0.233204 | 0.560321 | 0.792770 | — | — | — |
| next.test | COMPILE | 0.181145 | 0.403389 | 0.570417 | — | — | — |
| no_has_xxx.test | COMPILE | 0.195830 | 0.412212 | 0.628898 | — | — | — |
| numeric_ops.test | COMPILE | 0.216291 | 0.485336 | 0.696594 | — | — | — |
| pair_view.test | COMPILE | 0.240906 | 0.552135 | 0.796903 | — | — | — |
| partition.test | COMPILE | 0.265446 | 0.593740 | 0.881763 | — | — | — |
| pop_front.test | COMPILE | 0.213809 | 0.489178 | 0.708436 | — | — | — |
| push_back.test | COMPILE | 0.187803 | 0.413043 | 0.604325 | — | — | — |
| push_front.test | COMPILE | 0.215283 | 0.483867 | 0.706292 | — | — | — |
| quote.test | COMPILE | 0.184529 | 0.386187 | 0.584308 | — | — | — |
| range_c.test | COMPILE | 0.225363 | 0.536730 | 0.756065 | — | — | — |
| remove.test | COMPILE | 0.242005 | 0.554449 | 0.790429 | — | — | — |
| remove_if.test | COMPILE | 0.243409 | 0.549227 | 0.820880 | — | — | — |
| replace.test | COMPILE | 0.266360 | 0.603053 | 0.876604 | — | — | — |
| replace_if.test | COMPILE | 0.263851 | 0.639496 | 0.892080 | — | — | — |
| reverse.test | COMPILE | 0.257698 | 0.594971 | 0.855086 | — | — | — |
| same_as.test | COMPILE | 0.194800 | 0.419668 | 0.638101 | — | — | — |
| set.test | COMPILE | 0.338892 | 0.830539 | 1.247768 | — | — | — |
| set_c.test | COMPILE | 0.244829 | 0.553879 | 0.820135 | — | — | — |
| single_view.test | COMPILE | 0.225306 | 0.510469 | 0.773250 | — | — | — |
| size.test | COMPILE | 0.219470 | 0.496257 | 0.699599 | — | — | — |
| size_t.test | RUN | 0.184867 | 0.424430 | 0.627074 | 0.001911 | 0.001875 | 0.002088 |
| sizeof.test | COMPILE | 0.174481 | 0.371898 | 0.574439 | — | — | — |
| sort.test | COMPILE | 0.277624 | 0.639302 | 0.939407 | — | — | — |
| stable_partition.test | COMPILE | 0.262620 | 0.608247 | 0.834011 | — | — | — |
| transform.test | COMPILE | 0.279297 | 0.646173 | 0.945336 | — | — | — |
| transform_view.test | COMPILE | 0.228355 | 0.526707 | 0.758007 | — | — | — |
| unique.test | COMPILE | 0.239013 | 0.541586 | 0.790392 | — | — | — |
| unpack_args.test | COMPILE | 0.225149 | 0.507225 | 0.741954 | — | — | — |
| upper_bound.test | COMPILE | 0.227167 | 0.509603 | 0.753832 | — | — | — |
| vector.test | COMPILE | 0.259995 | 0.625161 | 0.888812 | — | — | — |
| vector_c.test | COMPILE | 0.227853 | 0.496757 | 0.800341 | — | — | — |
| zip_view.test | COMPILE | 0.321612 | 0.769318 | 1.085536 | — | — | — |
| string.test | RUN | 0.431656 | 1.381130 | 1.403983 | 0.001369 | 0.001613 | 0.001534 |
| issue_69.test | RUN | 0.023432 | 0.063996 | 0.068048 | 0.000880 | 0.000778 | 0.002092 |
| issue_84.test | RUN | 0.048722 | 0.111164 | 0.136034 | 0.000638 | 0.000592 | 0.001414 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.006×, 1.001× | 0.991× |
| clang | 1.102× | 1.090×, 1.115× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 5 | 0.001182s | 0.001224s | 0.001172s | byte equality observed |
| char.test | 10 | 0.001186s | 0.001180s | 0.001217s | byte equality observed |
| char_unsigned.test | 10 | 0.001203s | 0.001176s | 0.001167s | byte equality observed |
| for_each.test | 10 | 0.001202s | 0.001200s | 0.001199s | byte equality observed |
| int.test | 10 | 0.001170s | 0.001173s | 0.001227s | byte equality observed |
| integral_c.test | 10 | 0.001164s | 0.001208s | 0.001225s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001215s | 0.001184s | 0.001196s | byte equality observed |
| issue_69.test | 10 | 0.000573s | 0.000596s | 0.001177s | byte equality observed |
| issue_84.test | 10 | 0.000578s | 0.000582s | 0.001125s | byte equality observed |
| size_t.test | 10 | 0.001210s | 0.001174s | 0.001168s | byte equality observed |
| string.test | 10 | 0.001162s | 0.001166s | 0.001194s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
