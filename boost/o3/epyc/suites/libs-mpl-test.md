# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.477790 | 1.393044 | 1.550328 | — | — | — |
| largest_int.test | COMPILE | 0.177574 | 0.381126 | 0.553602 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020763 | 0.049125 | 0.057733 | — | — | — |
| template_arity.test | COMPILE | 0.175463 | 0.384919 | 0.541127 | — | — | — |
| is_seq.test | COMPILE | 0.005754 | 0.017763 | 0.030984 | — | — | — |
| token_equal.test | COMPILE | 0.005845 | 0.018131 | 0.032168 | — | — | — |
| advance.test | COMPILE | 0.189904 | 0.432683 | 0.619232 | — | — | — |
| always.test | COMPILE | 0.197712 | 0.420372 | 0.650295 | — | — | — |
| apply.test | COMPILE | 0.208981 | 0.471124 | 0.662692 | — | — | — |
| apply_wrap.test | COMPILE | 0.176644 | 0.394913 | 0.574794 | — | — | — |
| arithmetic.test | COMPILE | 0.193430 | 0.448538 | 0.628657 | — | — | — |
| as_sequence.test | COMPILE | 0.206688 | 0.500718 | 0.675478 | — | — | — |
| assert.test | COMPILE | 0.047741 | 0.091224 | 0.122042 | — | — | — |
| at.test | COMPILE | 0.210082 | 0.475475 | 0.689827 | — | — | — |
| back.test | COMPILE | 0.197493 | 0.451633 | 0.661586 | — | — | — |
| bind.test | COMPILE | 0.197155 | 0.449030 | 0.642937 | — | — | — |
| bitwise.test | COMPILE | 0.197934 | 0.463938 | 0.661112 | — | — | — |
| bool.test | RUN | 0.177906 | 0.391300 | 0.565450 | 0.001755 | 0.002022 | 0.002059 |
| comparison.test | COMPILE | 0.191128 | 0.430522 | 0.619196 | — | — | — |
| contains.test | COMPILE | 0.232570 | 0.543495 | 0.736763 | — | — | — |
| copy.test | COMPILE | 0.272024 | 0.650331 | 0.931052 | — | — | — |
| copy_if.test | COMPILE | 0.244004 | 0.573529 | 0.837466 | — | — | — |
| count.test | COMPILE | 0.236304 | 0.537243 | 0.774145 | — | — | — |
| count_if.test | COMPILE | 0.249110 | 0.575562 | 0.810993 | — | — | — |
| deque.test | COMPILE | 0.238135 | 0.551884 | 0.776059 | — | — | — |
| distance.test | COMPILE | 0.215736 | 0.492728 | 0.728288 | — | — | — |
| empty.test | COMPILE | 0.193862 | 0.439826 | 0.633984 | — | — | — |
| equal.test | COMPILE | 0.225870 | 0.522451 | 0.752991 | — | — | — |
| erase.test | COMPILE | 0.255442 | 0.611283 | 0.864606 | — | — | — |
| erase_range.test | COMPILE | 0.238917 | 0.557152 | 0.827349 | — | — | — |
| eval_if.test | COMPILE | 0.177965 | 0.420864 | 0.594821 | — | — | — |
| filter_view.test | COMPILE | 0.238374 | 0.560896 | 0.797513 | — | — | — |
| find.test | COMPILE | 0.235718 | 0.521978 | 0.786984 | — | — | — |
| find_if.test | COMPILE | 0.239650 | 0.561585 | 0.801670 | — | — | — |
| fold.test | COMPILE | 0.249933 | 0.601162 | 0.866974 | — | — | — |
| for_each.test | RUN | 0.369490 | 0.852300 | 1.319336 | 0.001940 | 0.001878 | 0.002164 |
| front.test | COMPILE | 0.200039 | 0.459516 | 0.672048 | — | — | — |
| get_tag_def.test | COMPILE | 0.187389 | 0.402723 | 0.591908 | — | — | — |
| has_xxx.test | COMPILE | 0.197077 | 0.445048 | 0.656964 | — | — | — |
| identity.test | COMPILE | 0.204052 | 0.451804 | 0.638641 | — | — | — |
| if.test | COMPILE | 0.177361 | 0.403875 | 0.587690 | — | — | — |
| index_of.test | COMPILE | 0.220646 | 0.515387 | 0.738617 | — | — | — |
| inherit.test | COMPILE | 0.183672 | 0.413497 | 0.604830 | — | — | — |
| insert.test | COMPILE | 0.261969 | 0.601830 | 0.896648 | — | — | — |
| insert_range.test | COMPILE | 0.358099 | 0.820770 | 1.270675 | — | — | — |
| int.test | RUN | 0.189927 | 0.439906 | 0.634856 | 0.001884 | 0.001514 | 0.001956 |
| char.test | RUN | 0.194075 | 0.443077 | 0.662069 | 0.001923 | 0.001707 | 0.002020 |
| char_unsigned.test | RUN | 0.185410 | 0.452666 | 0.623646 | 0.001930 | 0.002190 | 0.002103 |
| integral_c.test | RUN | 0.211582 | 0.584502 | 0.774439 | 0.001871 | 0.002159 | 0.001764 |
| integral_c_unsigned.test | RUN | 0.211272 | 0.578827 | 0.765947 | 0.001944 | 0.002048 | 0.002057 |
| is_placeholder.test | COMPILE | 0.173707 | 0.401191 | 0.603403 | — | — | — |
| is_sequence.test | COMPILE | 0.219949 | 0.484522 | 0.681170 | — | — | — |
| iterator_tags.test | COMPILE | 0.180968 | 0.413276 | 0.605839 | — | — | — |
| joint_view.test | COMPILE | 0.239722 | 0.553302 | 0.804230 | — | — | — |
| lambda.test | COMPILE | 0.220214 | 0.515982 | 0.751462 | — | — | — |
| lambda_args.test | COMPILE | 0.212623 | 0.493263 | 0.758753 | — | — | — |
| list.test | COMPILE | 0.220808 | 0.521940 | 0.737647 | — | — | — |
| list_c.test | COMPILE | 0.218483 | 0.494618 | 0.750079 | — | — | — |
| logical.test | COMPILE | 0.181531 | 0.394939 | 0.608998 | — | — | — |
| lower_bound.test | COMPILE | 0.227620 | 0.526240 | 0.750160 | — | — | — |
| map.test | COMPILE | 0.268210 | 0.653873 | 0.925031 | — | — | — |
| max_element.test | COMPILE | 0.217285 | 0.473079 | 0.723617 | — | — | — |
| min_max.test | COMPILE | 0.185584 | 0.434730 | 0.610909 | — | — | — |
| multiset.test | COMPILE | 0.232513 | 0.558245 | 0.800773 | — | — | — |
| next.test | COMPILE | 0.179150 | 0.397986 | 0.581639 | — | — | — |
| no_has_xxx.test | COMPILE | 0.190682 | 0.436926 | 0.651812 | — | — | — |
| numeric_ops.test | COMPILE | 0.206246 | 0.480859 | 0.719138 | — | — | — |
| pair_view.test | COMPILE | 0.243952 | 0.561519 | 0.792875 | — | — | — |
| partition.test | COMPILE | 0.256161 | 0.594763 | 0.869645 | — | — | — |
| pop_front.test | COMPILE | 0.216886 | 0.506667 | 0.720052 | — | — | — |
| push_back.test | COMPILE | 0.183110 | 0.424472 | 0.616157 | — | — | — |
| push_front.test | COMPILE | 0.216169 | 0.505222 | 0.744200 | — | — | — |
| quote.test | COMPILE | 0.182132 | 0.404610 | 0.619162 | — | — | — |
| range_c.test | COMPILE | 0.226022 | 0.513144 | 0.768788 | — | — | — |
| remove.test | COMPILE | 0.235654 | 0.543302 | 0.787861 | — | — | — |
| remove_if.test | COMPILE | 0.242499 | 0.555252 | 0.837404 | — | — | — |
| replace.test | COMPILE | 0.261317 | 0.607237 | 0.885107 | — | — | — |
| replace_if.test | COMPILE | 0.265366 | 0.640263 | 0.889103 | — | — | — |
| reverse.test | COMPILE | 0.252419 | 0.593074 | 0.846609 | — | — | — |
| same_as.test | COMPILE | 0.199216 | 0.434570 | 0.634553 | — | — | — |
| set.test | COMPILE | 0.333252 | 0.831085 | 1.304878 | — | — | — |
| set_c.test | COMPILE | 0.251698 | 0.564223 | 0.835980 | — | — | — |
| single_view.test | COMPILE | 0.219861 | 0.539757 | 0.750028 | — | — | — |
| size.test | COMPILE | 0.214017 | 0.503593 | 0.718711 | — | — | — |
| size_t.test | RUN | 0.191866 | 0.462776 | 0.674338 | 0.001778 | 0.001927 | 0.002040 |
| sizeof.test | COMPILE | 0.177606 | 0.399147 | 0.615904 | — | — | — |
| sort.test | COMPILE | 0.277423 | 0.630568 | 0.929929 | — | — | — |
| stable_partition.test | COMPILE | 0.266691 | 0.598144 | 0.897274 | — | — | — |
| transform.test | COMPILE | 0.272635 | 0.664942 | 0.933421 | — | — | — |
| transform_view.test | COMPILE | 0.228972 | 0.522743 | 0.769696 | — | — | — |
| unique.test | COMPILE | 0.232069 | 0.552336 | 0.793691 | — | — | — |
| unpack_args.test | COMPILE | 0.218594 | 0.520369 | 0.743118 | — | — | — |
| upper_bound.test | COMPILE | 0.225111 | 0.508666 | 0.747908 | — | — | — |
| vector.test | COMPILE | 0.258390 | 0.608975 | 0.902592 | — | — | — |
| vector_c.test | COMPILE | 0.225637 | 0.526052 | 0.767078 | — | — | — |
| zip_view.test | COMPILE | 0.323972 | 0.799469 | 1.057475 | — | — | — |
| string.test | RUN | 0.447543 | 1.375258 | 1.408001 | 0.001535 | 0.001380 | 0.001576 |
| issue_69.test | RUN | 0.022083 | 0.065739 | 0.069450 | 0.000852 | 0.000846 | 0.001874 |
| issue_84.test | RUN | 0.053915 | 0.111031 | 0.139053 | 0.000644 | 0.000590 | 0.001422 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.000×, 1.011× | 1.010× |
| clang | 1.107× | 1.114×, 1.099× | 0.969× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001203s | 0.001251s | 0.001213s | byte equality observed |
| char.test | 10 | 0.001176s | 0.001221s | 0.001234s | byte equality observed |
| char_unsigned.test | 10 | 0.001206s | 0.001211s | 0.001266s | byte equality observed |
| for_each.test | 10 | 0.001224s | 0.001257s | 0.001248s | byte equality observed |
| int.test | 10 | 0.001250s | 0.001202s | 0.001207s | byte equality observed |
| integral_c.test | 10 | 0.001222s | 0.001228s | 0.001234s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001229s | 0.001248s | 0.001210s | byte equality observed |
| issue_69.test | 10 | 0.000586s | 0.000562s | 0.001178s | byte equality observed |
| issue_84.test | 10 | 0.000583s | 0.000574s | 0.001162s | byte equality observed |
| size_t.test | 10 | 0.001250s | 0.001232s | 0.001204s | byte equality observed |
| string.test | 10 | 0.001205s | 0.001255s | 0.001270s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
