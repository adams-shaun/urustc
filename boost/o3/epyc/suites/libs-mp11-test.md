# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.048856 | 0.099141 | 0.181611 | — | — | — |
| complex_h.test | COMPILE | 0.197907 | 0.424437 | 0.678228 | — | — | — |
| mp_size.test | RUN | 0.240409 | 1.301178 | 0.943655 | 0.001852 | 0.001890 | 0.001950 |
| mp_size_2.test | RUN | 0.020282 | 0.046512 | 0.074835 | 0.000889 | 0.000796 | 0.001922 |
| mp_empty.test | RUN | 0.224963 | 0.798353 | 0.875920 | 0.001805 | 0.002200 | 0.001964 |
| mp_empty_2.test | RUN | 0.020593 | 0.049461 | 0.077752 | 0.000762 | 0.000751 | 0.001942 |
| mp_assign.test | RUN | 0.244915 | 1.651925 | 1.092332 | 0.001848 | 0.002037 | 0.002015 |
| mp_assign_2.test | RUN | 0.020795 | 0.050896 | 0.079442 | 0.000845 | 0.000865 | 0.001934 |
| mp_clear.test | RUN | 0.221174 | 0.732437 | 0.789806 | 0.001858 | 0.001978 | 0.001998 |
| mp_clear_2.test | RUN | 0.020433 | 0.049652 | 0.080258 | 0.000832 | 0.000690 | 0.001881 |
| mp_front.test | RUN | 0.233795 | 1.156543 | 0.927717 | 0.001811 | 0.001974 | 0.001545 |
| mp_front_2.test | RUN | 0.019574 | 0.047350 | 0.081954 | 0.000677 | 0.000825 | 0.001802 |
| mp_pop_front.test | RUN | 0.237917 | 1.226172 | 0.991697 | 0.001450 | 0.002006 | 0.001871 |
| mp_pop_front_2.test | RUN | 0.020880 | 0.049218 | 0.080124 | 0.000746 | 0.000841 | 0.001666 |
| mp_second.test | RUN | 0.226147 | 0.762769 | 0.929749 | 0.001720 | 0.001908 | 0.001812 |
| mp_second_2.test | RUN | 0.018637 | 0.049633 | 0.069867 | 0.000784 | 0.000911 | 0.001935 |
| mp_third.test | RUN | 0.223267 | 0.730520 | 0.824722 | 0.001804 | 0.002046 | 0.001890 |
| mp_third_2.test | RUN | 0.021608 | 0.045026 | 0.079712 | 0.000777 | 0.000812 | 0.001966 |
| mp_push_front.test | RUN | 0.285171 | 2.535741 | 1.510672 | 0.001860 | 0.001872 | 0.001933 |
| mp_push_front_2.test | RUN | 0.018813 | 0.046660 | 0.079476 | 0.000631 | 0.000820 | 0.001593 |
| mp_push_back.test | RUN | 0.291801 | 2.557362 | 1.500637 | 0.001781 | 0.001934 | 0.002078 |
| mp_push_back_2.test | RUN | 0.021075 | 0.050871 | 0.072091 | 0.000773 | 0.000863 | 0.001950 |
| mp_rename.test | RUN | 0.272465 | 2.340651 | 1.266131 | 0.001874 | 0.001919 | 0.001992 |
| mp_rename_2.test | RUN | 0.021607 | 0.048329 | 0.078799 | 0.000692 | 0.000891 | 0.002018 |
| mp_append.test | RUN | 0.287223 | 2.637697 | 1.385387 | 0.001932 | 0.002058 | 0.002097 |
| mp_append_2.test | RUN | 0.645347 | 5.820942 | 1.827883 | 0.001773 | 0.002055 | 0.001951 |
| mp_append_3.test | RUN | 0.020719 | 0.050306 | 0.076490 | 0.000862 | 0.000871 | 0.001986 |
| mp_append_sf.test | RUN | 0.223157 | 0.689728 | 0.833723 | 0.001747 | 0.001920 | 0.001881 |
| mp_replace_front.test | RUN | 0.264306 | 1.876435 | 1.096107 | 0.001736 | 0.001744 | 0.001841 |
| mp_replace_front_2.test | RUN | 0.020551 | 0.048505 | 0.080807 | 0.000704 | 0.000780 | 0.001760 |
| mp_replace_second.test | RUN | 0.254783 | 1.202969 | 1.082651 | 0.002038 | 0.001877 | 0.002048 |
| mp_replace_second_2.test | RUN | 0.021147 | 0.048066 | 0.077602 | 0.000693 | 0.000817 | 0.001723 |
| mp_replace_third.test | RUN | 0.244346 | 0.999952 | 1.008899 | 0.001764 | 0.001870 | 0.001974 |
| mp_replace_third_2.test | RUN | 0.020647 | 0.047012 | 0.080719 | 0.000717 | 0.000691 | 0.001932 |
| mp_apply_q.test | RUN | 0.276138 | 2.309596 | 1.308471 | 0.001836 | 0.001862 | 0.002054 |
| mp_apply_q_sf.test | RUN | 0.219136 | 0.676446 | 0.796085 | 0.001781 | 0.001830 | 0.001926 |
| mp_is_list.test | RUN | 0.234387 | 0.817018 | 0.870204 | 0.001894 | 0.001935 | 0.001842 |
| mp_list_c.test | RUN | 0.239407 | 0.958652 | 0.962259 | 0.001828 | 0.001969 | 0.001972 |
| mp_transform_front.test | RUN | 0.269590 | 1.882381 | 1.159983 | 0.001848 | 0.001847 | 0.001746 |
| mp_transform_front_2.test | RUN | 0.019843 | 0.047886 | 0.070455 | 0.000724 | 0.000799 | 0.001859 |
| mp_transform_second.test | RUN | 0.246662 | 1.632621 | 1.005767 | 0.001926 | 0.001770 | 0.001710 |
| mp_transform_second_2.test | RUN | 0.021691 | 0.046929 | 0.081403 | 0.000708 | 0.000828 | 0.001743 |
| mp_transform_third.test | RUN | 0.231473 | 1.211480 | 0.924713 | 0.001616 | 0.001974 | 0.001974 |
| mp_transform_third_2.test | RUN | 0.019810 | 0.049391 | 0.080425 | 0.000859 | 0.000765 | 0.002019 |
| mp_list_v.test | RUN | 0.021072 | 0.047523 | 0.080118 | 0.000690 | 0.000694 | 0.001786 |
| mp_rename_v.test | RUN | 0.021022 | 0.048187 | 0.073954 | 0.000828 | 0.000841 | 0.001401 |
| mp_is_value_list.test | RUN | 0.223307 | 0.509661 | 0.843425 | 0.001834 | 0.001712 | 0.001901 |
| mp_transform.test | RUN | 0.515650 | 3.887538 | 2.366851 | 0.001806 | 0.001723 | 0.002042 |
| mp_transform_2.test | RUN | 0.200112 | 0.463204 | 0.749987 | 0.001762 | 0.001975 | 0.002065 |
| mp_transform_q.test | RUN | 0.528238 | 3.695390 | 2.235821 | 0.002100 | 0.002028 | 0.002058 |
| mp_transform_q_2.test | RUN | 0.530644 | 1.211186 | 2.871137 | 0.002006 | 0.001742 | 0.001961 |
| mp_transform_sf.test | RUN | 0.234289 | 0.708611 | 0.910079 | 0.001769 | 0.001818 | 0.001990 |
| mp_transform_if.test | RUN | 0.286153 | 1.883806 | 1.267875 | 0.001838 | 0.001771 | 0.002016 |
| mp_transform_if_q.test | RUN | 0.284785 | 1.898102 | 1.306112 | 0.001870 | 0.001856 | 0.001466 |
| mp_filter.test | RUN | 0.259106 | 1.129976 | 1.017895 | 0.001744 | 0.001870 | 0.001904 |
| mp_fill.test | RUN | 0.234051 | 0.860159 | 0.949454 | 0.002043 | 0.001847 | 0.002016 |
| mp_fill_2.test | RUN | 0.037822 | 0.079078 | 0.136812 | 0.000816 | 0.000962 | 0.001971 |
| mp_count.test | RUN | 0.479426 | 2.039477 | 1.427424 | 0.001736 | 0.001490 | 0.001679 |
| mp_count_if.test | RUN | 0.494756 | 2.050902 | 1.652470 | 0.001188 | 0.001758 | 0.001986 |
| mp_count_if_q.test | RUN | 0.248417 | 1.326271 | 0.911422 | 0.001846 | 0.001730 | 0.001717 |
| mp_contains.test | RUN | 0.232634 | 0.818235 | 0.841708 | 0.001770 | 0.001770 | 0.001920 |
| mp_starts_with.test | RUN | 0.231595 | 0.844294 | 0.894028 | 0.001889 | 0.001846 | 0.001592 |
| mp_starts_with_sf.test | RUN | 0.233087 | 0.709807 | 0.815593 | 0.001805 | 0.002109 | 0.002039 |
| mp_repeat.test | RUN | 0.312325 | 3.345342 | 1.643588 | 0.001909 | 0.002076 | 0.002006 |
| mp_repeat_2.test | RUN | 0.036791 | 0.073061 | 0.140214 | 0.000746 | 0.000889 | 0.002041 |
| mp_repeat_3.test | RUN | 0.295390 | 0.476621 | 0.817041 | 0.001916 | 0.002032 | 0.002094 |
| mp_product.test | RUN | 0.252000 | 2.060118 | 1.193503 | 0.001802 | 0.001944 | 0.001722 |
| mp_drop.test | RUN | 0.287732 | 2.517947 | 1.262423 | 0.001822 | 0.001798 | 0.001929 |
| mp_drop_2.test | RUN | 0.037598 | 0.079394 | 0.140509 | 0.000738 | 0.000926 | 0.002050 |
| mp_iota.test | RUN | 0.276928 | 2.147812 | 1.221824 | 0.001793 | 0.001858 | 0.002062 |
| mp_iota_2.test | RUN | 0.297050 | 2.607258 | 1.382850 | 0.001708 | 0.001910 | 0.002016 |
| mp_at.test | RUN | 0.242401 | 1.133010 | 0.987528 | 0.001626 | 0.001678 | 0.001980 |
| mp_at_2.test | RUN | 0.037028 | 0.070614 | 0.144200 | 0.000771 | 0.000714 | 0.001946 |
| mp_at_sf.test | RUN | 0.233048 | 0.705624 | 0.865863 | 0.001891 | 0.001798 | 0.001626 |
| mp_take.test | RUN | 0.369774 | 3.295899 | 1.631189 | 0.001794 | 0.001735 | 0.002004 |
| mp_take_2.test | RUN | 0.036704 | 0.077458 | 0.129971 | 0.000772 | 0.000870 | 0.001708 |
| mp_slice.test | RUN | 0.473467 | 3.321026 | 2.110901 | 0.001880 | 0.002006 | 0.002055 |
| mp_slice_2.test | RUN | 0.037299 | 0.075793 | 0.134280 | 0.000883 | 0.000863 | 0.001900 |
| mp_replace.test | RUN | 0.279569 | 1.709976 | 1.316404 | 0.001845 | 0.001878 | 0.002096 |
| mp_replace_if.test | RUN | 0.273485 | 1.496833 | 1.255663 | 0.002053 | 0.001920 | 0.002122 |
| mp_replace_if_q.test | RUN | 0.271733 | 1.535814 | 1.170647 | 0.001523 | 0.001907 | 0.001926 |
| mp_copy_if.test | RUN | 0.268382 | 2.163254 | 1.177646 | 0.001784 | 0.002004 | 0.002044 |
| mp_copy_if_q.test | RUN | 0.270672 | 2.191365 | 1.240494 | 0.002066 | 0.001865 | 0.001758 |
| mp_remove.test | RUN | 0.274111 | 1.430522 | 1.224488 | 0.001996 | 0.002090 | 0.001977 |
| mp_remove_if.test | RUN | 0.285816 | 2.267960 | 1.211210 | 0.001748 | 0.002400 | 0.001841 |
| mp_remove_if_q.test | RUN | 0.280101 | 2.240125 | 1.244862 | 0.001836 | 0.001940 | 0.001991 |
| mp_partition.test | RUN | 0.278623 | 2.103351 | 1.319944 | 0.002032 | 0.001400 | 0.001802 |
| mp_partition_q.test | RUN | 0.281584 | 2.097846 | 1.331537 | 0.001942 | 0.002008 | 0.002506 |
| mp_sort.test | RUN | 0.273495 | 1.517153 | 1.218393 | 0.001660 | 0.001935 | 0.002066 |
| mp_sort_q.test | RUN | 0.270087 | 1.526993 | 1.128510 | 0.001799 | 0.002014 | 0.002072 |
| mp_find.test | RUN | 0.266651 | 1.660519 | 1.037464 | 0.002016 | 0.001859 | 0.001932 |
| mp_find_if.test | RUN | 0.242191 | 1.518733 | 0.990372 | 0.001824 | 0.002138 | 0.001814 |
| mp_find_if_q.test | RUN | 0.288074 | 1.722215 | 1.221972 | 0.001741 | 0.001982 | 0.002174 |
| mp_reverse.test | RUN | 0.539876 | 4.368752 | 2.184651 | 0.002012 | 0.002207 | 0.002115 |
| mp_fold.test | RUN | 0.922169 | 3.372639 | 5.353879 | 0.001732 | 0.001938 | 0.001760 |
| mp_fold_q.test | RUN | 0.263708 | 1.526691 | 1.162277 | 0.001815 | 0.002110 | 0.001942 |
| mp_fold_q_sf.test | RUN | 0.244791 | 0.756672 | 0.920830 | 0.002034 | 0.002064 | 0.002006 |
| mp_reverse_fold.test | RUN | 0.466882 | 3.256079 | 1.587990 | 0.001956 | 0.002084 | 0.001882 |
| mp_reverse_fold_q.test | RUN | 0.264923 | 1.787934 | 1.213524 | 0.001884 | 0.001832 | 0.001572 |
| mp_unique.test | RUN | 0.261699 | 1.654306 | 1.152552 | 0.001689 | 0.002086 | 0.001539 |
| mp_unique_if.test | RUN | 0.504589 | 3.363102 | 1.819074 | 0.001649 | 0.002128 | 0.001736 |
| mp_unique_if_q.test | RUN | 0.440578 | 3.385692 | 1.507631 | 0.001729 | 0.001948 | 0.001922 |
| mp_all_of.test | RUN | 0.642054 | 1.844632 | 1.939207 | 0.002108 | 0.001884 | 0.001571 |
| mp_all_of_q.test | RUN | 0.227468 | 0.828428 | 0.908810 | 0.001804 | 0.002097 | 0.001886 |
| mp_any_of.test | RUN | 0.630324 | 1.911375 | 1.976484 | 0.001804 | 0.001959 | 0.002123 |
| mp_any_of_q.test | RUN | 0.238503 | 0.848359 | 0.884727 | 0.001908 | 0.001924 | 0.001784 |
| mp_none_of.test | RUN | 0.644830 | 1.924606 | 1.999172 | 0.001986 | 0.001955 | 0.002072 |
| mp_none_of_q.test | RUN | 0.221507 | 0.821542 | 0.828086 | 0.001912 | 0.001936 | 0.001469 |
| mp_replace_at.test | RUN | 0.265713 | 1.603458 | 1.231534 | 0.002006 | 0.001928 | 0.002088 |
| mp_replace_at_c.test | RUN | 0.274010 | 1.662855 | 1.334898 | 0.001963 | 0.001942 | 0.002132 |
| mp_for_each.test | RUN | 0.276112 | 1.251904 | 1.489384 | 0.002008 | 0.002018 | 0.002010 |
| mp_insert.test | RUN | 0.450906 | 3.310288 | 1.864065 | 0.001820 | 0.001912 | 0.001965 |
| mp_insert_2.test | RUN | 0.037629 | 0.076355 | 0.144003 | 0.000702 | 0.000718 | 0.002084 |
| mp_erase.test | RUN | 0.480388 | 3.499962 | 2.086526 | 0.001966 | 0.002018 | 0.002073 |
| mp_erase_2.test | RUN | 0.036128 | 0.077099 | 0.147063 | 0.000806 | 0.000975 | 0.001451 |
| mp_with_index.test | RUN | 0.676075 | 7.188606 | 4.906344 | 0.002524 | 0.002196 | 0.002330 |
| mp_with_index_cx.test | RUN | 0.004257 | 0.022564 | 0.031118 | 0.000838 | 0.000886 | 0.001935 |
| mp_from_sequence.test | RUN | 0.280098 | 1.890791 | 1.283659 | 0.001811 | 0.002006 | 0.001730 |
| mp_from_sequence_2.test | RUN | 0.292882 | 2.204700 | 1.334055 | 0.001798 | 0.001966 | 0.001980 |
| mp_from_sequence_3.test | RUN | 0.245204 | 0.987070 | 1.042196 | 0.001757 | 0.001994 | 0.001978 |
| mp_min_element.test | RUN | 0.245672 | 0.893090 | 0.909658 | 0.001802 | 0.001976 | 0.001814 |
| mp_min_element_2.test | RUN | 0.035159 | 0.077066 | 0.142482 | 0.000775 | 0.000886 | 0.002010 |
| mp_min_element_q.test | RUN | 0.241570 | 0.914807 | 0.874352 | 0.002028 | 0.001996 | 0.001748 |
| mp_min_element_q_2.test | RUN | 0.036542 | 0.075648 | 0.148561 | 0.000741 | 0.000868 | 0.001980 |
| mp_max_element.test | RUN | 0.240424 | 0.914444 | 0.913416 | 0.001705 | 0.002112 | 0.001829 |
| mp_max_element_2.test | RUN | 0.038719 | 0.073442 | 0.141355 | 0.000822 | 0.000868 | 0.001741 |
| mp_max_element_q.test | RUN | 0.241488 | 0.913848 | 0.931935 | 0.001982 | 0.002202 | 0.001947 |
| mp_max_element_q_2.test | RUN | 0.037518 | 0.078107 | 0.142230 | 0.000706 | 0.000919 | 0.001836 |
| mp_nth_element.test | RUN | 0.266932 | 1.257343 | 1.155704 | 0.001766 | 0.001856 | 0.001770 |
| mp_nth_element_q.test | RUN | 0.271370 | 1.269772 | 1.059822 | 0.001831 | 0.002054 | 0.001634 |
| mp_back.test | RUN | 0.255301 | 1.058879 | 1.065510 | 0.001718 | 0.001969 | 0.002043 |
| mp_back_2.test | RUN | 0.039248 | 0.077312 | 0.137305 | 0.000688 | 0.000746 | 0.001839 |
| mp_pop_back.test | RUN | 0.728523 | 6.726562 | 2.064613 | 0.002133 | 0.001944 | 0.001457 |
| mp_pop_back_2.test | RUN | 0.036074 | 0.079180 | 0.142978 | 0.000875 | 0.000717 | 0.001862 |
| mp_flatten.test | RUN | 0.305463 | 2.407636 | 1.528911 | 0.001799 | 0.001984 | 0.001938 |
| mp_rotate_left.test | RUN | 0.298731 | 2.595177 | 1.446039 | 0.001584 | 0.001896 | 0.001882 |
| mp_rotate_right.test | RUN | 0.298936 | 2.590807 | 1.474421 | 0.001809 | 0.001892 | 0.001995 |
| mp_power_set.test | RUN | 0.295577 | 2.526041 | 1.419575 | 0.001840 | 0.001994 | 0.001941 |
| mp_partial_sum.test | RUN | 0.421171 | 3.317010 | 1.639829 | 0.001710 | 0.002092 | 0.002147 |
| mp_iterate.test | RUN | 0.263227 | 1.039539 | 1.191939 | 0.002018 | 0.002048 | 0.001839 |
| mp_pairwise_fold.test | RUN | 0.295484 | 2.296469 | 1.475652 | 0.001873 | 0.002159 | 0.001972 |
| mp_pairwise_fold_q.test | RUN | 0.238230 | 0.696641 | 0.887296 | 0.001862 | 0.001918 | 0.002138 |
| mp_sliding_fold.test | RUN | 0.599743 | 4.342598 | 2.686849 | 0.001920 | 0.002059 | 0.001948 |
| mp_sliding_fold_q.test | RUN | 0.605555 | 4.328621 | 2.646842 | 0.001702 | 0.002072 | 0.002111 |
| mp_intersperse.test | RUN | 0.284536 | 1.685562 | 1.315345 | 0.001944 | 0.002057 | 0.001980 |
| mp_split.test | RUN | 0.415290 | 3.200733 | 1.776434 | 0.001976 | 0.002124 | 0.001525 |
| mp_join.test | RUN | 0.314854 | 2.646762 | 1.577803 | 0.001728 | 0.002130 | 0.002019 |
| integral.test | RUN | 0.249917 | 1.219815 | 0.989109 | 0.001802 | 0.002024 | 0.001917 |
| mp_value.test | RUN | 0.014692 | 0.041987 | 0.057904 | 0.000726 | 0.000752 | 0.001736 |
| mp_identity.test | RUN | 0.240883 | 1.090481 | 0.932227 | 0.001878 | 0.001710 | 0.002004 |
| mp_inherit.test | RUN | 0.233307 | 0.796038 | 0.891425 | 0.001940 | 0.002010 | 0.001860 |
| mp_if.test | RUN | 0.230433 | 0.909169 | 0.895219 | 0.001886 | 0.002023 | 0.002034 |
| mp_if_sf.test | RUN | 0.218941 | 0.685215 | 0.816470 | 0.001644 | 0.002042 | 0.001988 |
| mp_eval_if.test | RUN | 0.234448 | 0.976979 | 0.917413 | 0.001896 | 0.001949 | 0.002132 |
| mp_eval_if_sf.test | RUN | 0.226595 | 0.697987 | 0.830110 | 0.002002 | 0.001807 | 0.002040 |
| mp_valid.test | RUN | 0.226196 | 0.710049 | 0.828876 | 0.001732 | 0.001740 | 0.001884 |
| mp_defer.test | RUN | 0.236599 | 1.166516 | 0.999159 | 0.001742 | 0.001963 | 0.001928 |
| mp_quote.test | RUN | 0.240125 | 1.172821 | 1.000776 | 0.001831 | 0.002003 | 0.002058 |
| mp_invoke_q.test | RUN | 0.265274 | 1.535405 | 1.115808 | 0.001832 | 0.001957 | 0.001726 |
| mp_invoke_q_sf.test | RUN | 0.211851 | 0.705150 | 0.813765 | 0.002021 | 0.002037 | 0.002017 |
| mp_quote_trait.test | RUN | 0.232444 | 1.275607 | 0.982677 | 0.001729 | 0.001676 | 0.001792 |
| mp_cond.test | RUN | 0.223688 | 0.780072 | 0.880747 | 0.002029 | 0.001969 | 0.001908 |
| mp_cond_sf.test | RUN | 0.216113 | 0.699209 | 0.859352 | 0.001948 | 0.001922 | 0.001747 |
| mp_not_fn.test | RUN | 0.214285 | 0.686884 | 0.846328 | 0.002011 | 0.002084 | 0.002010 |
| mp_eval_if_not.test | RUN | 0.232926 | 0.975981 | 0.931395 | 0.001794 | 0.001777 | 0.001930 |
| mp_eval_or.test | RUN | 0.216951 | 0.532851 | 0.871254 | 0.001726 | 0.001889 | 0.001788 |
| mp_compose.test | RUN | 0.246055 | 1.574514 | 1.034263 | 0.001832 | 0.001773 | 0.001864 |
| mp_valid_and_true.test | RUN | 0.231512 | 0.808650 | 0.843442 | 0.001935 | 0.002046 | 0.001828 |
| mp_compose_sf.test | COMPILE | 0.052198 | 0.097279 | 0.205949 | — | — | — |
| integer_sequence.test | RUN | 0.259307 | 1.527256 | 1.154115 | 0.001736 | 0.001888 | 0.001740 |
| tuple_for_each.test | RUN | 0.229125 | 0.579233 | 0.921377 | 0.001829 | 0.001788 | 0.001641 |
| tuple_for_each_cx.test | COMPILE | 0.043724 | 0.084287 | 0.158738 | — | — | — |
| tuple_apply.test | RUN | 0.227270 | 0.585770 | 0.931724 | 0.001874 | 0.002045 | 0.002036 |
| tuple_apply_cx.test | COMPILE | 0.059880 | 0.124718 | 0.225123 | — | — | — |
| construct_from_tuple.test | RUN | 0.238507 | 0.639001 | 0.895335 | 0.001938 | 0.001870 | 0.001976 |
| construct_from_tuple_cx.test | COMPILE | 0.063149 | 0.126807 | 0.197311 | — | — | — |
| tuple_transform.test | RUN | 0.374245 | 1.261357 | 1.828272 | 0.002038 | 0.001738 | 0.001859 |
| tuple_transform_2.test | RUN | 0.323724 | 0.960922 | 1.643476 | 0.001817 | 0.001736 | 0.001948 |
| tuple_transform_cx.test | COMPILE | 0.057388 | 0.117508 | 0.227793 | — | — | — |
| mp_set_contains.test | RUN | 0.231913 | 0.838824 | 0.919963 | 0.001726 | 0.002047 | 0.002025 |
| mp_set_push_back.test | RUN | 0.294943 | 2.501301 | 1.506784 | 0.001900 | 0.002064 | 0.001975 |
| mp_set_push_front.test | RUN | 0.413688 | 2.985664 | 1.643848 | 0.001932 | 0.002048 | 0.001667 |
| mp_is_set.test | RUN | 0.239174 | 0.838384 | 0.896058 | 0.001954 | 0.002014 | 0.001845 |
| mp_set_union.test | RUN | 0.290064 | 2.097262 | 1.416731 | 0.001932 | 0.001926 | 0.001636 |
| mp_set_union_sf.test | RUN | 0.221434 | 0.672368 | 0.847484 | 0.001731 | 0.001783 | 0.001932 |
| mp_set_difference.test | RUN | 0.263031 | 1.666819 | 1.189550 | 0.002078 | 0.001525 | 0.001542 |
| mp_set_difference_sf.test | RUN | 0.228562 | 0.662708 | 0.841259 | 0.001826 | 0.001948 | 0.001803 |
| mp_set_intersection.test | RUN | 0.267534 | 1.649112 | 1.166288 | 0.001820 | 0.002098 | 0.001983 |
| mp_set_intersection_sf.test | RUN | 0.222022 | 0.658827 | 0.854757 | 0.001729 | 0.001663 | 0.002005 |
| mp_all.test | RUN | 0.232110 | 0.811668 | 0.921358 | 0.002056 | 0.002110 | 0.001830 |
| mp_all_2.test | RUN | 0.685412 | 1.675648 | 2.025780 | 0.001854 | 0.002054 | 0.002049 |
| mp_and.test | RUN | 0.232667 | 0.821395 | 0.888995 | 0.001926 | 0.001964 | 0.002052 |
| mp_any.test | RUN | 0.225903 | 0.831756 | 0.917138 | 0.001732 | 0.002128 | 0.002270 |
| mp_any_2.test | RUN | 0.690367 | 1.628199 | 1.875856 | 0.001688 | 0.002104 | 0.001968 |
| mp_or.test | RUN | 0.227851 | 0.827086 | 0.853262 | 0.001950 | 0.001845 | 0.002197 |
| mp_same.test | RUN | 0.449202 | 1.342149 | 1.290630 | 0.001735 | 0.001894 | 0.002010 |
| mp_plus.test | RUN | 0.257427 | 0.961827 | 0.960199 | 0.001899 | 0.001704 | 0.001907 |
| mp_less.test | RUN | 0.237573 | 0.786610 | 0.876223 | 0.002058 | 0.001939 | 0.001932 |
| mp_min.test | RUN | 0.221726 | 0.753217 | 0.856821 | 0.001852 | 0.002042 | 0.001806 |
| mp_max.test | RUN | 0.224189 | 0.833689 | 0.861784 | 0.002008 | 0.001860 | 0.001880 |
| mp_similar.test | RUN | 0.232183 | 0.816153 | 0.890828 | 0.001840 | 0.001583 | 0.002063 |
| mp_map_find.test | RUN | 0.265679 | 1.491154 | 1.177710 | 0.001988 | 0.001998 | 0.002019 |
| mp_map_find_2.test | RUN | 0.239942 | 0.601124 | 0.937606 | 0.001536 | 0.001722 | 0.002002 |
| mp_map_find_3.test | RUN | 0.243420 | 0.582614 | 1.043824 | 0.001665 | 0.001849 | 0.002018 |
| mp_map_find_4.test | RUN | 0.244334 | 0.561561 | 0.956495 | 0.001752 | 0.001740 | 0.002048 |
| mp_map_contains.test | RUN | 0.238340 | 0.834095 | 0.853737 | 0.001955 | 0.002069 | 0.001947 |
| mp_map_insert.test | RUN | 0.309722 | 2.750591 | 1.591164 | 0.001729 | 0.002032 | 0.001908 |
| mp_map_replace.test | RUN | 0.429054 | 3.140683 | 1.810237 | 0.001581 | 0.002110 | 0.002096 |
| mp_map_erase.test | RUN | 0.302575 | 2.345001 | 1.526009 | 0.001958 | 0.002027 | 0.001841 |
| mp_map_update.test | RUN | 0.275016 | 1.537186 | 1.211716 | 0.001884 | 0.002062 | 0.001318 |
| mp_map_update_q.test | RUN | 0.263350 | 1.575008 | 1.153023 | 0.001746 | 0.001932 | 0.002036 |
| mp_map_keys.test | RUN | 0.264474 | 1.371975 | 1.186198 | 0.001773 | 0.002030 | 0.001762 |
| mp_is_map.test | RUN | 0.241771 | 0.852142 | 0.978702 | 0.001734 | 0.001843 | 0.001762 |
| mp_bind.test | RUN | 0.292688 | 2.420643 | 1.392922 | 0.002001 | 0.001817 | 0.002030 |
| mp_bind_q.test | RUN | 0.264906 | 1.496445 | 1.137891 | 0.001562 | 0.002019 | 0.001734 |
| mp_bind_front.test | RUN | 0.260285 | 1.671176 | 1.141430 | 0.001846 | 0.001964 | 0.002080 |
| mp_bind_back.test | RUN | 0.258508 | 1.664890 | 1.128902 | 0.001734 | 0.001936 | 0.002034 |
| mp_lambda.test | RUN | 0.617662 | 4.917926 | 2.756730 | 0.001714 | 0.001400 | 0.001633 |
| mpl.test | RUN | 0.525372 | 1.326184 | 2.247403 | 0.001894 | 0.001694 | 0.001935 |
| mpl_list.test | RUN | 0.289840 | 1.019704 | 1.114014 | 0.001783 | 0.002052 | 0.001850 |
| mpl_tuple.test | RUN | 0.289827 | 1.035794 | 1.107609 | 0.001669 | 0.001869 | 0.001915 |
| version.test | RUN | 0.152324 | 0.381580 | 0.536873 | 0.001859 | 0.001956 | 0.001636 |
| mp11_version.test | RUN | 0.186077 | 0.432015 | 0.673179 | 0.001735 | 0.001980 | 0.001758 |
| list_version.test | RUN | 0.157186 | 0.389303 | 0.542686 | 0.001683 | 0.001684 | 0.001774 |
| algorithm_version.test | RUN | 0.176963 | 0.414813 | 0.608041 | 0.001870 | 0.001872 | 0.001738 |
| integral_version.test | RUN | 0.152033 | 0.380267 | 0.544309 | 0.001934 | 0.001748 | 0.002059 |
| utility_version.test | RUN | 0.153406 | 0.385477 | 0.565040 | 0.001718 | 0.001680 | 0.001802 |
| function_version.test | RUN | 0.159635 | 0.386414 | 0.556581 | 0.001720 | 0.001701 | 0.001852 |
| map_version.test | RUN | 0.173282 | 0.405218 | 0.642799 | 0.001951 | 0.001677 | 0.001778 |
| set_version.test | RUN | 0.157336 | 0.384019 | 0.564626 | 0.001705 | 0.001819 | 0.001577 |
| bind_version.test | RUN | 0.170514 | 0.400837 | 0.638604 | 0.001834 | 0.001715 | 0.001953 |
| integer_sequence_version.test | RUN | 0.150007 | 0.377942 | 0.584126 | 0.001645 | 0.001914 | 0.001578 |
| tuple_version.test | RUN | 0.170688 | 0.402971 | 0.584107 | 0.001408 | 0.001863 | 0.001322 |
| mpl_version.test | RUN | 0.110693 | 0.274895 | 0.401982 | 0.001349 | 0.001449 | 0.001348 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.000×, 1.012× | 0.999× |
| clang | 1.086× | 1.090×, 1.081× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001073s | 0.001107s | 0.001100s | byte equality observed |
| bind_version.test | 10 | 0.001075s | 0.001107s | 0.001110s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001079s | 0.001124s | 0.001107s | byte equality observed |
| function_version.test | 10 | 0.001077s | 0.001101s | 0.001115s | byte equality observed |
| integer_sequence.test | 10 | 0.001075s | 0.001115s | 0.001168s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001070s | 0.001101s | 0.001248s | byte equality observed |
| integral.test | 10 | 0.001078s | 0.001140s | 0.001203s | byte equality observed |
| integral_version.test | 10 | 0.001094s | 0.001116s | 0.001235s | byte equality observed |
| list_version.test | 10 | 0.001083s | 0.001111s | 0.001216s | byte equality observed |
| map_version.test | 10 | 0.001085s | 0.001097s | 0.001216s | byte equality observed |
| mp11_version.test | 10 | 0.001084s | 0.001104s | 0.001239s | byte equality observed |
| mp_all.test | 10 | 0.001089s | 0.001116s | 0.001243s | byte equality observed |
| mp_all_2.test | 10 | 0.001099s | 0.001112s | 0.001258s | byte equality observed |
| mp_all_of.test | 10 | 0.001109s | 0.001118s | 0.001184s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001108s | 0.001113s | 0.001200s | byte equality observed |
| mp_and.test | 10 | 0.001104s | 0.001115s | 0.001205s | byte equality observed |
| mp_any.test | 10 | 0.001101s | 0.001116s | 0.001177s | byte equality observed |
| mp_any_2.test | 10 | 0.001096s | 0.001123s | 0.001216s | byte equality observed |
| mp_any_of.test | 10 | 0.001107s | 0.001130s | 0.001190s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001111s | 0.001117s | 0.001227s | byte equality observed |
| mp_append.test | 10 | 0.001112s | 0.001125s | 0.001202s | byte equality observed |
| mp_append_2.test | 10 | 0.001197s | 0.001132s | 0.001221s | byte equality observed |
| mp_append_3.test | 10 | 0.000568s | 0.000537s | 0.001177s | byte equality observed |
| mp_append_sf.test | 10 | 0.001214s | 0.001123s | 0.001169s | byte equality observed |
| mp_apply_q.test | 10 | 0.001186s | 0.001176s | 0.001214s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001195s | 0.001214s | 0.001240s | byte equality observed |
| mp_assign.test | 10 | 0.001215s | 0.001214s | 0.001192s | byte equality observed |
| mp_assign_2.test | 10 | 0.000568s | 0.000565s | 0.001178s | byte equality observed |
| mp_at.test | 10 | 0.001238s | 0.001231s | 0.001175s | byte equality observed |
| mp_at_2.test | 10 | 0.000561s | 0.000576s | 0.001142s | byte equality observed |
| mp_at_sf.test | 10 | 0.001196s | 0.001181s | 0.001201s | byte equality observed |
| mp_back.test | 10 | 0.001207s | 0.001213s | 0.001224s | byte equality observed |
| mp_back_2.test | 10 | 0.000569s | 0.000545s | 0.001166s | byte equality observed |
| mp_bind.test | 10 | 0.001194s | 0.001194s | 0.001190s | byte equality observed |
| mp_bind_back.test | 10 | 0.001247s | 0.001162s | 0.001225s | byte equality observed |
| mp_bind_front.test | 10 | 0.001232s | 0.001219s | 0.001202s | byte equality observed |
| mp_bind_q.test | 10 | 0.001194s | 0.001194s | 0.001215s | byte equality observed |
| mp_clear.test | 10 | 0.001220s | 0.001221s | 0.001203s | byte equality observed |
| mp_clear_2.test | 10 | 0.000569s | 0.000561s | 0.001141s | byte equality observed |
| mp_compose.test | 10 | 0.001192s | 0.001228s | 0.001200s | byte equality observed |
| mp_cond.test | 10 | 0.001203s | 0.001193s | 0.001209s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001220s | 0.001201s | 0.001153s | byte equality observed |
| mp_contains.test | 10 | 0.001189s | 0.001217s | 0.001221s | byte equality observed |
| mp_copy_if.test | 10 | 0.001211s | 0.001215s | 0.001213s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001206s | 0.001182s | 0.001195s | byte equality observed |
| mp_count.test | 10 | 0.001200s | 0.001232s | 0.001173s | byte equality observed |
| mp_count_if.test | 10 | 0.001172s | 0.001231s | 0.001170s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001196s | 0.001223s | 0.001189s | byte equality observed |
| mp_defer.test | 10 | 0.001172s | 0.001177s | 0.001196s | byte equality observed |
| mp_drop.test | 10 | 0.001221s | 0.001209s | 0.001204s | byte equality observed |
| mp_drop_2.test | 10 | 0.000570s | 0.000571s | 0.001150s | byte equality observed |
| mp_empty.test | 10 | 0.001203s | 0.001219s | 0.001207s | byte equality observed |
| mp_empty_2.test | 10 | 0.000570s | 0.000568s | 0.001170s | byte equality observed |
| mp_erase.test | 10 | 0.001256s | 0.001217s | 0.001194s | byte equality observed |
| mp_erase_2.test | 10 | 0.000570s | 0.000570s | 0.001187s | byte equality observed |
| mp_eval_if.test | 10 | 0.001217s | 0.001215s | 0.001144s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001176s | 0.001205s | 0.001161s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001212s | 0.001186s | 0.001181s | byte equality observed |
| mp_eval_or.test | 10 | 0.001215s | 0.001164s | 0.001216s | byte equality observed |
| mp_fill.test | 10 | 0.001181s | 0.001222s | 0.001189s | byte equality observed |
| mp_fill_2.test | 10 | 0.000569s | 0.000557s | 0.001187s | byte equality observed |
| mp_filter.test | 10 | 0.001187s | 0.001200s | 0.001177s | byte equality observed |
| mp_find.test | 10 | 0.001216s | 0.001188s | 0.001208s | byte equality observed |
| mp_find_if.test | 10 | 0.001173s | 0.001200s | 0.001203s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001164s | 0.001209s | 0.001237s | byte equality observed |
| mp_flatten.test | 10 | 0.001171s | 0.001259s | 0.001185s | byte equality observed |
| mp_fold.test | 10 | 0.001213s | 0.001221s | 0.001202s | byte equality observed |
| mp_fold_q.test | 10 | 0.001243s | 0.001220s | 0.001224s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001217s | 0.001155s | 0.001174s | byte equality observed |
| mp_for_each.test | 10 | 0.001195s | 0.001180s | 0.001160s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001165s | 0.001195s | 0.001231s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001182s | 0.001199s | 0.001205s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001193s | 0.001179s | 0.001183s | byte equality observed |
| mp_front.test | 10 | 0.001213s | 0.001204s | 0.001183s | byte equality observed |
| mp_front_2.test | 10 | 0.000549s | 0.000576s | 0.001131s | byte equality observed |
| mp_identity.test | 10 | 0.001183s | 0.001152s | 0.001165s | byte equality observed |
| mp_if.test | 10 | 0.001224s | 0.001193s | 0.001237s | byte equality observed |
| mp_if_sf.test | 10 | 0.001190s | 0.001214s | 0.001239s | byte equality observed |
| mp_inherit.test | 10 | 0.001170s | 0.001230s | 0.001207s | byte equality observed |
| mp_insert.test | 10 | 0.001227s | 0.001238s | 0.001157s | byte equality observed |
| mp_insert_2.test | 10 | 0.000564s | 0.000557s | 0.001187s | byte equality observed |
| mp_intersperse.test | 10 | 0.001253s | 0.001197s | 0.001223s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001186s | 0.001219s | 0.001215s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001174s | 0.001188s | 0.001191s | byte equality observed |
| mp_iota.test | 10 | 0.001173s | 0.001194s | 0.001229s | byte equality observed |
| mp_iota_2.test | 10 | 0.001187s | 0.001169s | 0.001146s | byte equality observed |
| mp_is_list.test | 10 | 0.001192s | 0.001162s | 0.001174s | byte equality observed |
| mp_is_map.test | 10 | 0.001214s | 0.001250s | 0.001204s | byte equality observed |
| mp_is_set.test | 10 | 0.001180s | 0.001171s | 0.001209s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001187s | 0.001195s | 0.001237s | byte equality observed |
| mp_iterate.test | 10 | 0.001240s | 0.001229s | 0.001193s | byte equality observed |
| mp_join.test | 10 | 0.001167s | 0.001202s | 0.001189s | byte equality observed |
| mp_lambda.test | 10 | 0.001210s | 0.001214s | 0.001191s | byte equality observed |
| mp_less.test | 10 | 0.001245s | 0.001222s | 0.001228s | byte equality observed |
| mp_list_c.test | 10 | 0.001175s | 0.001228s | 0.001200s | byte equality observed |
| mp_list_v.test | 10 | 0.000559s | 0.000558s | 0.001147s | byte equality observed |
| mp_map_contains.test | 10 | 0.001215s | 0.001184s | 0.001176s | byte equality observed |
| mp_map_erase.test | 10 | 0.001191s | 0.001186s | 0.001174s | byte equality observed |
| mp_map_find.test | 10 | 0.001178s | 0.001186s | 0.001186s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001198s | 0.001202s | 0.001240s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001243s | 0.001207s | 0.001226s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001152s | 0.001232s | 0.001178s | byte equality observed |
| mp_map_insert.test | 10 | 0.001185s | 0.001234s | 0.001227s | byte equality observed |
| mp_map_keys.test | 10 | 0.001223s | 0.001205s | 0.001236s | byte equality observed |
| mp_map_replace.test | 10 | 0.001207s | 0.001241s | 0.001216s | byte equality observed |
| mp_map_update.test | 10 | 0.001165s | 0.001209s | 0.001210s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001199s | 0.001195s | 0.001190s | byte equality observed |
| mp_max.test | 10 | 0.001191s | 0.001185s | 0.001227s | byte equality observed |
| mp_max_element.test | 10 | 0.001204s | 0.001212s | 0.001173s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000567s | 0.000567s | 0.001214s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001235s | 0.001256s | 0.001158s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000559s | 0.000578s | 0.001199s | byte equality observed |
| mp_min.test | 10 | 0.001187s | 0.001250s | 0.001161s | byte equality observed |
| mp_min_element.test | 10 | 0.001200s | 0.001195s | 0.001176s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000566s | 0.000572s | 0.001131s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001220s | 0.001222s | 0.001166s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000549s | 0.000582s | 0.001192s | byte equality observed |
| mp_none_of.test | 10 | 0.001186s | 0.001212s | 0.001154s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001211s | 0.001188s | 0.001161s | byte equality observed |
| mp_not_fn.test | 10 | 0.001201s | 0.001196s | 0.001211s | byte equality observed |
| mp_nth_element.test | 10 | 0.001197s | 0.001180s | 0.001215s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001213s | 0.001262s | 0.001150s | byte equality observed |
| mp_or.test | 10 | 0.001197s | 0.001200s | 0.001180s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001188s | 0.001210s | 0.001203s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001203s | 0.001250s | 0.001173s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001206s | 0.001210s | 0.001165s | byte equality observed |
| mp_partition.test | 10 | 0.001197s | 0.001154s | 0.001220s | byte equality observed |
| mp_partition_q.test | 10 | 0.001235s | 0.001174s | 0.001216s | byte equality observed |
| mp_plus.test | 10 | 0.001210s | 0.001190s | 0.001179s | byte equality observed |
| mp_pop_back.test | 10 | 0.001221s | 0.001221s | 0.001191s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000571s | 0.000575s | 0.001130s | byte equality observed |
| mp_pop_front.test | 10 | 0.001223s | 0.001225s | 0.001138s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000563s | 0.000567s | 0.001118s | byte equality observed |
| mp_power_set.test | 10 | 0.001218s | 0.001184s | 0.001193s | byte equality observed |
| mp_product.test | 10 | 0.001190s | 0.001180s | 0.001192s | byte equality observed |
| mp_push_back.test | 10 | 0.001205s | 0.001254s | 0.001163s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000569s | 0.000575s | 0.001171s | byte equality observed |
| mp_push_front.test | 10 | 0.001218s | 0.001212s | 0.001196s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000572s | 0.000558s | 0.001138s | byte equality observed |
| mp_quote.test | 10 | 0.001183s | 0.001200s | 0.001200s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001165s | 0.001246s | 0.001227s | byte equality observed |
| mp_remove.test | 10 | 0.001170s | 0.001227s | 0.001206s | byte equality observed |
| mp_remove_if.test | 10 | 0.001211s | 0.001229s | 0.001227s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001210s | 0.001212s | 0.001193s | byte equality observed |
| mp_rename.test | 10 | 0.001187s | 0.001284s | 0.001171s | byte equality observed |
| mp_rename_2.test | 10 | 0.000577s | 0.000597s | 0.001119s | byte equality observed |
| mp_rename_v.test | 10 | 0.000574s | 0.000574s | 0.001174s | byte equality observed |
| mp_repeat.test | 10 | 0.001213s | 0.001259s | 0.001150s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000574s | 0.000572s | 0.001169s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001230s | 0.001142s | 0.001204s | byte equality observed |
| mp_replace.test | 10 | 0.001210s | 0.001195s | 0.001169s | byte equality observed |
| mp_replace_at.test | 10 | 0.001213s | 0.001196s | 0.001150s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001191s | 0.001194s | 0.001190s | byte equality observed |
| mp_replace_front.test | 10 | 0.001207s | 0.001232s | 0.001189s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000569s | 0.000558s | 0.001155s | byte equality observed |
| mp_replace_if.test | 10 | 0.001190s | 0.001230s | 0.001230s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001186s | 0.001196s | 0.001236s | byte equality observed |
| mp_replace_second.test | 10 | 0.001209s | 0.001221s | 0.001205s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000572s | 0.000576s | 0.001122s | byte equality observed |
| mp_replace_third.test | 10 | 0.001203s | 0.001231s | 0.001167s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000557s | 0.000579s | 0.001150s | byte equality observed |
| mp_reverse.test | 10 | 0.001266s | 0.001219s | 0.001162s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001221s | 0.001256s | 0.001162s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001209s | 0.001210s | 0.001200s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001183s | 0.001221s | 0.001242s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001197s | 0.001208s | 0.001193s | byte equality observed |
| mp_same.test | 10 | 0.001223s | 0.001189s | 0.001255s | byte equality observed |
| mp_second.test | 10 | 0.001241s | 0.001212s | 0.001192s | byte equality observed |
| mp_second_2.test | 10 | 0.000564s | 0.000556s | 0.001206s | byte equality observed |
| mp_set_contains.test | 10 | 0.001208s | 0.001229s | 0.001210s | byte equality observed |
| mp_set_difference.test | 10 | 0.001218s | 0.001220s | 0.001166s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001188s | 0.001217s | 0.001181s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001169s | 0.001212s | 0.001186s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001215s | 0.001211s | 0.001206s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001216s | 0.001214s | 0.001262s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001193s | 0.001268s | 0.001185s | byte equality observed |
| mp_set_union.test | 10 | 0.001169s | 0.001206s | 0.001176s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001231s | 0.001239s | 0.001212s | byte equality observed |
| mp_similar.test | 10 | 0.001195s | 0.001232s | 0.001227s | byte equality observed |
| mp_size.test | 10 | 0.001190s | 0.001223s | 0.001164s | byte equality observed |
| mp_size_2.test | 10 | 0.000563s | 0.000557s | 0.001157s | byte equality observed |
| mp_slice.test | 10 | 0.001224s | 0.001203s | 0.001149s | byte equality observed |
| mp_slice_2.test | 10 | 0.000573s | 0.000580s | 0.001141s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001197s | 0.001219s | 0.001159s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001265s | 0.001207s | 0.001230s | byte equality observed |
| mp_sort.test | 10 | 0.001194s | 0.001228s | 0.001159s | byte equality observed |
| mp_sort_q.test | 10 | 0.001200s | 0.001241s | 0.001163s | byte equality observed |
| mp_split.test | 10 | 0.001196s | 0.001197s | 0.001172s | byte equality observed |
| mp_starts_with.test | 10 | 0.001200s | 0.001211s | 0.001151s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001187s | 0.001219s | 0.001217s | byte equality observed |
| mp_take.test | 10 | 0.001200s | 0.001228s | 0.001207s | byte equality observed |
| mp_take_2.test | 10 | 0.000564s | 0.000591s | 0.001203s | byte equality observed |
| mp_third.test | 10 | 0.001213s | 0.001218s | 0.001158s | byte equality observed |
| mp_third_2.test | 10 | 0.000562s | 0.000570s | 0.001169s | byte equality observed |
| mp_transform.test | 10 | 0.001193s | 0.001191s | 0.001173s | byte equality observed |
| mp_transform_2.test | 10 | 0.001133s | 0.001201s | 0.001141s | byte equality observed |
| mp_transform_front.test | 10 | 0.001201s | 0.001222s | 0.001183s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000579s | 0.000564s | 0.001177s | byte equality observed |
| mp_transform_if.test | 10 | 0.001206s | 0.001143s | 0.001167s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001170s | 0.001174s | 0.001171s | byte equality observed |
| mp_transform_q.test | 10 | 0.001196s | 0.001185s | 0.001197s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001176s | 0.001172s | 0.001245s | byte equality observed |
| mp_transform_second.test | 10 | 0.001216s | 0.001225s | 0.001193s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000569s | 0.000558s | 0.001153s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001192s | 0.001238s | 0.001173s | byte equality observed |
| mp_transform_third.test | 10 | 0.001198s | 0.001212s | 0.001189s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000566s | 0.000581s | 0.001190s | byte equality observed |
| mp_unique.test | 10 | 0.001206s | 0.001217s | 0.001176s | byte equality observed |
| mp_unique_if.test | 10 | 0.001205s | 0.001244s | 0.001180s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001209s | 0.001165s | 0.001218s | byte equality observed |
| mp_valid.test | 10 | 0.001235s | 0.001208s | 0.001154s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001191s | 0.001216s | 0.001203s | byte equality observed |
| mp_value.test | 10 | 0.000576s | 0.000555s | 0.001195s | byte equality observed |
| mp_with_index.test | 10 | 0.001619s | 0.001557s | 0.001476s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000561s | 0.000557s | 0.001176s | byte equality observed |
| mpl.test | 10 | 0.001181s | 0.001203s | 0.001209s | byte equality observed |
| mpl_list.test | 10 | 0.001224s | 0.001208s | 0.001206s | byte equality observed |
| mpl_tuple.test | 10 | 0.001188s | 0.001170s | 0.001193s | byte equality observed |
| mpl_version.test | 10 | 0.001213s | 0.001186s | 0.001176s | byte equality observed |
| set_version.test | 10 | 0.001236s | 0.001185s | 0.001209s | byte equality observed |
| tuple_apply.test | 10 | 0.001212s | 0.001209s | 0.001179s | byte equality observed |
| tuple_for_each.test | 10 | 0.001247s | 0.001200s | 0.001161s | byte equality observed |
| tuple_transform.test | 10 | 0.001189s | 0.001207s | 0.001197s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001189s | 0.001197s | 0.001170s | byte equality observed |
| tuple_version.test | 10 | 0.001240s | 0.001239s | 0.001211s | byte equality observed |
| utility_version.test | 10 | 0.001256s | 0.001228s | 0.001222s | byte equality observed |
| version.test | 10 | 0.001175s | 0.001217s | 0.001213s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
