# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.281679 | 0.855951 | 0.853018 | — | — | — |
| largest_int.test | COMPILE | 0.103640 | 0.244449 | 0.297983 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011896 | 0.029395 | 0.033787 | — | — | — |
| template_arity.test | COMPILE | 0.101985 | 0.243539 | 0.284837 | — | — | — |
| is_seq.test | COMPILE | 0.003835 | 0.010862 | 0.024722 | — | — | — |
| token_equal.test | COMPILE | 0.003751 | 0.010673 | 0.024333 | — | — | — |
| advance.test | COMPILE | 0.110400 | 0.266265 | 0.321634 | — | — | — |
| always.test | COMPILE | 0.111800 | 0.277397 | 0.338005 | — | — | — |
| apply.test | COMPILE | 0.120926 | 0.285044 | 0.354084 | — | — | — |
| apply_wrap.test | COMPILE | 0.105937 | 0.240123 | 0.321378 | — | — | — |
| arithmetic.test | COMPILE | 0.114371 | 0.276470 | 0.353734 | — | — | — |
| as_sequence.test | COMPILE | 0.122784 | 0.300316 | 0.372945 | — | — | — |
| assert.test | COMPILE | 0.029026 | 0.057209 | 0.071046 | — | — | — |
| at.test | COMPILE | 0.122174 | 0.290106 | 0.368029 | — | — | — |
| back.test | COMPILE | 0.114423 | 0.282984 | 0.350687 | — | — | — |
| bind.test | COMPILE | 0.111198 | 0.273661 | 0.342305 | — | — | — |
| bitwise.test | COMPILE | 0.112611 | 0.272411 | 0.357820 | — | — | — |
| bool.test | RUN | 0.103208 | 0.242906 | 0.334545 | 0.001267 | 0.001176 | 0.001230 |
| comparison.test | COMPILE | 0.111622 | 0.274787 | 0.358844 | — | — | — |
| contains.test | COMPILE | 0.136927 | 0.336072 | 0.411435 | — | — | — |
| copy.test | COMPILE | 0.160586 | 0.398409 | 0.495241 | — | — | — |
| copy_if.test | COMPILE | 0.143161 | 0.357092 | 0.431110 | — | — | — |
| count.test | COMPILE | 0.140866 | 0.325991 | 0.398500 | — | — | — |
| count_if.test | COMPILE | 0.140279 | 0.349567 | 0.427962 | — | — | — |
| deque.test | COMPILE | 0.138929 | 0.333900 | 0.398525 | — | — | — |
| distance.test | COMPILE | 0.124246 | 0.302247 | 0.380449 | — | — | — |
| empty.test | COMPILE | 0.109123 | 0.271870 | 0.336437 | — | — | — |
| equal.test | COMPILE | 0.132868 | 0.311286 | 0.379839 | — | — | — |
| erase.test | COMPILE | 0.149377 | 0.374014 | 0.453687 | — | — | — |
| erase_range.test | COMPILE | 0.138586 | 0.344245 | 0.432046 | — | — | — |
| eval_if.test | COMPILE | 0.104804 | 0.254721 | 0.314895 | — | — | — |
| filter_view.test | COMPILE | 0.136043 | 0.351828 | 0.416199 | — | — | — |
| find.test | COMPILE | 0.138629 | 0.334879 | 0.406952 | — | — | — |
| find_if.test | COMPILE | 0.142067 | 0.350344 | 0.421865 | — | — | — |
| fold.test | COMPILE | 0.152999 | 0.352829 | 0.450120 | — | — | — |
| for_each.test | RUN | 0.213969 | 0.531526 | 0.677301 | 0.001215 | 0.001203 | 0.001195 |
| front.test | COMPILE | 0.117483 | 0.285077 | 0.347742 | — | — | — |
| get_tag_def.test | COMPILE | 0.102029 | 0.246740 | 0.304601 | — | — | — |
| has_xxx.test | COMPILE | 0.110701 | 0.269726 | 0.342777 | — | — | — |
| identity.test | COMPILE | 0.119030 | 0.282849 | 0.329277 | — | — | — |
| if.test | COMPILE | 0.105406 | 0.248700 | 0.291431 | — | — | — |
| index_of.test | COMPILE | 0.130536 | 0.324346 | 0.383468 | — | — | — |
| inherit.test | COMPILE | 0.102827 | 0.251657 | 0.307892 | — | — | — |
| insert.test | COMPILE | 0.155660 | 0.379795 | 0.458775 | — | — | — |
| insert_range.test | COMPILE | 0.204849 | 0.507201 | 0.657200 | — | — | — |
| int.test | RUN | 0.108141 | 0.264707 | 0.325536 | 0.001286 | 0.001298 | 0.001092 |
| char.test | RUN | 0.110913 | 0.261129 | 0.331797 | 0.001216 | 0.001181 | 0.001116 |
| char_unsigned.test | RUN | 0.112040 | 0.275897 | 0.328177 | 0.001113 | 0.001437 | 0.001223 |
| integral_c.test | RUN | 0.123917 | 0.349480 | 0.407892 | 0.001314 | 0.001465 | 0.001354 |
| integral_c_unsigned.test | RUN | 0.122840 | 0.362032 | 0.410057 | 0.001307 | 0.001176 | 0.001283 |
| is_placeholder.test | COMPILE | 0.098815 | 0.245609 | 0.291364 | — | — | — |
| is_sequence.test | COMPILE | 0.123983 | 0.305029 | 0.364410 | — | — | — |
| iterator_tags.test | COMPILE | 0.108707 | 0.258790 | 0.316793 | — | — | — |
| joint_view.test | COMPILE | 0.140024 | 0.345234 | 0.427359 | — | — | — |
| lambda.test | COMPILE | 0.129979 | 0.320412 | 0.398713 | — | — | — |
| lambda_args.test | COMPILE | 0.124086 | 0.300909 | 0.382631 | — | — | — |
| list.test | COMPILE | 0.127251 | 0.316860 | 0.387372 | — | — | — |
| list_c.test | COMPILE | 0.126556 | 0.313296 | 0.396691 | — | — | — |
| logical.test | COMPILE | 0.100236 | 0.251737 | 0.297863 | — | — | — |
| lower_bound.test | COMPILE | 0.137679 | 0.324995 | 0.393379 | — | — | — |
| map.test | COMPILE | 0.164075 | 0.404669 | 0.490282 | — | — | — |
| max_element.test | COMPILE | 0.130007 | 0.301937 | 0.370300 | — | — | — |
| min_max.test | COMPILE | 0.110534 | 0.264577 | 0.320904 | — | — | — |
| multiset.test | COMPILE | 0.135598 | 0.344524 | 0.413437 | — | — | — |
| next.test | COMPILE | 0.102950 | 0.247694 | 0.306905 | — | — | — |
| no_has_xxx.test | COMPILE | 0.113000 | 0.264449 | 0.338558 | — | — | — |
| numeric_ops.test | COMPILE | 0.126452 | 0.302999 | 0.368603 | — | — | — |
| pair_view.test | COMPILE | 0.138337 | 0.346277 | 0.430843 | — | — | — |
| partition.test | COMPILE | 0.151871 | 0.378409 | 0.469546 | — | — | — |
| pop_front.test | COMPILE | 0.125485 | 0.306074 | 0.377493 | — | — | — |
| push_back.test | COMPILE | 0.107483 | 0.255057 | 0.319775 | — | — | — |
| push_front.test | COMPILE | 0.124449 | 0.314464 | 0.385022 | — | — | — |
| quote.test | COMPILE | 0.107404 | 0.254912 | 0.307502 | — | — | — |
| range_c.test | COMPILE | 0.130680 | 0.327101 | 0.395701 | — | — | — |
| remove.test | COMPILE | 0.139168 | 0.344931 | 0.416161 | — | — | — |
| remove_if.test | COMPILE | 0.132281 | 0.364211 | 0.439767 | — | — | — |
| replace.test | COMPILE | 0.150396 | 0.394362 | 0.459687 | — | — | — |
| replace_if.test | COMPILE | 0.150515 | 0.385157 | 0.466203 | — | — | — |
| reverse.test | COMPILE | 0.145421 | 0.356311 | 0.445864 | — | — | — |
| same_as.test | COMPILE | 0.116629 | 0.274690 | 0.342807 | — | — | — |
| set.test | COMPILE | 0.197758 | 0.522314 | 0.651503 | — | — | — |
| set_c.test | COMPILE | 0.149741 | 0.349834 | 0.441025 | — | — | — |
| single_view.test | COMPILE | 0.137215 | 0.323295 | 0.391667 | — | — | — |
| size.test | COMPILE | 0.127020 | 0.305794 | 0.367268 | — | — | — |
| size_t.test | RUN | 0.108396 | 0.282228 | 0.338302 | 0.001090 | 0.001303 | 0.001229 |
| sizeof.test | COMPILE | 0.100885 | 0.246953 | 0.296672 | — | — | — |
| sort.test | COMPILE | 0.159483 | 0.408799 | 0.490218 | — | — | — |
| stable_partition.test | COMPILE | 0.154642 | 0.380706 | 0.466082 | — | — | — |
| transform.test | COMPILE | 0.157218 | 0.413425 | 0.491373 | — | — | — |
| transform_view.test | COMPILE | 0.133333 | 0.324824 | 0.393850 | — | — | — |
| unique.test | COMPILE | 0.141484 | 0.338041 | 0.407475 | — | — | — |
| unpack_args.test | COMPILE | 0.128971 | 0.316735 | 0.381559 | — | — | — |
| upper_bound.test | COMPILE | 0.130414 | 0.328292 | 0.392706 | — | — | — |
| vector.test | COMPILE | 0.150001 | 0.380276 | 0.472502 | — | — | — |
| vector_c.test | COMPILE | 0.134594 | 0.320151 | 0.408356 | — | — | — |
| zip_view.test | COMPILE | 0.185983 | 0.472958 | 0.591777 | — | — | — |
| string.test | RUN | 0.282050 | 0.950170 | 0.904984 | 0.000961 | 0.000995 | 0.000919 |
| issue_69.test | RUN | 0.011799 | 0.035340 | 0.040658 | 0.000575 | 0.000530 | 0.001149 |
| issue_84.test | RUN | 0.029847 | 0.071101 | 0.073362 | 0.000428 | 0.000405 | 0.000897 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.998×, 0.976× | 1.006× |
| clang | 1.124× | 1.144×, 1.103× | 1.024× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000810s | 0.000810s | 0.000827s | byte equality observed |
| char.test | 10 | 0.000811s | 0.000817s | 0.000812s | byte equality observed |
| char_unsigned.test | 10 | 0.000797s | 0.000840s | 0.000822s | byte equality observed |
| for_each.test | 10 | 0.000833s | 0.000804s | 0.000822s | byte equality observed |
| int.test | 10 | 0.000803s | 0.000815s | 0.000817s | byte equality observed |
| integral_c.test | 10 | 0.000818s | 0.000816s | 0.000837s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000825s | 0.000822s | 0.000834s | byte equality observed |
| issue_69.test | 10 | 0.000382s | 0.000370s | 0.000814s | byte equality observed |
| issue_84.test | 10 | 0.000373s | 0.000380s | 0.000803s | byte equality observed |
| size_t.test | 10 | 0.000820s | 0.000817s | 0.000846s | byte equality observed |
| string.test | 10 | 0.000804s | 0.000798s | 0.000821s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
