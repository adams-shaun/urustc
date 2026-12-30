# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.261389 | 0.805319 | 0.725897 | — | — | — |
| largest_int.test | COMPILE | 0.102853 | 0.221562 | 0.262619 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012617 | 0.032811 | 0.033282 | — | — | — |
| template_arity.test | COMPILE | 0.101681 | 0.217647 | 0.261512 | — | — | — |
| is_seq.test | COMPILE | 0.004397 | 0.011799 | 0.023766 | — | — | — |
| token_equal.test | COMPILE | 0.004523 | 0.012290 | 0.024406 | — | — | — |
| advance.test | COMPILE | 0.114298 | 0.258625 | 0.294917 | — | — | — |
| always.test | COMPILE | 0.115653 | 0.251675 | 0.295006 | — | — | — |
| apply.test | COMPILE | 0.117436 | 0.274112 | 0.315769 | — | — | — |
| apply_wrap.test | COMPILE | 0.106578 | 0.234170 | 0.277766 | — | — | — |
| arithmetic.test | COMPILE | 0.112932 | 0.266878 | 0.291066 | — | — | — |
| as_sequence.test | COMPILE | 0.117403 | 0.294466 | 0.322914 | — | — | — |
| assert.test | COMPILE | 0.030112 | 0.058948 | 0.064976 | — | — | — |
| at.test | COMPILE | 0.118749 | 0.280413 | 0.320625 | — | — | — |
| back.test | COMPILE | 0.114081 | 0.274352 | 0.302912 | — | — | — |
| bind.test | COMPILE | 0.111235 | 0.262882 | 0.295262 | — | — | — |
| bitwise.test | COMPILE | 0.110224 | 0.267342 | 0.305100 | — | — | — |
| bool.test | RUN | 0.104270 | 0.253865 | 0.266579 | 0.001440 | 0.001577 | 0.001410 |
| comparison.test | COMPILE | 0.111953 | 0.278431 | 0.291582 | — | — | — |
| contains.test | COMPILE | 0.133821 | 0.329833 | 0.343408 | — | — | — |
| copy.test | COMPILE | 0.159523 | 0.392699 | 0.431271 | — | — | — |
| copy_if.test | COMPILE | 0.139967 | 0.330871 | 0.383146 | — | — | — |
| count.test | COMPILE | 0.133877 | 0.309367 | 0.365614 | — | — | — |
| count_if.test | COMPILE | 0.141094 | 0.315462 | 0.383022 | — | — | — |
| deque.test | COMPILE | 0.137714 | 0.278514 | 0.355943 | — | — | — |
| distance.test | COMPILE | 0.125027 | 0.286059 | 0.343021 | — | — | — |
| empty.test | COMPILE | 0.110680 | 0.256269 | 0.304934 | — | — | — |
| equal.test | COMPILE | 0.129271 | 0.298140 | 0.361573 | — | — | — |
| erase.test | COMPILE | 0.145036 | 0.343613 | 0.417437 | — | — | — |
| erase_range.test | COMPILE | 0.132645 | 0.328899 | 0.388264 | — | — | — |
| eval_if.test | COMPILE | 0.104187 | 0.242330 | 0.278803 | — | — | — |
| filter_view.test | COMPILE | 0.141038 | 0.345948 | 0.386661 | — | — | — |
| find.test | COMPILE | 0.131973 | 0.339740 | 0.364706 | — | — | — |
| find_if.test | COMPILE | 0.133266 | 0.343284 | 0.382089 | — | — | — |
| fold.test | COMPILE | 0.147380 | 0.359425 | 0.412940 | — | — | — |
| for_each.test | RUN | 0.212290 | 0.544157 | 0.622006 | 0.001615 | 0.001451 | 0.001660 |
| front.test | COMPILE | 0.108790 | 0.303182 | 0.309614 | — | — | — |
| get_tag_def.test | COMPILE | 0.097796 | 0.258388 | 0.286480 | — | — | — |
| has_xxx.test | COMPILE | 0.109767 | 0.257626 | 0.309139 | — | — | — |
| identity.test | COMPILE | 0.114218 | 0.268456 | 0.311101 | — | — | — |
| if.test | COMPILE | 0.103007 | 0.228936 | 0.264944 | — | — | — |
| index_of.test | COMPILE | 0.135106 | 0.304618 | 0.349011 | — | — | — |
| inherit.test | COMPILE | 0.114417 | 0.242133 | 0.277334 | — | — | — |
| insert.test | COMPILE | 0.161068 | 0.364369 | 0.423156 | — | — | — |
| insert_range.test | COMPILE | 0.212505 | 0.468738 | 0.595488 | — | — | — |
| int.test | RUN | 0.113402 | 0.261440 | 0.300805 | 0.001646 | 0.001481 | 0.001590 |
| char.test | RUN | 0.116776 | 0.257961 | 0.307027 | 0.001454 | 0.001408 | 0.001247 |
| char_unsigned.test | RUN | 0.113313 | 0.266005 | 0.298595 | 0.001824 | 0.001731 | 0.001634 |
| integral_c.test | RUN | 0.125931 | 0.324988 | 0.367948 | 0.001621 | 0.001745 | 0.001440 |
| integral_c_unsigned.test | RUN | 0.124400 | 0.327511 | 0.364284 | 0.001693 | 0.001592 | 0.001540 |
| is_placeholder.test | COMPILE | 0.109221 | 0.227345 | 0.259906 | — | — | — |
| is_sequence.test | COMPILE | 0.129729 | 0.283738 | 0.334460 | — | — | — |
| iterator_tags.test | COMPILE | 0.112233 | 0.241871 | 0.287442 | — | — | — |
| joint_view.test | COMPILE | 0.142092 | 0.328408 | 0.362857 | — | — | — |
| lambda.test | COMPILE | 0.131017 | 0.303690 | 0.337704 | — | — | — |
| lambda_args.test | COMPILE | 0.126772 | 0.278724 | 0.335597 | — | — | — |
| list.test | COMPILE | 0.132110 | 0.311294 | 0.341315 | — | — | — |
| list_c.test | COMPILE | 0.130279 | 0.301098 | 0.348033 | — | — | — |
| logical.test | COMPILE | 0.108103 | 0.242362 | 0.275049 | — | — | — |
| lower_bound.test | COMPILE | 0.134319 | 0.303399 | 0.334947 | — | — | — |
| map.test | COMPILE | 0.155422 | 0.382400 | 0.424926 | — | — | — |
| max_element.test | COMPILE | 0.126693 | 0.287395 | 0.325954 | — | — | — |
| min_max.test | COMPILE | 0.112724 | 0.251952 | 0.281451 | — | — | — |
| multiset.test | COMPILE | 0.136065 | 0.332977 | 0.357152 | — | — | — |
| next.test | COMPILE | 0.109065 | 0.243149 | 0.268549 | — | — | — |
| no_has_xxx.test | COMPILE | 0.116884 | 0.249068 | 0.300186 | — | — | — |
| numeric_ops.test | COMPILE | 0.130647 | 0.299079 | 0.321884 | — | — | — |
| pair_view.test | COMPILE | 0.144109 | 0.327379 | 0.359738 | — | — | — |
| partition.test | COMPILE | 0.151770 | 0.359221 | 0.400605 | — | — | — |
| pop_front.test | COMPILE | 0.130311 | 0.281456 | 0.323971 | — | — | — |
| push_back.test | COMPILE | 0.114931 | 0.236610 | 0.277621 | — | — | — |
| push_front.test | COMPILE | 0.130667 | 0.285437 | 0.333369 | — | — | — |
| quote.test | COMPILE | 0.108122 | 0.232784 | 0.270964 | — | — | — |
| range_c.test | COMPILE | 0.133806 | 0.311861 | 0.344846 | — | — | — |
| remove.test | COMPILE | 0.139823 | 0.317859 | 0.360301 | — | — | — |
| remove_if.test | COMPILE | 0.144463 | 0.334292 | 0.372536 | — | — | — |
| replace.test | COMPILE | 0.152432 | 0.360006 | 0.404177 | — | — | — |
| replace_if.test | COMPILE | 0.179190 | 0.362950 | 0.402229 | — | — | — |
| reverse.test | COMPILE | 0.182534 | 0.346106 | 0.377071 | — | — | — |
| same_as.test | COMPILE | 0.140114 | 0.256527 | 0.290757 | — | — | — |
| set.test | COMPILE | 0.194014 | 0.464936 | 0.568273 | — | — | — |
| set_c.test | COMPILE | 0.145271 | 0.332972 | 0.381531 | — | — | — |
| single_view.test | COMPILE | 0.132546 | 0.296821 | 0.340091 | — | — | — |
| size.test | COMPILE | 0.125510 | 0.289553 | 0.327238 | — | — | — |
| size_t.test | RUN | 0.115682 | 0.262158 | 0.303903 | 0.001458 | 0.001694 | 0.001484 |
| sizeof.test | COMPILE | 0.109786 | 0.229535 | 0.274816 | — | — | — |
| sort.test | COMPILE | 0.162350 | 0.379944 | 0.428290 | — | — | — |
| stable_partition.test | COMPILE | 0.151729 | 0.361233 | 0.399920 | — | — | — |
| transform.test | COMPILE | 0.160162 | 0.385689 | 0.427158 | — | — | — |
| transform_view.test | COMPILE | 0.134620 | 0.310885 | 0.353585 | — | — | — |
| unique.test | COMPILE | 0.138527 | 0.322019 | 0.361321 | — | — | — |
| unpack_args.test | COMPILE | 0.130615 | 0.301068 | 0.339616 | — | — | — |
| upper_bound.test | COMPILE | 0.136309 | 0.301285 | 0.335970 | — | — | — |
| vector.test | COMPILE | 0.151973 | 0.363868 | 0.421229 | — | — | — |
| vector_c.test | COMPILE | 0.134775 | 0.301294 | 0.378838 | — | — | — |
| zip_view.test | COMPILE | 0.183524 | 0.450900 | 0.520824 | — | — | — |
| string.test | RUN | 0.275913 | 0.860032 | 0.759129 | 0.001377 | 0.001207 | 0.001099 |
| issue_69.test | RUN | 0.011247 | 0.040171 | 0.040761 | 0.000647 | 0.000703 | 0.001472 |
| issue_84.test | RUN | 0.023755 | 0.070894 | 0.070681 | 0.000562 | 0.000552 | 0.001082 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.030×† | 1.072×, 0.989× | 1.046× |
| clang | 1.216× | 1.214×, 1.218× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000886s | 0.000907s | 0.000907s | byte equality observed |
| char.test | 10 | 0.000921s | 0.000925s | 0.000928s | byte equality observed |
| char_unsigned.test | 10 | 0.000888s | 0.000916s | 0.000884s | byte equality observed |
| for_each.test | 10 | 0.000912s | 0.000952s | 0.000900s | byte equality observed |
| int.test | 10 | 0.000900s | 0.000932s | 0.000925s | byte equality observed |
| integral_c.test | 10 | 0.000896s | 0.000915s | 0.000940s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000903s | 0.000927s | 0.001031s | byte equality observed |
| issue_69.test | 10 | 0.000425s | 0.000442s | 0.000961s | byte equality observed |
| issue_84.test | 10 | 0.000418s | 0.000441s | 0.001005s | byte equality observed |
| size_t.test | 10 | 0.000896s | 0.000929s | 0.001068s | byte equality observed |
| string.test | 10 | 0.000885s | 0.000921s | 0.001145s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
