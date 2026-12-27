# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.031757 | 0.051748 | 0.074927 | — | — | — |
| complex_h.test | COMPILE | 0.127982 | 0.227810 | 0.291947 | — | — | — |
| mp_size.test | RUN | 0.149732 | 0.714086 | 0.383640 | 0.001452 | 0.001644 | 0.001440 |
| mp_size_2.test | RUN | 0.012920 | 0.027576 | 0.035126 | 0.000753 | 0.000628 | 0.001375 |
| mp_empty.test | RUN | 0.133348 | 0.437632 | 0.368284 | 0.001449 | 0.001578 | 0.001108 |
| mp_empty_2.test | RUN | 0.013829 | 0.029261 | 0.041432 | 0.000570 | 0.000624 | 0.001278 |
| mp_assign.test | RUN | 0.159282 | 0.955453 | 0.523299 | 0.001459 | 0.001706 | 0.001276 |
| mp_assign_2.test | RUN | 0.013482 | 0.028465 | 0.040451 | 0.000626 | 0.000670 | 0.001358 |
| mp_clear.test | RUN | 0.132916 | 0.403356 | 0.393717 | 0.001451 | 0.001335 | 0.001300 |
| mp_clear_2.test | RUN | 0.011556 | 0.029449 | 0.039329 | 0.000696 | 0.000503 | 0.001441 |
| mp_front.test | RUN | 0.141866 | 0.671703 | 0.426262 | 0.001350 | 0.001630 | 0.001234 |
| mp_front_2.test | RUN | 0.013067 | 0.028854 | 0.041903 | 0.000573 | 0.000639 | 0.001223 |
| mp_pop_front.test | RUN | 0.135922 | 0.674531 | 0.448436 | 0.001468 | 0.001291 | 0.001278 |
| mp_pop_front_2.test | RUN | 0.013001 | 0.028187 | 0.037741 | 0.000584 | 0.000724 | 0.001244 |
| mp_second.test | RUN | 0.133514 | 0.444630 | 0.426866 | 0.001501 | 0.001346 | 0.001321 |
| mp_second_2.test | RUN | 0.012526 | 0.030533 | 0.039983 | 0.000598 | 0.000611 | 0.001418 |
| mp_third.test | RUN | 0.138128 | 0.409139 | 0.366005 | 0.001400 | 0.001625 | 0.001307 |
| mp_third_2.test | RUN | 0.011554 | 0.028070 | 0.042453 | 0.000737 | 0.000658 | 0.001218 |
| mp_push_front.test | RUN | 0.167058 | 1.435101 | 0.719504 | 0.001420 | 0.001575 | 0.001426 |
| mp_push_front_2.test | RUN | 0.013135 | 0.027400 | 0.040726 | 0.000542 | 0.000687 | 0.001255 |
| mp_push_back.test | RUN | 0.167543 | 1.433021 | 0.705732 | 0.001541 | 0.001395 | 0.001336 |
| mp_push_back_2.test | RUN | 0.011467 | 0.028402 | 0.041672 | 0.000572 | 0.000678 | 0.001371 |
| mp_rename.test | RUN | 0.165475 | 1.318172 | 0.633575 | 0.001489 | 0.001627 | 0.001390 |
| mp_rename_2.test | RUN | 0.013495 | 0.028742 | 0.065734 | 0.000532 | 0.000683 | 0.001350 |
| mp_append.test | RUN | 0.166854 | 1.498191 | 0.639654 | 0.001447 | 0.001624 | 0.001438 |
| mp_append_2.test | RUN | 0.337353 | 3.345606 | 0.888026 | 0.001625 | 0.001604 | 0.001280 |
| mp_append_3.test | RUN | 0.012621 | 0.028945 | 0.041267 | 0.000631 | 0.000523 | 0.001354 |
| mp_append_sf.test | RUN | 0.128881 | 0.377017 | 0.369648 | 0.001536 | 0.001523 | 0.001313 |
| mp_replace_front.test | RUN | 0.157615 | 1.065006 | 0.514362 | 0.001336 | 0.001608 | 0.001246 |
| mp_replace_front_2.test | RUN | 0.012758 | 0.028347 | 0.042315 | 0.000632 | 0.000697 | 0.001390 |
| mp_replace_second.test | RUN | 0.153664 | 0.694354 | 0.487523 | 0.001331 | 0.001533 | 0.001412 |
| mp_replace_second_2.test | RUN | 0.012733 | 0.029104 | 0.041322 | 0.000580 | 0.000664 | 0.001208 |
| mp_replace_third.test | RUN | 0.147330 | 0.563418 | 0.455571 | 0.001630 | 0.001624 | 0.001410 |
| mp_replace_third_2.test | RUN | 0.011967 | 0.028342 | 0.041790 | 0.000587 | 0.000541 | 0.001364 |
| mp_apply_q.test | RUN | 0.160660 | 1.330204 | 0.601815 | 0.001633 | 0.001599 | 0.001410 |
| mp_apply_q_sf.test | RUN | 0.138903 | 0.372710 | 0.353359 | 0.001660 | 0.001547 | 0.001505 |
| mp_is_list.test | RUN | 0.140148 | 0.444381 | 0.369360 | 0.001467 | 0.001642 | 0.001406 |
| mp_list_c.test | RUN | 0.154637 | 0.544900 | 0.403616 | 0.001398 | 0.001592 | 0.001245 |
| mp_transform_front.test | RUN | 0.162047 | 1.085219 | 0.527426 | 0.001744 | 0.001380 | 0.001424 |
| mp_transform_front_2.test | RUN | 0.014042 | 0.029617 | 0.040979 | 0.000585 | 0.000636 | 0.001255 |
| mp_transform_second.test | RUN | 0.155956 | 0.923753 | 0.513892 | 0.001506 | 0.001282 | 0.001260 |
| mp_transform_second_2.test | RUN | 0.013941 | 0.028078 | 0.039664 | 0.000778 | 0.000669 | 0.001468 |
| mp_transform_third.test | RUN | 0.151015 | 0.714853 | 0.429737 | 0.001440 | 0.001438 | 0.001233 |
| mp_transform_third_2.test | RUN | 0.013338 | 0.028897 | 0.043544 | 0.000536 | 0.000503 | 0.001251 |
| mp_list_v.test | RUN | 0.014110 | 0.027848 | 0.039137 | 0.000604 | 0.000631 | 0.001196 |
| mp_rename_v.test | RUN | 0.012382 | 0.027260 | 0.039730 | 0.000581 | 0.000493 | 0.001118 |
| mp_is_value_list.test | RUN | 0.137569 | 0.275070 | 0.355840 | 0.001635 | 0.001587 | 0.001308 |
| mp_transform.test | RUN | 0.303838 | 2.240912 | 1.131704 | 0.001720 | 0.001602 | 0.001174 |
| mp_transform_2.test | RUN | 0.132101 | 0.252710 | 0.311279 | 0.001610 | 0.001604 | 0.001294 |
| mp_transform_q.test | RUN | 0.291503 | 2.125019 | 1.086184 | 0.001416 | 0.001582 | 0.001333 |
| mp_transform_q_2.test | RUN | 0.300458 | 0.689189 | 1.399614 | 0.001463 | 0.001659 | 0.001503 |
| mp_transform_sf.test | RUN | 0.142896 | 0.388341 | 0.386335 | 0.001503 | 0.001402 | 0.001459 |
| mp_transform_if.test | RUN | 0.166800 | 1.043370 | 0.598633 | 0.001517 | 0.001441 | 0.001390 |
| mp_transform_if_q.test | RUN | 0.164793 | 1.058003 | 0.582449 | 0.001473 | 0.001565 | 0.001219 |
| mp_filter.test | RUN | 0.156509 | 0.632826 | 0.436078 | 0.001596 | 0.001404 | 0.001290 |
| mp_fill.test | RUN | 0.151844 | 0.487102 | 0.432612 | 0.001489 | 0.001626 | 0.001399 |
| mp_fill_2.test | RUN | 0.023052 | 0.041022 | 0.059167 | 0.000558 | 0.000698 | 0.001416 |
| mp_count.test | RUN | 0.283071 | 1.133013 | 0.680747 | 0.001497 | 0.001444 | 0.001376 |
| mp_count_if.test | RUN | 0.289831 | 1.158470 | 0.730239 | 0.001667 | 0.001410 | 0.001239 |
| mp_count_if_q.test | RUN | 0.146389 | 0.761004 | 0.424306 | 0.001412 | 0.001344 | 0.001311 |
| mp_contains.test | RUN | 0.140057 | 0.461570 | 0.388885 | 0.001294 | 0.001498 | 0.001320 |
| mp_starts_with.test | RUN | 0.148583 | 0.466575 | 0.378969 | 0.001415 | 0.001216 | 0.001308 |
| mp_starts_with_sf.test | RUN | 0.139424 | 0.397651 | 0.392482 | 0.001308 | 0.001270 | 0.001451 |
| mp_repeat.test | RUN | 0.183388 | 1.914788 | 0.767184 | 0.001566 | 0.001408 | 0.001377 |
| mp_repeat_2.test | RUN | 0.022482 | 0.040430 | 0.062355 | 0.000603 | 0.000723 | 0.001465 |
| mp_repeat_3.test | RUN | 0.170913 | 0.254946 | 0.375002 | 0.001599 | 0.001593 | 0.001518 |
| mp_product.test | RUN | 0.156901 | 1.159626 | 0.539602 | 0.001493 | 0.001538 | 0.001427 |
| mp_drop.test | RUN | 0.161642 | 1.448189 | 0.629379 | 0.001359 | 0.001775 | 0.001428 |
| mp_drop_2.test | RUN | 0.021912 | 0.042756 | 0.062021 | 0.000673 | 0.000629 | 0.001310 |
| mp_iota.test | RUN | 0.169318 | 1.244148 | 0.576033 | 0.001671 | 0.001418 | 0.001498 |
| mp_iota_2.test | RUN | 0.170738 | 1.444987 | 0.633274 | 0.001204 | 0.001643 | 0.001314 |
| mp_at.test | RUN | 0.146187 | 0.642211 | 0.416057 | 0.001597 | 0.001318 | 0.001347 |
| mp_at_2.test | RUN | 0.022179 | 0.043586 | 0.063583 | 0.000723 | 0.000686 | 0.001341 |
| mp_at_sf.test | RUN | 0.145103 | 0.402530 | 0.498646 | 0.001479 | 0.001557 | 0.003273 |
| mp_take.test | RUN | 0.222333 | 1.908371 | 1.014102 | 0.001774 | 0.001713 | 0.001522 |
| mp_take_2.test | RUN | 0.023146 | 0.041849 | 0.126030 | 0.000735 | 0.000681 | 0.001128 |
| mp_slice.test | RUN | 0.280311 | 1.938862 | 1.129105 | 0.001798 | 0.001526 | 0.001407 |
| mp_slice_2.test | RUN | 0.025806 | 0.043284 | 0.143833 | 0.000602 | 0.000673 | 0.001519 |
| mp_replace.test | RUN | 0.175611 | 0.978605 | 0.632331 | 0.001793 | 0.001294 | 0.001564 |
| mp_replace_if.test | RUN | 0.172204 | 0.852067 | 0.609901 | 0.001562 | 0.001354 | 0.001557 |
| mp_replace_if_q.test | RUN | 0.170886 | 0.852902 | 0.561372 | 0.001309 | 0.001588 | 0.001528 |
| mp_copy_if.test | RUN | 0.170290 | 1.165783 | 0.554561 | 0.001852 | 0.001164 | 0.001440 |
| mp_copy_if_q.test | RUN | 0.170568 | 1.174225 | 0.556696 | 0.001613 | 0.001427 | 0.001337 |
| mp_remove.test | RUN | 0.171111 | 0.800034 | 0.539482 | 0.001694 | 0.001632 | 0.001232 |
| mp_remove_if.test | RUN | 0.172793 | 1.233411 | 0.594083 | 0.001439 | 0.001570 | 0.001468 |
| mp_remove_if_q.test | RUN | 0.172943 | 1.215192 | 0.580322 | 0.001817 | 0.001440 | 0.001319 |
| mp_partition.test | RUN | 0.173062 | 1.161631 | 0.624820 | 0.001628 | 0.001608 | 0.001309 |
| mp_partition_q.test | RUN | 0.180424 | 1.163742 | 0.631117 | 0.001606 | 0.001760 | 0.001289 |
| mp_sort.test | RUN | 0.174056 | 0.860832 | 0.512757 | 0.001462 | 0.001596 | 0.001518 |
| mp_sort_q.test | RUN | 0.168783 | 0.851925 | 0.547318 | 0.001712 | 0.001490 | 0.001432 |
| mp_find.test | RUN | 0.167492 | 0.921294 | 0.487797 | 0.001396 | 0.001399 | 0.001364 |
| mp_find_if.test | RUN | 0.162597 | 0.842769 | 0.441230 | 0.001556 | 0.001687 | 0.001501 |
| mp_find_if_q.test | RUN | 0.174288 | 0.946454 | 0.537815 | 0.001495 | 0.001569 | 0.001446 |
| mp_reverse.test | RUN | 0.325441 | 2.536931 | 1.085177 | 0.001838 | 0.001310 | 0.001387 |
| mp_fold.test | RUN | 0.540644 | 1.994729 | 2.825157 | 0.001628 | 0.001276 | 0.001410 |
| mp_fold_q.test | RUN | 0.167300 | 0.872018 | 0.503742 | 0.001284 | 0.001628 | 0.001445 |
| mp_fold_q_sf.test | RUN | 0.145706 | 0.415821 | 0.412598 | 0.001281 | 0.001593 | 0.003213 |
| mp_reverse_fold.test | RUN | 0.280143 | 1.914348 | 0.757564 | 0.001816 | 0.001559 | 0.001306 |
| mp_reverse_fold_q.test | RUN | 0.164295 | 1.028557 | 0.536877 | 0.001473 | 0.001453 | 0.001107 |
| mp_unique.test | RUN | 0.170419 | 0.978210 | 0.541146 | 0.001816 | 0.001603 | 0.001516 |
| mp_unique_if.test | RUN | 0.298729 | 1.976192 | 0.860136 | 0.001576 | 0.001627 | 0.001612 |
| mp_unique_if_q.test | RUN | 0.255539 | 1.958459 | 0.688939 | 0.001460 | 0.001318 | 0.001410 |
| mp_all_of.test | RUN | 0.410905 | 1.068093 | 0.903582 | 0.001756 | 0.001736 | 0.001479 |
| mp_all_of_q.test | RUN | 0.147292 | 0.465409 | 0.398737 | 0.001655 | 0.001640 | 0.001478 |
| mp_any_of.test | RUN | 0.406707 | 1.097797 | 0.890166 | 0.001509 | 0.001505 | 0.001398 |
| mp_any_of_q.test | RUN | 0.150489 | 0.464333 | 0.395442 | 0.001820 | 0.001602 | 0.001369 |
| mp_none_of.test | RUN | 0.411040 | 1.085508 | 0.843396 | 0.001794 | 0.001498 | 0.001529 |
| mp_none_of_q.test | RUN | 0.151217 | 0.463915 | 0.395262 | 0.001368 | 0.001692 | 0.001339 |
| mp_replace_at.test | RUN | 0.169880 | 0.913254 | 0.610493 | 0.001768 | 0.001257 | 0.001440 |
| mp_replace_at_c.test | RUN | 0.172950 | 0.906279 | 0.614193 | 0.001625 | 0.001248 | 0.001288 |
| mp_for_each.test | RUN | 0.179199 | 0.633553 | 0.629035 | 0.001636 | 0.001490 | 0.001535 |
| mp_insert.test | RUN | 0.283035 | 1.938331 | 0.870106 | 0.001480 | 0.001631 | 0.001336 |
| mp_insert_2.test | RUN | 0.025195 | 0.041014 | 0.062894 | 0.000533 | 0.000608 | 0.001270 |
| mp_erase.test | RUN | 0.297699 | 2.063848 | 1.044719 | 0.001634 | 0.001600 | 0.001471 |
| mp_erase_2.test | RUN | 0.023813 | 0.040588 | 0.065885 | 0.000565 | 0.000735 | 0.001414 |
| mp_with_index.test | RUN | 0.387425 | 4.121031 | 2.212536 | 0.002284 | 0.002245 | 0.002022 |
| mp_with_index_cx.test | RUN | 0.002941 | 0.015231 | 0.022382 | 0.000755 | 0.000726 | 0.001553 |
| mp_from_sequence.test | RUN | 0.177785 | 1.069958 | 0.595989 | 0.001584 | 0.001462 | 0.001573 |
| mp_from_sequence_2.test | RUN | 0.185236 | 1.280471 | 0.638100 | 0.001616 | 0.001390 | 0.001350 |
| mp_from_sequence_3.test | RUN | 0.158536 | 0.559343 | 0.422590 | 0.001650 | 0.001692 | 0.001474 |
| mp_min_element.test | RUN | 0.157930 | 0.552894 | 0.409480 | 0.001702 | 0.001556 | 0.001604 |
| mp_min_element_2.test | RUN | 0.023664 | 0.042693 | 0.062969 | 0.000577 | 0.000699 | 0.001429 |
| mp_min_element_q.test | RUN | 0.154322 | 0.510603 | 0.401626 | 0.001770 | 0.001578 | 0.001475 |
| mp_min_element_q_2.test | RUN | 0.023749 | 0.041335 | 0.066500 | 0.000535 | 0.000596 | 0.001507 |
| mp_max_element.test | RUN | 0.152012 | 0.491947 | 0.456261 | 0.001490 | 0.001559 | 0.001308 |
| mp_max_element_2.test | RUN | 0.023741 | 0.040644 | 0.066563 | 0.000613 | 0.000693 | 0.001521 |
| mp_max_element_q.test | RUN | 0.158921 | 0.517272 | 0.425370 | 0.001585 | 0.001686 | 0.001598 |
| mp_max_element_q_2.test | RUN | 0.024545 | 0.043499 | 0.064618 | 0.000855 | 0.000506 | 0.001343 |
| mp_nth_element.test | RUN | 0.170579 | 0.736164 | 0.539263 | 0.001682 | 0.001545 | 0.001543 |
| mp_nth_element_q.test | RUN | 0.166128 | 0.738352 | 0.544240 | 0.001538 | 0.001593 | 0.001324 |
| mp_back.test | RUN | 0.158393 | 0.594823 | 0.470472 | 0.001699 | 0.001550 | 0.001250 |
| mp_back_2.test | RUN | 0.024734 | 0.043621 | 0.065610 | 0.000534 | 0.000579 | 0.001581 |
| mp_pop_back.test | RUN | 0.424477 | 3.870178 | 1.069645 | 0.001560 | 0.001398 | 0.001707 |
| mp_pop_back_2.test | RUN | 0.023859 | 0.042509 | 0.065750 | 0.000748 | 0.000594 | 0.001591 |
| mp_flatten.test | RUN | 0.185775 | 1.371313 | 0.729045 | 0.001509 | 0.001547 | 0.001529 |
| mp_rotate_left.test | RUN | 0.183352 | 1.431959 | 0.682248 | 0.001516 | 0.001478 | 0.001402 |
| mp_rotate_right.test | RUN | 0.195043 | 1.440783 | 0.695114 | 0.001717 | 0.001246 | 0.001325 |
| mp_power_set.test | RUN | 0.182101 | 1.393830 | 0.695175 | 0.001778 | 0.001480 | 0.001320 |
| mp_partial_sum.test | RUN | 0.252417 | 1.873675 | 0.795861 | 0.001593 | 0.001353 | 0.001170 |
| mp_iterate.test | RUN | 0.165553 | 0.547292 | 0.543147 | 0.001515 | 0.001636 | 0.001222 |
| mp_pairwise_fold.test | RUN | 0.186963 | 1.304698 | 0.713070 | 0.001377 | 0.001718 | 0.001634 |
| mp_pairwise_fold_q.test | RUN | 0.153600 | 0.380135 | 0.425410 | 0.001869 | 0.001489 | 0.001621 |
| mp_sliding_fold.test | RUN | 0.348729 | 2.482728 | 1.379917 | 0.001732 | 0.001420 | 0.001453 |
| mp_sliding_fold_q.test | RUN | 0.350077 | 2.489491 | 1.386659 | 0.001293 | 0.001419 | 0.001488 |
| mp_intersperse.test | RUN | 0.177949 | 0.928954 | 0.629832 | 0.001600 | 0.001588 | 0.001575 |
| mp_split.test | RUN | 0.261772 | 1.768645 | 0.897064 | 0.001648 | 0.001468 | 0.001506 |
| mp_join.test | RUN | 0.210374 | 1.488275 | 0.807884 | 0.001628 | 0.001535 | 0.001616 |
| integral.test | RUN | 0.158140 | 0.661426 | 0.485042 | 0.001523 | 0.001183 | 0.001427 |
| mp_value.test | RUN | 0.010910 | 0.023627 | 0.039319 | 0.000768 | 0.000606 | 0.001333 |
| mp_identity.test | RUN | 0.149299 | 0.598175 | 0.465189 | 0.001678 | 0.002630 | 0.001646 |
| mp_inherit.test | RUN | 0.147069 | 0.436535 | 0.427984 | 0.001802 | 0.001436 | 0.001292 |
| mp_if.test | RUN | 0.144883 | 0.482372 | 0.429921 | 0.001771 | 0.001785 | 0.001581 |
| mp_if_sf.test | RUN | 0.141394 | 0.351155 | 0.373195 | 0.001707 | 0.001314 | 0.001589 |
| mp_eval_if.test | RUN | 0.150820 | 0.594421 | 0.435644 | 0.001627 | 0.001389 | 0.001782 |
| mp_eval_if_sf.test | RUN | 0.140695 | 0.408888 | 0.434262 | 0.001826 | 0.001357 | 0.001507 |
| mp_valid.test | RUN | 0.146002 | 0.411798 | 0.443245 | 0.001710 | 0.001363 | 0.001608 |
| mp_defer.test | RUN | 0.149857 | 0.644691 | 0.491404 | 0.001534 | 0.001471 | 0.001770 |
| mp_quote.test | RUN | 0.152031 | 0.635138 | 0.504352 | 0.001669 | 0.001578 | 0.001329 |
| mp_invoke_q.test | RUN | 0.155426 | 0.836651 | 0.571514 | 0.001791 | 0.001547 | 0.001384 |
| mp_invoke_q_sf.test | RUN | 0.139096 | 0.377810 | 0.410891 | 0.001485 | 0.001579 | 0.001621 |
| mp_quote_trait.test | RUN | 0.148520 | 0.722312 | 0.455740 | 0.001546 | 0.001468 | 0.001594 |
| mp_cond.test | RUN | 0.143940 | 0.430988 | 0.399263 | 0.001664 | 0.001413 | 0.001349 |
| mp_cond_sf.test | RUN | 0.134743 | 0.380453 | 0.376661 | 0.001678 | 0.001583 | 0.001428 |
| mp_not_fn.test | RUN | 0.139196 | 0.383564 | 0.352747 | 0.001578 | 0.001584 | 0.001197 |
| mp_eval_if_not.test | RUN | 0.145808 | 0.527277 | 0.437880 | 0.001668 | 0.001465 | 0.001410 |
| mp_eval_or.test | RUN | 0.137317 | 0.281850 | 0.402190 | 0.001616 | 0.001526 | 0.001608 |
| mp_compose.test | RUN | 0.152865 | 0.868454 | 0.492418 | 0.001646 | 0.001493 | 0.001351 |
| mp_valid_and_true.test | RUN | 0.136577 | 0.445475 | 0.405673 | 0.001525 | 0.001582 | 0.001290 |
| mp_compose_sf.test | COMPILE | 0.034011 | 0.055492 | 0.090573 | — | — | — |
| integer_sequence.test | RUN | 0.164293 | 0.867016 | 0.572000 | 0.001296 | 0.001521 | 0.001373 |
| tuple_for_each.test | RUN | 0.145455 | 0.318850 | 0.415476 | 0.001662 | 0.001280 | 0.001409 |
| tuple_for_each_cx.test | COMPILE | 0.026700 | 0.048709 | 0.068549 | — | — | — |
| tuple_apply.test | RUN | 0.145063 | 0.312564 | 0.392681 | 0.001594 | 0.001512 | 0.001445 |
| tuple_apply_cx.test | COMPILE | 0.038675 | 0.065089 | 0.098461 | — | — | — |
| construct_from_tuple.test | RUN | 0.144761 | 0.348860 | 0.399630 | 0.001680 | 0.001316 | 0.001260 |
| construct_from_tuple_cx.test | COMPILE | 0.039209 | 0.069728 | 0.093493 | — | — | — |
| tuple_transform.test | RUN | 0.223939 | 0.671854 | 0.831540 | 0.001683 | 0.001345 | 0.001748 |
| tuple_transform_2.test | RUN | 0.199540 | 0.503339 | 0.741436 | 0.001663 | 0.001416 | 0.001772 |
| tuple_transform_cx.test | COMPILE | 0.034089 | 0.060584 | 0.092972 | — | — | — |
| mp_set_contains.test | RUN | 0.144227 | 0.449453 | 0.405657 | 0.001814 | 0.001489 | 0.001617 |
| mp_set_push_back.test | RUN | 0.186461 | 1.384280 | 0.732530 | 0.001792 | 0.001461 | 0.001832 |
| mp_set_push_front.test | RUN | 0.241177 | 1.651284 | 0.861960 | 0.001513 | 0.001406 | 0.001743 |
| mp_is_set.test | RUN | 0.142175 | 0.453713 | 0.419930 | 0.001698 | 0.001495 | 0.001502 |
| mp_set_union.test | RUN | 0.175748 | 1.181445 | 0.712200 | 0.001842 | 0.001580 | 0.001440 |
| mp_set_union_sf.test | RUN | 0.138856 | 0.365072 | 0.379974 | 0.001700 | 0.001489 | 0.001507 |
| mp_set_difference.test | RUN | 0.166089 | 0.914114 | 0.627978 | 0.001442 | 0.001533 | 0.001566 |
| mp_set_difference_sf.test | RUN | 0.141117 | 0.375270 | 0.432038 | 0.001726 | 0.001614 | 0.001345 |
| mp_set_intersection.test | RUN | 0.166141 | 0.919496 | 0.622358 | 0.001688 | 0.001619 | 0.001588 |
| mp_set_intersection_sf.test | RUN | 0.141508 | 0.366592 | 0.456244 | 0.001574 | 0.001657 | 0.001532 |
| mp_all.test | RUN | 0.146904 | 0.445532 | 0.406522 | 0.001681 | 0.001595 | 0.001487 |
| mp_all_2.test | RUN | 0.416626 | 1.014140 | 0.989539 | 0.001719 | 0.001542 | 0.001606 |
| mp_and.test | RUN | 0.143333 | 0.450166 | 0.407052 | 0.001765 | 0.001632 | 0.001452 |
| mp_any.test | RUN | 0.146134 | 0.467779 | 0.484879 | 0.001400 | 0.001697 | 0.001646 |
| mp_any_2.test | RUN | 0.440289 | 1.007729 | 0.947090 | 0.001592 | 0.001605 | 0.001366 |
| mp_or.test | RUN | 0.144470 | 0.464498 | 0.416011 | 0.001706 | 0.001529 | 0.001507 |
| mp_same.test | RUN | 0.295842 | 0.779963 | 0.643848 | 0.001485 | 0.001348 | 0.001178 |
| mp_plus.test | RUN | 0.156656 | 0.533305 | 0.434374 | 0.001430 | 0.001310 | 0.001103 |
| mp_less.test | RUN | 0.148199 | 0.449219 | 0.379898 | 0.002084 | 0.001491 | 0.001387 |
| mp_min.test | RUN | 0.143677 | 0.423226 | 0.392301 | 0.001586 | 0.001610 | 0.001242 |
| mp_max.test | RUN | 0.147134 | 0.462950 | 0.397686 | 0.001634 | 0.001522 | 0.001082 |
| mp_similar.test | RUN | 0.145401 | 0.438684 | 0.372724 | 0.001401 | 0.001319 | 0.001449 |
| mp_map_find.test | RUN | 0.160983 | 0.828067 | 0.559193 | 0.001792 | 0.001224 | 0.001534 |
| mp_map_find_2.test | RUN | 0.155227 | 0.319206 | 0.488230 | 0.001738 | 0.001508 | 0.001239 |
| mp_map_find_3.test | RUN | 0.157080 | 0.328938 | 0.478670 | 0.001363 | 0.001346 | 0.001397 |
| mp_map_find_4.test | RUN | 0.147774 | 0.298741 | 0.415856 | 0.001547 | 0.001419 | 0.001582 |
| mp_map_contains.test | RUN | 0.146212 | 0.457621 | 0.397344 | 0.001739 | 0.001660 | 0.001424 |
| mp_map_insert.test | RUN | 0.186995 | 1.542401 | 0.752136 | 0.001636 | 0.001602 | 0.001612 |
| mp_map_replace.test | RUN | 0.252162 | 1.790994 | 0.884959 | 0.001640 | 0.001576 | 0.001215 |
| mp_map_erase.test | RUN | 0.180891 | 1.301180 | 0.711627 | 0.001550 | 0.001569 | 0.001274 |
| mp_map_update.test | RUN | 0.172851 | 0.848294 | 0.557137 | 0.001774 | 0.001642 | 0.001289 |
| mp_map_update_q.test | RUN | 0.163443 | 0.862235 | 0.555803 | 0.001481 | 0.001470 | 0.001239 |
| mp_map_keys.test | RUN | 0.164193 | 0.767354 | 0.537115 | 0.001432 | 0.001424 | 0.001544 |
| mp_is_map.test | RUN | 0.158449 | 0.471023 | 0.423019 | 0.001531 | 0.001512 | 0.001086 |
| mp_bind.test | RUN | 0.181265 | 1.431760 | 0.644929 | 0.001758 | 0.001495 | 0.001407 |
| mp_bind_q.test | RUN | 0.169252 | 0.875908 | 0.524750 | 0.001805 | 0.001363 | 0.001233 |
| mp_bind_front.test | RUN | 0.162911 | 0.949597 | 0.489998 | 0.001569 | 0.001531 | 0.001517 |
| mp_bind_back.test | RUN | 0.163106 | 0.938939 | 0.507701 | 0.001640 | 0.001409 | 0.001274 |
| mp_lambda.test | RUN | 0.353918 | 2.909853 | 1.447513 | 0.001472 | 0.001128 | 0.001321 |
| mpl.test | RUN | 0.317207 | 0.751683 | 1.138976 | 0.001787 | 0.001560 | 0.001502 |
| mpl_list.test | RUN | 0.181645 | 0.563867 | 0.542961 | 0.001520 | 0.001510 | 0.001509 |
| mpl_tuple.test | RUN | 0.182332 | 0.565507 | 0.552050 | 0.001475 | 0.001317 | 0.001266 |
| version.test | RUN | 0.095825 | 0.204915 | 0.248162 | 0.001670 | 0.001404 | 0.001262 |
| mp11_version.test | RUN | 0.118000 | 0.232543 | 0.297386 | 0.001525 | 0.001354 | 0.001336 |
| list_version.test | RUN | 0.099637 | 0.217934 | 0.249850 | 0.001525 | 0.001554 | 0.001221 |
| algorithm_version.test | RUN | 0.109573 | 0.217189 | 0.278406 | 0.001782 | 0.001467 | 0.001377 |
| integral_version.test | RUN | 0.097170 | 0.202641 | 0.257531 | 0.001729 | 0.001368 | 0.001423 |
| utility_version.test | RUN | 0.097271 | 0.210080 | 0.255909 | 0.001524 | 0.001508 | 0.001480 |
| function_version.test | RUN | 0.100589 | 0.213793 | 0.271146 | 0.001402 | 0.001509 | 0.001604 |
| map_version.test | RUN | 0.109250 | 0.220808 | 0.286691 | 0.001766 | 0.001456 | 0.001229 |
| set_version.test | RUN | 0.096806 | 0.217741 | 0.261259 | 0.001772 | 0.001571 | 0.001330 |
| bind_version.test | RUN | 0.109537 | 0.233740 | 0.281857 | 0.001477 | 0.001507 | 0.001638 |
| integer_sequence_version.test | RUN | 0.095013 | 0.242994 | 0.268475 | 0.001315 | 0.001311 | 0.001531 |
| tuple_version.test | RUN | 0.111960 | 0.263342 | 0.273917 | 0.001373 | 0.001578 | 0.001176 |
| mpl_version.test | RUN | 0.080059 | 0.170219 | 0.216345 | 0.001277 | 0.001146 | 0.001230 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.005×, 1.007× | 1.013× |
| clang | 1.066× | 1.057×, 1.076× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000811s | 0.000811s | 0.000832s | byte equality observed |
| bind_version.test | 10 | 0.000831s | 0.000809s | 0.000832s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000814s | 0.000815s | 0.000820s | byte equality observed |
| function_version.test | 10 | 0.000808s | 0.000810s | 0.000846s | byte equality observed |
| integer_sequence.test | 10 | 0.000803s | 0.000820s | 0.000855s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000812s | 0.000809s | 0.000838s | byte equality observed |
| integral.test | 10 | 0.000808s | 0.000831s | 0.000831s | byte equality observed |
| integral_version.test | 10 | 0.000808s | 0.000818s | 0.000867s | byte equality observed |
| list_version.test | 10 | 0.000812s | 0.000819s | 0.000828s | byte equality observed |
| map_version.test | 10 | 0.000821s | 0.000802s | 0.000823s | byte equality observed |
| mp11_version.test | 10 | 0.000837s | 0.000837s | 0.000833s | byte equality observed |
| mp_all.test | 10 | 0.000827s | 0.000859s | 0.000831s | byte equality observed |
| mp_all_2.test | 10 | 0.000826s | 0.000836s | 0.000845s | byte equality observed |
| mp_all_of.test | 10 | 0.000835s | 0.000842s | 0.000837s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000833s | 0.000858s | 0.000828s | byte equality observed |
| mp_and.test | 10 | 0.000847s | 0.000873s | 0.000839s | byte equality observed |
| mp_any.test | 10 | 0.000861s | 0.000857s | 0.000818s | byte equality observed |
| mp_any_2.test | 10 | 0.000835s | 0.000862s | 0.000838s | byte equality observed |
| mp_any_of.test | 10 | 0.000838s | 0.000846s | 0.000862s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000834s | 0.000853s | 0.000850s | byte equality observed |
| mp_append.test | 10 | 0.000833s | 0.000870s | 0.000831s | byte equality observed |
| mp_append_2.test | 10 | 0.000859s | 0.000846s | 0.000839s | byte equality observed |
| mp_append_3.test | 10 | 0.000399s | 0.000398s | 0.000810s | byte equality observed |
| mp_append_sf.test | 10 | 0.000828s | 0.000844s | 0.000838s | byte equality observed |
| mp_apply_q.test | 10 | 0.000843s | 0.000861s | 0.000822s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000839s | 0.000836s | 0.000847s | byte equality observed |
| mp_assign.test | 10 | 0.000829s | 0.000852s | 0.000836s | byte equality observed |
| mp_assign_2.test | 10 | 0.000398s | 0.000398s | 0.000821s | byte equality observed |
| mp_at.test | 10 | 0.000850s | 0.000848s | 0.000844s | byte equality observed |
| mp_at_2.test | 10 | 0.000395s | 0.000397s | 0.000800s | byte equality observed |
| mp_at_sf.test | 10 | 0.000844s | 0.000829s | 0.000854s | byte equality observed |
| mp_back.test | 10 | 0.000847s | 0.000848s | 0.000860s | byte equality observed |
| mp_back_2.test | 10 | 0.000396s | 0.000393s | 0.000838s | byte equality observed |
| mp_bind.test | 10 | 0.000842s | 0.000846s | 0.000827s | byte equality observed |
| mp_bind_back.test | 10 | 0.000850s | 0.000829s | 0.000844s | byte equality observed |
| mp_bind_front.test | 10 | 0.000823s | 0.000848s | 0.000829s | byte equality observed |
| mp_bind_q.test | 10 | 0.000845s | 0.000863s | 0.000832s | byte equality observed |
| mp_clear.test | 10 | 0.000828s | 0.000875s | 0.000827s | byte equality observed |
| mp_clear_2.test | 10 | 0.000404s | 0.000409s | 0.000804s | byte equality observed |
| mp_compose.test | 10 | 0.000838s | 0.000856s | 0.000835s | byte equality observed |
| mp_cond.test | 10 | 0.000842s | 0.000851s | 0.000843s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000845s | 0.000858s | 0.000840s | byte equality observed |
| mp_contains.test | 10 | 0.000828s | 0.000825s | 0.000837s | byte equality observed |
| mp_copy_if.test | 10 | 0.000816s | 0.000859s | 0.000837s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000843s | 0.000855s | 0.000837s | byte equality observed |
| mp_count.test | 10 | 0.000822s | 0.000848s | 0.000811s | byte equality observed |
| mp_count_if.test | 10 | 0.000824s | 0.000862s | 0.000815s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000852s | 0.000849s | 0.000840s | byte equality observed |
| mp_defer.test | 10 | 0.000833s | 0.000849s | 0.000833s | byte equality observed |
| mp_drop.test | 10 | 0.000837s | 0.000852s | 0.000817s | byte equality observed |
| mp_drop_2.test | 10 | 0.000399s | 0.000399s | 0.000816s | byte equality observed |
| mp_empty.test | 10 | 0.000830s | 0.000869s | 0.000826s | byte equality observed |
| mp_empty_2.test | 10 | 0.000392s | 0.000399s | 0.000796s | byte equality observed |
| mp_erase.test | 10 | 0.000864s | 0.000863s | 0.000820s | byte equality observed |
| mp_erase_2.test | 10 | 0.000394s | 0.000403s | 0.000797s | byte equality observed |
| mp_eval_if.test | 10 | 0.000838s | 0.000863s | 0.000829s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000845s | 0.000860s | 0.000817s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000829s | 0.000838s | 0.000826s | byte equality observed |
| mp_eval_or.test | 10 | 0.000817s | 0.000833s | 0.000822s | byte equality observed |
| mp_fill.test | 10 | 0.000836s | 0.000850s | 0.000820s | byte equality observed |
| mp_fill_2.test | 10 | 0.000395s | 0.000407s | 0.000811s | byte equality observed |
| mp_filter.test | 10 | 0.000829s | 0.000833s | 0.000841s | byte equality observed |
| mp_find.test | 10 | 0.000843s | 0.000865s | 0.000830s | byte equality observed |
| mp_find_if.test | 10 | 0.000836s | 0.000836s | 0.000833s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000840s | 0.000865s | 0.000835s | byte equality observed |
| mp_flatten.test | 10 | 0.000824s | 0.000865s | 0.000828s | byte equality observed |
| mp_fold.test | 10 | 0.000872s | 0.000881s | 0.000840s | byte equality observed |
| mp_fold_q.test | 10 | 0.000845s | 0.000850s | 0.000843s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000831s | 0.000841s | 0.000829s | byte equality observed |
| mp_for_each.test | 10 | 0.000865s | 0.000833s | 0.000842s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000839s | 0.000855s | 0.000828s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000844s | 0.000846s | 0.000818s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000837s | 0.000843s | 0.000823s | byte equality observed |
| mp_front.test | 10 | 0.000858s | 0.000847s | 0.000830s | byte equality observed |
| mp_front_2.test | 10 | 0.000400s | 0.000412s | 0.000816s | byte equality observed |
| mp_identity.test | 10 | 0.000841s | 0.000854s | 0.000829s | byte equality observed |
| mp_if.test | 10 | 0.000832s | 0.000847s | 0.000831s | byte equality observed |
| mp_if_sf.test | 10 | 0.000821s | 0.000831s | 0.000814s | byte equality observed |
| mp_inherit.test | 10 | 0.000839s | 0.000849s | 0.000826s | byte equality observed |
| mp_insert.test | 10 | 0.000857s | 0.000865s | 0.000841s | byte equality observed |
| mp_insert_2.test | 10 | 0.000399s | 0.000403s | 0.000814s | byte equality observed |
| mp_intersperse.test | 10 | 0.000825s | 0.000821s | 0.000836s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000831s | 0.000839s | 0.000833s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000829s | 0.000832s | 0.000841s | byte equality observed |
| mp_iota.test | 10 | 0.000832s | 0.000831s | 0.000847s | byte equality observed |
| mp_iota_2.test | 10 | 0.000845s | 0.000826s | 0.000855s | byte equality observed |
| mp_is_list.test | 10 | 0.000824s | 0.000833s | 0.000840s | byte equality observed |
| mp_is_map.test | 10 | 0.000827s | 0.000835s | 0.000839s | byte equality observed |
| mp_is_set.test | 10 | 0.000844s | 0.000848s | 0.000827s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000848s | 0.000834s | 0.000837s | byte equality observed |
| mp_iterate.test | 10 | 0.000841s | 0.000842s | 0.000851s | byte equality observed |
| mp_join.test | 10 | 0.000841s | 0.000840s | 0.000825s | byte equality observed |
| mp_lambda.test | 10 | 0.000877s | 0.000842s | 0.000841s | byte equality observed |
| mp_less.test | 10 | 0.000842s | 0.000839s | 0.000822s | byte equality observed |
| mp_list_c.test | 10 | 0.000860s | 0.000831s | 0.000830s | byte equality observed |
| mp_list_v.test | 10 | 0.000404s | 0.000398s | 0.000799s | byte equality observed |
| mp_map_contains.test | 10 | 0.000851s | 0.000842s | 0.000817s | byte equality observed |
| mp_map_erase.test | 10 | 0.000829s | 0.000833s | 0.000823s | byte equality observed |
| mp_map_find.test | 10 | 0.000842s | 0.000843s | 0.000823s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000833s | 0.000822s | 0.000807s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000817s | 0.000832s | 0.000812s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000830s | 0.000826s | 0.000811s | byte equality observed |
| mp_map_insert.test | 10 | 0.000835s | 0.000844s | 0.000816s | byte equality observed |
| mp_map_keys.test | 10 | 0.000840s | 0.000847s | 0.000826s | byte equality observed |
| mp_map_replace.test | 10 | 0.000844s | 0.000834s | 0.000830s | byte equality observed |
| mp_map_update.test | 10 | 0.000847s | 0.000844s | 0.000830s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000827s | 0.000829s | 0.000817s | byte equality observed |
| mp_max.test | 10 | 0.000847s | 0.000838s | 0.000844s | byte equality observed |
| mp_max_element.test | 10 | 0.000831s | 0.000850s | 0.000832s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000396s | 0.000391s | 0.000819s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000848s | 0.000842s | 0.000837s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000398s | 0.000394s | 0.000806s | byte equality observed |
| mp_min.test | 10 | 0.000839s | 0.000857s | 0.000824s | byte equality observed |
| mp_min_element.test | 10 | 0.000830s | 0.000833s | 0.000837s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000404s | 0.000394s | 0.000838s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000843s | 0.000840s | 0.000839s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000397s | 0.000397s | 0.000818s | byte equality observed |
| mp_none_of.test | 10 | 0.000833s | 0.000825s | 0.000836s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000824s | 0.000859s | 0.000833s | byte equality observed |
| mp_not_fn.test | 10 | 0.000830s | 0.000835s | 0.000825s | byte equality observed |
| mp_nth_element.test | 10 | 0.000829s | 0.000846s | 0.000834s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000837s | 0.000834s | 0.000854s | byte equality observed |
| mp_or.test | 10 | 0.000829s | 0.000857s | 0.000845s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000841s | 0.000831s | 0.000833s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000844s | 0.000847s | 0.000848s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000873s | 0.000844s | 0.000824s | byte equality observed |
| mp_partition.test | 10 | 0.000840s | 0.000839s | 0.000835s | byte equality observed |
| mp_partition_q.test | 10 | 0.000867s | 0.000826s | 0.000842s | byte equality observed |
| mp_plus.test | 10 | 0.000855s | 0.000862s | 0.000834s | byte equality observed |
| mp_pop_back.test | 10 | 0.000857s | 0.000848s | 0.000833s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000405s | 0.000401s | 0.000796s | byte equality observed |
| mp_pop_front.test | 10 | 0.000845s | 0.000845s | 0.000836s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000409s | 0.000399s | 0.000822s | byte equality observed |
| mp_power_set.test | 10 | 0.000833s | 0.000869s | 0.000828s | byte equality observed |
| mp_product.test | 10 | 0.000823s | 0.000847s | 0.000823s | byte equality observed |
| mp_push_back.test | 10 | 0.000861s | 0.000845s | 0.000816s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000398s | 0.000388s | 0.000807s | byte equality observed |
| mp_push_front.test | 10 | 0.000855s | 0.000866s | 0.000829s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000400s | 0.000387s | 0.000802s | byte equality observed |
| mp_quote.test | 10 | 0.000851s | 0.000834s | 0.000807s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000849s | 0.000826s | 0.000809s | byte equality observed |
| mp_remove.test | 10 | 0.000827s | 0.000827s | 0.000820s | byte equality observed |
| mp_remove_if.test | 10 | 0.000861s | 0.000840s | 0.000816s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000831s | 0.000819s | 0.000826s | byte equality observed |
| mp_rename.test | 10 | 0.000839s | 0.000832s | 0.000826s | byte equality observed |
| mp_rename_2.test | 10 | 0.000408s | 0.000400s | 0.000812s | byte equality observed |
| mp_rename_v.test | 10 | 0.000397s | 0.000386s | 0.000813s | byte equality observed |
| mp_repeat.test | 10 | 0.000851s | 0.000846s | 0.000831s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000400s | 0.000396s | 0.000805s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000826s | 0.000840s | 0.000833s | byte equality observed |
| mp_replace.test | 10 | 0.000825s | 0.000842s | 0.000851s | byte equality observed |
| mp_replace_at.test | 10 | 0.000826s | 0.000850s | 0.000849s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000819s | 0.000846s | 0.000837s | byte equality observed |
| mp_replace_front.test | 10 | 0.000841s | 0.000856s | 0.000835s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000400s | 0.000392s | 0.000817s | byte equality observed |
| mp_replace_if.test | 10 | 0.000835s | 0.000836s | 0.000846s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000844s | 0.000859s | 0.000859s | byte equality observed |
| mp_replace_second.test | 10 | 0.000833s | 0.000858s | 0.000849s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000397s | 0.000393s | 0.000826s | byte equality observed |
| mp_replace_third.test | 10 | 0.000840s | 0.000853s | 0.000851s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000396s | 0.000391s | 0.000822s | byte equality observed |
| mp_reverse.test | 10 | 0.000848s | 0.000858s | 0.000833s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000847s | 0.000861s | 0.000835s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000840s | 0.000844s | 0.000861s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000837s | 0.000853s | 0.000838s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000832s | 0.000828s | 0.000836s | byte equality observed |
| mp_same.test | 10 | 0.000836s | 0.000822s | 0.000857s | byte equality observed |
| mp_second.test | 10 | 0.000846s | 0.000834s | 0.000836s | byte equality observed |
| mp_second_2.test | 10 | 0.000405s | 0.000391s | 0.000821s | byte equality observed |
| mp_set_contains.test | 10 | 0.000833s | 0.000830s | 0.000847s | byte equality observed |
| mp_set_difference.test | 10 | 0.000837s | 0.000861s | 0.000825s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000816s | 0.000859s | 0.000839s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000835s | 0.000838s | 0.000844s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000836s | 0.000843s | 0.000840s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000838s | 0.000838s | 0.000832s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000852s | 0.000830s | 0.000821s | byte equality observed |
| mp_set_union.test | 10 | 0.000847s | 0.000854s | 0.000854s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000845s | 0.000846s | 0.000842s | byte equality observed |
| mp_similar.test | 10 | 0.000825s | 0.000827s | 0.000833s | byte equality observed |
| mp_size.test | 10 | 0.000833s | 0.000852s | 0.000822s | byte equality observed |
| mp_size_2.test | 10 | 0.000394s | 0.000398s | 0.000816s | byte equality observed |
| mp_slice.test | 10 | 0.000852s | 0.000847s | 0.000825s | byte equality observed |
| mp_slice_2.test | 10 | 0.000395s | 0.000398s | 0.000795s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000843s | 0.000858s | 0.000831s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000845s | 0.000844s | 0.000851s | byte equality observed |
| mp_sort.test | 10 | 0.000811s | 0.000857s | 0.000832s | byte equality observed |
| mp_sort_q.test | 10 | 0.000835s | 0.000876s | 0.000820s | byte equality observed |
| mp_split.test | 10 | 0.000851s | 0.000859s | 0.000832s | byte equality observed |
| mp_starts_with.test | 10 | 0.000827s | 0.000850s | 0.000818s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000822s | 0.000848s | 0.000847s | byte equality observed |
| mp_take.test | 10 | 0.000840s | 0.000843s | 0.000829s | byte equality observed |
| mp_take_2.test | 10 | 0.000396s | 0.000395s | 0.000823s | byte equality observed |
| mp_third.test | 10 | 0.000839s | 0.000836s | 0.000833s | byte equality observed |
| mp_third_2.test | 10 | 0.000401s | 0.000397s | 0.000805s | byte equality observed |
| mp_transform.test | 10 | 0.000841s | 0.000858s | 0.000816s | byte equality observed |
| mp_transform_2.test | 10 | 0.000824s | 0.000817s | 0.000799s | byte equality observed |
| mp_transform_front.test | 10 | 0.000832s | 0.000867s | 0.000824s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000395s | 0.000394s | 0.000776s | byte equality observed |
| mp_transform_if.test | 10 | 0.000836s | 0.000857s | 0.000830s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000829s | 0.000848s | 0.000834s | byte equality observed |
| mp_transform_q.test | 10 | 0.000839s | 0.000860s | 0.000812s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000844s | 0.000861s | 0.000824s | byte equality observed |
| mp_transform_second.test | 10 | 0.000830s | 0.000859s | 0.000835s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000396s | 0.000398s | 0.000805s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000839s | 0.000838s | 0.000821s | byte equality observed |
| mp_transform_third.test | 10 | 0.000835s | 0.000845s | 0.000825s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000400s | 0.000413s | 0.000800s | byte equality observed |
| mp_unique.test | 10 | 0.000846s | 0.000849s | 0.000819s | byte equality observed |
| mp_unique_if.test | 10 | 0.000857s | 0.000848s | 0.000831s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000852s | 0.000855s | 0.000809s | byte equality observed |
| mp_valid.test | 10 | 0.000826s | 0.000840s | 0.000827s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000840s | 0.000846s | 0.000825s | byte equality observed |
| mp_value.test | 10 | 0.000402s | 0.000391s | 0.000828s | byte equality observed |
| mp_with_index.test | 10 | 0.001219s | 0.001203s | 0.001124s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000403s | 0.000392s | 0.000811s | byte equality observed |
| mpl.test | 10 | 0.000852s | 0.000858s | 0.000847s | byte equality observed |
| mpl_list.test | 10 | 0.000855s | 0.000840s | 0.000834s | byte equality observed |
| mpl_tuple.test | 10 | 0.000867s | 0.000850s | 0.000842s | byte equality observed |
| mpl_version.test | 10 | 0.000856s | 0.000857s | 0.000813s | byte equality observed |
| set_version.test | 10 | 0.000833s | 0.000846s | 0.000824s | byte equality observed |
| tuple_apply.test | 10 | 0.000835s | 0.000825s | 0.000840s | byte equality observed |
| tuple_for_each.test | 10 | 0.000847s | 0.000858s | 0.000830s | byte equality observed |
| tuple_transform.test | 10 | 0.000845s | 0.000858s | 0.000844s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000851s | 0.000844s | 0.000806s | byte equality observed |
| tuple_version.test | 10 | 0.000832s | 0.000833s | 0.000811s | byte equality observed |
| utility_version.test | 10 | 0.000841s | 0.000835s | 0.000817s | byte equality observed |
| version.test | 10 | 0.000834s | 0.000847s | 0.000814s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
