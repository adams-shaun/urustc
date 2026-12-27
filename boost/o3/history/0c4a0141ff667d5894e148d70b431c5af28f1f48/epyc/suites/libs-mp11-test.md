# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.054443 | 0.096241 | 0.195733 | — | — | — |
| complex_h.test | COMPILE | 0.216303 | 0.425779 | 0.786509 | — | — | — |
| mp_size.test | RUN | 0.254032 | 1.305467 | 0.875179 | 0.002084 | 0.002060 | 0.002048 |
| mp_size_2.test | RUN | 0.021556 | 0.045726 | 0.073878 | 0.000792 | 0.000927 | 0.001962 |
| mp_empty.test | RUN | 0.243442 | 0.850083 | 0.865552 | 0.001884 | 0.002088 | 0.001912 |
| mp_empty_2.test | RUN | 0.021598 | 0.051173 | 0.080819 | 0.000778 | 0.000890 | 0.001928 |
| mp_assign.test | RUN | 0.263801 | 1.709224 | 1.079164 | 0.001764 | 0.001890 | 0.001623 |
| mp_assign_2.test | RUN | 0.024227 | 0.047125 | 0.081598 | 0.000736 | 0.000947 | 0.001958 |
| mp_clear.test | RUN | 0.232289 | 0.764187 | 0.811501 | 0.001859 | 0.002034 | 0.001942 |
| mp_clear_2.test | RUN | 0.022822 | 0.049318 | 0.079999 | 0.000821 | 0.000728 | 0.002006 |
| mp_front.test | RUN | 0.243195 | 1.153574 | 0.983206 | 0.001750 | 0.002020 | 0.001959 |
| mp_front_2.test | RUN | 0.021474 | 0.050672 | 0.080998 | 0.000684 | 0.000854 | 0.002032 |
| mp_pop_front.test | RUN | 0.252680 | 1.200441 | 0.986521 | 0.001907 | 0.001851 | 0.001805 |
| mp_pop_front_2.test | RUN | 0.019108 | 0.050104 | 0.072377 | 0.000835 | 0.000894 | 0.002131 |
| mp_second.test | RUN | 0.246681 | 0.793595 | 0.858180 | 0.001662 | 0.001776 | 0.001634 |
| mp_second_2.test | RUN | 0.022773 | 0.051074 | 0.085368 | 0.000738 | 0.000836 | 0.002027 |
| mp_third.test | RUN | 0.223721 | 0.745764 | 0.855772 | 0.001569 | 0.002130 | 0.001819 |
| mp_third_2.test | RUN | 0.019154 | 0.048142 | 0.078199 | 0.000843 | 0.000940 | 0.001670 |
| mp_push_front.test | RUN | 0.296400 | 2.558797 | 1.509701 | 0.001671 | 0.001986 | 0.001822 |
| mp_push_front_2.test | RUN | 0.019816 | 0.047480 | 0.079874 | 0.000876 | 0.000854 | 0.001654 |
| mp_push_back.test | RUN | 0.311278 | 2.592897 | 1.571876 | 0.001680 | 0.002156 | 0.002158 |
| mp_push_back_2.test | RUN | 0.022039 | 0.051039 | 0.072695 | 0.000876 | 0.000898 | 0.002001 |
| mp_rename.test | RUN | 0.296735 | 2.325817 | 1.358740 | 0.001875 | 0.002043 | 0.001930 |
| mp_rename_2.test | RUN | 0.018948 | 0.054363 | 0.081317 | 0.000800 | 0.000917 | 0.001965 |
| mp_append.test | RUN | 0.299334 | 2.689612 | 1.383992 | 0.002042 | 0.002162 | 0.001964 |
| mp_append_2.test | RUN | 0.661163 | 5.923943 | 1.752460 | 0.001861 | 0.002046 | 0.001412 |
| mp_append_3.test | RUN | 0.021694 | 0.049659 | 0.082383 | 0.000845 | 0.000808 | 0.001968 |
| mp_append_sf.test | RUN | 0.245856 | 0.688238 | 0.856785 | 0.001782 | 0.001898 | 0.001914 |
| mp_replace_front.test | RUN | 0.272517 | 1.930568 | 1.193454 | 0.001928 | 0.001928 | 0.001866 |
| mp_replace_front_2.test | RUN | 0.021441 | 0.050975 | 0.081373 | 0.000842 | 0.000858 | 0.001960 |
| mp_replace_second.test | RUN | 0.266568 | 1.227095 | 1.120525 | 0.001914 | 0.002044 | 0.001888 |
| mp_replace_second_2.test | RUN | 0.019785 | 0.049112 | 0.079083 | 0.000728 | 0.000895 | 0.001776 |
| mp_replace_third.test | RUN | 0.254654 | 1.019864 | 0.959938 | 0.001930 | 0.001775 | 0.001983 |
| mp_replace_third_2.test | RUN | 0.021381 | 0.050565 | 0.080287 | 0.000723 | 0.000803 | 0.001930 |
| mp_apply_q.test | RUN | 0.282338 | 2.339618 | 1.331201 | 0.002082 | 0.001718 | 0.001856 |
| mp_apply_q_sf.test | RUN | 0.230062 | 0.712042 | 0.881059 | 0.001669 | 0.001853 | 0.001683 |
| mp_is_list.test | RUN | 0.226435 | 0.818575 | 0.872615 | 0.001617 | 0.002022 | 0.001734 |
| mp_list_c.test | RUN | 0.248019 | 0.983944 | 0.964531 | 0.001926 | 0.002070 | 0.001576 |
| mp_transform_front.test | RUN | 0.263161 | 1.892480 | 1.160477 | 0.001891 | 0.001730 | 0.002112 |
| mp_transform_front_2.test | RUN | 0.021109 | 0.048544 | 0.081921 | 0.000667 | 0.000714 | 0.001838 |
| mp_transform_second.test | RUN | 0.257212 | 1.681927 | 1.079473 | 0.001645 | 0.001743 | 0.001894 |
| mp_transform_second_2.test | RUN | 0.021056 | 0.047093 | 0.079012 | 0.000799 | 0.000929 | 0.001744 |
| mp_transform_third.test | RUN | 0.248599 | 1.289610 | 0.913905 | 0.001476 | 0.002066 | 0.001906 |
| mp_transform_third_2.test | RUN | 0.021757 | 0.046777 | 0.078830 | 0.000746 | 0.000841 | 0.001896 |
| mp_list_v.test | RUN | 0.020749 | 0.046132 | 0.080281 | 0.000846 | 0.000702 | 0.001817 |
| mp_rename_v.test | RUN | 0.022089 | 0.045950 | 0.081849 | 0.000714 | 0.000930 | 0.001747 |
| mp_is_value_list.test | RUN | 0.227590 | 0.519861 | 0.838793 | 0.001944 | 0.001810 | 0.002015 |
| mp_transform.test | RUN | 0.540701 | 3.951705 | 2.334488 | 0.002078 | 0.001871 | 0.001932 |
| mp_transform_2.test | RUN | 0.211660 | 0.473812 | 0.782868 | 0.001938 | 0.002072 | 0.001638 |
| mp_transform_q.test | RUN | 0.514292 | 3.743937 | 2.235544 | 0.001725 | 0.002086 | 0.002190 |
| mp_transform_q_2.test | RUN | 0.541445 | 1.246878 | 2.924487 | 0.002081 | 0.001914 | 0.001944 |
| mp_transform_sf.test | RUN | 0.243605 | 0.724532 | 0.918992 | 0.002020 | 0.001970 | 0.002060 |
| mp_transform_if.test | RUN | 0.296613 | 1.924107 | 1.274374 | 0.001710 | 0.001825 | 0.001965 |
| mp_transform_if_q.test | RUN | 0.290253 | 1.926224 | 1.340150 | 0.001542 | 0.001763 | 0.001960 |
| mp_filter.test | RUN | 0.280234 | 1.167150 | 1.038080 | 0.001987 | 0.001888 | 0.001798 |
| mp_fill.test | RUN | 0.266671 | 0.871016 | 0.911581 | 0.001917 | 0.001810 | 0.002021 |
| mp_fill_2.test | RUN | 0.035189 | 0.080402 | 0.130234 | 0.000821 | 0.000939 | 0.002008 |
| mp_count.test | RUN | 0.491835 | 2.063024 | 1.451684 | 0.001836 | 0.002008 | 0.002014 |
| mp_count_if.test | RUN | 0.490665 | 2.105116 | 1.652638 | 0.001784 | 0.001751 | 0.002125 |
| mp_count_if_q.test | RUN | 0.260641 | 1.382961 | 0.988808 | 0.001764 | 0.002102 | 0.001804 |
| mp_contains.test | RUN | 0.257687 | 0.838940 | 0.907385 | 0.001880 | 0.001876 | 0.001915 |
| mp_starts_with.test | RUN | 0.243581 | 0.842723 | 0.859459 | 0.001679 | 0.002146 | 0.001947 |
| mp_starts_with_sf.test | RUN | 0.245267 | 0.707280 | 0.894348 | 0.001821 | 0.001896 | 0.002056 |
| mp_repeat.test | RUN | 0.330201 | 3.392003 | 1.666754 | 0.002057 | 0.001756 | 0.002026 |
| mp_repeat_2.test | RUN | 0.040172 | 0.080219 | 0.144968 | 0.000704 | 0.000887 | 0.001969 |
| mp_repeat_3.test | RUN | 0.303455 | 0.465571 | 0.846146 | 0.001704 | 0.002070 | 0.001975 |
| mp_product.test | RUN | 0.273993 | 2.063821 | 1.194985 | 0.001613 | 0.002058 | 0.002042 |
| mp_drop.test | RUN | 0.289560 | 2.541404 | 1.344204 | 0.001679 | 0.001827 | 0.002014 |
| mp_drop_2.test | RUN | 0.037815 | 0.080467 | 0.140479 | 0.000884 | 0.000928 | 0.001628 |
| mp_iota.test | RUN | 0.283732 | 2.175179 | 1.238000 | 0.001882 | 0.002077 | 0.002116 |
| mp_iota_2.test | RUN | 0.301888 | 2.601659 | 1.378431 | 0.001689 | 0.002058 | 0.002038 |
| mp_at.test | RUN | 0.255937 | 1.160529 | 0.942952 | 0.001964 | 0.002034 | 0.002034 |
| mp_at_2.test | RUN | 0.038800 | 0.074059 | 0.141768 | 0.000879 | 0.000781 | 0.002104 |
| mp_at_sf.test | RUN | 0.238650 | 0.716427 | 0.834510 | 0.001878 | 0.001929 | 0.001911 |
| mp_take.test | RUN | 0.379985 | 3.353446 | 1.646074 | 0.001972 | 0.001960 | 0.001897 |
| mp_take_2.test | RUN | 0.038852 | 0.078071 | 0.144479 | 0.000875 | 0.000857 | 0.001963 |
| mp_slice.test | RUN | 0.482017 | 3.375565 | 2.019625 | 0.002040 | 0.002122 | 0.001844 |
| mp_slice_2.test | RUN | 0.039411 | 0.077263 | 0.145405 | 0.000857 | 0.000943 | 0.002016 |
| mp_replace.test | RUN | 0.295133 | 1.754514 | 1.316383 | 0.001743 | 0.001772 | 0.002012 |
| mp_replace_if.test | RUN | 0.272427 | 1.546361 | 1.272138 | 0.002054 | 0.002118 | 0.001862 |
| mp_replace_if_q.test | RUN | 0.280398 | 1.539258 | 1.254706 | 0.001870 | 0.002022 | 0.002142 |
| mp_copy_if.test | RUN | 0.287936 | 2.199024 | 1.179595 | 0.001945 | 0.001788 | 0.001965 |
| mp_copy_if_q.test | RUN | 0.282846 | 2.190964 | 1.216607 | 0.001957 | 0.001811 | 0.001766 |
| mp_remove.test | RUN | 0.283376 | 1.453359 | 1.249637 | 0.001872 | 0.001832 | 0.001644 |
| mp_remove_if.test | RUN | 0.296242 | 2.313403 | 1.257374 | 0.001750 | 0.001983 | 0.001990 |
| mp_remove_if_q.test | RUN | 0.303412 | 2.244724 | 1.279782 | 0.002162 | 0.002116 | 0.002074 |
| mp_partition.test | RUN | 0.291666 | 2.144057 | 1.359351 | 0.001867 | 0.001761 | 0.001496 |
| mp_partition_q.test | RUN | 0.293651 | 2.152735 | 1.383520 | 0.002089 | 0.001917 | 0.002046 |
| mp_sort.test | RUN | 0.282541 | 1.545695 | 1.192815 | 0.002013 | 0.001941 | 0.002022 |
| mp_sort_q.test | RUN | 0.284087 | 1.536414 | 1.196800 | 0.002082 | 0.001716 | 0.001795 |
| mp_find.test | RUN | 0.264850 | 1.690432 | 1.040857 | 0.001898 | 0.001956 | 0.001765 |
| mp_find_if.test | RUN | 0.257569 | 1.496024 | 1.026151 | 0.002020 | 0.001914 | 0.001978 |
| mp_find_if_q.test | RUN | 0.292569 | 1.714645 | 1.278155 | 0.001967 | 0.002110 | 0.002106 |
| mp_reverse.test | RUN | 0.526959 | 4.418379 | 2.235120 | 0.001772 | 0.002115 | 0.001883 |
| mp_fold.test | RUN | 0.936468 | 3.411398 | 5.480625 | 0.001879 | 0.001984 | 0.001840 |
| mp_fold_q.test | RUN | 0.277779 | 1.504592 | 1.172547 | 0.002105 | 0.002099 | 0.001944 |
| mp_fold_q_sf.test | RUN | 0.247917 | 0.711895 | 0.937234 | 0.001691 | 0.002102 | 0.001891 |
| mp_reverse_fold.test | RUN | 0.481366 | 3.313896 | 1.653937 | 0.002006 | 0.001903 | 0.001882 |
| mp_reverse_fold_q.test | RUN | 0.268245 | 1.871642 | 1.200023 | 0.001856 | 0.002128 | 0.001838 |
| mp_unique.test | RUN | 0.292413 | 1.667556 | 1.195040 | 0.001676 | 0.001825 | 0.001853 |
| mp_unique_if.test | RUN | 0.516000 | 3.422352 | 1.862832 | 0.001994 | 0.001930 | 0.001380 |
| mp_unique_if_q.test | RUN | 0.448043 | 3.360957 | 1.553032 | 0.001774 | 0.002046 | 0.001642 |
| mp_all_of.test | RUN | 0.674869 | 1.879159 | 1.992870 | 0.002022 | 0.001880 | 0.001968 |
| mp_all_of_q.test | RUN | 0.253944 | 0.842343 | 0.958811 | 0.001832 | 0.002153 | 0.001769 |
| mp_any_of.test | RUN | 0.649401 | 1.956385 | 1.973739 | 0.001896 | 0.001954 | 0.001779 |
| mp_any_of_q.test | RUN | 0.250047 | 0.804507 | 0.968031 | 0.002068 | 0.001915 | 0.001906 |
| mp_none_of.test | RUN | 0.659514 | 1.912463 | 1.894579 | 0.001881 | 0.001936 | 0.001998 |
| mp_none_of_q.test | RUN | 0.266432 | 0.840772 | 0.883596 | 0.001714 | 0.002126 | 0.001971 |
| mp_replace_at.test | RUN | 0.286948 | 1.659931 | 1.267508 | 0.002032 | 0.002032 | 0.002016 |
| mp_replace_at_c.test | RUN | 0.282839 | 1.622770 | 1.384190 | 0.001716 | 0.001743 | 0.002000 |
| mp_for_each.test | RUN | 0.296568 | 1.233440 | 1.493138 | 0.001736 | 0.002092 | 0.001874 |
| mp_insert.test | RUN | 0.461058 | 3.336480 | 1.859449 | 0.001888 | 0.001934 | 0.001875 |
| mp_insert_2.test | RUN | 0.040613 | 0.076519 | 0.146945 | 0.000757 | 0.000867 | 0.002035 |
| mp_erase.test | RUN | 0.494364 | 3.547438 | 2.147367 | 0.001919 | 0.002015 | 0.002015 |
| mp_erase_2.test | RUN | 0.039656 | 0.086343 | 0.141118 | 0.000739 | 0.000944 | 0.001960 |
| mp_with_index.test | RUN | 0.708397 | 7.266987 | 4.863760 | 0.002572 | 0.002475 | 0.002478 |
| mp_with_index_cx.test | RUN | 0.003994 | 0.023759 | 0.030841 | 0.000859 | 0.000936 | 0.001978 |
| mp_from_sequence.test | RUN | 0.287182 | 1.925187 | 1.355202 | 0.001869 | 0.002030 | 0.002022 |
| mp_from_sequence_2.test | RUN | 0.295692 | 2.241807 | 1.350818 | 0.001786 | 0.001778 | 0.002067 |
| mp_from_sequence_3.test | RUN | 0.260987 | 1.003755 | 0.973296 | 0.001790 | 0.002146 | 0.002036 |
| mp_min_element.test | RUN | 0.255858 | 0.906316 | 0.970200 | 0.001780 | 0.002094 | 0.001662 |
| mp_min_element_2.test | RUN | 0.037145 | 0.077984 | 0.146323 | 0.000717 | 0.000894 | 0.001819 |
| mp_min_element_q.test | RUN | 0.250945 | 0.900998 | 0.920337 | 0.001718 | 0.002052 | 0.001961 |
| mp_min_element_q_2.test | RUN | 0.038634 | 0.080632 | 0.146092 | 0.000701 | 0.000816 | 0.001772 |
| mp_max_element.test | RUN | 0.250487 | 0.912244 | 0.928058 | 0.001891 | 0.002140 | 0.001931 |
| mp_max_element_2.test | RUN | 0.039363 | 0.077419 | 0.130029 | 0.000939 | 0.000844 | 0.001632 |
| mp_max_element_q.test | RUN | 0.254668 | 0.916753 | 0.955724 | 0.001885 | 0.002047 | 0.001852 |
| mp_max_element_q_2.test | RUN | 0.039640 | 0.079074 | 0.143623 | 0.000764 | 0.000886 | 0.001727 |
| mp_nth_element.test | RUN | 0.276620 | 1.281221 | 1.161942 | 0.001813 | 0.001900 | 0.001823 |
| mp_nth_element_q.test | RUN | 0.263861 | 1.284700 | 1.075673 | 0.001949 | 0.001936 | 0.001593 |
| mp_back.test | RUN | 0.273614 | 1.045322 | 1.082360 | 0.001674 | 0.001930 | 0.002010 |
| mp_back_2.test | RUN | 0.040057 | 0.076411 | 0.143160 | 0.000701 | 0.000787 | 0.001814 |
| mp_pop_back.test | RUN | 0.748544 | 6.800476 | 2.138863 | 0.002246 | 0.001848 | 0.002026 |
| mp_pop_back_2.test | RUN | 0.037495 | 0.080649 | 0.126588 | 0.000878 | 0.000932 | 0.002018 |
| mp_flatten.test | RUN | 0.317111 | 2.426553 | 1.469394 | 0.001842 | 0.002001 | 0.001910 |
| mp_rotate_left.test | RUN | 0.309182 | 2.618176 | 1.490971 | 0.001742 | 0.002158 | 0.001433 |
| mp_rotate_right.test | RUN | 0.318417 | 2.618657 | 1.482099 | 0.002006 | 0.002020 | 0.001748 |
| mp_power_set.test | RUN | 0.299949 | 2.560783 | 1.485784 | 0.002059 | 0.002008 | 0.001833 |
| mp_partial_sum.test | RUN | 0.427505 | 3.352750 | 1.661579 | 0.002210 | 0.001884 | 0.001796 |
| mp_iterate.test | RUN | 0.274008 | 1.037349 | 1.188559 | 0.001741 | 0.002010 | 0.001797 |
| mp_pairwise_fold.test | RUN | 0.303191 | 2.337541 | 1.518391 | 0.001942 | 0.002116 | 0.001663 |
| mp_pairwise_fold_q.test | RUN | 0.248379 | 0.702915 | 0.940619 | 0.002070 | 0.001922 | 0.002040 |
| mp_sliding_fold.test | RUN | 0.621750 | 4.383353 | 2.729692 | 0.002016 | 0.002078 | 0.001735 |
| mp_sliding_fold_q.test | RUN | 0.600810 | 4.398418 | 2.712599 | 0.001934 | 0.002102 | 0.001948 |
| mp_intersperse.test | RUN | 0.301927 | 1.684151 | 1.346540 | 0.001930 | 0.002008 | 0.001954 |
| mp_split.test | RUN | 0.431339 | 3.188118 | 1.759753 | 0.001997 | 0.001940 | 0.001769 |
| mp_join.test | RUN | 0.317256 | 2.670123 | 1.561724 | 0.002076 | 0.002028 | 0.002032 |
| integral.test | RUN | 0.255479 | 1.212917 | 1.006939 | 0.001944 | 0.002156 | 0.002024 |
| mp_value.test | RUN | 0.016574 | 0.042035 | 0.064905 | 0.000799 | 0.000769 | 0.001900 |
| mp_identity.test | RUN | 0.254093 | 1.137957 | 0.962660 | 0.002014 | 0.001864 | 0.002008 |
| mp_inherit.test | RUN | 0.231843 | 0.808519 | 0.854359 | 0.002040 | 0.002018 | 0.002032 |
| mp_if.test | RUN | 0.239464 | 0.909673 | 0.898121 | 0.001923 | 0.002042 | 0.001926 |
| mp_if_sf.test | RUN | 0.230629 | 0.672980 | 0.818896 | 0.001856 | 0.002142 | 0.001994 |
| mp_eval_if.test | RUN | 0.239790 | 0.980252 | 0.922490 | 0.002258 | 0.001963 | 0.001739 |
| mp_eval_if_sf.test | RUN | 0.230795 | 0.700762 | 0.836390 | 0.001899 | 0.001776 | 0.002138 |
| mp_valid.test | RUN | 0.241516 | 0.721279 | 0.860141 | 0.001956 | 0.001662 | 0.002239 |
| mp_defer.test | RUN | 0.251592 | 1.165544 | 1.003064 | 0.001746 | 0.002014 | 0.002042 |
| mp_quote.test | RUN | 0.254640 | 1.179754 | 1.014126 | 0.002042 | 0.002008 | 0.001996 |
| mp_invoke_q.test | RUN | 0.257953 | 1.536499 | 1.124524 | 0.002030 | 0.001979 | 0.001716 |
| mp_invoke_q_sf.test | RUN | 0.222579 | 0.679164 | 0.831024 | 0.001854 | 0.002092 | 0.002012 |
| mp_quote_trait.test | RUN | 0.245046 | 1.286859 | 0.984024 | 0.002090 | 0.001916 | 0.002095 |
| mp_cond.test | RUN | 0.233944 | 0.816807 | 0.885831 | 0.002056 | 0.002000 | 0.001964 |
| mp_cond_sf.test | RUN | 0.222139 | 0.687900 | 0.828970 | 0.002051 | 0.001817 | 0.001884 |
| mp_not_fn.test | RUN | 0.232700 | 0.704911 | 0.834706 | 0.001876 | 0.001984 | 0.002084 |
| mp_eval_if_not.test | RUN | 0.243041 | 0.980588 | 0.927040 | 0.001912 | 0.002116 | 0.002004 |
| mp_eval_or.test | RUN | 0.241188 | 0.538944 | 0.864940 | 0.002118 | 0.002112 | 0.001994 |
| mp_compose.test | RUN | 0.247940 | 1.600646 | 1.107059 | 0.001840 | 0.001713 | 0.002070 |
| mp_valid_and_true.test | RUN | 0.240052 | 0.838688 | 0.910711 | 0.001836 | 0.002178 | 0.001776 |
| mp_compose_sf.test | COMPILE | 0.058329 | 0.103974 | 0.185269 | — | — | — |
| integer_sequence.test | RUN | 0.275302 | 1.541131 | 1.208599 | 0.001721 | 0.001910 | 0.002012 |
| tuple_for_each.test | RUN | 0.245652 | 0.614598 | 0.878611 | 0.001989 | 0.001923 | 0.002090 |
| tuple_for_each_cx.test | COMPILE | 0.045848 | 0.088230 | 0.163555 | — | — | — |
| tuple_apply.test | RUN | 0.243275 | 0.596573 | 0.951766 | 0.002090 | 0.001975 | 0.001694 |
| tuple_apply_cx.test | COMPILE | 0.063323 | 0.126839 | 0.223509 | — | — | — |
| construct_from_tuple.test | RUN | 0.245136 | 0.681248 | 0.894116 | 0.001993 | 0.001946 | 0.002134 |
| construct_from_tuple_cx.test | COMPILE | 0.064459 | 0.124711 | 0.191879 | — | — | — |
| tuple_transform.test | RUN | 0.392580 | 1.294630 | 1.788483 | 0.001718 | 0.001791 | 0.001870 |
| tuple_transform_2.test | RUN | 0.351820 | 0.972799 | 1.642707 | 0.002016 | 0.001805 | 0.001768 |
| tuple_transform_cx.test | COMPILE | 0.055502 | 0.117318 | 0.227367 | — | — | — |
| mp_set_contains.test | RUN | 0.245558 | 0.840411 | 0.944636 | 0.001780 | 0.001873 | 0.001992 |
| mp_set_push_back.test | RUN | 0.310371 | 2.535809 | 1.501914 | 0.002045 | 0.001881 | 0.002031 |
| mp_set_push_front.test | RUN | 0.422830 | 2.968482 | 1.652842 | 0.001893 | 0.002135 | 0.001954 |
| mp_is_set.test | RUN | 0.240094 | 0.826630 | 0.888519 | 0.001812 | 0.002010 | 0.001963 |
| mp_set_union.test | RUN | 0.305374 | 2.115932 | 1.407073 | 0.001842 | 0.001942 | 0.002062 |
| mp_set_union_sf.test | RUN | 0.228893 | 0.677334 | 0.870043 | 0.002010 | 0.001927 | 0.001950 |
| mp_set_difference.test | RUN | 0.280452 | 1.679187 | 1.209182 | 0.001732 | 0.001964 | 0.002010 |
| mp_set_difference_sf.test | RUN | 0.237951 | 0.700112 | 0.852080 | 0.001791 | 0.001955 | 0.001714 |
| mp_set_intersection.test | RUN | 0.272423 | 1.663940 | 1.181379 | 0.001728 | 0.001912 | 0.001984 |
| mp_set_intersection_sf.test | RUN | 0.234098 | 0.680851 | 0.844722 | 0.001836 | 0.001919 | 0.002065 |
| mp_all.test | RUN | 0.241018 | 0.831291 | 0.910284 | 0.001746 | 0.001818 | 0.002056 |
| mp_all_2.test | RUN | 0.678336 | 1.759033 | 1.955097 | 0.001816 | 0.002252 | 0.001947 |
| mp_and.test | RUN | 0.239158 | 0.802899 | 0.887213 | 0.001881 | 0.001926 | 0.001952 |
| mp_any.test | RUN | 0.239795 | 0.833211 | 0.873987 | 0.001694 | 0.001928 | 0.001841 |
| mp_any_2.test | RUN | 0.680470 | 1.750769 | 1.987195 | 0.001982 | 0.002108 | 0.001957 |
| mp_or.test | RUN | 0.238356 | 0.817996 | 0.890121 | 0.001982 | 0.002146 | 0.001796 |
| mp_same.test | RUN | 0.458267 | 1.335357 | 1.360802 | 0.001956 | 0.001734 | 0.001930 |
| mp_plus.test | RUN | 0.262567 | 0.929533 | 0.922958 | 0.001812 | 0.001770 | 0.001866 |
| mp_less.test | RUN | 0.241173 | 0.827873 | 0.822365 | 0.002405 | 0.001931 | 0.002066 |
| mp_min.test | RUN | 0.243864 | 0.774078 | 0.863453 | 0.001872 | 0.002083 | 0.001937 |
| mp_max.test | RUN | 0.240480 | 0.836720 | 0.900669 | 0.001768 | 0.001736 | 0.001758 |
| mp_similar.test | RUN | 0.250401 | 0.834539 | 0.887110 | 0.001836 | 0.001744 | 0.001610 |
| mp_map_find.test | RUN | 0.279825 | 1.522767 | 1.182886 | 0.002040 | 0.001718 | 0.001916 |
| mp_map_find_2.test | RUN | 0.258086 | 0.600676 | 1.005405 | 0.001791 | 0.001942 | 0.002052 |
| mp_map_find_3.test | RUN | 0.254996 | 0.598194 | 1.037495 | 0.001776 | 0.002090 | 0.001800 |
| mp_map_find_4.test | RUN | 0.248069 | 0.557653 | 0.959222 | 0.001821 | 0.001621 | 0.001717 |
| mp_map_contains.test | RUN | 0.244575 | 0.853330 | 0.893735 | 0.001972 | 0.002124 | 0.002012 |
| mp_map_insert.test | RUN | 0.314154 | 2.790837 | 1.604447 | 0.001873 | 0.002388 | 0.002018 |
| mp_map_replace.test | RUN | 0.443038 | 3.156468 | 1.802170 | 0.001861 | 0.002074 | 0.001789 |
| mp_map_erase.test | RUN | 0.319030 | 2.349746 | 1.564160 | 0.001813 | 0.002097 | 0.001796 |
| mp_map_update.test | RUN | 0.271123 | 1.533603 | 1.191231 | 0.002020 | 0.001972 | 0.001747 |
| mp_map_update_q.test | RUN | 0.280329 | 1.565341 | 1.209889 | 0.001780 | 0.002046 | 0.001894 |
| mp_map_keys.test | RUN | 0.279382 | 1.402004 | 1.188837 | 0.001750 | 0.001831 | 0.001798 |
| mp_is_map.test | RUN | 0.254950 | 0.862286 | 1.000858 | 0.001672 | 0.001839 | 0.001625 |
| mp_bind.test | RUN | 0.310162 | 2.494099 | 1.404958 | 0.002030 | 0.002014 | 0.002126 |
| mp_bind_q.test | RUN | 0.283308 | 1.536028 | 1.182377 | 0.001942 | 0.001934 | 0.001772 |
| mp_bind_front.test | RUN | 0.272687 | 1.709142 | 1.095473 | 0.001820 | 0.002066 | 0.001720 |
| mp_bind_back.test | RUN | 0.268465 | 1.713441 | 1.140885 | 0.001725 | 0.001820 | 0.001988 |
| mp_lambda.test | RUN | 0.614435 | 4.970777 | 2.812780 | 0.002002 | 0.001422 | 0.001862 |
| mpl.test | RUN | 0.541817 | 1.330786 | 2.273945 | 0.002012 | 0.001571 | 0.001936 |
| mpl_list.test | RUN | 0.297161 | 1.019000 | 1.113440 | 0.001660 | 0.001986 | 0.002044 |
| mpl_tuple.test | RUN | 0.309713 | 1.046909 | 1.110451 | 0.001700 | 0.002009 | 0.001922 |
| version.test | RUN | 0.157065 | 0.379210 | 0.568527 | 0.002034 | 0.002097 | 0.001692 |
| mp11_version.test | RUN | 0.192685 | 0.449754 | 0.678193 | 0.001831 | 0.002086 | 0.001558 |
| list_version.test | RUN | 0.164825 | 0.387776 | 0.608507 | 0.001704 | 0.001929 | 0.001786 |
| algorithm_version.test | RUN | 0.176890 | 0.414849 | 0.656482 | 0.001936 | 0.001700 | 0.001614 |
| integral_version.test | RUN | 0.156232 | 0.386357 | 0.593270 | 0.002057 | 0.002010 | 0.001973 |
| utility_version.test | RUN | 0.163570 | 0.388164 | 0.600909 | 0.001680 | 0.001784 | 0.001814 |
| function_version.test | RUN | 0.167701 | 0.383061 | 0.581920 | 0.001767 | 0.001930 | 0.001936 |
| map_version.test | RUN | 0.176245 | 0.424602 | 0.633160 | 0.001937 | 0.001950 | 0.001926 |
| set_version.test | RUN | 0.165789 | 0.395353 | 0.578990 | 0.001844 | 0.001938 | 0.002108 |
| bind_version.test | RUN | 0.181942 | 0.411242 | 0.638107 | 0.001820 | 0.001896 | 0.001926 |
| integer_sequence_version.test | RUN | 0.158945 | 0.383010 | 0.527802 | 0.001866 | 0.001904 | 0.001387 |
| tuple_version.test | RUN | 0.173252 | 0.414781 | 0.416980 | 0.001486 | 0.002114 | 0.001323 |
| mpl_version.test | RUN | 0.116490 | 0.278611 | 0.556152 | 0.001425 | 0.001520 | 0.001590 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.999×, 1.004× | 1.012× |
| clang | 1.087× | 1.088×, 1.087× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001120s | 0.001106s | 0.001128s | byte equality observed |
| bind_version.test | 10 | 0.001129s | 0.001108s | 0.001118s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001132s | 0.001126s | 0.001136s | byte equality observed |
| function_version.test | 10 | 0.001125s | 0.001102s | 0.001126s | byte equality observed |
| integer_sequence.test | 10 | 0.001123s | 0.001121s | 0.001128s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001115s | 0.001090s | 0.001173s | byte equality observed |
| integral.test | 10 | 0.001127s | 0.001092s | 0.001206s | byte equality observed |
| integral_version.test | 10 | 0.001101s | 0.001078s | 0.001196s | byte equality observed |
| list_version.test | 10 | 0.001119s | 0.001081s | 0.001274s | byte equality observed |
| map_version.test | 10 | 0.001120s | 0.001091s | 0.001193s | byte equality observed |
| mp11_version.test | 10 | 0.001117s | 0.001106s | 0.001218s | byte equality observed |
| mp_all.test | 10 | 0.001123s | 0.001094s | 0.001206s | byte equality observed |
| mp_all_2.test | 10 | 0.001126s | 0.001100s | 0.001196s | byte equality observed |
| mp_all_of.test | 10 | 0.001117s | 0.001124s | 0.001173s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001119s | 0.001111s | 0.001244s | byte equality observed |
| mp_and.test | 10 | 0.001151s | 0.001137s | 0.001188s | byte equality observed |
| mp_any.test | 10 | 0.001155s | 0.001122s | 0.001209s | byte equality observed |
| mp_any_2.test | 10 | 0.001187s | 0.001107s | 0.001200s | byte equality observed |
| mp_any_of.test | 10 | 0.001173s | 0.001100s | 0.001218s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001168s | 0.001109s | 0.001195s | byte equality observed |
| mp_append.test | 10 | 0.001200s | 0.001137s | 0.001171s | byte equality observed |
| mp_append_2.test | 10 | 0.001244s | 0.001156s | 0.001202s | byte equality observed |
| mp_append_3.test | 10 | 0.000580s | 0.000535s | 0.001217s | byte equality observed |
| mp_append_sf.test | 10 | 0.001214s | 0.001153s | 0.001188s | byte equality observed |
| mp_apply_q.test | 10 | 0.001190s | 0.001184s | 0.001245s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001237s | 0.001259s | 0.001210s | byte equality observed |
| mp_assign.test | 10 | 0.001206s | 0.001202s | 0.001223s | byte equality observed |
| mp_assign_2.test | 10 | 0.000568s | 0.000589s | 0.001199s | byte equality observed |
| mp_at.test | 10 | 0.001228s | 0.001221s | 0.001209s | byte equality observed |
| mp_at_2.test | 10 | 0.000569s | 0.000581s | 0.001176s | byte equality observed |
| mp_at_sf.test | 10 | 0.001198s | 0.001244s | 0.001193s | byte equality observed |
| mp_back.test | 10 | 0.001216s | 0.001228s | 0.001218s | byte equality observed |
| mp_back_2.test | 10 | 0.000588s | 0.000561s | 0.001200s | byte equality observed |
| mp_bind.test | 10 | 0.001209s | 0.001231s | 0.001216s | byte equality observed |
| mp_bind_back.test | 10 | 0.001207s | 0.001180s | 0.001228s | byte equality observed |
| mp_bind_front.test | 10 | 0.001227s | 0.001235s | 0.001213s | byte equality observed |
| mp_bind_q.test | 10 | 0.001209s | 0.001207s | 0.001230s | byte equality observed |
| mp_clear.test | 10 | 0.001225s | 0.001256s | 0.001239s | byte equality observed |
| mp_clear_2.test | 10 | 0.000595s | 0.000573s | 0.001191s | byte equality observed |
| mp_compose.test | 10 | 0.001199s | 0.001204s | 0.001166s | byte equality observed |
| mp_cond.test | 10 | 0.001189s | 0.001237s | 0.001221s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001218s | 0.001195s | 0.001200s | byte equality observed |
| mp_contains.test | 10 | 0.001222s | 0.001249s | 0.001190s | byte equality observed |
| mp_copy_if.test | 10 | 0.001241s | 0.001216s | 0.001212s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001210s | 0.001238s | 0.001208s | byte equality observed |
| mp_count.test | 10 | 0.001239s | 0.001221s | 0.001199s | byte equality observed |
| mp_count_if.test | 10 | 0.001184s | 0.001222s | 0.001227s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001163s | 0.001194s | 0.001219s | byte equality observed |
| mp_defer.test | 10 | 0.001177s | 0.001248s | 0.001233s | byte equality observed |
| mp_drop.test | 10 | 0.001240s | 0.001240s | 0.001228s | byte equality observed |
| mp_drop_2.test | 10 | 0.000575s | 0.000581s | 0.001240s | byte equality observed |
| mp_empty.test | 10 | 0.001215s | 0.001234s | 0.001228s | byte equality observed |
| mp_empty_2.test | 10 | 0.000583s | 0.000565s | 0.001157s | byte equality observed |
| mp_erase.test | 10 | 0.001228s | 0.001260s | 0.001179s | byte equality observed |
| mp_erase_2.test | 10 | 0.000571s | 0.000581s | 0.001207s | byte equality observed |
| mp_eval_if.test | 10 | 0.001232s | 0.001209s | 0.001158s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001211s | 0.001269s | 0.001187s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001276s | 0.001190s | 0.001225s | byte equality observed |
| mp_eval_or.test | 10 | 0.001214s | 0.001195s | 0.001158s | byte equality observed |
| mp_fill.test | 10 | 0.001206s | 0.001215s | 0.001220s | byte equality observed |
| mp_fill_2.test | 10 | 0.000571s | 0.000569s | 0.001247s | byte equality observed |
| mp_filter.test | 10 | 0.001221s | 0.001228s | 0.001230s | byte equality observed |
| mp_find.test | 10 | 0.001242s | 0.001235s | 0.001252s | byte equality observed |
| mp_find_if.test | 10 | 0.001234s | 0.001281s | 0.001213s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001239s | 0.001247s | 0.001218s | byte equality observed |
| mp_flatten.test | 10 | 0.001185s | 0.001230s | 0.001187s | byte equality observed |
| mp_fold.test | 10 | 0.001237s | 0.001183s | 0.001251s | byte equality observed |
| mp_fold_q.test | 10 | 0.001195s | 0.001195s | 0.001190s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001266s | 0.001222s | 0.001182s | byte equality observed |
| mp_for_each.test | 10 | 0.001232s | 0.001177s | 0.001196s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001186s | 0.001227s | 0.001240s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001201s | 0.001257s | 0.001212s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001226s | 0.001196s | 0.001227s | byte equality observed |
| mp_front.test | 10 | 0.001222s | 0.001272s | 0.001182s | byte equality observed |
| mp_front_2.test | 10 | 0.000572s | 0.000578s | 0.001196s | byte equality observed |
| mp_identity.test | 10 | 0.001187s | 0.001213s | 0.001214s | byte equality observed |
| mp_if.test | 10 | 0.001186s | 0.001213s | 0.001225s | byte equality observed |
| mp_if_sf.test | 10 | 0.001198s | 0.001229s | 0.001222s | byte equality observed |
| mp_inherit.test | 10 | 0.001187s | 0.001236s | 0.001159s | byte equality observed |
| mp_insert.test | 10 | 0.001243s | 0.001254s | 0.001173s | byte equality observed |
| mp_insert_2.test | 10 | 0.000574s | 0.000593s | 0.001263s | byte equality observed |
| mp_intersperse.test | 10 | 0.001254s | 0.001216s | 0.001202s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001222s | 0.001222s | 0.001233s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001208s | 0.001177s | 0.001223s | byte equality observed |
| mp_iota.test | 10 | 0.001250s | 0.001199s | 0.001262s | byte equality observed |
| mp_iota_2.test | 10 | 0.001222s | 0.001204s | 0.001194s | byte equality observed |
| mp_is_list.test | 10 | 0.001187s | 0.001228s | 0.001230s | byte equality observed |
| mp_is_map.test | 10 | 0.001243s | 0.001233s | 0.001188s | byte equality observed |
| mp_is_set.test | 10 | 0.001196s | 0.001180s | 0.001257s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001208s | 0.001209s | 0.001233s | byte equality observed |
| mp_iterate.test | 10 | 0.001176s | 0.001202s | 0.001231s | byte equality observed |
| mp_join.test | 10 | 0.001195s | 0.001261s | 0.001198s | byte equality observed |
| mp_lambda.test | 10 | 0.001249s | 0.001227s | 0.001215s | byte equality observed |
| mp_less.test | 10 | 0.001239s | 0.001201s | 0.001175s | byte equality observed |
| mp_list_c.test | 10 | 0.001220s | 0.001236s | 0.001191s | byte equality observed |
| mp_list_v.test | 10 | 0.000571s | 0.000564s | 0.001186s | byte equality observed |
| mp_map_contains.test | 10 | 0.001230s | 0.001250s | 0.001181s | byte equality observed |
| mp_map_erase.test | 10 | 0.001211s | 0.001236s | 0.001227s | byte equality observed |
| mp_map_find.test | 10 | 0.001251s | 0.001197s | 0.001253s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001213s | 0.001223s | 0.001228s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001199s | 0.001255s | 0.001230s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001213s | 0.001207s | 0.001207s | byte equality observed |
| mp_map_insert.test | 10 | 0.001216s | 0.001169s | 0.001225s | byte equality observed |
| mp_map_keys.test | 10 | 0.001253s | 0.001189s | 0.001240s | byte equality observed |
| mp_map_replace.test | 10 | 0.001203s | 0.001261s | 0.001231s | byte equality observed |
| mp_map_update.test | 10 | 0.001240s | 0.001206s | 0.001199s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001187s | 0.001268s | 0.001216s | byte equality observed |
| mp_max.test | 10 | 0.001218s | 0.001236s | 0.001234s | byte equality observed |
| mp_max_element.test | 10 | 0.001218s | 0.001257s | 0.001191s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000576s | 0.000580s | 0.001194s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001237s | 0.001232s | 0.001174s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000571s | 0.000560s | 0.001201s | byte equality observed |
| mp_min.test | 10 | 0.001197s | 0.001200s | 0.001182s | byte equality observed |
| mp_min_element.test | 10 | 0.001204s | 0.001248s | 0.001199s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000575s | 0.000581s | 0.001213s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001222s | 0.001214s | 0.001179s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000567s | 0.000579s | 0.001170s | byte equality observed |
| mp_none_of.test | 10 | 0.001223s | 0.001268s | 0.001192s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001209s | 0.001234s | 0.001180s | byte equality observed |
| mp_not_fn.test | 10 | 0.001247s | 0.001224s | 0.001187s | byte equality observed |
| mp_nth_element.test | 10 | 0.001221s | 0.001260s | 0.001201s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001211s | 0.001282s | 0.001167s | byte equality observed |
| mp_or.test | 10 | 0.001238s | 0.001194s | 0.001152s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001212s | 0.001198s | 0.001225s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001256s | 0.001191s | 0.001227s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001236s | 0.001214s | 0.001236s | byte equality observed |
| mp_partition.test | 10 | 0.001201s | 0.001233s | 0.001216s | byte equality observed |
| mp_partition_q.test | 10 | 0.001224s | 0.001209s | 0.001223s | byte equality observed |
| mp_plus.test | 10 | 0.001218s | 0.001221s | 0.001235s | byte equality observed |
| mp_pop_back.test | 10 | 0.001239s | 0.001242s | 0.001228s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000555s | 0.000576s | 0.001155s | byte equality observed |
| mp_pop_front.test | 10 | 0.001196s | 0.001255s | 0.001186s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000572s | 0.000585s | 0.001227s | byte equality observed |
| mp_power_set.test | 10 | 0.001246s | 0.001187s | 0.001222s | byte equality observed |
| mp_product.test | 10 | 0.001215s | 0.001247s | 0.001238s | byte equality observed |
| mp_push_back.test | 10 | 0.001208s | 0.001238s | 0.001201s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000578s | 0.000578s | 0.001214s | byte equality observed |
| mp_push_front.test | 10 | 0.001221s | 0.001248s | 0.001197s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000579s | 0.000557s | 0.001210s | byte equality observed |
| mp_quote.test | 10 | 0.001199s | 0.001259s | 0.001204s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001200s | 0.001247s | 0.001232s | byte equality observed |
| mp_remove.test | 10 | 0.001213s | 0.001271s | 0.001271s | byte equality observed |
| mp_remove_if.test | 10 | 0.001174s | 0.001288s | 0.001220s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001227s | 0.001237s | 0.001214s | byte equality observed |
| mp_rename.test | 10 | 0.001215s | 0.001238s | 0.001221s | byte equality observed |
| mp_rename_2.test | 10 | 0.000595s | 0.000585s | 0.001189s | byte equality observed |
| mp_rename_v.test | 10 | 0.000596s | 0.000571s | 0.001149s | byte equality observed |
| mp_repeat.test | 10 | 0.001255s | 0.001261s | 0.001201s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000592s | 0.000577s | 0.001135s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001204s | 0.001256s | 0.001180s | byte equality observed |
| mp_replace.test | 10 | 0.001185s | 0.001225s | 0.001218s | byte equality observed |
| mp_replace_at.test | 10 | 0.001184s | 0.001172s | 0.001243s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001188s | 0.001235s | 0.001228s | byte equality observed |
| mp_replace_front.test | 10 | 0.001223s | 0.001227s | 0.001170s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000587s | 0.000600s | 0.001170s | byte equality observed |
| mp_replace_if.test | 10 | 0.001172s | 0.001212s | 0.001216s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001239s | 0.001213s | 0.001236s | byte equality observed |
| mp_replace_second.test | 10 | 0.001237s | 0.001253s | 0.001174s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000576s | 0.000572s | 0.001319s | byte equality observed |
| mp_replace_third.test | 10 | 0.001210s | 0.001225s | 0.001208s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000578s | 0.000579s | 0.001195s | byte equality observed |
| mp_reverse.test | 10 | 0.001268s | 0.001268s | 0.001191s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001220s | 0.001249s | 0.001205s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001198s | 0.001195s | 0.001207s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001209s | 0.001220s | 0.001253s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001252s | 0.001229s | 0.001205s | byte equality observed |
| mp_same.test | 10 | 0.001243s | 0.001243s | 0.001223s | byte equality observed |
| mp_second.test | 10 | 0.001231s | 0.001245s | 0.001224s | byte equality observed |
| mp_second_2.test | 10 | 0.000563s | 0.000579s | 0.001197s | byte equality observed |
| mp_set_contains.test | 10 | 0.001213s | 0.001206s | 0.001234s | byte equality observed |
| mp_set_difference.test | 10 | 0.001232s | 0.001215s | 0.001228s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001269s | 0.001251s | 0.001228s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001207s | 0.001214s | 0.001240s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001200s | 0.001238s | 0.001258s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001214s | 0.001256s | 0.001187s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001237s | 0.001176s | 0.001178s | byte equality observed |
| mp_set_union.test | 10 | 0.001238s | 0.001188s | 0.001224s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001237s | 0.001256s | 0.001233s | byte equality observed |
| mp_similar.test | 10 | 0.001221s | 0.001216s | 0.001190s | byte equality observed |
| mp_size.test | 10 | 0.001219s | 0.001227s | 0.001174s | byte equality observed |
| mp_size_2.test | 10 | 0.000579s | 0.000576s | 0.001200s | byte equality observed |
| mp_slice.test | 10 | 0.001260s | 0.001230s | 0.001219s | byte equality observed |
| mp_slice_2.test | 10 | 0.000571s | 0.000584s | 0.001135s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001239s | 0.001259s | 0.001196s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001267s | 0.001200s | 0.001253s | byte equality observed |
| mp_sort.test | 10 | 0.001196s | 0.001177s | 0.001205s | byte equality observed |
| mp_sort_q.test | 10 | 0.001208s | 0.001218s | 0.001173s | byte equality observed |
| mp_split.test | 10 | 0.001238s | 0.001250s | 0.001193s | byte equality observed |
| mp_starts_with.test | 10 | 0.001240s | 0.001247s | 0.001200s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001206s | 0.001198s | 0.001162s | byte equality observed |
| mp_take.test | 10 | 0.001232s | 0.001252s | 0.001167s | byte equality observed |
| mp_take_2.test | 10 | 0.000577s | 0.000588s | 0.001190s | byte equality observed |
| mp_third.test | 10 | 0.001232s | 0.001263s | 0.001202s | byte equality observed |
| mp_third_2.test | 10 | 0.000582s | 0.000591s | 0.001163s | byte equality observed |
| mp_transform.test | 10 | 0.001232s | 0.001221s | 0.001204s | byte equality observed |
| mp_transform_2.test | 10 | 0.001176s | 0.001188s | 0.001189s | byte equality observed |
| mp_transform_front.test | 10 | 0.001225s | 0.001274s | 0.001173s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000582s | 0.000583s | 0.001183s | byte equality observed |
| mp_transform_if.test | 10 | 0.001188s | 0.001217s | 0.001162s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001195s | 0.001243s | 0.001233s | byte equality observed |
| mp_transform_q.test | 10 | 0.001194s | 0.001257s | 0.001193s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001186s | 0.001288s | 0.001187s | byte equality observed |
| mp_transform_second.test | 10 | 0.001205s | 0.001252s | 0.001216s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000558s | 0.000598s | 0.001152s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001202s | 0.001187s | 0.001205s | byte equality observed |
| mp_transform_third.test | 10 | 0.001193s | 0.001223s | 0.001203s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000574s | 0.000577s | 0.001160s | byte equality observed |
| mp_unique.test | 10 | 0.001230s | 0.001227s | 0.001215s | byte equality observed |
| mp_unique_if.test | 10 | 0.001240s | 0.001219s | 0.001198s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001242s | 0.001263s | 0.001164s | byte equality observed |
| mp_valid.test | 10 | 0.001229s | 0.001285s | 0.001222s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001225s | 0.001253s | 0.001171s | byte equality observed |
| mp_value.test | 10 | 0.000570s | 0.000592s | 0.001152s | byte equality observed |
| mp_with_index.test | 9 | 0.001656s | 0.001581s | 0.001518s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000579s | 0.000573s | 0.001155s | byte equality observed |
| mpl.test | 10 | 0.001244s | 0.001182s | 0.001193s | byte equality observed |
| mpl_list.test | 10 | 0.001216s | 0.001207s | 0.001274s | byte equality observed |
| mpl_tuple.test | 10 | 0.001206s | 0.001233s | 0.001211s | byte equality observed |
| mpl_version.test | 10 | 0.001179s | 0.001232s | 0.001190s | byte equality observed |
| set_version.test | 10 | 0.001234s | 0.001198s | 0.001230s | byte equality observed |
| tuple_apply.test | 10 | 0.001216s | 0.001197s | 0.001176s | byte equality observed |
| tuple_for_each.test | 10 | 0.001268s | 0.001223s | 0.001240s | byte equality observed |
| tuple_transform.test | 10 | 0.001217s | 0.001294s | 0.001237s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001217s | 0.001281s | 0.001249s | byte equality observed |
| tuple_version.test | 10 | 0.001177s | 0.001285s | 0.001246s | byte equality observed |
| utility_version.test | 10 | 0.001217s | 0.001247s | 0.001247s | byte equality observed |
| version.test | 10 | 0.001220s | 0.001208s | 0.001214s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
