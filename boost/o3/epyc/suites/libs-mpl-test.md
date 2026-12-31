# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.467357 | 1.377847 | 1.525894 | — | — | — |
| largest_int.test | COMPILE | 0.163919 | 0.378189 | 0.559464 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020151 | 0.047957 | 0.056196 | — | — | — |
| template_arity.test | COMPILE | 0.165614 | 0.378907 | 0.561490 | — | — | — |
| is_seq.test | COMPILE | 0.006571 | 0.017004 | 0.031998 | — | — | — |
| token_equal.test | COMPILE | 0.006163 | 0.017592 | 0.030220 | — | — | — |
| advance.test | COMPILE | 0.186051 | 0.416911 | 0.640064 | — | — | — |
| always.test | COMPILE | 0.186810 | 0.416859 | 0.659320 | — | — | — |
| apply.test | COMPILE | 0.199085 | 0.436167 | 0.673567 | — | — | — |
| apply_wrap.test | COMPILE | 0.167883 | 0.384515 | 0.600740 | — | — | — |
| arithmetic.test | COMPILE | 0.188747 | 0.451149 | 0.651746 | — | — | — |
| as_sequence.test | COMPILE | 0.202560 | 0.491433 | 0.656654 | — | — | — |
| assert.test | COMPILE | 0.047512 | 0.099266 | 0.121968 | — | — | — |
| at.test | COMPILE | 0.199022 | 0.474004 | 0.687764 | — | — | — |
| back.test | COMPILE | 0.188969 | 0.454555 | 0.647949 | — | — | — |
| bind.test | COMPILE | 0.185509 | 0.430999 | 0.619180 | — | — | — |
| bitwise.test | COMPILE | 0.189720 | 0.453929 | 0.649192 | — | — | — |
| bool.test | RUN | 0.169238 | 0.399340 | 0.560882 | 0.001893 | 0.001883 | 0.001688 |
| comparison.test | COMPILE | 0.181087 | 0.446258 | 0.618103 | — | — | — |
| contains.test | COMPILE | 0.221570 | 0.526304 | 0.771563 | — | — | — |
| copy.test | COMPILE | 0.265312 | 0.649139 | 0.885907 | — | — | — |
| copy_if.test | COMPILE | 0.233581 | 0.573580 | 0.821449 | — | — | — |
| count.test | COMPILE | 0.225672 | 0.538786 | 0.781712 | — | — | — |
| count_if.test | COMPILE | 0.236333 | 0.546250 | 0.813915 | — | — | — |
| deque.test | COMPILE | 0.229845 | 0.549050 | 0.783658 | — | — | — |
| distance.test | COMPILE | 0.209551 | 0.479686 | 0.725527 | — | — | — |
| empty.test | COMPILE | 0.183759 | 0.431202 | 0.656363 | — | — | — |
| equal.test | COMPILE | 0.222440 | 0.513813 | 0.733576 | — | — | — |
| erase.test | COMPILE | 0.239784 | 0.595682 | 0.858006 | — | — | — |
| erase_range.test | COMPILE | 0.231904 | 0.547074 | 0.799427 | — | — | — |
| eval_if.test | COMPILE | 0.172876 | 0.410644 | 0.595396 | — | — | — |
| filter_view.test | COMPILE | 0.227663 | 0.559410 | 0.786449 | — | — | — |
| find.test | COMPILE | 0.229976 | 0.538824 | 0.771507 | — | — | — |
| find_if.test | COMPILE | 0.228453 | 0.542600 | 0.804068 | — | — | — |
| fold.test | COMPILE | 0.244388 | 0.580096 | 0.841983 | — | — | — |
| for_each.test | RUN | 0.365948 | 0.825062 | 1.273247 | 0.001737 | 0.001814 | 0.001922 |
| front.test | COMPILE | 0.190468 | 0.472754 | 0.638194 | — | — | — |
| get_tag_def.test | COMPILE | 0.171558 | 0.388491 | 0.599117 | — | — | — |
| has_xxx.test | COMPILE | 0.202510 | 0.442531 | 0.636880 | — | — | — |
| identity.test | COMPILE | 0.191185 | 0.444428 | 0.623110 | — | — | — |
| if.test | COMPILE | 0.167865 | 0.394683 | 0.566363 | — | — | — |
| index_of.test | COMPILE | 0.220315 | 0.524282 | 0.739373 | — | — | — |
| inherit.test | COMPILE | 0.175894 | 0.417068 | 0.574308 | — | — | — |
| insert.test | COMPILE | 0.253929 | 0.623482 | 0.881217 | — | — | — |
| insert_range.test | COMPILE | 0.333427 | 0.846896 | 1.263824 | — | — | — |
| int.test | RUN | 0.181577 | 0.459145 | 0.637339 | 0.001932 | 0.001916 | 0.001880 |
| char.test | RUN | 0.180828 | 0.468926 | 0.655315 | 0.001670 | 0.001810 | 0.001752 |
| char_unsigned.test | RUN | 0.181932 | 0.443131 | 0.592319 | 0.001890 | 0.002072 | 0.001792 |
| integral_c.test | RUN | 0.200473 | 0.575554 | 0.748016 | 0.001781 | 0.001833 | 0.001806 |
| integral_c_unsigned.test | RUN | 0.203360 | 0.577394 | 0.770183 | 0.002006 | 0.001920 | 0.001745 |
| is_placeholder.test | COMPILE | 0.175327 | 0.414590 | 0.604472 | — | — | — |
| is_sequence.test | COMPILE | 0.205178 | 0.488409 | 0.663850 | — | — | — |
| iterator_tags.test | COMPILE | 0.177522 | 0.410775 | 0.572934 | — | — | — |
| joint_view.test | COMPILE | 0.234468 | 0.562192 | 0.771528 | — | — | — |
| lambda.test | COMPILE | 0.213507 | 0.504627 | 0.742316 | — | — | — |
| lambda_args.test | COMPILE | 0.206734 | 0.499653 | 0.757016 | — | — | — |
| list.test | COMPILE | 0.210153 | 0.513286 | 0.724466 | — | — | — |
| list_c.test | COMPILE | 0.218060 | 0.494122 | 0.738928 | — | — | — |
| logical.test | COMPILE | 0.172768 | 0.398535 | 0.583246 | — | — | — |
| lower_bound.test | COMPILE | 0.220124 | 0.529423 | 0.727262 | — | — | — |
| map.test | COMPILE | 0.254656 | 0.640178 | 0.904625 | — | — | — |
| max_element.test | COMPILE | 0.211420 | 0.503135 | 0.706883 | — | — | — |
| min_max.test | COMPILE | 0.177649 | 0.411195 | 0.624024 | — | — | — |
| multiset.test | COMPILE | 0.228706 | 0.549939 | 0.779847 | — | — | — |
| next.test | COMPILE | 0.170228 | 0.396953 | 0.581188 | — | — | — |
| no_has_xxx.test | COMPILE | 0.188316 | 0.435287 | 0.625069 | — | — | — |
| numeric_ops.test | COMPILE | 0.206784 | 0.488151 | 0.696515 | — | — | — |
| pair_view.test | COMPILE | 0.230167 | 0.552839 | 0.778375 | — | — | — |
| partition.test | COMPILE | 0.244047 | 0.601300 | 0.871867 | — | — | — |
| pop_front.test | COMPILE | 0.208593 | 0.498437 | 0.706379 | — | — | — |
| push_back.test | COMPILE | 0.180153 | 0.423482 | 0.622139 | — | — | — |
| push_front.test | COMPILE | 0.204466 | 0.491576 | 0.701590 | — | — | — |
| quote.test | COMPILE | 0.172391 | 0.391539 | 0.601354 | — | — | — |
| range_c.test | COMPILE | 0.219020 | 0.533274 | 0.737578 | — | — | — |
| remove.test | COMPILE | 0.226988 | 0.552077 | 0.779613 | — | — | — |
| remove_if.test | COMPILE | 0.231321 | 0.558460 | 0.803410 | — | — | — |
| replace.test | COMPILE | 0.240712 | 0.601389 | 0.850590 | — | — | — |
| replace_if.test | COMPILE | 0.253516 | 0.634333 | 0.866142 | — | — | — |
| reverse.test | COMPILE | 0.244000 | 0.592608 | 0.823708 | — | — | — |
| same_as.test | COMPILE | 0.189246 | 0.425493 | 0.617028 | — | — | — |
| set.test | COMPILE | 0.316948 | 0.820981 | 1.235713 | — | — | — |
| set_c.test | COMPILE | 0.239761 | 0.557180 | 0.797088 | — | — | — |
| single_view.test | COMPILE | 0.212040 | 0.532682 | 0.725136 | — | — | — |
| size.test | COMPILE | 0.205292 | 0.487209 | 0.706582 | — | — | — |
| size_t.test | RUN | 0.180493 | 0.454978 | 0.653624 | 0.001936 | 0.002036 | 0.002035 |
| sizeof.test | COMPILE | 0.168920 | 0.381589 | 0.598931 | — | — | — |
| sort.test | COMPILE | 0.266689 | 0.639500 | 0.924303 | — | — | — |
| stable_partition.test | COMPILE | 0.254569 | 0.603955 | 0.869725 | — | — | — |
| transform.test | COMPILE | 0.263220 | 0.641244 | 0.915915 | — | — | — |
| transform_view.test | COMPILE | 0.222000 | 0.507680 | 0.743100 | — | — | — |
| unique.test | COMPILE | 0.225734 | 0.551075 | 0.778694 | — | — | — |
| unpack_args.test | COMPILE | 0.212363 | 0.512935 | 0.733772 | — | — | — |
| upper_bound.test | COMPILE | 0.216335 | 0.505204 | 0.741835 | — | — | — |
| vector.test | COMPILE | 0.249639 | 0.598793 | 0.874803 | — | — | — |
| vector_c.test | COMPILE | 0.217086 | 0.514073 | 0.737055 | — | — | — |
| zip_view.test | COMPILE | 0.305494 | 0.773993 | 1.037017 | — | — | — |
| string.test | RUN | 0.442410 | 1.367809 | 1.350969 | 0.001327 | 0.001430 | 0.001281 |
| issue_69.test | RUN | 0.023709 | 0.063315 | 0.067971 | 0.000714 | 0.000782 | 0.001722 |
| issue_84.test | RUN | 0.051162 | 0.122488 | 0.134563 | 0.000607 | 0.000714 | 0.001322 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.000×, 1.005× | 0.969× |
| clang | 1.084× | 1.094×, 1.075× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001159s | 0.001203s | 0.001227s | byte equality observed |
| char.test | 10 | 0.001200s | 0.001234s | 0.001205s | byte equality observed |
| char_unsigned.test | 10 | 0.001251s | 0.001230s | 0.001192s | byte equality observed |
| for_each.test | 10 | 0.001267s | 0.001208s | 0.001226s | byte equality observed |
| int.test | 10 | 0.001194s | 0.001262s | 0.001154s | byte equality observed |
| integral_c.test | 10 | 0.001212s | 0.001170s | 0.001213s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001205s | 0.001203s | 0.001185s | byte equality observed |
| issue_69.test | 10 | 0.000575s | 0.000570s | 0.001169s | byte equality observed |
| issue_84.test | 10 | 0.000577s | 0.000575s | 0.001148s | byte equality observed |
| size_t.test | 10 | 0.001185s | 0.001186s | 0.001175s | byte equality observed |
| string.test | 10 | 0.001197s | 0.001222s | 0.001150s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
