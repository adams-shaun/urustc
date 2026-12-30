# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029926 | 0.060921 | 0.092641 | — | — | — |
| complex_h.test | COMPILE | 0.126412 | 0.268407 | 0.326941 | — | — | — |
| mp_size.test | RUN | 0.146801 | 0.847844 | 0.475439 | 0.001570 | 0.001868 | 0.001562 |
| mp_size_2.test | RUN | 0.012914 | 0.031002 | 0.043797 | 0.000902 | 0.000797 | 0.001732 |
| mp_empty.test | RUN | 0.143961 | 0.540280 | 0.439478 | 0.001700 | 0.001849 | 0.001663 |
| mp_empty_2.test | RUN | 0.012834 | 0.030992 | 0.045547 | 0.000589 | 0.000779 | 0.001622 |
| mp_assign.test | RUN | 0.156690 | 1.083825 | 0.565707 | 0.001545 | 0.001652 | 0.001664 |
| mp_assign_2.test | RUN | 0.012853 | 0.033934 | 0.047277 | 0.000818 | 0.000828 | 0.001549 |
| mp_clear.test | RUN | 0.145012 | 0.455620 | 0.424798 | 0.001743 | 0.001487 | 0.001562 |
| mp_clear_2.test | RUN | 0.014611 | 0.033705 | 0.048113 | 0.000628 | 0.000747 | 0.001704 |
| mp_front.test | RUN | 0.158041 | 0.753493 | 0.485374 | 0.001585 | 0.001930 | 0.001749 |
| mp_front_2.test | RUN | 0.014837 | 0.031705 | 0.042905 | 0.000661 | 0.000776 | 0.001341 |
| mp_pop_front.test | RUN | 0.156528 | 0.780508 | 0.502122 | 0.001950 | 0.001451 | 0.001708 |
| mp_pop_front_2.test | RUN | 0.013574 | 0.030746 | 0.044084 | 0.000614 | 0.000766 | 0.001616 |
| mp_second.test | RUN | 0.151206 | 0.516869 | 0.482541 | 0.001665 | 0.001491 | 0.001488 |
| mp_second_2.test | RUN | 0.013184 | 0.032474 | 0.045562 | 0.000768 | 0.000887 | 0.001598 |
| mp_third.test | RUN | 0.148882 | 0.469019 | 0.444269 | 0.001818 | 0.001638 | 0.001557 |
| mp_third_2.test | RUN | 0.013584 | 0.032808 | 0.043623 | 0.000655 | 0.000802 | 0.001284 |
| mp_push_front.test | RUN | 0.193886 | 1.622908 | 0.820250 | 0.001378 | 0.001718 | 0.001684 |
| mp_push_front_2.test | RUN | 0.013935 | 0.031919 | 0.044981 | 0.000694 | 0.000766 | 0.001326 |
| mp_push_back.test | RUN | 0.200524 | 1.616902 | 0.809387 | 0.001694 | 0.001755 | 0.001834 |
| mp_push_back_2.test | RUN | 0.013348 | 0.032835 | 0.043083 | 0.000670 | 0.000874 | 0.001649 |
| mp_rename.test | RUN | 0.186031 | 1.504614 | 0.660798 | 0.001670 | 0.001738 | 0.001657 |
| mp_rename_2.test | RUN | 0.015261 | 0.034850 | 0.046595 | 0.000656 | 0.000816 | 0.001622 |
| mp_append.test | RUN | 0.190690 | 1.663823 | 0.740843 | 0.001594 | 0.001567 | 0.001687 |
| mp_append_2.test | RUN | 0.395349 | 3.783432 | 1.034169 | 0.001664 | 0.001686 | 0.001627 |
| mp_append_3.test | RUN | 0.015006 | 0.032130 | 0.050830 | 0.000764 | 0.000799 | 0.001608 |
| mp_append_sf.test | RUN | 0.149899 | 0.407082 | 0.422055 | 0.001516 | 0.001502 | 0.001535 |
| mp_replace_front.test | RUN | 0.171902 | 1.176123 | 0.590886 | 0.001460 | 0.001780 | 0.001370 |
| mp_replace_front_2.test | RUN | 0.013531 | 0.031629 | 0.046825 | 0.000806 | 0.000799 | 0.001538 |
| mp_replace_second.test | RUN | 0.169216 | 0.772124 | 0.574975 | 0.001780 | 0.001828 | 0.001830 |
| mp_replace_second_2.test | RUN | 0.014462 | 0.032302 | 0.043581 | 0.000619 | 0.000791 | 0.001743 |
| mp_replace_third.test | RUN | 0.157806 | 0.651391 | 0.516442 | 0.001934 | 0.001866 | 0.001796 |
| mp_replace_third_2.test | RUN | 0.014527 | 0.033448 | 0.045227 | 0.000762 | 0.000664 | 0.001693 |
| mp_apply_q.test | RUN | 0.184253 | 1.538471 | 0.703403 | 0.001814 | 0.001523 | 0.001733 |
| mp_apply_q_sf.test | RUN | 0.144510 | 0.458611 | 0.433766 | 0.001461 | 0.002035 | 0.001760 |
| mp_is_list.test | RUN | 0.147965 | 0.550724 | 0.431481 | 0.001760 | 0.001851 | 0.001734 |
| mp_list_c.test | RUN | 0.151043 | 0.666704 | 0.507646 | 0.001812 | 0.001864 | 0.001661 |
| mp_transform_front.test | RUN | 0.164833 | 1.253100 | 0.593777 | 0.001698 | 0.001838 | 0.001521 |
| mp_transform_front_2.test | RUN | 0.014352 | 0.032590 | 0.046406 | 0.000602 | 0.000857 | 0.001599 |
| mp_transform_second.test | RUN | 0.161422 | 1.054498 | 0.529145 | 0.001744 | 0.001948 | 0.001504 |
| mp_transform_second_2.test | RUN | 0.012658 | 0.032223 | 0.047008 | 0.000739 | 0.000762 | 0.001701 |
| mp_transform_third.test | RUN | 0.157251 | 0.795648 | 0.489563 | 0.001622 | 0.001976 | 0.001372 |
| mp_transform_third_2.test | RUN | 0.014477 | 0.033651 | 0.049003 | 0.000792 | 0.000794 | 0.001465 |
| mp_list_v.test | RUN | 0.014231 | 0.034489 | 0.045731 | 0.000621 | 0.000826 | 0.001615 |
| mp_rename_v.test | RUN | 0.013577 | 0.036542 | 0.045886 | 0.000634 | 0.000767 | 0.001557 |
| mp_is_value_list.test | RUN | 0.143264 | 0.324062 | 0.419244 | 0.002022 | 0.001731 | 0.001816 |
| mp_transform.test | RUN | 0.320462 | 2.638104 | 1.355224 | 0.001592 | 0.001906 | 0.001750 |
| mp_transform_2.test | RUN | 0.133927 | 0.304971 | 0.380521 | 0.001584 | 0.001912 | 0.001738 |
| mp_transform_q.test | RUN | 0.312749 | 2.525797 | 1.264924 | 0.001746 | 0.001854 | 0.001490 |
| mp_transform_q_2.test | RUN | 0.324085 | 0.786996 | 1.717711 | 0.001956 | 0.001656 | 0.001716 |
| mp_transform_sf.test | RUN | 0.150939 | 0.479447 | 0.464631 | 0.001491 | 0.001425 | 0.001681 |
| mp_transform_if.test | RUN | 0.177139 | 1.259855 | 0.681190 | 0.001895 | 0.001730 | 0.001562 |
| mp_transform_if_q.test | RUN | 0.178929 | 1.262961 | 0.696269 | 0.001854 | 0.001514 | 0.001361 |
| mp_filter.test | RUN | 0.172246 | 0.752768 | 0.514196 | 0.001635 | 0.001866 | 0.001420 |
| mp_fill.test | RUN | 0.160768 | 0.587882 | 0.474851 | 0.001962 | 0.001748 | 0.001789 |
| mp_fill_2.test | RUN | 0.025132 | 0.048272 | 0.074891 | 0.000669 | 0.000674 | 0.001678 |
| mp_count.test | RUN | 0.313411 | 1.399696 | 0.761562 | 0.001750 | 0.001694 | 0.001367 |
| mp_count_if.test | RUN | 0.337537 | 1.419331 | 0.825713 | 0.001634 | 0.002014 | 0.001876 |
| mp_count_if_q.test | RUN | 0.160966 | 0.940656 | 0.489066 | 0.001498 | 0.001579 | 0.001722 |
| mp_contains.test | RUN | 0.160693 | 0.597985 | 0.462340 | 0.001768 | 0.001898 | 0.001781 |
| mp_starts_with.test | RUN | 0.161785 | 0.557049 | 0.449192 | 0.001752 | 0.001774 | 0.001456 |
| mp_starts_with_sf.test | RUN | 0.159383 | 0.469340 | 0.451185 | 0.001745 | 0.001648 | 0.001487 |
| mp_repeat.test | RUN | 0.205292 | 2.251120 | 0.882392 | 0.001796 | 0.001808 | 0.001707 |
| mp_repeat_2.test | RUN | 0.025817 | 0.052996 | 0.077029 | 0.000742 | 0.000921 | 0.001539 |
| mp_repeat_3.test | RUN | 0.191222 | 0.297654 | 0.438768 | 0.001748 | 0.001900 | 0.001456 |
| mp_product.test | RUN | 0.179897 | 1.416353 | 0.623828 | 0.001679 | 0.001820 | 0.001524 |
| mp_drop.test | RUN | 0.191017 | 1.704471 | 0.723020 | 0.001393 | 0.001813 | 0.001630 |
| mp_drop_2.test | RUN | 0.026151 | 0.050875 | 0.071792 | 0.000578 | 0.000865 | 0.001511 |
| mp_iota.test | RUN | 0.176542 | 1.462618 | 0.653506 | 0.001416 | 0.002026 | 0.001784 |
| mp_iota_2.test | RUN | 0.187249 | 1.700805 | 0.708354 | 0.001364 | 0.002021 | 0.001735 |
| mp_at.test | RUN | 0.158905 | 0.754216 | 0.534080 | 0.001644 | 0.001922 | 0.001722 |
| mp_at_2.test | RUN | 0.025254 | 0.054202 | 0.072170 | 0.000617 | 0.000629 | 0.001692 |
| mp_at_sf.test | RUN | 0.149234 | 0.487840 | 0.436081 | 0.001748 | 0.002047 | 0.001706 |
| mp_take.test | RUN | 0.232831 | 2.223797 | 0.874147 | 0.001492 | 0.001766 | 0.001715 |
| mp_take_2.test | RUN | 0.024062 | 0.052734 | 0.073204 | 0.000824 | 0.000839 | 0.001318 |
| mp_slice.test | RUN | 0.290860 | 2.272412 | 1.140659 | 0.001968 | 0.001796 | 0.001603 |
| mp_slice_2.test | RUN | 0.023427 | 0.052104 | 0.069875 | 0.000712 | 0.000875 | 0.001711 |
| mp_replace.test | RUN | 0.184087 | 1.177431 | 0.686262 | 0.001795 | 0.001782 | 0.001775 |
| mp_replace_if.test | RUN | 0.174167 | 1.021821 | 0.646218 | 0.001637 | 0.001922 | 0.001674 |
| mp_replace_if_q.test | RUN | 0.171045 | 1.025094 | 0.643995 | 0.001428 | 0.002031 | 0.001728 |
| mp_copy_if.test | RUN | 0.177719 | 1.435981 | 0.606153 | 0.001751 | 0.002052 | 0.001682 |
| mp_copy_if_q.test | RUN | 0.181619 | 1.465538 | 0.603343 | 0.001902 | 0.001898 | 0.001686 |
| mp_remove.test | RUN | 0.172383 | 0.996527 | 0.617720 | 0.001542 | 0.001646 | 0.001497 |
| mp_remove_if.test | RUN | 0.180532 | 1.506760 | 0.649024 | 0.001604 | 0.001986 | 0.001756 |
| mp_remove_if_q.test | RUN | 0.185687 | 1.520752 | 0.637757 | 0.001688 | 0.001846 | 0.001726 |
| mp_partition.test | RUN | 0.181416 | 1.386135 | 0.697901 | 0.001375 | 0.001535 | 0.001664 |
| mp_partition_q.test | RUN | 0.178594 | 1.396723 | 0.670333 | 0.001780 | 0.001487 | 0.001637 |
| mp_sort.test | RUN | 0.175410 | 0.995006 | 0.586897 | 0.001396 | 0.001902 | 0.001696 |
| mp_sort_q.test | RUN | 0.173894 | 0.964631 | 0.619235 | 0.001487 | 0.001563 | 0.001805 |
| mp_find.test | RUN | 0.167695 | 1.049590 | 0.515856 | 0.001796 | 0.001791 | 0.001405 |
| mp_find_if.test | RUN | 0.165949 | 0.980684 | 0.488970 | 0.001810 | 0.001838 | 0.001567 |
| mp_find_if_q.test | RUN | 0.180507 | 1.072715 | 0.609875 | 0.001539 | 0.001850 | 0.001741 |
| mp_reverse.test | RUN | 0.332928 | 2.870354 | 1.217271 | 0.001883 | 0.001783 | 0.001762 |
| mp_fold.test | RUN | 0.564021 | 2.261822 | 3.275543 | 0.001690 | 0.001862 | 0.001632 |
| mp_fold_q.test | RUN | 0.163229 | 0.960152 | 0.595038 | 0.001638 | 0.001881 | 0.001788 |
| mp_fold_q_sf.test | RUN | 0.156293 | 0.466633 | 0.462360 | 0.001630 | 0.001820 | 0.001746 |
| mp_reverse_fold.test | RUN | 0.293096 | 2.119452 | 0.870993 | 0.001854 | 0.001806 | 0.001547 |
| mp_reverse_fold_q.test | RUN | 0.173644 | 1.186936 | 0.639144 | 0.001475 | 0.001723 | 0.001750 |
| mp_unique.test | RUN | 0.169412 | 1.056865 | 0.619318 | 0.001570 | 0.001842 | 0.001752 |
| mp_unique_if.test | RUN | 0.317110 | 2.328500 | 1.018205 | 0.001482 | 0.002068 | 0.001640 |
| mp_unique_if_q.test | RUN | 0.275061 | 2.303483 | 0.782316 | 0.001480 | 0.001917 | 0.001734 |
| mp_all_of.test | RUN | 0.426733 | 1.331385 | 1.052956 | 0.001810 | 0.001867 | 0.001785 |
| mp_all_of_q.test | RUN | 0.148405 | 0.564121 | 0.462610 | 0.001637 | 0.001958 | 0.001806 |
| mp_any_of.test | RUN | 0.422467 | 1.302456 | 1.011097 | 0.001864 | 0.001630 | 0.001736 |
| mp_any_of_q.test | RUN | 0.159116 | 0.550020 | 0.456373 | 0.001720 | 0.001864 | 0.001742 |
| mp_none_of.test | RUN | 0.444168 | 1.305359 | 1.005863 | 0.001788 | 0.001972 | 0.001887 |
| mp_none_of_q.test | RUN | 0.151124 | 0.537672 | 0.464929 | 0.001893 | 0.001968 | 0.001844 |
| mp_replace_at.test | RUN | 0.183608 | 1.071770 | 0.757572 | 0.001871 | 0.001996 | 0.001972 |
| mp_replace_at_c.test | RUN | 0.185781 | 1.093362 | 0.801640 | 0.001770 | 0.002080 | 0.002106 |
| mp_for_each.test | RUN | 0.196488 | 0.772396 | 0.864349 | 0.001636 | 0.001804 | 0.001960 |
| mp_insert.test | RUN | 0.277078 | 2.227838 | 1.194565 | 0.001762 | 0.001813 | 0.001522 |
| mp_insert_2.test | RUN | 0.024471 | 0.053381 | 0.083853 | 0.000564 | 0.000688 | 0.001776 |
| mp_erase.test | RUN | 0.306925 | 2.368900 | 1.226384 | 0.001879 | 0.001879 | 0.001512 |
| mp_erase_2.test | RUN | 0.025228 | 0.051508 | 0.075727 | 0.000697 | 0.000911 | 0.001814 |
| mp_with_index.test | RUN | 0.387505 | 4.817686 | 2.498462 | 0.002126 | 0.002430 | 0.001926 |
| mp_with_index_cx.test | RUN | 0.003549 | 0.018366 | 0.026294 | 0.000588 | 0.000928 | 0.001687 |
| mp_from_sequence.test | RUN | 0.181434 | 1.257282 | 0.669985 | 0.001710 | 0.001866 | 0.001621 |
| mp_from_sequence_2.test | RUN | 0.191129 | 1.438893 | 0.723765 | 0.001653 | 0.001625 | 0.001679 |
| mp_from_sequence_3.test | RUN | 0.165863 | 0.667463 | 0.532845 | 0.001546 | 0.001930 | 0.001580 |
| mp_min_element.test | RUN | 0.160925 | 0.592984 | 0.495789 | 0.001568 | 0.001779 | 0.001748 |
| mp_min_element_2.test | RUN | 0.023570 | 0.050752 | 0.076241 | 0.000773 | 0.000716 | 0.001694 |
| mp_min_element_q.test | RUN | 0.158282 | 0.605508 | 0.499314 | 0.001595 | 0.001932 | 0.001519 |
| mp_min_element_q_2.test | RUN | 0.026079 | 0.049487 | 0.069802 | 0.000663 | 0.000868 | 0.001754 |
| mp_max_element.test | RUN | 0.153789 | 0.600403 | 0.466618 | 0.001585 | 0.001720 | 0.001646 |
| mp_max_element_2.test | RUN | 0.024177 | 0.050657 | 0.074828 | 0.000614 | 0.000908 | 0.001594 |
| mp_max_element_q.test | RUN | 0.156948 | 0.600648 | 0.495901 | 0.001534 | 0.002008 | 0.001781 |
| mp_max_element_q_2.test | RUN | 0.023912 | 0.051975 | 0.068338 | 0.000807 | 0.000843 | 0.001984 |
| mp_nth_element.test | RUN | 0.172372 | 0.824191 | 0.600212 | 0.001670 | 0.001372 | 0.001622 |
| mp_nth_element_q.test | RUN | 0.163877 | 0.813597 | 0.599043 | 0.001440 | 0.001421 | 0.001731 |
| mp_back.test | RUN | 0.165730 | 0.669290 | 0.569203 | 0.001670 | 0.001710 | 0.001683 |
| mp_back_2.test | RUN | 0.024246 | 0.044766 | 0.071227 | 0.000547 | 0.000612 | 0.001634 |
| mp_pop_back.test | RUN | 0.433190 | 4.310437 | 1.203288 | 0.001910 | 0.001962 | 0.001369 |
| mp_pop_back_2.test | RUN | 0.026229 | 0.044136 | 0.071545 | 0.000748 | 0.000567 | 0.001733 |
| mp_flatten.test | RUN | 0.196534 | 1.467986 | 0.812445 | 0.001710 | 0.001715 | 0.001646 |
| mp_rotate_left.test | RUN | 0.190242 | 1.594452 | 0.786093 | 0.001678 | 0.001572 | 0.001544 |
| mp_rotate_right.test | RUN | 0.200777 | 1.581468 | 0.826041 | 0.001575 | 0.001694 | 0.001427 |
| mp_power_set.test | RUN | 0.186769 | 1.473245 | 0.792162 | 0.001745 | 0.001934 | 0.001556 |
| mp_partial_sum.test | RUN | 0.267666 | 2.092373 | 0.903314 | 0.001602 | 0.001959 | 0.001670 |
| mp_iterate.test | RUN | 0.178387 | 0.607360 | 0.604789 | 0.001822 | 0.001715 | 0.001538 |
| mp_pairwise_fold.test | RUN | 0.188444 | 1.488266 | 0.773433 | 0.001580 | 0.001867 | 0.001440 |
| mp_pairwise_fold_q.test | RUN | 0.157488 | 0.463753 | 0.443406 | 0.001758 | 0.001836 | 0.001698 |
| mp_sliding_fold.test | RUN | 0.367398 | 2.827576 | 1.474692 | 0.001816 | 0.001700 | 0.001452 |
| mp_sliding_fold_q.test | RUN | 0.384043 | 2.819298 | 1.462543 | 0.001598 | 0.001630 | 0.001416 |
| mp_intersperse.test | RUN | 0.181809 | 1.098197 | 0.671533 | 0.001759 | 0.001812 | 0.001716 |
| mp_split.test | RUN | 0.287784 | 2.044397 | 0.950448 | 0.001878 | 0.001846 | 0.001647 |
| mp_join.test | RUN | 0.202129 | 1.674429 | 0.861469 | 0.001658 | 0.001752 | 0.001624 |
| integral.test | RUN | 0.161784 | 0.760315 | 0.510532 | 0.001844 | 0.001716 | 0.001567 |
| mp_value.test | RUN | 0.011454 | 0.026739 | 0.036739 | 0.000775 | 0.000760 | 0.002716 |
| mp_identity.test | RUN | 0.152343 | 0.692076 | 0.476401 | 0.001838 | 0.001830 | 0.001786 |
| mp_inherit.test | RUN | 0.153240 | 0.506593 | 0.450200 | 0.001794 | 0.001773 | 0.001768 |
| mp_if.test | RUN | 0.154835 | 0.568748 | 0.455147 | 0.001713 | 0.001502 | 0.001674 |
| mp_if_sf.test | RUN | 0.145640 | 0.438730 | 0.417978 | 0.001986 | 0.001783 | 0.001928 |
| mp_eval_if.test | RUN | 0.155008 | 0.599304 | 0.472347 | 0.001692 | 0.001728 | 0.001946 |
| mp_eval_if_sf.test | RUN | 0.151423 | 0.435350 | 0.414335 | 0.001828 | 0.001702 | 0.001992 |
| mp_valid.test | RUN | 0.153730 | 0.435084 | 0.433944 | 0.001760 | 0.001798 | 0.001734 |
| mp_defer.test | RUN | 0.160064 | 0.727151 | 0.535721 | 0.001914 | 0.001870 | 0.001901 |
| mp_quote.test | RUN | 0.168031 | 0.743646 | 0.570631 | 0.001597 | 0.001421 | 0.001866 |
| mp_invoke_q.test | RUN | 0.193074 | 0.966441 | 0.656467 | 0.001854 | 0.001867 | 0.001811 |
| mp_invoke_q_sf.test | RUN | 0.157049 | 0.457013 | 0.438179 | 0.001647 | 0.001553 | 0.001848 |
| mp_quote_trait.test | RUN | 0.162729 | 0.784632 | 0.555742 | 0.001816 | 0.001495 | 0.001995 |
| mp_cond.test | RUN | 0.157433 | 0.478544 | 0.481902 | 0.001812 | 0.001363 | 0.001932 |
| mp_cond_sf.test | RUN | 0.148868 | 0.422618 | 0.451881 | 0.001696 | 0.001554 | 0.001564 |
| mp_not_fn.test | RUN | 0.148882 | 0.427975 | 0.447843 | 0.001604 | 0.001774 | 0.001739 |
| mp_eval_if_not.test | RUN | 0.153543 | 0.613062 | 0.511700 | 0.001711 | 0.001860 | 0.001786 |
| mp_eval_or.test | RUN | 0.147204 | 0.334587 | 0.482625 | 0.001560 | 0.001822 | 0.001867 |
| mp_compose.test | RUN | 0.162091 | 0.998957 | 0.605549 | 0.001743 | 0.001576 | 0.001474 |
| mp_valid_and_true.test | RUN | 0.149231 | 0.522462 | 0.485996 | 0.001577 | 0.001855 | 0.001542 |
| mp_compose_sf.test | COMPILE | 0.035951 | 0.061073 | 0.108289 | — | — | — |
| integer_sequence.test | RUN | 0.174029 | 0.986793 | 0.683812 | 0.001455 | 0.001715 | 0.001589 |
| tuple_for_each.test | RUN | 0.152101 | 0.364418 | 0.453489 | 0.001525 | 0.001405 | 0.001764 |
| tuple_for_each_cx.test | COMPILE | 0.029702 | 0.055625 | 0.083234 | — | — | — |
| tuple_apply.test | RUN | 0.154574 | 0.378137 | 0.497114 | 0.001762 | 0.001756 | 0.001638 |
| tuple_apply_cx.test | COMPILE | 0.040249 | 0.070108 | 0.118151 | — | — | — |
| construct_from_tuple.test | RUN | 0.156483 | 0.389704 | 0.461849 | 0.001770 | 0.001841 | 0.001342 |
| construct_from_tuple_cx.test | COMPILE | 0.041101 | 0.070988 | 0.116576 | — | — | — |
| tuple_transform.test | RUN | 0.245834 | 0.802739 | 0.919779 | 0.001879 | 0.001845 | 0.001678 |
| tuple_transform_2.test | RUN | 0.217142 | 0.577048 | 0.851193 | 0.001977 | 0.001458 | 0.001737 |
| tuple_transform_cx.test | COMPILE | 0.037171 | 0.072639 | 0.100270 | — | — | — |
| mp_set_contains.test | RUN | 0.153832 | 0.524368 | 0.468309 | 0.001836 | 0.001843 | 0.001456 |
| mp_set_push_back.test | RUN | 0.199138 | 1.561347 | 0.805493 | 0.001926 | 0.001757 | 0.001792 |
| mp_set_push_front.test | RUN | 0.260306 | 1.898259 | 0.976942 | 0.001686 | 0.001577 | 0.001637 |
| mp_is_set.test | RUN | 0.157407 | 0.515937 | 0.502423 | 0.001742 | 0.001845 | 0.001854 |
| mp_set_union.test | RUN | 0.186181 | 1.346443 | 0.794023 | 0.001774 | 0.001850 | 0.001852 |
| mp_set_union_sf.test | RUN | 0.150782 | 0.408363 | 0.461183 | 0.001929 | 0.001794 | 0.001790 |
| mp_set_difference.test | RUN | 0.175261 | 1.077239 | 0.674445 | 0.001542 | 0.001917 | 0.001572 |
| mp_set_difference_sf.test | RUN | 0.143437 | 0.436691 | 0.466739 | 0.001836 | 0.001711 | 0.001811 |
| mp_set_intersection.test | RUN | 0.174830 | 1.101670 | 0.626833 | 0.001862 | 0.001994 | 0.001741 |
| mp_set_intersection_sf.test | RUN | 0.153144 | 0.464541 | 0.435683 | 0.001918 | 0.001961 | 0.001738 |
| mp_all.test | RUN | 0.150740 | 0.550410 | 0.475795 | 0.001635 | 0.002001 | 0.001772 |
| mp_all_2.test | RUN | 0.467402 | 1.207622 | 1.088133 | 0.001915 | 0.001944 | 0.001756 |
| mp_and.test | RUN | 0.155407 | 0.551645 | 0.468876 | 0.002334 | 0.001854 | 0.001742 |
| mp_any.test | RUN | 0.157142 | 0.532837 | 0.485038 | 0.001952 | 0.001776 | 0.001693 |
| mp_any_2.test | RUN | 0.476888 | 1.227010 | 1.085340 | 0.001668 | 0.001922 | 0.001816 |
| mp_or.test | RUN | 0.157343 | 0.546996 | 0.458694 | 0.001818 | 0.001926 | 0.001860 |
| mp_same.test | RUN | 0.325556 | 0.968677 | 0.738465 | 0.001617 | 0.001718 | 0.001813 |
| mp_plus.test | RUN | 0.157109 | 0.671037 | 0.505374 | 0.001755 | 0.001524 | 0.001562 |
| mp_less.test | RUN | 0.160670 | 0.523322 | 0.457803 | 0.001842 | 0.001570 | 0.001919 |
| mp_min.test | RUN | 0.155268 | 0.479832 | 0.464582 | 0.001691 | 0.001804 | 0.001735 |
| mp_max.test | RUN | 0.156456 | 0.526079 | 0.479484 | 0.001701 | 0.001534 | 0.001824 |
| mp_similar.test | RUN | 0.152311 | 0.519704 | 0.468848 | 0.001899 | 0.001509 | 0.001776 |
| mp_map_find.test | RUN | 0.174511 | 0.952197 | 0.604224 | 0.001813 | 0.001862 | 0.001698 |
| mp_map_find_2.test | RUN | 0.164310 | 0.388014 | 0.542972 | 0.001387 | 0.001812 | 0.001665 |
| mp_map_find_3.test | RUN | 0.164827 | 0.365735 | 0.517790 | 0.001879 | 0.001776 | 0.001566 |
| mp_map_find_4.test | RUN | 0.150628 | 0.344497 | 0.490805 | 0.001460 | 0.001744 | 0.001379 |
| mp_map_contains.test | RUN | 0.161125 | 0.548852 | 0.485660 | 0.001883 | 0.001934 | 0.001790 |
| mp_map_insert.test | RUN | 0.199395 | 1.818055 | 0.884906 | 0.001823 | 0.001877 | 0.001633 |
| mp_map_replace.test | RUN | 0.271510 | 2.050553 | 1.041665 | 0.001686 | 0.001885 | 0.001561 |
| mp_map_erase.test | RUN | 0.200523 | 1.548335 | 0.852511 | 0.001404 | 0.001841 | 0.001606 |
| mp_map_update.test | RUN | 0.178045 | 1.018480 | 0.673218 | 0.001947 | 0.001820 | 0.001798 |
| mp_map_update_q.test | RUN | 0.177011 | 1.004307 | 0.656257 | 0.001776 | 0.001941 | 0.001640 |
| mp_map_keys.test | RUN | 0.171812 | 0.907835 | 0.632072 | 0.001494 | 0.002014 | 0.001408 |
| mp_is_map.test | RUN | 0.162638 | 0.540754 | 0.519762 | 0.001349 | 0.001815 | 0.001715 |
| mp_bind.test | RUN | 0.193527 | 1.675378 | 0.764137 | 0.001830 | 0.001826 | 0.001856 |
| mp_bind_q.test | RUN | 0.168651 | 1.029323 | 0.579991 | 0.001960 | 0.001816 | 0.001465 |
| mp_bind_front.test | RUN | 0.164249 | 1.144638 | 0.585051 | 0.001974 | 0.001812 | 0.001786 |
| mp_bind_back.test | RUN | 0.174694 | 1.141508 | 0.585663 | 0.001590 | 0.001544 | 0.001583 |
| mp_lambda.test | RUN | 0.410637 | 3.374160 | 1.630658 | 0.001526 | 0.001531 | 0.001682 |
| mpl.test | RUN | 0.331622 | 0.851441 | 1.250013 | 0.001918 | 0.001559 | 0.001581 |
| mpl_list.test | RUN | 0.191235 | 0.657565 | 0.574940 | 0.001853 | 0.001810 | 0.001598 |
| mpl_tuple.test | RUN | 0.200155 | 0.676932 | 0.566593 | 0.001618 | 0.001572 | 0.001535 |
| version.test | RUN | 0.096431 | 0.233345 | 0.290992 | 0.001908 | 0.001660 | 0.001652 |
| mp11_version.test | RUN | 0.120403 | 0.265910 | 0.347551 | 0.001576 | 0.001674 | 0.001972 |
| list_version.test | RUN | 0.104915 | 0.252936 | 0.293240 | 0.001477 | 0.001456 | 0.001578 |
| algorithm_version.test | RUN | 0.116310 | 0.264921 | 0.306629 | 0.001962 | 0.001855 | 0.001413 |
| integral_version.test | RUN | 0.099319 | 0.227956 | 0.277697 | 0.001798 | 0.001451 | 0.001283 |
| utility_version.test | RUN | 0.099816 | 0.231993 | 0.284015 | 0.001601 | 0.001594 | 0.001926 |
| function_version.test | RUN | 0.106598 | 0.244610 | 0.300447 | 0.001662 | 0.001819 | 0.001657 |
| map_version.test | RUN | 0.122447 | 0.270501 | 0.316307 | 0.001878 | 0.001444 | 0.001480 |
| set_version.test | RUN | 0.109125 | 0.246585 | 0.290770 | 0.001634 | 0.001620 | 0.001484 |
| bind_version.test | RUN | 0.117419 | 0.257646 | 0.310385 | 0.001610 | 0.001551 | 0.001770 |
| integer_sequence_version.test | RUN | 0.101434 | 0.247102 | 0.297429 | 0.001570 | 0.001784 | 0.001464 |
| tuple_version.test | RUN | 0.115901 | 0.261868 | 0.248787 | 0.001459 | 0.001712 | 0.001190 |
| mpl_version.test | RUN | 0.081921 | 0.188029 | 0.287852 | 0.001409 | 0.001426 | 0.001324 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999×† | 1.019×, 0.980× | 1.078× |
| clang | 1.084× | 1.084×, 1.084× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000931s | 0.000886s | 0.000927s | byte equality observed |
| bind_version.test | 10 | 0.000909s | 0.000890s | 0.000897s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000894s | 0.000897s | 0.000907s | byte equality observed |
| function_version.test | 10 | 0.000892s | 0.000892s | 0.000918s | byte equality observed |
| integer_sequence.test | 10 | 0.000872s | 0.000953s | 0.000903s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000888s | 0.000965s | 0.000915s | byte equality observed |
| integral.test | 10 | 0.000921s | 0.000956s | 0.000908s | byte equality observed |
| integral_version.test | 10 | 0.000912s | 0.000931s | 0.000930s | byte equality observed |
| list_version.test | 10 | 0.000921s | 0.000942s | 0.000915s | byte equality observed |
| map_version.test | 10 | 0.000924s | 0.000956s | 0.000931s | byte equality observed |
| mp11_version.test | 10 | 0.000935s | 0.000942s | 0.000925s | byte equality observed |
| mp_all.test | 10 | 0.000942s | 0.000964s | 0.000902s | byte equality observed |
| mp_all_2.test | 10 | 0.000938s | 0.000984s | 0.000914s | byte equality observed |
| mp_all_of.test | 10 | 0.000933s | 0.000968s | 0.000914s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000940s | 0.000948s | 0.000911s | byte equality observed |
| mp_and.test | 10 | 0.000952s | 0.000950s | 0.000902s | byte equality observed |
| mp_any.test | 10 | 0.000914s | 0.000951s | 0.000914s | byte equality observed |
| mp_any_2.test | 10 | 0.000916s | 0.000944s | 0.000922s | byte equality observed |
| mp_any_of.test | 10 | 0.000930s | 0.000954s | 0.000943s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000960s | 0.000931s | 0.000923s | byte equality observed |
| mp_append.test | 10 | 0.000935s | 0.000961s | 0.000919s | byte equality observed |
| mp_append_2.test | 10 | 0.000979s | 0.000959s | 0.000923s | byte equality observed |
| mp_append_3.test | 10 | 0.000436s | 0.000448s | 0.000872s | byte equality observed |
| mp_append_sf.test | 10 | 0.000945s | 0.000933s | 0.000931s | byte equality observed |
| mp_apply_q.test | 10 | 0.000927s | 0.000950s | 0.000916s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000934s | 0.000966s | 0.000914s | byte equality observed |
| mp_assign.test | 10 | 0.000944s | 0.000939s | 0.000907s | byte equality observed |
| mp_assign_2.test | 10 | 0.000446s | 0.000431s | 0.000903s | byte equality observed |
| mp_at.test | 10 | 0.000952s | 0.000958s | 0.000907s | byte equality observed |
| mp_at_2.test | 10 | 0.000448s | 0.000434s | 0.000897s | byte equality observed |
| mp_at_sf.test | 10 | 0.000937s | 0.000919s | 0.000903s | byte equality observed |
| mp_back.test | 10 | 0.000932s | 0.000957s | 0.000911s | byte equality observed |
| mp_back_2.test | 10 | 0.000452s | 0.000452s | 0.000888s | byte equality observed |
| mp_bind.test | 10 | 0.000940s | 0.000974s | 0.000906s | byte equality observed |
| mp_bind_back.test | 10 | 0.000933s | 0.000927s | 0.000912s | byte equality observed |
| mp_bind_front.test | 10 | 0.000920s | 0.000954s | 0.000906s | byte equality observed |
| mp_bind_q.test | 10 | 0.000950s | 0.000918s | 0.000917s | byte equality observed |
| mp_clear.test | 10 | 0.000943s | 0.000946s | 0.000896s | byte equality observed |
| mp_clear_2.test | 10 | 0.000442s | 0.000438s | 0.000883s | byte equality observed |
| mp_compose.test | 10 | 0.000922s | 0.000961s | 0.000908s | byte equality observed |
| mp_cond.test | 10 | 0.000933s | 0.000932s | 0.000931s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000932s | 0.000960s | 0.000912s | byte equality observed |
| mp_contains.test | 10 | 0.000932s | 0.000931s | 0.000886s | byte equality observed |
| mp_copy_if.test | 10 | 0.000936s | 0.000932s | 0.000921s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000942s | 0.000931s | 0.000914s | byte equality observed |
| mp_count.test | 10 | 0.000933s | 0.000923s | 0.000895s | byte equality observed |
| mp_count_if.test | 10 | 0.000927s | 0.000981s | 0.000907s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000939s | 0.000961s | 0.000915s | byte equality observed |
| mp_defer.test | 10 | 0.000955s | 0.000917s | 0.000908s | byte equality observed |
| mp_drop.test | 10 | 0.000938s | 0.000955s | 0.000894s | byte equality observed |
| mp_drop_2.test | 10 | 0.000438s | 0.000439s | 0.000890s | byte equality observed |
| mp_empty.test | 10 | 0.000943s | 0.000934s | 0.000894s | byte equality observed |
| mp_empty_2.test | 10 | 0.000440s | 0.000444s | 0.000889s | byte equality observed |
| mp_erase.test | 10 | 0.000960s | 0.000964s | 0.000917s | byte equality observed |
| mp_erase_2.test | 10 | 0.000440s | 0.000439s | 0.000889s | byte equality observed |
| mp_eval_if.test | 10 | 0.000941s | 0.000923s | 0.000923s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000945s | 0.000927s | 0.000923s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000925s | 0.000939s | 0.000935s | byte equality observed |
| mp_eval_or.test | 10 | 0.000927s | 0.000946s | 0.000934s | byte equality observed |
| mp_fill.test | 10 | 0.000950s | 0.000952s | 0.000911s | byte equality observed |
| mp_fill_2.test | 10 | 0.000436s | 0.000447s | 0.000891s | byte equality observed |
| mp_filter.test | 10 | 0.000921s | 0.000953s | 0.000914s | byte equality observed |
| mp_find.test | 10 | 0.000915s | 0.000935s | 0.000896s | byte equality observed |
| mp_find_if.test | 10 | 0.000925s | 0.000939s | 0.000909s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000917s | 0.000962s | 0.000911s | byte equality observed |
| mp_flatten.test | 10 | 0.000929s | 0.000972s | 0.000919s | byte equality observed |
| mp_fold.test | 10 | 0.000944s | 0.000959s | 0.000926s | byte equality observed |
| mp_fold_q.test | 10 | 0.000900s | 0.000971s | 0.000955s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000921s | 0.000995s | 0.000955s | byte equality observed |
| mp_for_each.test | 10 | 0.000923s | 0.000932s | 0.000940s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000920s | 0.000947s | 0.000958s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000915s | 0.000949s | 0.000967s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000910s | 0.000942s | 0.000951s | byte equality observed |
| mp_front.test | 10 | 0.000935s | 0.000961s | 0.000917s | byte equality observed |
| mp_front_2.test | 10 | 0.000444s | 0.000454s | 0.000892s | byte equality observed |
| mp_identity.test | 10 | 0.000932s | 0.000932s | 0.000915s | byte equality observed |
| mp_if.test | 10 | 0.000936s | 0.000958s | 0.000918s | byte equality observed |
| mp_if_sf.test | 10 | 0.000904s | 0.000934s | 0.000916s | byte equality observed |
| mp_inherit.test | 10 | 0.000910s | 0.000944s | 0.000919s | byte equality observed |
| mp_insert.test | 10 | 0.000954s | 0.000980s | 0.000914s | byte equality observed |
| mp_insert_2.test | 10 | 0.000436s | 0.000446s | 0.000906s | byte equality observed |
| mp_intersperse.test | 10 | 0.000925s | 0.000973s | 0.000896s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000918s | 0.000974s | 0.000920s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000944s | 0.000968s | 0.000902s | byte equality observed |
| mp_iota.test | 10 | 0.000931s | 0.000984s | 0.000892s | byte equality observed |
| mp_iota_2.test | 10 | 0.000926s | 0.000962s | 0.000926s | byte equality observed |
| mp_is_list.test | 10 | 0.000911s | 0.000967s | 0.000947s | byte equality observed |
| mp_is_map.test | 10 | 0.000933s | 0.000930s | 0.000904s | byte equality observed |
| mp_is_set.test | 10 | 0.000908s | 0.000977s | 0.000907s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000924s | 0.000946s | 0.000900s | byte equality observed |
| mp_iterate.test | 10 | 0.000920s | 0.000929s | 0.000912s | byte equality observed |
| mp_join.test | 10 | 0.000948s | 0.000966s | 0.000926s | byte equality observed |
| mp_lambda.test | 10 | 0.000958s | 0.000972s | 0.000954s | byte equality observed |
| mp_less.test | 10 | 0.000932s | 0.000961s | 0.000921s | byte equality observed |
| mp_list_c.test | 10 | 0.000926s | 0.000974s | 0.000900s | byte equality observed |
| mp_list_v.test | 10 | 0.000444s | 0.000463s | 0.000896s | byte equality observed |
| mp_map_contains.test | 10 | 0.000942s | 0.000957s | 0.000901s | byte equality observed |
| mp_map_erase.test | 10 | 0.000926s | 0.000944s | 0.000929s | byte equality observed |
| mp_map_find.test | 10 | 0.000917s | 0.000961s | 0.000921s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000920s | 0.000957s | 0.000929s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000947s | 0.000942s | 0.000954s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000941s | 0.000977s | 0.000891s | byte equality observed |
| mp_map_insert.test | 10 | 0.000940s | 0.001018s | 0.000940s | byte equality observed |
| mp_map_keys.test | 10 | 0.000947s | 0.000979s | 0.000919s | byte equality observed |
| mp_map_replace.test | 10 | 0.000966s | 0.000969s | 0.000917s | byte equality observed |
| mp_map_update.test | 10 | 0.000931s | 0.000972s | 0.000908s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000951s | 0.000989s | 0.000916s | byte equality observed |
| mp_max.test | 10 | 0.000939s | 0.000963s | 0.000927s | byte equality observed |
| mp_max_element.test | 10 | 0.000972s | 0.000990s | 0.000906s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000443s | 0.000459s | 0.000901s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000938s | 0.000991s | 0.000927s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000445s | 0.000458s | 0.000881s | byte equality observed |
| mp_min.test | 10 | 0.000913s | 0.000958s | 0.000921s | byte equality observed |
| mp_min_element.test | 10 | 0.000922s | 0.000955s | 0.000913s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000441s | 0.000451s | 0.000896s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000937s | 0.000979s | 0.000919s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000442s | 0.000450s | 0.000892s | byte equality observed |
| mp_none_of.test | 10 | 0.000931s | 0.000966s | 0.000898s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000959s | 0.000962s | 0.000929s | byte equality observed |
| mp_not_fn.test | 10 | 0.000954s | 0.000950s | 0.000887s | byte equality observed |
| mp_nth_element.test | 10 | 0.000929s | 0.000993s | 0.000886s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000933s | 0.000996s | 0.000915s | byte equality observed |
| mp_or.test | 10 | 0.000922s | 0.000957s | 0.000920s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000918s | 0.000942s | 0.000918s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000941s | 0.000953s | 0.000920s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000949s | 0.000931s | 0.000916s | byte equality observed |
| mp_partition.test | 10 | 0.000955s | 0.000964s | 0.000915s | byte equality observed |
| mp_partition_q.test | 10 | 0.000948s | 0.000949s | 0.000905s | byte equality observed |
| mp_plus.test | 10 | 0.000939s | 0.000955s | 0.000921s | byte equality observed |
| mp_pop_back.test | 10 | 0.000983s | 0.001012s | 0.000908s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000438s | 0.000465s | 0.000912s | byte equality observed |
| mp_pop_front.test | 10 | 0.000954s | 0.000974s | 0.000935s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000445s | 0.000450s | 0.000917s | byte equality observed |
| mp_power_set.test | 10 | 0.000940s | 0.000971s | 0.000921s | byte equality observed |
| mp_product.test | 10 | 0.000937s | 0.000967s | 0.000944s | byte equality observed |
| mp_push_back.test | 10 | 0.000972s | 0.000990s | 0.000920s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000455s | 0.000463s | 0.000896s | byte equality observed |
| mp_push_front.test | 10 | 0.000951s | 0.000987s | 0.000924s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000440s | 0.000448s | 0.000909s | byte equality observed |
| mp_quote.test | 10 | 0.000923s | 0.000978s | 0.000917s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000940s | 0.000977s | 0.000926s | byte equality observed |
| mp_remove.test | 10 | 0.000932s | 0.000961s | 0.000912s | byte equality observed |
| mp_remove_if.test | 10 | 0.000927s | 0.000972s | 0.000929s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000943s | 0.001000s | 0.000930s | byte equality observed |
| mp_rename.test | 10 | 0.000954s | 0.000980s | 0.000912s | byte equality observed |
| mp_rename_2.test | 10 | 0.000449s | 0.000464s | 0.000890s | byte equality observed |
| mp_rename_v.test | 10 | 0.000455s | 0.000450s | 0.000891s | byte equality observed |
| mp_repeat.test | 10 | 0.001040s | 0.001103s | 0.000905s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000451s | 0.000447s | 0.000897s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000966s | 0.001019s | 0.000931s | byte equality observed |
| mp_replace.test | 10 | 0.000949s | 0.000972s | 0.000938s | byte equality observed |
| mp_replace_at.test | 10 | 0.000953s | 0.000949s | 0.000906s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000947s | 0.000953s | 0.000924s | byte equality observed |
| mp_replace_front.test | 10 | 0.000955s | 0.000982s | 0.000918s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000457s | 0.000464s | 0.000898s | byte equality observed |
| mp_replace_if.test | 10 | 0.000956s | 0.000964s | 0.000940s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000940s | 0.000953s | 0.000913s | byte equality observed |
| mp_replace_second.test | 10 | 0.000957s | 0.000980s | 0.000934s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000453s | 0.000454s | 0.000920s | byte equality observed |
| mp_replace_third.test | 10 | 0.000967s | 0.000996s | 0.001000s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000453s | 0.000465s | 0.000978s | byte equality observed |
| mp_reverse.test | 10 | 0.000976s | 0.000981s | 0.000933s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000967s | 0.000964s | 0.000927s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000933s | 0.000960s | 0.000961s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000946s | 0.000945s | 0.000935s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000941s | 0.000959s | 0.000947s | byte equality observed |
| mp_same.test | 10 | 0.000936s | 0.000981s | 0.000946s | byte equality observed |
| mp_second.test | 10 | 0.000939s | 0.000973s | 0.000944s | byte equality observed |
| mp_second_2.test | 10 | 0.000455s | 0.000441s | 0.000928s | byte equality observed |
| mp_set_contains.test | 10 | 0.000939s | 0.000954s | 0.000951s | byte equality observed |
| mp_set_difference.test | 10 | 0.000948s | 0.000968s | 0.000946s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000918s | 0.000938s | 0.000928s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000918s | 0.000959s | 0.000906s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000958s | 0.000927s | 0.000921s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000928s | 0.000975s | 0.000918s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000967s | 0.000944s | 0.000907s | byte equality observed |
| mp_set_union.test | 10 | 0.000934s | 0.000973s | 0.000925s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000940s | 0.000967s | 0.000906s | byte equality observed |
| mp_similar.test | 10 | 0.000920s | 0.000936s | 0.000913s | byte equality observed |
| mp_size.test | 10 | 0.000974s | 0.000961s | 0.000910s | byte equality observed |
| mp_size_2.test | 10 | 0.000455s | 0.000435s | 0.000901s | byte equality observed |
| mp_slice.test | 10 | 0.000968s | 0.000975s | 0.000930s | byte equality observed |
| mp_slice_2.test | 10 | 0.000447s | 0.000451s | 0.000896s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000971s | 0.000961s | 0.000926s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000974s | 0.000937s | 0.000920s | byte equality observed |
| mp_sort.test | 10 | 0.000929s | 0.000950s | 0.000914s | byte equality observed |
| mp_sort_q.test | 10 | 0.000922s | 0.000963s | 0.000931s | byte equality observed |
| mp_split.test | 10 | 0.000957s | 0.000949s | 0.000912s | byte equality observed |
| mp_starts_with.test | 10 | 0.000955s | 0.000917s | 0.000912s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000943s | 0.000954s | 0.000918s | byte equality observed |
| mp_take.test | 10 | 0.000948s | 0.000964s | 0.000908s | byte equality observed |
| mp_take_2.test | 10 | 0.000449s | 0.000460s | 0.000897s | byte equality observed |
| mp_third.test | 10 | 0.000940s | 0.000947s | 0.000924s | byte equality observed |
| mp_third_2.test | 10 | 0.000449s | 0.000441s | 0.000886s | byte equality observed |
| mp_transform.test | 10 | 0.000966s | 0.000972s | 0.000917s | byte equality observed |
| mp_transform_2.test | 10 | 0.000917s | 0.000908s | 0.000897s | byte equality observed |
| mp_transform_front.test | 10 | 0.000961s | 0.000956s | 0.000916s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000450s | 0.000447s | 0.000880s | byte equality observed |
| mp_transform_if.test | 10 | 0.000939s | 0.000947s | 0.000933s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000938s | 0.000944s | 0.000912s | byte equality observed |
| mp_transform_q.test | 10 | 0.000960s | 0.000939s | 0.000910s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000942s | 0.000956s | 0.000912s | byte equality observed |
| mp_transform_second.test | 10 | 0.000943s | 0.000965s | 0.000909s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000447s | 0.000439s | 0.000893s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000964s | 0.000964s | 0.000948s | byte equality observed |
| mp_transform_third.test | 10 | 0.000932s | 0.000954s | 0.000922s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000446s | 0.000449s | 0.000897s | byte equality observed |
| mp_unique.test | 10 | 0.000953s | 0.000965s | 0.000912s | byte equality observed |
| mp_unique_if.test | 10 | 0.000964s | 0.000951s | 0.000907s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000958s | 0.000972s | 0.000920s | byte equality observed |
| mp_valid.test | 10 | 0.000927s | 0.000967s | 0.000922s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000933s | 0.000962s | 0.000908s | byte equality observed |
| mp_value.test | 10 | 0.000453s | 0.000439s | 0.000885s | byte equality observed |
| mp_with_index.test | 10 | 0.001388s | 0.001426s | 0.001216s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000442s | 0.000449s | 0.000896s | byte equality observed |
| mpl.test | 10 | 0.000941s | 0.000922s | 0.000916s | byte equality observed |
| mpl_list.test | 10 | 0.000956s | 0.000921s | 0.000923s | byte equality observed |
| mpl_tuple.test | 10 | 0.000937s | 0.000991s | 0.000912s | byte equality observed |
| mpl_version.test | 10 | 0.000954s | 0.000949s | 0.000939s | byte equality observed |
| set_version.test | 10 | 0.000950s | 0.000943s | 0.000915s | byte equality observed |
| tuple_apply.test | 10 | 0.000954s | 0.000940s | 0.000950s | byte equality observed |
| tuple_for_each.test | 10 | 0.000953s | 0.000931s | 0.000918s | byte equality observed |
| tuple_transform.test | 10 | 0.000936s | 0.000994s | 0.000909s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000937s | 0.000949s | 0.000915s | byte equality observed |
| tuple_version.test | 10 | 0.000934s | 0.000949s | 0.000891s | byte equality observed |
| utility_version.test | 10 | 0.000935s | 0.000959s | 0.000908s | byte equality observed |
| version.test | 10 | 0.000956s | 0.000945s | 0.000890s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
