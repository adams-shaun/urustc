# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.042444 | 0.084863 | 0.126747 | — | — | — |
| complex_h.test | COMPILE | 0.171545 | 0.365414 | 0.475627 | — | — | — |
| mp_size.test | RUN | 0.208071 | 1.193331 | 0.673888 | 0.001614 | 0.001674 | 0.001457 |
| mp_size_2.test | RUN | 0.017801 | 0.041315 | 0.053711 | 0.000721 | 0.000741 | 0.001641 |
| mp_empty.test | RUN | 0.194022 | 0.754081 | 0.626697 | 0.001505 | 0.001685 | 0.001682 |
| mp_empty_2.test | RUN | 0.017236 | 0.043500 | 0.058664 | 0.000534 | 0.000743 | 0.001582 |
| mp_assign.test | RUN | 0.228791 | 1.567690 | 0.823771 | 0.001436 | 0.001762 | 0.001460 |
| mp_assign_2.test | RUN | 0.018068 | 0.041865 | 0.059111 | 0.000696 | 0.000767 | 0.001407 |
| mp_clear.test | RUN | 0.189375 | 0.673970 | 0.629008 | 0.001595 | 0.001574 | 0.001495 |
| mp_clear_2.test | RUN | 0.017962 | 0.043700 | 0.059218 | 0.000652 | 0.000560 | 0.001598 |
| mp_front.test | RUN | 0.203442 | 1.078093 | 0.715797 | 0.001707 | 0.001554 | 0.001692 |
| mp_front_2.test | RUN | 0.017283 | 0.041263 | 0.058330 | 0.000627 | 0.000688 | 0.001486 |
| mp_pop_front.test | RUN | 0.202075 | 1.129203 | 0.715617 | 0.001244 | 0.001496 | 0.001741 |
| mp_pop_front_2.test | RUN | 0.014501 | 0.042015 | 0.059665 | 0.000676 | 0.000787 | 0.001556 |
| mp_second.test | RUN | 0.194825 | 0.696436 | 0.679067 | 0.001471 | 0.001606 | 0.001683 |
| mp_second_2.test | RUN | 0.018047 | 0.043406 | 0.057165 | 0.000635 | 0.000723 | 0.001585 |
| mp_third.test | RUN | 0.194997 | 0.654296 | 0.606886 | 0.001608 | 0.001552 | 0.001629 |
| mp_third_2.test | RUN | 0.017914 | 0.042501 | 0.058870 | 0.000671 | 0.000691 | 0.001467 |
| mp_push_front.test | RUN | 0.254098 | 2.403202 | 1.167741 | 0.001564 | 0.001715 | 0.001598 |
| mp_push_front_2.test | RUN | 0.017999 | 0.041770 | 0.056932 | 0.000637 | 0.000696 | 0.001428 |
| mp_push_back.test | RUN | 0.262614 | 2.398497 | 1.132619 | 0.001708 | 0.001685 | 0.001769 |
| mp_push_back_2.test | RUN | 0.017301 | 0.043367 | 0.059313 | 0.000740 | 0.000698 | 0.001711 |
| mp_rename.test | RUN | 0.238743 | 2.218573 | 1.006922 | 0.001652 | 0.001534 | 0.001475 |
| mp_rename_2.test | RUN | 0.017395 | 0.043617 | 0.060506 | 0.000492 | 0.000809 | 0.001622 |
| mp_append.test | RUN | 0.253632 | 2.498744 | 1.100689 | 0.001648 | 0.001710 | 0.001571 |
| mp_append_2.test | RUN | 0.618638 | 5.604846 | 1.448912 | 0.001588 | 0.001510 | 0.001458 |
| mp_append_3.test | RUN | 0.018058 | 0.042982 | 0.058061 | 0.000727 | 0.000733 | 0.001665 |
| mp_append_sf.test | RUN | 0.189519 | 0.595862 | 0.591274 | 0.001582 | 0.001591 | 0.001545 |
| mp_replace_front.test | RUN | 0.231667 | 1.788279 | 0.881198 | 0.002338 | 0.001840 | 0.001566 |
| mp_replace_front_2.test | RUN | 0.018109 | 0.042900 | 0.059099 | 0.000643 | 0.000678 | 0.001579 |
| mp_replace_second.test | RUN | 0.229094 | 1.117995 | 0.820977 | 0.001614 | 0.001582 | 0.001658 |
| mp_replace_second_2.test | RUN | 0.015043 | 0.041819 | 0.058649 | 0.000646 | 0.000778 | 0.001240 |
| mp_replace_third.test | RUN | 0.217692 | 0.934450 | 0.750199 | 0.001698 | 0.001667 | 0.001478 |
| mp_replace_third_2.test | RUN | 0.017794 | 0.041166 | 0.054740 | 0.000577 | 0.000699 | 0.001576 |
| mp_apply_q.test | RUN | 0.244403 | 2.178010 | 0.979576 | 0.001622 | 0.001551 | 0.001617 |
| mp_apply_q_sf.test | RUN | 0.193167 | 0.631862 | 0.592251 | 0.001603 | 0.001592 | 0.001634 |
| mp_is_list.test | RUN | 0.197793 | 0.743122 | 0.609909 | 0.001524 | 0.001749 | 0.001541 |
| mp_list_c.test | RUN | 0.204684 | 0.892730 | 0.696319 | 0.001592 | 0.001655 | 0.001746 |
| mp_transform_front.test | RUN | 0.232677 | 1.785677 | 0.844466 | 0.001532 | 0.001486 | 0.001582 |
| mp_transform_front_2.test | RUN | 0.018432 | 0.040953 | 0.060470 | 0.000672 | 0.000580 | 0.001590 |
| mp_transform_second.test | RUN | 0.214994 | 1.528590 | 0.787314 | 0.001500 | 0.001614 | 0.001485 |
| mp_transform_second_2.test | RUN | 0.018210 | 0.041444 | 0.057997 | 0.000743 | 0.000765 | 0.001364 |
| mp_transform_third.test | RUN | 0.205876 | 1.165703 | 0.691348 | 0.001552 | 0.001754 | 0.001693 |
| mp_transform_third_2.test | RUN | 0.017806 | 0.041958 | 0.058183 | 0.000661 | 0.000611 | 0.001538 |
| mp_list_v.test | RUN | 0.017839 | 0.042238 | 0.058831 | 0.000654 | 0.000588 | 0.001650 |
| mp_rename_v.test | RUN | 0.018169 | 0.041664 | 0.057386 | 0.000550 | 0.000738 | 0.001512 |
| mp_is_value_list.test | RUN | 0.191777 | 0.449731 | 0.582315 | 0.001760 | 0.001595 | 0.001690 |
| mp_transform.test | RUN | 0.504077 | 3.750723 | 1.855375 | 0.001672 | 0.001553 | 0.001709 |
| mp_transform_2.test | RUN | 0.179366 | 0.406229 | 0.526939 | 0.001548 | 0.001696 | 0.001583 |
| mp_transform_q.test | RUN | 0.491986 | 3.562181 | 1.794224 | 0.001556 | 0.001647 | 0.001684 |
| mp_transform_q_2.test | RUN | 0.469880 | 1.123218 | 2.307833 | 0.001705 | 0.001668 | 0.001505 |
| mp_transform_sf.test | RUN | 0.200856 | 0.637131 | 0.640406 | 0.001726 | 0.001574 | 0.001698 |
| mp_transform_if.test | RUN | 0.247612 | 1.780850 | 0.958908 | 0.001824 | 0.001792 | 0.001687 |
| mp_transform_if_q.test | RUN | 0.247808 | 1.791560 | 0.974978 | 0.001616 | 0.001483 | 0.001452 |
| mp_filter.test | RUN | 0.222189 | 1.032329 | 0.712070 | 0.001606 | 0.001645 | 0.001491 |
| mp_fill.test | RUN | 0.210735 | 0.792529 | 0.695712 | 0.001643 | 0.001542 | 0.001648 |
| mp_fill_2.test | RUN | 0.032018 | 0.067166 | 0.094561 | 0.000792 | 0.000631 | 0.001568 |
| mp_count.test | RUN | 0.440422 | 1.905245 | 1.085676 | 0.001728 | 0.001710 | 0.001613 |
| mp_count_if.test | RUN | 0.453154 | 1.951829 | 1.201114 | 0.001677 | 0.001592 | 0.001447 |
| mp_count_if_q.test | RUN | 0.215502 | 1.268091 | 0.680769 | 0.001550 | 0.001795 | 0.001581 |
| mp_contains.test | RUN | 0.201853 | 0.756425 | 0.630842 | 0.001481 | 0.001783 | 0.001464 |
| mp_starts_with.test | RUN | 0.203907 | 0.754561 | 0.666872 | 0.001711 | 0.001673 | 0.001526 |
| mp_starts_with_sf.test | RUN | 0.200608 | 0.626820 | 0.636361 | 0.001508 | 0.001619 | 0.001642 |
| mp_repeat.test | RUN | 0.275306 | 3.185308 | 1.211652 | 0.001691 | 0.001663 | 0.001638 |
| mp_repeat_2.test | RUN | 0.032124 | 0.067637 | 0.097019 | 0.000638 | 0.000825 | 0.001596 |
| mp_repeat_3.test | RUN | 0.252268 | 0.406259 | 0.627501 | 0.001532 | 0.001758 | 0.001669 |
| mp_product.test | RUN | 0.239685 | 1.899485 | 0.910707 | 0.001446 | 0.001637 | 0.001656 |
| mp_drop.test | RUN | 0.256684 | 2.406008 | 1.039063 | 0.001499 | 0.001503 | 0.001686 |
| mp_drop_2.test | RUN | 0.030479 | 0.068299 | 0.100503 | 0.000650 | 0.000786 | 0.001457 |
| mp_iota.test | RUN | 0.247880 | 2.017922 | 0.893029 | 0.001591 | 0.001678 | 0.001665 |
| mp_iota_2.test | RUN | 0.265959 | 2.417525 | 1.055168 | 0.001684 | 0.001810 | 0.001612 |
| mp_at.test | RUN | 0.217821 | 1.057327 | 0.725149 | 0.001576 | 0.001734 | 0.001642 |
| mp_at_2.test | RUN | 0.032325 | 0.066932 | 0.097960 | 0.000766 | 0.000770 | 0.001436 |
| mp_at_sf.test | RUN | 0.201831 | 0.647774 | 0.613622 | 0.001668 | 0.001873 | 0.001575 |
| mp_take.test | RUN | 0.336508 | 3.165686 | 1.231940 | 0.001678 | 0.001845 | 0.001761 |
| mp_take_2.test | RUN | 0.032356 | 0.067017 | 0.097765 | 0.000792 | 0.000664 | 0.001453 |
| mp_slice.test | RUN | 0.434551 | 3.200953 | 1.604188 | 0.001957 | 0.001776 | 0.001754 |
| mp_slice_2.test | RUN | 0.031929 | 0.067338 | 0.097734 | 0.000804 | 0.000778 | 0.001587 |
| mp_replace.test | RUN | 0.247842 | 1.617049 | 1.009506 | 0.001621 | 0.001652 | 0.001765 |
| mp_replace_if.test | RUN | 0.241215 | 1.412151 | 0.938598 | 0.001780 | 0.001606 | 0.001466 |
| mp_replace_if_q.test | RUN | 0.240309 | 1.411535 | 0.944893 | 0.001665 | 0.001751 | 0.001743 |
| mp_copy_if.test | RUN | 0.250071 | 1.996424 | 0.888504 | 0.001858 | 0.001811 | 0.001655 |
| mp_copy_if_q.test | RUN | 0.245964 | 1.997880 | 0.894163 | 0.001369 | 0.001664 | 0.001540 |
| mp_remove.test | RUN | 0.237751 | 1.342646 | 0.921341 | 0.001784 | 0.001740 | 0.001710 |
| mp_remove_if.test | RUN | 0.249751 | 2.113861 | 0.947815 | 0.001504 | 0.001832 | 0.001678 |
| mp_remove_if_q.test | RUN | 0.254356 | 2.114499 | 0.956028 | 0.001947 | 0.001619 | 0.001676 |
| mp_partition.test | RUN | 0.247183 | 1.983418 | 1.013348 | 0.001667 | 0.001747 | 0.001542 |
| mp_partition_q.test | RUN | 0.249567 | 1.953091 | 1.027708 | 0.001738 | 0.001760 | 0.001696 |
| mp_sort.test | RUN | 0.240431 | 1.422396 | 0.888350 | 0.001464 | 0.001767 | 0.001646 |
| mp_sort_q.test | RUN | 0.235633 | 1.415965 | 0.884979 | 0.001774 | 0.001836 | 0.001574 |
| mp_find.test | RUN | 0.229436 | 1.531788 | 0.764830 | 0.001618 | 0.001575 | 0.001423 |
| mp_find_if.test | RUN | 0.221794 | 1.397234 | 0.735706 | 0.001652 | 0.001811 | 0.001682 |
| mp_find_if_q.test | RUN | 0.240498 | 1.567099 | 0.897214 | 0.001542 | 0.001827 | 0.001758 |
| mp_reverse.test | RUN | 0.499023 | 4.205600 | 1.761512 | 0.001506 | 0.001642 | 0.001709 |
| mp_fold.test | RUN | 0.872039 | 3.215444 | 4.510151 | 0.001811 | 0.001784 | 0.001620 |
| mp_fold_q.test | RUN | 0.232613 | 1.423132 | 0.844193 | 0.001701 | 0.001869 | 0.001666 |
| mp_fold_q_sf.test | RUN | 0.207570 | 0.636845 | 0.651019 | 0.001546 | 0.001560 | 0.001675 |
| mp_reverse_fold.test | RUN | 0.442320 | 3.134585 | 1.233899 | 0.001836 | 0.001659 | 0.001613 |
| mp_reverse_fold_q.test | RUN | 0.236825 | 1.689038 | 0.894515 | 0.001544 | 0.001740 | 0.001592 |
| mp_unique.test | RUN | 0.240753 | 1.538614 | 0.881997 | 0.001485 | 0.001595 | 0.001688 |
| mp_unique_if.test | RUN | 0.470527 | 3.226841 | 1.390502 | 0.001611 | 0.001665 | 0.001675 |
| mp_unique_if_q.test | RUN | 0.406396 | 3.160509 | 1.148462 | 0.001550 | 0.001719 | 0.001722 |
| mp_all_of.test | RUN | 0.599706 | 1.736565 | 1.499327 | 0.001752 | 0.001756 | 0.001516 |
| mp_all_of_q.test | RUN | 0.197715 | 0.759556 | 0.629453 | 0.001711 | 0.001751 | 0.001696 |
| mp_any_of.test | RUN | 0.594697 | 1.816407 | 1.487955 | 0.001834 | 0.001720 | 0.001593 |
| mp_any_of_q.test | RUN | 0.205495 | 0.752315 | 0.630044 | 0.001786 | 0.001534 | 0.001716 |
| mp_none_of.test | RUN | 0.592393 | 1.803400 | 1.514773 | 0.001521 | 0.001740 | 0.001732 |
| mp_none_of_q.test | RUN | 0.209622 | 0.752634 | 0.653668 | 0.001745 | 0.001748 | 0.001693 |
| mp_replace_at.test | RUN | 0.247493 | 1.518251 | 1.014990 | 0.001784 | 0.001590 | 0.001680 |
| mp_replace_at_c.test | RUN | 0.251051 | 1.553592 | 1.022549 | 0.001619 | 0.001615 | 0.001581 |
| mp_for_each.test | RUN | 0.252175 | 1.043977 | 1.011335 | 0.001712 | 0.001458 | 0.001622 |
| mp_insert.test | RUN | 0.414836 | 3.177536 | 1.413920 | 0.001722 | 0.001751 | 0.001682 |
| mp_insert_2.test | RUN | 0.032238 | 0.061458 | 0.096363 | 0.000576 | 0.000715 | 0.001343 |
| mp_erase.test | RUN | 0.460880 | 3.398416 | 1.716340 | 0.001683 | 0.001730 | 0.001642 |
| mp_erase_2.test | RUN | 0.032434 | 0.064695 | 0.098042 | 0.000767 | 0.000743 | 0.001567 |
| mp_with_index.test | RUN | 0.590308 | 6.817753 | 3.709342 | 0.002289 | 0.002052 | 0.001838 |
| mp_with_index_cx.test | RUN | 0.003601 | 0.020671 | 0.027846 | 0.000758 | 0.000770 | 0.001608 |
| mp_from_sequence.test | RUN | 0.247119 | 1.767649 | 0.933367 | 0.001774 | 0.001690 | 0.001569 |
| mp_from_sequence_2.test | RUN | 0.259770 | 2.083605 | 1.045094 | 0.001644 | 0.001507 | 0.001674 |
| mp_from_sequence_3.test | RUN | 0.216215 | 0.913615 | 0.724185 | 0.001704 | 0.001658 | 0.001570 |
| mp_min_element.test | RUN | 0.210912 | 0.835017 | 0.681332 | 0.001648 | 0.001710 | 0.001565 |
| mp_min_element_2.test | RUN | 0.031923 | 0.066441 | 0.099075 | 0.000636 | 0.000765 | 0.001279 |
| mp_min_element_q.test | RUN | 0.210454 | 0.824017 | 0.685260 | 0.001490 | 0.001606 | 0.001679 |
| mp_min_element_q_2.test | RUN | 0.032676 | 0.062500 | 0.096447 | 0.000671 | 0.000736 | 0.001674 |
| mp_max_element.test | RUN | 0.211746 | 0.817056 | 0.687710 | 0.001614 | 0.001855 | 0.001561 |
| mp_max_element_2.test | RUN | 0.032890 | 0.064298 | 0.095246 | 0.000623 | 0.000743 | 0.001566 |
| mp_max_element_q.test | RUN | 0.215225 | 0.822689 | 0.681275 | 0.001742 | 0.001685 | 0.001689 |
| mp_max_element_q_2.test | RUN | 0.032535 | 0.067266 | 0.095046 | 0.000640 | 0.000789 | 0.001636 |
| mp_nth_element.test | RUN | 0.237878 | 1.169548 | 0.830077 | 0.001649 | 0.001750 | 0.001496 |
| mp_nth_element_q.test | RUN | 0.231918 | 1.160741 | 0.827308 | 0.001524 | 0.001203 | 0.001660 |
| mp_back.test | RUN | 0.225519 | 0.957856 | 0.787064 | 0.001584 | 0.001538 | 0.001503 |
| mp_back_2.test | RUN | 0.032712 | 0.066063 | 0.100081 | 0.000551 | 0.000729 | 0.001780 |
| mp_pop_back.test | RUN | 0.709148 | 6.234507 | 1.684984 | 0.001676 | 0.001793 | 0.001706 |
| mp_pop_back_2.test | RUN | 0.031833 | 0.065907 | 0.096360 | 0.000789 | 0.000654 | 0.001612 |
| mp_flatten.test | RUN | 0.270924 | 2.115548 | 1.134938 | 0.001686 | 0.001710 | 0.001517 |
| mp_rotate_left.test | RUN | 0.266003 | 2.470711 | 1.098254 | 0.001602 | 0.001594 | 0.001712 |
| mp_rotate_right.test | RUN | 0.266769 | 2.475481 | 1.110877 | 0.001681 | 0.001532 | 0.001565 |
| mp_power_set.test | RUN | 0.262308 | 2.336992 | 1.130715 | 0.001979 | 0.001770 | 0.001459 |
| mp_partial_sum.test | RUN | 0.390176 | 3.147218 | 1.288791 | 0.001602 | 0.001848 | 0.001544 |
| mp_iterate.test | RUN | 0.233767 | 0.926861 | 0.877909 | 0.001594 | 0.001655 | 0.001517 |
| mp_pairwise_fold.test | RUN | 0.266001 | 2.185824 | 1.143161 | 0.001522 | 0.001786 | 0.001692 |
| mp_pairwise_fold_q.test | RUN | 0.212098 | 0.618813 | 0.633052 | 0.001707 | 0.001676 | 0.001764 |
| mp_sliding_fold.test | RUN | 0.581815 | 4.202596 | 2.129890 | 0.001818 | 0.001819 | 0.001597 |
| mp_sliding_fold_q.test | RUN | 0.577406 | 4.191747 | 2.118926 | 0.001600 | 0.001738 | 0.001496 |
| mp_intersperse.test | RUN | 0.245910 | 1.538370 | 0.986727 | 0.001666 | 0.001726 | 0.001736 |
| mp_split.test | RUN | 0.392347 | 2.991570 | 1.382916 | 0.001871 | 0.001731 | 0.001657 |
| mp_join.test | RUN | 0.279184 | 2.517930 | 1.228950 | 0.001684 | 0.001762 | 0.001644 |
| integral.test | RUN | 0.205818 | 1.103898 | 0.714077 | 0.001622 | 0.001843 | 0.001645 |
| mp_value.test | RUN | 0.014143 | 0.036588 | 0.048371 | 0.000691 | 0.000759 | 0.001578 |
| mp_identity.test | RUN | 0.205342 | 1.012816 | 0.688021 | 0.001566 | 0.001674 | 0.001629 |
| mp_inherit.test | RUN | 0.195975 | 0.728416 | 0.631064 | 0.001491 | 0.001781 | 0.001650 |
| mp_if.test | RUN | 0.198510 | 0.822758 | 0.661604 | 0.001784 | 0.001596 | 0.001582 |
| mp_if_sf.test | RUN | 0.188039 | 0.599742 | 0.585949 | 0.001620 | 0.001503 | 0.001657 |
| mp_eval_if.test | RUN | 0.201036 | 0.892975 | 0.664404 | 0.001717 | 0.001726 | 0.001552 |
| mp_eval_if_sf.test | RUN | 0.190636 | 0.620331 | 0.599516 | 0.001685 | 0.001713 | 0.001630 |
| mp_valid.test | RUN | 0.192375 | 0.623163 | 0.612535 | 0.001790 | 0.001796 | 0.001682 |
| mp_defer.test | RUN | 0.209270 | 1.070558 | 0.729753 | 0.001256 | 0.001778 | 0.001702 |
| mp_quote.test | RUN | 0.213334 | 1.085021 | 0.760321 | 0.001652 | 0.001712 | 0.001657 |
| mp_invoke_q.test | RUN | 0.228217 | 1.414803 | 0.839155 | 0.001694 | 0.001732 | 0.001653 |
| mp_invoke_q_sf.test | RUN | 0.189075 | 0.627407 | 0.586547 | 0.001672 | 0.001604 | 0.001569 |
| mp_quote_trait.test | RUN | 0.208949 | 1.180232 | 0.734780 | 0.001562 | 0.001652 | 0.001705 |
| mp_cond.test | RUN | 0.202570 | 0.704477 | 0.630941 | 0.001729 | 0.001668 | 0.001686 |
| mp_cond_sf.test | RUN | 0.191089 | 0.619351 | 0.601822 | 0.001760 | 0.001659 | 0.001509 |
| mp_not_fn.test | RUN | 0.189358 | 0.614386 | 0.570781 | 0.001780 | 0.001739 | 0.001586 |
| mp_eval_if_not.test | RUN | 0.201026 | 0.880056 | 0.658273 | 0.001657 | 0.001666 | 0.001520 |
| mp_eval_or.test | RUN | 0.189416 | 0.456705 | 0.617122 | 0.001604 | 0.001740 | 0.001648 |
| mp_compose.test | RUN | 0.214505 | 1.466092 | 0.804508 | 0.001652 | 0.001741 | 0.001705 |
| mp_valid_and_true.test | RUN | 0.192923 | 0.738562 | 0.605068 | 0.001530 | 0.001754 | 0.001600 |
| mp_compose_sf.test | COMPILE | 0.046247 | 0.082665 | 0.137395 | — | — | — |
| integer_sequence.test | RUN | 0.235082 | 1.450404 | 0.906232 | 0.001559 | 0.001803 | 0.001561 |
| tuple_for_each.test | RUN | 0.193888 | 0.535985 | 0.629545 | 0.001558 | 0.001455 | 0.001634 |
| tuple_for_each_cx.test | COMPILE | 0.038125 | 0.072980 | 0.111047 | — | — | — |
| tuple_apply.test | RUN | 0.203352 | 0.527474 | 0.654601 | 0.001431 | 0.001727 | 0.001538 |
| tuple_apply_cx.test | COMPILE | 0.053766 | 0.103985 | 0.149366 | — | — | — |
| construct_from_tuple.test | RUN | 0.202260 | 0.556957 | 0.622210 | 0.001764 | 0.001761 | 0.001644 |
| construct_from_tuple_cx.test | COMPILE | 0.055365 | 0.107495 | 0.145293 | — | — | — |
| tuple_transform.test | RUN | 0.309131 | 1.130461 | 1.249229 | 0.001742 | 0.001621 | 0.001663 |
| tuple_transform_2.test | RUN | 0.278344 | 0.825115 | 1.130352 | 0.001666 | 0.001763 | 0.001639 |
| tuple_transform_cx.test | COMPILE | 0.047892 | 0.103291 | 0.150527 | — | — | — |
| mp_set_contains.test | RUN | 0.204741 | 0.752785 | 0.647205 | 0.001555 | 0.001713 | 0.001552 |
| mp_set_push_back.test | RUN | 0.262862 | 2.339926 | 1.111170 | 0.001740 | 0.001744 | 0.001654 |
| mp_set_push_front.test | RUN | 0.368688 | 2.821260 | 1.289001 | 0.001793 | 0.001753 | 0.001688 |
| mp_is_set.test | RUN | 0.208642 | 0.760462 | 0.662355 | 0.001553 | 0.001728 | 0.001616 |
| mp_set_union.test | RUN | 0.253851 | 1.978768 | 1.055172 | 0.001616 | 0.001720 | 0.001534 |
| mp_set_union_sf.test | RUN | 0.194550 | 0.602190 | 0.602097 | 0.001614 | 0.001534 | 0.001692 |
| mp_set_difference.test | RUN | 0.231909 | 1.558910 | 0.901159 | 0.001684 | 0.001612 | 0.001522 |
| mp_set_difference_sf.test | RUN | 0.193124 | 0.591689 | 0.587352 | 0.001430 | 0.001706 | 0.001688 |
| mp_set_intersection.test | RUN | 0.233011 | 1.540520 | 0.880484 | 0.001738 | 0.001740 | 0.001707 |
| mp_set_intersection_sf.test | RUN | 0.192407 | 0.603428 | 0.587843 | 0.001534 | 0.001738 | 0.001679 |
| mp_all.test | RUN | 0.197328 | 0.747443 | 0.641057 | 0.001685 | 0.001724 | 0.001729 |
| mp_all_2.test | RUN | 0.645926 | 1.602184 | 1.481387 | 0.001725 | 0.001835 | 0.001664 |
| mp_and.test | RUN | 0.204810 | 0.748696 | 0.636973 | 0.001802 | 0.001687 | 0.001707 |
| mp_any.test | RUN | 0.207273 | 0.754550 | 0.612468 | 0.001507 | 0.001782 | 0.001641 |
| mp_any_2.test | RUN | 0.593059 | 1.604728 | 1.480009 | 0.001712 | 0.001721 | 0.001452 |
| mp_or.test | RUN | 0.203854 | 0.756175 | 0.645920 | 0.001729 | 0.001982 | 0.001630 |
| mp_same.test | RUN | 0.399853 | 1.276780 | 1.023491 | 0.001818 | 0.001770 | 0.001414 |
| mp_plus.test | RUN | 0.209336 | 0.893557 | 0.702012 | 0.001623 | 0.001510 | 0.001511 |
| mp_less.test | RUN | 0.198950 | 0.740196 | 0.613383 | 0.001689 | 0.001681 | 0.001707 |
| mp_min.test | RUN | 0.196632 | 0.687507 | 0.623494 | 0.001754 | 0.001807 | 0.001714 |
| mp_max.test | RUN | 0.200811 | 0.762450 | 0.635933 | 0.001884 | 0.001632 | 0.001574 |
| mp_similar.test | RUN | 0.202492 | 0.737056 | 0.645002 | 0.001568 | 0.001546 | 0.001627 |
| mp_map_find.test | RUN | 0.232785 | 1.380174 | 0.843280 | 0.001704 | 0.001437 | 0.001637 |
| mp_map_find_2.test | RUN | 0.217940 | 0.523556 | 0.712512 | 0.001720 | 0.001713 | 0.001647 |
| mp_map_find_3.test | RUN | 0.217259 | 0.516853 | 0.728693 | 0.001707 | 0.001498 | 0.001398 |
| mp_map_find_4.test | RUN | 0.207026 | 0.490126 | 0.670704 | 0.001517 | 0.001484 | 0.001576 |
| mp_map_contains.test | RUN | 0.208504 | 0.761469 | 0.653470 | 0.001713 | 0.001770 | 0.001676 |
| mp_map_insert.test | RUN | 0.272131 | 2.609381 | 1.222207 | 0.001674 | 0.001727 | 0.001559 |
| mp_map_replace.test | RUN | 0.400917 | 2.992403 | 1.410652 | 0.001695 | 0.001742 | 0.001666 |
| mp_map_erase.test | RUN | 0.271564 | 2.211459 | 1.179034 | 0.001574 | 0.001750 | 0.001383 |
| mp_map_update.test | RUN | 0.229327 | 1.434012 | 0.900877 | 0.001507 | 0.001665 | 0.001348 |
| mp_map_update_q.test | RUN | 0.233427 | 1.423655 | 0.890758 | 0.001711 | 0.001534 | 0.001204 |
| mp_map_keys.test | RUN | 0.232845 | 1.269841 | 0.874442 | 0.001798 | 0.001722 | 0.001292 |
| mp_is_map.test | RUN | 0.213929 | 0.663345 | 0.703968 | 0.001591 | 0.001774 | 0.001618 |
| mp_bind.test | RUN | 0.257935 | 2.325605 | 1.056018 | 0.001934 | 0.001690 | 0.001680 |
| mp_bind_q.test | RUN | 0.233657 | 1.430776 | 0.834704 | 0.001660 | 0.001791 | 0.001525 |
| mp_bind_front.test | RUN | 0.227486 | 1.543457 | 0.823307 | 0.001727 | 0.001636 | 0.001467 |
| mp_bind_back.test | RUN | 0.228200 | 1.551164 | 0.821911 | 0.001700 | 0.001568 | 0.001378 |
| mp_lambda.test | RUN | 0.574682 | 4.679784 | 2.207842 | 0.001703 | 0.001269 | 0.001391 |
| mpl.test | RUN | 0.479025 | 1.223620 | 1.756293 | 0.001675 | 0.001789 | 0.001591 |
| mpl_list.test | RUN | 0.263545 | 0.915183 | 0.802607 | 0.001484 | 0.001610 | 0.001593 |
| mpl_tuple.test | RUN | 0.259639 | 0.928927 | 0.796211 | 0.001572 | 0.001726 | 0.001401 |
| version.test | RUN | 0.128967 | 0.327592 | 0.408347 | 0.001891 | 0.001474 | 0.001622 |
| mp11_version.test | RUN | 0.158139 | 0.377604 | 0.480455 | 0.001658 | 0.001625 | 0.001410 |
| list_version.test | RUN | 0.134696 | 0.335378 | 0.404686 | 0.001783 | 0.001576 | 0.001740 |
| algorithm_version.test | RUN | 0.147410 | 0.356541 | 0.445000 | 0.001644 | 0.001707 | 0.001070 |
| integral_version.test | RUN | 0.130287 | 0.332286 | 0.404900 | 0.001840 | 0.001596 | 0.001519 |
| utility_version.test | RUN | 0.136959 | 0.329621 | 0.393687 | 0.001594 | 0.001554 | 0.001514 |
| function_version.test | RUN | 0.140377 | 0.332125 | 0.413171 | 0.001609 | 0.001606 | 0.001632 |
| map_version.test | RUN | 0.146020 | 0.359372 | 0.452332 | 0.001728 | 0.001682 | 0.001479 |
| set_version.test | RUN | 0.137255 | 0.339171 | 0.421377 | 0.001800 | 0.001650 | 0.001598 |
| bind_version.test | RUN | 0.151018 | 0.360218 | 0.437896 | 0.001726 | 0.001635 | 0.001658 |
| integer_sequence_version.test | RUN | 0.130488 | 0.328431 | 0.400123 | 0.001176 | 0.001564 | 0.001742 |
| tuple_version.test | RUN | 0.147375 | 0.357974 | 0.398000 | 0.001279 | 0.001720 | 0.001200 |
| mpl_version.test | RUN | 0.101439 | 0.247026 | 0.286127 | 0.001313 | 0.001233 | 0.001616 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.005×, 1.001× | 1.004× |
| clang | 1.092× | 1.089×, 1.094× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000976s | 0.000949s | 0.000958s | byte equality observed |
| bind_version.test | 10 | 0.000979s | 0.000941s | 0.000980s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000983s | 0.000958s | 0.001039s | byte equality observed |
| function_version.test | 10 | 0.000988s | 0.000945s | 0.001005s | byte equality observed |
| integer_sequence.test | 10 | 0.000992s | 0.000979s | 0.001110s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000990s | 0.000951s | 0.001042s | byte equality observed |
| integral.test | 10 | 0.000989s | 0.000956s | 0.001070s | byte equality observed |
| integral_version.test | 10 | 0.000987s | 0.000955s | 0.001036s | byte equality observed |
| list_version.test | 10 | 0.000979s | 0.000941s | 0.001016s | byte equality observed |
| map_version.test | 10 | 0.000990s | 0.000950s | 0.001093s | byte equality observed |
| mp11_version.test | 10 | 0.000973s | 0.000969s | 0.001026s | byte equality observed |
| mp_all.test | 10 | 0.000985s | 0.000980s | 0.001052s | byte equality observed |
| mp_all_2.test | 10 | 0.000971s | 0.000987s | 0.001044s | byte equality observed |
| mp_all_of.test | 10 | 0.000967s | 0.000983s | 0.001041s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000974s | 0.000982s | 0.001041s | byte equality observed |
| mp_and.test | 10 | 0.000972s | 0.000987s | 0.001058s | byte equality observed |
| mp_any.test | 10 | 0.000961s | 0.000986s | 0.001054s | byte equality observed |
| mp_any_2.test | 10 | 0.000974s | 0.000986s | 0.001055s | byte equality observed |
| mp_any_of.test | 10 | 0.000981s | 0.000982s | 0.001049s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000989s | 0.001026s | 0.001059s | byte equality observed |
| mp_append.test | 10 | 0.000970s | 0.001023s | 0.001022s | byte equality observed |
| mp_append_2.test | 10 | 0.001040s | 0.001066s | 0.001085s | byte equality observed |
| mp_append_3.test | 10 | 0.000493s | 0.000469s | 0.001020s | byte equality observed |
| mp_append_sf.test | 10 | 0.001019s | 0.001009s | 0.001032s | byte equality observed |
| mp_apply_q.test | 10 | 0.001026s | 0.001035s | 0.001073s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001037s | 0.001029s | 0.001025s | byte equality observed |
| mp_assign.test | 10 | 0.001079s | 0.001034s | 0.001006s | byte equality observed |
| mp_assign_2.test | 10 | 0.000471s | 0.000493s | 0.001062s | byte equality observed |
| mp_at.test | 10 | 0.001060s | 0.001047s | 0.001013s | byte equality observed |
| mp_at_2.test | 10 | 0.000476s | 0.000480s | 0.001022s | byte equality observed |
| mp_at_sf.test | 10 | 0.001036s | 0.001056s | 0.001041s | byte equality observed |
| mp_back.test | 10 | 0.001030s | 0.001066s | 0.001039s | byte equality observed |
| mp_back_2.test | 10 | 0.000488s | 0.000482s | 0.001044s | byte equality observed |
| mp_bind.test | 10 | 0.001013s | 0.001077s | 0.001003s | byte equality observed |
| mp_bind_back.test | 10 | 0.001045s | 0.001058s | 0.001066s | byte equality observed |
| mp_bind_front.test | 10 | 0.001040s | 0.001061s | 0.001021s | byte equality observed |
| mp_bind_q.test | 10 | 0.001056s | 0.001060s | 0.001028s | byte equality observed |
| mp_clear.test | 10 | 0.001035s | 0.001054s | 0.001024s | byte equality observed |
| mp_clear_2.test | 10 | 0.000483s | 0.000480s | 0.001029s | byte equality observed |
| mp_compose.test | 10 | 0.001035s | 0.001027s | 0.001027s | byte equality observed |
| mp_cond.test | 10 | 0.001030s | 0.001053s | 0.001023s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001037s | 0.001086s | 0.001038s | byte equality observed |
| mp_contains.test | 10 | 0.001045s | 0.001065s | 0.001038s | byte equality observed |
| mp_copy_if.test | 10 | 0.001027s | 0.001037s | 0.000992s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001061s | 0.001050s | 0.001016s | byte equality observed |
| mp_count.test | 10 | 0.001065s | 0.001072s | 0.001021s | byte equality observed |
| mp_count_if.test | 10 | 0.001041s | 0.001064s | 0.001039s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001030s | 0.001056s | 0.000984s | byte equality observed |
| mp_defer.test | 10 | 0.001015s | 0.001038s | 0.001070s | byte equality observed |
| mp_drop.test | 10 | 0.001040s | 0.001074s | 0.001041s | byte equality observed |
| mp_drop_2.test | 10 | 0.000478s | 0.000471s | 0.001018s | byte equality observed |
| mp_empty.test | 10 | 0.001041s | 0.001079s | 0.001017s | byte equality observed |
| mp_empty_2.test | 10 | 0.000486s | 0.000488s | 0.001031s | byte equality observed |
| mp_erase.test | 10 | 0.001085s | 0.001103s | 0.001048s | byte equality observed |
| mp_erase_2.test | 10 | 0.000481s | 0.000484s | 0.000985s | byte equality observed |
| mp_eval_if.test | 10 | 0.001038s | 0.001094s | 0.001046s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001047s | 0.001032s | 0.001032s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001058s | 0.001039s | 0.001011s | byte equality observed |
| mp_eval_or.test | 10 | 0.001052s | 0.001042s | 0.001047s | byte equality observed |
| mp_fill.test | 10 | 0.001046s | 0.001038s | 0.001013s | byte equality observed |
| mp_fill_2.test | 10 | 0.000478s | 0.000476s | 0.000979s | byte equality observed |
| mp_filter.test | 10 | 0.001050s | 0.001033s | 0.001020s | byte equality observed |
| mp_find.test | 10 | 0.001036s | 0.001030s | 0.001024s | byte equality observed |
| mp_find_if.test | 10 | 0.001039s | 0.001032s | 0.001025s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001044s | 0.001054s | 0.001042s | byte equality observed |
| mp_flatten.test | 10 | 0.001024s | 0.001071s | 0.001043s | byte equality observed |
| mp_fold.test | 10 | 0.001041s | 0.001063s | 0.001028s | byte equality observed |
| mp_fold_q.test | 10 | 0.001034s | 0.001072s | 0.001027s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001032s | 0.001060s | 0.001063s | byte equality observed |
| mp_for_each.test | 10 | 0.001023s | 0.001007s | 0.001011s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001026s | 0.001071s | 0.001009s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001063s | 0.001019s | 0.001021s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001043s | 0.001041s | 0.001036s | byte equality observed |
| mp_front.test | 10 | 0.001032s | 0.001058s | 0.001035s | byte equality observed |
| mp_front_2.test | 10 | 0.000471s | 0.000482s | 0.001008s | byte equality observed |
| mp_identity.test | 10 | 0.001079s | 0.001057s | 0.001029s | byte equality observed |
| mp_if.test | 10 | 0.001058s | 0.001062s | 0.001037s | byte equality observed |
| mp_if_sf.test | 10 | 0.001036s | 0.001044s | 0.001030s | byte equality observed |
| mp_inherit.test | 10 | 0.001049s | 0.001036s | 0.001040s | byte equality observed |
| mp_insert.test | 10 | 0.001063s | 0.001047s | 0.001024s | byte equality observed |
| mp_insert_2.test | 10 | 0.000481s | 0.000479s | 0.001004s | byte equality observed |
| mp_intersperse.test | 10 | 0.001063s | 0.001056s | 0.001045s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001032s | 0.001024s | 0.001022s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001009s | 0.001048s | 0.001033s | byte equality observed |
| mp_iota.test | 10 | 0.001042s | 0.001079s | 0.001032s | byte equality observed |
| mp_iota_2.test | 10 | 0.001041s | 0.001074s | 0.000992s | byte equality observed |
| mp_is_list.test | 10 | 0.001040s | 0.001035s | 0.001013s | byte equality observed |
| mp_is_map.test | 10 | 0.001073s | 0.001068s | 0.001006s | byte equality observed |
| mp_is_set.test | 10 | 0.001022s | 0.001020s | 0.001019s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001042s | 0.001035s | 0.001009s | byte equality observed |
| mp_iterate.test | 10 | 0.001034s | 0.001075s | 0.001078s | byte equality observed |
| mp_join.test | 10 | 0.001027s | 0.001029s | 0.001046s | byte equality observed |
| mp_lambda.test | 10 | 0.001084s | 0.001080s | 0.001041s | byte equality observed |
| mp_less.test | 10 | 0.001069s | 0.001055s | 0.001054s | byte equality observed |
| mp_list_c.test | 10 | 0.001017s | 0.001042s | 0.001013s | byte equality observed |
| mp_list_v.test | 10 | 0.000482s | 0.000461s | 0.001035s | byte equality observed |
| mp_map_contains.test | 10 | 0.001025s | 0.001050s | 0.001046s | byte equality observed |
| mp_map_erase.test | 10 | 0.001021s | 0.001077s | 0.001026s | byte equality observed |
| mp_map_find.test | 10 | 0.001016s | 0.001072s | 0.001050s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001016s | 0.001050s | 0.001016s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001035s | 0.001017s | 0.001037s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001029s | 0.001057s | 0.001026s | byte equality observed |
| mp_map_insert.test | 10 | 0.001067s | 0.001022s | 0.001012s | byte equality observed |
| mp_map_keys.test | 10 | 0.001026s | 0.001023s | 0.001042s | byte equality observed |
| mp_map_replace.test | 10 | 0.001041s | 0.001096s | 0.001062s | byte equality observed |
| mp_map_update.test | 10 | 0.001008s | 0.001030s | 0.001012s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001028s | 0.001057s | 0.001040s | byte equality observed |
| mp_max.test | 10 | 0.001022s | 0.001048s | 0.001007s | byte equality observed |
| mp_max_element.test | 10 | 0.001038s | 0.001033s | 0.001025s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000483s | 0.000468s | 0.000982s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001035s | 0.001067s | 0.001018s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000484s | 0.000473s | 0.001005s | byte equality observed |
| mp_min.test | 10 | 0.001048s | 0.001068s | 0.001064s | byte equality observed |
| mp_min_element.test | 10 | 0.001031s | 0.001029s | 0.001050s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000470s | 0.000486s | 0.001009s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001022s | 0.001033s | 0.001015s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000482s | 0.000482s | 0.001009s | byte equality observed |
| mp_none_of.test | 10 | 0.001070s | 0.001054s | 0.001028s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001023s | 0.001051s | 0.001035s | byte equality observed |
| mp_not_fn.test | 10 | 0.001055s | 0.001012s | 0.001013s | byte equality observed |
| mp_nth_element.test | 10 | 0.001028s | 0.001021s | 0.001071s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001042s | 0.001047s | 0.001071s | byte equality observed |
| mp_or.test | 10 | 0.001025s | 0.001012s | 0.001027s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001047s | 0.001055s | 0.001031s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001052s | 0.001039s | 0.001052s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001070s | 0.001045s | 0.001032s | byte equality observed |
| mp_partition.test | 10 | 0.001047s | 0.001024s | 0.001066s | byte equality observed |
| mp_partition_q.test | 10 | 0.001017s | 0.001028s | 0.001027s | byte equality observed |
| mp_plus.test | 10 | 0.001054s | 0.001061s | 0.001041s | byte equality observed |
| mp_pop_back.test | 10 | 0.001052s | 0.001058s | 0.001017s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000481s | 0.000454s | 0.001006s | byte equality observed |
| mp_pop_front.test | 10 | 0.001049s | 0.001034s | 0.001034s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000477s | 0.000478s | 0.000987s | byte equality observed |
| mp_power_set.test | 10 | 0.001056s | 0.001043s | 0.001045s | byte equality observed |
| mp_product.test | 10 | 0.001018s | 0.001027s | 0.001026s | byte equality observed |
| mp_push_back.test | 10 | 0.001051s | 0.001077s | 0.001031s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000470s | 0.000466s | 0.001013s | byte equality observed |
| mp_push_front.test | 10 | 0.001043s | 0.001031s | 0.001020s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000485s | 0.000474s | 0.001020s | byte equality observed |
| mp_quote.test | 10 | 0.001067s | 0.001074s | 0.001004s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001036s | 0.001077s | 0.001054s | byte equality observed |
| mp_remove.test | 10 | 0.001030s | 0.001025s | 0.001023s | byte equality observed |
| mp_remove_if.test | 10 | 0.001051s | 0.001052s | 0.001078s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001016s | 0.001071s | 0.001055s | byte equality observed |
| mp_rename.test | 10 | 0.001042s | 0.001072s | 0.001058s | byte equality observed |
| mp_rename_2.test | 10 | 0.000467s | 0.000490s | 0.001004s | byte equality observed |
| mp_rename_v.test | 10 | 0.000460s | 0.000485s | 0.000978s | byte equality observed |
| mp_repeat.test | 10 | 0.001038s | 0.001071s | 0.001006s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000477s | 0.000474s | 0.001011s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001031s | 0.001028s | 0.001037s | byte equality observed |
| mp_replace.test | 10 | 0.001030s | 0.001022s | 0.001022s | byte equality observed |
| mp_replace_at.test | 10 | 0.001021s | 0.001062s | 0.001052s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001017s | 0.001023s | 0.001058s | byte equality observed |
| mp_replace_front.test | 10 | 0.001024s | 0.001048s | 0.001023s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000484s | 0.000478s | 0.001005s | byte equality observed |
| mp_replace_if.test | 10 | 0.001045s | 0.001077s | 0.001031s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001051s | 0.001035s | 0.001003s | byte equality observed |
| mp_replace_second.test | 10 | 0.001050s | 0.001064s | 0.001046s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000472s | 0.000497s | 0.001000s | byte equality observed |
| mp_replace_third.test | 10 | 0.001045s | 0.001070s | 0.001019s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000459s | 0.000475s | 0.001002s | byte equality observed |
| mp_reverse.test | 10 | 0.001055s | 0.001053s | 0.001051s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001101s | 0.001035s | 0.001001s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001037s | 0.001051s | 0.001037s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001023s | 0.001042s | 0.001049s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001007s | 0.001058s | 0.001031s | byte equality observed |
| mp_same.test | 10 | 0.001058s | 0.001044s | 0.001062s | byte equality observed |
| mp_second.test | 10 | 0.001039s | 0.001059s | 0.000998s | byte equality observed |
| mp_second_2.test | 10 | 0.000472s | 0.000477s | 0.001032s | byte equality observed |
| mp_set_contains.test | 10 | 0.001031s | 0.001080s | 0.001049s | byte equality observed |
| mp_set_difference.test | 10 | 0.001034s | 0.001084s | 0.001022s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001010s | 0.001043s | 0.001065s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001022s | 0.001079s | 0.001012s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001032s | 0.001055s | 0.001065s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001033s | 0.001103s | 0.001007s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001055s | 0.001064s | 0.001002s | byte equality observed |
| mp_set_union.test | 10 | 0.001050s | 0.001052s | 0.001044s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001041s | 0.001035s | 0.001034s | byte equality observed |
| mp_similar.test | 10 | 0.001002s | 0.001068s | 0.001041s | byte equality observed |
| mp_size.test | 10 | 0.001037s | 0.001044s | 0.001023s | byte equality observed |
| mp_size_2.test | 10 | 0.000484s | 0.000485s | 0.001011s | byte equality observed |
| mp_slice.test | 10 | 0.001056s | 0.001043s | 0.001024s | byte equality observed |
| mp_slice_2.test | 10 | 0.000463s | 0.000479s | 0.001020s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001073s | 0.001049s | 0.001001s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001059s | 0.001086s | 0.001038s | byte equality observed |
| mp_sort.test | 10 | 0.001003s | 0.001083s | 0.001060s | byte equality observed |
| mp_sort_q.test | 10 | 0.001024s | 0.001042s | 0.001015s | byte equality observed |
| mp_split.test | 10 | 0.001052s | 0.001079s | 0.001002s | byte equality observed |
| mp_starts_with.test | 10 | 0.001025s | 0.001084s | 0.001029s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001042s | 0.001031s | 0.001013s | byte equality observed |
| mp_take.test | 10 | 0.001069s | 0.001050s | 0.001038s | byte equality observed |
| mp_take_2.test | 10 | 0.000465s | 0.000480s | 0.001022s | byte equality observed |
| mp_third.test | 10 | 0.001027s | 0.001057s | 0.001035s | byte equality observed |
| mp_third_2.test | 10 | 0.000479s | 0.000471s | 0.000995s | byte equality observed |
| mp_transform.test | 10 | 0.001068s | 0.001079s | 0.001022s | byte equality observed |
| mp_transform_2.test | 10 | 0.001005s | 0.000990s | 0.000991s | byte equality observed |
| mp_transform_front.test | 10 | 0.001028s | 0.001038s | 0.001031s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000478s | 0.000468s | 0.001005s | byte equality observed |
| mp_transform_if.test | 10 | 0.001018s | 0.001037s | 0.001025s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001035s | 0.001085s | 0.001042s | byte equality observed |
| mp_transform_q.test | 10 | 0.001073s | 0.001042s | 0.001033s | byte equality observed |
| mp_transform_q_2.test | 8 | 0.001017s | 0.001048s | 0.001032s | byte equality observed |
| mp_transform_second.test | 10 | 0.001033s | 0.001054s | 0.001037s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000479s | 0.000485s | 0.001014s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001051s | 0.001039s | 0.001019s | byte equality observed |
| mp_transform_third.test | 10 | 0.001017s | 0.001061s | 0.001021s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000477s | 0.000483s | 0.000957s | byte equality observed |
| mp_unique.test | 10 | 0.001018s | 0.001024s | 0.001040s | byte equality observed |
| mp_unique_if.test | 10 | 0.001082s | 0.001034s | 0.001039s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001049s | 0.001031s | 0.001053s | byte equality observed |
| mp_valid.test | 10 | 0.001042s | 0.001021s | 0.001037s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001039s | 0.001045s | 0.001085s | byte equality observed |
| mp_value.test | 10 | 0.000471s | 0.000479s | 0.000998s | byte equality observed |
| mp_with_index.test | 10 | 0.001448s | 0.001408s | 0.001335s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000465s | 0.000481s | 0.000992s | byte equality observed |
| mpl.test | 10 | 0.001038s | 0.000999s | 0.001020s | byte equality observed |
| mpl_list.test | 10 | 0.001058s | 0.001026s | 0.001011s | byte equality observed |
| mpl_tuple.test | 10 | 0.001011s | 0.001039s | 0.001074s | byte equality observed |
| mpl_version.test | 10 | 0.001051s | 0.001036s | 0.001040s | byte equality observed |
| set_version.test | 10 | 0.001011s | 0.001055s | 0.001040s | byte equality observed |
| tuple_apply.test | 10 | 0.001043s | 0.001025s | 0.001052s | byte equality observed |
| tuple_for_each.test | 10 | 0.001054s | 0.001087s | 0.001039s | byte equality observed |
| tuple_transform.test | 10 | 0.001014s | 0.001058s | 0.001066s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001022s | 0.001067s | 0.001034s | byte equality observed |
| tuple_version.test | 10 | 0.001059s | 0.001037s | 0.001051s | byte equality observed |
| utility_version.test | 10 | 0.001050s | 0.001028s | 0.001045s | byte equality observed |
| version.test | 10 | 0.001020s | 0.001046s | 0.001002s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
