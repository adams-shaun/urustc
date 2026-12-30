# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.346132 | 0.988292 | 1.022328 | — | — | — |
| largest_int.test | COMPILE | 0.128831 | 0.292327 | 0.352451 | — | — | — |
| msvc_is_class.test | COMPILE | 0.015461 | 0.036315 | 0.042463 | — | — | — |
| template_arity.test | COMPILE | 0.124574 | 0.286958 | 0.348177 | — | — | — |
| is_seq.test | COMPILE | 0.005262 | 0.013439 | 0.026172 | — | — | — |
| token_equal.test | COMPILE | 0.004957 | 0.013479 | 0.027415 | — | — | — |
| advance.test | COMPILE | 0.137131 | 0.313471 | 0.411884 | — | — | — |
| always.test | COMPILE | 0.139094 | 0.313744 | 0.408411 | — | — | — |
| apply.test | COMPILE | 0.149620 | 0.343025 | 0.449595 | — | — | — |
| apply_wrap.test | COMPILE | 0.130043 | 0.279988 | 0.388021 | — | — | — |
| arithmetic.test | COMPILE | 0.139825 | 0.325145 | 0.417817 | — | — | — |
| as_sequence.test | COMPILE | 0.147924 | 0.347760 | 0.431474 | — | — | — |
| assert.test | COMPILE | 0.036277 | 0.075204 | 0.085346 | — | — | — |
| at.test | COMPILE | 0.149400 | 0.343588 | 0.444828 | — | — | — |
| back.test | COMPILE | 0.140849 | 0.335277 | 0.429132 | — | — | — |
| bind.test | COMPILE | 0.138331 | 0.316876 | 0.421985 | — | — | — |
| bitwise.test | COMPILE | 0.139324 | 0.327173 | 0.429768 | — | — | — |
| bool.test | RUN | 0.129108 | 0.288260 | 0.373854 | 0.001558 | 0.001614 | 0.001487 |
| comparison.test | COMPILE | 0.136496 | 0.323131 | 0.419936 | — | — | — |
| contains.test | COMPILE | 0.165093 | 0.384278 | 0.502887 | — | — | — |
| copy.test | COMPILE | 0.198747 | 0.475517 | 0.582383 | — | — | — |
| copy_if.test | COMPILE | 0.177661 | 0.399763 | 0.538463 | — | — | — |
| count.test | COMPILE | 0.168802 | 0.374180 | 0.501983 | — | — | — |
| count_if.test | COMPILE | 0.177991 | 0.398343 | 0.532838 | — | — | — |
| deque.test | COMPILE | 0.169784 | 0.400310 | 0.509779 | — | — | — |
| distance.test | COMPILE | 0.159216 | 0.362983 | 0.468647 | — | — | — |
| empty.test | COMPILE | 0.137441 | 0.321050 | 0.404985 | — | — | — |
| equal.test | COMPILE | 0.162702 | 0.362401 | 0.486560 | — | — | — |
| erase.test | COMPILE | 0.186371 | 0.433560 | 0.560566 | — | — | — |
| erase_range.test | COMPILE | 0.177320 | 0.413869 | 0.531273 | — | — | — |
| eval_if.test | COMPILE | 0.133045 | 0.296126 | 0.375985 | — | — | — |
| filter_view.test | COMPILE | 0.174484 | 0.404422 | 0.514902 | — | — | — |
| find.test | COMPILE | 0.171317 | 0.390317 | 0.499324 | — | — | — |
| find_if.test | COMPILE | 0.174125 | 0.400677 | 0.517797 | — | — | — |
| fold.test | COMPILE | 0.182279 | 0.425993 | 0.551629 | — | — | — |
| for_each.test | RUN | 0.260473 | 0.607827 | 0.849801 | 0.001782 | 0.001695 | 0.001689 |
| front.test | COMPILE | 0.143713 | 0.346670 | 0.424060 | — | — | — |
| get_tag_def.test | COMPILE | 0.130966 | 0.279813 | 0.397003 | — | — | — |
| has_xxx.test | COMPILE | 0.144325 | 0.315380 | 0.418291 | — | — | — |
| identity.test | COMPILE | 0.145124 | 0.328362 | 0.418848 | — | — | — |
| if.test | COMPILE | 0.129694 | 0.290531 | 0.353289 | — | — | — |
| index_of.test | COMPILE | 0.164966 | 0.371971 | 0.470624 | — | — | — |
| inherit.test | COMPILE | 0.131805 | 0.296679 | 0.381712 | — | — | — |
| insert.test | COMPILE | 0.192783 | 0.441171 | 0.573419 | — | — | — |
| insert_range.test | COMPILE | 0.251355 | 0.594701 | 0.829519 | — | — | — |
| int.test | RUN | 0.138732 | 0.321342 | 0.433947 | 0.001584 | 0.001500 | 0.001451 |
| char.test | RUN | 0.135830 | 0.325064 | 0.417209 | 0.001470 | 0.001612 | 0.001505 |
| char_unsigned.test | RUN | 0.138122 | 0.320052 | 0.402243 | 0.001576 | 0.001666 | 0.001605 |
| integral_c.test | RUN | 0.150435 | 0.407385 | 0.516645 | 0.001544 | 0.001646 | 0.001532 |
| integral_c_unsigned.test | RUN | 0.146939 | 0.412962 | 0.478413 | 0.001726 | 0.001594 | 0.001506 |
| is_placeholder.test | COMPILE | 0.131164 | 0.289736 | 0.398075 | — | — | — |
| is_sequence.test | COMPILE | 0.153979 | 0.356229 | 0.438372 | — | — | — |
| iterator_tags.test | COMPILE | 0.138386 | 0.301400 | 0.371451 | — | — | — |
| joint_view.test | COMPILE | 0.172359 | 0.405698 | 0.513713 | — | — | — |
| lambda.test | COMPILE | 0.161755 | 0.376364 | 0.485539 | — | — | — |
| lambda_args.test | COMPILE | 0.153336 | 0.351959 | 0.493761 | — | — | — |
| list.test | COMPILE | 0.158989 | 0.378794 | 0.478710 | — | — | — |
| list_c.test | COMPILE | 0.160705 | 0.370249 | 0.488374 | — | — | — |
| logical.test | COMPILE | 0.130165 | 0.294331 | 0.374616 | — | — | — |
| lower_bound.test | COMPILE | 0.164092 | 0.371331 | 0.493409 | — | — | — |
| map.test | COMPILE | 0.191457 | 0.469201 | 0.607965 | — | — | — |
| max_element.test | COMPILE | 0.156056 | 0.356809 | 0.478413 | — | — | — |
| min_max.test | COMPILE | 0.137045 | 0.306768 | 0.391641 | — | — | — |
| multiset.test | COMPILE | 0.170222 | 0.353113 | 0.509287 | — | — | — |
| next.test | COMPILE | 0.125610 | 0.287609 | 0.385558 | — | — | — |
| no_has_xxx.test | COMPILE | 0.140052 | 0.303422 | 0.423536 | — | — | — |
| numeric_ops.test | COMPILE | 0.153745 | 0.360806 | 0.437165 | — | — | — |
| pair_view.test | COMPILE | 0.174895 | 0.399977 | 0.518719 | — | — | — |
| partition.test | COMPILE | 0.186174 | 0.437289 | 0.571246 | — | — | — |
| pop_front.test | COMPILE | 0.154769 | 0.360361 | 0.456441 | — | — | — |
| push_back.test | COMPILE | 0.136593 | 0.304837 | 0.408201 | — | — | — |
| push_front.test | COMPILE | 0.155502 | 0.357461 | 0.467162 | — | — | — |
| quote.test | COMPILE | 0.127863 | 0.284948 | 0.384837 | — | — | — |
| range_c.test | COMPILE | 0.161914 | 0.391725 | 0.486097 | — | — | — |
| remove.test | COMPILE | 0.171430 | 0.409388 | 0.511609 | — | — | — |
| remove_if.test | COMPILE | 0.175770 | 0.409521 | 0.527092 | — | — | — |
| replace.test | COMPILE | 0.183906 | 0.443210 | 0.563370 | — | — | — |
| replace_if.test | COMPILE | 0.187318 | 0.462142 | 0.575697 | — | — | — |
| reverse.test | COMPILE | 0.182678 | 0.434864 | 0.543585 | — | — | — |
| same_as.test | COMPILE | 0.141733 | 0.309785 | 0.411381 | — | — | — |
| set.test | COMPILE | 0.238637 | 0.604805 | 0.803033 | — | — | — |
| set_c.test | COMPILE | 0.177275 | 0.423143 | 0.557630 | — | — | — |
| single_view.test | COMPILE | 0.164630 | 0.371959 | 0.471401 | — | — | — |
| size.test | COMPILE | 0.151807 | 0.356037 | 0.456701 | — | — | — |
| size_t.test | RUN | 0.138339 | 0.323855 | 0.416982 | 0.001464 | 0.001824 | 0.001699 |
| sizeof.test | COMPILE | 0.127540 | 0.278093 | 0.362667 | — | — | — |
| sort.test | COMPILE | 0.197754 | 0.471670 | 0.588610 | — | — | — |
| stable_partition.test | COMPILE | 0.187805 | 0.442913 | 0.553770 | — | — | — |
| transform.test | COMPILE | 0.203748 | 0.476760 | 0.612905 | — | — | — |
| transform_view.test | COMPILE | 0.164793 | 0.384616 | 0.490806 | — | — | — |
| unique.test | COMPILE | 0.173133 | 0.403687 | 0.512951 | — | — | — |
| unpack_args.test | COMPILE | 0.158101 | 0.380814 | 0.481755 | — | — | — |
| upper_bound.test | COMPILE | 0.166373 | 0.375630 | 0.488388 | — | — | — |
| vector.test | COMPILE | 0.186431 | 0.451339 | 0.563290 | — | — | — |
| vector_c.test | COMPILE | 0.167625 | 0.366411 | 0.513385 | — | — | — |
| zip_view.test | COMPILE | 0.229019 | 0.560438 | 0.682449 | — | — | — |
| string.test | RUN | 0.342528 | 1.074205 | 0.990581 | 0.001320 | 0.001260 | 0.001195 |
| issue_69.test | RUN | 0.017242 | 0.048586 | 0.048761 | 0.000618 | 0.000581 | 0.001399 |
| issue_84.test | RUN | 0.039926 | 0.084538 | 0.092916 | 0.000553 | 0.000550 | 0.001211 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.013× | 1.032×, 0.993× | 0.989× |
| clang | 1.108× | 1.089×, 1.128× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.000998s | 0.000980s | 0.000975s | byte equality observed |
| char.test | 10 | 0.000955s | 0.000968s | 0.000979s | byte equality observed |
| char_unsigned.test | 10 | 0.000979s | 0.000997s | 0.000975s | byte equality observed |
| for_each.test | 10 | 0.000980s | 0.001014s | 0.000988s | byte equality observed |
| int.test | 10 | 0.000952s | 0.000959s | 0.000967s | byte equality observed |
| integral_c.test | 10 | 0.000960s | 0.000952s | 0.001019s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.000988s | 0.000989s | 0.000963s | byte equality observed |
| issue_69.test | 10 | 0.000465s | 0.000466s | 0.000961s | byte equality observed |
| issue_84.test | 10 | 0.000459s | 0.000460s | 0.000951s | byte equality observed |
| size_t.test | 10 | 0.000989s | 0.001010s | 0.000971s | byte equality observed |
| string.test | 10 | 0.000995s | 0.000989s | 0.000988s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
