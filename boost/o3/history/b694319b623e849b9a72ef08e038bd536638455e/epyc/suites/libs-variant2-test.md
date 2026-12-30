# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.119515 | 0.249125 | 0.359833 | 0.001522 | 0.000784 | 0.001648 |
| variant_size.test | RUN | 0.199403 | 0.617588 | 0.673531 | 0.001749 | 0.001755 | 0.001751 |
| variant_alternative.test | RUN | 0.251916 | 1.934768 | 1.143546 | 0.001745 | 0.001712 | 0.001465 |
| variant_holds_alternative.test | RUN | 0.194848 | 0.472622 | 0.696125 | 0.001775 | 0.001743 | 0.001724 |
| variant_holds_alternative_cx.test | COMPILE | 0.123519 | 0.270910 | 0.400440 | — | — | — |
| variant_get_by_index.test | RUN | 0.300024 | 2.091856 | 1.393551 | 0.001846 | 0.001807 | 0.001794 |
| variant_get_by_index_cx.test | COMPILE | 0.133177 | 0.292545 | 0.416319 | — | — | — |
| variant_get_by_type.test | RUN | 0.310038 | 2.221201 | 1.508277 | 0.001826 | 0.001713 | 0.001644 |
| variant_get_by_type_cx.test | COMPILE | 0.119706 | 0.251479 | 0.349982 | — | — | — |
| variant_default_construct.test | RUN | 0.304215 | 1.626202 | 1.212566 | 0.001648 | 0.001652 | 0.001578 |
| variant_default_construct_cx.test | COMPILE | 0.126208 | 0.266157 | 0.408875 | — | — | — |
| variant_copy_construct.test | RUN | 0.453944 | 2.741787 | 2.176258 | 0.001582 | 0.001494 | 0.001704 |
| variant_copy_construct_cx.test | COMPILE | 0.143353 | 0.308947 | 0.483609 | — | — | — |
| variant_move_construct.test | RUN | 0.421968 | 2.383935 | 2.018782 | 0.001534 | 0.001560 | 0.001686 |
| variant_move_construct_cx.test | COMPILE | 0.119076 | 0.248454 | 0.352148 | — | — | — |
| variant_value_construct.test | RUN | 0.239293 | 0.621068 | 0.880795 | 0.001662 | 0.001717 | 0.001773 |
| variant_value_construct_cx.test | COMPILE | 0.137072 | 0.289765 | 0.421174 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.242024 | 0.629708 | 0.856137 | 0.001662 | 0.001610 | 0.001648 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.129448 | 0.291977 | 0.396628 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.243093 | 0.614692 | 0.839107 | 0.001490 | 0.001712 | 0.001644 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.130624 | 0.284706 | 0.411901 | — | — | — |
| variant_copy_assign.test | RUN | 0.306130 | 1.907165 | 1.362489 | 0.001574 | 0.001549 | 0.001676 |
| variant_copy_assign_cx.test | COMPILE | 0.110949 | 0.243066 | 0.321856 | — | — | — |
| variant_move_assign.test | RUN | 0.311880 | 1.885276 | 1.385728 | 0.001677 | 0.001723 | 0.001543 |
| variant_move_assign_cx.test | COMPILE | 0.114049 | 0.246361 | 0.351595 | — | — | — |
| variant_value_assign.test | RUN | 0.241674 | 0.691148 | 0.959160 | 0.001550 | 0.001604 | 0.001697 |
| variant_value_assign_cx.test | COMPILE | 0.115604 | 0.241068 | 0.330997 | — | — | — |
| variant_emplace_index.test | RUN | 0.270915 | 0.799956 | 1.051248 | 0.001530 | 0.001680 | 0.001622 |
| variant_emplace_index_cx.test | COMPILE | 0.116637 | 0.242201 | 0.311513 | — | — | — |
| variant_emplace_type.test | RUN | 0.247201 | 0.701174 | 0.929679 | 0.001517 | 0.001852 | 0.001657 |
| variant_emplace_type_cx.test | COMPILE | 0.116058 | 0.257006 | 0.354295 | — | — | — |
| variant_swap.test | RUN | 0.254065 | 0.833519 | 0.988553 | 0.001727 | 0.001682 | 0.001215 |
| variant_eq_ne.test | RUN | 0.208847 | 0.505683 | 0.725025 | 0.001755 | 0.001796 | 0.001710 |
| variant_eq_ne_cx.test | COMPILE | 0.115069 | 0.254668 | 0.320147 | — | — | — |
| variant_lt_gt.test | RUN | 0.234675 | 0.584562 | 0.764315 | 0.001641 | 0.001835 | 0.001754 |
| variant_lt_gt_cx.test | COMPILE | 0.114435 | 0.241302 | 0.348736 | — | — | — |
| variant_destroy.test | RUN | 0.214794 | 0.567032 | 0.808711 | 0.001747 | 0.001815 | 0.001640 |
| variant_visit.test | RUN | 1.282193 | 4.511824 | 12.253134 | 0.001794 | 0.001608 | 0.001471 |
| variant_convert_construct.test | RUN | 0.269092 | 0.789201 | 1.093281 | 0.001783 | 0.001909 | 0.001696 |
| variant_subset.test | RUN | 0.281438 | 0.808264 | 1.121789 | 0.001852 | 0.001521 | 0.001616 |
| variant_valueless.test | RUN | 0.211580 | 0.547039 | 0.806669 | 0.001639 | 0.001742 | 0.001620 |
| variant_copy_construct_throw.test | RUN | 0.159115 | 0.399628 | 0.548338 | 0.001796 | 0.001647 | 0.001768 |
| variant_move_construct_throw.test | RUN | 0.165178 | 0.397392 | 0.550336 | 0.001861 | 0.001776 | 0.001362 |
| variant_convert_construct_throw.test | RUN | 0.173876 | 0.434527 | 0.582660 | 0.001705 | 0.001906 | 0.001695 |
| variant_copy_assign_throw.test | RUN | 0.163710 | 0.383895 | 0.565735 | 0.001770 | 0.001825 | 0.001730 |
| variant_move_assign_throw.test | RUN | 0.161891 | 0.374178 | 0.550582 | 0.001644 | 0.001822 | 0.001739 |
| variant_get_by_index_nx.test | RUN | 0.340443 | 1.789417 | 1.378116 | 0.001735 | 0.001760 | 0.001554 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.126346 | 0.271396 | 0.399679 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.364852 | 1.996281 | 1.473770 | 0.001818 | 0.001797 | 0.001707 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.110276 | 0.255166 | 0.355650 | — | — | — |
| variant_subset_nx.test | RUN | 0.304051 | 0.816796 | 1.147247 | 0.001603 | 0.001734 | 0.001474 |
| variant_hash.test | RUN | 0.283410 | 0.900988 | 1.059834 | 0.001843 | 0.001738 | 0.001552 |
| variant_trivial.test | RUN | 1.739354 | 4.994447 | 8.032859 | 0.001880 | 0.001794 | 0.001673 |
| variant_special.test | RUN | 1.636585 | 5.387493 | 8.301405 | 0.001978 | 0.001816 | 0.001734 |
| variant_visit_derived.test | RUN | 0.198155 | 0.470547 | 0.796322 | 0.001815 | 0.001826 | 0.001636 |
| variant_many_types.test | RUN | 1.554002 | 7.285760 | 10.870210 | 0.001650 | 0.001868 | 0.001754 |
| variant_visit_r.test | RUN | 0.679966 | 2.298304 | 4.198369 | 0.001929 | 0.001675 | 0.001405 |
| variant_derived_construct.test | COMPILE | 0.127075 | 0.236341 | 0.359146 | — | — | — |
| variant_visit_by_index.test | RUN | 0.259288 | 0.607396 | 1.065942 | 0.001532 | 0.001766 | 0.001600 |
| variant_ostream_insert.test | RUN | 0.183333 | 0.506267 | 0.583850 | 0.001662 | 0.001858 | 0.001746 |
| is_output_streamable.test | RUN | 0.224832 | 1.010307 | 0.970733 | 0.001443 | 0.001836 | 0.001730 |
| variant_json_value_from.test | RUN | 0.358279 | 0.908116 | 1.252527 | 0.001638 | 0.001865 | 0.001663 |
| variant_json_value_to.test | RUN | 0.441857 | 1.157102 | 1.541520 | 0.001662 | 0.001867 | 0.001748 |
| variant_uses_double_storage.test | COMPILE | 0.127175 | 0.257976 | 0.379039 | — | — | — |
| variant_derived_construct2.test | RUN | 0.167953 | 0.423895 | 0.600309 | 0.001600 | 0.001792 | 0.001647 |
| variant_visit_cx.test | COMPILE | 0.110004 | 0.248265 | 0.354037 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.113725 | 0.256904 | 0.352265 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.108488 | 0.243464 | 0.331954 | — | — | — |
| variant_index_type_126.test | RUN | 1.030675 | 2.390209 | 5.124680 | 0.001712 | 0.001797 | 0.001598 |
| variant_index_type_127.test | RUN | 1.092927 | 2.422480 | 5.168619 | 0.001775 | 0.001732 | 0.001756 |
| variant_index_type_128.test | RUN | 1.059244 | 2.494931 | 5.268377 | 0.001708 | 0.001830 | 0.001666 |
| variant_index_type_129.test | RUN | 1.070615 | 2.463693 | 5.214006 | 0.001820 | 0.001856 | 0.001644 |
| variant_index_type_254.test | RUN | 3.715347 | 9.036051 | 15.349721 | 0.001662 | 0.001783 | 0.001599 |
| variant_index_type_255.test | RUN | 3.690166 | 8.969121 | 15.750320 | 0.001580 | 0.001818 | 0.001744 |
| variant_index_type_256.test | RUN | 3.715305 | 9.091531 | 15.880166 | 0.001702 | 0.001662 | 0.001520 |
| variant_index_type_257.test | RUN | 3.694342 | 9.219275 | 15.817188 | 0.001558 | 0.001300 | 0.001648 |
| variant_default_construct_cx_2.test | COMPILE | 0.114706 | 0.265764 | 0.370582 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.116335 | 0.238648 | 0.304314 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.110613 | 0.265236 | 0.325964 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.115204 | 0.240108 | 0.346624 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.119809 | 0.244790 | 0.348863 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.113387 | 0.234997 | 0.326491 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.088876 | 0.220313 | 0.276547 | — | — | — |
| variant_issue_55.test | RUN | 0.157834 | 0.417204 | 0.474380 | 0.001330 | 0.001281 | 0.001252 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 1.000×, 0.992× | 0.998× |
| clang | 0.988× | 0.988×, 0.989× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001126s | 0.001126s | 0.001118s | byte equality observed |
| quick.test | 10 | 0.001103s | 0.000509s | 0.001090s | byte equality observed |
| variant_alternative.test | 10 | 0.001108s | 0.001120s | 0.001110s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001119s | 0.001123s | 0.001102s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001130s | 0.001149s | 0.001136s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001124s | 0.001134s | 0.001107s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001134s | 0.001132s | 0.001132s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001111s | 0.001104s | 0.001115s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001137s | 0.001131s | 0.001154s | byte equality observed |
| variant_default_construct.test | 10 | 0.001133s | 0.001115s | 0.001098s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001122s | 0.001122s | 0.001075s | byte equality observed |
| variant_destroy.test | 10 | 0.001114s | 0.001114s | 0.001109s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001124s | 0.001118s | 0.001112s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001116s | 0.001124s | 0.001116s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001107s | 0.001105s | 0.001106s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001170s | 0.001208s | 0.001186s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001102s | 0.001115s | 0.001119s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001167s | 0.001173s | 0.001164s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001121s | 0.001107s | 0.001115s | byte equality observed |
| variant_hash.test | 10 | 0.001123s | 0.001090s | 0.001112s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001115s | 0.001103s | 0.001088s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001126s | 0.001130s | 0.001114s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001115s | 0.001112s | 0.001094s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001108s | 0.001111s | 0.001099s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001106s | 0.001136s | 0.001110s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001112s | 0.001097s | 0.001107s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001109s | 0.001102s | 0.001114s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001111s | 0.001119s | 0.001100s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001122s | 0.001125s | 0.001108s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001107s | 0.001106s | 0.001138s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001112s | 0.001122s | 0.001090s | byte equality observed |
| variant_issue_55.test | 10 | 0.001116s | 0.001129s | 0.001102s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001174s | 0.001144s | 0.001136s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001141s | 0.001140s | 0.001136s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001099s | 0.001117s | 0.001104s | byte equality observed |
| variant_many_types.test | 10 | 0.001148s | 0.001123s | 0.001130s | byte equality observed |
| variant_move_assign.test | 10 | 0.001111s | 0.001130s | 0.001094s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001140s | 0.001144s | 0.001144s | byte equality observed |
| variant_move_construct.test | 10 | 0.001117s | 0.001130s | 0.001105s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001124s | 0.001142s | 0.001136s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001121s | 0.001122s | 0.001148s | byte equality observed |
| variant_size.test | 10 | 0.001094s | 0.001108s | 0.001104s | byte equality observed |
| variant_special.test | 10 | 0.001206s | 0.001151s | 0.001163s | byte equality observed |
| variant_subset.test | 10 | 0.001142s | 0.001150s | 0.001129s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001107s | 0.001100s | 0.001103s | byte equality observed |
| variant_swap.test | 10 | 0.001126s | 0.001109s | 0.001137s | byte equality observed |
| variant_trivial.test | 10 | 0.001177s | 0.001146s | 0.001139s | byte equality observed |
| variant_value_assign.test | 10 | 0.001102s | 0.001084s | 0.001105s | byte equality observed |
| variant_value_construct.test | 10 | 0.001111s | 0.001113s | 0.001105s | byte equality observed |
| variant_valueless.test | 10 | 0.001171s | 0.001133s | 0.001151s | byte equality observed |
| variant_visit.test | 10 | 0.001142s | 0.001121s | 0.001130s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001116s | 0.001108s | 0.001112s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001108s | 0.001089s | 0.001100s | byte equality observed |
| variant_visit_r.test | 10 | 0.001111s | 0.001112s | 0.001112s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
