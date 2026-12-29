# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.277714 | 0.848637 | 0.816499 | — | — | — |
| largest_int.test | COMPILE | 0.101082 | 0.234083 | 0.276238 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011629 | 0.028755 | 0.033152 | — | — | — |
| template_arity.test | COMPILE | 0.093882 | 0.233777 | 0.273128 | — | — | — |
| is_seq.test | COMPILE | 0.003420 | 0.009647 | 0.019306 | — | — | — |
| token_equal.test | COMPILE | 0.002883 | 0.010552 | 0.020578 | — | — | — |
| advance.test | COMPILE | 0.107649 | 0.263675 | 0.307635 | — | — | — |
| always.test | COMPILE | 0.104914 | 0.262691 | 0.329903 | — | — | — |
| apply.test | COMPILE | 0.116205 | 0.286758 | 0.349021 | — | — | — |
| apply_wrap.test | COMPILE | 0.100554 | 0.239639 | 0.293802 | — | — | — |
| arithmetic.test | COMPILE | 0.108473 | 0.273120 | 0.330571 | — | — | — |
| as_sequence.test | COMPILE | 0.113683 | 0.299079 | 0.353470 | — | — | — |
| assert.test | COMPILE | 0.027006 | 0.055023 | 0.064242 | — | — | — |
| at.test | COMPILE | 0.116601 | 0.291997 | 0.350737 | — | — | — |
| back.test | COMPILE | 0.109339 | 0.279271 | 0.337663 | — | — | — |
| bind.test | COMPILE | 0.108265 | 0.265718 | 0.327005 | — | — | — |
| bitwise.test | COMPILE | 0.107344 | 0.273320 | 0.337937 | — | — | — |
| bool.test | RUN | 0.098980 | 0.244830 | 0.303925 | 0.001302 | 0.001187 | 0.001096 |
| comparison.test | COMPILE | 0.105623 | 0.268967 | 0.327433 | — | — | — |
| contains.test | COMPILE | 0.132994 | 0.324576 | 0.387857 | — | — | — |
| copy.test | COMPILE | 0.155228 | 0.397493 | 0.477811 | — | — | — |
| copy_if.test | COMPILE | 0.138505 | 0.351378 | 0.425109 | — | — | — |
| count.test | COMPILE | 0.133407 | 0.321772 | 0.402333 | — | — | — |
| count_if.test | COMPILE | 0.137165 | 0.345241 | 0.412284 | — | — | — |
| deque.test | COMPILE | 0.130159 | 0.332443 | 0.402019 | — | — | — |
| distance.test | COMPILE | 0.119778 | 0.303442 | 0.368654 | — | — | — |
| empty.test | COMPILE | 0.101861 | 0.264469 | 0.325804 | — | — | — |
| equal.test | COMPILE | 0.126519 | 0.312686 | 0.364795 | — | — | — |
| erase.test | COMPILE | 0.142195 | 0.358638 | 0.433251 | — | — | — |
| erase_range.test | COMPILE | 0.139675 | 0.345384 | 0.412530 | — | — | — |
| eval_if.test | COMPILE | 0.100933 | 0.243965 | 0.300236 | — | — | — |
| filter_view.test | COMPILE | 0.136978 | 0.341531 | 0.398476 | — | — | — |
| find.test | COMPILE | 0.132958 | 0.330500 | 0.393022 | — | — | — |
| find_if.test | COMPILE | 0.135014 | 0.340188 | 0.409766 | — | — | — |
| fold.test | COMPILE | 0.140938 | 0.354098 | 0.429691 | — | — | — |
| for_each.test | RUN | 0.210714 | 0.517452 | 0.663659 | 0.000996 | 0.001291 | 0.001236 |
| front.test | COMPILE | 0.113844 | 0.282163 | 0.334144 | — | — | — |
| get_tag_def.test | COMPILE | 0.099594 | 0.246017 | 0.302989 | — | — | — |
| has_xxx.test | COMPILE | 0.109656 | 0.253953 | 0.323686 | — | — | — |
| identity.test | COMPILE | 0.111984 | 0.276478 | 0.323077 | — | — | — |
| if.test | COMPILE | 0.096860 | 0.237769 | 0.291865 | — | — | — |
| index_of.test | COMPILE | 0.124722 | 0.311921 | 0.375165 | — | — | — |
| inherit.test | COMPILE | 0.101646 | 0.246236 | 0.297004 | — | — | — |
| insert.test | COMPILE | 0.145662 | 0.371090 | 0.451188 | — | — | — |
| insert_range.test | COMPILE | 0.197461 | 0.503957 | 0.639568 | — | — | — |
| int.test | RUN | 0.106814 | 0.270120 | 0.324776 | 0.001125 | 0.001207 | 0.001240 |
| char.test | RUN | 0.106767 | 0.276608 | 0.323688 | 0.001388 | 0.001155 | 0.001091 |
| char_unsigned.test | RUN | 0.109019 | 0.267767 | 0.321403 | 0.001294 | 0.001272 | 0.001204 |
| integral_c.test | RUN | 0.110199 | 0.347053 | 0.408107 | 0.000954 | 0.001167 | 0.001170 |
| integral_c_unsigned.test | RUN | 0.116807 | 0.343462 | 0.399499 | 0.001244 | 0.001246 | 0.001070 |
| is_placeholder.test | COMPILE | 0.100010 | 0.245162 | 0.292513 | — | — | — |
| is_sequence.test | COMPILE | 0.118483 | 0.300913 | 0.362320 | — | — | — |
| iterator_tags.test | COMPILE | 0.100496 | 0.250066 | 0.310976 | — | — | — |
| joint_view.test | COMPILE | 0.132622 | 0.333998 | 0.415589 | — | — | — |
| lambda.test | COMPILE | 0.126876 | 0.313974 | 0.387391 | — | — | — |
| lambda_args.test | COMPILE | 0.119313 | 0.296585 | 0.373317 | — | — | — |
| list.test | COMPILE | 0.122179 | 0.307924 | 0.366164 | — | — | — |
| list_c.test | COMPILE | 0.120298 | 0.305146 | 0.383877 | — | — | — |
| logical.test | COMPILE | 0.097964 | 0.243257 | 0.301291 | — | — | — |
| lower_bound.test | COMPILE | 0.129336 | 0.318912 | 0.374650 | — | — | — |
| map.test | COMPILE | 0.146836 | 0.391585 | 0.474519 | — | — | — |
| max_element.test | COMPILE | 0.124043 | 0.302793 | 0.365056 | — | — | — |
| min_max.test | COMPILE | 0.104498 | 0.250327 | 0.315834 | — | — | — |
| multiset.test | COMPILE | 0.131489 | 0.338145 | 0.397381 | — | — | — |
| next.test | COMPILE | 0.101785 | 0.240558 | 0.300028 | — | — | — |
| no_has_xxx.test | COMPILE | 0.108285 | 0.253926 | 0.329866 | — | — | — |
| numeric_ops.test | COMPILE | 0.119918 | 0.296244 | 0.359324 | — | — | — |
| pair_view.test | COMPILE | 0.132887 | 0.333306 | 0.405285 | — | — | — |
| partition.test | COMPILE | 0.147913 | 0.369635 | 0.441360 | — | — | — |
| pop_front.test | COMPILE | 0.121791 | 0.305657 | 0.363195 | — | — | — |
| push_back.test | COMPILE | 0.103758 | 0.255069 | 0.307000 | — | — | — |
| push_front.test | COMPILE | 0.120874 | 0.301495 | 0.369601 | — | — | — |
| quote.test | COMPILE | 0.101117 | 0.238851 | 0.302272 | — | — | — |
| range_c.test | COMPILE | 0.128132 | 0.318546 | 0.383056 | — | — | — |
| remove.test | COMPILE | 0.134348 | 0.334175 | 0.400657 | — | — | — |
| remove_if.test | COMPILE | 0.135744 | 0.353211 | 0.415749 | — | — | — |
| replace.test | COMPILE | 0.143559 | 0.385796 | 0.447230 | — | — | — |
| replace_if.test | COMPILE | 0.148988 | 0.384360 | 0.449987 | — | — | — |
| reverse.test | COMPILE | 0.140801 | 0.360029 | 0.424151 | — | — | — |
| same_as.test | COMPILE | 0.111068 | 0.262778 | 0.317594 | — | — | — |
| set.test | COMPILE | 0.186029 | 0.502259 | 0.632650 | — | — | — |
| set_c.test | COMPILE | 0.138729 | 0.344217 | 0.421217 | — | — | — |
| single_view.test | COMPILE | 0.126527 | 0.324899 | 0.375738 | — | — | — |
| size.test | COMPILE | 0.122674 | 0.296551 | 0.354805 | — | — | — |
| size_t.test | RUN | 0.105321 | 0.278418 | 0.321289 | 0.001181 | 0.001305 | 0.001103 |
| sizeof.test | COMPILE | 0.095723 | 0.243451 | 0.284471 | — | — | — |
| sort.test | COMPILE | 0.149439 | 0.391719 | 0.470486 | — | — | — |
| stable_partition.test | COMPILE | 0.153017 | 0.375528 | 0.445688 | — | — | — |
| transform.test | COMPILE | 0.151981 | 0.399932 | 0.473793 | — | — | — |
| transform_view.test | COMPILE | 0.119688 | 0.317768 | 0.382982 | — | — | — |
| unique.test | COMPILE | 0.128829 | 0.341072 | 0.400397 | — | — | — |
| unpack_args.test | COMPILE | 0.124126 | 0.313753 | 0.374263 | — | — | — |
| upper_bound.test | COMPILE | 0.122150 | 0.314271 | 0.369802 | — | — | — |
| vector.test | COMPILE | 0.143916 | 0.374162 | 0.450274 | — | — | — |
| vector_c.test | COMPILE | 0.130409 | 0.317451 | 0.392762 | — | — | — |
| zip_view.test | COMPILE | 0.177362 | 0.474688 | 0.565521 | — | — | — |
| string.test | RUN | 0.282589 | 0.933190 | 0.851181 | 0.000870 | 0.000831 | 0.000809 |
| issue_69.test | RUN | 0.012430 | 0.036562 | 0.035813 | 0.000504 | 0.000465 | 0.001067 |
| issue_84.test | RUN | 0.024776 | 0.068830 | 0.068886 | 0.000374 | 0.000377 | 0.000778 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.005×, 1.010× | 0.978× |
| clang | 1.114× | 1.119×, 1.108× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000798s | 0.000820s | 0.000805s | byte equality observed |
| char.test | 10 | 0.000799s | 0.000848s | 0.000808s | byte equality observed |
| char_unsigned.test | 10 | 0.000809s | 0.000842s | 0.000802s | byte equality observed |
| for_each.test | 10 | 0.000825s | 0.000820s | 0.000840s | byte equality observed |
| int.test | 10 | 0.000815s | 0.000820s | 0.000810s | byte equality observed |
| integral_c.test | 10 | 0.000790s | 0.000789s | 0.000839s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000806s | 0.000785s | 0.000790s | byte equality observed |
| issue_69.test | 10 | 0.000376s | 0.000375s | 0.000782s | byte equality observed |
| issue_84.test | 10 | 0.000362s | 0.000358s | 0.000782s | byte equality observed |
| size_t.test | 10 | 0.000801s | 0.000793s | 0.000773s | byte equality observed |
| string.test | 10 | 0.000806s | 0.000803s | 0.000820s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
