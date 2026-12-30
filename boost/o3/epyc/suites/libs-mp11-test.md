# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.032120 | 0.071321 | 0.121981 | — | — | — |
| complex_h.test | COMPILE | 0.148388 | 0.312676 | 0.473740 | — | — | — |
| mp_size.test | RUN | 0.172175 | 0.946230 | 0.557449 | 0.001540 | 0.001623 | 0.001452 |
| mp_size_2.test | RUN | 0.015793 | 0.034661 | 0.052384 | 0.000635 | 0.000737 | 0.001613 |
| mp_empty.test | RUN | 0.168657 | 0.574647 | 0.583730 | 0.001541 | 0.001777 | 0.001652 |
| mp_empty_2.test | RUN | 0.015771 | 0.037498 | 0.058427 | 0.000545 | 0.000655 | 0.001489 |
| mp_assign.test | RUN | 0.185536 | 1.225710 | 0.727828 | 0.001474 | 0.001814 | 0.001390 |
| mp_assign_2.test | RUN | 0.016003 | 0.038263 | 0.049737 | 0.000640 | 0.000795 | 0.001228 |
| mp_clear.test | RUN | 0.190296 | 0.527712 | 0.552059 | 0.001592 | 0.001369 | 0.001352 |
| mp_clear_2.test | RUN | 0.017330 | 0.037352 | 0.058870 | 0.000573 | 0.000587 | 0.001610 |
| mp_front.test | RUN | 0.180520 | 0.862402 | 0.650966 | 0.001504 | 0.001717 | 0.001670 |
| mp_front_2.test | RUN | 0.015937 | 0.034190 | 0.055810 | 0.000578 | 0.000580 | 0.001513 |
| mp_pop_front.test | RUN | 0.176530 | 0.884007 | 0.623951 | 0.001655 | 0.001617 | 0.001653 |
| mp_pop_front_2.test | RUN | 0.015544 | 0.034765 | 0.052557 | 0.000662 | 0.000757 | 0.001663 |
| mp_second.test | RUN | 0.172918 | 0.554905 | 0.568685 | 0.001609 | 0.001718 | 0.001381 |
| mp_second_2.test | RUN | 0.016100 | 0.037280 | 0.057662 | 0.000652 | 0.000749 | 0.001646 |
| mp_third.test | RUN | 0.160776 | 0.520570 | 0.567635 | 0.001779 | 0.001753 | 0.001640 |
| mp_third_2.test | RUN | 0.016138 | 0.035584 | 0.049793 | 0.000606 | 0.000663 | 0.001418 |
| mp_push_front.test | RUN | 0.218853 | 1.849779 | 0.988231 | 0.001578 | 0.001710 | 0.001554 |
| mp_push_front_2.test | RUN | 0.015093 | 0.035387 | 0.057759 | 0.000758 | 0.000760 | 0.001709 |
| mp_push_back.test | RUN | 0.217687 | 1.865407 | 0.988947 | 0.001524 | 0.001512 | 0.001470 |
| mp_push_back_2.test | RUN | 0.015844 | 0.037450 | 0.057036 | 0.000771 | 0.000761 | 0.001733 |
| mp_rename.test | RUN | 0.205694 | 1.702585 | 0.840351 | 0.001796 | 0.001602 | 0.001489 |
| mp_rename_2.test | RUN | 0.015450 | 0.036935 | 0.056797 | 0.000598 | 0.000772 | 0.001569 |
| mp_append.test | RUN | 0.205597 | 1.935221 | 0.939988 | 0.001672 | 0.001778 | 0.001693 |
| mp_append_2.test | RUN | 0.480452 | 4.305253 | 1.224980 | 0.001560 | 0.001532 | 0.001681 |
| mp_append_3.test | RUN | 0.016075 | 0.034816 | 0.058772 | 0.000762 | 0.000593 | 0.001516 |
| mp_append_sf.test | RUN | 0.168196 | 0.487948 | 0.562249 | 0.001538 | 0.001607 | 0.001556 |
| mp_replace_front.test | RUN | 0.189628 | 1.383882 | 0.748517 | 0.001514 | 0.001728 | 0.001273 |
| mp_replace_front_2.test | RUN | 0.016099 | 0.033805 | 0.055915 | 0.000606 | 0.000755 | 0.001442 |
| mp_replace_second.test | RUN | 0.185666 | 0.896014 | 0.685218 | 0.001550 | 0.001798 | 0.001803 |
| mp_replace_second_2.test | RUN | 0.015952 | 0.037423 | 0.050044 | 0.000607 | 0.000751 | 0.001434 |
| mp_replace_third.test | RUN | 0.182958 | 0.736381 | 0.669721 | 0.001586 | 0.001742 | 0.001673 |
| mp_replace_third_2.test | RUN | 0.015857 | 0.036742 | 0.058213 | 0.000700 | 0.000615 | 0.001635 |
| mp_apply_q.test | RUN | 0.202231 | 1.690318 | 0.902882 | 0.001459 | 0.001686 | 0.001628 |
| mp_apply_q_sf.test | RUN | 0.165091 | 0.508304 | 0.542765 | 0.001580 | 0.001738 | 0.001744 |
| mp_is_list.test | RUN | 0.170549 | 0.589748 | 0.549165 | 0.001535 | 0.001710 | 0.001447 |
| mp_list_c.test | RUN | 0.176679 | 0.716366 | 0.608554 | 0.001614 | 0.001696 | 0.001454 |
| mp_transform_front.test | RUN | 0.190385 | 1.372947 | 0.785203 | 0.001476 | 0.001562 | 0.001619 |
| mp_transform_front_2.test | RUN | 0.015261 | 0.036142 | 0.058299 | 0.000732 | 0.000578 | 0.001583 |
| mp_transform_second.test | RUN | 0.187107 | 1.197982 | 0.722148 | 0.001680 | 0.001608 | 0.001154 |
| mp_transform_second_2.test | RUN | 0.015642 | 0.035191 | 0.047600 | 0.000671 | 0.000737 | 0.001646 |
| mp_transform_third.test | RUN | 0.171965 | 0.930996 | 0.599892 | 0.001520 | 0.001522 | 0.001550 |
| mp_transform_third_2.test | RUN | 0.014424 | 0.035793 | 0.057750 | 0.000710 | 0.000682 | 0.001510 |
| mp_list_v.test | RUN | 0.015926 | 0.035331 | 0.054293 | 0.000575 | 0.000588 | 0.001395 |
| mp_rename_v.test | RUN | 0.014963 | 0.034540 | 0.049261 | 0.000631 | 0.000718 | 0.001584 |
| mp_is_value_list.test | RUN | 0.159309 | 0.373827 | 0.542856 | 0.001769 | 0.001526 | 0.001684 |
| mp_transform.test | RUN | 0.389985 | 2.902490 | 1.559200 | 0.001782 | 0.001379 | 0.001618 |
| mp_transform_2.test | RUN | 0.161010 | 0.339733 | 0.517558 | 0.001708 | 0.001794 | 0.001498 |
| mp_transform_q.test | RUN | 0.386520 | 2.738924 | 1.545301 | 0.001636 | 0.001777 | 0.001687 |
| mp_transform_q_2.test | RUN | 0.396621 | 0.906776 | 1.961784 | 0.001682 | 0.001702 | 0.001214 |
| mp_transform_sf.test | RUN | 0.176111 | 0.511790 | 0.588380 | 0.001558 | 0.001694 | 0.001510 |
| mp_transform_if.test | RUN | 0.214517 | 1.383937 | 0.866311 | 0.001791 | 0.001694 | 0.001600 |
| mp_transform_if_q.test | RUN | 0.207312 | 1.367784 | 0.872938 | 0.001577 | 0.001670 | 0.001378 |
| mp_filter.test | RUN | 0.188381 | 0.824874 | 0.666714 | 0.001574 | 0.001598 | 0.001748 |
| mp_fill.test | RUN | 0.177638 | 0.627615 | 0.605079 | 0.001642 | 0.001577 | 0.001695 |
| mp_fill_2.test | RUN | 0.028165 | 0.058363 | 0.084476 | 0.000637 | 0.000831 | 0.001654 |
| mp_count.test | RUN | 0.360920 | 1.502791 | 0.970210 | 0.001558 | 0.001581 | 0.001598 |
| mp_count_if.test | RUN | 0.383668 | 1.539039 | 1.066071 | 0.001650 | 0.001521 | 0.001511 |
| mp_count_if_q.test | RUN | 0.185065 | 0.987607 | 0.632374 | 0.001680 | 0.001739 | 0.001588 |
| mp_contains.test | RUN | 0.177642 | 0.603476 | 0.598898 | 0.001468 | 0.001579 | 0.001630 |
| mp_starts_with.test | RUN | 0.179357 | 0.608432 | 0.619003 | 0.001471 | 0.001676 | 0.001599 |
| mp_starts_with_sf.test | RUN | 0.172703 | 0.536186 | 0.528828 | 0.001587 | 0.001762 | 0.001524 |
| mp_repeat.test | RUN | 0.229321 | 2.456781 | 1.094489 | 0.001674 | 0.001744 | 0.001558 |
| mp_repeat_2.test | RUN | 0.027799 | 0.058370 | 0.095654 | 0.000709 | 0.000726 | 0.001496 |
| mp_repeat_3.test | RUN | 0.216499 | 0.331787 | 0.556768 | 0.001766 | 0.001421 | 0.001728 |
| mp_product.test | RUN | 0.198388 | 1.501882 | 0.796160 | 0.001551 | 0.001771 | 0.001457 |
| mp_drop.test | RUN | 0.206230 | 1.865530 | 0.873488 | 0.001469 | 0.001536 | 0.001428 |
| mp_drop_2.test | RUN | 0.028396 | 0.058823 | 0.095914 | 0.000685 | 0.000733 | 0.001525 |
| mp_iota.test | RUN | 0.208108 | 1.592322 | 0.814766 | 0.001656 | 0.001736 | 0.001508 |
| mp_iota_2.test | RUN | 0.222656 | 1.898839 | 0.940428 | 0.001512 | 0.001748 | 0.001324 |
| mp_at.test | RUN | 0.181088 | 0.831975 | 0.636476 | 0.001590 | 0.001753 | 0.001649 |
| mp_at_2.test | RUN | 0.027929 | 0.055017 | 0.096256 | 0.000642 | 0.000631 | 0.001630 |
| mp_at_sf.test | RUN | 0.171348 | 0.504362 | 0.588425 | 0.001491 | 0.001737 | 0.001641 |
| mp_take.test | RUN | 0.276317 | 2.413540 | 1.087328 | 0.001506 | 0.001500 | 0.001709 |
| mp_take_2.test | RUN | 0.028253 | 0.055342 | 0.094397 | 0.000707 | 0.000769 | 0.001369 |
| mp_slice.test | RUN | 0.357163 | 2.456619 | 1.362818 | 0.001757 | 0.001706 | 0.001684 |
| mp_slice_2.test | RUN | 0.027476 | 0.058607 | 0.097305 | 0.000637 | 0.000787 | 0.001616 |
| mp_replace.test | RUN | 0.212685 | 1.266702 | 0.878137 | 0.001585 | 0.001707 | 0.001800 |
| mp_replace_if.test | RUN | 0.193051 | 1.103668 | 0.840328 | 0.001544 | 0.001744 | 0.001596 |
| mp_replace_if_q.test | RUN | 0.202464 | 1.117735 | 0.839302 | 0.001588 | 0.001787 | 0.001706 |
| mp_copy_if.test | RUN | 0.201080 | 1.549539 | 0.790593 | 0.001797 | 0.001741 | 0.001747 |
| mp_copy_if_q.test | RUN | 0.205023 | 1.561271 | 0.805072 | 0.001538 | 0.001578 | 0.001580 |
| mp_remove.test | RUN | 0.202915 | 1.038477 | 0.824443 | 0.001582 | 0.001417 | 0.001650 |
| mp_remove_if.test | RUN | 0.202789 | 1.631420 | 0.832128 | 0.001484 | 0.001754 | 0.001655 |
| mp_remove_if_q.test | RUN | 0.213779 | 1.655138 | 0.835160 | 0.001707 | 0.001602 | 0.001741 |
| mp_partition.test | RUN | 0.210816 | 1.548206 | 0.901161 | 0.001570 | 0.001367 | 0.001698 |
| mp_partition_q.test | RUN | 0.211093 | 1.564055 | 0.930951 | 0.001733 | 0.001757 | 0.001639 |
| mp_sort.test | RUN | 0.200563 | 1.130191 | 0.723782 | 0.001186 | 0.001755 | 0.001650 |
| mp_sort_q.test | RUN | 0.201850 | 1.094569 | 0.812262 | 0.001786 | 0.001554 | 0.001589 |
| mp_find.test | RUN | 0.196245 | 1.179965 | 0.699185 | 0.001561 | 0.001535 | 0.001694 |
| mp_find_if.test | RUN | 0.188134 | 1.099807 | 0.656296 | 0.001788 | 0.001588 | 0.001732 |
| mp_find_if_q.test | RUN | 0.205827 | 1.240474 | 0.844852 | 0.001265 | 0.001742 | 0.001769 |
| mp_reverse.test | RUN | 0.407148 | 3.189365 | 1.487655 | 0.001608 | 0.001806 | 0.001674 |
| mp_fold.test | RUN | 0.690128 | 2.544006 | 3.684419 | 0.001588 | 0.001765 | 0.001548 |
| mp_fold_q.test | RUN | 0.187465 | 1.112035 | 0.760441 | 0.001476 | 0.001794 | 0.001604 |
| mp_fold_q_sf.test | RUN | 0.171617 | 0.511157 | 0.605933 | 0.001572 | 0.001771 | 0.001642 |
| mp_reverse_fold.test | RUN | 0.354252 | 2.419998 | 1.095167 | 0.001807 | 0.001730 | 0.001357 |
| mp_reverse_fold_q.test | RUN | 0.198021 | 1.350229 | 0.820215 | 0.001504 | 0.001802 | 0.001654 |
| mp_unique.test | RUN | 0.195447 | 1.206969 | 0.779311 | 0.001471 | 0.001721 | 0.001684 |
| mp_unique_if.test | RUN | 0.368028 | 2.491120 | 1.229979 | 0.001528 | 0.001706 | 0.001383 |
| mp_unique_if_q.test | RUN | 0.314538 | 2.445838 | 1.023102 | 0.001551 | 0.001686 | 0.001616 |
| mp_all_of.test | RUN | 0.503552 | 1.361298 | 1.313777 | 0.001776 | 0.001730 | 0.001652 |
| mp_all_of_q.test | RUN | 0.178970 | 0.601974 | 0.589141 | 0.001389 | 0.001752 | 0.001638 |
| mp_any_of.test | RUN | 0.500190 | 1.430866 | 1.332035 | 0.001608 | 0.001637 | 0.001405 |
| mp_any_of_q.test | RUN | 0.171330 | 0.612970 | 0.616168 | 0.001778 | 0.001668 | 0.001582 |
| mp_none_of.test | RUN | 0.500612 | 1.407908 | 1.313271 | 0.001500 | 0.001614 | 0.001494 |
| mp_none_of_q.test | RUN | 0.175337 | 0.603870 | 0.541182 | 0.001610 | 0.001904 | 0.001632 |
| mp_replace_at.test | RUN | 0.206089 | 1.223804 | 0.796664 | 0.001684 | 0.001637 | 0.001644 |
| mp_replace_at_c.test | RUN | 0.209367 | 1.190969 | 0.895477 | 0.001388 | 0.001627 | 0.001662 |
| mp_for_each.test | RUN | 0.209669 | 0.893747 | 0.990131 | 0.001708 | 0.001252 | 0.001485 |
| mp_insert.test | RUN | 0.329596 | 2.422450 | 1.270013 | 0.001534 | 0.001282 | 0.001738 |
| mp_insert_2.test | RUN | 0.027933 | 0.053873 | 0.097275 | 0.000632 | 0.000773 | 0.001654 |
| mp_erase.test | RUN | 0.370666 | 2.594595 | 1.489461 | 0.001675 | 0.001736 | 0.001615 |
| mp_erase_2.test | RUN | 0.027438 | 0.058776 | 0.082727 | 0.000734 | 0.000724 | 0.001635 |
| mp_with_index.test | RUN | 0.491670 | 5.343344 | 3.179437 | 0.002224 | 0.002022 | 0.002040 |
| mp_with_index_cx.test | RUN | 0.003046 | 0.017828 | 0.027751 | 0.000733 | 0.000734 | 0.001531 |
| mp_from_sequence.test | RUN | 0.208244 | 1.393179 | 0.804957 | 0.001614 | 0.001474 | 0.001603 |
| mp_from_sequence_2.test | RUN | 0.219646 | 1.630656 | 0.957674 | 0.001537 | 0.001779 | 0.001622 |
| mp_from_sequence_3.test | RUN | 0.182079 | 0.715786 | 0.657556 | 0.001605 | 0.001768 | 0.001511 |
| mp_min_element.test | RUN | 0.178707 | 0.658090 | 0.618910 | 0.001493 | 0.004923 | 0.001387 |
| mp_min_element_2.test | RUN | 0.028455 | 0.055288 | 0.094763 | 0.000608 | 0.000749 | 0.001617 |
| mp_min_element_q.test | RUN | 0.181959 | 0.671988 | 0.616206 | 0.001601 | 0.001625 | 0.001654 |
| mp_min_element_q_2.test | RUN | 0.028207 | 0.059933 | 0.083523 | 0.000644 | 0.000755 | 0.001467 |
| mp_max_element.test | RUN | 0.178185 | 0.668525 | 0.604343 | 0.001578 | 0.001782 | 0.001708 |
| mp_max_element_2.test | RUN | 0.027732 | 0.054096 | 0.098220 | 0.000606 | 0.000583 | 0.001557 |
| mp_max_element_q.test | RUN | 0.175574 | 0.645760 | 0.604298 | 0.001742 | 0.001742 | 0.001641 |
| mp_max_element_q_2.test | RUN | 0.027916 | 0.053860 | 0.090723 | 0.000643 | 0.000820 | 0.001525 |
| mp_nth_element.test | RUN | 0.199850 | 0.926183 | 0.748581 | 0.001594 | 0.001775 | 0.001716 |
| mp_nth_element_q.test | RUN | 0.194109 | 0.917870 | 0.706034 | 0.001508 | 0.001493 | 0.001402 |
| mp_back.test | RUN | 0.197824 | 0.769575 | 0.707931 | 0.001516 | 0.001547 | 0.001436 |
| mp_back_2.test | RUN | 0.028259 | 0.055724 | 0.097621 | 0.000747 | 0.000719 | 0.001613 |
| mp_pop_back.test | RUN | 0.539802 | 4.949005 | 1.413567 | 0.001711 | 0.001598 | 0.001254 |
| mp_pop_back_2.test | RUN | 0.029003 | 0.054014 | 0.081702 | 0.000794 | 0.000680 | 0.001612 |
| mp_flatten.test | RUN | 0.221888 | 1.772557 | 1.008132 | 0.001778 | 0.001688 | 0.001530 |
| mp_rotate_left.test | RUN | 0.228388 | 1.906598 | 0.983084 | 0.001468 | 0.001725 | 0.001452 |
| mp_rotate_right.test | RUN | 0.219984 | 1.916619 | 0.990559 | 0.001760 | 0.001499 | 0.001610 |
| mp_power_set.test | RUN | 0.216703 | 1.822526 | 0.975329 | 0.001738 | 0.001760 | 0.001501 |
| mp_partial_sum.test | RUN | 0.313441 | 2.428416 | 1.113374 | 0.001850 | 0.001754 | 0.001242 |
| mp_iterate.test | RUN | 0.202221 | 0.742439 | 0.788213 | 0.001571 | 0.001781 | 0.001494 |
| mp_pairwise_fold.test | RUN | 0.216013 | 1.690564 | 1.007787 | 0.001469 | 0.001776 | 0.001582 |
| mp_pairwise_fold_q.test | RUN | 0.178090 | 0.501438 | 0.614359 | 0.001857 | 0.001721 | 0.001672 |
| mp_sliding_fold.test | RUN | 0.457170 | 3.205588 | 1.821239 | 0.001572 | 0.001830 | 0.001666 |
| mp_sliding_fold_q.test | RUN | 0.449289 | 3.207943 | 1.801469 | 0.001461 | 0.001630 | 0.001625 |
| mp_intersperse.test | RUN | 0.210004 | 1.220624 | 0.885149 | 0.001806 | 0.001668 | 0.001665 |
| mp_split.test | RUN | 0.316264 | 2.320541 | 1.184906 | 0.001756 | 0.001701 | 0.001430 |
| mp_join.test | RUN | 0.237653 | 1.938526 | 1.053875 | 0.001453 | 0.001846 | 0.001691 |
| integral.test | RUN | 0.184916 | 0.864833 | 0.660795 | 0.001663 | 0.001861 | 0.001645 |
| mp_value.test | RUN | 0.011707 | 0.031643 | 0.042398 | 0.000676 | 0.000733 | 0.001655 |
| mp_identity.test | RUN | 0.179106 | 0.802658 | 0.632945 | 0.001523 | 0.001599 | 0.001343 |
| mp_inherit.test | RUN | 0.173395 | 0.567074 | 0.596846 | 0.001769 | 0.001622 | 0.001785 |
| mp_if.test | RUN | 0.165612 | 0.656071 | 0.587035 | 0.001584 | 0.001681 | 0.001706 |
| mp_if_sf.test | RUN | 0.161885 | 0.474685 | 0.563091 | 0.001628 | 0.001594 | 0.001712 |
| mp_eval_if.test | RUN | 0.169560 | 0.700512 | 0.576174 | 0.001644 | 0.001539 | 0.001678 |
| mp_eval_if_sf.test | RUN | 0.161350 | 0.500384 | 0.537114 | 0.001751 | 0.001423 | 0.001527 |
| mp_valid.test | RUN | 0.170134 | 0.505998 | 0.539161 | 0.001520 | 0.001746 | 0.001718 |
| mp_defer.test | RUN | 0.179360 | 0.826627 | 0.630177 | 0.001518 | 0.001811 | 0.001642 |
| mp_quote.test | RUN | 0.177013 | 0.854988 | 0.690918 | 0.001644 | 0.001696 | 0.001502 |
| mp_invoke_q.test | RUN | 0.195659 | 1.119811 | 0.770580 | 0.001477 | 0.001790 | 0.001726 |
| mp_invoke_q_sf.test | RUN | 0.161583 | 0.483349 | 0.504876 | 0.001445 | 0.001767 | 0.001747 |
| mp_quote_trait.test | RUN | 0.182842 | 0.918578 | 0.644635 | 0.001604 | 0.001316 | 0.001737 |
| mp_cond.test | RUN | 0.173478 | 0.572841 | 0.581213 | 0.001666 | 0.001482 | 0.001333 |
| mp_cond_sf.test | RUN | 0.160451 | 0.506024 | 0.561659 | 0.001591 | 0.001653 | 0.001323 |
| mp_not_fn.test | RUN | 0.159741 | 0.506386 | 0.521376 | 0.001578 | 0.001631 | 0.001392 |
| mp_eval_if_not.test | RUN | 0.167552 | 0.705773 | 0.621601 | 0.001673 | 0.001822 | 0.001666 |
| mp_eval_or.test | RUN | 0.161477 | 0.378006 | 0.557521 | 0.001540 | 0.001652 | 0.001459 |
| mp_compose.test | RUN | 0.185376 | 1.150553 | 0.729741 | 0.001611 | 0.001712 | 0.001468 |
| mp_valid_and_true.test | RUN | 0.168715 | 0.595649 | 0.592819 | 0.001443 | 0.001739 | 0.001468 |
| mp_compose_sf.test | COMPILE | 0.039411 | 0.074881 | 0.114458 | — | — | — |
| integer_sequence.test | RUN | 0.198594 | 1.116510 | 0.832716 | 0.001602 | 0.001464 | 0.001408 |
| tuple_for_each.test | RUN | 0.171443 | 0.428690 | 0.614733 | 0.001343 | 0.001522 | 0.001696 |
| tuple_for_each_cx.test | COMPILE | 0.033443 | 0.064428 | 0.095112 | — | — | — |
| tuple_apply.test | RUN | 0.172740 | 0.430673 | 0.567045 | 0.001724 | 0.001703 | 0.001506 |
| tuple_apply_cx.test | COMPILE | 0.045333 | 0.091602 | 0.150366 | — | — | — |
| construct_from_tuple.test | RUN | 0.170871 | 0.470383 | 0.615039 | 0.001740 | 0.001804 | 0.001683 |
| construct_from_tuple_cx.test | COMPILE | 0.046892 | 0.089063 | 0.143633 | — | — | — |
| tuple_transform.test | RUN | 0.275736 | 0.939787 | 1.176321 | 0.001662 | 0.001425 | 0.001520 |
| tuple_transform_2.test | RUN | 0.245960 | 0.705627 | 1.047503 | 0.001718 | 0.001628 | 0.001576 |
| tuple_transform_cx.test | COMPILE | 0.039537 | 0.086399 | 0.140842 | — | — | — |
| mp_set_contains.test | RUN | 0.175163 | 0.617323 | 0.602485 | 0.001586 | 0.001614 | 0.001709 |
| mp_set_push_back.test | RUN | 0.215455 | 1.841720 | 0.990720 | 0.001747 | 0.001741 | 0.001609 |
| mp_set_push_front.test | RUN | 0.304401 | 2.171195 | 1.100605 | 0.001524 | 0.001764 | 0.001386 |
| mp_is_set.test | RUN | 0.181874 | 0.602323 | 0.620815 | 0.001629 | 0.001806 | 0.001728 |
| mp_set_union.test | RUN | 0.213695 | 1.554777 | 0.922886 | 0.001544 | 0.001728 | 0.001668 |
| mp_set_union_sf.test | RUN | 0.171685 | 0.486707 | 0.565390 | 0.001735 | 0.001724 | 0.001506 |
| mp_set_difference.test | RUN | 0.198459 | 1.225176 | 0.792182 | 0.001612 | 0.001716 | 0.001494 |
| mp_set_difference_sf.test | RUN | 0.166739 | 0.485919 | 0.563145 | 0.001603 | 0.001572 | 0.001488 |
| mp_set_intersection.test | RUN | 0.196226 | 1.206417 | 0.778871 | 0.001754 | 0.001794 | 0.001371 |
| mp_set_intersection_sf.test | RUN | 0.172598 | 0.488639 | 0.575180 | 0.001652 | 0.001762 | 0.001428 |
| mp_all.test | RUN | 0.172506 | 0.607956 | 0.598928 | 0.001788 | 0.001684 | 0.001609 |
| mp_all_2.test | RUN | 0.540033 | 1.285151 | 1.341154 | 0.001736 | 0.001663 | 0.001706 |
| mp_and.test | RUN | 0.172386 | 0.605364 | 0.598078 | 0.001657 | 0.001677 | 0.001680 |
| mp_any.test | RUN | 0.179046 | 0.569006 | 0.621310 | 0.001743 | 0.001852 | 0.001640 |
| mp_any_2.test | RUN | 0.536868 | 1.293763 | 1.280454 | 0.001492 | 0.002064 | 0.001589 |
| mp_or.test | RUN | 0.174378 | 0.604431 | 0.557524 | 0.001655 | 0.001690 | 0.001834 |
| mp_same.test | RUN | 0.356729 | 1.044795 | 0.879312 | 0.001549 | 0.001504 | 0.001592 |
| mp_plus.test | RUN | 0.182239 | 0.722517 | 0.660701 | 0.001521 | 0.001732 | 0.001661 |
| mp_less.test | RUN | 0.174214 | 0.622912 | 0.604026 | 0.001523 | 0.001707 | 0.001605 |
| mp_min.test | RUN | 0.168726 | 0.556068 | 0.559189 | 0.001724 | 0.001793 | 0.001632 |
| mp_max.test | RUN | 0.174644 | 0.615037 | 0.576749 | 0.001583 | 0.001700 | 0.001362 |
| mp_similar.test | RUN | 0.170194 | 0.603009 | 0.566159 | 0.001498 | 0.001481 | 0.001641 |
| mp_map_find.test | RUN | 0.196911 | 1.075825 | 0.787965 | 0.001702 | 0.001708 | 0.001668 |
| mp_map_find_2.test | RUN | 0.189457 | 0.447510 | 0.646979 | 0.001600 | 0.001713 | 0.001689 |
| mp_map_find_3.test | RUN | 0.187414 | 0.431626 | 0.671225 | 0.001467 | 0.001198 | 0.001623 |
| mp_map_find_4.test | RUN | 0.179862 | 0.407949 | 0.624057 | 0.001291 | 0.001267 | 0.001420 |
| mp_map_contains.test | RUN | 0.181398 | 0.606113 | 0.597839 | 0.001789 | 0.001858 | 0.001646 |
| mp_map_insert.test | RUN | 0.230769 | 2.024327 | 1.064942 | 0.001676 | 0.001764 | 0.001566 |
| mp_map_replace.test | RUN | 0.322504 | 2.280332 | 1.195146 | 0.001626 | 0.001763 | 0.001511 |
| mp_map_erase.test | RUN | 0.230533 | 1.707566 | 1.045908 | 0.001547 | 0.001760 | 0.001366 |
| mp_map_update.test | RUN | 0.199464 | 1.112284 | 0.795877 | 0.001495 | 0.001678 | 0.001499 |
| mp_map_update_q.test | RUN | 0.204630 | 1.125340 | 0.777478 | 0.001762 | 0.001514 | 0.001513 |
| mp_map_keys.test | RUN | 0.201014 | 1.012748 | 0.782033 | 0.001596 | 0.001595 | 0.001524 |
| mp_is_map.test | RUN | 0.184105 | 0.611157 | 0.625316 | 0.001598 | 0.001531 | 0.001705 |
| mp_bind.test | RUN | 0.222092 | 1.797522 | 0.946197 | 0.001775 | 0.001488 | 0.001539 |
| mp_bind_q.test | RUN | 0.205783 | 1.112494 | 0.741481 | 0.001660 | 0.001534 | 0.001730 |
| mp_bind_front.test | RUN | 0.195301 | 1.198845 | 0.746049 | 0.001666 | 0.001564 | 0.001701 |
| mp_bind_back.test | RUN | 0.199447 | 1.219676 | 0.748244 | 0.001699 | 0.001581 | 0.001616 |
| mp_lambda.test | RUN | 0.456105 | 3.628247 | 1.815053 | 0.001670 | 0.001282 | 0.001712 |
| mpl.test | RUN | 0.398768 | 1.005542 | 1.504111 | 0.001702 | 0.001733 | 0.001311 |
| mpl_list.test | RUN | 0.218269 | 0.730807 | 0.727489 | 0.001484 | 0.001685 | 0.001627 |
| mpl_tuple.test | RUN | 0.221670 | 0.741093 | 0.731212 | 0.001560 | 0.001561 | 0.001614 |
| version.test | RUN | 0.109392 | 0.269295 | 0.380906 | 0.001728 | 0.001505 | 0.001506 |
| mp11_version.test | RUN | 0.137711 | 0.315032 | 0.411566 | 0.001514 | 0.001664 | 0.001710 |
| list_version.test | RUN | 0.118969 | 0.282807 | 0.355692 | 0.001511 | 0.001747 | 0.001664 |
| algorithm_version.test | RUN | 0.130255 | 0.298008 | 0.420252 | 0.001630 | 0.001650 | 0.001300 |
| integral_version.test | RUN | 0.112474 | 0.275264 | 0.389764 | 0.001691 | 0.001672 | 0.001592 |
| utility_version.test | RUN | 0.117175 | 0.278484 | 0.350827 | 0.001728 | 0.001748 | 0.001633 |
| function_version.test | RUN | 0.121251 | 0.274363 | 0.360718 | 0.001550 | 0.001769 | 0.001668 |
| map_version.test | RUN | 0.127699 | 0.301533 | 0.422386 | 0.001591 | 0.001953 | 0.001353 |
| set_version.test | RUN | 0.121661 | 0.276651 | 0.400099 | 0.001598 | 0.001750 | 0.001626 |
| bind_version.test | RUN | 0.128931 | 0.298390 | 0.381251 | 0.001636 | 0.001754 | 0.001541 |
| integer_sequence_version.test | RUN | 0.115251 | 0.274155 | 0.318574 | 0.001665 | 0.001514 | 0.001293 |
| tuple_version.test | RUN | 0.126991 | 0.290727 | 0.330696 | 0.001275 | 0.001410 | 0.001261 |
| mpl_version.test | RUN | 0.098641 | 0.246731 | 0.342585 | 0.001364 | 0.001316 | 0.001089 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.004×, 1.008× | 1.003× |
| clang | 1.083× | 1.091×, 1.076× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000912s | 0.000946s | 0.000931s | byte equality observed |
| bind_version.test | 10 | 0.000925s | 0.000930s | 0.000961s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000932s | 0.000945s | 0.000986s | byte equality observed |
| function_version.test | 10 | 0.000930s | 0.000943s | 0.000949s | byte equality observed |
| integer_sequence.test | 10 | 0.000931s | 0.000937s | 0.000946s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000919s | 0.000934s | 0.000961s | byte equality observed |
| integral.test | 10 | 0.000950s | 0.000942s | 0.000962s | byte equality observed |
| integral_version.test | 10 | 0.000922s | 0.000940s | 0.000975s | byte equality observed |
| list_version.test | 10 | 0.000925s | 0.000926s | 0.000976s | byte equality observed |
| map_version.test | 10 | 0.000945s | 0.000928s | 0.000969s | byte equality observed |
| mp11_version.test | 10 | 0.000927s | 0.000925s | 0.000980s | byte equality observed |
| mp_all.test | 10 | 0.000937s | 0.000934s | 0.000949s | byte equality observed |
| mp_all_2.test | 10 | 0.000931s | 0.000959s | 0.000942s | byte equality observed |
| mp_all_of.test | 10 | 0.000944s | 0.000964s | 0.000979s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000963s | 0.000977s | 0.000965s | byte equality observed |
| mp_and.test | 10 | 0.000956s | 0.000977s | 0.001028s | byte equality observed |
| mp_any.test | 10 | 0.000965s | 0.000981s | 0.000982s | byte equality observed |
| mp_any_2.test | 10 | 0.000976s | 0.000972s | 0.000979s | byte equality observed |
| mp_any_of.test | 10 | 0.000973s | 0.001001s | 0.000969s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000973s | 0.000968s | 0.000956s | byte equality observed |
| mp_append.test | 10 | 0.000975s | 0.000985s | 0.000977s | byte equality observed |
| mp_append_2.test | 10 | 0.001006s | 0.001007s | 0.000957s | byte equality observed |
| mp_append_3.test | 10 | 0.000466s | 0.000460s | 0.000958s | byte equality observed |
| mp_append_sf.test | 10 | 0.000970s | 0.000958s | 0.000977s | byte equality observed |
| mp_apply_q.test | 10 | 0.000963s | 0.000969s | 0.000972s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000985s | 0.000978s | 0.000959s | byte equality observed |
| mp_assign.test | 10 | 0.000962s | 0.000978s | 0.000999s | byte equality observed |
| mp_assign_2.test | 10 | 0.000461s | 0.000461s | 0.000961s | byte equality observed |
| mp_at.test | 10 | 0.001010s | 0.000997s | 0.000954s | byte equality observed |
| mp_at_2.test | 10 | 0.000461s | 0.000458s | 0.000961s | byte equality observed |
| mp_at_sf.test | 10 | 0.000987s | 0.000961s | 0.000951s | byte equality observed |
| mp_back.test | 10 | 0.000988s | 0.000974s | 0.000974s | byte equality observed |
| mp_back_2.test | 10 | 0.000460s | 0.000462s | 0.000936s | byte equality observed |
| mp_bind.test | 10 | 0.000976s | 0.000986s | 0.000962s | byte equality observed |
| mp_bind_back.test | 10 | 0.000953s | 0.000976s | 0.000998s | byte equality observed |
| mp_bind_front.test | 10 | 0.000962s | 0.000996s | 0.000976s | byte equality observed |
| mp_bind_q.test | 10 | 0.000961s | 0.000983s | 0.001016s | byte equality observed |
| mp_clear.test | 10 | 0.000979s | 0.000976s | 0.000968s | byte equality observed |
| mp_clear_2.test | 10 | 0.000464s | 0.000455s | 0.000934s | byte equality observed |
| mp_compose.test | 10 | 0.000970s | 0.001002s | 0.000985s | byte equality observed |
| mp_cond.test | 10 | 0.000973s | 0.000981s | 0.000968s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000979s | 0.000964s | 0.000953s | byte equality observed |
| mp_contains.test | 10 | 0.000973s | 0.000988s | 0.000952s | byte equality observed |
| mp_copy_if.test | 10 | 0.000990s | 0.000986s | 0.000955s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000969s | 0.001006s | 0.000967s | byte equality observed |
| mp_count.test | 10 | 0.000989s | 0.001010s | 0.000975s | byte equality observed |
| mp_count_if.test | 10 | 0.000962s | 0.000999s | 0.000980s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000973s | 0.000974s | 0.000995s | byte equality observed |
| mp_defer.test | 10 | 0.000955s | 0.000973s | 0.000977s | byte equality observed |
| mp_drop.test | 10 | 0.000974s | 0.000998s | 0.000989s | byte equality observed |
| mp_drop_2.test | 10 | 0.000464s | 0.000464s | 0.000951s | byte equality observed |
| mp_empty.test | 10 | 0.000980s | 0.001005s | 0.000973s | byte equality observed |
| mp_empty_2.test | 10 | 0.000477s | 0.000466s | 0.000967s | byte equality observed |
| mp_erase.test | 10 | 0.001004s | 0.000996s | 0.000950s | byte equality observed |
| mp_erase_2.test | 10 | 0.000473s | 0.000462s | 0.000953s | byte equality observed |
| mp_eval_if.test | 10 | 0.000962s | 0.000967s | 0.000977s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000961s | 0.000979s | 0.000969s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000965s | 0.000986s | 0.001009s | byte equality observed |
| mp_eval_or.test | 10 | 0.000966s | 0.000956s | 0.000957s | byte equality observed |
| mp_fill.test | 10 | 0.000995s | 0.000980s | 0.000969s | byte equality observed |
| mp_fill_2.test | 10 | 0.000465s | 0.000460s | 0.000957s | byte equality observed |
| mp_filter.test | 10 | 0.000992s | 0.000977s | 0.000972s | byte equality observed |
| mp_find.test | 10 | 0.000980s | 0.000990s | 0.001002s | byte equality observed |
| mp_find_if.test | 10 | 0.000980s | 0.000996s | 0.000956s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000986s | 0.000981s | 0.000968s | byte equality observed |
| mp_flatten.test | 10 | 0.000995s | 0.000978s | 0.001005s | byte equality observed |
| mp_fold.test | 10 | 0.001018s | 0.000958s | 0.000971s | byte equality observed |
| mp_fold_q.test | 10 | 0.000955s | 0.000957s | 0.000963s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000967s | 0.000923s | 0.000959s | byte equality observed |
| mp_for_each.test | 10 | 0.000979s | 0.000966s | 0.000961s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000972s | 0.000974s | 0.000944s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000975s | 0.000969s | 0.000981s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000996s | 0.000980s | 0.000949s | byte equality observed |
| mp_front.test | 10 | 0.000986s | 0.000977s | 0.000977s | byte equality observed |
| mp_front_2.test | 10 | 0.000463s | 0.000454s | 0.000959s | byte equality observed |
| mp_identity.test | 10 | 0.000970s | 0.000973s | 0.000958s | byte equality observed |
| mp_if.test | 10 | 0.000966s | 0.000949s | 0.000959s | byte equality observed |
| mp_if_sf.test | 10 | 0.000969s | 0.000995s | 0.000984s | byte equality observed |
| mp_inherit.test | 10 | 0.000959s | 0.000953s | 0.000978s | byte equality observed |
| mp_insert.test | 10 | 0.000989s | 0.000989s | 0.000972s | byte equality observed |
| mp_insert_2.test | 10 | 0.000454s | 0.000467s | 0.000950s | byte equality observed |
| mp_intersperse.test | 10 | 0.000961s | 0.000971s | 0.000973s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000969s | 0.000963s | 0.000949s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000975s | 0.000971s | 0.000974s | byte equality observed |
| mp_iota.test | 10 | 0.000976s | 0.001008s | 0.000978s | byte equality observed |
| mp_iota_2.test | 10 | 0.000988s | 0.000978s | 0.000993s | byte equality observed |
| mp_is_list.test | 10 | 0.000976s | 0.000981s | 0.001008s | byte equality observed |
| mp_is_map.test | 10 | 0.000971s | 0.000990s | 0.000958s | byte equality observed |
| mp_is_set.test | 10 | 0.000948s | 0.000981s | 0.000947s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000968s | 0.001025s | 0.000947s | byte equality observed |
| mp_iterate.test | 10 | 0.000971s | 0.000987s | 0.000958s | byte equality observed |
| mp_join.test | 10 | 0.000982s | 0.001024s | 0.000945s | byte equality observed |
| mp_lambda.test | 10 | 0.001012s | 0.000981s | 0.000937s | byte equality observed |
| mp_less.test | 10 | 0.000976s | 0.000997s | 0.000947s | byte equality observed |
| mp_list_c.test | 10 | 0.000975s | 0.001020s | 0.000969s | byte equality observed |
| mp_list_v.test | 10 | 0.000470s | 0.000470s | 0.000954s | byte equality observed |
| mp_map_contains.test | 10 | 0.000981s | 0.000996s | 0.000952s | byte equality observed |
| mp_map_erase.test | 10 | 0.000965s | 0.000983s | 0.000979s | byte equality observed |
| mp_map_find.test | 10 | 0.000949s | 0.000991s | 0.000961s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000988s | 0.000983s | 0.000949s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000991s | 0.000965s | 0.001008s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000972s | 0.000988s | 0.001006s | byte equality observed |
| mp_map_insert.test | 10 | 0.000974s | 0.000995s | 0.000971s | byte equality observed |
| mp_map_keys.test | 10 | 0.000990s | 0.001005s | 0.001003s | byte equality observed |
| mp_map_replace.test | 10 | 0.000965s | 0.001000s | 0.000972s | byte equality observed |
| mp_map_update.test | 10 | 0.000991s | 0.000979s | 0.000962s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000981s | 0.000977s | 0.000975s | byte equality observed |
| mp_max.test | 10 | 0.000961s | 0.001008s | 0.000973s | byte equality observed |
| mp_max_element.test | 10 | 0.001007s | 0.000996s | 0.000973s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000460s | 0.000466s | 0.000960s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000985s | 0.000993s | 0.000944s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000469s | 0.000464s | 0.000974s | byte equality observed |
| mp_min.test | 10 | 0.000979s | 0.000963s | 0.000967s | byte equality observed |
| mp_min_element.test | 10 | 0.000980s | 0.001027s | 0.000956s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000468s | 0.000466s | 0.000980s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000992s | 0.001012s | 0.000989s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000463s | 0.000467s | 0.000951s | byte equality observed |
| mp_none_of.test | 10 | 0.000968s | 0.000985s | 0.000958s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000983s | 0.000999s | 0.000972s | byte equality observed |
| mp_not_fn.test | 10 | 0.000968s | 0.000984s | 0.000955s | byte equality observed |
| mp_nth_element.test | 10 | 0.001003s | 0.000990s | 0.000985s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000967s | 0.000969s | 0.000983s | byte equality observed |
| mp_or.test | 10 | 0.000974s | 0.000971s | 0.000975s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000974s | 0.000959s | 0.000962s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000981s | 0.000991s | 0.000985s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000980s | 0.000992s | 0.000950s | byte equality observed |
| mp_partition.test | 10 | 0.000956s | 0.001009s | 0.001006s | byte equality observed |
| mp_partition_q.test | 10 | 0.000972s | 0.000992s | 0.000964s | byte equality observed |
| mp_plus.test | 10 | 0.000958s | 0.000961s | 0.000967s | byte equality observed |
| mp_pop_back.test | 10 | 0.000997s | 0.001001s | 0.000975s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000463s | 0.000469s | 0.000944s | byte equality observed |
| mp_pop_front.test | 10 | 0.000991s | 0.001019s | 0.000960s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000464s | 0.000463s | 0.000946s | byte equality observed |
| mp_power_set.test | 10 | 0.000976s | 0.001006s | 0.000964s | byte equality observed |
| mp_product.test | 10 | 0.000989s | 0.001006s | 0.000973s | byte equality observed |
| mp_push_back.test | 10 | 0.000986s | 0.001014s | 0.000972s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000457s | 0.000466s | 0.000952s | byte equality observed |
| mp_push_front.test | 10 | 0.000982s | 0.001001s | 0.000968s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000461s | 0.000464s | 0.000973s | byte equality observed |
| mp_quote.test | 10 | 0.000998s | 0.001013s | 0.000978s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000974s | 0.000972s | 0.000995s | byte equality observed |
| mp_remove.test | 10 | 0.000966s | 0.000990s | 0.000971s | byte equality observed |
| mp_remove_if.test | 10 | 0.000984s | 0.000989s | 0.001024s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000974s | 0.000974s | 0.000970s | byte equality observed |
| mp_rename.test | 10 | 0.001011s | 0.000978s | 0.000966s | byte equality observed |
| mp_rename_2.test | 10 | 0.000471s | 0.000466s | 0.000952s | byte equality observed |
| mp_rename_v.test | 10 | 0.000466s | 0.000465s | 0.000979s | byte equality observed |
| mp_repeat.test | 10 | 0.001003s | 0.001012s | 0.000966s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000456s | 0.000461s | 0.000976s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000967s | 0.000971s | 0.000987s | byte equality observed |
| mp_replace.test | 10 | 0.000996s | 0.000988s | 0.000949s | byte equality observed |
| mp_replace_at.test | 10 | 0.000992s | 0.000977s | 0.000961s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000972s | 0.001032s | 0.000954s | byte equality observed |
| mp_replace_front.test | 10 | 0.000978s | 0.000997s | 0.000965s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000464s | 0.000456s | 0.000955s | byte equality observed |
| mp_replace_if.test | 10 | 0.000969s | 0.000979s | 0.000972s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000960s | 0.000958s | 0.000962s | byte equality observed |
| mp_replace_second.test | 10 | 0.000992s | 0.001012s | 0.000951s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000455s | 0.000465s | 0.000987s | byte equality observed |
| mp_replace_third.test | 10 | 0.000985s | 0.000998s | 0.000985s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000463s | 0.000468s | 0.000941s | byte equality observed |
| mp_reverse.test | 10 | 0.000986s | 0.000985s | 0.000972s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000989s | 0.000991s | 0.000955s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000993s | 0.000982s | 0.000957s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000956s | 0.001004s | 0.000972s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000985s | 0.001017s | 0.000972s | byte equality observed |
| mp_same.test | 10 | 0.000956s | 0.000975s | 0.000964s | byte equality observed |
| mp_second.test | 10 | 0.000990s | 0.000994s | 0.000960s | byte equality observed |
| mp_second_2.test | 10 | 0.000464s | 0.000466s | 0.000948s | byte equality observed |
| mp_set_contains.test | 10 | 0.000976s | 0.000992s | 0.000974s | byte equality observed |
| mp_set_difference.test | 10 | 0.000978s | 0.000983s | 0.000999s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000953s | 0.000957s | 0.000959s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000964s | 0.000982s | 0.000966s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000952s | 0.001015s | 0.000953s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000954s | 0.000992s | 0.000993s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000988s | 0.001000s | 0.000975s | byte equality observed |
| mp_set_union.test | 10 | 0.000969s | 0.000986s | 0.000973s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000981s | 0.000981s | 0.000965s | byte equality observed |
| mp_similar.test | 10 | 0.000987s | 0.000966s | 0.000989s | byte equality observed |
| mp_size.test | 10 | 0.000971s | 0.000973s | 0.000948s | byte equality observed |
| mp_size_2.test | 10 | 0.000464s | 0.000467s | 0.000965s | byte equality observed |
| mp_slice.test | 10 | 0.001002s | 0.001007s | 0.000961s | byte equality observed |
| mp_slice_2.test | 10 | 0.000466s | 0.000455s | 0.000950s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001001s | 0.000969s | 0.000988s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000991s | 0.001011s | 0.000965s | byte equality observed |
| mp_sort.test | 10 | 0.001002s | 0.000985s | 0.000965s | byte equality observed |
| mp_sort_q.test | 10 | 0.000988s | 0.000990s | 0.000969s | byte equality observed |
| mp_split.test | 10 | 0.000984s | 0.000969s | 0.000979s | byte equality observed |
| mp_starts_with.test | 10 | 0.000998s | 0.000981s | 0.000985s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000972s | 0.000955s | 0.001005s | byte equality observed |
| mp_take.test | 10 | 0.000985s | 0.001017s | 0.000988s | byte equality observed |
| mp_take_2.test | 10 | 0.000460s | 0.000469s | 0.000956s | byte equality observed |
| mp_third.test | 10 | 0.000985s | 0.000986s | 0.000979s | byte equality observed |
| mp_third_2.test | 10 | 0.000463s | 0.000461s | 0.000952s | byte equality observed |
| mp_transform.test | 10 | 0.000994s | 0.000975s | 0.000961s | byte equality observed |
| mp_transform_2.test | 10 | 0.000954s | 0.000944s | 0.000974s | byte equality observed |
| mp_transform_front.test | 10 | 0.000995s | 0.000997s | 0.000965s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000459s | 0.000458s | 0.000954s | byte equality observed |
| mp_transform_if.test | 10 | 0.000951s | 0.000998s | 0.000981s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000961s | 0.000989s | 0.001013s | byte equality observed |
| mp_transform_q.test | 10 | 0.000975s | 0.000995s | 0.000951s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000959s | 0.000976s | 0.000968s | byte equality observed |
| mp_transform_second.test | 10 | 0.000988s | 0.000984s | 0.000966s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000461s | 0.000458s | 0.000946s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000980s | 0.001005s | 0.000962s | byte equality observed |
| mp_transform_third.test | 10 | 0.000982s | 0.000998s | 0.000964s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000468s | 0.000466s | 0.000937s | byte equality observed |
| mp_unique.test | 10 | 0.000974s | 0.001008s | 0.000954s | byte equality observed |
| mp_unique_if.test | 10 | 0.000992s | 0.001000s | 0.000978s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000956s | 0.000980s | 0.000951s | byte equality observed |
| mp_valid.test | 10 | 0.000962s | 0.000956s | 0.000975s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000975s | 0.000992s | 0.000977s | byte equality observed |
| mp_value.test | 10 | 0.000457s | 0.000463s | 0.000941s | byte equality observed |
| mp_with_index.test | 10 | 0.001331s | 0.001293s | 0.001237s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000450s | 0.000469s | 0.000940s | byte equality observed |
| mpl.test | 10 | 0.000963s | 0.000990s | 0.000961s | byte equality observed |
| mpl_list.test | 10 | 0.000976s | 0.000981s | 0.000965s | byte equality observed |
| mpl_tuple.test | 10 | 0.000967s | 0.000977s | 0.000953s | byte equality observed |
| mpl_version.test | 10 | 0.000970s | 0.000967s | 0.000963s | byte equality observed |
| set_version.test | 10 | 0.000966s | 0.000982s | 0.000965s | byte equality observed |
| tuple_apply.test | 10 | 0.000961s | 0.000995s | 0.000992s | byte equality observed |
| tuple_for_each.test | 10 | 0.000984s | 0.000994s | 0.001004s | byte equality observed |
| tuple_transform.test | 10 | 0.000990s | 0.000959s | 0.000979s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000971s | 0.000965s | 0.000947s | byte equality observed |
| tuple_version.test | 10 | 0.000971s | 0.000976s | 0.000976s | byte equality observed |
| utility_version.test | 10 | 0.000955s | 0.000960s | 0.001013s | byte equality observed |
| version.test | 10 | 0.000957s | 0.000958s | 0.000989s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
