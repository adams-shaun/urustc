# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.415062 | 1.250101 | 1.132776 | — | — | — |
| largest_int.test | COMPILE | 0.142356 | 0.337713 | 0.412902 | — | — | — |
| msvc_is_class.test | COMPILE | 0.017030 | 0.043851 | 0.044523 | — | — | — |
| template_arity.test | COMPILE | 0.141609 | 0.327234 | 0.405962 | — | — | — |
| is_seq.test | COMPILE | 0.005313 | 0.015163 | 0.027928 | — | — | — |
| token_equal.test | COMPILE | 0.005368 | 0.015641 | 0.027695 | — | — | — |
| advance.test | COMPILE | 0.157314 | 0.380498 | 0.439126 | — | — | — |
| always.test | COMPILE | 0.158909 | 0.377198 | 0.449955 | — | — | — |
| apply.test | COMPILE | 0.171878 | 0.412971 | 0.480224 | — | — | — |
| apply_wrap.test | COMPILE | 0.147668 | 0.350567 | 0.408612 | — | — | — |
| arithmetic.test | COMPILE | 0.160154 | 0.391788 | 0.456583 | — | — | — |
| as_sequence.test | COMPILE | 0.171582 | 0.431902 | 0.472535 | — | — | — |
| assert.test | COMPILE | 0.039018 | 0.080440 | 0.089142 | — | — | — |
| at.test | COMPILE | 0.170882 | 0.421191 | 0.484035 | — | — | — |
| back.test | COMPILE | 0.162676 | 0.398778 | 0.458102 | — | — | — |
| bind.test | COMPILE | 0.159097 | 0.387430 | 0.442808 | — | — | — |
| bitwise.test | COMPILE | 0.161753 | 0.392689 | 0.457677 | — | — | — |
| bool.test | RUN | 0.147322 | 0.345786 | 0.405505 | 0.001624 | 0.001804 | 0.001714 |
| comparison.test | COMPILE | 0.161285 | 0.384591 | 0.446618 | — | — | — |
| contains.test | COMPILE | 0.189489 | 0.477519 | 0.535816 | — | — | — |
| copy.test | COMPILE | 0.229141 | 0.570534 | 0.666296 | — | — | — |
| copy_if.test | COMPILE | 0.203300 | 0.507438 | 0.589162 | — | — | — |
| count.test | COMPILE | 0.193571 | 0.474542 | 0.556962 | — | — | — |
| count_if.test | COMPILE | 0.206674 | 0.496457 | 0.578816 | — | — | — |
| deque.test | COMPILE | 0.191533 | 0.480367 | 0.552499 | — | — | — |
| distance.test | COMPILE | 0.180018 | 0.432263 | 0.515059 | — | — | — |
| empty.test | COMPILE | 0.157033 | 0.388815 | 0.447930 | — | — | — |
| equal.test | COMPILE | 0.183240 | 0.458294 | 0.525004 | — | — | — |
| erase.test | COMPILE | 0.213429 | 0.524835 | 0.611430 | — | — | — |
| erase_range.test | COMPILE | 0.199653 | 0.499520 | 0.574203 | — | — | — |
| eval_if.test | COMPILE | 0.153009 | 0.347747 | 0.426729 | — | — | — |
| filter_view.test | COMPILE | 0.203244 | 0.496696 | 0.571859 | — | — | — |
| find.test | COMPILE | 0.189125 | 0.473369 | 0.548827 | — | — | — |
| find_if.test | COMPILE | 0.204230 | 0.489342 | 0.568894 | — | — | — |
| fold.test | COMPILE | 0.209007 | 0.507625 | 0.603543 | — | — | — |
| for_each.test | RUN | 0.306974 | 0.737511 | 0.911947 | 0.001604 | 0.001756 | 0.001715 |
| front.test | COMPILE | 0.164917 | 0.402267 | 0.460477 | — | — | — |
| get_tag_def.test | COMPILE | 0.147908 | 0.352168 | 0.411343 | — | — | — |
| has_xxx.test | COMPILE | 0.160269 | 0.363090 | 0.454667 | — | — | — |
| identity.test | COMPILE | 0.167005 | 0.393724 | 0.456524 | — | — | — |
| if.test | COMPILE | 0.146845 | 0.343836 | 0.396063 | — | — | — |
| index_of.test | COMPILE | 0.186015 | 0.450607 | 0.523276 | — | — | — |
| inherit.test | COMPILE | 0.152689 | 0.355362 | 0.421491 | — | — | — |
| insert.test | COMPILE | 0.215020 | 0.541981 | 0.633175 | — | — | — |
| insert_range.test | COMPILE | 0.289940 | 0.731285 | 0.883356 | — | — | — |
| int.test | RUN | 0.153456 | 0.388498 | 0.455905 | 0.001954 | 0.001561 | 0.001494 |
| char.test | RUN | 0.155485 | 0.400460 | 0.449868 | 0.001530 | 0.001527 | 0.001629 |
| char_unsigned.test | RUN | 0.155090 | 0.390052 | 0.445076 | 0.001649 | 0.001855 | 0.001734 |
| integral_c.test | RUN | 0.172311 | 0.495303 | 0.565970 | 0.001730 | 0.001747 | 0.001692 |
| integral_c_unsigned.test | RUN | 0.174244 | 0.493624 | 0.558157 | 0.001697 | 0.001685 | 0.001544 |
| is_placeholder.test | COMPILE | 0.147063 | 0.353574 | 0.397333 | — | — | — |
| is_sequence.test | COMPILE | 0.175026 | 0.434330 | 0.500811 | — | — | — |
| iterator_tags.test | COMPILE | 0.154697 | 0.363891 | 0.432037 | — | — | — |
| joint_view.test | COMPILE | 0.200173 | 0.485930 | 0.569518 | — | — | — |
| lambda.test | COMPILE | 0.183022 | 0.446592 | 0.530034 | — | — | — |
| lambda_args.test | COMPILE | 0.174414 | 0.434146 | 0.519909 | — | — | — |
| list.test | COMPILE | 0.181629 | 0.453569 | 0.523727 | — | — | — |
| list_c.test | COMPILE | 0.183616 | 0.435854 | 0.535849 | — | — | — |
| logical.test | COMPILE | 0.143697 | 0.348038 | 0.421466 | — | — | — |
| lower_bound.test | COMPILE | 0.191124 | 0.463330 | 0.522711 | — | — | — |
| map.test | COMPILE | 0.215550 | 0.577746 | 0.663237 | — | — | — |
| max_element.test | COMPILE | 0.177917 | 0.429426 | 0.508239 | — | — | — |
| min_max.test | COMPILE | 0.156420 | 0.373354 | 0.439275 | — | — | — |
| multiset.test | COMPILE | 0.188102 | 0.500378 | 0.553812 | — | — | — |
| next.test | COMPILE | 0.148313 | 0.358334 | 0.412760 | — | — | — |
| no_has_xxx.test | COMPILE | 0.159506 | 0.368126 | 0.459107 | — | — | — |
| numeric_ops.test | COMPILE | 0.172744 | 0.432429 | 0.498152 | — | — | — |
| pair_view.test | COMPILE | 0.201055 | 0.480539 | 0.559400 | — | — | — |
| partition.test | COMPILE | 0.213294 | 0.535756 | 0.627108 | — | — | — |
| pop_front.test | COMPILE | 0.176471 | 0.437119 | 0.505188 | — | — | — |
| push_back.test | COMPILE | 0.149015 | 0.366333 | 0.429824 | — | — | — |
| push_front.test | COMPILE | 0.177378 | 0.442468 | 0.501863 | — | — | — |
| quote.test | COMPILE | 0.147510 | 0.352190 | 0.413644 | — | — | — |
| range_c.test | COMPILE | 0.187090 | 0.462001 | 0.533977 | — | — | — |
| remove.test | COMPILE | 0.192675 | 0.483375 | 0.558060 | — | — | — |
| remove_if.test | COMPILE | 0.200293 | 0.507999 | 0.581575 | — | — | — |
| replace.test | COMPILE | 0.215208 | 0.555365 | 0.623367 | — | — | — |
| replace_if.test | COMPILE | 0.219720 | 0.541613 | 0.629675 | — | — | — |
| reverse.test | COMPILE | 0.205950 | 0.502326 | 0.596231 | — | — | — |
| same_as.test | COMPILE | 0.159523 | 0.373339 | 0.443043 | — | — | — |
| set.test | COMPILE | 0.269647 | 0.745109 | 0.876639 | — | — | — |
| set_c.test | COMPILE | 0.200621 | 0.500396 | 0.597303 | — | — | — |
| single_view.test | COMPILE | 0.187317 | 0.454833 | 0.526191 | — | — | — |
| size.test | COMPILE | 0.172278 | 0.435623 | 0.497822 | — | — | — |
| size_t.test | RUN | 0.156806 | 0.406344 | 0.455185 | 0.001709 | 0.001633 | 0.001702 |
| sizeof.test | COMPILE | 0.143488 | 0.351979 | 0.395158 | — | — | — |
| sort.test | COMPILE | 0.227561 | 0.575821 | 0.663184 | — | — | — |
| stable_partition.test | COMPILE | 0.213596 | 0.543926 | 0.614128 | — | — | — |
| transform.test | COMPILE | 0.226737 | 0.590673 | 0.680544 | — | — | — |
| transform_view.test | COMPILE | 0.184592 | 0.470336 | 0.531782 | — | — | — |
| unique.test | COMPILE | 0.199612 | 0.492358 | 0.559088 | — | — | — |
| unpack_args.test | COMPILE | 0.183353 | 0.454391 | 0.516124 | — | — | — |
| upper_bound.test | COMPILE | 0.186702 | 0.457112 | 0.526941 | — | — | — |
| vector.test | COMPILE | 0.209951 | 0.554921 | 0.623538 | — | — | — |
| vector_c.test | COMPILE | 0.187779 | 0.448947 | 0.555577 | — | — | — |
| zip_view.test | COMPILE | 0.262197 | 0.683621 | 0.773803 | — | — | — |
| string.test | RUN | 0.387368 | 1.293172 | 1.144472 | 0.001220 | 0.001234 | 0.001186 |
| issue_69.test | RUN | 0.018820 | 0.049911 | 0.051585 | 0.000722 | 0.000801 | 0.001576 |
| issue_84.test | RUN | 0.043886 | 0.101861 | 0.099133 | 0.000578 | 0.000602 | 0.001197 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.013×, 0.997× | 1.005× |
| clang | 1.093× | 1.087×, 1.099× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001027s | 0.001042s | 0.001031s | byte equality observed |
| char.test | 10 | 0.001049s | 0.001035s | 0.001016s | byte equality observed |
| char_unsigned.test | 10 | 0.001037s | 0.001047s | 0.001029s | byte equality observed |
| for_each.test | 10 | 0.001018s | 0.001049s | 0.001034s | byte equality observed |
| int.test | 10 | 0.001035s | 0.001040s | 0.001031s | byte equality observed |
| integral_c.test | 10 | 0.001026s | 0.001022s | 0.001014s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001038s | 0.001040s | 0.001036s | byte equality observed |
| issue_69.test | 10 | 0.000485s | 0.000483s | 0.001009s | byte equality observed |
| issue_84.test | 10 | 0.000472s | 0.000474s | 0.001028s | byte equality observed |
| size_t.test | 10 | 0.001039s | 0.001054s | 0.001034s | byte equality observed |
| string.test | 10 | 0.001045s | 0.001061s | 0.001011s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
