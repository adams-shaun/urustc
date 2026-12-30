# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.256271 | 0.790901 | 0.735585 | — | — | — |
| largest_int.test | COMPILE | 0.099258 | 0.219054 | 0.249838 | — | — | — |
| msvc_is_class.test | COMPILE | 0.012705 | 0.031990 | 0.032715 | — | — | — |
| template_arity.test | COMPILE | 0.099689 | 0.216708 | 0.251427 | — | — | — |
| is_seq.test | COMPILE | 0.004230 | 0.011562 | 0.023964 | — | — | — |
| token_equal.test | COMPILE | 0.004402 | 0.012020 | 0.024406 | — | — | — |
| advance.test | COMPILE | 0.108086 | 0.254728 | 0.298419 | — | — | — |
| always.test | COMPILE | 0.110017 | 0.250134 | 0.299709 | — | — | — |
| apply.test | COMPILE | 0.116366 | 0.269717 | 0.306951 | — | — | — |
| apply_wrap.test | COMPILE | 0.101435 | 0.226536 | 0.282190 | — | — | — |
| arithmetic.test | COMPILE | 0.113140 | 0.254852 | 0.305979 | — | — | — |
| as_sequence.test | COMPILE | 0.118708 | 0.286344 | 0.303930 | — | — | — |
| assert.test | COMPILE | 0.029502 | 0.057858 | 0.068299 | — | — | — |
| at.test | COMPILE | 0.116454 | 0.273341 | 0.320801 | — | — | — |
| back.test | COMPILE | 0.106242 | 0.264844 | 0.305612 | — | — | — |
| bind.test | COMPILE | 0.106349 | 0.248174 | 0.290055 | — | — | — |
| bitwise.test | COMPILE | 0.106626 | 0.257463 | 0.301221 | — | — | — |
| bool.test | RUN | 0.100256 | 0.226912 | 0.274133 | 0.001635 | 0.001354 | 0.001508 |
| comparison.test | COMPILE | 0.106601 | 0.258461 | 0.291674 | — | — | — |
| contains.test | COMPILE | 0.129100 | 0.306076 | 0.352568 | — | — | — |
| copy.test | COMPILE | 0.152807 | 0.368586 | 0.431477 | — | — | — |
| copy_if.test | COMPILE | 0.135366 | 0.328429 | 0.387127 | — | — | — |
| count.test | COMPILE | 0.128457 | 0.310062 | 0.365624 | — | — | — |
| count_if.test | COMPILE | 0.133154 | 0.316017 | 0.387713 | — | — | — |
| deque.test | COMPILE | 0.126153 | 0.314573 | 0.362943 | — | — | — |
| distance.test | COMPILE | 0.119268 | 0.285643 | 0.349863 | — | — | — |
| empty.test | COMPILE | 0.104762 | 0.249388 | 0.312576 | — | — | — |
| equal.test | COMPILE | 0.123729 | 0.299759 | 0.358673 | — | — | — |
| erase.test | COMPILE | 0.142451 | 0.358681 | 0.399596 | — | — | — |
| erase_range.test | COMPILE | 0.134514 | 0.345334 | 0.377334 | — | — | — |
| eval_if.test | COMPILE | 0.101247 | 0.252047 | 0.275295 | — | — | — |
| filter_view.test | COMPILE | 0.133171 | 0.339441 | 0.367169 | — | — | — |
| find.test | COMPILE | 0.132922 | 0.308975 | 0.359864 | — | — | — |
| find_if.test | COMPILE | 0.133813 | 0.320285 | 0.366722 | — | — | — |
| fold.test | COMPILE | 0.140693 | 0.335872 | 0.399965 | — | — | — |
| for_each.test | RUN | 0.202452 | 0.500563 | 0.610792 | 0.001455 | 0.001509 | 0.001492 |
| front.test | COMPILE | 0.112909 | 0.269823 | 0.310682 | — | — | — |
| get_tag_def.test | COMPILE | 0.100440 | 0.243289 | 0.260942 | — | — | — |
| has_xxx.test | COMPILE | 0.110736 | 0.247808 | 0.299778 | — | — | — |
| identity.test | COMPILE | 0.113143 | 0.268079 | 0.295031 | — | — | — |
| if.test | COMPILE | 0.101361 | 0.227208 | 0.269402 | — | — | — |
| index_of.test | COMPILE | 0.121830 | 0.292352 | 0.334164 | — | — | — |
| inherit.test | COMPILE | 0.103954 | 0.236356 | 0.274369 | — | — | — |
| insert.test | COMPILE | 0.144469 | 0.350702 | 0.398997 | — | — | — |
| insert_range.test | COMPILE | 0.192524 | 0.462044 | 0.583961 | — | — | — |
| int.test | RUN | 0.105375 | 0.258564 | 0.299919 | 0.001605 | 0.001550 | 0.001463 |
| char.test | RUN | 0.107882 | 0.258554 | 0.296040 | 0.001431 | 0.001544 | 0.001357 |
| char_unsigned.test | RUN | 0.108973 | 0.259442 | 0.300549 | 0.001572 | 0.001762 | 0.001574 |
| integral_c.test | RUN | 0.116650 | 0.326375 | 0.352329 | 0.001408 | 0.001754 | 0.001497 |
| integral_c_unsigned.test | RUN | 0.117580 | 0.326373 | 0.363312 | 0.001712 | 0.001570 | 0.001416 |
| is_placeholder.test | COMPILE | 0.100557 | 0.238153 | 0.280299 | — | — | — |
| is_sequence.test | COMPILE | 0.124970 | 0.293004 | 0.310695 | — | — | — |
| iterator_tags.test | COMPILE | 0.108394 | 0.235013 | 0.274086 | — | — | — |
| joint_view.test | COMPILE | 0.137142 | 0.308224 | 0.371996 | — | — | — |
| lambda.test | COMPILE | 0.124176 | 0.289270 | 0.350411 | — | — | — |
| lambda_args.test | COMPILE | 0.118494 | 0.285580 | 0.325798 | — | — | — |
| list.test | COMPILE | 0.124345 | 0.297534 | 0.340571 | — | — | — |
| list_c.test | COMPILE | 0.125307 | 0.284100 | 0.362950 | — | — | — |
| logical.test | COMPILE | 0.102017 | 0.228336 | 0.281608 | — | — | — |
| lower_bound.test | COMPILE | 0.127877 | 0.303738 | 0.362851 | — | — | — |
| map.test | COMPILE | 0.149998 | 0.367227 | 0.445766 | — | — | — |
| max_element.test | COMPILE | 0.123642 | 0.290067 | 0.332412 | — | — | — |
| min_max.test | COMPILE | 0.106560 | 0.242929 | 0.278690 | — | — | — |
| multiset.test | COMPILE | 0.131829 | 0.320703 | 0.359905 | — | — | — |
| next.test | COMPILE | 0.104610 | 0.230776 | 0.272610 | — | — | — |
| no_has_xxx.test | COMPILE | 0.110155 | 0.243456 | 0.293737 | — | — | — |
| numeric_ops.test | COMPILE | 0.119302 | 0.281618 | 0.330286 | — | — | — |
| pair_view.test | COMPILE | 0.136445 | 0.308741 | 0.362056 | — | — | — |
| partition.test | COMPILE | 0.142173 | 0.346815 | 0.399795 | — | — | — |
| pop_front.test | COMPILE | 0.118905 | 0.287158 | 0.320628 | — | — | — |
| push_back.test | COMPILE | 0.103845 | 0.244245 | 0.281423 | — | — | — |
| push_front.test | COMPILE | 0.123951 | 0.284801 | 0.343678 | — | — | — |
| quote.test | COMPILE | 0.105521 | 0.230040 | 0.286618 | — | — | — |
| range_c.test | COMPILE | 0.127658 | 0.307917 | 0.355045 | — | — | — |
| remove.test | COMPILE | 0.134821 | 0.322769 | 0.369945 | — | — | — |
| remove_if.test | COMPILE | 0.140329 | 0.323061 | 0.377184 | — | — | — |
| replace.test | COMPILE | 0.146018 | 0.354425 | 0.409009 | — | — | — |
| replace_if.test | COMPILE | 0.146417 | 0.367751 | 0.410453 | — | — | — |
| reverse.test | COMPILE | 0.134326 | 0.342672 | 0.385243 | — | — | — |
| same_as.test | COMPILE | 0.111492 | 0.256066 | 0.292574 | — | — | — |
| set.test | COMPILE | 0.181284 | 0.468206 | 0.560025 | — | — | — |
| set_c.test | COMPILE | 0.137299 | 0.332820 | 0.382251 | — | — | — |
| single_view.test | COMPILE | 0.124664 | 0.299407 | 0.348320 | — | — | — |
| size.test | COMPILE | 0.121723 | 0.289173 | 0.322578 | — | — | — |
| size_t.test | RUN | 0.107796 | 0.268049 | 0.293783 | 0.001473 | 0.001724 | 0.001667 |
| sizeof.test | COMPILE | 0.102231 | 0.233842 | 0.264189 | — | — | — |
| sort.test | COMPILE | 0.150997 | 0.380880 | 0.430748 | — | — | — |
| stable_partition.test | COMPILE | 0.143572 | 0.367327 | 0.403164 | — | — | — |
| transform.test | COMPILE | 0.149697 | 0.380283 | 0.438273 | — | — | — |
| transform_view.test | COMPILE | 0.124021 | 0.305526 | 0.346789 | — | — | — |
| unique.test | COMPILE | 0.131380 | 0.328305 | 0.361261 | — | — | — |
| unpack_args.test | COMPILE | 0.121370 | 0.308281 | 0.336130 | — | — | — |
| upper_bound.test | COMPILE | 0.128417 | 0.299679 | 0.344812 | — | — | — |
| vector.test | COMPILE | 0.140782 | 0.350302 | 0.404533 | — | — | — |
| vector_c.test | COMPILE | 0.126794 | 0.303443 | 0.355570 | — | — | — |
| zip_view.test | COMPILE | 0.171691 | 0.446471 | 0.500912 | — | — | — |
| string.test | RUN | 0.262409 | 0.866179 | 0.742787 | 0.001148 | 0.001292 | 0.001103 |
| issue_69.test | RUN | 0.013659 | 0.040054 | 0.039441 | 0.000477 | 0.000585 | 0.001503 |
| issue_84.test | RUN | 0.022093 | 0.070121 | 0.071145 | 0.000500 | 0.000484 | 0.001115 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.980×, 0.992× | 1.018× |
| clang | 1.098× | 1.111×, 1.086× | 1.020× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000900s | 0.000896s | 0.000942s | byte equality observed |
| char.test | 10 | 0.000905s | 0.000888s | 0.000931s | byte equality observed |
| char_unsigned.test | 10 | 0.000899s | 0.000891s | 0.000921s | byte equality observed |
| for_each.test | 10 | 0.000924s | 0.000933s | 0.000910s | byte equality observed |
| int.test | 10 | 0.000888s | 0.000886s | 0.000885s | byte equality observed |
| integral_c.test | 10 | 0.000898s | 0.000902s | 0.000914s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000918s | 0.000893s | 0.000890s | byte equality observed |
| issue_69.test | 10 | 0.000429s | 0.000434s | 0.000875s | byte equality observed |
| issue_84.test | 10 | 0.000438s | 0.000436s | 0.000893s | byte equality observed |
| size_t.test | 10 | 0.000911s | 0.000930s | 0.000909s | byte equality observed |
| string.test | 10 | 0.000910s | 0.000908s | 0.000904s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
