# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.051314 | 0.096170 | 0.186712 | — | — | — |
| complex_h.test | COMPILE | 0.213846 | 0.423909 | 0.736667 | — | — | — |
| mp_size.test | RUN | 0.247831 | 1.292296 | 0.869890 | 0.002146 | 0.001732 | 0.001814 |
| mp_size_2.test | RUN | 0.021561 | 0.046167 | 0.074572 | 0.000903 | 0.000872 | 0.001898 |
| mp_empty.test | RUN | 0.230297 | 0.820060 | 0.902185 | 0.001930 | 0.001913 | 0.001992 |
| mp_empty_2.test | RUN | 0.020586 | 0.050280 | 0.080492 | 0.000769 | 0.000778 | 0.001978 |
| mp_assign.test | RUN | 0.259005 | 1.685599 | 1.100302 | 0.001673 | 0.002062 | 0.001675 |
| mp_assign_2.test | RUN | 0.022174 | 0.048361 | 0.072494 | 0.000897 | 0.000851 | 0.001709 |
| mp_clear.test | RUN | 0.236964 | 0.739910 | 0.852201 | 0.001950 | 0.001826 | 0.001747 |
| mp_clear_2.test | RUN | 0.020274 | 0.048603 | 0.078931 | 0.000748 | 0.000666 | 0.001850 |
| mp_front.test | RUN | 0.242017 | 1.166592 | 1.028074 | 0.001982 | 0.002112 | 0.001818 |
| mp_front_2.test | RUN | 0.020792 | 0.045722 | 0.080913 | 0.000817 | 0.000802 | 0.001761 |
| mp_pop_front.test | RUN | 0.242992 | 1.195525 | 0.994085 | 0.002074 | 0.001786 | 0.002019 |
| mp_pop_front_2.test | RUN | 0.022432 | 0.045999 | 0.073183 | 0.000821 | 0.000870 | 0.002036 |
| mp_second.test | RUN | 0.236336 | 0.764340 | 0.929311 | 0.001798 | 0.002048 | 0.001962 |
| mp_second_2.test | RUN | 0.020974 | 0.049335 | 0.071552 | 0.000878 | 0.000865 | 0.001906 |
| mp_third.test | RUN | 0.236068 | 0.717044 | 0.864712 | 0.001896 | 0.001799 | 0.001954 |
| mp_third_2.test | RUN | 0.019601 | 0.048242 | 0.079414 | 0.000618 | 0.000696 | 0.001848 |
| mp_push_front.test | RUN | 0.298925 | 2.491312 | 1.503061 | 0.001714 | 0.001765 | 0.001978 |
| mp_push_front_2.test | RUN | 0.021698 | 0.049379 | 0.066707 | 0.000859 | 0.000799 | 0.001839 |
| mp_push_back.test | RUN | 0.304443 | 2.498395 | 1.514880 | 0.002156 | 0.001960 | 0.002044 |
| mp_push_back_2.test | RUN | 0.022837 | 0.045725 | 0.081264 | 0.000727 | 0.000867 | 0.001918 |
| mp_rename.test | RUN | 0.279205 | 2.330323 | 1.332532 | 0.002142 | 0.001607 | 0.001922 |
| mp_rename_2.test | RUN | 0.018800 | 0.047080 | 0.082096 | 0.000770 | 0.000927 | 0.001960 |
| mp_append.test | RUN | 0.294007 | 2.674714 | 1.384857 | 0.002115 | 0.001883 | 0.002112 |
| mp_append_2.test | RUN | 0.672105 | 5.879609 | 1.838078 | 0.001840 | 0.002114 | 0.001828 |
| mp_append_3.test | RUN | 0.021810 | 0.049545 | 0.080446 | 0.000891 | 0.000707 | 0.001795 |
| mp_append_sf.test | RUN | 0.226670 | 0.676598 | 0.799639 | 0.001835 | 0.001986 | 0.001947 |
| mp_replace_front.test | RUN | 0.275323 | 1.900948 | 1.163966 | 0.001570 | 0.001970 | 0.001664 |
| mp_replace_front_2.test | RUN | 0.020075 | 0.049247 | 0.079565 | 0.000670 | 0.000746 | 0.002033 |
| mp_replace_second.test | RUN | 0.258377 | 1.222539 | 1.053821 | 0.001708 | 0.001845 | 0.002147 |
| mp_replace_second_2.test | RUN | 0.020530 | 0.049828 | 0.083159 | 0.000779 | 0.000836 | 0.001820 |
| mp_replace_third.test | RUN | 0.258929 | 1.006969 | 1.046251 | 0.001932 | 0.001878 | 0.002074 |
| mp_replace_third_2.test | RUN | 0.020664 | 0.048155 | 0.081596 | 0.000770 | 0.000764 | 0.001870 |
| mp_apply_q.test | RUN | 0.285946 | 2.330804 | 1.304629 | 0.001866 | 0.001969 | 0.002156 |
| mp_apply_q_sf.test | RUN | 0.233241 | 0.694015 | 0.800456 | 0.002048 | 0.001960 | 0.001883 |
| mp_is_list.test | RUN | 0.235248 | 0.815886 | 0.874131 | 0.001937 | 0.001945 | 0.002080 |
| mp_list_c.test | RUN | 0.247043 | 0.974900 | 0.933620 | 0.001812 | 0.001934 | 0.001871 |
| mp_transform_front.test | RUN | 0.265886 | 1.906045 | 1.124458 | 0.001852 | 0.001877 | 0.001861 |
| mp_transform_front_2.test | RUN | 0.021869 | 0.049307 | 0.080369 | 0.000765 | 0.000852 | 0.002030 |
| mp_transform_second.test | RUN | 0.256760 | 1.643147 | 1.039667 | 0.001708 | 0.001887 | 0.001665 |
| mp_transform_second_2.test | RUN | 0.022591 | 0.048051 | 0.082035 | 0.000708 | 0.000843 | 0.001796 |
| mp_transform_third.test | RUN | 0.243922 | 1.240801 | 0.921343 | 0.001804 | 0.001917 | 0.001950 |
| mp_transform_third_2.test | RUN | 0.021578 | 0.048735 | 0.082518 | 0.000798 | 0.000779 | 0.001794 |
| mp_list_v.test | RUN | 0.022123 | 0.048814 | 0.069340 | 0.000766 | 0.000816 | 0.001940 |
| mp_rename_v.test | RUN | 0.022518 | 0.048791 | 0.082893 | 0.000676 | 0.000858 | 0.001628 |
| mp_is_value_list.test | RUN | 0.231321 | 0.518465 | 0.857869 | 0.001872 | 0.001788 | 0.001976 |
| mp_transform.test | RUN | 0.557213 | 3.915352 | 2.319150 | 0.002107 | 0.001892 | 0.002076 |
| mp_transform_2.test | RUN | 0.223668 | 0.500339 | 0.822283 | 0.001998 | 0.001972 | 0.001679 |
| mp_transform_q.test | RUN | 0.543189 | 3.756928 | 2.257060 | 0.001901 | 0.002014 | 0.001841 |
| mp_transform_q_2.test | RUN | 0.556413 | 1.234323 | 2.950732 | 0.002076 | 0.001799 | 0.002006 |
| mp_transform_sf.test | RUN | 0.252878 | 0.698729 | 0.937864 | 0.002052 | 0.001982 | 0.002143 |
| mp_transform_if.test | RUN | 0.286595 | 1.891235 | 1.311209 | 0.001924 | 0.001888 | 0.001970 |
| mp_transform_if_q.test | RUN | 0.297632 | 1.869171 | 1.284383 | 0.001790 | 0.001927 | 0.002042 |
| mp_filter.test | RUN | 0.269015 | 1.156427 | 1.024250 | 0.002043 | 0.001938 | 0.001826 |
| mp_fill.test | RUN | 0.249167 | 0.881850 | 0.935090 | 0.001990 | 0.002018 | 0.001960 |
| mp_fill_2.test | RUN | 0.035677 | 0.071985 | 0.132354 | 0.000735 | 0.000747 | 0.002047 |
| mp_count.test | RUN | 0.479238 | 1.993192 | 1.462453 | 0.001582 | 0.001850 | 0.001899 |
| mp_count_if.test | RUN | 0.487041 | 2.032737 | 1.632854 | 0.001778 | 0.001833 | 0.001925 |
| mp_count_if_q.test | RUN | 0.262257 | 1.379621 | 0.974123 | 0.001750 | 0.002083 | 0.002092 |
| mp_contains.test | RUN | 0.252516 | 0.845164 | 0.925620 | 0.001992 | 0.002101 | 0.001883 |
| mp_starts_with.test | RUN | 0.251442 | 0.846456 | 0.992014 | 0.001718 | 0.001826 | 0.001824 |
| mp_starts_with_sf.test | RUN | 0.243361 | 0.702540 | 0.900020 | 0.001984 | 0.002108 | 0.002074 |
| mp_repeat.test | RUN | 0.324731 | 3.381387 | 1.573533 | 0.001975 | 0.001874 | 0.001970 |
| mp_repeat_2.test | RUN | 0.040321 | 0.080209 | 0.148603 | 0.000741 | 0.000920 | 0.001705 |
| mp_repeat_3.test | RUN | 0.295775 | 0.462997 | 0.858125 | 0.001777 | 0.002063 | 0.001815 |
| mp_product.test | RUN | 0.284583 | 2.060948 | 1.273377 | 0.001966 | 0.002048 | 0.001978 |
| mp_drop.test | RUN | 0.283628 | 2.524283 | 1.415849 | 0.001758 | 0.001855 | 0.002132 |
| mp_drop_2.test | RUN | 0.042110 | 0.079561 | 0.140196 | 0.000722 | 0.000824 | 0.002014 |
| mp_iota.test | RUN | 0.288446 | 2.158573 | 1.250360 | 0.001833 | 0.001976 | 0.002016 |
| mp_iota_2.test | RUN | 0.303885 | 2.572570 | 1.383988 | 0.001962 | 0.002116 | 0.002042 |
| mp_at.test | RUN | 0.262694 | 1.115970 | 0.989552 | 0.001894 | 0.001904 | 0.002122 |
| mp_at_2.test | RUN | 0.038644 | 0.075151 | 0.149630 | 0.000729 | 0.000684 | 0.002087 |
| mp_at_sf.test | RUN | 0.241253 | 0.716583 | 0.881926 | 0.001786 | 0.002146 | 0.001700 |
| mp_take.test | RUN | 0.387093 | 3.317417 | 1.654314 | 0.001972 | 0.001857 | 0.001902 |
| mp_take_2.test | RUN | 0.039512 | 0.077404 | 0.149195 | 0.000831 | 0.000841 | 0.001694 |
| mp_slice.test | RUN | 0.490959 | 3.319819 | 2.089119 | 0.001824 | 0.001990 | 0.002066 |
| mp_slice_2.test | RUN | 0.038524 | 0.076900 | 0.134249 | 0.000884 | 0.000781 | 0.001959 |
| mp_replace.test | RUN | 0.296510 | 1.716401 | 1.346385 | 0.001649 | 0.001922 | 0.002084 |
| mp_replace_if.test | RUN | 0.284929 | 1.508919 | 1.251071 | 0.002099 | 0.001842 | 0.002029 |
| mp_replace_if_q.test | RUN | 0.285532 | 1.522923 | 1.273902 | 0.002126 | 0.001884 | 0.001997 |
| mp_copy_if.test | RUN | 0.288227 | 2.144605 | 1.187958 | 0.001851 | 0.001741 | 0.002082 |
| mp_copy_if_q.test | RUN | 0.286315 | 2.136660 | 1.181503 | 0.001794 | 0.001988 | 0.002136 |
| mp_remove.test | RUN | 0.284406 | 1.423903 | 1.235666 | 0.001936 | 0.001872 | 0.002053 |
| mp_remove_if.test | RUN | 0.299879 | 2.231827 | 1.269521 | 0.001967 | 0.002030 | 0.002006 |
| mp_remove_if_q.test | RUN | 0.302012 | 2.247305 | 1.268494 | 0.001886 | 0.001992 | 0.002047 |
| mp_partition.test | RUN | 0.301395 | 2.102165 | 1.353632 | 0.001698 | 0.001758 | 0.002024 |
| mp_partition_q.test | RUN | 0.307142 | 2.058495 | 1.336270 | 0.001973 | 0.001845 | 0.001976 |
| mp_sort.test | RUN | 0.292459 | 1.516995 | 1.196048 | 0.001734 | 0.001956 | 0.001989 |
| mp_sort_q.test | RUN | 0.266442 | 1.510075 | 1.190307 | 0.001953 | 0.002006 | 0.002012 |
| mp_find.test | RUN | 0.280732 | 1.621359 | 1.037820 | 0.002094 | 0.001777 | 0.002073 |
| mp_find_if.test | RUN | 0.258905 | 1.520532 | 0.984135 | 0.001944 | 0.001900 | 0.002072 |
| mp_find_if_q.test | RUN | 0.290611 | 1.702561 | 1.274374 | 0.002096 | 0.002029 | 0.002075 |
| mp_reverse.test | RUN | 0.542681 | 4.400642 | 2.200846 | 0.001872 | 0.001966 | 0.001746 |
| mp_fold.test | RUN | 0.948457 | 3.404038 | 5.455146 | 0.002142 | 0.002068 | 0.002030 |
| mp_fold_q.test | RUN | 0.278786 | 1.505411 | 1.155333 | 0.001867 | 0.001941 | 0.001607 |
| mp_fold_q_sf.test | RUN | 0.240641 | 0.735769 | 0.905383 | 0.001732 | 0.002019 | 0.002019 |
| mp_reverse_fold.test | RUN | 0.469738 | 3.264284 | 1.551415 | 0.002098 | 0.002178 | 0.001906 |
| mp_reverse_fold_q.test | RUN | 0.281970 | 1.807459 | 1.233130 | 0.001951 | 0.002031 | 0.001693 |
| mp_unique.test | RUN | 0.280684 | 1.657299 | 1.204325 | 0.001794 | 0.001894 | 0.001712 |
| mp_unique_if.test | RUN | 0.512510 | 3.385975 | 1.796475 | 0.001956 | 0.002085 | 0.001764 |
| mp_unique_if_q.test | RUN | 0.448049 | 3.329576 | 1.484694 | 0.001646 | 0.002116 | 0.001885 |
| mp_all_of.test | RUN | 0.647576 | 1.839233 | 1.976136 | 0.002050 | 0.002198 | 0.002132 |
| mp_all_of_q.test | RUN | 0.250986 | 0.822032 | 0.882064 | 0.001650 | 0.001926 | 0.002126 |
| mp_any_of.test | RUN | 0.616070 | 1.915203 | 1.961566 | 0.001954 | 0.002111 | 0.001866 |
| mp_any_of_q.test | RUN | 0.241711 | 0.789792 | 0.927023 | 0.002068 | 0.001900 | 0.002126 |
| mp_none_of.test | RUN | 0.613107 | 1.904822 | 1.877689 | 0.001621 | 0.002054 | 0.001968 |
| mp_none_of_q.test | RUN | 0.247857 | 0.836412 | 0.932106 | 0.002063 | 0.002138 | 0.002065 |
| mp_replace_at.test | RUN | 0.289618 | 1.589529 | 1.335208 | 0.001938 | 0.001898 | 0.002074 |
| mp_replace_at_c.test | RUN | 0.295761 | 1.691469 | 1.361699 | 0.001965 | 0.001986 | 0.002032 |
| mp_for_each.test | RUN | 0.292468 | 1.230229 | 1.522930 | 0.001915 | 0.001676 | 0.001963 |
| mp_insert.test | RUN | 0.459770 | 3.335934 | 1.807416 | 0.002040 | 0.001900 | 0.001556 |
| mp_insert_2.test | RUN | 0.041479 | 0.076401 | 0.145161 | 0.000713 | 0.000867 | 0.001994 |
| mp_erase.test | RUN | 0.520077 | 3.500407 | 2.183766 | 0.001857 | 0.002070 | 0.002034 |
| mp_erase_2.test | RUN | 0.037070 | 0.079131 | 0.143894 | 0.000748 | 0.000917 | 0.002028 |
| mp_with_index.test | RUN | 0.714380 | 7.228513 | 4.779819 | 0.002664 | 0.002436 | 0.002148 |
| mp_with_index_cx.test | RUN | 0.003861 | 0.022852 | 0.030356 | 0.000906 | 0.000950 | 0.001639 |
| mp_from_sequence.test | RUN | 0.287452 | 1.916934 | 1.271079 | 0.001763 | 0.001900 | 0.002012 |
| mp_from_sequence_2.test | RUN | 0.301823 | 2.239975 | 1.400076 | 0.002339 | 0.001839 | 0.002130 |
| mp_from_sequence_3.test | RUN | 0.253362 | 1.017436 | 0.947040 | 0.001813 | 0.002076 | 0.002102 |
| mp_min_element.test | RUN | 0.247951 | 0.926358 | 0.963639 | 0.001682 | 0.002010 | 0.002143 |
| mp_min_element_2.test | RUN | 0.038599 | 0.078422 | 0.144673 | 0.000783 | 0.000838 | 0.002046 |
| mp_min_element_q.test | RUN | 0.251811 | 0.910780 | 0.921461 | 0.001749 | 0.001861 | 0.002090 |
| mp_min_element_q_2.test | RUN | 0.039817 | 0.078506 | 0.132504 | 0.000785 | 0.000828 | 0.002023 |
| mp_max_element.test | RUN | 0.243605 | 0.921879 | 0.931031 | 0.001874 | 0.001969 | 0.002130 |
| mp_max_element_2.test | RUN | 0.038115 | 0.081245 | 0.129708 | 0.000703 | 0.000854 | 0.001536 |
| mp_max_element_q.test | RUN | 0.249041 | 0.908940 | 0.902939 | 0.001998 | 0.002065 | 0.001798 |
| mp_max_element_q_2.test | RUN | 0.038331 | 0.077579 | 0.138596 | 0.000673 | 0.000915 | 0.001792 |
| mp_nth_element.test | RUN | 0.270634 | 1.238889 | 1.182081 | 0.001842 | 0.001751 | 0.001773 |
| mp_nth_element_q.test | RUN | 0.269196 | 1.255064 | 1.167214 | 0.001874 | 0.001958 | 0.001828 |
| mp_back.test | RUN | 0.264971 | 1.050283 | 1.064034 | 0.001367 | 0.001928 | 0.001656 |
| mp_back_2.test | RUN | 0.039904 | 0.076820 | 0.145577 | 0.000705 | 0.000816 | 0.002056 |
| mp_pop_back.test | RUN | 0.736196 | 6.681425 | 2.126936 | 0.002054 | 0.001943 | 0.002049 |
| mp_pop_back_2.test | RUN | 0.040743 | 0.074313 | 0.131215 | 0.000876 | 0.000942 | 0.001773 |
| mp_flatten.test | RUN | 0.309606 | 2.405584 | 1.477436 | 0.001855 | 0.002028 | 0.001776 |
| mp_rotate_left.test | RUN | 0.301345 | 2.566091 | 1.474641 | 0.001757 | 0.001918 | 0.001738 |
| mp_rotate_right.test | RUN | 0.304394 | 2.573585 | 1.476984 | 0.002036 | 0.001842 | 0.001930 |
| mp_power_set.test | RUN | 0.305741 | 2.484975 | 1.469731 | 0.001876 | 0.001948 | 0.002036 |
| mp_partial_sum.test | RUN | 0.429310 | 3.307443 | 1.647113 | 0.001919 | 0.001863 | 0.001780 |
| mp_iterate.test | RUN | 0.280277 | 1.018656 | 1.200340 | 0.001756 | 0.001936 | 0.001833 |
| mp_pairwise_fold.test | RUN | 0.301893 | 2.258490 | 1.497632 | 0.001888 | 0.002030 | 0.001976 |
| mp_pairwise_fold_q.test | RUN | 0.252527 | 0.670242 | 0.870803 | 0.001799 | 0.001805 | 0.002071 |
| mp_sliding_fold.test | RUN | 0.619352 | 4.319924 | 2.677633 | 0.001706 | 0.001956 | 0.002045 |
| mp_sliding_fold_q.test | RUN | 0.614546 | 4.307992 | 2.638723 | 0.001798 | 0.002028 | 0.001738 |
| mp_intersperse.test | RUN | 0.302504 | 1.663003 | 1.312352 | 0.002024 | 0.001871 | 0.002112 |
| mp_split.test | RUN | 0.430862 | 3.122070 | 1.792556 | 0.001982 | 0.001986 | 0.001702 |
| mp_join.test | RUN | 0.322021 | 2.611438 | 1.617411 | 0.001815 | 0.001932 | 0.002120 |
| integral.test | RUN | 0.247490 | 1.185798 | 0.980724 | 0.001922 | 0.002085 | 0.001960 |
| mp_value.test | RUN | 0.015870 | 0.040028 | 0.057053 | 0.000688 | 0.000785 | 0.001945 |
| mp_identity.test | RUN | 0.246209 | 1.096534 | 0.954251 | 0.001916 | 0.001954 | 0.002034 |
| mp_inherit.test | RUN | 0.236918 | 0.794207 | 0.947950 | 0.001411 | 0.001921 | 0.001942 |
| mp_if.test | RUN | 0.242839 | 0.907904 | 0.844959 | 0.001944 | 0.002054 | 0.001456 |
| mp_if_sf.test | RUN | 0.227552 | 0.666294 | 0.802069 | 0.001960 | 0.001812 | 0.002048 |
| mp_eval_if.test | RUN | 0.240459 | 0.963095 | 0.942092 | 0.001835 | 0.001671 | 0.002113 |
| mp_eval_if_sf.test | RUN | 0.232345 | 0.694430 | 0.786876 | 0.001780 | 0.001990 | 0.001989 |
| mp_valid.test | RUN | 0.236356 | 0.699065 | 0.851066 | 0.001777 | 0.001764 | 0.002164 |
| mp_defer.test | RUN | 0.245360 | 1.144439 | 0.997655 | 0.001536 | 0.001972 | 0.002078 |
| mp_quote.test | RUN | 0.250912 | 1.162358 | 0.997008 | 0.001899 | 0.001942 | 0.001939 |
| mp_invoke_q.test | RUN | 0.268365 | 1.528964 | 1.134889 | 0.001772 | 0.001996 | 0.001522 |
| mp_invoke_q_sf.test | RUN | 0.228563 | 0.656264 | 0.831267 | 0.002024 | 0.001898 | 0.001637 |
| mp_quote_trait.test | RUN | 0.245501 | 1.253093 | 1.021447 | 0.002068 | 0.001904 | 0.002064 |
| mp_cond.test | RUN | 0.240637 | 0.783497 | 0.879015 | 0.001826 | 0.001857 | 0.001927 |
| mp_cond_sf.test | RUN | 0.222489 | 0.680980 | 0.854751 | 0.001756 | 0.002046 | 0.001907 |
| mp_not_fn.test | RUN | 0.231656 | 0.685317 | 0.863204 | 0.001906 | 0.001878 | 0.001887 |
| mp_eval_if_not.test | RUN | 0.236538 | 0.965257 | 0.875625 | 0.001997 | 0.001945 | 0.002112 |
| mp_eval_or.test | RUN | 0.231482 | 0.530580 | 0.852263 | 0.001826 | 0.001964 | 0.001780 |
| mp_compose.test | RUN | 0.248626 | 1.563077 | 1.059247 | 0.001810 | 0.001726 | 0.001938 |
| mp_valid_and_true.test | RUN | 0.236555 | 0.820635 | 0.904900 | 0.002018 | 0.002010 | 0.001736 |
| mp_compose_sf.test | COMPILE | 0.054071 | 0.103500 | 0.180780 | — | — | — |
| integer_sequence.test | RUN | 0.277901 | 1.543340 | 1.202520 | 0.001601 | 0.001908 | 0.001774 |
| tuple_for_each.test | RUN | 0.233791 | 0.593943 | 0.929784 | 0.001674 | 0.001888 | 0.002020 |
| tuple_for_each_cx.test | COMPILE | 0.044418 | 0.088396 | 0.144252 | — | — | — |
| tuple_apply.test | RUN | 0.247104 | 0.597612 | 0.943660 | 0.001982 | 0.001666 | 0.002026 |
| tuple_apply_cx.test | COMPILE | 0.064141 | 0.116681 | 0.224272 | — | — | — |
| construct_from_tuple.test | RUN | 0.245541 | 0.636394 | 0.897794 | 0.001879 | 0.001963 | 0.001978 |
| construct_from_tuple_cx.test | COMPILE | 0.063189 | 0.127089 | 0.186252 | — | — | — |
| tuple_transform.test | RUN | 0.372384 | 1.252938 | 1.761488 | 0.002064 | 0.001849 | 0.001648 |
| tuple_transform_2.test | RUN | 0.329053 | 0.940767 | 1.679403 | 0.001881 | 0.001603 | 0.001780 |
| tuple_transform_cx.test | COMPILE | 0.060336 | 0.119131 | 0.194756 | — | — | — |
| mp_set_contains.test | RUN | 0.247885 | 0.831074 | 0.918785 | 0.002006 | 0.001808 | 0.002022 |
| mp_set_push_back.test | RUN | 0.296271 | 2.474289 | 1.484646 | 0.002116 | 0.001915 | 0.001964 |
| mp_set_push_front.test | RUN | 0.413285 | 2.922321 | 1.668265 | 0.001998 | 0.001966 | 0.001780 |
| mp_is_set.test | RUN | 0.246469 | 0.812466 | 0.944823 | 0.001870 | 0.001966 | 0.001998 |
| mp_set_union.test | RUN | 0.296756 | 2.086055 | 1.389709 | 0.001870 | 0.001889 | 0.001798 |
| mp_set_union_sf.test | RUN | 0.232020 | 0.658079 | 0.859689 | 0.001829 | 0.002031 | 0.001888 |
| mp_set_difference.test | RUN | 0.285714 | 1.670972 | 1.186895 | 0.001864 | 0.002018 | 0.001621 |
| mp_set_difference_sf.test | RUN | 0.236630 | 0.685687 | 0.867822 | 0.001718 | 0.001965 | 0.002082 |
| mp_set_intersection.test | RUN | 0.277493 | 1.657695 | 1.195138 | 0.001674 | 0.001948 | 0.002102 |
| mp_set_intersection_sf.test | RUN | 0.235534 | 0.663519 | 0.878221 | 0.001908 | 0.001906 | 0.001876 |
| mp_all.test | RUN | 0.242522 | 0.817048 | 0.928026 | 0.001761 | 0.002120 | 0.001773 |
| mp_all_2.test | RUN | 0.651938 | 1.705286 | 2.019861 | 0.002050 | 0.002129 | 0.001980 |
| mp_and.test | RUN | 0.233482 | 0.819752 | 0.885913 | 0.001921 | 0.001869 | 0.001979 |
| mp_any.test | RUN | 0.244717 | 0.765964 | 0.926533 | 0.001918 | 0.002059 | 0.002106 |
| mp_any_2.test | RUN | 0.675786 | 1.696068 | 1.874103 | 0.001968 | 0.002081 | 0.001928 |
| mp_or.test | RUN | 0.241993 | 0.763684 | 0.928347 | 0.001970 | 0.001950 | 0.001881 |
| mp_same.test | RUN | 0.430364 | 1.358023 | 1.432115 | 0.001974 | 0.001723 | 0.001688 |
| mp_plus.test | RUN | 0.254385 | 0.913785 | 0.926472 | 0.001910 | 0.001748 | 0.001920 |
| mp_less.test | RUN | 0.240661 | 0.821020 | 0.821078 | 0.002002 | 0.002060 | 0.002084 |
| mp_min.test | RUN | 0.240033 | 0.754698 | 0.899121 | 0.001864 | 0.002082 | 0.001970 |
| mp_max.test | RUN | 0.250427 | 0.846669 | 0.934388 | 0.001797 | 0.001962 | 0.001668 |
| mp_similar.test | RUN | 0.228950 | 0.811994 | 0.910522 | 0.001834 | 0.001706 | 0.001888 |
| mp_map_find.test | RUN | 0.270019 | 1.487059 | 1.140233 | 0.001966 | 0.001695 | 0.001936 |
| mp_map_find_2.test | RUN | 0.262884 | 0.585929 | 1.023379 | 0.002004 | 0.001854 | 0.001757 |
| mp_map_find_3.test | RUN | 0.253538 | 0.590498 | 1.028944 | 0.001923 | 0.001685 | 0.001701 |
| mp_map_find_4.test | RUN | 0.246159 | 0.549940 | 0.910169 | 0.001854 | 0.001728 | 0.001827 |
| mp_map_contains.test | RUN | 0.239791 | 0.824098 | 0.923394 | 0.002037 | 0.002094 | 0.002177 |
| mp_map_insert.test | RUN | 0.324799 | 2.743492 | 1.588506 | 0.001935 | 0.001944 | 0.001659 |
| mp_map_replace.test | RUN | 0.428653 | 3.076336 | 1.788784 | 0.002152 | 0.002093 | 0.001596 |
| mp_map_erase.test | RUN | 0.325341 | 2.322474 | 1.526055 | 0.001861 | 0.001963 | 0.001638 |
| mp_map_update.test | RUN | 0.280522 | 1.530165 | 1.216812 | 0.001811 | 0.002055 | 0.001948 |
| mp_map_update_q.test | RUN | 0.278106 | 1.536588 | 1.188751 | 0.002006 | 0.002106 | 0.001704 |
| mp_map_keys.test | RUN | 0.278541 | 1.355688 | 1.172192 | 0.002072 | 0.001872 | 0.001726 |
| mp_is_map.test | RUN | 0.251377 | 0.841498 | 0.984830 | 0.001776 | 0.001845 | 0.001812 |
| mp_bind.test | RUN | 0.293690 | 2.426885 | 1.400319 | 0.001962 | 0.001946 | 0.002030 |
| mp_bind_q.test | RUN | 0.275732 | 1.518214 | 1.177705 | 0.002040 | 0.001955 | 0.001974 |
| mp_bind_front.test | RUN | 0.273448 | 1.647773 | 1.144106 | 0.001765 | 0.001985 | 0.001678 |
| mp_bind_back.test | RUN | 0.275914 | 1.666188 | 1.097932 | 0.001764 | 0.001866 | 0.002121 |
| mp_lambda.test | RUN | 0.635548 | 4.854796 | 2.780407 | 0.001868 | 0.001554 | 0.001664 |
| mpl.test | RUN | 0.547998 | 1.364394 | 2.304406 | 0.001929 | 0.001914 | 0.002149 |
| mpl_list.test | RUN | 0.301923 | 1.013321 | 1.095033 | 0.001542 | 0.001736 | 0.002056 |
| mpl_tuple.test | RUN | 0.303950 | 1.020924 | 1.098664 | 0.001742 | 0.001783 | 0.001771 |
| version.test | RUN | 0.158780 | 0.370992 | 0.548269 | 0.001736 | 0.001760 | 0.002238 |
| mp11_version.test | RUN | 0.195556 | 0.435545 | 0.685666 | 0.001820 | 0.001872 | 0.001874 |
| list_version.test | RUN | 0.165643 | 0.385049 | 0.576149 | 0.001818 | 0.002022 | 0.002056 |
| algorithm_version.test | RUN | 0.172594 | 0.406228 | 0.634601 | 0.001619 | 0.001886 | 0.001883 |
| integral_version.test | RUN | 0.159744 | 0.380257 | 0.560022 | 0.001828 | 0.002086 | 0.001895 |
| utility_version.test | RUN | 0.160905 | 0.380111 | 0.590853 | 0.001755 | 0.002010 | 0.002186 |
| function_version.test | RUN | 0.168153 | 0.382881 | 0.556730 | 0.001770 | 0.001933 | 0.002148 |
| map_version.test | RUN | 0.184668 | 0.405818 | 0.646144 | 0.001793 | 0.002002 | 0.001884 |
| set_version.test | RUN | 0.162112 | 0.391839 | 0.620223 | 0.001881 | 0.002085 | 0.001660 |
| bind_version.test | RUN | 0.177040 | 0.400119 | 0.614921 | 0.001854 | 0.002031 | 0.002010 |
| integer_sequence_version.test | RUN | 0.154112 | 0.376788 | 0.607739 | 0.001758 | 0.002016 | 0.001345 |
| tuple_version.test | RUN | 0.178890 | 0.401142 | 0.534394 | 0.001497 | 0.002064 | 0.001376 |
| mpl_version.test | RUN | 0.116920 | 0.349657 | 0.503213 | 0.001550 | 0.001391 | 0.001272 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.001×, 1.012× | 1.016× |
| clang | 1.090× | 1.083×, 1.097× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001079s | 0.001100s | 0.001090s | byte equality observed |
| bind_version.test | 10 | 0.001076s | 0.001085s | 0.001096s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001083s | 0.001103s | 0.001115s | byte equality observed |
| function_version.test | 10 | 0.001088s | 0.001102s | 0.001141s | byte equality observed |
| integer_sequence.test | 10 | 0.001081s | 0.001127s | 0.001119s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001094s | 0.001111s | 0.001174s | byte equality observed |
| integral.test | 10 | 0.001097s | 0.001110s | 0.001166s | byte equality observed |
| integral_version.test | 10 | 0.001107s | 0.001101s | 0.001208s | byte equality observed |
| list_version.test | 10 | 0.001094s | 0.001097s | 0.001159s | byte equality observed |
| map_version.test | 10 | 0.001093s | 0.001111s | 0.001198s | byte equality observed |
| mp11_version.test | 10 | 0.001093s | 0.001120s | 0.001181s | byte equality observed |
| mp_all.test | 10 | 0.001095s | 0.001115s | 0.001178s | byte equality observed |
| mp_all_2.test | 10 | 0.001096s | 0.001112s | 0.001188s | byte equality observed |
| mp_all_of.test | 10 | 0.001099s | 0.001117s | 0.001186s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001100s | 0.001117s | 0.001179s | byte equality observed |
| mp_and.test | 10 | 0.001099s | 0.001134s | 0.001188s | byte equality observed |
| mp_any.test | 10 | 0.001097s | 0.001123s | 0.001185s | byte equality observed |
| mp_any_2.test | 10 | 0.001097s | 0.001109s | 0.001152s | byte equality observed |
| mp_any_of.test | 10 | 0.001106s | 0.001105s | 0.001171s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001100s | 0.001106s | 0.001228s | byte equality observed |
| mp_append.test | 10 | 0.001114s | 0.001108s | 0.001198s | byte equality observed |
| mp_append_2.test | 10 | 0.001145s | 0.001118s | 0.001172s | byte equality observed |
| mp_append_3.test | 10 | 0.000554s | 0.000529s | 0.001154s | byte equality observed |
| mp_append_sf.test | 10 | 0.001129s | 0.001131s | 0.001154s | byte equality observed |
| mp_apply_q.test | 10 | 0.001172s | 0.001129s | 0.001226s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001182s | 0.001131s | 0.001169s | byte equality observed |
| mp_assign.test | 10 | 0.001228s | 0.001205s | 0.001180s | byte equality observed |
| mp_assign_2.test | 10 | 0.000566s | 0.000592s | 0.001164s | byte equality observed |
| mp_at.test | 10 | 0.001219s | 0.001214s | 0.001165s | byte equality observed |
| mp_at_2.test | 10 | 0.000575s | 0.000562s | 0.001198s | byte equality observed |
| mp_at_sf.test | 10 | 0.001201s | 0.001250s | 0.001153s | byte equality observed |
| mp_back.test | 10 | 0.001202s | 0.001174s | 0.001193s | byte equality observed |
| mp_back_2.test | 10 | 0.000565s | 0.000567s | 0.001232s | byte equality observed |
| mp_bind.test | 10 | 0.001213s | 0.001219s | 0.001192s | byte equality observed |
| mp_bind_back.test | 10 | 0.001192s | 0.001202s | 0.001190s | byte equality observed |
| mp_bind_front.test | 10 | 0.001177s | 0.001177s | 0.001160s | byte equality observed |
| mp_bind_q.test | 10 | 0.001184s | 0.001190s | 0.001179s | byte equality observed |
| mp_clear.test | 10 | 0.001203s | 0.001260s | 0.001142s | byte equality observed |
| mp_clear_2.test | 10 | 0.000554s | 0.000571s | 0.001213s | byte equality observed |
| mp_compose.test | 10 | 0.001186s | 0.001176s | 0.001179s | byte equality observed |
| mp_cond.test | 10 | 0.001205s | 0.001234s | 0.001248s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001212s | 0.001211s | 0.001188s | byte equality observed |
| mp_contains.test | 10 | 0.001199s | 0.001207s | 0.001169s | byte equality observed |
| mp_copy_if.test | 10 | 0.001201s | 0.001233s | 0.001186s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001171s | 0.001251s | 0.001171s | byte equality observed |
| mp_count.test | 10 | 0.001205s | 0.001226s | 0.001151s | byte equality observed |
| mp_count_if.test | 10 | 0.001158s | 0.001162s | 0.001182s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001207s | 0.001159s | 0.001174s | byte equality observed |
| mp_defer.test | 10 | 0.001225s | 0.001219s | 0.001233s | byte equality observed |
| mp_drop.test | 10 | 0.001212s | 0.001201s | 0.001164s | byte equality observed |
| mp_drop_2.test | 10 | 0.000561s | 0.000566s | 0.001251s | byte equality observed |
| mp_empty.test | 10 | 0.001203s | 0.001205s | 0.001178s | byte equality observed |
| mp_empty_2.test | 10 | 0.000560s | 0.000574s | 0.001132s | byte equality observed |
| mp_erase.test | 10 | 0.001228s | 0.001240s | 0.001184s | byte equality observed |
| mp_erase_2.test | 10 | 0.000567s | 0.000571s | 0.001160s | byte equality observed |
| mp_eval_if.test | 10 | 0.001227s | 0.001196s | 0.001192s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001184s | 0.001233s | 0.001209s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001181s | 0.001233s | 0.001195s | byte equality observed |
| mp_eval_or.test | 10 | 0.001227s | 0.001231s | 0.001234s | byte equality observed |
| mp_fill.test | 10 | 0.001196s | 0.001225s | 0.001166s | byte equality observed |
| mp_fill_2.test | 10 | 0.000576s | 0.000573s | 0.001272s | byte equality observed |
| mp_filter.test | 10 | 0.001243s | 0.001221s | 0.001205s | byte equality observed |
| mp_find.test | 10 | 0.001203s | 0.001204s | 0.001239s | byte equality observed |
| mp_find_if.test | 10 | 0.001208s | 0.001181s | 0.001187s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001171s | 0.001262s | 0.001214s | byte equality observed |
| mp_flatten.test | 10 | 0.001222s | 0.001192s | 0.001214s | byte equality observed |
| mp_fold.test | 10 | 0.001233s | 0.001189s | 0.001206s | byte equality observed |
| mp_fold_q.test | 10 | 0.001221s | 0.001208s | 0.001180s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001213s | 0.001220s | 0.001222s | byte equality observed |
| mp_for_each.test | 10 | 0.001238s | 0.001162s | 0.001200s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001203s | 0.001193s | 0.001242s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001224s | 0.001210s | 0.001232s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001206s | 0.001166s | 0.001198s | byte equality observed |
| mp_front.test | 10 | 0.001192s | 0.001207s | 0.001201s | byte equality observed |
| mp_front_2.test | 10 | 0.000566s | 0.000564s | 0.001154s | byte equality observed |
| mp_identity.test | 10 | 0.001177s | 0.001203s | 0.001198s | byte equality observed |
| mp_if.test | 10 | 0.001188s | 0.001203s | 0.001203s | byte equality observed |
| mp_if_sf.test | 10 | 0.001202s | 0.001206s | 0.001182s | byte equality observed |
| mp_inherit.test | 10 | 0.001198s | 0.001205s | 0.001253s | byte equality observed |
| mp_insert.test | 10 | 0.001258s | 0.001223s | 0.001176s | byte equality observed |
| mp_insert_2.test | 10 | 0.000570s | 0.000562s | 0.001127s | byte equality observed |
| mp_intersperse.test | 10 | 0.001195s | 0.001186s | 0.001227s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001190s | 0.001148s | 0.001235s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001186s | 0.001191s | 0.001212s | byte equality observed |
| mp_iota.test | 10 | 0.001256s | 0.001204s | 0.001208s | byte equality observed |
| mp_iota_2.test | 10 | 0.001236s | 0.001172s | 0.001245s | byte equality observed |
| mp_is_list.test | 10 | 0.001178s | 0.001182s | 0.001195s | byte equality observed |
| mp_is_map.test | 10 | 0.001211s | 0.001219s | 0.001241s | byte equality observed |
| mp_is_set.test | 10 | 0.001190s | 0.001235s | 0.001216s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001235s | 0.001220s | 0.001235s | byte equality observed |
| mp_iterate.test | 10 | 0.001192s | 0.001211s | 0.001239s | byte equality observed |
| mp_join.test | 10 | 0.001215s | 0.001273s | 0.001234s | byte equality observed |
| mp_lambda.test | 10 | 0.001262s | 0.001213s | 0.001204s | byte equality observed |
| mp_less.test | 10 | 0.001241s | 0.001186s | 0.001241s | byte equality observed |
| mp_list_c.test | 10 | 0.001206s | 0.001187s | 0.001212s | byte equality observed |
| mp_list_v.test | 10 | 0.000574s | 0.000564s | 0.001149s | byte equality observed |
| mp_map_contains.test | 10 | 0.001234s | 0.001207s | 0.001190s | byte equality observed |
| mp_map_erase.test | 10 | 0.001243s | 0.001209s | 0.001165s | byte equality observed |
| mp_map_find.test | 10 | 0.001205s | 0.001215s | 0.001190s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001223s | 0.001153s | 0.001228s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001194s | 0.001195s | 0.001188s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001174s | 0.001225s | 0.001252s | byte equality observed |
| mp_map_insert.test | 10 | 0.001181s | 0.001195s | 0.001224s | byte equality observed |
| mp_map_keys.test | 10 | 0.001184s | 0.001218s | 0.001209s | byte equality observed |
| mp_map_replace.test | 10 | 0.001224s | 0.001260s | 0.001211s | byte equality observed |
| mp_map_update.test | 10 | 0.001196s | 0.001182s | 0.001241s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001226s | 0.001184s | 0.001207s | byte equality observed |
| mp_max.test | 10 | 0.001193s | 0.001201s | 0.001223s | byte equality observed |
| mp_max_element.test | 10 | 0.001200s | 0.001241s | 0.001216s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000567s | 0.000566s | 0.001151s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001202s | 0.001235s | 0.001173s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000562s | 0.000580s | 0.001183s | byte equality observed |
| mp_min.test | 10 | 0.001170s | 0.001136s | 0.001181s | byte equality observed |
| mp_min_element.test | 10 | 0.001240s | 0.001159s | 0.001177s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000557s | 0.000569s | 0.001164s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001227s | 0.001214s | 0.001190s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000571s | 0.000573s | 0.001159s | byte equality observed |
| mp_none_of.test | 10 | 0.001157s | 0.001261s | 0.001232s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001177s | 0.001273s | 0.001153s | byte equality observed |
| mp_not_fn.test | 10 | 0.001181s | 0.001215s | 0.001161s | byte equality observed |
| mp_nth_element.test | 10 | 0.001221s | 0.001164s | 0.001153s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001231s | 0.001160s | 0.001179s | byte equality observed |
| mp_or.test | 10 | 0.001204s | 0.001226s | 0.001195s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001170s | 0.001226s | 0.001234s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001193s | 0.001189s | 0.001272s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001208s | 0.001183s | 0.001239s | byte equality observed |
| mp_partition.test | 10 | 0.001178s | 0.001167s | 0.001185s | byte equality observed |
| mp_partition_q.test | 10 | 0.001200s | 0.001193s | 0.001177s | byte equality observed |
| mp_plus.test | 10 | 0.001191s | 0.001230s | 0.001227s | byte equality observed |
| mp_pop_back.test | 10 | 0.001224s | 0.001208s | 0.001159s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000568s | 0.000571s | 0.001170s | byte equality observed |
| mp_pop_front.test | 10 | 0.001219s | 0.001212s | 0.001154s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000566s | 0.000546s | 0.001146s | byte equality observed |
| mp_power_set.test | 10 | 0.001195s | 0.001207s | 0.001196s | byte equality observed |
| mp_product.test | 10 | 0.001207s | 0.001223s | 0.001211s | byte equality observed |
| mp_push_back.test | 10 | 0.001191s | 0.001216s | 0.001175s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000549s | 0.000560s | 0.001194s | byte equality observed |
| mp_push_front.test | 10 | 0.001197s | 0.001197s | 0.001185s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000565s | 0.000573s | 0.001193s | byte equality observed |
| mp_quote.test | 10 | 0.001173s | 0.001214s | 0.001214s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001213s | 0.001188s | 0.001197s | byte equality observed |
| mp_remove.test | 10 | 0.001163s | 0.001186s | 0.001223s | byte equality observed |
| mp_remove_if.test | 10 | 0.001176s | 0.001243s | 0.001204s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001186s | 0.001220s | 0.001201s | byte equality observed |
| mp_rename.test | 10 | 0.001194s | 0.001178s | 0.001186s | byte equality observed |
| mp_rename_2.test | 10 | 0.000565s | 0.000585s | 0.001196s | byte equality observed |
| mp_rename_v.test | 10 | 0.000580s | 0.000575s | 0.001161s | byte equality observed |
| mp_repeat.test | 10 | 0.001226s | 0.001227s | 0.001178s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000542s | 0.000546s | 0.001135s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001146s | 0.001230s | 0.001195s | byte equality observed |
| mp_replace.test | 10 | 0.001152s | 0.001188s | 0.001210s | byte equality observed |
| mp_replace_at.test | 10 | 0.001194s | 0.001227s | 0.001220s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001156s | 0.001216s | 0.001210s | byte equality observed |
| mp_replace_front.test | 10 | 0.001197s | 0.001197s | 0.001192s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000552s | 0.000564s | 0.001160s | byte equality observed |
| mp_replace_if.test | 10 | 0.001186s | 0.001151s | 0.001187s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001197s | 0.001167s | 0.001210s | byte equality observed |
| mp_replace_second.test | 10 | 0.001207s | 0.001228s | 0.001176s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000567s | 0.000566s | 0.001153s | byte equality observed |
| mp_replace_third.test | 10 | 0.001200s | 0.001191s | 0.001166s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000571s | 0.000564s | 0.001162s | byte equality observed |
| mp_reverse.test | 10 | 0.001218s | 0.001229s | 0.001206s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001198s | 0.001214s | 0.001219s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001183s | 0.001190s | 0.001217s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001193s | 0.001242s | 0.001226s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001167s | 0.001231s | 0.001225s | byte equality observed |
| mp_same.test | 10 | 0.001135s | 0.001227s | 0.001181s | byte equality observed |
| mp_second.test | 10 | 0.001216s | 0.001185s | 0.001159s | byte equality observed |
| mp_second_2.test | 10 | 0.000554s | 0.000568s | 0.001141s | byte equality observed |
| mp_set_contains.test | 10 | 0.001201s | 0.001199s | 0.001237s | byte equality observed |
| mp_set_difference.test | 10 | 0.001193s | 0.001159s | 0.001186s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001179s | 0.001163s | 0.001230s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001183s | 0.001182s | 0.001251s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001191s | 0.001193s | 0.001231s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001203s | 0.001201s | 0.001195s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001215s | 0.001209s | 0.001190s | byte equality observed |
| mp_set_union.test | 10 | 0.001179s | 0.001202s | 0.001272s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001202s | 0.001202s | 0.001228s | byte equality observed |
| mp_similar.test | 10 | 0.001184s | 0.001183s | 0.001179s | byte equality observed |
| mp_size.test | 10 | 0.001188s | 0.001196s | 0.001209s | byte equality observed |
| mp_size_2.test | 10 | 0.000547s | 0.000559s | 0.001143s | byte equality observed |
| mp_slice.test | 10 | 0.001205s | 0.001213s | 0.001181s | byte equality observed |
| mp_slice_2.test | 10 | 0.000556s | 0.000562s | 0.001133s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001220s | 0.001207s | 0.001142s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001213s | 0.001239s | 0.001144s | byte equality observed |
| mp_sort.test | 10 | 0.001221s | 0.001205s | 0.001183s | byte equality observed |
| mp_sort_q.test | 10 | 0.001226s | 0.001224s | 0.001170s | byte equality observed |
| mp_split.test | 10 | 0.001221s | 0.001228s | 0.001212s | byte equality observed |
| mp_starts_with.test | 10 | 0.001219s | 0.001186s | 0.001207s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001173s | 0.001198s | 0.001225s | byte equality observed |
| mp_take.test | 10 | 0.001192s | 0.001247s | 0.001219s | byte equality observed |
| mp_take_2.test | 10 | 0.000564s | 0.000556s | 0.001157s | byte equality observed |
| mp_third.test | 10 | 0.001197s | 0.001217s | 0.001175s | byte equality observed |
| mp_third_2.test | 10 | 0.000569s | 0.000559s | 0.001177s | byte equality observed |
| mp_transform.test | 10 | 0.001190s | 0.001191s | 0.001159s | byte equality observed |
| mp_transform_2.test | 10 | 0.001162s | 0.001191s | 0.001196s | byte equality observed |
| mp_transform_front.test | 10 | 0.001208s | 0.001182s | 0.001164s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000554s | 0.000582s | 0.001196s | byte equality observed |
| mp_transform_if.test | 10 | 0.001219s | 0.001176s | 0.001131s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001190s | 0.001169s | 0.001166s | byte equality observed |
| mp_transform_q.test | 10 | 0.001224s | 0.001225s | 0.001209s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001198s | 0.001231s | 0.001182s | byte equality observed |
| mp_transform_second.test | 10 | 0.001229s | 0.001221s | 0.001217s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000561s | 0.000558s | 0.001164s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001176s | 0.001213s | 0.001165s | byte equality observed |
| mp_transform_third.test | 10 | 0.001227s | 0.001252s | 0.001181s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000564s | 0.000556s | 0.001230s | byte equality observed |
| mp_unique.test | 10 | 0.001225s | 0.001190s | 0.001170s | byte equality observed |
| mp_unique_if.test | 10 | 0.001208s | 0.001185s | 0.001234s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001225s | 0.001218s | 0.001216s | byte equality observed |
| mp_valid.test | 10 | 0.001181s | 0.001212s | 0.001230s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001205s | 0.001222s | 0.001216s | byte equality observed |
| mp_value.test | 10 | 0.000565s | 0.000574s | 0.001206s | byte equality observed |
| mp_with_index.test | 10 | 0.001616s | 0.001552s | 0.001501s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000546s | 0.000578s | 0.001158s | byte equality observed |
| mpl.test | 10 | 0.001206s | 0.001142s | 0.001214s | byte equality observed |
| mpl_list.test | 10 | 0.001179s | 0.001171s | 0.001245s | byte equality observed |
| mpl_tuple.test | 10 | 0.001190s | 0.001158s | 0.001193s | byte equality observed |
| mpl_version.test | 10 | 0.001225s | 0.001194s | 0.001182s | byte equality observed |
| set_version.test | 10 | 0.001243s | 0.001207s | 0.001244s | byte equality observed |
| tuple_apply.test | 10 | 0.001218s | 0.001256s | 0.001173s | byte equality observed |
| tuple_for_each.test | 10 | 0.001200s | 0.001162s | 0.001203s | byte equality observed |
| tuple_transform.test | 10 | 0.001203s | 0.001178s | 0.001167s | byte equality observed |
| tuple_transform_2.test | 8 | 0.001178s | 0.001186s | 0.001152s | byte equality observed |
| tuple_version.test | 10 | 0.001225s | 0.001167s | 0.001204s | byte equality observed |
| utility_version.test | 10 | 0.001194s | 0.001199s | 0.001178s | byte equality observed |
| version.test | 10 | 0.001164s | 0.001179s | 0.001204s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
