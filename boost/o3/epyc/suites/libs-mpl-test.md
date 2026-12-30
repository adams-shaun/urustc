# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.300690 | 0.841612 | 0.838714 | — | — | — |
| largest_int.test | COMPILE | 0.115710 | 0.241986 | 0.326944 | — | — | — |
| msvc_is_class.test | COMPILE | 0.015719 | 0.033075 | 0.037745 | — | — | — |
| template_arity.test | COMPILE | 0.113083 | 0.238249 | 0.323898 | — | — | — |
| is_seq.test | COMPILE | 0.004781 | 0.013143 | 0.040160 | — | — | — |
| token_equal.test | COMPILE | 0.007462 | 0.013476 | 0.028502 | — | — | — |
| advance.test | COMPILE | 0.133581 | 0.271698 | 0.341521 | — | — | — |
| always.test | COMPILE | 0.139670 | 0.275329 | 0.340055 | — | — | — |
| apply.test | COMPILE | 0.125254 | 0.278675 | 0.360896 | — | — | — |
| apply_wrap.test | COMPILE | 0.114891 | 0.250588 | 0.313941 | — | — | — |
| arithmetic.test | COMPILE | 0.123494 | 0.278542 | 0.339106 | — | — | — |
| as_sequence.test | COMPILE | 0.128727 | 0.305325 | 0.366754 | — | — | — |
| assert.test | COMPILE | 0.031493 | 0.061251 | 0.075289 | — | — | — |
| at.test | COMPILE | 0.126798 | 0.304705 | 0.361235 | — | — | — |
| back.test | COMPILE | 0.121606 | 0.288538 | 0.342995 | — | — | — |
| bind.test | COMPILE | 0.117739 | 0.269419 | 0.326423 | — | — | — |
| bitwise.test | COMPILE | 0.117966 | 0.293914 | 0.335949 | — | — | — |
| bool.test | RUN | 0.112013 | 0.248411 | 0.299255 | 0.001571 | 0.001629 | 0.001660 |
| comparison.test | COMPILE | 0.116476 | 0.275982 | 0.328817 | — | — | — |
| contains.test | COMPILE | 0.141884 | 0.329352 | 0.391969 | — | — | — |
| copy.test | COMPILE | 0.173178 | 0.398016 | 0.472753 | — | — | — |
| copy_if.test | COMPILE | 0.158661 | 0.359209 | 0.432255 | — | — | — |
| count.test | COMPILE | 0.149325 | 0.336257 | 0.401403 | — | — | — |
| count_if.test | COMPILE | 0.155238 | 0.344059 | 0.439655 | — | — | — |
| deque.test | COMPILE | 0.145435 | 0.344796 | 0.402427 | — | — | — |
| distance.test | COMPILE | 0.136600 | 0.304739 | 0.371392 | — | — | — |
| empty.test | COMPILE | 0.115885 | 0.275631 | 0.327046 | — | — | — |
| equal.test | COMPILE | 0.140858 | 0.325016 | 0.370014 | — | — | — |
| erase.test | COMPILE | 0.157953 | 0.377094 | 0.432807 | — | — | — |
| erase_range.test | COMPILE | 0.152952 | 0.357132 | 0.405287 | — | — | — |
| eval_if.test | COMPILE | 0.116508 | 0.263390 | 0.306248 | — | — | — |
| filter_view.test | COMPILE | 0.151008 | 0.354286 | 0.392796 | — | — | — |
| find.test | COMPILE | 0.145468 | 0.332712 | 0.384165 | — | — | — |
| find_if.test | COMPILE | 0.152298 | 0.340117 | 0.395682 | — | — | — |
| fold.test | COMPILE | 0.159150 | 0.353408 | 0.419012 | — | — | — |
| for_each.test | RUN | 0.235870 | 0.528727 | 0.644733 | 0.001928 | 0.001493 | 0.001826 |
| front.test | COMPILE | 0.126268 | 0.284729 | 0.334508 | — | — | — |
| get_tag_def.test | COMPILE | 0.113748 | 0.254368 | 0.291965 | — | — | — |
| has_xxx.test | COMPILE | 0.127536 | 0.261369 | 0.332001 | — | — | — |
| identity.test | COMPILE | 0.119909 | 0.287360 | 0.320394 | — | — | — |
| if.test | COMPILE | 0.113568 | 0.248364 | 0.295777 | — | — | — |
| index_of.test | COMPILE | 0.137301 | 0.315054 | 0.378420 | — | — | — |
| inherit.test | COMPILE | 0.116940 | 0.253827 | 0.306025 | — | — | — |
| insert.test | COMPILE | 0.160340 | 0.373190 | 0.438915 | — | — | — |
| insert_range.test | COMPILE | 0.213744 | 0.501955 | 0.625896 | — | — | — |
| int.test | RUN | 0.116369 | 0.274441 | 0.318220 | 0.001862 | 0.001738 | 0.001498 |
| char.test | RUN | 0.115051 | 0.276583 | 0.321815 | 0.001684 | 0.001484 | 0.001688 |
| char_unsigned.test | RUN | 0.118710 | 0.271413 | 0.322609 | 0.001584 | 0.001836 | 0.001868 |
| integral_c.test | RUN | 0.127469 | 0.341357 | 0.422436 | 0.001698 | 0.001714 | 0.001610 |
| integral_c_unsigned.test | RUN | 0.132602 | 0.341960 | 0.412174 | 0.001610 | 0.001716 | 0.001347 |
| is_placeholder.test | COMPILE | 0.118506 | 0.237202 | 0.292580 | — | — | — |
| is_sequence.test | COMPILE | 0.137816 | 0.302004 | 0.362671 | — | — | — |
| iterator_tags.test | COMPILE | 0.119675 | 0.257130 | 0.301464 | — | — | — |
| joint_view.test | COMPILE | 0.167355 | 0.330336 | 0.397475 | — | — | — |
| lambda.test | COMPILE | 0.141359 | 0.318900 | 0.376053 | — | — | — |
| lambda_args.test | COMPILE | 0.131538 | 0.300124 | 0.374876 | — | — | — |
| list.test | COMPILE | 0.130857 | 0.320351 | 0.375392 | — | — | — |
| list_c.test | COMPILE | 0.138564 | 0.301614 | 0.375685 | — | — | — |
| logical.test | COMPILE | 0.111429 | 0.241064 | 0.298365 | — | — | — |
| lower_bound.test | COMPILE | 0.142099 | 0.321297 | 0.375047 | — | — | — |
| map.test | COMPILE | 0.162025 | 0.385538 | 0.472395 | — | — | — |
| max_element.test | COMPILE | 0.137553 | 0.295581 | 0.363651 | — | — | — |
| min_max.test | COMPILE | 0.120814 | 0.266263 | 0.317343 | — | — | — |
| multiset.test | COMPILE | 0.145248 | 0.344704 | 0.391393 | — | — | — |
| next.test | COMPILE | 0.116120 | 0.245634 | 0.299294 | — | — | — |
| no_has_xxx.test | COMPILE | 0.123559 | 0.262753 | 0.329177 | — | — | — |
| numeric_ops.test | COMPILE | 0.130101 | 0.295621 | 0.349131 | — | — | — |
| pair_view.test | COMPILE | 0.150721 | 0.342520 | 0.394169 | — | — | — |
| partition.test | COMPILE | 0.159984 | 0.366650 | 0.442394 | — | — | — |
| pop_front.test | COMPILE | 0.131980 | 0.312369 | 0.358516 | — | — | — |
| push_back.test | COMPILE | 0.115267 | 0.267497 | 0.312812 | — | — | — |
| push_front.test | COMPILE | 0.137737 | 0.310944 | 0.366056 | — | — | — |
| quote.test | COMPILE | 0.120182 | 0.247678 | 0.293469 | — | — | — |
| range_c.test | COMPILE | 0.145009 | 0.318880 | 0.376005 | — | — | — |
| remove.test | COMPILE | 0.150085 | 0.322155 | 0.388099 | — | — | — |
| remove_if.test | COMPILE | 0.157438 | 0.343478 | 0.416162 | — | — | — |
| replace.test | COMPILE | 0.160587 | 0.372837 | 0.448876 | — | — | — |
| replace_if.test | COMPILE | 0.159158 | 0.382683 | 0.451940 | — | — | — |
| reverse.test | COMPILE | 0.155856 | 0.355302 | 0.425703 | — | — | — |
| same_as.test | COMPILE | 0.119945 | 0.272153 | 0.309261 | — | — | — |
| set.test | COMPILE | 0.198557 | 0.499638 | 0.638461 | — | — | — |
| set_c.test | COMPILE | 0.149195 | 0.337877 | 0.413494 | — | — | — |
| single_view.test | COMPILE | 0.135779 | 0.324084 | 0.361680 | — | — | — |
| size.test | COMPILE | 0.131302 | 0.303210 | 0.348676 | — | — | — |
| size_t.test | RUN | 0.120284 | 0.301642 | 0.332589 | 0.001597 | 0.001944 | 0.001706 |
| sizeof.test | COMPILE | 0.113487 | 0.279011 | 0.302122 | — | — | — |
| sort.test | COMPILE | 0.171243 | 0.434579 | 0.471076 | — | — | — |
| stable_partition.test | COMPILE | 0.162594 | 0.398707 | 0.440606 | — | — | — |
| transform.test | COMPILE | 0.167986 | 0.425391 | 0.474613 | — | — | — |
| transform_view.test | COMPILE | 0.140786 | 0.338078 | 0.387568 | — | — | — |
| unique.test | COMPILE | 0.148932 | 0.356356 | 0.394800 | — | — | — |
| unpack_args.test | COMPILE | 0.139168 | 0.326000 | 0.372368 | — | — | — |
| upper_bound.test | COMPILE | 0.144142 | 0.327260 | 0.395258 | — | — | — |
| vector.test | COMPILE | 0.160473 | 0.381856 | 0.488589 | — | — | — |
| vector_c.test | COMPILE | 0.145008 | 0.329413 | 0.406506 | — | — | — |
| zip_view.test | COMPILE | 0.193942 | 0.478852 | 0.575693 | — | — | — |
| string.test | RUN | 0.276074 | 0.903948 | 0.837281 | 0.001403 | 0.001466 | 0.001281 |
| issue_69.test | RUN | 0.015190 | 0.040215 | 0.046691 | 0.000535 | 0.000582 | 0.001776 |
| issue_84.test | RUN | 0.034527 | 0.074226 | 0.077894 | 0.000677 | 0.000608 | 0.001333 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986×† | 0.992×, 0.980× | 1.065× |
| clang | 1.086× | 1.108×, 1.063× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000938s | 0.000944s | 0.000924s | byte equality observed |
| char.test | 10 | 0.000936s | 0.000939s | 0.000909s | byte equality observed |
| char_unsigned.test | 10 | 0.000932s | 0.000931s | 0.000926s | byte equality observed |
| for_each.test | 10 | 0.000962s | 0.000952s | 0.000944s | byte equality observed |
| int.test | 10 | 0.000948s | 0.000957s | 0.000920s | byte equality observed |
| integral_c.test | 10 | 0.000950s | 0.000964s | 0.000920s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000944s | 0.000965s | 0.000911s | byte equality observed |
| issue_69.test | 10 | 0.000461s | 0.000452s | 0.000891s | byte equality observed |
| issue_84.test | 10 | 0.000451s | 0.000451s | 0.000905s | byte equality observed |
| size_t.test | 10 | 0.000960s | 0.000991s | 0.000894s | byte equality observed |
| string.test | 10 | 0.000938s | 0.000965s | 0.000903s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
