# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.255161 | 0.784127 | 0.670708 | — | — | — |
| largest_int.test | COMPILE | 0.107880 | 0.220802 | 0.261981 | — | — | — |
| msvc_is_class.test | COMPILE | 0.013322 | 0.029988 | 0.032297 | — | — | — |
| template_arity.test | COMPILE | 0.106743 | 0.215209 | 0.253493 | — | — | — |
| is_seq.test | COMPILE | 0.004258 | 0.012183 | 0.022967 | — | — | — |
| token_equal.test | COMPILE | 0.004280 | 0.011717 | 0.022176 | — | — | — |
| advance.test | COMPILE | 0.116267 | 0.251409 | 0.283204 | — | — | — |
| always.test | COMPILE | 0.113428 | 0.244997 | 0.287617 | — | — | — |
| apply.test | COMPILE | 0.121541 | 0.268251 | 0.302485 | — | — | — |
| apply_wrap.test | COMPILE | 0.108958 | 0.223263 | 0.257478 | — | — | — |
| arithmetic.test | COMPILE | 0.114479 | 0.249949 | 0.281482 | — | — | — |
| as_sequence.test | COMPILE | 0.124692 | 0.276966 | 0.287360 | — | — | — |
| assert.test | COMPILE | 0.030800 | 0.056077 | 0.058567 | — | — | — |
| at.test | COMPILE | 0.123811 | 0.265636 | 0.299895 | — | — | — |
| back.test | COMPILE | 0.116910 | 0.255442 | 0.281980 | — | — | — |
| bind.test | COMPILE | 0.114547 | 0.248930 | 0.275099 | — | — | — |
| bitwise.test | COMPILE | 0.113656 | 0.254302 | 0.277962 | — | — | — |
| bool.test | RUN | 0.108177 | 0.219947 | 0.253918 | 0.001430 | 0.001652 | 0.001374 |
| comparison.test | COMPILE | 0.113114 | 0.246777 | 0.270196 | — | — | — |
| contains.test | COMPILE | 0.133286 | 0.306425 | 0.315920 | — | — | — |
| copy.test | COMPILE | 0.158692 | 0.364915 | 0.413455 | — | — | — |
| copy_if.test | COMPILE | 0.141026 | 0.316779 | 0.358680 | — | — | — |
| count.test | COMPILE | 0.136008 | 0.301025 | 0.340500 | — | — | — |
| count_if.test | COMPILE | 0.144234 | 0.314511 | 0.356816 | — | — | — |
| deque.test | COMPILE | 0.138890 | 0.303885 | 0.333596 | — | — | — |
| distance.test | COMPILE | 0.125686 | 0.272103 | 0.303576 | — | — | — |
| empty.test | COMPILE | 0.113524 | 0.241570 | 0.264741 | — | — | — |
| equal.test | COMPILE | 0.136563 | 0.290742 | 0.311239 | — | — | — |
| erase.test | COMPILE | 0.152527 | 0.352359 | 0.373913 | — | — | — |
| erase_range.test | COMPILE | 0.147312 | 0.364001 | 0.343056 | — | — | — |
| eval_if.test | COMPILE | 0.107754 | 0.272967 | 0.262750 | — | — | — |
| filter_view.test | COMPILE | 0.138511 | 0.349947 | 0.353284 | — | — | — |
| find.test | COMPILE | 0.142183 | 0.298190 | 0.333929 | — | — | — |
| find_if.test | COMPILE | 0.141454 | 0.312210 | 0.346972 | — | — | — |
| fold.test | COMPILE | 0.140935 | 0.315300 | 0.364356 | — | — | — |
| for_each.test | RUN | 0.215651 | 0.469044 | 0.585642 | 0.001804 | 0.001661 | 0.001618 |
| front.test | COMPILE | 0.116365 | 0.253629 | 0.294969 | — | — | — |
| get_tag_def.test | COMPILE | 0.107299 | 0.223302 | 0.261509 | — | — | — |
| has_xxx.test | COMPILE | 0.116481 | 0.243401 | 0.306840 | — | — | — |
| identity.test | COMPILE | 0.120520 | 0.253149 | 0.295102 | — | — | — |
| if.test | COMPILE | 0.108825 | 0.221485 | 0.270598 | — | — | — |
| index_of.test | COMPILE | 0.133475 | 0.293903 | 0.325489 | — | — | — |
| inherit.test | COMPILE | 0.116764 | 0.224107 | 0.265812 | — | — | — |
| insert.test | COMPILE | 0.158075 | 0.343741 | 0.383579 | — | — | — |
| insert_range.test | COMPILE | 0.212906 | 0.442579 | 0.554098 | — | — | — |
| int.test | RUN | 0.112874 | 0.245808 | 0.290001 | 0.001733 | 0.001511 | 0.001257 |
| char.test | RUN | 0.119811 | 0.248361 | 0.279833 | 0.001689 | 0.001233 | 0.001556 |
| char_unsigned.test | RUN | 0.115971 | 0.249926 | 0.285034 | 0.001804 | 0.001663 | 0.001583 |
| integral_c.test | RUN | 0.133697 | 0.315953 | 0.356676 | 0.001546 | 0.001674 | 0.001486 |
| integral_c_unsigned.test | RUN | 0.133457 | 0.315011 | 0.354784 | 0.001474 | 0.001510 | 0.001374 |
| is_placeholder.test | COMPILE | 0.114220 | 0.223390 | 0.245968 | — | — | — |
| is_sequence.test | COMPILE | 0.129449 | 0.271964 | 0.311472 | — | — | — |
| iterator_tags.test | COMPILE | 0.116052 | 0.230124 | 0.269322 | — | — | — |
| joint_view.test | COMPILE | 0.146175 | 0.307527 | 0.357799 | — | — | — |
| lambda.test | COMPILE | 0.143030 | 0.283155 | 0.340017 | — | — | — |
| lambda_args.test | COMPILE | 0.135029 | 0.271659 | 0.324208 | — | — | — |
| list.test | COMPILE | 0.136013 | 0.295656 | 0.332799 | — | — | — |
| list_c.test | COMPILE | 0.131686 | 0.276596 | 0.340612 | — | — | — |
| logical.test | COMPILE | 0.113346 | 0.221571 | 0.272881 | — | — | — |
| lower_bound.test | COMPILE | 0.137264 | 0.291410 | 0.335146 | — | — | — |
| map.test | COMPILE | 0.160679 | 0.358604 | 0.426975 | — | — | — |
| max_element.test | COMPILE | 0.136927 | 0.278039 | 0.335070 | — | — | — |
| min_max.test | COMPILE | 0.114974 | 0.226652 | 0.291115 | — | — | — |
| multiset.test | COMPILE | 0.146452 | 0.307829 | 0.355614 | — | — | — |
| next.test | COMPILE | 0.115399 | 0.222493 | 0.272075 | — | — | — |
| no_has_xxx.test | COMPILE | 0.120620 | 0.236958 | 0.284927 | — | — | — |
| numeric_ops.test | COMPILE | 0.127742 | 0.272158 | 0.318248 | — | — | — |
| pair_view.test | COMPILE | 0.159840 | 0.300984 | 0.343843 | — | — | — |
| partition.test | COMPILE | 0.167452 | 0.335499 | 0.386270 | — | — | — |
| pop_front.test | COMPILE | 0.131531 | 0.280069 | 0.322168 | — | — | — |
| push_back.test | COMPILE | 0.114497 | 0.232572 | 0.262714 | — | — | — |
| push_front.test | COMPILE | 0.132299 | 0.266871 | 0.365124 | — | — | — |
| quote.test | COMPILE | 0.111484 | 0.212385 | 0.297534 | — | — | — |
| range_c.test | COMPILE | 0.134810 | 0.294065 | 0.347979 | — | — | — |
| remove.test | COMPILE | 0.143810 | 0.301372 | 0.367671 | — | — | — |
| remove_if.test | COMPILE | 0.146168 | 0.316122 | 0.384597 | — | — | — |
| replace.test | COMPILE | 0.158283 | 0.339054 | 0.410493 | — | — | — |
| replace_if.test | COMPILE | 0.155863 | 0.352776 | 0.416627 | — | — | — |
| reverse.test | COMPILE | 0.151384 | 0.328762 | 0.383069 | — | — | — |
| same_as.test | COMPILE | 0.121562 | 0.240958 | 0.286712 | — | — | — |
| set.test | COMPILE | 0.204568 | 0.445489 | 0.581298 | — | — | — |
| set_c.test | COMPILE | 0.150044 | 0.309959 | 0.377531 | — | — | — |
| single_view.test | COMPILE | 0.135275 | 0.295595 | 0.335587 | — | — | — |
| size.test | COMPILE | 0.131427 | 0.279360 | 0.318150 | — | — | — |
| size_t.test | RUN | 0.114563 | 0.253694 | 0.305947 | 0.001692 | 0.001523 | 0.001668 |
| sizeof.test | COMPILE | 0.108248 | 0.222960 | 0.276272 | — | — | — |
| sort.test | COMPILE | 0.180234 | 0.353553 | 0.438183 | — | — | — |
| stable_partition.test | COMPILE | 0.196112 | 0.345991 | 0.416447 | — | — | — |
| transform.test | COMPILE | 0.166452 | 0.363351 | 0.432509 | — | — | — |
| transform_view.test | COMPILE | 0.137767 | 0.291605 | 0.347758 | — | — | — |
| unique.test | COMPILE | 0.144638 | 0.306570 | 0.349850 | — | — | — |
| unpack_args.test | COMPILE | 0.130937 | 0.293880 | 0.315708 | — | — | — |
| upper_bound.test | COMPILE | 0.134924 | 0.281872 | 0.344925 | — | — | — |
| vector.test | COMPILE | 0.151854 | 0.334442 | 0.414054 | — | — | — |
| vector_c.test | COMPILE | 0.145352 | 0.271631 | 0.357712 | — | — | — |
| zip_view.test | COMPILE | 0.189368 | 0.408551 | 0.515957 | — | — | — |
| string.test | RUN | 0.283716 | 0.859662 | 0.741878 | 0.001640 | 0.001092 | 0.001133 |
| issue_69.test | RUN | 0.015102 | 0.038941 | 0.041076 | 0.000569 | 0.000698 | 0.001389 |
| issue_84.test | RUN | 0.035547 | 0.068529 | 0.071930 | 0.000637 | 0.000448 | 0.001134 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005×† | 0.977×, 1.032× | 1.010× |
| clang | 1.101× | 1.098×, 1.104× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000838s | 0.000824s | 0.000829s | byte equality observed |
| char.test | 10 | 0.000821s | 0.000837s | 0.000841s | byte equality observed |
| char_unsigned.test | 10 | 0.000849s | 0.000848s | 0.000836s | byte equality observed |
| for_each.test | 10 | 0.000838s | 0.000856s | 0.000846s | byte equality observed |
| int.test | 10 | 0.000835s | 0.000837s | 0.000837s | byte equality observed |
| integral_c.test | 10 | 0.000830s | 0.000851s | 0.000838s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000849s | 0.000847s | 0.000848s | byte equality observed |
| issue_69.test | 10 | 0.000392s | 0.000401s | 0.000824s | byte equality observed |
| issue_84.test | 10 | 0.000394s | 0.000395s | 0.000801s | byte equality observed |
| size_t.test | 10 | 0.000834s | 0.000847s | 0.000855s | byte equality observed |
| string.test | 10 | 0.000834s | 0.000825s | 0.000830s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
