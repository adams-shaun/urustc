# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.044766 | 0.080693 | 0.119188 | — | — | — |
| complex_h.test | COMPILE | 0.174473 | 0.356345 | 0.491070 | — | — | — |
| mp_size.test | RUN | 0.198423 | 1.165046 | 0.664173 | 0.001532 | 0.001494 | 0.001496 |
| mp_size_2.test | RUN | 0.019003 | 0.039296 | 0.053417 | 0.000743 | 0.000655 | 0.001497 |
| mp_empty.test | RUN | 0.189815 | 0.695996 | 0.583428 | 0.001482 | 0.001655 | 0.001608 |
| mp_empty_2.test | RUN | 0.017587 | 0.042683 | 0.058452 | 0.000647 | 0.000685 | 0.001398 |
| mp_assign.test | RUN | 0.215187 | 1.517745 | 0.791508 | 0.001549 | 0.001619 | 0.001240 |
| mp_assign_2.test | RUN | 0.017041 | 0.041861 | 0.056410 | 0.000686 | 0.000564 | 0.001560 |
| mp_clear.test | RUN | 0.186208 | 0.645369 | 0.619167 | 0.001600 | 0.001664 | 0.001524 |
| mp_clear_2.test | RUN | 0.017892 | 0.041862 | 0.055393 | 0.000694 | 0.000604 | 0.001443 |
| mp_front.test | RUN | 0.197951 | 1.043536 | 0.702242 | 0.001586 | 0.001513 | 0.001448 |
| mp_front_2.test | RUN | 0.017010 | 0.039581 | 0.057417 | 0.000574 | 0.000630 | 0.001386 |
| mp_pop_front.test | RUN | 0.196700 | 1.082464 | 0.702288 | 0.001518 | 0.001541 | 0.001525 |
| mp_pop_front_2.test | RUN | 0.017415 | 0.038978 | 0.054384 | 0.000657 | 0.000668 | 0.001696 |
| mp_second.test | RUN | 0.191605 | 0.681111 | 0.665117 | 0.001560 | 0.001501 | 0.001520 |
| mp_second_2.test | RUN | 0.017353 | 0.041149 | 0.056217 | 0.000631 | 0.000631 | 0.001518 |
| mp_third.test | RUN | 0.190557 | 0.632888 | 0.595855 | 0.001565 | 0.001501 | 0.001528 |
| mp_third_2.test | RUN | 0.018088 | 0.041101 | 0.056953 | 0.000720 | 0.000783 | 0.001349 |
| mp_push_front.test | RUN | 0.257400 | 2.339463 | 1.113677 | 0.001426 | 0.001457 | 0.001660 |
| mp_push_front_2.test | RUN | 0.018375 | 0.040267 | 0.057136 | 0.000662 | 0.000737 | 0.001501 |
| mp_push_back.test | RUN | 0.259611 | 2.339237 | 1.150899 | 0.001541 | 0.001486 | 0.001422 |
| mp_push_back_2.test | RUN | 0.017185 | 0.042376 | 0.058364 | 0.000642 | 0.000657 | 0.001472 |
| mp_rename.test | RUN | 0.238047 | 2.130741 | 0.989746 | 0.001546 | 0.001590 | 0.001388 |
| mp_rename_2.test | RUN | 0.017503 | 0.041788 | 0.058816 | 0.000630 | 0.000669 | 0.001488 |
| mp_append.test | RUN | 0.240494 | 2.420712 | 1.069998 | 0.001454 | 0.001686 | 0.001640 |
| mp_append_2.test | RUN | 0.599003 | 5.425386 | 1.453059 | 0.001509 | 0.001558 | 0.001330 |
| mp_append_3.test | RUN | 0.017223 | 0.041257 | 0.057575 | 0.000619 | 0.000606 | 0.001532 |
| mp_append_sf.test | RUN | 0.188090 | 0.591791 | 0.569903 | 0.001586 | 0.001472 | 0.001540 |
| mp_replace_front.test | RUN | 0.211783 | 1.727647 | 0.886220 | 0.001602 | 0.001602 | 0.001659 |
| mp_replace_front_2.test | RUN | 0.017094 | 0.042063 | 0.056075 | 0.000728 | 0.000598 | 0.001544 |
| mp_replace_second.test | RUN | 0.224938 | 1.107430 | 0.784612 | 0.001559 | 0.001577 | 0.001474 |
| mp_replace_second_2.test | RUN | 0.017021 | 0.041643 | 0.057885 | 0.000566 | 0.000768 | 0.001451 |
| mp_replace_third.test | RUN | 0.209440 | 0.904335 | 0.716110 | 0.001608 | 0.001391 | 0.001611 |
| mp_replace_third_2.test | RUN | 0.019180 | 0.040789 | 0.055537 | 0.000627 | 0.000520 | 0.001528 |
| mp_apply_q.test | RUN | 0.231548 | 2.130646 | 0.962725 | 0.001105 | 0.001701 | 0.001578 |
| mp_apply_q_sf.test | RUN | 0.186317 | 0.599521 | 0.595911 | 0.001510 | 0.001518 | 0.001381 |
| mp_is_list.test | RUN | 0.188196 | 0.716246 | 0.596862 | 0.001433 | 0.001514 | 0.001457 |
| mp_list_c.test | RUN | 0.191466 | 0.864853 | 0.676385 | 0.001462 | 0.001674 | 0.001459 |
| mp_transform_front.test | RUN | 0.218328 | 1.741979 | 0.854178 | 0.001520 | 0.001571 | 0.001486 |
| mp_transform_front_2.test | RUN | 0.017025 | 0.041488 | 0.057448 | 0.000619 | 0.000662 | 0.001468 |
| mp_transform_second.test | RUN | 0.199203 | 1.511377 | 0.790685 | 0.001680 | 0.001450 | 0.001417 |
| mp_transform_second_2.test | RUN | 0.017761 | 0.042062 | 0.054774 | 0.000660 | 0.000712 | 0.001434 |
| mp_transform_third.test | RUN | 0.202165 | 1.139836 | 0.674731 | 0.001606 | 0.001690 | 0.001400 |
| mp_transform_third_2.test | RUN | 0.017647 | 0.036937 | 0.056706 | 0.000727 | 0.000660 | 0.001453 |
| mp_list_v.test | RUN | 0.017503 | 0.039832 | 0.055688 | 0.000730 | 0.000658 | 0.001458 |
| mp_rename_v.test | RUN | 0.019381 | 0.039468 | 0.056313 | 0.000574 | 0.000606 | 0.001338 |
| mp_is_value_list.test | RUN | 0.178531 | 0.440167 | 0.564170 | 0.001675 | 0.001377 | 0.001483 |
| mp_transform.test | RUN | 0.487804 | 3.671438 | 1.800877 | 0.001426 | 0.001542 | 0.001540 |
| mp_transform_2.test | RUN | 0.172950 | 0.412055 | 0.515319 | 0.001495 | 0.001486 | 0.001598 |
| mp_transform_q.test | RUN | 0.465037 | 3.469506 | 1.744685 | 0.001602 | 0.001560 | 0.001586 |
| mp_transform_q_2.test | RUN | 0.448305 | 1.087708 | 2.216697 | 0.001716 | 0.001601 | 0.001674 |
| mp_transform_sf.test | RUN | 0.194286 | 0.617613 | 0.615049 | 0.001522 | 0.001496 | 0.001576 |
| mp_transform_if.test | RUN | 0.233927 | 1.744543 | 0.932908 | 0.001760 | 0.001516 | 0.001514 |
| mp_transform_if_q.test | RUN | 0.236139 | 1.746109 | 0.949946 | 0.001646 | 0.001421 | 0.001450 |
| mp_filter.test | RUN | 0.211282 | 1.016148 | 0.699973 | 0.001565 | 0.001660 | 0.001476 |
| mp_fill.test | RUN | 0.207947 | 0.758382 | 0.679162 | 0.001519 | 0.001487 | 0.001514 |
| mp_fill_2.test | RUN | 0.030421 | 0.064727 | 0.092953 | 0.000656 | 0.000675 | 0.001509 |
| mp_count.test | RUN | 0.400658 | 1.853068 | 1.089926 | 0.001466 | 0.001414 | 0.001450 |
| mp_count_if.test | RUN | 0.416166 | 1.876157 | 1.171301 | 0.001552 | 0.001497 | 0.001494 |
| mp_count_if_q.test | RUN | 0.205678 | 1.227557 | 0.679784 | 0.001508 | 0.001474 | 0.001506 |
| mp_contains.test | RUN | 0.193899 | 0.734764 | 0.621702 | 0.001440 | 0.001562 | 0.001343 |
| mp_starts_with.test | RUN | 0.197349 | 0.736063 | 0.640981 | 0.001468 | 0.001476 | 0.001536 |
| mp_starts_with_sf.test | RUN | 0.190996 | 0.614847 | 0.590423 | 0.001608 | 0.001424 | 0.001451 |
| mp_repeat.test | RUN | 0.266932 | 3.101390 | 1.234741 | 0.001792 | 0.001434 | 0.001596 |
| mp_repeat_2.test | RUN | 0.030473 | 0.065359 | 0.093451 | 0.000737 | 0.000982 | 0.001443 |
| mp_repeat_3.test | RUN | 0.247676 | 0.393492 | 0.589624 | 0.001618 | 0.001616 | 0.001642 |
| mp_product.test | RUN | 0.238970 | 1.845994 | 0.875473 | 0.001728 | 0.001630 | 0.001477 |
| mp_drop.test | RUN | 0.253657 | 2.324975 | 1.037596 | 0.001526 | 0.001593 | 0.001562 |
| mp_drop_2.test | RUN | 0.031338 | 0.066326 | 0.095883 | 0.000758 | 0.000725 | 0.001520 |
| mp_iota.test | RUN | 0.236498 | 1.959319 | 0.870218 | 0.001652 | 0.001487 | 0.001598 |
| mp_iota_2.test | RUN | 0.257825 | 2.368877 | 1.036985 | 0.001600 | 0.001563 | 0.001490 |
| mp_at.test | RUN | 0.211735 | 1.022494 | 0.729675 | 0.001526 | 0.001434 | 0.001444 |
| mp_at_2.test | RUN | 0.031854 | 0.063800 | 0.098259 | 0.000675 | 0.000708 | 0.001516 |
| mp_at_sf.test | RUN | 0.194844 | 0.621484 | 0.609582 | 0.001637 | 0.001762 | 0.001466 |
| mp_take.test | RUN | 0.316672 | 3.069334 | 1.223817 | 0.001675 | 0.001550 | 0.001529 |
| mp_take_2.test | RUN | 0.030102 | 0.061222 | 0.092013 | 0.000708 | 0.000638 | 0.001456 |
| mp_slice.test | RUN | 0.424903 | 3.130658 | 1.563447 | 0.001752 | 0.001676 | 0.001443 |
| mp_slice_2.test | RUN | 0.030277 | 0.063403 | 0.095071 | 0.000588 | 0.000810 | 0.001522 |
| mp_replace.test | RUN | 0.242535 | 1.568838 | 0.996944 | 0.001564 | 0.001591 | 0.001576 |
| mp_replace_if.test | RUN | 0.238768 | 1.384269 | 0.915264 | 0.001653 | 0.001474 | 0.001434 |
| mp_replace_if_q.test | RUN | 0.236337 | 1.367049 | 0.884106 | 0.001575 | 0.001658 | 0.001536 |
| mp_copy_if.test | RUN | 0.240639 | 1.940485 | 0.863528 | 0.001723 | 0.001706 | 0.001600 |
| mp_copy_if_q.test | RUN | 0.236631 | 1.933953 | 0.870576 | 0.001542 | 0.001572 | 0.001474 |
| mp_remove.test | RUN | 0.231846 | 1.300627 | 0.897423 | 0.001538 | 0.001615 | 0.001440 |
| mp_remove_if.test | RUN | 0.240356 | 2.038062 | 0.916243 | 0.001454 | 0.001494 | 0.001539 |
| mp_remove_if_q.test | RUN | 0.239855 | 2.031908 | 0.920192 | 0.001587 | 0.001514 | 0.001598 |
| mp_partition.test | RUN | 0.235478 | 1.912891 | 0.993489 | 0.001606 | 0.001693 | 0.001506 |
| mp_partition_q.test | RUN | 0.237658 | 1.913901 | 1.004398 | 0.001586 | 0.001616 | 0.001486 |
| mp_sort.test | RUN | 0.226589 | 1.385765 | 0.854147 | 0.001622 | 0.001662 | 0.001543 |
| mp_sort_q.test | RUN | 0.232715 | 1.363371 | 0.876910 | 0.001740 | 0.001550 | 0.001623 |
| mp_find.test | RUN | 0.228307 | 1.477648 | 0.756308 | 0.001693 | 0.001556 | 0.001658 |
| mp_find_if.test | RUN | 0.225288 | 1.355205 | 0.724313 | 0.001591 | 0.001487 | 0.001440 |
| mp_find_if_q.test | RUN | 0.241750 | 1.521003 | 0.864737 | 0.001439 | 0.001578 | 0.001629 |
| mp_reverse.test | RUN | 0.491631 | 4.076621 | 1.736492 | 0.001420 | 0.001617 | 0.001634 |
| mp_fold.test | RUN | 0.835080 | 3.140357 | 4.432688 | 0.001693 | 0.001638 | 0.001321 |
| mp_fold_q.test | RUN | 0.220580 | 1.389958 | 0.828848 | 0.001474 | 0.001599 | 0.001556 |
| mp_fold_q_sf.test | RUN | 0.194692 | 0.623364 | 0.643192 | 0.001494 | 0.001725 | 0.001644 |
| mp_reverse_fold.test | RUN | 0.427401 | 3.037045 | 1.205842 | 0.001722 | 0.001474 | 0.001549 |
| mp_reverse_fold_q.test | RUN | 0.221649 | 1.641158 | 0.884169 | 0.001576 | 0.001710 | 0.001496 |
| mp_unique.test | RUN | 0.220539 | 1.509174 | 0.859554 | 0.001524 | 0.001554 | 0.001604 |
| mp_unique_if.test | RUN | 0.449875 | 3.135830 | 1.398114 | 0.001434 | 0.001530 | 0.001502 |
| mp_unique_if_q.test | RUN | 0.371916 | 3.112038 | 1.112861 | 0.001608 | 0.001528 | 0.001539 |
| mp_all_of.test | RUN | 0.567078 | 1.697508 | 1.474557 | 0.001655 | 0.001502 | 0.001516 |
| mp_all_of_q.test | RUN | 0.198908 | 0.744436 | 0.620737 | 0.001434 | 0.001682 | 0.001552 |
| mp_any_of.test | RUN | 0.543538 | 1.755696 | 1.452804 | 0.001632 | 0.001598 | 0.001591 |
| mp_any_of_q.test | RUN | 0.191660 | 0.732831 | 0.613100 | 0.001678 | 0.001790 | 0.001627 |
| mp_none_of.test | RUN | 0.551902 | 1.749481 | 1.451379 | 0.001518 | 0.001623 | 0.001483 |
| mp_none_of_q.test | RUN | 0.195512 | 0.734919 | 0.633436 | 0.001727 | 0.001638 | 0.001570 |
| mp_replace_at.test | RUN | 0.247461 | 1.484876 | 0.982898 | 0.001502 | 0.001721 | 0.001586 |
| mp_replace_at_c.test | RUN | 0.235665 | 1.514381 | 0.960464 | 0.001681 | 0.001475 | 0.001527 |
| mp_for_each.test | RUN | 0.235237 | 1.013111 | 0.985129 | 0.001532 | 0.001585 | 0.001470 |
| mp_insert.test | RUN | 0.392080 | 3.131025 | 1.399569 | 0.001574 | 0.001640 | 0.001574 |
| mp_insert_2.test | RUN | 0.031181 | 0.064825 | 0.095053 | 0.000630 | 0.000668 | 0.001492 |
| mp_erase.test | RUN | 0.440052 | 3.311201 | 1.667630 | 0.001878 | 0.001552 | 0.001634 |
| mp_erase_2.test | RUN | 0.030221 | 0.066221 | 0.096599 | 0.000696 | 0.000647 | 0.001531 |
| mp_with_index.test | RUN | 0.578518 | 6.580582 | 3.608746 | 0.002042 | 0.002025 | 0.001890 |
| mp_with_index_cx.test | RUN | 0.003319 | 0.019194 | 0.027091 | 0.000740 | 0.000689 | 0.001470 |
| mp_from_sequence.test | RUN | 0.229788 | 1.753062 | 0.914822 | 0.001685 | 0.001229 | 0.001454 |
| mp_from_sequence_2.test | RUN | 0.251458 | 2.036671 | 1.032455 | 0.001546 | 0.001526 | 0.001548 |
| mp_from_sequence_3.test | RUN | 0.213104 | 0.898173 | 0.722674 | 0.001527 | 0.001650 | 0.001348 |
| mp_min_element.test | RUN | 0.210002 | 0.803577 | 0.642283 | 0.001571 | 0.001576 | 0.001576 |
| mp_min_element_2.test | RUN | 0.029294 | 0.065466 | 0.096603 | 0.000638 | 0.000752 | 0.001472 |
| mp_min_element_q.test | RUN | 0.209040 | 0.802307 | 0.665874 | 0.001374 | 0.001515 | 0.001447 |
| mp_min_element_q_2.test | RUN | 0.030980 | 0.064109 | 0.091906 | 0.000700 | 0.000726 | 0.001571 |
| mp_max_element.test | RUN | 0.200455 | 0.795156 | 0.670153 | 0.001590 | 0.001661 | 0.001388 |
| mp_max_element_2.test | RUN | 0.031861 | 0.062932 | 0.091289 | 0.000660 | 0.000717 | 0.001624 |
| mp_max_element_q.test | RUN | 0.195798 | 0.807533 | 0.647251 | 0.001561 | 0.001510 | 0.001540 |
| mp_max_element_q_2.test | RUN | 0.029774 | 0.064127 | 0.091514 | 0.000638 | 0.000677 | 0.001423 |
| mp_nth_element.test | RUN | 0.216398 | 1.143896 | 0.813685 | 0.001473 | 0.001601 | 0.001349 |
| mp_nth_element_q.test | RUN | 0.214547 | 1.123989 | 0.815870 | 0.001798 | 0.001475 | 0.001487 |
| mp_back.test | RUN | 0.210847 | 0.915337 | 0.742410 | 0.001544 | 0.001638 | 0.001393 |
| mp_back_2.test | RUN | 0.030242 | 0.064218 | 0.095228 | 0.000660 | 0.000565 | 0.001551 |
| mp_pop_back.test | RUN | 0.664537 | 6.255735 | 1.655350 | 0.001531 | 0.001559 | 0.001596 |
| mp_pop_back_2.test | RUN | 0.032213 | 0.064331 | 0.091856 | 0.000693 | 0.000719 | 0.001502 |
| mp_flatten.test | RUN | 0.259684 | 2.201994 | 1.120344 | 0.001555 | 0.001683 | 0.001469 |
| mp_rotate_left.test | RUN | 0.256327 | 2.392940 | 1.081629 | 0.001406 | 0.001671 | 0.001398 |
| mp_rotate_right.test | RUN | 0.258262 | 2.388556 | 1.095817 | 0.001531 | 0.001627 | 0.001324 |
| mp_power_set.test | RUN | 0.246210 | 2.287625 | 1.087598 | 0.001344 | 0.001711 | 0.001646 |
| mp_partial_sum.test | RUN | 0.360618 | 3.082691 | 1.245524 | 0.001565 | 0.001620 | 0.001569 |
| mp_iterate.test | RUN | 0.220680 | 0.907862 | 0.859424 | 0.001600 | 0.001629 | 0.001655 |
| mp_pairwise_fold.test | RUN | 0.250876 | 2.105144 | 1.114037 | 0.001619 | 0.001522 | 0.001567 |
| mp_pairwise_fold_q.test | RUN | 0.195102 | 0.604202 | 0.621118 | 0.001691 | 0.001572 | 0.001600 |
| mp_sliding_fold.test | RUN | 0.554413 | 4.029618 | 2.085751 | 0.001742 | 0.001636 | 0.001690 |
| mp_sliding_fold_q.test | RUN | 0.550183 | 4.047637 | 2.085880 | 0.001540 | 0.001616 | 0.001472 |
| mp_intersperse.test | RUN | 0.235727 | 1.501323 | 0.952508 | 0.001559 | 0.001549 | 0.001591 |
| mp_split.test | RUN | 0.372784 | 2.907165 | 1.346713 | 0.001568 | 0.001742 | 0.001384 |
| mp_join.test | RUN | 0.263326 | 2.434098 | 1.194088 | 0.001618 | 0.001567 | 0.001644 |
| integral.test | RUN | 0.201180 | 1.072524 | 0.719802 | 0.001625 | 0.001580 | 0.001589 |
| mp_value.test | RUN | 0.013494 | 0.034591 | 0.047076 | 0.000693 | 0.000536 | 0.001528 |
| mp_identity.test | RUN | 0.196022 | 0.985763 | 0.691048 | 0.001642 | 0.001598 | 0.001576 |
| mp_inherit.test | RUN | 0.190212 | 0.706782 | 0.652531 | 0.001604 | 0.001606 | 0.001636 |
| mp_if.test | RUN | 0.179702 | 0.795937 | 0.627732 | 0.001445 | 0.001590 | 0.001581 |
| mp_if_sf.test | RUN | 0.188024 | 0.596448 | 0.572297 | 0.001565 | 0.001566 | 0.001528 |
| mp_eval_if.test | RUN | 0.204072 | 0.848062 | 0.661060 | 0.001429 | 0.001566 | 0.001415 |
| mp_eval_if_sf.test | RUN | 0.188671 | 0.607463 | 0.588631 | 0.001653 | 0.001518 | 0.001407 |
| mp_valid.test | RUN | 0.185583 | 0.596648 | 0.567589 | 0.001667 | 0.001524 | 0.001489 |
| mp_defer.test | RUN | 0.200636 | 1.001720 | 0.699034 | 0.001564 | 0.001668 | 0.001478 |
| mp_quote.test | RUN | 0.206440 | 1.045508 | 0.744156 | 0.001465 | 0.001573 | 0.001436 |
| mp_invoke_q.test | RUN | 0.216607 | 1.383718 | 0.828404 | 0.001508 | 0.001557 | 0.001514 |
| mp_invoke_q_sf.test | RUN | 0.180895 | 0.593135 | 0.566224 | 0.001351 | 0.001591 | 0.001359 |
| mp_quote_trait.test | RUN | 0.194922 | 1.141528 | 0.712606 | 0.001504 | 0.001484 | 0.001571 |
| mp_cond.test | RUN | 0.191073 | 0.691898 | 0.629985 | 0.001464 | 0.001670 | 0.001402 |
| mp_cond_sf.test | RUN | 0.185233 | 0.600077 | 0.598567 | 0.001610 | 0.001706 | 0.001400 |
| mp_not_fn.test | RUN | 0.176713 | 0.603425 | 0.558781 | 0.001616 | 0.001572 | 0.001353 |
| mp_eval_if_not.test | RUN | 0.195257 | 0.854437 | 0.656480 | 0.001564 | 0.001641 | 0.001603 |
| mp_eval_or.test | RUN | 0.194697 | 0.450180 | 0.599131 | 0.001592 | 0.001505 | 0.001543 |
| mp_compose.test | RUN | 0.210479 | 1.415407 | 0.784120 | 0.001540 | 0.001479 | 0.001603 |
| mp_valid_and_true.test | RUN | 0.192443 | 0.723857 | 0.621070 | 0.001650 | 0.001736 | 0.001576 |
| mp_compose_sf.test | COMPILE | 0.043440 | 0.083297 | 0.131509 | — | — | — |
| integer_sequence.test | RUN | 0.225818 | 1.398661 | 0.904152 | 0.001494 | 0.001555 | 0.001418 |
| tuple_for_each.test | RUN | 0.184180 | 0.515561 | 0.653361 | 0.001442 | 0.001488 | 0.001608 |
| tuple_for_each_cx.test | COMPILE | 0.034658 | 0.070407 | 0.104970 | — | — | — |
| tuple_apply.test | RUN | 0.192036 | 0.508690 | 0.647362 | 0.001557 | 0.001598 | 0.001526 |
| tuple_apply_cx.test | COMPILE | 0.051684 | 0.100213 | 0.150719 | — | — | — |
| construct_from_tuple.test | RUN | 0.190097 | 0.544759 | 0.641305 | 0.001630 | 0.001493 | 0.001390 |
| construct_from_tuple_cx.test | COMPILE | 0.052480 | 0.105587 | 0.136954 | — | — | — |
| tuple_transform.test | RUN | 0.295285 | 1.094843 | 1.226799 | 0.001697 | 0.001582 | 0.001538 |
| tuple_transform_2.test | RUN | 0.259817 | 0.793867 | 1.134956 | 0.001826 | 0.001646 | 0.001578 |
| tuple_transform_cx.test | COMPILE | 0.043845 | 0.095964 | 0.136634 | — | — | — |
| mp_set_contains.test | RUN | 0.188167 | 0.733607 | 0.643419 | 0.001497 | 0.001500 | 0.001600 |
| mp_set_push_back.test | RUN | 0.253938 | 2.268439 | 1.113408 | 0.001686 | 0.001668 | 0.001528 |
| mp_set_push_front.test | RUN | 0.360583 | 2.724075 | 1.290225 | 0.001579 | 0.001721 | 0.001499 |
| mp_is_set.test | RUN | 0.195638 | 0.725049 | 0.642154 | 0.001528 | 0.001705 | 0.001466 |
| mp_set_union.test | RUN | 0.244637 | 1.922224 | 1.061551 | 0.001517 | 0.001661 | 0.001512 |
| mp_set_union_sf.test | RUN | 0.193207 | 0.578537 | 0.583173 | 0.001610 | 0.001481 | 0.001566 |
| mp_set_difference.test | RUN | 0.218586 | 1.527832 | 0.863766 | 0.001543 | 0.001661 | 0.001485 |
| mp_set_difference_sf.test | RUN | 0.186798 | 0.596706 | 0.577083 | 0.001344 | 0.001532 | 0.001415 |
| mp_set_intersection.test | RUN | 0.219676 | 1.508358 | 0.857522 | 0.001471 | 0.001508 | 0.001563 |
| mp_set_intersection_sf.test | RUN | 0.186603 | 0.585808 | 0.570103 | 0.001566 | 0.001460 | 0.001516 |
| mp_all.test | RUN | 0.187690 | 0.729793 | 0.643440 | 0.001485 | 0.001753 | 0.001553 |
| mp_all_2.test | RUN | 0.570077 | 1.584676 | 1.443002 | 0.001559 | 0.001465 | 0.001507 |
| mp_and.test | RUN | 0.192518 | 0.717084 | 0.620210 | 0.001642 | 0.001654 | 0.001634 |
| mp_any.test | RUN | 0.189948 | 0.728632 | 0.593470 | 0.001529 | 0.001534 | 0.001548 |
| mp_any_2.test | RUN | 0.577838 | 1.553658 | 1.467369 | 0.001477 | 0.001542 | 0.001255 |
| mp_or.test | RUN | 0.199318 | 0.719790 | 0.623902 | 0.001494 | 0.001572 | 0.001600 |
| mp_same.test | RUN | 0.395636 | 1.212455 | 1.001765 | 0.001355 | 0.001381 | 0.001422 |
| mp_plus.test | RUN | 0.197401 | 0.864406 | 0.691814 | 0.001432 | 0.001564 | 0.001402 |
| mp_less.test | RUN | 0.191463 | 0.724828 | 0.611451 | 0.001580 | 0.001419 | 0.001533 |
| mp_min.test | RUN | 0.185442 | 0.661336 | 0.611236 | 0.001782 | 0.001668 | 0.001507 |
| mp_max.test | RUN | 0.191618 | 0.749072 | 0.633772 | 0.001682 | 0.001458 | 0.001544 |
| mp_similar.test | RUN | 0.187258 | 0.729056 | 0.624412 | 0.001458 | 0.001505 | 0.001422 |
| mp_map_find.test | RUN | 0.223131 | 1.335697 | 0.838476 | 0.001878 | 0.001542 | 0.001480 |
| mp_map_find_2.test | RUN | 0.212426 | 0.510120 | 0.698632 | 0.001489 | 0.001490 | 0.001511 |
| mp_map_find_3.test | RUN | 0.209301 | 0.513129 | 0.707338 | 0.001474 | 0.001407 | 0.001383 |
| mp_map_find_4.test | RUN | 0.198143 | 0.474412 | 0.645471 | 0.001404 | 0.001550 | 0.001526 |
| mp_map_contains.test | RUN | 0.192707 | 0.747173 | 0.643505 | 0.001633 | 0.001650 | 0.001487 |
| mp_map_insert.test | RUN | 0.258645 | 2.567321 | 1.186266 | 0.001517 | 0.001686 | 0.001354 |
| mp_map_replace.test | RUN | 0.380023 | 2.898383 | 1.377354 | 0.001447 | 0.001604 | 0.001603 |
| mp_map_erase.test | RUN | 0.250086 | 2.128528 | 1.131177 | 0.001451 | 0.001730 | 0.001418 |
| mp_map_update.test | RUN | 0.222302 | 1.379617 | 0.875850 | 0.001584 | 0.001650 | 0.001556 |
| mp_map_update_q.test | RUN | 0.226230 | 1.389456 | 0.874619 | 0.001478 | 0.001538 | 0.001421 |
| mp_map_keys.test | RUN | 0.219845 | 1.235683 | 0.849657 | 0.001403 | 0.001642 | 0.001542 |
| mp_is_map.test | RUN | 0.208062 | 0.734557 | 0.672348 | 0.001513 | 0.001447 | 0.001450 |
| mp_bind.test | RUN | 0.249973 | 2.255450 | 1.035776 | 0.001441 | 0.001509 | 0.001489 |
| mp_bind_q.test | RUN | 0.224421 | 1.393660 | 0.836441 | 0.001536 | 0.001500 | 0.001223 |
| mp_bind_front.test | RUN | 0.214725 | 1.501229 | 0.811749 | 0.001600 | 0.001638 | 0.001525 |
| mp_bind_back.test | RUN | 0.222047 | 1.497568 | 0.790214 | 0.001605 | 0.001685 | 0.001492 |
| mp_lambda.test | RUN | 0.543578 | 4.506130 | 2.151506 | 0.001661 | 0.001122 | 0.001258 |
| mpl.test | RUN | 0.445792 | 1.185570 | 1.690057 | 0.001485 | 0.001461 | 0.001462 |
| mpl_list.test | RUN | 0.237991 | 0.887327 | 0.783217 | 0.001558 | 0.001655 | 0.001485 |
| mpl_tuple.test | RUN | 0.239335 | 0.892756 | 0.757804 | 0.001536 | 0.001643 | 0.001503 |
| version.test | RUN | 0.127546 | 0.317999 | 0.400703 | 0.001754 | 0.001473 | 0.001514 |
| mp11_version.test | RUN | 0.154892 | 0.368112 | 0.462976 | 0.001608 | 0.001441 | 0.001401 |
| list_version.test | RUN | 0.132601 | 0.329191 | 0.399563 | 0.001544 | 0.001424 | 0.001415 |
| algorithm_version.test | RUN | 0.138936 | 0.344271 | 0.429565 | 0.001654 | 0.001605 | 0.001319 |
| integral_version.test | RUN | 0.125789 | 0.320416 | 0.387237 | 0.001571 | 0.001484 | 0.001382 |
| utility_version.test | RUN | 0.126253 | 0.323350 | 0.396617 | 0.001610 | 0.001412 | 0.001501 |
| function_version.test | RUN | 0.127811 | 0.330532 | 0.402856 | 0.001184 | 0.001561 | 0.001382 |
| map_version.test | RUN | 0.144761 | 0.352489 | 0.426053 | 0.001484 | 0.001428 | 0.001446 |
| set_version.test | RUN | 0.130347 | 0.335399 | 0.400362 | 0.001175 | 0.001505 | 0.001314 |
| bind_version.test | RUN | 0.141141 | 0.344564 | 0.428078 | 0.001530 | 0.001554 | 0.001516 |
| integer_sequence_version.test | RUN | 0.125130 | 0.318865 | 0.392034 | 0.001507 | 0.001465 | 0.001123 |
| tuple_version.test | RUN | 0.136703 | 0.348250 | 0.292447 | 0.001226 | 0.001459 | 0.001077 |
| mpl_version.test | RUN | 0.100723 | 0.232326 | 0.398076 | 0.001395 | 0.001196 | 0.001008 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.003×, 1.013× | 1.001× |
| clang | 1.098× | 1.099×, 1.097× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000975s | 0.000944s | 0.000976s | byte equality observed |
| bind_version.test | 10 | 0.000962s | 0.000956s | 0.001000s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000967s | 0.000964s | 0.000966s | byte equality observed |
| function_version.test | 10 | 0.000956s | 0.000976s | 0.001025s | byte equality observed |
| integer_sequence.test | 10 | 0.000960s | 0.000969s | 0.001012s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000968s | 0.000969s | 0.001013s | byte equality observed |
| integral.test | 10 | 0.000967s | 0.001006s | 0.000977s | byte equality observed |
| integral_version.test | 10 | 0.000968s | 0.000960s | 0.001048s | byte equality observed |
| list_version.test | 10 | 0.000954s | 0.000958s | 0.001048s | byte equality observed |
| map_version.test | 10 | 0.000946s | 0.000961s | 0.000995s | byte equality observed |
| mp11_version.test | 10 | 0.000961s | 0.000972s | 0.001079s | byte equality observed |
| mp_all.test | 10 | 0.000966s | 0.000976s | 0.001053s | byte equality observed |
| mp_all_2.test | 10 | 0.000964s | 0.000993s | 0.001005s | byte equality observed |
| mp_all_of.test | 10 | 0.000953s | 0.000975s | 0.001009s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000960s | 0.000977s | 0.001010s | byte equality observed |
| mp_and.test | 10 | 0.000958s | 0.000965s | 0.001017s | byte equality observed |
| mp_any.test | 10 | 0.000957s | 0.000977s | 0.001063s | byte equality observed |
| mp_any_2.test | 10 | 0.000955s | 0.000973s | 0.001070s | byte equality observed |
| mp_any_of.test | 10 | 0.000952s | 0.000972s | 0.001032s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000949s | 0.000985s | 0.001032s | byte equality observed |
| mp_append.test | 10 | 0.000959s | 0.001042s | 0.001031s | byte equality observed |
| mp_append_2.test | 10 | 0.001013s | 0.001026s | 0.001029s | byte equality observed |
| mp_append_3.test | 10 | 0.000475s | 0.000474s | 0.001007s | byte equality observed |
| mp_append_sf.test | 10 | 0.001018s | 0.001044s | 0.001017s | byte equality observed |
| mp_apply_q.test | 10 | 0.001027s | 0.001024s | 0.001076s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001006s | 0.001005s | 0.001072s | byte equality observed |
| mp_assign.test | 10 | 0.001031s | 0.001065s | 0.001020s | byte equality observed |
| mp_assign_2.test | 10 | 0.000472s | 0.000471s | 0.001016s | byte equality observed |
| mp_at.test | 10 | 0.001018s | 0.001040s | 0.001037s | byte equality observed |
| mp_at_2.test | 10 | 0.000472s | 0.000469s | 0.001017s | byte equality observed |
| mp_at_sf.test | 10 | 0.001043s | 0.001052s | 0.001013s | byte equality observed |
| mp_back.test | 10 | 0.001031s | 0.001015s | 0.001047s | byte equality observed |
| mp_back_2.test | 10 | 0.000475s | 0.000461s | 0.000980s | byte equality observed |
| mp_bind.test | 10 | 0.001005s | 0.001023s | 0.001035s | byte equality observed |
| mp_bind_back.test | 10 | 0.001059s | 0.001025s | 0.001040s | byte equality observed |
| mp_bind_front.test | 10 | 0.001041s | 0.001019s | 0.001060s | byte equality observed |
| mp_bind_q.test | 10 | 0.001019s | 0.001027s | 0.001022s | byte equality observed |
| mp_clear.test | 10 | 0.001022s | 0.001050s | 0.001016s | byte equality observed |
| mp_clear_2.test | 10 | 0.000465s | 0.000461s | 0.000978s | byte equality observed |
| mp_compose.test | 10 | 0.001029s | 0.001055s | 0.000990s | byte equality observed |
| mp_cond.test | 10 | 0.001007s | 0.001021s | 0.001041s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001019s | 0.001040s | 0.001026s | byte equality observed |
| mp_contains.test | 10 | 0.001017s | 0.001050s | 0.001060s | byte equality observed |
| mp_copy_if.test | 10 | 0.001029s | 0.001027s | 0.001023s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001063s | 0.001051s | 0.001009s | byte equality observed |
| mp_count.test | 10 | 0.001013s | 0.001052s | 0.001017s | byte equality observed |
| mp_count_if.test | 10 | 0.001039s | 0.001045s | 0.001043s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001017s | 0.001026s | 0.001031s | byte equality observed |
| mp_defer.test | 10 | 0.001001s | 0.001024s | 0.001050s | byte equality observed |
| mp_drop.test | 10 | 0.001028s | 0.001031s | 0.000994s | byte equality observed |
| mp_drop_2.test | 10 | 0.000454s | 0.000471s | 0.001015s | byte equality observed |
| mp_empty.test | 10 | 0.001028s | 0.001029s | 0.000999s | byte equality observed |
| mp_empty_2.test | 10 | 0.000471s | 0.000463s | 0.001010s | byte equality observed |
| mp_erase.test | 10 | 0.001037s | 0.001045s | 0.000988s | byte equality observed |
| mp_erase_2.test | 10 | 0.000475s | 0.000467s | 0.000999s | byte equality observed |
| mp_eval_if.test | 10 | 0.001016s | 0.001013s | 0.001044s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001005s | 0.001017s | 0.001019s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000991s | 0.001027s | 0.001016s | byte equality observed |
| mp_eval_or.test | 10 | 0.001014s | 0.001034s | 0.001021s | byte equality observed |
| mp_fill.test | 10 | 0.001014s | 0.001053s | 0.001004s | byte equality observed |
| mp_fill_2.test | 10 | 0.000471s | 0.000459s | 0.000979s | byte equality observed |
| mp_filter.test | 10 | 0.001004s | 0.001014s | 0.001002s | byte equality observed |
| mp_find.test | 10 | 0.001000s | 0.001061s | 0.001019s | byte equality observed |
| mp_find_if.test | 10 | 0.000997s | 0.001054s | 0.001002s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001014s | 0.001069s | 0.001020s | byte equality observed |
| mp_flatten.test | 10 | 0.001033s | 0.001060s | 0.001020s | byte equality observed |
| mp_fold.test | 10 | 0.001072s | 0.001039s | 0.001000s | byte equality observed |
| mp_fold_q.test | 10 | 0.001004s | 0.001018s | 0.001019s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001023s | 0.001020s | 0.000997s | byte equality observed |
| mp_for_each.test | 10 | 0.000998s | 0.001042s | 0.001027s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000989s | 0.000997s | 0.001011s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001020s | 0.001037s | 0.001011s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001024s | 0.001040s | 0.000991s | byte equality observed |
| mp_front.test | 10 | 0.001017s | 0.001006s | 0.001022s | byte equality observed |
| mp_front_2.test | 10 | 0.000461s | 0.000475s | 0.000970s | byte equality observed |
| mp_identity.test | 10 | 0.001014s | 0.001003s | 0.001042s | byte equality observed |
| mp_if.test | 10 | 0.001002s | 0.001055s | 0.001047s | byte equality observed |
| mp_if_sf.test | 10 | 0.001020s | 0.001002s | 0.001057s | byte equality observed |
| mp_inherit.test | 10 | 0.001030s | 0.001008s | 0.001077s | byte equality observed |
| mp_insert.test | 10 | 0.001023s | 0.001064s | 0.001043s | byte equality observed |
| mp_insert_2.test | 10 | 0.000463s | 0.000472s | 0.000948s | byte equality observed |
| mp_intersperse.test | 10 | 0.001023s | 0.001026s | 0.001020s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001028s | 0.001037s | 0.000982s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001015s | 0.001004s | 0.001031s | byte equality observed |
| mp_iota.test | 10 | 0.001029s | 0.001004s | 0.001015s | byte equality observed |
| mp_iota_2.test | 10 | 0.001021s | 0.001021s | 0.001016s | byte equality observed |
| mp_is_list.test | 10 | 0.001018s | 0.001008s | 0.001024s | byte equality observed |
| mp_is_map.test | 10 | 0.001038s | 0.001018s | 0.001016s | byte equality observed |
| mp_is_set.test | 10 | 0.001026s | 0.001037s | 0.001032s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000988s | 0.001021s | 0.001014s | byte equality observed |
| mp_iterate.test | 10 | 0.001015s | 0.001017s | 0.001052s | byte equality observed |
| mp_join.test | 10 | 0.001026s | 0.001052s | 0.001000s | byte equality observed |
| mp_lambda.test | 10 | 0.001043s | 0.001074s | 0.000991s | byte equality observed |
| mp_less.test | 10 | 0.001013s | 0.001027s | 0.001029s | byte equality observed |
| mp_list_c.test | 10 | 0.001002s | 0.001037s | 0.001004s | byte equality observed |
| mp_list_v.test | 10 | 0.000459s | 0.000459s | 0.000997s | byte equality observed |
| mp_map_contains.test | 10 | 0.001009s | 0.001034s | 0.001039s | byte equality observed |
| mp_map_erase.test | 10 | 0.001030s | 0.001033s | 0.001007s | byte equality observed |
| mp_map_find.test | 10 | 0.001032s | 0.001070s | 0.001002s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000991s | 0.001010s | 0.001045s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001022s | 0.001031s | 0.001021s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000999s | 0.001023s | 0.001026s | byte equality observed |
| mp_map_insert.test | 10 | 0.000999s | 0.001022s | 0.001017s | byte equality observed |
| mp_map_keys.test | 10 | 0.001033s | 0.001013s | 0.001006s | byte equality observed |
| mp_map_replace.test | 10 | 0.001042s | 0.001004s | 0.000995s | byte equality observed |
| mp_map_update.test | 10 | 0.001009s | 0.001066s | 0.000997s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001009s | 0.001023s | 0.000991s | byte equality observed |
| mp_max.test | 10 | 0.001045s | 0.001016s | 0.001037s | byte equality observed |
| mp_max_element.test | 10 | 0.001020s | 0.001034s | 0.000998s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000455s | 0.000465s | 0.000973s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001015s | 0.001030s | 0.001009s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000462s | 0.000470s | 0.000985s | byte equality observed |
| mp_min.test | 10 | 0.001024s | 0.001016s | 0.000992s | byte equality observed |
| mp_min_element.test | 10 | 0.001034s | 0.001004s | 0.001019s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000468s | 0.000468s | 0.000983s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001021s | 0.001042s | 0.000995s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000470s | 0.000472s | 0.000940s | byte equality observed |
| mp_none_of.test | 10 | 0.001027s | 0.001045s | 0.000971s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001002s | 0.001016s | 0.001019s | byte equality observed |
| mp_not_fn.test | 10 | 0.001025s | 0.001047s | 0.001027s | byte equality observed |
| mp_nth_element.test | 10 | 0.000987s | 0.001045s | 0.000990s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001003s | 0.001066s | 0.000994s | byte equality observed |
| mp_or.test | 10 | 0.001008s | 0.001027s | 0.000975s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001015s | 0.001012s | 0.001004s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001038s | 0.001050s | 0.000964s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001032s | 0.001056s | 0.001012s | byte equality observed |
| mp_partition.test | 10 | 0.001004s | 0.001053s | 0.000998s | byte equality observed |
| mp_partition_q.test | 10 | 0.000990s | 0.001057s | 0.001038s | byte equality observed |
| mp_plus.test | 10 | 0.001046s | 0.001047s | 0.001013s | byte equality observed |
| mp_pop_back.test | 10 | 0.001042s | 0.001069s | 0.001000s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000469s | 0.000450s | 0.000996s | byte equality observed |
| mp_pop_front.test | 10 | 0.001021s | 0.001050s | 0.000985s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000464s | 0.000465s | 0.000997s | byte equality observed |
| mp_power_set.test | 10 | 0.000990s | 0.001049s | 0.000995s | byte equality observed |
| mp_product.test | 10 | 0.001055s | 0.001028s | 0.000977s | byte equality observed |
| mp_push_back.test | 10 | 0.000996s | 0.001030s | 0.001014s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000468s | 0.000466s | 0.000977s | byte equality observed |
| mp_push_front.test | 10 | 0.001021s | 0.001050s | 0.000979s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000460s | 0.000472s | 0.001015s | byte equality observed |
| mp_quote.test | 10 | 0.001015s | 0.001024s | 0.001015s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001007s | 0.001000s | 0.001021s | byte equality observed |
| mp_remove.test | 10 | 0.001018s | 0.001011s | 0.000986s | byte equality observed |
| mp_remove_if.test | 10 | 0.001029s | 0.001047s | 0.001041s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001037s | 0.001037s | 0.001006s | byte equality observed |
| mp_rename.test | 10 | 0.001022s | 0.001042s | 0.000992s | byte equality observed |
| mp_rename_2.test | 10 | 0.000458s | 0.000461s | 0.000970s | byte equality observed |
| mp_rename_v.test | 10 | 0.000463s | 0.000460s | 0.000996s | byte equality observed |
| mp_repeat.test | 10 | 0.001012s | 0.001032s | 0.000998s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000456s | 0.000467s | 0.000953s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000998s | 0.001013s | 0.001012s | byte equality observed |
| mp_replace.test | 10 | 0.000992s | 0.000997s | 0.001015s | byte equality observed |
| mp_replace_at.test | 10 | 0.001008s | 0.001076s | 0.001020s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000976s | 0.001016s | 0.000997s | byte equality observed |
| mp_replace_front.test | 10 | 0.001014s | 0.001037s | 0.001003s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000453s | 0.000468s | 0.000974s | byte equality observed |
| mp_replace_if.test | 10 | 0.001017s | 0.001026s | 0.000995s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001009s | 0.001036s | 0.001050s | byte equality observed |
| mp_replace_second.test | 10 | 0.001002s | 0.001001s | 0.001017s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000467s | 0.000489s | 0.000996s | byte equality observed |
| mp_replace_third.test | 10 | 0.001025s | 0.001028s | 0.001002s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000458s | 0.000475s | 0.000971s | byte equality observed |
| mp_reverse.test | 10 | 0.001049s | 0.001009s | 0.000985s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001037s | 0.001006s | 0.001050s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001012s | 0.001061s | 0.001004s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001028s | 0.001020s | 0.001011s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001027s | 0.001017s | 0.001002s | byte equality observed |
| mp_same.test | 10 | 0.001029s | 0.001000s | 0.000992s | byte equality observed |
| mp_second.test | 10 | 0.001013s | 0.001012s | 0.001002s | byte equality observed |
| mp_second_2.test | 10 | 0.000462s | 0.000474s | 0.000991s | byte equality observed |
| mp_set_contains.test | 10 | 0.001024s | 0.001018s | 0.000997s | byte equality observed |
| mp_set_difference.test | 10 | 0.001046s | 0.001041s | 0.000992s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001010s | 0.001061s | 0.001008s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001008s | 0.001045s | 0.001059s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001006s | 0.001014s | 0.001035s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000997s | 0.001039s | 0.000990s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001023s | 0.001015s | 0.000996s | byte equality observed |
| mp_set_union.test | 10 | 0.001001s | 0.001026s | 0.001026s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001024s | 0.001044s | 0.000996s | byte equality observed |
| mp_similar.test | 10 | 0.001005s | 0.001048s | 0.001037s | byte equality observed |
| mp_size.test | 10 | 0.000990s | 0.001021s | 0.001000s | byte equality observed |
| mp_size_2.test | 10 | 0.000468s | 0.000472s | 0.000988s | byte equality observed |
| mp_slice.test | 10 | 0.001032s | 0.001011s | 0.001040s | byte equality observed |
| mp_slice_2.test | 10 | 0.000462s | 0.000480s | 0.000989s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001032s | 0.001051s | 0.000987s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001056s | 0.000997s | 0.001031s | byte equality observed |
| mp_sort.test | 10 | 0.001014s | 0.001037s | 0.001009s | byte equality observed |
| mp_sort_q.test | 10 | 0.000996s | 0.001059s | 0.001025s | byte equality observed |
| mp_split.test | 10 | 0.001015s | 0.001036s | 0.001061s | byte equality observed |
| mp_starts_with.test | 10 | 0.000984s | 0.001034s | 0.001037s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001031s | 0.001005s | 0.001017s | byte equality observed |
| mp_take.test | 10 | 0.001003s | 0.001030s | 0.001031s | byte equality observed |
| mp_take_2.test | 10 | 0.000468s | 0.000451s | 0.000967s | byte equality observed |
| mp_third.test | 10 | 0.001010s | 0.001008s | 0.001044s | byte equality observed |
| mp_third_2.test | 10 | 0.000469s | 0.000467s | 0.000977s | byte equality observed |
| mp_transform.test | 10 | 0.001016s | 0.001053s | 0.001008s | byte equality observed |
| mp_transform_2.test | 10 | 0.000982s | 0.000980s | 0.001003s | byte equality observed |
| mp_transform_front.test | 10 | 0.001011s | 0.001037s | 0.001030s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000462s | 0.000465s | 0.001009s | byte equality observed |
| mp_transform_if.test | 10 | 0.000994s | 0.001045s | 0.001022s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000987s | 0.001024s | 0.001038s | byte equality observed |
| mp_transform_q.test | 10 | 0.001018s | 0.000989s | 0.001009s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001006s | 0.000982s | 0.001022s | byte equality observed |
| mp_transform_second.test | 10 | 0.000988s | 0.001035s | 0.000999s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000470s | 0.000461s | 0.000974s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001000s | 0.001026s | 0.000991s | byte equality observed |
| mp_transform_third.test | 10 | 0.001000s | 0.001046s | 0.000997s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000448s | 0.000463s | 0.000995s | byte equality observed |
| mp_unique.test | 10 | 0.000993s | 0.001019s | 0.001008s | byte equality observed |
| mp_unique_if.test | 10 | 0.001035s | 0.001057s | 0.001034s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001047s | 0.001025s | 0.001007s | byte equality observed |
| mp_valid.test | 10 | 0.001038s | 0.001069s | 0.001032s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001013s | 0.001019s | 0.001015s | byte equality observed |
| mp_value.test | 10 | 0.000472s | 0.000466s | 0.000963s | byte equality observed |
| mp_with_index.test | 10 | 0.001416s | 0.001363s | 0.001298s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000463s | 0.000473s | 0.000964s | byte equality observed |
| mpl.test | 10 | 0.001015s | 0.000991s | 0.000990s | byte equality observed |
| mpl_list.test | 10 | 0.001009s | 0.001003s | 0.001015s | byte equality observed |
| mpl_tuple.test | 10 | 0.000999s | 0.001060s | 0.001041s | byte equality observed |
| mpl_version.test | 10 | 0.001020s | 0.001032s | 0.000989s | byte equality observed |
| set_version.test | 10 | 0.001006s | 0.001030s | 0.001008s | byte equality observed |
| tuple_apply.test | 10 | 0.001000s | 0.001014s | 0.001007s | byte equality observed |
| tuple_for_each.test | 10 | 0.000984s | 0.001059s | 0.000971s | byte equality observed |
| tuple_transform.test | 10 | 0.001025s | 0.001006s | 0.000987s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001000s | 0.001005s | 0.001039s | byte equality observed |
| tuple_version.test | 10 | 0.001025s | 0.001029s | 0.001020s | byte equality observed |
| utility_version.test | 10 | 0.001027s | 0.000986s | 0.001043s | byte equality observed |
| version.test | 10 | 0.001032s | 0.001060s | 0.001002s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
