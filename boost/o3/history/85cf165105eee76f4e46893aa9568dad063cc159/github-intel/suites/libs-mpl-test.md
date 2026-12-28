# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.274625 | 0.861457 | 0.832101 | — | — | — |
| largest_int.test | COMPILE | 0.094225 | 0.239967 | 0.285762 | — | — | — |
| msvc_is_class.test | COMPILE | 0.011811 | 0.029316 | 0.035452 | — | — | — |
| template_arity.test | COMPILE | 0.097111 | 0.235652 | 0.290484 | — | — | — |
| is_seq.test | COMPILE | 0.003602 | 0.009990 | 0.022845 | — | — | — |
| token_equal.test | COMPILE | 0.003629 | 0.010528 | 0.023309 | — | — | — |
| advance.test | COMPILE | 0.103958 | 0.266113 | 0.332834 | — | — | — |
| always.test | COMPILE | 0.106043 | 0.272085 | 0.321671 | — | — | — |
| apply.test | COMPILE | 0.111790 | 0.280938 | 0.351918 | — | — | — |
| apply_wrap.test | COMPILE | 0.100260 | 0.239480 | 0.289728 | — | — | — |
| arithmetic.test | COMPILE | 0.106122 | 0.271649 | 0.336993 | — | — | — |
| as_sequence.test | COMPILE | 0.114448 | 0.295757 | 0.357715 | — | — | — |
| assert.test | COMPILE | 0.027292 | 0.055830 | 0.065396 | — | — | — |
| at.test | COMPILE | 0.114099 | 0.293814 | 0.355533 | — | — | — |
| back.test | COMPILE | 0.108239 | 0.278774 | 0.335431 | — | — | — |
| bind.test | COMPILE | 0.107401 | 0.263602 | 0.330350 | — | — | — |
| bitwise.test | COMPILE | 0.106920 | 0.273532 | 0.337881 | — | — | — |
| bool.test | RUN | 0.096414 | 0.239303 | 0.306537 | 0.001161 | 0.001281 | 0.001245 |
| comparison.test | COMPILE | 0.103125 | 0.272760 | 0.329244 | — | — | — |
| contains.test | COMPILE | 0.127027 | 0.330958 | 0.398588 | — | — | — |
| copy.test | COMPILE | 0.153359 | 0.397932 | 0.477929 | — | — | — |
| copy_if.test | COMPILE | 0.133618 | 0.359598 | 0.421541 | — | — | — |
| count.test | COMPILE | 0.129712 | 0.325354 | 0.405290 | — | — | — |
| count_if.test | COMPILE | 0.134229 | 0.345782 | 0.420776 | — | — | — |
| deque.test | COMPILE | 0.130745 | 0.335934 | 0.401208 | — | — | — |
| distance.test | COMPILE | 0.117528 | 0.302054 | 0.365384 | — | — | — |
| empty.test | COMPILE | 0.106088 | 0.268237 | 0.324619 | — | — | — |
| equal.test | COMPILE | 0.121433 | 0.310182 | 0.377050 | — | — | — |
| erase.test | COMPILE | 0.139551 | 0.363639 | 0.447096 | — | — | — |
| erase_range.test | COMPILE | 0.128697 | 0.342780 | 0.409569 | — | — | — |
| eval_if.test | COMPILE | 0.100190 | 0.239378 | 0.309647 | — | — | — |
| filter_view.test | COMPILE | 0.130189 | 0.350223 | 0.415274 | — | — | — |
| find.test | COMPILE | 0.130733 | 0.330433 | 0.408000 | — | — | — |
| find_if.test | COMPILE | 0.132864 | 0.343967 | 0.424923 | — | — | — |
| fold.test | COMPILE | 0.137012 | 0.352954 | 0.431083 | — | — | — |
| for_each.test | RUN | 0.201767 | 0.518383 | 0.679343 | 0.001154 | 0.001244 | 0.001333 |
| front.test | COMPILE | 0.101819 | 0.284563 | 0.339397 | — | — | — |
| get_tag_def.test | COMPILE | 0.095729 | 0.240087 | 0.302645 | — | — | — |
| has_xxx.test | COMPILE | 0.105238 | 0.259607 | 0.339413 | — | — | — |
| identity.test | COMPILE | 0.102834 | 0.266725 | 0.338432 | — | — | — |
| if.test | COMPILE | 0.094123 | 0.240446 | 0.301709 | — | — | — |
| index_of.test | COMPILE | 0.121252 | 0.314191 | 0.378521 | — | — | — |
| inherit.test | COMPILE | 0.100643 | 0.244477 | 0.309342 | — | — | — |
| insert.test | COMPILE | 0.142150 | 0.372497 | 0.453588 | — | — | — |
| insert_range.test | COMPILE | 0.190355 | 0.503892 | 0.647526 | — | — | — |
| int.test | RUN | 0.104024 | 0.279752 | 0.322020 | 0.001346 | 0.001073 | 0.001117 |
| char.test | RUN | 0.102734 | 0.267371 | 0.329184 | 0.001237 | 0.001196 | 0.001214 |
| char_unsigned.test | RUN | 0.103073 | 0.271754 | 0.329879 | 0.001056 | 0.001227 | 0.001251 |
| integral_c.test | RUN | 0.112300 | 0.355024 | 0.406680 | 0.001141 | 0.001134 | 0.001253 |
| integral_c_unsigned.test | RUN | 0.104988 | 0.354662 | 0.401193 | 0.001068 | 0.001180 | 0.001199 |
| is_placeholder.test | COMPILE | 0.096737 | 0.240088 | 0.299727 | — | — | — |
| is_sequence.test | COMPILE | 0.116017 | 0.298763 | 0.356019 | — | — | — |
| iterator_tags.test | COMPILE | 0.099090 | 0.253261 | 0.302010 | — | — | — |
| joint_view.test | COMPILE | 0.126660 | 0.339928 | 0.406917 | — | — | — |
| lambda.test | COMPILE | 0.122411 | 0.306825 | 0.384740 | — | — | — |
| lambda_args.test | COMPILE | 0.107405 | 0.297277 | 0.381979 | — | — | — |
| list.test | COMPILE | 0.117994 | 0.307845 | 0.362813 | — | — | — |
| list_c.test | COMPILE | 0.117091 | 0.299567 | 0.384010 | — | — | — |
| logical.test | COMPILE | 0.096783 | 0.246080 | 0.297898 | — | — | — |
| lower_bound.test | COMPILE | 0.125948 | 0.320475 | 0.379428 | — | — | — |
| map.test | COMPILE | 0.135444 | 0.395166 | 0.482975 | — | — | — |
| max_element.test | COMPILE | 0.117601 | 0.301818 | 0.375497 | — | — | — |
| min_max.test | COMPILE | 0.101190 | 0.255032 | 0.298158 | — | — | — |
| multiset.test | COMPILE | 0.124637 | 0.342876 | 0.396886 | — | — | — |
| next.test | COMPILE | 0.096432 | 0.243344 | 0.302985 | — | — | — |
| no_has_xxx.test | COMPILE | 0.103862 | 0.263856 | 0.339251 | — | — | — |
| numeric_ops.test | COMPILE | 0.114780 | 0.294584 | 0.351177 | — | — | — |
| pair_view.test | COMPILE | 0.123583 | 0.342122 | 0.407874 | — | — | — |
| partition.test | COMPILE | 0.141216 | 0.362177 | 0.451670 | — | — | — |
| pop_front.test | COMPILE | 0.111161 | 0.301957 | 0.373446 | — | — | — |
| push_back.test | COMPILE | 0.099343 | 0.258394 | 0.310342 | — | — | — |
| push_front.test | COMPILE | 0.118041 | 0.307402 | 0.374268 | — | — | — |
| quote.test | COMPILE | 0.096566 | 0.244008 | 0.303863 | — | — | — |
| range_c.test | COMPILE | 0.121960 | 0.324200 | 0.386407 | — | — | — |
| remove.test | COMPILE | 0.124699 | 0.337570 | 0.410400 | — | — | — |
| remove_if.test | COMPILE | 0.130818 | 0.351265 | 0.428529 | — | — | — |
| replace.test | COMPILE | 0.138338 | 0.375480 | 0.452991 | — | — | — |
| replace_if.test | COMPILE | 0.143538 | 0.391773 | 0.464028 | — | — | — |
| reverse.test | COMPILE | 0.138538 | 0.354930 | 0.436089 | — | — | — |
| same_as.test | COMPILE | 0.103552 | 0.266485 | 0.322100 | — | — | — |
| set.test | COMPILE | 0.176333 | 0.509191 | 0.650503 | — | — | — |
| set_c.test | COMPILE | 0.134512 | 0.345515 | 0.430288 | — | — | — |
| single_view.test | COMPILE | 0.121066 | 0.321723 | 0.383633 | — | — | — |
| size.test | COMPILE | 0.117649 | 0.301324 | 0.360177 | — | — | — |
| size_t.test | RUN | 0.099816 | 0.277765 | 0.338220 | 0.001208 | 0.001108 | 0.001228 |
| sizeof.test | COMPILE | 0.095434 | 0.243947 | 0.304035 | — | — | — |
| sort.test | COMPILE | 0.149415 | 0.397826 | 0.482750 | — | — | — |
| stable_partition.test | COMPILE | 0.138256 | 0.378035 | 0.448315 | — | — | — |
| transform.test | COMPILE | 0.146217 | 0.388671 | 0.492369 | — | — | — |
| transform_view.test | COMPILE | 0.126479 | 0.318964 | 0.392560 | — | — | — |
| unique.test | COMPILE | 0.129193 | 0.344992 | 0.403857 | — | — | — |
| unpack_args.test | COMPILE | 0.119810 | 0.315583 | 0.378143 | — | — | — |
| upper_bound.test | COMPILE | 0.122623 | 0.315094 | 0.386395 | — | — | — |
| vector.test | COMPILE | 0.141749 | 0.383843 | 0.463285 | — | — | — |
| vector_c.test | COMPILE | 0.120530 | 0.310570 | 0.388199 | — | — | — |
| zip_view.test | COMPILE | 0.170200 | 0.482042 | 0.561915 | — | — | — |
| string.test | RUN | 0.274014 | 0.938060 | 0.854756 | 0.000876 | 0.000897 | 0.000929 |
| issue_69.test | RUN | 0.011589 | 0.035224 | 0.038992 | 0.000381 | 0.000440 | 0.001168 |
| issue_84.test | RUN | 0.027474 | 0.071133 | 0.073521 | 0.000418 | 0.000376 | 0.000875 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.977×, 1.000× | 0.997× |
| clang | 1.084× | 1.089×, 1.078× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000798s | 0.000770s | 0.000812s | byte equality observed |
| char.test | 10 | 0.000819s | 0.000773s | 0.000822s | byte equality observed |
| char_unsigned.test | 10 | 0.000823s | 0.000751s | 0.000810s | byte equality observed |
| for_each.test | 10 | 0.000831s | 0.000806s | 0.000816s | byte equality observed |
| int.test | 10 | 0.000825s | 0.000799s | 0.000819s | byte equality observed |
| integral_c.test | 10 | 0.000796s | 0.000792s | 0.000810s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000798s | 0.000781s | 0.000788s | byte equality observed |
| issue_69.test | 10 | 0.000366s | 0.000364s | 0.000780s | byte equality observed |
| issue_84.test | 10 | 0.000360s | 0.000370s | 0.000749s | byte equality observed |
| size_t.test | 10 | 0.000790s | 0.000777s | 0.000775s | byte equality observed |
| string.test | 10 | 0.000803s | 0.000799s | 0.000790s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
