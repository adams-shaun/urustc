# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.051183 | 0.097571 | 0.195691 | — | — | — |
| complex_h.test | COMPILE | 0.221783 | 0.440003 | 0.785998 | — | — | — |
| mp_size.test | RUN | 0.236884 | 1.308001 | 0.873252 | 0.001892 | 0.002013 | 0.002114 |
| mp_size_2.test | RUN | 0.021366 | 0.046493 | 0.076692 | 0.000945 | 0.000879 | 0.002006 |
| mp_empty.test | RUN | 0.226950 | 0.817305 | 0.863611 | 0.001872 | 0.002026 | 0.002158 |
| mp_empty_2.test | RUN | 0.021969 | 0.049290 | 0.081577 | 0.000693 | 0.000740 | 0.002082 |
| mp_assign.test | RUN | 0.266281 | 1.711723 | 1.136940 | 0.001936 | 0.002104 | 0.002116 |
| mp_assign_2.test | RUN | 0.023016 | 0.046781 | 0.082912 | 0.000820 | 0.000956 | 0.001825 |
| mp_clear.test | RUN | 0.223578 | 0.763500 | 0.811802 | 0.002063 | 0.001796 | 0.001988 |
| mp_clear_2.test | RUN | 0.022211 | 0.046684 | 0.082863 | 0.000666 | 0.000831 | 0.001927 |
| mp_front.test | RUN | 0.236075 | 1.184500 | 0.993025 | 0.001956 | 0.002096 | 0.002176 |
| mp_front_2.test | RUN | 0.019560 | 0.046945 | 0.082818 | 0.000749 | 0.000779 | 0.001956 |
| mp_pop_front.test | RUN | 0.238444 | 1.214549 | 0.929265 | 0.002081 | 0.001920 | 0.001939 |
| mp_pop_front_2.test | RUN | 0.020403 | 0.047062 | 0.083890 | 0.000756 | 0.000891 | 0.002052 |
| mp_second.test | RUN | 0.243254 | 0.785632 | 0.896367 | 0.001797 | 0.001908 | 0.001668 |
| mp_second_2.test | RUN | 0.022238 | 0.049163 | 0.083750 | 0.000783 | 0.000842 | 0.002070 |
| mp_third.test | RUN | 0.236064 | 0.719828 | 0.899860 | 0.002047 | 0.001859 | 0.002066 |
| mp_third_2.test | RUN | 0.022480 | 0.050295 | 0.081952 | 0.000704 | 0.000761 | 0.001808 |
| mp_push_front.test | RUN | 0.295840 | 2.567240 | 1.574767 | 0.001701 | 0.001897 | 0.002062 |
| mp_push_front_2.test | RUN | 0.022508 | 0.047648 | 0.074661 | 0.000867 | 0.000831 | 0.002175 |
| mp_push_back.test | RUN | 0.291110 | 2.564669 | 1.477856 | 0.001894 | 0.001837 | 0.002026 |
| mp_push_back_2.test | RUN | 0.020969 | 0.049129 | 0.077048 | 0.000750 | 0.000859 | 0.001980 |
| mp_rename.test | RUN | 0.284464 | 2.339174 | 1.337936 | 0.002058 | 0.001982 | 0.001770 |
| mp_rename_2.test | RUN | 0.023575 | 0.050834 | 0.084466 | 0.000734 | 0.000805 | 0.002024 |
| mp_append.test | RUN | 0.308118 | 2.663290 | 1.471618 | 0.001923 | 0.002062 | 0.002182 |
| mp_append_2.test | RUN | 0.665235 | 5.903157 | 1.870781 | 0.001843 | 0.001971 | 0.002161 |
| mp_append_3.test | RUN | 0.021969 | 0.048367 | 0.071657 | 0.000830 | 0.000784 | 0.001644 |
| mp_append_sf.test | RUN | 0.234702 | 0.700247 | 0.867653 | 0.001781 | 0.001940 | 0.002028 |
| mp_replace_front.test | RUN | 0.273226 | 1.898106 | 1.203359 | 0.002039 | 0.002048 | 0.001857 |
| mp_replace_front_2.test | RUN | 0.021633 | 0.048350 | 0.084641 | 0.000837 | 0.000805 | 0.001808 |
| mp_replace_second.test | RUN | 0.267752 | 1.232994 | 1.158612 | 0.001707 | 0.001929 | 0.002144 |
| mp_replace_second_2.test | RUN | 0.022387 | 0.049529 | 0.073577 | 0.000716 | 0.000860 | 0.001758 |
| mp_replace_third.test | RUN | 0.257581 | 1.008608 | 1.073353 | 0.001950 | 0.001842 | 0.001895 |
| mp_replace_third_2.test | RUN | 0.022216 | 0.049327 | 0.075495 | 0.000797 | 0.000722 | 0.001974 |
| mp_apply_q.test | RUN | 0.286552 | 2.312922 | 1.345286 | 0.002102 | 0.001804 | 0.002083 |
| mp_apply_q_sf.test | RUN | 0.227360 | 0.690775 | 0.826176 | 0.002092 | 0.002100 | 0.001967 |
| mp_is_list.test | RUN | 0.238866 | 0.834365 | 0.862469 | 0.001894 | 0.002090 | 0.001692 |
| mp_list_c.test | RUN | 0.237009 | 0.997545 | 1.003019 | 0.001844 | 0.002010 | 0.002151 |
| mp_transform_front.test | RUN | 0.272533 | 1.895598 | 1.206265 | 0.001964 | 0.002084 | 0.001988 |
| mp_transform_front_2.test | RUN | 0.019558 | 0.047930 | 0.082789 | 0.000728 | 0.000721 | 0.001894 |
| mp_transform_second.test | RUN | 0.255521 | 1.658244 | 1.060505 | 0.001765 | 0.001813 | 0.002058 |
| mp_transform_second_2.test | RUN | 0.020210 | 0.047907 | 0.082556 | 0.000838 | 0.000851 | 0.001836 |
| mp_transform_third.test | RUN | 0.247593 | 1.275285 | 1.011657 | 0.001868 | 0.001950 | 0.002142 |
| mp_transform_third_2.test | RUN | 0.020421 | 0.048181 | 0.070279 | 0.000728 | 0.000679 | 0.001678 |
| mp_list_v.test | RUN | 0.021474 | 0.047195 | 0.078377 | 0.000790 | 0.000942 | 0.002100 |
| mp_rename_v.test | RUN | 0.020432 | 0.048433 | 0.074311 | 0.000788 | 0.000839 | 0.001692 |
| mp_is_value_list.test | RUN | 0.225077 | 0.520494 | 0.848964 | 0.002262 | 0.001819 | 0.001860 |
| mp_transform.test | RUN | 0.550739 | 3.997486 | 2.392667 | 0.002131 | 0.001800 | 0.002305 |
| mp_transform_2.test | RUN | 0.218629 | 0.476291 | 0.811537 | 0.002005 | 0.002042 | 0.001752 |
| mp_transform_q.test | RUN | 0.532520 | 3.806868 | 2.327001 | 0.002076 | 0.002168 | 0.002159 |
| mp_transform_q_2.test | RUN | 0.535459 | 1.233432 | 3.014545 | 0.001970 | 0.001842 | 0.001953 |
| mp_transform_sf.test | RUN | 0.237618 | 0.719662 | 0.934010 | 0.001962 | 0.002064 | 0.002006 |
| mp_transform_if.test | RUN | 0.294450 | 1.885213 | 1.356700 | 0.001580 | 0.001881 | 0.001962 |
| mp_transform_if_q.test | RUN | 0.296570 | 1.910086 | 1.366183 | 0.001699 | 0.001962 | 0.001696 |
| mp_filter.test | RUN | 0.250020 | 1.157109 | 1.014765 | 0.001734 | 0.001925 | 0.001594 |
| mp_fill.test | RUN | 0.244966 | 0.887933 | 0.983812 | 0.001728 | 0.001922 | 0.002078 |
| mp_fill_2.test | RUN | 0.039783 | 0.077460 | 0.129335 | 0.000815 | 0.000871 | 0.002058 |
| mp_count.test | RUN | 0.454747 | 2.009143 | 1.463730 | 0.001896 | 0.002019 | 0.001720 |
| mp_count_if.test | RUN | 0.472015 | 2.058024 | 1.640337 | 0.001753 | 0.001958 | 0.002117 |
| mp_count_if_q.test | RUN | 0.261333 | 1.379841 | 1.029424 | 0.001844 | 0.001758 | 0.002033 |
| mp_contains.test | RUN | 0.251112 | 0.847985 | 0.924487 | 0.001646 | 0.002092 | 0.002104 |
| mp_starts_with.test | RUN | 0.247703 | 0.831752 | 0.979391 | 0.001783 | 0.001808 | 0.001904 |
| mp_starts_with_sf.test | RUN | 0.238646 | 0.745318 | 0.837538 | 0.001832 | 0.001894 | 0.002194 |
| mp_repeat.test | RUN | 0.321451 | 3.371330 | 1.668918 | 0.002086 | 0.001894 | 0.002167 |
| mp_repeat_2.test | RUN | 0.038309 | 0.073105 | 0.145357 | 0.000775 | 0.000903 | 0.002198 |
| mp_repeat_3.test | RUN | 0.294723 | 0.469724 | 0.835330 | 0.001917 | 0.002128 | 0.001980 |
| mp_product.test | RUN | 0.270171 | 2.030689 | 1.233621 | 0.001833 | 0.001993 | 0.001996 |
| mp_drop.test | RUN | 0.289030 | 2.552690 | 1.327651 | 0.001739 | 0.001714 | 0.002150 |
| mp_drop_2.test | RUN | 0.038458 | 0.081065 | 0.146406 | 0.000740 | 0.000901 | 0.001897 |
| mp_iota.test | RUN | 0.285852 | 2.152005 | 1.261562 | 0.001667 | 0.001965 | 0.002120 |
| mp_iota_2.test | RUN | 0.304023 | 2.592921 | 1.396567 | 0.001802 | 0.002078 | 0.001932 |
| mp_at.test | RUN | 0.256241 | 1.163460 | 1.016287 | 0.001954 | 0.001970 | 0.002114 |
| mp_at_2.test | RUN | 0.039169 | 0.074806 | 0.148829 | 0.000758 | 0.000843 | 0.002052 |
| mp_at_sf.test | RUN | 0.236709 | 0.709441 | 0.933370 | 0.001994 | 0.001968 | 0.001723 |
| mp_take.test | RUN | 0.378770 | 3.358758 | 1.680407 | 0.001953 | 0.001767 | 0.001906 |
| mp_take_2.test | RUN | 0.038784 | 0.078927 | 0.120546 | 0.000739 | 0.000856 | 0.002028 |
| mp_slice.test | RUN | 0.472247 | 3.368735 | 2.089288 | 0.001904 | 0.002113 | 0.002121 |
| mp_slice_2.test | RUN | 0.038660 | 0.078124 | 0.127816 | 0.000874 | 0.000977 | 0.002052 |
| mp_replace.test | RUN | 0.301533 | 1.743960 | 1.340799 | 0.001775 | 0.001996 | 0.002098 |
| mp_replace_if.test | RUN | 0.275115 | 1.530270 | 1.260837 | 0.002140 | 0.002112 | 0.002084 |
| mp_replace_if_q.test | RUN | 0.274064 | 1.537626 | 1.251972 | 0.001824 | 0.001991 | 0.002170 |
| mp_copy_if.test | RUN | 0.280659 | 2.162569 | 1.207387 | 0.002066 | 0.001820 | 0.002062 |
| mp_copy_if_q.test | RUN | 0.285311 | 2.175139 | 1.215361 | 0.001928 | 0.001995 | 0.001904 |
| mp_remove.test | RUN | 0.265295 | 1.447612 | 1.189066 | 0.002172 | 0.002065 | 0.002024 |
| mp_remove_if.test | RUN | 0.291436 | 2.280165 | 1.253498 | 0.002107 | 0.002196 | 0.002046 |
| mp_remove_if_q.test | RUN | 0.286689 | 2.280225 | 1.299793 | 0.001896 | 0.002194 | 0.002078 |
| mp_partition.test | RUN | 0.296355 | 2.164235 | 1.391372 | 0.001910 | 0.002132 | 0.001756 |
| mp_partition_q.test | RUN | 0.290819 | 2.092046 | 1.329099 | 0.001884 | 0.001954 | 0.002210 |
| mp_sort.test | RUN | 0.272560 | 1.556639 | 1.209138 | 0.001921 | 0.002140 | 0.001945 |
| mp_sort_q.test | RUN | 0.284278 | 1.545720 | 1.211109 | 0.002019 | 0.001800 | 0.002036 |
| mp_find.test | RUN | 0.271972 | 1.665011 | 1.087731 | 0.001982 | 0.001860 | 0.001899 |
| mp_find_if.test | RUN | 0.262614 | 1.553519 | 0.996558 | 0.002148 | 0.002072 | 0.001856 |
| mp_find_if_q.test | RUN | 0.294840 | 1.739405 | 1.263398 | 0.002138 | 0.002287 | 0.001997 |
| mp_reverse.test | RUN | 0.549571 | 4.476391 | 2.234317 | 0.001792 | 0.002008 | 0.001792 |
| mp_fold.test | RUN | 0.948866 | 3.500749 | 5.488852 | 0.001542 | 0.002235 | 0.001943 |
| mp_fold_q.test | RUN | 0.272176 | 1.507922 | 1.149775 | 0.001770 | 0.002102 | 0.002044 |
| mp_fold_q_sf.test | RUN | 0.253287 | 0.720180 | 0.930609 | 0.001871 | 0.002058 | 0.002086 |
| mp_reverse_fold.test | RUN | 0.482037 | 3.375806 | 1.638519 | 0.002008 | 0.002080 | 0.001885 |
| mp_reverse_fold_q.test | RUN | 0.282537 | 1.930552 | 1.225026 | 0.001719 | 0.002114 | 0.001878 |
| mp_unique.test | RUN | 0.268722 | 1.685532 | 1.181688 | 0.001788 | 0.002098 | 0.001967 |
| mp_unique_if.test | RUN | 0.508300 | 3.434769 | 1.857994 | 0.001690 | 0.001996 | 0.001878 |
| mp_unique_if_q.test | RUN | 0.441705 | 3.394718 | 1.480482 | 0.001816 | 0.002227 | 0.001788 |
| mp_all_of.test | RUN | 0.671040 | 1.871757 | 2.002331 | 0.002064 | 0.001974 | 0.001928 |
| mp_all_of_q.test | RUN | 0.237653 | 0.841026 | 0.873086 | 0.002052 | 0.001972 | 0.002062 |
| mp_any_of.test | RUN | 0.627726 | 1.913551 | 2.036917 | 0.001778 | 0.001930 | 0.001780 |
| mp_any_of_q.test | RUN | 0.246925 | 0.837206 | 0.937707 | 0.002675 | 0.001980 | 0.002111 |
| mp_none_of.test | RUN | 0.662799 | 1.898238 | 1.951210 | 0.001978 | 0.002074 | 0.002048 |
| mp_none_of_q.test | RUN | 0.226788 | 0.849004 | 0.874362 | 0.001818 | 0.002243 | 0.001712 |
| mp_replace_at.test | RUN | 0.287210 | 1.676096 | 1.297477 | 0.001937 | 0.002020 | 0.002040 |
| mp_replace_at_c.test | RUN | 0.291740 | 1.642928 | 1.397392 | 0.001934 | 0.001950 | 0.001496 |
| mp_for_each.test | RUN | 0.296282 | 1.233297 | 1.434648 | 0.001792 | 0.001870 | 0.001908 |
| mp_insert.test | RUN | 0.460852 | 3.354000 | 1.864683 | 0.001920 | 0.001787 | 0.001953 |
| mp_insert_2.test | RUN | 0.039520 | 0.074342 | 0.145327 | 0.000883 | 0.000839 | 0.001706 |
| mp_erase.test | RUN | 0.516405 | 3.564363 | 2.245375 | 0.002014 | 0.002022 | 0.001991 |
| mp_erase_2.test | RUN | 0.038144 | 0.074655 | 0.141015 | 0.000787 | 0.001013 | 0.001944 |
| mp_with_index.test | RUN | 0.709273 | 7.287977 | 4.778544 | 0.002551 | 0.002363 | 0.002485 |
| mp_with_index_cx.test | RUN | 0.003448 | 0.021832 | 0.030422 | 0.000839 | 0.000901 | 0.001892 |
| mp_from_sequence.test | RUN | 0.287388 | 1.926038 | 1.263617 | 0.001961 | 0.002056 | 0.002000 |
| mp_from_sequence_2.test | RUN | 0.300460 | 2.240213 | 1.401759 | 0.001734 | 0.001980 | 0.002012 |
| mp_from_sequence_3.test | RUN | 0.255657 | 1.003063 | 0.995889 | 0.001807 | 0.002158 | 0.001976 |
| mp_min_element.test | RUN | 0.250683 | 0.908086 | 0.987903 | 0.001974 | 0.002114 | 0.001826 |
| mp_min_element_2.test | RUN | 0.036380 | 0.081530 | 0.147366 | 0.000756 | 0.000892 | 0.002021 |
| mp_min_element_q.test | RUN | 0.248640 | 0.915450 | 0.908612 | 0.002103 | 0.001772 | 0.002031 |
| mp_min_element_q_2.test | RUN | 0.038135 | 0.084153 | 0.135710 | 0.000816 | 0.000804 | 0.001958 |
| mp_max_element.test | RUN | 0.244473 | 0.923834 | 0.928415 | 0.002078 | 0.002057 | 0.001761 |
| mp_max_element_2.test | RUN | 0.035831 | 0.076931 | 0.145471 | 0.000735 | 0.000758 | 0.001847 |
| mp_max_element_q.test | RUN | 0.249817 | 0.935036 | 0.962636 | 0.002138 | 0.002094 | 0.002051 |
| mp_max_element_q_2.test | RUN | 0.039169 | 0.074255 | 0.133280 | 0.000757 | 0.000934 | 0.001826 |
| mp_nth_element.test | RUN | 0.277348 | 1.294024 | 1.132845 | 0.001658 | 0.001922 | 0.002004 |
| mp_nth_element_q.test | RUN | 0.273848 | 1.264554 | 1.139328 | 0.001788 | 0.002086 | 0.001830 |
| mp_back.test | RUN | 0.273470 | 1.067565 | 1.096579 | 0.001868 | 0.002023 | 0.001723 |
| mp_back_2.test | RUN | 0.035015 | 0.075955 | 0.141289 | 0.000743 | 0.000966 | 0.001950 |
| mp_pop_back.test | RUN | 0.749029 | 6.817863 | 2.101936 | 0.002072 | 0.001987 | 0.001824 |
| mp_pop_back_2.test | RUN | 0.039277 | 0.080705 | 0.141999 | 0.000923 | 0.000819 | 0.001953 |
| mp_flatten.test | RUN | 0.301647 | 2.425762 | 1.500793 | 0.002010 | 0.002051 | 0.001794 |
| mp_rotate_left.test | RUN | 0.316780 | 2.626049 | 1.483599 | 0.001976 | 0.001909 | 0.001816 |
| mp_rotate_right.test | RUN | 0.297482 | 2.629746 | 1.484597 | 0.001900 | 0.001918 | 0.001776 |
| mp_power_set.test | RUN | 0.301197 | 2.502942 | 1.482825 | 0.002072 | 0.002012 | 0.001966 |
| mp_partial_sum.test | RUN | 0.411385 | 3.349006 | 1.651357 | 0.002062 | 0.001772 | 0.002055 |
| mp_iterate.test | RUN | 0.288380 | 1.021505 | 1.191429 | 0.001660 | 0.002074 | 0.001924 |
| mp_pairwise_fold.test | RUN | 0.307569 | 2.297061 | 1.472940 | 0.001927 | 0.002120 | 0.002036 |
| mp_pairwise_fold_q.test | RUN | 0.243443 | 0.694192 | 0.896541 | 0.002195 | 0.002097 | 0.002020 |
| mp_sliding_fold.test | RUN | 0.608602 | 4.369549 | 2.717041 | 0.002050 | 0.002168 | 0.002200 |
| mp_sliding_fold_q.test | RUN | 0.608286 | 4.363215 | 2.716462 | 0.001764 | 0.001888 | 0.001678 |
| mp_intersperse.test | RUN | 0.295861 | 1.677485 | 1.346978 | 0.001960 | 0.002128 | 0.002100 |
| mp_split.test | RUN | 0.426763 | 3.175524 | 1.791600 | 0.002019 | 0.002112 | 0.001818 |
| mp_join.test | RUN | 0.324155 | 2.658644 | 1.625465 | 0.002186 | 0.002083 | 0.002092 |
| integral.test | RUN | 0.257394 | 1.187382 | 0.999455 | 0.001801 | 0.002152 | 0.002004 |
| mp_value.test | RUN | 0.015032 | 0.042283 | 0.059201 | 0.000732 | 0.000866 | 0.002045 |
| mp_identity.test | RUN | 0.249546 | 1.117738 | 0.948148 | 0.001809 | 0.001934 | 0.002318 |
| mp_inherit.test | RUN | 0.219232 | 0.789646 | 0.912736 | 0.001906 | 0.001998 | 0.002029 |
| mp_if.test | RUN | 0.240866 | 0.917235 | 0.889068 | 0.001996 | 0.001888 | 0.001970 |
| mp_if_sf.test | RUN | 0.230189 | 0.669627 | 0.882489 | 0.001835 | 0.001898 | 0.001819 |
| mp_eval_if.test | RUN | 0.244985 | 0.981776 | 0.907124 | 0.001856 | 0.002051 | 0.002106 |
| mp_eval_if_sf.test | RUN | 0.225483 | 0.703337 | 0.837397 | 0.001784 | 0.001798 | 0.002046 |
| mp_valid.test | RUN | 0.235683 | 0.724457 | 0.851652 | 0.001824 | 0.001876 | 0.001927 |
| mp_defer.test | RUN | 0.248595 | 1.161839 | 1.004319 | 0.001854 | 0.002137 | 0.002090 |
| mp_quote.test | RUN | 0.254271 | 1.179871 | 1.048882 | 0.001843 | 0.002152 | 0.002041 |
| mp_invoke_q.test | RUN | 0.277272 | 1.543234 | 1.132257 | 0.001882 | 0.001989 | 0.002122 |
| mp_invoke_q_sf.test | RUN | 0.226473 | 0.716052 | 0.892907 | 0.002020 | 0.002059 | 0.002006 |
| mp_quote_trait.test | RUN | 0.252126 | 1.277468 | 0.981507 | 0.001981 | 0.002020 | 0.002090 |
| mp_cond.test | RUN | 0.240460 | 0.807878 | 0.888153 | 0.002272 | 0.001956 | 0.002015 |
| mp_cond_sf.test | RUN | 0.229768 | 0.702745 | 0.850835 | 0.001884 | 0.002103 | 0.002082 |
| mp_not_fn.test | RUN | 0.225103 | 0.676062 | 0.822043 | 0.001944 | 0.002174 | 0.001888 |
| mp_eval_if_not.test | RUN | 0.239600 | 0.970702 | 0.935612 | 0.002013 | 0.001924 | 0.002094 |
| mp_eval_or.test | RUN | 0.232641 | 0.542857 | 0.858233 | 0.001833 | 0.002026 | 0.001890 |
| mp_compose.test | RUN | 0.258863 | 1.570447 | 1.109953 | 0.001764 | 0.001923 | 0.002078 |
| mp_valid_and_true.test | RUN | 0.237037 | 0.826291 | 0.863747 | 0.002033 | 0.002178 | 0.001905 |
| mp_compose_sf.test | COMPILE | 0.055563 | 0.100750 | 0.210973 | — | — | — |
| integer_sequence.test | RUN | 0.279522 | 1.539610 | 1.213530 | 0.002020 | 0.002050 | 0.001926 |
| tuple_for_each.test | RUN | 0.244061 | 0.624038 | 0.896626 | 0.001779 | 0.001879 | 0.001861 |
| tuple_for_each_cx.test | COMPILE | 0.045692 | 0.093815 | 0.163393 | — | — | — |
| tuple_apply.test | RUN | 0.233548 | 0.604518 | 0.973832 | 0.001622 | 0.001919 | 0.002020 |
| tuple_apply_cx.test | COMPILE | 0.065257 | 0.125389 | 0.229157 | — | — | — |
| construct_from_tuple.test | RUN | 0.236551 | 0.673353 | 0.927371 | 0.001883 | 0.002068 | 0.002170 |
| construct_from_tuple_cx.test | COMPILE | 0.066101 | 0.124697 | 0.209931 | — | — | — |
| tuple_transform.test | RUN | 0.381102 | 1.295816 | 1.791258 | 0.002060 | 0.001755 | 0.002038 |
| tuple_transform_2.test | RUN | 0.330999 | 0.961141 | 1.672564 | 0.001586 | 0.002021 | 0.002076 |
| tuple_transform_cx.test | COMPILE | 0.061721 | 0.116319 | 0.222651 | — | — | — |
| mp_set_contains.test | RUN | 0.235519 | 0.849938 | 0.922945 | 0.001776 | 0.001892 | 0.001926 |
| mp_set_push_back.test | RUN | 0.312881 | 2.520076 | 1.483903 | 0.001894 | 0.001944 | 0.002030 |
| mp_set_push_front.test | RUN | 0.423681 | 3.005397 | 1.682664 | 0.001923 | 0.002043 | 0.001782 |
| mp_is_set.test | RUN | 0.250136 | 0.826108 | 0.898706 | 0.001884 | 0.001996 | 0.002010 |
| mp_set_union.test | RUN | 0.302792 | 2.144756 | 1.428213 | 0.001900 | 0.002048 | 0.001567 |
| mp_set_union_sf.test | RUN | 0.241214 | 0.668214 | 0.830403 | 0.001698 | 0.002046 | 0.002178 |
| mp_set_difference.test | RUN | 0.278531 | 1.669755 | 1.215868 | 0.001908 | 0.002131 | 0.001674 |
| mp_set_difference_sf.test | RUN | 0.238848 | 0.702577 | 0.870940 | 0.001822 | 0.002082 | 0.001785 |
| mp_set_intersection.test | RUN | 0.272041 | 1.693588 | 1.228768 | 0.001785 | 0.002244 | 0.002012 |
| mp_set_intersection_sf.test | RUN | 0.234423 | 0.695378 | 0.865049 | 0.001938 | 0.002151 | 0.002082 |
| mp_all.test | RUN | 0.237091 | 0.816962 | 0.893263 | 0.001772 | 0.002086 | 0.002078 |
| mp_all_2.test | RUN | 0.683406 | 1.751680 | 1.967346 | 0.002392 | 0.002246 | 0.002126 |
| mp_and.test | RUN | 0.234122 | 0.840246 | 0.913471 | 0.001972 | 0.001972 | 0.002148 |
| mp_any.test | RUN | 0.234962 | 0.840177 | 0.925916 | 0.001897 | 0.001896 | 0.002078 |
| mp_any_2.test | RUN | 0.679583 | 1.663756 | 1.890716 | 0.001864 | 0.002088 | 0.001980 |
| mp_or.test | RUN | 0.241078 | 0.839106 | 0.871595 | 0.002640 | 0.002150 | 0.001946 |
| mp_same.test | RUN | 0.429449 | 1.342537 | 1.311618 | 0.001698 | 0.001946 | 0.001679 |
| mp_plus.test | RUN | 0.257093 | 0.968470 | 0.985338 | 0.001992 | 0.001788 | 0.001652 |
| mp_less.test | RUN | 0.231632 | 0.818620 | 0.889110 | 0.002060 | 0.002022 | 0.002059 |
| mp_min.test | RUN | 0.232667 | 0.757031 | 0.880739 | 0.002038 | 0.001930 | 0.002054 |
| mp_max.test | RUN | 0.246137 | 0.821695 | 0.879523 | 0.002121 | 0.001596 | 0.001852 |
| mp_similar.test | RUN | 0.241512 | 0.797331 | 0.911760 | 0.001881 | 0.001692 | 0.002068 |
| mp_map_find.test | RUN | 0.276721 | 1.507698 | 1.183134 | 0.001876 | 0.001901 | 0.001942 |
| mp_map_find_2.test | RUN | 0.248178 | 0.624947 | 0.995594 | 0.002009 | 0.002059 | 0.001852 |
| mp_map_find_3.test | RUN | 0.265558 | 0.580483 | 1.039606 | 0.001856 | 0.001826 | 0.002145 |
| mp_map_find_4.test | RUN | 0.257734 | 0.551650 | 0.961734 | 0.001836 | 0.001860 | 0.001879 |
| mp_map_contains.test | RUN | 0.249603 | 0.862123 | 0.901864 | 0.002058 | 0.002101 | 0.001946 |
| mp_map_insert.test | RUN | 0.325621 | 2.823110 | 1.585817 | 0.001870 | 0.002140 | 0.001734 |
| mp_map_replace.test | RUN | 0.447707 | 3.141942 | 1.828581 | 0.001912 | 0.002026 | 0.001662 |
| mp_map_erase.test | RUN | 0.298355 | 2.358960 | 1.544496 | 0.001782 | 0.001998 | 0.001910 |
| mp_map_update.test | RUN | 0.280803 | 1.539067 | 1.227911 | 0.002136 | 0.002060 | 0.001545 |
| mp_map_update_q.test | RUN | 0.276480 | 1.554230 | 1.234840 | 0.002008 | 0.001778 | 0.001857 |
| mp_map_keys.test | RUN | 0.279976 | 1.387610 | 1.211613 | 0.001988 | 0.002257 | 0.002000 |
| mp_is_map.test | RUN | 0.259704 | 0.845634 | 1.005641 | 0.001956 | 0.001889 | 0.001561 |
| mp_bind.test | RUN | 0.300096 | 2.446189 | 1.400114 | 0.002102 | 0.002050 | 0.002266 |
| mp_bind_q.test | RUN | 0.273299 | 1.532992 | 1.167918 | 0.001937 | 0.001948 | 0.001722 |
| mp_bind_front.test | RUN | 0.276259 | 1.689967 | 1.149138 | 0.002106 | 0.001826 | 0.001622 |
| mp_bind_back.test | RUN | 0.272366 | 1.690009 | 1.114242 | 0.002066 | 0.002185 | 0.002071 |
| mp_lambda.test | RUN | 0.610548 | 4.966513 | 2.843518 | 0.001978 | 0.001575 | 0.001898 |
| mpl.test | RUN | 0.536852 | 1.332861 | 2.322610 | 0.001834 | 0.002095 | 0.001711 |
| mpl_list.test | RUN | 0.305102 | 1.049790 | 1.109110 | 0.001557 | 0.002123 | 0.001775 |
| mpl_tuple.test | RUN | 0.303561 | 1.031061 | 1.115436 | 0.001735 | 0.002008 | 0.002046 |
| version.test | RUN | 0.159787 | 0.369095 | 0.558435 | 0.001828 | 0.001965 | 0.001874 |
| mp11_version.test | RUN | 0.190414 | 0.444038 | 0.679260 | 0.001768 | 0.001942 | 0.001826 |
| list_version.test | RUN | 0.166383 | 0.380267 | 0.596754 | 0.001734 | 0.001930 | 0.002102 |
| algorithm_version.test | RUN | 0.181305 | 0.406233 | 0.654724 | 0.001876 | 0.001972 | 0.002185 |
| integral_version.test | RUN | 0.159090 | 0.375005 | 0.579911 | 0.001812 | 0.002127 | 0.002172 |
| utility_version.test | RUN | 0.159883 | 0.385366 | 0.585687 | 0.001740 | 0.001922 | 0.002115 |
| function_version.test | RUN | 0.166704 | 0.383083 | 0.546214 | 0.001816 | 0.002118 | 0.001867 |
| map_version.test | RUN | 0.180472 | 0.411061 | 0.637473 | 0.001766 | 0.002088 | 0.001960 |
| set_version.test | RUN | 0.165507 | 0.395015 | 0.573047 | 0.001962 | 0.001964 | 0.001817 |
| bind_version.test | RUN | 0.177944 | 0.404640 | 0.621460 | 0.001824 | 0.002120 | 0.001938 |
| integer_sequence_version.test | RUN | 0.154371 | 0.376603 | 0.543132 | 0.001648 | 0.001631 | 0.001682 |
| tuple_version.test | RUN | 0.173787 | 0.418722 | 0.568469 | 0.001507 | 0.002120 | 0.001392 |
| mpl_version.test | RUN | 0.112449 | 0.339511 | 0.426806 | 0.001431 | 0.001484 | 0.001369 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.996×, 1.002× | 1.000× |
| clang | 1.092× | 1.098×, 1.086× | 0.987× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001145s | 0.001132s | 0.001187s | byte equality observed |
| bind_version.test | 10 | 0.001115s | 0.001135s | 0.001140s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001124s | 0.001163s | 0.001155s | byte equality observed |
| function_version.test | 10 | 0.001126s | 0.001127s | 0.001137s | byte equality observed |
| integer_sequence.test | 10 | 0.001138s | 0.001147s | 0.001131s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001140s | 0.001115s | 0.001162s | byte equality observed |
| integral.test | 10 | 0.001130s | 0.001129s | 0.001267s | byte equality observed |
| integral_version.test | 10 | 0.001130s | 0.001111s | 0.001227s | byte equality observed |
| list_version.test | 10 | 0.001125s | 0.001118s | 0.001238s | byte equality observed |
| map_version.test | 10 | 0.001121s | 0.001118s | 0.001307s | byte equality observed |
| mp11_version.test | 10 | 0.001121s | 0.001117s | 0.001210s | byte equality observed |
| mp_all.test | 10 | 0.001125s | 0.001129s | 0.001215s | byte equality observed |
| mp_all_2.test | 10 | 0.001129s | 0.001136s | 0.001252s | byte equality observed |
| mp_all_of.test | 10 | 0.001133s | 0.001126s | 0.001292s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001170s | 0.001134s | 0.001268s | byte equality observed |
| mp_and.test | 10 | 0.001145s | 0.001138s | 0.001293s | byte equality observed |
| mp_any.test | 10 | 0.001132s | 0.001139s | 0.001251s | byte equality observed |
| mp_any_2.test | 10 | 0.001163s | 0.001125s | 0.001214s | byte equality observed |
| mp_any_of.test | 10 | 0.001181s | 0.001115s | 0.001232s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001235s | 0.001118s | 0.001316s | byte equality observed |
| mp_append.test | 10 | 0.001230s | 0.001143s | 0.001239s | byte equality observed |
| mp_append_2.test | 10 | 0.001250s | 0.001148s | 0.001231s | byte equality observed |
| mp_append_3.test | 10 | 0.000589s | 0.000549s | 0.001178s | byte equality observed |
| mp_append_sf.test | 10 | 0.001226s | 0.001124s | 0.001203s | byte equality observed |
| mp_apply_q.test | 10 | 0.001259s | 0.001132s | 0.001247s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001247s | 0.001188s | 0.001283s | byte equality observed |
| mp_assign.test | 10 | 0.001244s | 0.001213s | 0.001230s | byte equality observed |
| mp_assign_2.test | 10 | 0.000587s | 0.000578s | 0.001192s | byte equality observed |
| mp_at.test | 10 | 0.001258s | 0.001244s | 0.001200s | byte equality observed |
| mp_at_2.test | 10 | 0.000589s | 0.000588s | 0.001192s | byte equality observed |
| mp_at_sf.test | 10 | 0.001232s | 0.001253s | 0.001221s | byte equality observed |
| mp_back.test | 10 | 0.001268s | 0.001233s | 0.001222s | byte equality observed |
| mp_back_2.test | 10 | 0.000592s | 0.000576s | 0.001192s | byte equality observed |
| mp_bind.test | 10 | 0.001263s | 0.001249s | 0.001192s | byte equality observed |
| mp_bind_back.test | 10 | 0.001226s | 0.001217s | 0.001273s | byte equality observed |
| mp_bind_front.test | 10 | 0.001214s | 0.001208s | 0.001264s | byte equality observed |
| mp_bind_q.test | 10 | 0.001219s | 0.001202s | 0.001225s | byte equality observed |
| mp_clear.test | 10 | 0.001229s | 0.001225s | 0.001197s | byte equality observed |
| mp_clear_2.test | 10 | 0.000585s | 0.000592s | 0.001265s | byte equality observed |
| mp_compose.test | 10 | 0.001186s | 0.001236s | 0.001209s | byte equality observed |
| mp_cond.test | 10 | 0.001252s | 0.001249s | 0.001265s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001253s | 0.001220s | 0.001255s | byte equality observed |
| mp_contains.test | 10 | 0.001235s | 0.001277s | 0.001251s | byte equality observed |
| mp_copy_if.test | 10 | 0.001232s | 0.001219s | 0.001263s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001294s | 0.001191s | 0.001236s | byte equality observed |
| mp_count.test | 10 | 0.001272s | 0.001237s | 0.001172s | byte equality observed |
| mp_count_if.test | 10 | 0.001281s | 0.001226s | 0.001217s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001224s | 0.001257s | 0.001231s | byte equality observed |
| mp_defer.test | 10 | 0.001289s | 0.001223s | 0.001207s | byte equality observed |
| mp_drop.test | 10 | 0.001247s | 0.001245s | 0.001209s | byte equality observed |
| mp_drop_2.test | 10 | 0.000593s | 0.000582s | 0.001246s | byte equality observed |
| mp_empty.test | 10 | 0.001261s | 0.001236s | 0.001196s | byte equality observed |
| mp_empty_2.test | 10 | 0.000578s | 0.000566s | 0.001221s | byte equality observed |
| mp_erase.test | 10 | 0.001281s | 0.001250s | 0.001209s | byte equality observed |
| mp_erase_2.test | 10 | 0.000575s | 0.000575s | 0.001191s | byte equality observed |
| mp_eval_if.test | 10 | 0.001223s | 0.001280s | 0.001208s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001237s | 0.001251s | 0.001226s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001206s | 0.001241s | 0.001232s | byte equality observed |
| mp_eval_or.test | 10 | 0.001262s | 0.001239s | 0.001255s | byte equality observed |
| mp_fill.test | 10 | 0.001229s | 0.001257s | 0.001193s | byte equality observed |
| mp_fill_2.test | 10 | 0.000591s | 0.000576s | 0.001229s | byte equality observed |
| mp_filter.test | 10 | 0.001259s | 0.001203s | 0.001224s | byte equality observed |
| mp_find.test | 10 | 0.001248s | 0.001231s | 0.001191s | byte equality observed |
| mp_find_if.test | 10 | 0.001260s | 0.001253s | 0.001199s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001228s | 0.001215s | 0.001199s | byte equality observed |
| mp_flatten.test | 10 | 0.001236s | 0.001270s | 0.001217s | byte equality observed |
| mp_fold.test | 10 | 0.001258s | 0.001210s | 0.001229s | byte equality observed |
| mp_fold_q.test | 10 | 0.001211s | 0.001265s | 0.001183s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001224s | 0.001222s | 0.001203s | byte equality observed |
| mp_for_each.test | 10 | 0.001270s | 0.001226s | 0.001220s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001232s | 0.001249s | 0.001248s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001240s | 0.001229s | 0.001240s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001249s | 0.001194s | 0.001215s | byte equality observed |
| mp_front.test | 10 | 0.001223s | 0.001240s | 0.001204s | byte equality observed |
| mp_front_2.test | 10 | 0.000578s | 0.000590s | 0.001218s | byte equality observed |
| mp_identity.test | 10 | 0.001234s | 0.001218s | 0.001212s | byte equality observed |
| mp_if.test | 10 | 0.001265s | 0.001208s | 0.001234s | byte equality observed |
| mp_if_sf.test | 10 | 0.001273s | 0.001207s | 0.001188s | byte equality observed |
| mp_inherit.test | 10 | 0.001227s | 0.001281s | 0.001261s | byte equality observed |
| mp_insert.test | 10 | 0.001264s | 0.001236s | 0.001200s | byte equality observed |
| mp_insert_2.test | 10 | 0.000585s | 0.000588s | 0.001214s | byte equality observed |
| mp_intersperse.test | 10 | 0.001236s | 0.001244s | 0.001232s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001241s | 0.001230s | 0.001206s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001239s | 0.001239s | 0.001215s | byte equality observed |
| mp_iota.test | 10 | 0.001240s | 0.001252s | 0.001193s | byte equality observed |
| mp_iota_2.test | 10 | 0.001232s | 0.001228s | 0.001229s | byte equality observed |
| mp_is_list.test | 10 | 0.001208s | 0.001302s | 0.001243s | byte equality observed |
| mp_is_map.test | 10 | 0.001217s | 0.001189s | 0.001225s | byte equality observed |
| mp_is_set.test | 10 | 0.001223s | 0.001212s | 0.001286s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001250s | 0.001255s | 0.001245s | byte equality observed |
| mp_iterate.test | 10 | 0.001246s | 0.001254s | 0.001233s | byte equality observed |
| mp_join.test | 10 | 0.001230s | 0.001290s | 0.001185s | byte equality observed |
| mp_lambda.test | 10 | 0.001263s | 0.001231s | 0.001277s | byte equality observed |
| mp_less.test | 10 | 0.001243s | 0.001233s | 0.001249s | byte equality observed |
| mp_list_c.test | 10 | 0.001212s | 0.001241s | 0.001263s | byte equality observed |
| mp_list_v.test | 10 | 0.000560s | 0.000597s | 0.001162s | byte equality observed |
| mp_map_contains.test | 10 | 0.001256s | 0.001265s | 0.001222s | byte equality observed |
| mp_map_erase.test | 10 | 0.001239s | 0.001215s | 0.001286s | byte equality observed |
| mp_map_find.test | 10 | 0.001225s | 0.001204s | 0.001222s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001216s | 0.001198s | 0.001257s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001183s | 0.001223s | 0.001235s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001199s | 0.001197s | 0.001171s | byte equality observed |
| mp_map_insert.test | 10 | 0.001242s | 0.001244s | 0.001221s | byte equality observed |
| mp_map_keys.test | 10 | 0.001233s | 0.001247s | 0.001184s | byte equality observed |
| mp_map_replace.test | 10 | 0.001244s | 0.001305s | 0.001219s | byte equality observed |
| mp_map_update.test | 10 | 0.001248s | 0.001223s | 0.001261s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001239s | 0.001239s | 0.001219s | byte equality observed |
| mp_max.test | 10 | 0.001210s | 0.001265s | 0.001256s | byte equality observed |
| mp_max_element.test | 10 | 0.001212s | 0.001229s | 0.001220s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000600s | 0.000590s | 0.001242s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001220s | 0.001252s | 0.001189s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000564s | 0.000583s | 0.001209s | byte equality observed |
| mp_min.test | 10 | 0.001188s | 0.001192s | 0.001195s | byte equality observed |
| mp_min_element.test | 10 | 0.001278s | 0.001212s | 0.001223s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000565s | 0.000582s | 0.001296s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001254s | 0.001279s | 0.001204s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000575s | 0.000573s | 0.001209s | byte equality observed |
| mp_none_of.test | 10 | 0.001223s | 0.001219s | 0.001276s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001220s | 0.001246s | 0.001227s | byte equality observed |
| mp_not_fn.test | 10 | 0.001225s | 0.001234s | 0.001252s | byte equality observed |
| mp_nth_element.test | 10 | 0.001245s | 0.001209s | 0.001274s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001197s | 0.001223s | 0.001238s | byte equality observed |
| mp_or.test | 10 | 0.001177s | 0.001207s | 0.001207s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001171s | 0.001232s | 0.001265s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001211s | 0.001216s | 0.001253s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001247s | 0.001183s | 0.001257s | byte equality observed |
| mp_partition.test | 10 | 0.001205s | 0.001231s | 0.001276s | byte equality observed |
| mp_partition_q.test | 10 | 0.001227s | 0.001209s | 0.001256s | byte equality observed |
| mp_plus.test | 10 | 0.001236s | 0.001187s | 0.001197s | byte equality observed |
| mp_pop_back.test | 10 | 0.001249s | 0.001249s | 0.001209s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000576s | 0.000586s | 0.001235s | byte equality observed |
| mp_pop_front.test | 10 | 0.001245s | 0.001243s | 0.001193s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000576s | 0.000586s | 0.001197s | byte equality observed |
| mp_power_set.test | 10 | 0.001226s | 0.001219s | 0.001181s | byte equality observed |
| mp_product.test | 10 | 0.001227s | 0.001233s | 0.001186s | byte equality observed |
| mp_push_back.test | 10 | 0.001225s | 0.001240s | 0.001185s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000575s | 0.000581s | 0.001220s | byte equality observed |
| mp_push_front.test | 10 | 0.001220s | 0.001244s | 0.001201s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000565s | 0.000566s | 0.001263s | byte equality observed |
| mp_quote.test | 10 | 0.001210s | 0.001226s | 0.001216s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001192s | 0.001258s | 0.001284s | byte equality observed |
| mp_remove.test | 10 | 0.001215s | 0.001233s | 0.001322s | byte equality observed |
| mp_remove_if.test | 10 | 0.001205s | 0.001255s | 0.001240s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001187s | 0.001252s | 0.001230s | byte equality observed |
| mp_rename.test | 10 | 0.001269s | 0.001223s | 0.001276s | byte equality observed |
| mp_rename_2.test | 10 | 0.000619s | 0.000580s | 0.001179s | byte equality observed |
| mp_rename_v.test | 10 | 0.000588s | 0.000592s | 0.001199s | byte equality observed |
| mp_repeat.test | 10 | 0.001261s | 0.001284s | 0.001196s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000571s | 0.000578s | 0.001243s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001237s | 0.001199s | 0.001244s | byte equality observed |
| mp_replace.test | 10 | 0.001262s | 0.001207s | 0.001228s | byte equality observed |
| mp_replace_at.test | 10 | 0.001234s | 0.001210s | 0.001237s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001228s | 0.001262s | 0.001236s | byte equality observed |
| mp_replace_front.test | 10 | 0.001247s | 0.001250s | 0.001203s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000559s | 0.000581s | 0.001236s | byte equality observed |
| mp_replace_if.test | 10 | 0.001236s | 0.001229s | 0.001206s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001227s | 0.001270s | 0.001212s | byte equality observed |
| mp_replace_second.test | 10 | 0.001210s | 0.001249s | 0.001238s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000575s | 0.000577s | 0.001174s | byte equality observed |
| mp_replace_third.test | 10 | 0.001243s | 0.001254s | 0.001184s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000575s | 0.000573s | 0.001195s | byte equality observed |
| mp_reverse.test | 10 | 0.001269s | 0.001206s | 0.001228s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001253s | 0.001258s | 0.001239s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001204s | 0.001224s | 0.001224s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001228s | 0.001255s | 0.001265s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001232s | 0.001204s | 0.001215s | byte equality observed |
| mp_same.test | 10 | 0.001186s | 0.001257s | 0.001267s | byte equality observed |
| mp_second.test | 10 | 0.001225s | 0.001214s | 0.001192s | byte equality observed |
| mp_second_2.test | 10 | 0.000584s | 0.000588s | 0.001236s | byte equality observed |
| mp_set_contains.test | 10 | 0.001230s | 0.001275s | 0.001217s | byte equality observed |
| mp_set_difference.test | 10 | 0.001248s | 0.001281s | 0.001252s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001233s | 0.001246s | 0.001262s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001232s | 0.001241s | 0.001272s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001250s | 0.001263s | 0.001207s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001256s | 0.001249s | 0.001265s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001238s | 0.001264s | 0.001231s | byte equality observed |
| mp_set_union.test | 10 | 0.001205s | 0.001289s | 0.001251s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001230s | 0.001279s | 0.001248s | byte equality observed |
| mp_similar.test | 10 | 0.001223s | 0.001239s | 0.001249s | byte equality observed |
| mp_size.test | 10 | 0.001218s | 0.001246s | 0.001215s | byte equality observed |
| mp_size_2.test | 10 | 0.000585s | 0.000574s | 0.001172s | byte equality observed |
| mp_slice.test | 10 | 0.001243s | 0.001211s | 0.001190s | byte equality observed |
| mp_slice_2.test | 10 | 0.000582s | 0.000579s | 0.001164s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001245s | 0.001262s | 0.001218s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001237s | 0.001191s | 0.001275s | byte equality observed |
| mp_sort.test | 10 | 0.001206s | 0.001245s | 0.001253s | byte equality observed |
| mp_sort_q.test | 10 | 0.001215s | 0.001234s | 0.001254s | byte equality observed |
| mp_split.test | 10 | 0.001228s | 0.001246s | 0.001224s | byte equality observed |
| mp_starts_with.test | 10 | 0.001238s | 0.001285s | 0.001320s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001198s | 0.001231s | 0.001239s | byte equality observed |
| mp_take.test | 10 | 0.001257s | 0.001243s | 0.001226s | byte equality observed |
| mp_take_2.test | 10 | 0.000574s | 0.000586s | 0.001194s | byte equality observed |
| mp_third.test | 10 | 0.001255s | 0.001257s | 0.001214s | byte equality observed |
| mp_third_2.test | 10 | 0.000584s | 0.000587s | 0.001173s | byte equality observed |
| mp_transform.test | 10 | 0.001225s | 0.001262s | 0.001189s | byte equality observed |
| mp_transform_2.test | 5 | 0.001162s | 0.001256s | 0.001174s | byte equality observed |
| mp_transform_front.test | 10 | 0.001265s | 0.001257s | 0.001210s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000577s | 0.000569s | 0.001299s | byte equality observed |
| mp_transform_if.test | 10 | 0.001230s | 0.001225s | 0.001265s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001220s | 0.001207s | 0.001260s | byte equality observed |
| mp_transform_q.test | 10 | 0.001251s | 0.001213s | 0.001233s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001242s | 0.001185s | 0.001279s | byte equality observed |
| mp_transform_second.test | 10 | 0.001223s | 0.001228s | 0.001202s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000585s | 0.000591s | 0.001297s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001239s | 0.001230s | 0.001256s | byte equality observed |
| mp_transform_third.test | 10 | 0.001231s | 0.001258s | 0.001209s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000584s | 0.000587s | 0.001259s | byte equality observed |
| mp_unique.test | 10 | 0.001198s | 0.001203s | 0.001176s | byte equality observed |
| mp_unique_if.test | 10 | 0.001281s | 0.001304s | 0.001235s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001238s | 0.001241s | 0.001268s | byte equality observed |
| mp_valid.test | 10 | 0.001227s | 0.001277s | 0.001197s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001236s | 0.001271s | 0.001225s | byte equality observed |
| mp_value.test | 10 | 0.000585s | 0.000581s | 0.001199s | byte equality observed |
| mp_with_index.test | 10 | 0.001658s | 0.001600s | 0.001518s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000567s | 0.000590s | 0.001181s | byte equality observed |
| mpl.test | 10 | 0.001214s | 0.001181s | 0.001211s | byte equality observed |
| mpl_list.test | 10 | 0.001209s | 0.001197s | 0.001252s | byte equality observed |
| mpl_tuple.test | 10 | 0.001218s | 0.001231s | 0.001246s | byte equality observed |
| mpl_version.test | 10 | 0.001224s | 0.001235s | 0.001224s | byte equality observed |
| set_version.test | 10 | 0.001225s | 0.001240s | 0.001232s | byte equality observed |
| tuple_apply.test | 10 | 0.001237s | 0.001220s | 0.001211s | byte equality observed |
| tuple_for_each.test | 10 | 0.001229s | 0.001220s | 0.001226s | byte equality observed |
| tuple_transform.test | 10 | 0.001225s | 0.001179s | 0.001217s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001268s | 0.001203s | 0.001239s | byte equality observed |
| tuple_version.test | 10 | 0.001208s | 0.001213s | 0.001213s | byte equality observed |
| utility_version.test | 10 | 0.001214s | 0.001216s | 0.001212s | byte equality observed |
| version.test | 10 | 0.001239s | 0.001220s | 0.001234s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
