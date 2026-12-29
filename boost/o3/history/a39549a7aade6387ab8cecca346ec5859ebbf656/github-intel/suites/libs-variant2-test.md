# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.127321 | 0.289114 | 0.374996 | 0.001614 | 0.000692 | 0.001592 |
| variant_size.test | RUN | 0.235367 | 0.718454 | 0.745881 | 0.001643 | 0.001508 | 0.001599 |
| variant_alternative.test | RUN | 0.295560 | 2.374936 | 1.304369 | 0.001569 | 0.001636 | 0.001534 |
| variant_holds_alternative.test | RUN | 0.219241 | 0.531760 | 0.697965 | 0.001633 | 0.001696 | 0.001516 |
| variant_holds_alternative_cx.test | COMPILE | 0.132942 | 0.312484 | 0.392725 | — | — | — |
| variant_get_by_index.test | RUN | 0.346650 | 2.641061 | 1.553214 | 0.001704 | 0.001728 | 0.001626 |
| variant_get_by_index_cx.test | COMPILE | 0.136438 | 0.327817 | 0.413520 | — | — | — |
| variant_get_by_type.test | RUN | 0.359082 | 2.741528 | 1.680745 | 0.001724 | 0.001604 | 0.001651 |
| variant_get_by_type_cx.test | COMPILE | 0.128168 | 0.282844 | 0.348424 | — | — | — |
| variant_default_construct.test | RUN | 0.341472 | 2.060865 | 1.332299 | 0.001562 | 0.001573 | 0.001434 |
| variant_default_construct_cx.test | COMPILE | 0.138046 | 0.315402 | 0.409695 | — | — | — |
| variant_copy_construct.test | RUN | 0.508583 | 3.459208 | 2.417767 | 0.001698 | 0.001652 | 0.001584 |
| variant_copy_construct_cx.test | COMPILE | 0.154491 | 0.353303 | 0.494820 | — | — | — |
| variant_move_construct.test | RUN | 0.471903 | 2.921345 | 2.196699 | 0.001824 | 0.001546 | 0.001609 |
| variant_move_construct_cx.test | COMPILE | 0.123339 | 0.288510 | 0.354141 | — | — | — |
| variant_value_construct.test | RUN | 0.257532 | 0.724084 | 0.928896 | 0.001742 | 0.001618 | 0.001490 |
| variant_value_construct_cx.test | COMPILE | 0.138659 | 0.333447 | 0.429965 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.267277 | 0.744872 | 0.935767 | 0.001554 | 0.001454 | 0.001550 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.150174 | 0.323169 | 0.421539 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.264071 | 0.735428 | 0.925794 | 0.001543 | 0.001624 | 0.001516 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.142281 | 0.330203 | 0.417458 | — | — | — |
| variant_copy_assign.test | RUN | 0.355283 | 2.342593 | 1.456256 | 0.001686 | 0.001665 | 0.001345 |
| variant_copy_assign_cx.test | COMPILE | 0.124383 | 0.289591 | 0.320454 | — | — | — |
| variant_move_assign.test | RUN | 0.347351 | 2.319445 | 1.465608 | 0.001631 | 0.001658 | 0.001507 |
| variant_move_assign_cx.test | COMPILE | 0.125674 | 0.283075 | 0.342030 | — | — | — |
| variant_value_assign.test | RUN | 0.269284 | 0.817295 | 1.013933 | 0.001681 | 0.001568 | 0.001534 |
| variant_value_assign_cx.test | COMPILE | 0.124803 | 0.281126 | 0.348750 | — | — | — |
| variant_emplace_index.test | RUN | 0.288108 | 0.968356 | 1.118730 | 0.001491 | 0.001820 | 0.001522 |
| variant_emplace_index_cx.test | COMPILE | 0.123092 | 0.279155 | 0.338512 | — | — | — |
| variant_emplace_type.test | RUN | 0.272987 | 0.825632 | 0.989203 | 0.001846 | 0.001661 | 0.001418 |
| variant_emplace_type_cx.test | COMPILE | 0.124458 | 0.280236 | 0.341072 | — | — | — |
| variant_swap.test | RUN | 0.291061 | 1.027440 | 1.058901 | 0.001688 | 0.001593 | 0.001504 |
| variant_eq_ne.test | RUN | 0.232043 | 0.626945 | 0.764908 | 0.001544 | 0.001627 | 0.001486 |
| variant_eq_ne_cx.test | COMPILE | 0.130856 | 0.285853 | 0.335059 | — | — | — |
| variant_lt_gt.test | RUN | 0.255888 | 0.709298 | 0.817612 | 0.001636 | 0.001666 | 0.001582 |
| variant_lt_gt_cx.test | COMPILE | 0.126807 | 0.296949 | 0.346414 | — | — | — |
| variant_destroy.test | RUN | 0.243551 | 0.698974 | 0.838441 | 0.001782 | 0.001587 | 0.001575 |
| variant_visit.test | RUN | 1.391699 | 5.231851 | 13.929898 | 0.001641 | 0.001696 | 0.001456 |
| variant_convert_construct.test | RUN | 0.303725 | 0.928956 | 1.162691 | 0.001780 | 0.001750 | 0.001575 |
| variant_subset.test | RUN | 0.308626 | 0.975831 | 1.236788 | 0.001752 | 0.001650 | 0.001600 |
| variant_valueless.test | RUN | 0.227115 | 0.626550 | 0.804847 | 0.001804 | 0.001640 | 0.001589 |
| variant_copy_construct_throw.test | RUN | 0.179633 | 0.481175 | 0.563899 | 0.001917 | 0.001579 | 0.001601 |
| variant_move_construct_throw.test | RUN | 0.184303 | 0.477452 | 0.555601 | 0.001544 | 0.001630 | 0.001555 |
| variant_convert_construct_throw.test | RUN | 0.194112 | 0.512475 | 0.617217 | 0.001961 | 0.001620 | 0.001490 |
| variant_copy_assign_throw.test | RUN | 0.181199 | 0.441307 | 0.558394 | 0.001584 | 0.001724 | 0.001473 |
| variant_move_assign_throw.test | RUN | 0.179065 | 0.444669 | 0.556528 | 0.001500 | 0.001722 | 0.001522 |
| variant_get_by_index_nx.test | RUN | 0.389896 | 2.206481 | 1.481683 | 0.001616 | 0.001578 | 0.001611 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.137141 | 0.335292 | 0.411116 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.398561 | 2.468056 | 1.620918 | 0.001776 | 0.001658 | 0.001458 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.125085 | 0.291148 | 0.348816 | — | — | — |
| variant_subset_nx.test | RUN | 0.320715 | 0.933320 | 1.252944 | 0.001535 | 0.001537 | 0.001661 |
| variant_hash.test | RUN | 0.314881 | 1.079882 | 1.126018 | 0.001700 | 0.001638 | 0.001615 |
| variant_trivial.test | RUN | 1.953842 | 5.964002 | 8.014349 | 0.001926 | 0.001690 | 0.001578 |
| variant_special.test | RUN | 1.843433 | 6.402304 | 8.578311 | 0.001684 | 0.001790 | 0.001491 |
| variant_visit_derived.test | RUN | 0.215677 | 0.579414 | 0.847613 | 0.001722 | 0.001659 | 0.001612 |
| variant_many_types.test | RUN | 1.820304 | 8.198306 | 11.892321 | 0.001603 | 0.001560 | 0.001462 |
| variant_visit_r.test | RUN | 0.745456 | 2.589074 | 4.622262 | 0.002174 | 0.001701 | 0.001606 |
| variant_derived_construct.test | COMPILE | 0.131312 | 0.297358 | 0.360573 | — | — | — |
| variant_visit_by_index.test | RUN | 0.303759 | 0.751200 | 1.019051 | 0.001729 | 0.001646 | 0.001480 |
| variant_ostream_insert.test | RUN | 0.204799 | 0.605587 | 0.732106 | 0.001553 | 0.001732 | 0.001724 |
| is_output_streamable.test | RUN | 0.254123 | 1.270002 | 0.997704 | 0.001606 | 0.001491 | 0.002136 |
| variant_json_value_from.test | RUN | 0.389251 | 1.000788 | 1.344951 | 0.001690 | 0.001625 | 0.001482 |
| variant_json_value_to.test | RUN | 0.501011 | 1.376660 | 1.715618 | 0.001672 | 0.001973 | 0.001521 |
| variant_uses_double_storage.test | COMPILE | 0.141511 | 0.292766 | 0.424062 | — | — | — |
| variant_derived_construct2.test | RUN | 0.189400 | 0.494394 | 0.590169 | 0.001562 | 0.001536 | 0.001432 |
| variant_visit_cx.test | COMPILE | 0.123169 | 0.281948 | 0.344547 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.121641 | 0.286474 | 0.346455 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.123693 | 0.278641 | 0.340538 | — | — | — |
| variant_index_type_126.test | RUN | 1.092699 | 2.615450 | 5.057149 | 0.001697 | 0.001594 | 0.001476 |
| variant_index_type_127.test | RUN | 1.099627 | 2.618510 | 5.095671 | 0.001585 | 0.001678 | 0.001383 |
| variant_index_type_128.test | RUN | 1.124764 | 2.762064 | 5.134383 | 0.001660 | 0.001526 | 0.001406 |
| variant_index_type_129.test | RUN | 1.148215 | 2.678095 | 5.064455 | 0.001599 | 0.001436 | 0.001466 |
| variant_index_type_254.test | RUN | 3.904921 | 10.182426 | 16.055674 | 0.001580 | 0.001735 | 0.001681 |
| variant_index_type_255.test | RUN | 4.099994 | 10.036827 | 16.370138 | 0.001556 | 0.001702 | 0.001496 |
| variant_index_type_256.test | RUN | 4.077806 | 10.251812 | 16.328583 | 0.001664 | 0.001734 | 0.001480 |
| variant_index_type_257.test | RUN | 4.043154 | 10.297801 | 16.264860 | 0.001547 | 0.001384 | 0.001428 |
| variant_default_construct_cx_2.test | COMPILE | 0.109603 | 0.293936 | 0.317498 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.120866 | 0.283109 | 0.338978 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.123840 | 0.274464 | 0.314538 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.121987 | 0.275056 | 0.337579 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.122452 | 0.279083 | 0.336382 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.121302 | 0.279071 | 0.339507 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.101495 | 0.262348 | 0.312267 | — | — | — |
| variant_issue_55.test | RUN | 0.158936 | 0.476297 | 0.572124 | 0.001146 | 0.001113 | 0.001019 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.981×, 0.989× | 0.997× |
| clang | 1.001× | 0.998×, 1.005× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001163s | 0.001167s | 0.001162s | byte equality observed |
| quick.test | 10 | 0.001148s | 0.000522s | 0.001164s | byte equality observed |
| variant_alternative.test | 10 | 0.001177s | 0.001176s | 0.001173s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001163s | 0.001172s | 0.001173s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001192s | 0.001200s | 0.001163s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001181s | 0.001203s | 0.001169s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001188s | 0.001211s | 0.001206s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001157s | 0.001181s | 0.001144s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001187s | 0.001198s | 0.001207s | byte equality observed |
| variant_default_construct.test | 10 | 0.001148s | 0.001189s | 0.001150s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001180s | 0.001183s | 0.001135s | byte equality observed |
| variant_destroy.test | 10 | 0.001162s | 0.001168s | 0.001173s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001185s | 0.001165s | 0.001172s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001174s | 0.001174s | 0.001174s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001174s | 0.001192s | 0.001153s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001239s | 0.001273s | 0.001250s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001179s | 0.001190s | 0.001163s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001240s | 0.001241s | 0.001230s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001191s | 0.001168s | 0.001153s | byte equality observed |
| variant_hash.test | 10 | 0.001161s | 0.001139s | 0.001184s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001167s | 0.001145s | 0.001196s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001167s | 0.001144s | 0.001182s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001159s | 0.001175s | 0.001175s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001172s | 0.001173s | 0.001163s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001156s | 0.001166s | 0.001186s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001176s | 0.001151s | 0.001206s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001166s | 0.001133s | 0.001159s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001150s | 0.001132s | 0.001196s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001142s | 0.001147s | 0.001173s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001160s | 0.001159s | 0.001182s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001185s | 0.001169s | 0.001152s | byte equality observed |
| variant_issue_55.test | 10 | 0.001185s | 0.001179s | 0.001177s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001214s | 0.001206s | 0.001177s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001224s | 0.001197s | 0.001185s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001167s | 0.001163s | 0.001162s | byte equality observed |
| variant_many_types.test | 10 | 0.001210s | 0.001169s | 0.001167s | byte equality observed |
| variant_move_assign.test | 10 | 0.001173s | 0.001169s | 0.001155s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001217s | 0.001205s | 0.001188s | byte equality observed |
| variant_move_construct.test | 10 | 0.001182s | 0.001207s | 0.001160s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001190s | 0.001207s | 0.001168s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001198s | 0.001198s | 0.001187s | byte equality observed |
| variant_size.test | 10 | 0.001162s | 0.001175s | 0.001200s | byte equality observed |
| variant_special.test | 10 | 0.001249s | 0.001233s | 0.001212s | byte equality observed |
| variant_subset.test | 10 | 0.001179s | 0.001210s | 0.001194s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001161s | 0.001180s | 0.001184s | byte equality observed |
| variant_swap.test | 10 | 0.001167s | 0.001180s | 0.001164s | byte equality observed |
| variant_trivial.test | 10 | 0.001229s | 0.001229s | 0.001187s | byte equality observed |
| variant_value_assign.test | 10 | 0.001171s | 0.001182s | 0.001169s | byte equality observed |
| variant_value_construct.test | 10 | 0.001160s | 0.001172s | 0.001160s | byte equality observed |
| variant_valueless.test | 10 | 0.001210s | 0.001219s | 0.001229s | byte equality observed |
| variant_visit.test | 10 | 0.001169s | 0.001168s | 0.001185s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001161s | 0.001149s | 0.001157s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001173s | 0.001157s | 0.001172s | byte equality observed |
| variant_visit_r.test | 10 | 0.001199s | 0.001165s | 0.001164s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
