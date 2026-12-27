# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.471698 | 1.017175 | 1.615535 | 0.001821 | 0.001802 | 0.001651 |
| any.test | RUN | 0.459312 | 0.979558 | 1.575003 | 0.001914 | 0.001825 | 0.001630 |
| clear.test | RUN | 0.339334 | 0.861550 | 1.192229 | 0.001702 | 0.001762 | 0.002152 |
| copy.test | RUN | 0.292542 | 0.652436 | 0.987640 | 0.001732 | 0.002073 | 0.001887 |
| count.test | RUN | 0.327309 | 0.720079 | 1.091713 | 0.001870 | 0.001974 | 0.001769 |
| count_if.test | RUN | 0.308462 | 0.674853 | 1.025218 | 0.001904 | 0.002090 | 0.002121 |
| erase.test | RUN | 0.424660 | 1.185758 | 1.624567 | 0.001864 | 0.002131 | 0.001767 |
| erase_key.test | RUN | 0.420843 | 1.180649 | 1.546986 | 0.001842 | 0.001882 | 0.001996 |
| filter.test | RUN | 0.385755 | 0.994484 | 1.379633 | 0.002371 | 0.002159 | 0.002061 |
| filter_if.test | RUN | 0.425142 | 1.182764 | 1.593113 | 0.001836 | 0.002380 | 0.001914 |
| find.test | RUN | 0.368793 | 0.844868 | 1.228395 | 0.002026 | 0.001936 | 0.001662 |
| find_if.test | RUN | 0.351645 | 0.742712 | 1.192044 | 0.001886 | 0.001945 | 0.001825 |
| fold.test | RUN | 0.396035 | 0.937410 | 1.413400 | 0.002076 | 0.002196 | 0.002068 |
| for_each.test | RUN | 0.350189 | 0.856192 | 1.214429 | 0.001952 | 0.002249 | 0.002112 |
| insert.test | RUN | 0.496152 | 1.520737 | 1.920177 | 0.002078 | 0.001892 | 0.001818 |
| insert_range.test | RUN | 0.505458 | 1.492720 | 1.935576 | 0.001796 | 0.001958 | 0.001889 |
| iter_fold.test | RUN | 0.601497 | 1.460460 | 2.259696 | 0.002014 | 0.002150 | 0.002119 |
| move.test | RUN | 0.303122 | 0.697069 | 1.017588 | 0.002118 | 0.002076 | 0.001822 |
| none.test | RUN | 0.499810 | 0.960553 | 1.598849 | 0.001586 | 0.002162 | 0.001734 |
| pop_back.test | RUN | 0.481059 | 1.281201 | 1.751663 | 0.001988 | 0.001908 | 0.002076 |
| pop_front.test | RUN | 0.395802 | 1.067108 | 1.423233 | 0.002024 | 0.002067 | 0.002010 |
| push_back.test | RUN | 0.492808 | 1.492515 | 1.889743 | 0.001970 | 0.002400 | 0.002056 |
| push_front.test | RUN | 0.443515 | 1.240040 | 1.596609 | 0.001959 | 0.002106 | 0.001968 |
| remove.test | RUN | 0.490009 | 1.424466 | 1.917865 | 0.001880 | 0.001860 | 0.001860 |
| remove_if.test | RUN | 0.422785 | 1.189636 | 1.640710 | 0.002008 | 0.002123 | 0.001936 |
| replace.test | RUN | 0.411040 | 1.140875 | 1.461162 | 0.001879 | 0.002132 | 0.001882 |
| replace_if.test | RUN | 0.410888 | 1.117961 | 1.478462 | 0.002097 | 0.002170 | 0.002062 |
| reverse_fold.test | RUN | 0.647067 | 1.639720 | 2.575016 | 0.001906 | 0.001872 | 0.001685 |
| reverse_iter_fold.test | RUN | 0.664639 | 1.709187 | 2.644640 | 0.001547 | 0.002164 | 0.002194 |
| reverse.test | RUN | 0.410905 | 1.188041 | 1.556014 | 0.002282 | 0.002130 | 0.001860 |
| segmented_for_each.test | RUN | 0.706775 | 2.223519 | 3.069743 | 0.001965 | 0.001764 | 0.001772 |
| segmented_find.test | RUN | 0.452219 | 1.172072 | 1.748958 | 0.001958 | 0.001985 | 0.001811 |
| segmented_find_if.test | RUN | 0.454607 | 1.203365 | 1.786965 | 0.001869 | 0.001736 | 0.001657 |
| segmented_fold.test | RUN | 0.535484 | 1.549526 | 2.212333 | 0.002197 | 0.002154 | 0.002006 |
| transform.test | RUN | 0.437341 | 1.219799 | 1.630007 | 0.001946 | 0.002126 | 0.002010 |
| join.test | RUN | 0.333711 | 0.763529 | 1.140586 | 0.001980 | 0.002116 | 0.001924 |
| zip.test | RUN | 0.564544 | 1.432764 | 2.160592 | 0.001880 | 0.002080 | 0.002030 |
| zip2.test | RUN | 0.561629 | 1.385529 | 2.028055 | 0.001810 | 0.001877 | 0.002019 |
| zip_ignore.test | RUN | 0.419587 | 0.985504 | 1.391153 | 0.001751 | 0.001970 | 0.002026 |
| flatten.test | RUN | 0.398669 | 1.041823 | 1.443844 | 0.001824 | 0.001952 | 0.001878 |
| ticket-5490.test | COMPILE | 0.208902 | 0.486710 | 0.588937 | — | — | — |
| as_deque.test | RUN | 0.399361 | 0.992952 | 1.493299 | 0.001883 | 0.002106 | 0.002116 |
| as_list.test | RUN | 0.447795 | 1.215158 | 1.645682 | 0.001863 | 0.002040 | 0.002087 |
| as_map.test | RUN | 0.440984 | 1.182417 | 1.627877 | 0.002003 | 0.001536 | 0.001849 |
| as_map_assoc.test | RUN | 0.430638 | 1.140750 | 1.499201 | 0.001834 | 0.001893 | 0.002026 |
| as_set.test | RUN | 0.502463 | 1.375546 | 1.865036 | 0.001884 | 0.001884 | 0.001944 |
| as_vector.test | RUN | 0.450140 | 1.212081 | 1.626373 | 0.001764 | 0.001455 | 0.001927 |
| boost_tuple.test | RUN | 0.468911 | 1.245725 | 1.644473 | 0.002070 | 0.001748 | 0.001874 |
| boost_tuple_iterator.test | RUN | 0.316408 | 0.744742 | 1.023709 | 0.001776 | 0.001939 | 0.001623 |
| cons.test | RUN | 0.567179 | 1.359158 | 1.926353 | 0.001804 | 0.001682 | 0.002022 |
| convert_boost_tuple.test | RUN | 0.353794 | 1.044652 | 1.251845 | 0.001874 | 0.001821 | 0.001910 |
| convert_deque.test | RUN | 0.361151 | 1.040085 | 1.269141 | 0.001779 | 0.001804 | 0.001648 |
| convert_list.test | RUN | 0.361332 | 1.071367 | 1.292351 | 0.001836 | 0.001844 | 0.002038 |
| convert_std_pair.test | RUN | 0.370747 | 1.055103 | 1.301797 | 0.002055 | 0.001864 | 0.001620 |
| convert_std_tuple.test | RUN | 0.354249 | 1.046775 | 1.250906 | 0.001657 | 0.001834 | 0.001658 |
| convert_vector.test | RUN | 0.356013 | 1.056194 | 1.287059 | 0.002070 | 0.001908 | 0.001954 |
| filter_view.test | RUN | 0.423582 | 1.112083 | 1.528144 | 0.002117 | 0.001763 | 0.002042 |
| hash.test | RUN | 0.432538 | 1.006041 | 1.493869 | 0.001565 | 0.001930 | 0.001781 |
| io.test | RUN | 0.457541 | 1.440225 | 1.723612 | 0.001823 | 0.002293 | 0.002182 |
| iterator_range.test | RUN | 0.421264 | 1.055226 | 1.445312 | 0.001842 | 0.002046 | 0.001818 |
| joint_view.test | RUN | 0.555337 | 1.777206 | 2.126651 | 0.002080 | 0.002118 | 0.001812 |
| list_comparison.test | RUN | 0.310901 | 0.753300 | 1.063143 | 0.001950 | 0.001885 | 0.001780 |
| list_construction.test | RUN | 0.309021 | 0.746927 | 1.046099 | 0.001670 | 0.001976 | 0.001626 |
| list_copy.test | RUN | 0.458214 | 1.297726 | 1.770654 | 0.001799 | 0.001700 | 0.002012 |
| list_iterator.test | RUN | 0.309172 | 0.772806 | 1.012142 | 0.001879 | 0.001758 | 0.001855 |
| list_hash.test | RUN | 0.423593 | 1.349219 | 1.452196 | 0.001880 | 0.002282 | 0.001872 |
| list_make.test | RUN | 0.333914 | 0.802413 | 1.118521 | 0.001964 | 0.001780 | 0.001881 |
| list_misc.test | RUN | 0.409591 | 0.971352 | 1.381832 | 0.001814 | 0.002242 | 0.001788 |
| list_mutate.test | RUN | 0.292532 | 0.637123 | 0.889683 | 0.001841 | 0.001958 | 0.002038 |
| list_nest.test | RUN | 0.567185 | 1.761952 | 2.436250 | 0.001955 | 0.001885 | 0.001917 |
| list_tie.test | RUN | 0.321588 | 0.722199 | 1.007741 | 0.001740 | 0.001884 | 0.001844 |
| list_value_at.test | RUN | 0.294041 | 0.719455 | 0.942525 | 0.002134 | 0.001942 | 0.002054 |
| deque_comparison.test | RUN | 0.306500 | 0.733355 | 1.120994 | 0.001890 | 0.001733 | 0.001894 |
| deque_construction.test | RUN | 0.308129 | 0.740287 | 1.033673 | 0.002060 | 0.001886 | 0.002048 |
| deque_copy.test | RUN | 0.444920 | 1.192374 | 1.674765 | 0.001742 | 0.001939 | 0.002046 |
| deque_iterator.test | RUN | 0.311404 | 0.798522 | 0.993052 | 0.001730 | 0.002044 | 0.002094 |
| deque_hash.test | RUN | 0.422950 | 1.277734 | 1.540664 | 0.001872 | 0.001904 | 0.001940 |
| deque_is_constructible.test | COMPILE | 0.160354 | 0.348233 | 0.477201 | — | — | — |
| deque_make.test | RUN | 0.321381 | 0.749534 | 1.049886 | 0.001617 | 0.002036 | 0.002108 |
| deque_misc.test | RUN | 0.417380 | 0.915989 | 1.335190 | 0.001654 | 0.001794 | 0.001998 |
| deque_move.test | RUN | 0.320186 | 0.789122 | 1.047508 | 0.001785 | 0.002134 | 0.001636 |
| deque_mutate.test | RUN | 0.281587 | 0.649204 | 0.940807 | 0.001695 | 0.001846 | 0.001876 |
| deque_nest.test | RUN | 0.835963 | 2.780582 | 3.804900 | 0.002124 | 0.001974 | 0.001611 |
| deque_tie.test | RUN | 0.299395 | 0.711686 | 1.020788 | 0.002345 | 0.002070 | 0.001899 |
| deque_value_at.test | RUN | 0.298753 | 0.624728 | 0.965950 | 0.001649 | 0.002146 | 0.002024 |
| front_extended_deque.test | RUN | 0.436938 | 0.961114 | 1.425639 | 0.001899 | 0.002149 | 0.001868 |
| back_extended_deque.test | RUN | 0.427600 | 1.026090 | 1.398528 | 0.001746 | 0.002052 | 0.001945 |
| make_list.test | RUN | 0.333544 | 0.769831 | 1.154853 | 0.001862 | 0.002050 | 0.001929 |
| make_vector.test | RUN | 0.339023 | 0.781423 | 1.060448 | 0.002032 | 0.002130 | 0.001818 |
| map.test | RUN | 0.446525 | 1.190057 | 1.515133 | 0.001804 | 0.001786 | 0.001870 |
| map_comparison.test | RUN | 0.316111 | 0.738570 | 1.105958 | 0.001914 | 0.002136 | 0.002058 |
| map_construction.test | RUN | 0.323391 | 0.769395 | 1.061559 | 0.001676 | 0.001687 | 0.001724 |
| map_copy.test | RUN | 0.383023 | 0.941691 | 1.274455 | 0.001984 | 0.001910 | 0.001842 |
| map_misc.test | RUN | 0.400261 | 0.944189 | 1.305607 | 0.001760 | 0.001792 | 0.001695 |
| map_move.test | RUN | 0.319112 | 0.805793 | 1.036641 | 0.002009 | 0.002030 | 0.001678 |
| map_mutate.test | RUN | 0.289765 | 0.615997 | 0.924959 | 0.001829 | 0.001720 | 0.002028 |
| map_tie.test | RUN | 0.300510 | 0.663094 | 0.970686 | 0.001952 | 0.001928 | 0.002026 |
| nil.test | RUN | 0.200078 | 0.441843 | 0.675370 | 0.002030 | 0.002078 | 0.001880 |
| nview.test | RUN | 0.391882 | 0.932609 | 1.390884 | 0.001824 | 0.002199 | 0.002034 |
| reverse_view.test | RUN | 0.521617 | 1.531626 | 1.973600 | 0.002102 | 0.002258 | 0.002111 |
| segmented_iterator_range.test | RUN | 0.615704 | 1.825419 | 2.390321 | 0.001997 | 0.001973 | 0.001964 |
| set.test | RUN | 0.395384 | 1.018358 | 1.392006 | 0.001832 | 0.002046 | 0.002047 |
| single_view.test | RUN | 0.367271 | 0.961071 | 1.275567 | 0.002006 | 0.002230 | 0.002157 |
| std_pair.test | RUN | 0.458016 | 1.189430 | 1.592585 | 0.002122 | 0.001876 | 0.001893 |
| boost_array.test | RUN | 0.377939 | 0.822603 | 1.199066 | 0.001500 | 0.002092 | 0.002011 |
| array.test | RUN | 0.380880 | 0.883135 | 1.172555 | 0.001924 | 0.001920 | 0.001994 |
| std_array.test | RUN | 0.378804 | 0.855499 | 1.203114 | 0.002036 | 0.002100 | 0.001981 |
| tuple_comparison.test | RUN | 0.341418 | 0.789602 | 1.156067 | 0.002070 | 0.002089 | 0.001657 |
| tuple_construction.test | RUN | 0.346669 | 0.785165 | 1.167190 | 0.002024 | 0.001925 | 0.001618 |
| tuple_conversion.test | RUN | 0.704107 | 2.383753 | 3.535198 | 0.001698 | 0.002161 | 0.001986 |
| tuple_copy.test | RUN | 0.519297 | 1.415562 | 1.936289 | 0.001694 | 0.002053 | 0.001525 |
| tuple_element.test | RUN | 0.318433 | 0.707029 | 1.059163 | 0.001810 | 0.002050 | 0.001738 |
| tuple_make.test | RUN | 0.346560 | 0.826203 | 1.161017 | 0.002076 | 0.001930 | 0.001743 |
| tuple_misc.test | RUN | 0.436872 | 1.023791 | 1.457119 | 0.001892 | 0.001892 | 0.001847 |
| tuple_mutate.test | RUN | 0.308157 | 0.653469 | 1.007820 | 0.002054 | 0.001846 | 0.001890 |
| tuple_nest.test | RUN | 1.150577 | 4.664136 | 6.598273 | 0.001896 | 0.001634 | 0.001984 |
| tuple_hash.test | RUN | 0.466846 | 1.410471 | 1.497290 | 0.002000 | 0.002116 | 0.002060 |
| tuple_tie.test | RUN | 0.338358 | 0.724378 | 1.163490 | 0.001835 | 0.002158 | 0.002050 |
| tuple_traits__maybe_variadic.test | RUN | 0.338470 | 0.928733 | 1.220219 | 0.001905 | 0.001970 | 0.002026 |
| tuple_traits__no_variadic.test | RUN | 0.401328 | 0.947250 | 1.231775 | 0.001962 | 0.002096 | 0.001876 |
| transform_view.test | RUN | 0.518940 | 1.514262 | 1.961532 | 0.001909 | 0.002064 | 0.002188 |
| identity_view.test | RUN | 0.501511 | 1.394784 | 1.840014 | 0.001780 | 0.001838 | 0.001898 |
| vector_comparison.test | RUN | 0.328688 | 0.795027 | 1.062934 | 0.001840 | 0.001536 | 0.002072 |
| vector_construction.test | RUN | 0.323500 | 0.739406 | 1.096902 | 0.002024 | 0.001944 | 0.001785 |
| vector_conversion.test | RUN | 0.843257 | 3.092624 | 4.561624 | 0.002040 | 0.001890 | 0.002082 |
| vector_copy.test | RUN | 0.467680 | 1.386929 | 1.939420 | 0.002122 | 0.002038 | 0.001682 |
| vector_iterator.test | RUN | 0.316169 | 0.745604 | 1.061375 | 0.002192 | 0.001815 | 0.002007 |
| vector_make.test | RUN | 0.337620 | 0.768165 | 1.130798 | 0.001910 | 0.001752 | 0.002024 |
| vector_misc.test | RUN | 0.411714 | 1.019604 | 1.347676 | 0.001833 | 0.001896 | 0.002100 |
| vector_move.test | RUN | 0.320198 | 0.769793 | 1.058441 | 0.001863 | 0.001814 | 0.001776 |
| vector_mutate.test | RUN | 0.296175 | 0.633684 | 0.957933 | 0.001665 | 0.001910 | 0.001972 |
| vector_n.test | RUN | 0.366493 | 0.819636 | 1.251516 | 0.002130 | 0.002200 | 0.002058 |
| vector_nest.test | RUN | 1.195441 | 4.891872 | 6.718637 | 0.002048 | 0.001741 | 0.001838 |
| vector_hash.test | RUN | 0.437747 | 1.306716 | 1.421414 | 0.002422 | 0.001902 | 0.002056 |
| vector_tie.test | RUN | 0.309150 | 0.719598 | 1.061565 | 0.001956 | 0.001896 | 0.002002 |
| vector_traits__maybe_variadic.test | RUN | 0.325465 | 0.882595 | 1.054232 | 0.001978 | 0.001968 | 0.002008 |
| vector_traits__no_variadic.test | RUN | 0.349860 | 0.880900 | 1.136836 | 0.002064 | 0.001962 | 0.002013 |
| vector_value_at.test | RUN | 0.307749 | 0.687205 | 1.002718 | 0.001831 | 0.001841 | 0.001910 |
| zip_view.test | RUN | 0.596279 | 1.634492 | 2.492116 | 0.002415 | 0.001908 | 0.002023 |
| zip_view2.test | RUN | 0.496861 | 1.193701 | 1.805301 | 0.001836 | 0.001692 | 0.001863 |
| zip_view_ignore.test | RUN | 0.477811 | 1.094898 | 1.663010 | 0.001722 | 0.001980 | 0.001868 |
| repetitive_view.test | RUN | 0.786332 | 2.138151 | 3.116771 | 0.001778 | 0.002193 | 0.001992 |
| deduce_sequence.test | RUN | 0.404192 | 0.874512 | 1.249191 | 0.001837 | 0.001964 | 0.001522 |
| adapt_adt_named.test | RUN | 0.432101 | 1.259823 | 1.595147 | 0.001920 | 0.002174 | 0.002023 |
| adapt_adt_named_empty.test | RUN | 0.383356 | 1.002162 | 1.275224 | 0.001754 | 0.001706 | 0.001888 |
| adapt_adt.test | RUN | 0.493254 | 1.567619 | 1.897245 | 0.001898 | 0.002024 | 0.001977 |
| adapt_adt_empty.test | RUN | 0.381099 | 0.999169 | 1.292741 | 0.001895 | 0.002188 | 0.002056 |
| adapt_assoc_adt_named.test | RUN | 0.485467 | 1.242376 | 1.696908 | 0.002010 | 0.002150 | 0.002015 |
| adapt_assoc_adt_named_empty.test | RUN | 0.382504 | 0.948591 | 1.300558 | 0.001912 | 0.002158 | 0.002078 |
| adapt_assoc_adt.test | RUN | 0.494303 | 1.300009 | 1.797989 | 0.001750 | 0.002266 | 0.002078 |
| adapt_assoc_adt_empty.test | RUN | 0.378219 | 0.995572 | 1.263819 | 0.001928 | 0.001894 | 0.002078 |
| adapt_assoc_struct_named.test | RUN | 0.477511 | 1.254536 | 1.637606 | 0.001657 | 0.001782 | 0.002130 |
| adapt_assoc_struct_named_empty.test | RUN | 0.381007 | 0.964686 | 1.290142 | 0.002014 | 0.002011 | 0.002078 |
| adapt_assoc_struct.test | RUN | 0.436066 | 1.225572 | 1.587873 | 0.001638 | 0.001812 | 0.001960 |
| adapt_assoc_struct_empty.test | RUN | 0.381678 | 0.997447 | 1.302175 | 0.001966 | 0.001703 | 0.002078 |
| adapt_assoc_tpl_adt.test | RUN | 0.504298 | 1.344350 | 1.829665 | 0.001847 | 0.001897 | 0.001803 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.379874 | 0.976188 | 1.258880 | 0.001835 | 0.002064 | 0.001905 |
| adapt_assoc_tpl_struct.test | RUN | 0.414612 | 1.130965 | 1.568980 | 0.001774 | 0.001949 | 0.002058 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.372923 | 0.980892 | 1.271445 | 0.001950 | 0.001909 | 0.001858 |
| adapt_struct_named.test | RUN | 0.432709 | 1.188954 | 1.537264 | 0.001888 | 0.001941 | 0.001951 |
| adapt_struct_named_empty.test | RUN | 0.385574 | 1.003193 | 1.291630 | 0.001779 | 0.001750 | 0.001841 |
| adapt_struct.test | RUN | 0.471818 | 1.340035 | 1.732676 | 0.001769 | 0.001978 | 0.001960 |
| adapt_struct_empty.test | RUN | 0.380651 | 0.985944 | 1.284408 | 0.001849 | 0.002012 | 0.002031 |
| adapt_tpl_adt.test | RUN | 0.483609 | 1.545267 | 1.802946 | 0.001668 | 0.001882 | 0.001970 |
| adapt_tpl_adt_empty.test | RUN | 0.385030 | 0.981109 | 1.312277 | 0.001956 | 0.002206 | 0.001960 |
| adapt_tpl_struct.test | RUN | 0.401389 | 1.099951 | 1.436274 | 0.001884 | 0.001968 | 0.001764 |
| adapt_tpl_struct_empty.test | RUN | 0.382838 | 1.035307 | 1.314817 | 0.001726 | 0.001977 | 0.002243 |
| adt_attribute_proxy.test | RUN | 0.422651 | 0.970614 | 1.409090 | 0.001952 | 0.002144 | 0.001996 |
| define_struct.test | RUN | 0.504593 | 1.309467 | 1.814545 | 0.001903 | 0.002176 | 0.002138 |
| define_struct_empty.test | RUN | 0.443883 | 1.094777 | 1.467952 | 0.001899 | 0.001980 | 0.002120 |
| define_struct_move.test | RUN | 0.291117 | 0.635300 | 0.926991 | 0.001716 | 0.001933 | 0.002082 |
| define_struct_inline.test | RUN | 0.555745 | 1.552901 | 2.079399 | 0.001954 | 0.001943 | 0.002047 |
| define_struct_inline_empty.test | RUN | 0.463875 | 1.086983 | 1.486889 | 0.001738 | 0.001679 | 0.001956 |
| define_struct_inline_move.test | RUN | 0.303084 | 0.660781 | 0.944680 | 0.001889 | 0.001982 | 0.002026 |
| define_assoc_struct.test | RUN | 0.516762 | 1.270690 | 1.746658 | 0.002031 | 0.002152 | 0.002020 |
| define_assoc_struct_empty.test | RUN | 0.453520 | 1.081149 | 1.520215 | 0.002054 | 0.001881 | 0.002080 |
| define_assoc_struct_move.test | RUN | 0.285070 | 0.615115 | 0.945200 | 0.002077 | 0.002117 | 0.002046 |
| define_tpl_struct.test | RUN | 0.498144 | 1.286153 | 1.707378 | 0.001978 | 0.001804 | 0.001586 |
| define_tpl_struct_empty.test | RUN | 0.460536 | 1.095443 | 1.513239 | 0.001947 | 0.002136 | 0.002092 |
| define_tpl_struct_move.test | RUN | 0.291878 | 0.658541 | 0.939819 | 0.001903 | 0.001888 | 0.001716 |
| define_tpl_struct_inline.test | RUN | 0.517681 | 1.523249 | 1.897562 | 0.001842 | 0.001980 | 0.001630 |
| define_tpl_struct_inline_empty.test | RUN | 0.458774 | 1.075151 | 1.501103 | 0.001840 | 0.002006 | 0.002042 |
| define_tpl_struct_inline_move.test | RUN | 0.305808 | 0.606568 | 0.965379 | 0.001972 | 0.002116 | 0.001661 |
| define_assoc_tpl_struct.test | RUN | 0.509566 | 1.330377 | 1.738592 | 0.001912 | 0.002056 | 0.001937 |
| define_assoc_tpl_struct_empty.test | RUN | 0.470109 | 1.099690 | 1.524354 | 0.001843 | 0.001906 | 0.001622 |
| define_assoc_tpl_struct_move.test | RUN | 0.293302 | 0.658553 | 0.961308 | 0.001891 | 0.001993 | 0.001948 |
| std_tuple.test | RUN | 0.307760 | 0.711664 | 1.008052 | 0.001994 | 0.001531 | 0.001982 |
| std_tuple_iterator.test | RUN | 0.304501 | 0.748246 | 1.016536 | 0.001707 | 0.002087 | 0.001960 |
| ref_vector.test | RUN | 0.345143 | 0.748800 | 1.104902 | 0.001882 | 0.002106 | 0.001882 |
| flatten_view.test | RUN | 0.372903 | 0.963300 | 1.284764 | 0.001946 | 0.002148 | 0.002002 |
| github-159.test | COMPILE | 0.166637 | 0.334149 | 0.466686 | — | — | — |
| github-176.test | RUN | 0.347271 | 0.838585 | 1.129260 | 0.002220 | 0.001901 | 0.001955 |
| size.test | COMPILE | 0.290629 | 0.593301 | 0.882989 | — | — | — |
| fused.test | RUN | 0.418086 | 0.890922 | 1.304285 | 0.001564 | 0.002068 | 0.001885 |
| fused_function_object.test | RUN | 0.303517 | 0.673329 | 0.965682 | 0.001871 | 0.002144 | 0.001929 |
| fused_procedure.test | RUN | 0.393230 | 0.855890 | 1.282328 | 0.001779 | 0.002086 | 0.001696 |
| unfused.test | RUN | 0.312414 | 0.714530 | 1.028724 | 0.001964 | 0.001898 | 0.001744 |
| unfused_typed.test | RUN | 0.316691 | 0.758765 | 1.044865 | 0.001730 | 0.002095 | 0.001854 |
| make_fused.test | RUN | 0.402296 | 0.891336 | 1.313645 | 0.001798 | 0.001901 | 0.001485 |
| make_fused_function_object.test | RUN | 0.303874 | 0.695024 | 0.991640 | 0.001408 | 0.001993 | 0.002012 |
| make_fused_procedure.test | RUN | 0.395266 | 0.866583 | 1.259793 | 0.002056 | 0.002204 | 0.002059 |
| make_unfused.test | RUN | 0.307054 | 0.697642 | 1.005155 | 0.002018 | 0.001866 | 0.002070 |
| invoke.test | RUN | 0.760951 | 2.420967 | 3.338682 | 0.001742 | 0.001533 | 0.002131 |
| invoke_function_object.test | RUN | 0.389317 | 0.898141 | 1.289642 | 0.002098 | 0.002140 | 0.001489 |
| invoke_procedure.test | RUN | 0.623887 | 1.789840 | 2.629013 | 0.001795 | 0.001886 | 0.001988 |
| swap.test | RUN | 0.480502 | 1.127355 | 1.585207 | 0.001804 | 0.001894 | 0.002030 |
| is_sequence.test | COMPILE | 0.076495 | 0.166569 | 0.202165 | — | — | — |
| is_view.test | COMPILE | 0.077795 | 0.169797 | 0.203876 | — | — | — |
| pair_deque.test | COMPILE | 0.170727 | 0.353146 | 0.463534 | — | — | — |
| pair_list.test | COMPILE | 0.169644 | 0.356390 | 0.476970 | — | — | — |
| pair_map.test | COMPILE | 0.174158 | 0.376101 | 0.493131 | — | — | — |
| pair_set.test | COMPILE | 0.174790 | 0.369175 | 0.503811 | — | — | — |
| pair_vector.test | COMPILE | 0.171075 | 0.371519 | 0.470687 | — | — | — |
| pair_nest.test | COMPILE | 0.074717 | 0.152292 | 0.207101 | — | — | — |
| index_sequence.test | COMPILE | 0.059883 | 0.105711 | 0.140603 | — | — | — |
| and.test | COMPILE | 0.047036 | 0.076548 | 0.093261 | — | — | — |
| tag_of.test | COMPILE | 0.078589 | 0.151515 | 0.182271 | — | — | — |
| unused.test | COMPILE | 0.041933 | 0.101043 | 0.120250 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.072821 | 0.140103 | 0.189907 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.056240 | 0.117322 | 0.161332 | — | — | — |
| quick.test | RUN | 0.198911 | 0.449656 | 0.597048 | 0.000606 | 0.001421 | 0.001412 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.005×, 1.001× | 0.996× |
| clang | 1.001× | 1.001×, 1.001× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001259s | 0.001282s | 0.001200s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001283s | 0.001270s | 0.001217s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001242s | 0.001228s | 0.001217s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001245s | 0.001256s | 0.001316s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001244s | 0.001260s | 0.001263s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001266s | 0.001233s | 0.001204s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001258s | 0.001185s | 0.001240s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001259s | 0.001182s | 0.001236s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001271s | 0.001239s | 0.001259s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001232s | 0.001227s | 0.001225s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001290s | 0.001235s | 0.001217s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001265s | 0.001249s | 0.001238s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001255s | 0.001201s | 0.001256s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001287s | 0.001185s | 0.001260s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001272s | 0.001242s | 0.001244s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001267s | 0.001227s | 0.001219s | byte equality observed |
| adapt_struct.test | 10 | 0.001257s | 0.001291s | 0.001242s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001216s | 0.001227s | 0.001229s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001255s | 0.001266s | 0.001279s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001219s | 0.001269s | 0.001246s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001277s | 0.001270s | 0.001244s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001212s | 0.001267s | 0.001228s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001259s | 0.001202s | 0.001256s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001260s | 0.001199s | 0.001230s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001238s | 0.001300s | 0.001222s | byte equality observed |
| all.test | 10 | 0.001213s | 0.001223s | 0.001184s | byte equality observed |
| any.test | 10 | 0.001214s | 0.001234s | 0.001203s | byte equality observed |
| array.test | 10 | 0.001257s | 0.001233s | 0.001239s | byte equality observed |
| as_deque.test | 10 | 0.001216s | 0.001184s | 0.001185s | byte equality observed |
| as_list.test | 10 | 0.001244s | 0.001248s | 0.001230s | byte equality observed |
| as_map.test | 10 | 0.001260s | 0.001212s | 0.001273s | byte equality observed |
| as_map_assoc.test | 10 | 0.001246s | 0.001219s | 0.001292s | byte equality observed |
| as_set.test | 10 | 0.001253s | 0.001239s | 0.001245s | byte equality observed |
| as_vector.test | 10 | 0.001233s | 0.001327s | 0.001260s | byte equality observed |
| back_extended_deque.test | 10 | 0.001227s | 0.001159s | 0.001247s | byte equality observed |
| boost_array.test | 10 | 0.001200s | 0.001214s | 0.001189s | byte equality observed |
| boost_tuple.test | 10 | 0.001219s | 0.001240s | 0.001212s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001213s | 0.001190s | 0.001211s | byte equality observed |
| clear.test | 10 | 0.001221s | 0.001263s | 0.001256s | byte equality observed |
| cons.test | 10 | 0.001232s | 0.001242s | 0.001304s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001190s | 0.001190s | 0.001216s | byte equality observed |
| convert_deque.test | 10 | 0.001213s | 0.001280s | 0.001232s | byte equality observed |
| convert_list.test | 10 | 0.001202s | 0.001232s | 0.001223s | byte equality observed |
| convert_std_pair.test | 10 | 0.001230s | 0.001225s | 0.001205s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001222s | 0.001209s | 0.001268s | byte equality observed |
| convert_vector.test | 10 | 0.001231s | 0.001227s | 0.001201s | byte equality observed |
| copy.test | 10 | 0.001209s | 0.001237s | 0.001200s | byte equality observed |
| count.test | 10 | 0.001190s | 0.001167s | 0.001246s | byte equality observed |
| count_if.test | 10 | 0.001220s | 0.001193s | 0.001231s | byte equality observed |
| deduce_sequence.test | 10 | 0.001222s | 0.001192s | 0.001200s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001238s | 0.001287s | 0.001269s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001254s | 0.001321s | 0.001277s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001204s | 0.001341s | 0.001277s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001199s | 0.001194s | 0.001226s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001233s | 0.001223s | 0.001268s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001213s | 0.001164s | 0.001214s | byte equality observed |
| define_struct.test | 10 | 0.001253s | 0.001297s | 0.001244s | byte equality observed |
| define_struct_empty.test | 10 | 0.001274s | 0.001258s | 0.001292s | byte equality observed |
| define_struct_inline.test | 10 | 0.001266s | 0.001231s | 0.001250s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001226s | 0.001206s | 0.001220s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001205s | 0.001229s | 0.001261s | byte equality observed |
| define_struct_move.test | 10 | 0.001220s | 0.001192s | 0.001206s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001231s | 0.001217s | 0.001266s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001267s | 0.001247s | 0.001289s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001233s | 0.001259s | 0.001310s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001272s | 0.001256s | 0.001267s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001224s | 0.001188s | 0.001221s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001200s | 0.001188s | 0.001253s | byte equality observed |
| deque_comparison.test | 10 | 0.001235s | 0.001211s | 0.001195s | byte equality observed |
| deque_construction.test | 10 | 0.001235s | 0.001206s | 0.001220s | byte equality observed |
| deque_copy.test | 10 | 0.001228s | 0.001285s | 0.001225s | byte equality observed |
| deque_hash.test | 10 | 0.001221s | 0.001225s | 0.001216s | byte equality observed |
| deque_iterator.test | 10 | 0.001212s | 0.001194s | 0.001184s | byte equality observed |
| deque_make.test | 10 | 0.001207s | 0.001233s | 0.001208s | byte equality observed |
| deque_misc.test | 10 | 0.001286s | 0.001174s | 0.001227s | byte equality observed |
| deque_move.test | 10 | 0.001226s | 0.001169s | 0.001214s | byte equality observed |
| deque_mutate.test | 10 | 0.001256s | 0.001216s | 0.001209s | byte equality observed |
| deque_nest.test | 10 | 0.001210s | 0.001231s | 0.001210s | byte equality observed |
| deque_tie.test | 10 | 0.001215s | 0.001185s | 0.001207s | byte equality observed |
| deque_value_at.test | 10 | 0.001192s | 0.001201s | 0.001223s | byte equality observed |
| erase.test | 10 | 0.001240s | 0.001260s | 0.001263s | byte equality observed |
| erase_key.test | 10 | 0.001254s | 0.001260s | 0.001285s | byte equality observed |
| filter.test | 10 | 0.001217s | 0.001191s | 0.001247s | byte equality observed |
| filter_if.test | 10 | 0.001238s | 0.001247s | 0.001225s | byte equality observed |
| filter_view.test | 10 | 0.001263s | 0.001246s | 0.001259s | byte equality observed |
| find.test | 10 | 0.001258s | 0.001254s | 0.001282s | byte equality observed |
| find_if.test | 10 | 0.001246s | 0.001230s | 0.001225s | byte equality observed |
| flatten.test | 10 | 0.001259s | 0.001247s | 0.001237s | byte equality observed |
| flatten_view.test | 10 | 0.001248s | 0.001290s | 0.001250s | byte equality observed |
| fold.test | 10 | 0.001287s | 0.001247s | 0.001329s | byte equality observed |
| for_each.test | 10 | 0.001271s | 0.001252s | 0.001245s | byte equality observed |
| front_extended_deque.test | 10 | 0.001239s | 0.001235s | 0.001292s | byte equality observed |
| fused.test | 10 | 0.001216s | 0.001246s | 0.001253s | byte equality observed |
| fused_function_object.test | 10 | 0.001227s | 0.001195s | 0.001238s | byte equality observed |
| fused_procedure.test | 10 | 0.001198s | 0.001184s | 0.001249s | byte equality observed |
| github-176.test | 10 | 0.001239s | 0.001169s | 0.001190s | byte equality observed |
| hash.test | 10 | 0.001248s | 0.001220s | 0.001242s | byte equality observed |
| identity_view.test | 10 | 0.001264s | 0.001259s | 0.001237s | byte equality observed |
| insert.test | 10 | 0.001244s | 0.001315s | 0.001269s | byte equality observed |
| insert_range.test | 8 | 0.001230s | 0.001268s | 0.001239s | byte equality observed |
| invoke.test | 10 | 0.001233s | 0.001210s | 0.001294s | byte equality observed |
| invoke_function_object.test | 10 | 0.001229s | 0.001199s | 0.001208s | byte equality observed |
| invoke_procedure.test | 10 | 0.001228s | 0.001201s | 0.001226s | byte equality observed |
| io.test | 9 | 0.001364s | 0.001361s | 0.001411s | byte equality observed |
| iter_fold.test | 10 | 0.001213s | 0.001240s | 0.001261s | byte equality observed |
| iterator_range.test | 10 | 0.001273s | 0.001295s | 0.001254s | byte equality observed |
| join.test | 10 | 0.001209s | 0.001187s | 0.001208s | byte equality observed |
| joint_view.test | 10 | 0.001256s | 0.001270s | 0.001264s | byte equality observed |
| list_comparison.test | 10 | 0.001190s | 0.001181s | 0.001251s | byte equality observed |
| list_construction.test | 10 | 0.001176s | 0.001236s | 0.001222s | byte equality observed |
| list_copy.test | 10 | 0.001257s | 0.001256s | 0.001220s | byte equality observed |
| list_hash.test | 10 | 0.001267s | 0.001228s | 0.001273s | byte equality observed |
| list_iterator.test | 10 | 0.001168s | 0.001218s | 0.001265s | byte equality observed |
| list_make.test | 10 | 0.001220s | 0.001250s | 0.001279s | byte equality observed |
| list_misc.test | 10 | 0.001218s | 0.001199s | 0.001215s | byte equality observed |
| list_mutate.test | 10 | 0.001233s | 0.001214s | 0.001218s | byte equality observed |
| list_nest.test | 10 | 0.001198s | 0.001218s | 0.001222s | byte equality observed |
| list_tie.test | 10 | 0.001211s | 0.001215s | 0.001214s | byte equality observed |
| list_value_at.test | 10 | 0.001206s | 0.001219s | 0.001253s | byte equality observed |
| make_fused.test | 10 | 0.001184s | 0.001274s | 0.001249s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001224s | 0.001218s | 0.001239s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001164s | 0.001212s | 0.001258s | byte equality observed |
| make_list.test | 10 | 0.001235s | 0.001186s | 0.001184s | byte equality observed |
| make_unfused.test | 10 | 0.001224s | 0.001185s | 0.001181s | byte equality observed |
| make_vector.test | 10 | 0.001228s | 0.001245s | 0.001247s | byte equality observed |
| map.test | 10 | 0.001236s | 0.001248s | 0.001235s | byte equality observed |
| map_comparison.test | 10 | 0.001227s | 0.001218s | 0.001261s | byte equality observed |
| map_construction.test | 10 | 0.001197s | 0.001216s | 0.001186s | byte equality observed |
| map_copy.test | 10 | 0.001249s | 0.001211s | 0.001220s | byte equality observed |
| map_misc.test | 10 | 0.001245s | 0.001198s | 0.001209s | byte equality observed |
| map_move.test | 10 | 0.001213s | 0.001264s | 0.001226s | byte equality observed |
| map_mutate.test | 10 | 0.001224s | 0.001209s | 0.001182s | byte equality observed |
| map_tie.test | 10 | 0.001222s | 0.001238s | 0.001219s | byte equality observed |
| move.test | 10 | 0.001216s | 0.001216s | 0.001208s | byte equality observed |
| nil.test | 10 | 0.001249s | 0.001180s | 0.001265s | byte equality observed |
| none.test | 10 | 0.001235s | 0.001184s | 0.001209s | byte equality observed |
| nview.test | 10 | 0.001225s | 0.001226s | 0.001192s | byte equality observed |
| pop_back.test | 10 | 0.001264s | 0.001271s | 0.001242s | byte equality observed |
| pop_front.test | 10 | 0.001322s | 0.001276s | 0.001229s | byte equality observed |
| push_back.test | 10 | 0.001288s | 0.001267s | 0.001215s | byte equality observed |
| push_front.test | 10 | 0.001280s | 0.001263s | 0.001224s | byte equality observed |
| quick.test | 10 | 0.000571s | 0.001201s | 0.001131s | byte equality observed |
| ref_vector.test | 10 | 0.001205s | 0.001227s | 0.001192s | byte equality observed |
| remove.test | 10 | 0.001212s | 0.001253s | 0.001270s | byte equality observed |
| remove_if.test | 10 | 0.001210s | 0.001282s | 0.001239s | byte equality observed |
| repetitive_view.test | 10 | 0.001192s | 0.001217s | 0.001192s | byte equality observed |
| replace.test | 10 | 0.001240s | 0.001193s | 0.001224s | byte equality observed |
| replace_if.test | 10 | 0.001287s | 0.001243s | 0.001224s | byte equality observed |
| reverse.test | 10 | 0.001287s | 0.001211s | 0.001268s | byte equality observed |
| reverse_fold.test | 10 | 0.001233s | 0.001180s | 0.001312s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001293s | 0.001249s | 0.001287s | byte equality observed |
| reverse_view.test | 10 | 0.001281s | 0.001282s | 0.001263s | byte equality observed |
| segmented_find.test | 10 | 0.001212s | 0.001239s | 0.001246s | byte equality observed |
| segmented_find_if.test | 10 | 0.001213s | 0.001201s | 0.001217s | byte equality observed |
| segmented_fold.test | 10 | 0.001241s | 0.001271s | 0.001241s | byte equality observed |
| segmented_for_each.test | 10 | 0.001230s | 0.001235s | 0.001270s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001232s | 0.001274s | 0.001291s | byte equality observed |
| set.test | 9 | 0.001199s | 0.001251s | 0.001255s | byte equality observed |
| single_view.test | 10 | 0.001261s | 0.001278s | 0.001253s | byte equality observed |
| std_array.test | 10 | 0.001223s | 0.001207s | 0.001201s | byte equality observed |
| std_pair.test | 10 | 0.001231s | 0.001228s | 0.001239s | byte equality observed |
| std_tuple.test | 9 | 0.001298s | 0.001210s | 0.001213s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001202s | 0.001197s | 0.001222s | byte equality observed |
| swap.test | 10 | 0.001233s | 0.001182s | 0.001201s | byte equality observed |
| transform.test | 10 | 0.001275s | 0.001194s | 0.001307s | byte equality observed |
| transform_view.test | 9 | 0.001237s | 0.001257s | 0.001290s | byte equality observed |
| tuple_comparison.test | 10 | 0.001222s | 0.001193s | 0.001207s | byte equality observed |
| tuple_construction.test | 9 | 0.001204s | 0.001248s | 0.001227s | byte equality observed |
| tuple_conversion.test | 10 | 0.001241s | 0.001203s | 0.001165s | byte equality observed |
| tuple_copy.test | 10 | 0.001212s | 0.001213s | 0.001183s | byte equality observed |
| tuple_element.test | 10 | 0.001201s | 0.001189s | 0.001232s | byte equality observed |
| tuple_hash.test | 10 | 0.001245s | 0.001234s | 0.001225s | byte equality observed |
| tuple_make.test | 10 | 0.001228s | 0.001264s | 0.001223s | byte equality observed |
| tuple_misc.test | 10 | 0.001243s | 0.001194s | 0.001246s | byte equality observed |
| tuple_mutate.test | 10 | 0.001210s | 0.001191s | 0.001200s | byte equality observed |
| tuple_nest.test | 10 | 0.001240s | 0.001222s | 0.001183s | byte equality observed |
| tuple_tie.test | 10 | 0.001246s | 0.001233s | 0.001215s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001182s | 0.001286s | 0.001234s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001220s | 0.001202s | 0.001195s | byte equality observed |
| unfused.test | 10 | 0.001240s | 0.001259s | 0.001240s | byte equality observed |
| unfused_typed.test | 10 | 0.001213s | 0.001235s | 0.001226s | byte equality observed |
| vector_comparison.test | 10 | 0.001196s | 0.001286s | 0.001158s | byte equality observed |
| vector_construction.test | 10 | 0.001186s | 0.001170s | 0.001205s | byte equality observed |
| vector_conversion.test | 10 | 0.001235s | 0.001197s | 0.001229s | byte equality observed |
| vector_copy.test | 10 | 0.001192s | 0.001160s | 0.001268s | byte equality observed |
| vector_hash.test | 10 | 0.001191s | 0.001150s | 0.001206s | byte equality observed |
| vector_iterator.test | 10 | 0.001199s | 0.001188s | 0.001214s | byte equality observed |
| vector_make.test | 10 | 0.001240s | 0.001212s | 0.001236s | byte equality observed |
| vector_misc.test | 10 | 0.001207s | 0.001297s | 0.001195s | byte equality observed |
| vector_move.test | 10 | 0.001223s | 0.001212s | 0.001229s | byte equality observed |
| vector_mutate.test | 10 | 0.001189s | 0.001194s | 0.001230s | byte equality observed |
| vector_n.test | 10 | 0.001217s | 0.001275s | 0.001266s | byte equality observed |
| vector_nest.test | 9 | 0.001184s | 0.001211s | 0.001224s | byte equality observed |
| vector_tie.test | 10 | 0.001214s | 0.001179s | 0.001240s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001172s | 0.001262s | 0.001203s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001194s | 0.001229s | 0.001201s | byte equality observed |
| vector_value_at.test | 10 | 0.001164s | 0.001235s | 0.001187s | byte equality observed |
| zip.test | 10 | 0.001196s | 0.001180s | 0.001220s | byte equality observed |
| zip2.test | 10 | 0.001248s | 0.001213s | 0.001205s | byte equality observed |
| zip_ignore.test | 10 | 0.001232s | 0.001191s | 0.001235s | byte equality observed |
| zip_view.test | 10 | 0.001198s | 0.001256s | 0.001208s | byte equality observed |
| zip_view2.test | 10 | 0.001242s | 0.001214s | 0.001224s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001157s | 0.001178s | 0.001183s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
