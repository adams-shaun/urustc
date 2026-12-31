# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.463202 | 0.943713 | 1.591187 | 0.001774 | 0.001656 | 0.001770 |
| any.test | RUN | 0.449492 | 0.890883 | 1.492787 | 0.002094 | 0.001678 | 0.002065 |
| clear.test | RUN | 0.331746 | 0.844852 | 1.197533 | 0.001811 | 0.001862 | 0.002051 |
| copy.test | RUN | 0.281584 | 0.647715 | 0.955176 | 0.002090 | 0.001956 | 0.001993 |
| count.test | RUN | 0.319726 | 0.713051 | 1.078247 | 0.001810 | 0.001674 | 0.001737 |
| count_if.test | RUN | 0.302718 | 0.683870 | 0.985899 | 0.001952 | 0.001852 | 0.002029 |
| erase.test | RUN | 0.426855 | 1.156978 | 1.547840 | 0.001694 | 0.001847 | 0.001890 |
| erase_key.test | RUN | 0.413461 | 1.160044 | 1.489969 | 0.001914 | 0.001786 | 0.001659 |
| filter.test | RUN | 0.368882 | 0.983729 | 1.346065 | 0.001975 | 0.001944 | 0.001844 |
| filter_if.test | RUN | 0.414298 | 1.171550 | 1.581444 | 0.002102 | 0.001837 | 0.002082 |
| find.test | RUN | 0.354210 | 0.803158 | 1.239529 | 0.002060 | 0.001557 | 0.002015 |
| find_if.test | RUN | 0.336326 | 0.751954 | 1.134638 | 0.001616 | 0.002094 | 0.002020 |
| fold.test | RUN | 0.380822 | 0.896470 | 1.376229 | 0.002108 | 0.002142 | 0.001958 |
| for_each.test | RUN | 0.336643 | 0.823679 | 1.193449 | 0.001912 | 0.002104 | 0.002020 |
| insert.test | RUN | 0.482669 | 1.455943 | 1.884285 | 0.001776 | 0.002070 | 0.001976 |
| insert_range.test | RUN | 0.469556 | 1.453144 | 1.904261 | 0.001950 | 0.001742 | 0.001714 |
| iter_fold.test | RUN | 0.561495 | 1.410661 | 2.256362 | 0.001809 | 0.002094 | 0.002124 |
| move.test | RUN | 0.295254 | 0.676036 | 1.026131 | 0.001970 | 0.001806 | 0.001845 |
| none.test | RUN | 0.464769 | 0.978199 | 1.609458 | 0.001874 | 0.001729 | 0.001840 |
| pop_back.test | RUN | 0.454438 | 1.265285 | 1.712824 | 0.001746 | 0.001948 | 0.002111 |
| pop_front.test | RUN | 0.390536 | 1.023119 | 1.418434 | 0.001986 | 0.001810 | 0.001646 |
| push_back.test | RUN | 0.470074 | 1.497744 | 1.862813 | 0.001948 | 0.002238 | 0.002070 |
| push_front.test | RUN | 0.416806 | 1.257178 | 1.571385 | 0.002189 | 0.002008 | 0.002126 |
| remove.test | RUN | 0.481138 | 1.375790 | 1.835563 | 0.001820 | 0.001851 | 0.001642 |
| remove_if.test | RUN | 0.422580 | 1.143807 | 1.582304 | 0.001910 | 0.001695 | 0.001806 |
| replace.test | RUN | 0.393819 | 1.095121 | 1.453305 | 0.001937 | 0.002154 | 0.002088 |
| replace_if.test | RUN | 0.392769 | 1.099904 | 1.453390 | 0.002024 | 0.001934 | 0.002066 |
| reverse_fold.test | RUN | 0.639060 | 1.610405 | 2.525975 | 0.001766 | 0.001935 | 0.001800 |
| reverse_iter_fold.test | RUN | 0.654320 | 1.647684 | 2.577262 | 0.001975 | 0.002076 | 0.001979 |
| reverse.test | RUN | 0.403289 | 1.165039 | 1.479853 | 0.001985 | 0.001920 | 0.001801 |
| segmented_for_each.test | RUN | 0.699629 | 2.154793 | 2.974397 | 0.001898 | 0.001864 | 0.001843 |
| segmented_find.test | RUN | 0.437360 | 1.165035 | 1.740868 | 0.001745 | 0.001877 | 0.001513 |
| segmented_find_if.test | RUN | 0.452198 | 1.181513 | 1.726124 | 0.001934 | 0.001787 | 0.001859 |
| segmented_fold.test | RUN | 0.558683 | 1.508539 | 2.152500 | 0.002009 | 0.001920 | 0.001933 |
| transform.test | RUN | 0.416570 | 1.190706 | 1.601845 | 0.002374 | 0.001868 | 0.001996 |
| join.test | RUN | 0.318127 | 0.750102 | 1.105340 | 0.002092 | 0.001978 | 0.001856 |
| zip.test | RUN | 0.572254 | 1.406379 | 2.100705 | 0.001975 | 0.001984 | 0.001820 |
| zip2.test | RUN | 0.548904 | 1.406938 | 2.028369 | 0.002066 | 0.001926 | 0.002107 |
| zip_ignore.test | RUN | 0.416678 | 0.904843 | 1.352148 | 0.002102 | 0.001938 | 0.001977 |
| flatten.test | RUN | 0.384713 | 1.037356 | 1.405842 | 0.001942 | 0.002058 | 0.002015 |
| ticket-5490.test | COMPILE | 0.202456 | 0.446759 | 0.617835 | — | — | — |
| as_deque.test | RUN | 0.392720 | 0.968659 | 1.507531 | 0.002108 | 0.002052 | 0.001886 |
| as_list.test | RUN | 0.435581 | 1.177321 | 1.582634 | 0.001583 | 0.001986 | 0.001776 |
| as_map.test | RUN | 0.421968 | 1.141722 | 1.580696 | 0.001940 | 0.001724 | 0.001938 |
| as_map_assoc.test | RUN | 0.414695 | 1.094162 | 1.523166 | 0.001519 | 0.001896 | 0.001996 |
| as_set.test | RUN | 0.474939 | 1.374799 | 1.848463 | 0.001740 | 0.001910 | 0.001620 |
| as_vector.test | RUN | 0.422726 | 1.252095 | 1.641870 | 0.001909 | 0.001759 | 0.001886 |
| boost_tuple.test | RUN | 0.427325 | 1.156146 | 1.611429 | 0.001833 | 0.001784 | 0.002074 |
| boost_tuple_iterator.test | RUN | 0.305458 | 0.712603 | 1.025646 | 0.001713 | 0.001797 | 0.001800 |
| cons.test | RUN | 0.535863 | 1.348077 | 1.956243 | 0.001760 | 0.001958 | 0.002026 |
| convert_boost_tuple.test | RUN | 0.339866 | 1.056316 | 1.234155 | 0.001763 | 0.001880 | 0.001756 |
| convert_deque.test | RUN | 0.346328 | 1.014006 | 1.254891 | 0.001787 | 0.001755 | 0.001628 |
| convert_list.test | RUN | 0.341891 | 1.039923 | 1.281889 | 0.001648 | 0.001519 | 0.002057 |
| convert_std_pair.test | RUN | 0.356067 | 1.043021 | 1.285456 | 0.001750 | 0.001698 | 0.001395 |
| convert_std_tuple.test | RUN | 0.345465 | 1.020883 | 1.245776 | 0.001798 | 0.001804 | 0.001735 |
| convert_vector.test | RUN | 0.340171 | 1.022220 | 1.208190 | 0.001596 | 0.001647 | 0.001758 |
| filter_view.test | RUN | 0.414112 | 1.069896 | 1.507697 | 0.001872 | 0.001747 | 0.001928 |
| hash.test | RUN | 0.413350 | 0.977887 | 1.469908 | 0.001837 | 0.001844 | 0.001773 |
| io.test | RUN | 0.443172 | 1.392472 | 1.709344 | 0.001932 | 0.002368 | 0.002226 |
| iterator_range.test | RUN | 0.383953 | 1.021651 | 1.426732 | 0.001990 | 0.001898 | 0.001784 |
| joint_view.test | RUN | 0.508979 | 1.734960 | 2.123608 | 0.002104 | 0.002042 | 0.001906 |
| list_comparison.test | RUN | 0.297787 | 0.695411 | 1.021058 | 0.002010 | 0.001740 | 0.001662 |
| list_construction.test | RUN | 0.295221 | 0.706304 | 1.023352 | 0.001964 | 0.001874 | 0.001568 |
| list_copy.test | RUN | 0.443694 | 1.281431 | 1.740507 | 0.001843 | 0.001964 | 0.002019 |
| list_iterator.test | RUN | 0.288727 | 0.698433 | 0.981355 | 0.001741 | 0.001868 | 0.001960 |
| list_hash.test | RUN | 0.401618 | 1.370889 | 1.448846 | 0.001780 | 0.002301 | 0.002010 |
| list_make.test | RUN | 0.313070 | 0.775266 | 1.082114 | 0.002104 | 0.001816 | 0.002038 |
| list_misc.test | RUN | 0.400352 | 0.905299 | 1.329127 | 0.001959 | 0.002014 | 0.001882 |
| list_mutate.test | RUN | 0.276798 | 0.612917 | 0.891081 | 0.001921 | 0.002029 | 0.002030 |
| list_nest.test | RUN | 0.548752 | 1.714922 | 2.358193 | 0.001721 | 0.001542 | 0.001695 |
| list_tie.test | RUN | 0.282968 | 0.696430 | 0.970110 | 0.002046 | 0.002076 | 0.002024 |
| list_value_at.test | RUN | 0.286281 | 0.673182 | 1.018817 | 0.001781 | 0.001870 | 0.001921 |
| deque_comparison.test | RUN | 0.302487 | 0.769645 | 1.016562 | 0.001727 | 0.001958 | 0.001872 |
| deque_construction.test | RUN | 0.303408 | 0.693000 | 1.034730 | 0.002039 | 0.002108 | 0.001761 |
| deque_copy.test | RUN | 0.430745 | 1.177872 | 1.613126 | 0.001858 | 0.001850 | 0.001866 |
| deque_iterator.test | RUN | 0.297768 | 0.742153 | 0.995927 | 0.001898 | 0.001806 | 0.001902 |
| deque_hash.test | RUN | 0.414106 | 1.274361 | 1.487249 | 0.001870 | 0.002050 | 0.001957 |
| deque_is_constructible.test | COMPILE | 0.157847 | 0.346472 | 0.483388 | — | — | — |
| deque_make.test | RUN | 0.306134 | 0.741360 | 1.067897 | 0.001766 | 0.001994 | 0.001884 |
| deque_misc.test | RUN | 0.380968 | 0.893327 | 1.240007 | 0.001663 | 0.001866 | 0.002004 |
| deque_move.test | RUN | 0.303486 | 0.790315 | 1.072255 | 0.001738 | 0.002009 | 0.001604 |
| deque_mutate.test | RUN | 0.278979 | 0.631644 | 0.918264 | 0.001820 | 0.002140 | 0.001988 |
| deque_nest.test | RUN | 0.809230 | 2.684132 | 3.692763 | 0.001965 | 0.001932 | 0.001784 |
| deque_tie.test | RUN | 0.277988 | 0.652778 | 1.017408 | 0.001549 | 0.001977 | 0.002046 |
| deque_value_at.test | RUN | 0.273955 | 0.646071 | 0.925345 | 0.001952 | 0.001979 | 0.002039 |
| front_extended_deque.test | RUN | 0.413666 | 0.991197 | 1.404798 | 0.001984 | 0.002176 | 0.001860 |
| back_extended_deque.test | RUN | 0.395804 | 0.948809 | 1.352078 | 0.001705 | 0.001961 | 0.001979 |
| make_list.test | RUN | 0.315589 | 0.774011 | 1.130382 | 0.001870 | 0.002054 | 0.001554 |
| make_vector.test | RUN | 0.309621 | 0.776452 | 1.055241 | 0.001876 | 0.002063 | 0.002056 |
| map.test | RUN | 0.418251 | 1.139926 | 1.475516 | 0.001938 | 0.001908 | 0.002041 |
| map_comparison.test | RUN | 0.303917 | 0.737784 | 1.053306 | 0.001510 | 0.002012 | 0.002026 |
| map_construction.test | RUN | 0.320979 | 0.744518 | 1.043968 | 0.001798 | 0.001852 | 0.002050 |
| map_copy.test | RUN | 0.362450 | 0.912760 | 1.286964 | 0.001920 | 0.002084 | 0.001874 |
| map_misc.test | RUN | 0.384298 | 0.917383 | 1.316040 | 0.001964 | 0.001883 | 0.001764 |
| map_move.test | RUN | 0.294578 | 0.764236 | 1.075145 | 0.002145 | 0.001931 | 0.001911 |
| map_mutate.test | RUN | 0.276298 | 0.640561 | 0.920092 | 0.001665 | 0.001650 | 0.001782 |
| map_tie.test | RUN | 0.285914 | 0.642238 | 0.924864 | 0.001864 | 0.001858 | 0.002138 |
| nil.test | RUN | 0.195904 | 0.430243 | 0.679127 | 0.002060 | 0.002048 | 0.002021 |
| nview.test | RUN | 0.375780 | 0.913465 | 1.367279 | 0.002026 | 0.002092 | 0.002090 |
| reverse_view.test | RUN | 0.505220 | 1.482977 | 2.015106 | 0.002097 | 0.002134 | 0.002129 |
| segmented_iterator_range.test | RUN | 0.591432 | 1.755264 | 2.467917 | 0.002014 | 0.002182 | 0.002220 |
| set.test | RUN | 0.359533 | 1.004630 | 1.430549 | 0.001781 | 0.001933 | 0.002060 |
| single_view.test | RUN | 0.347035 | 0.906768 | 1.234782 | 0.001932 | 0.001944 | 0.001852 |
| std_pair.test | RUN | 0.424769 | 1.148854 | 1.564868 | 0.001855 | 0.001914 | 0.001778 |
| boost_array.test | RUN | 0.352722 | 0.825198 | 1.208842 | 0.001729 | 0.002106 | 0.001850 |
| array.test | RUN | 0.366137 | 0.850760 | 1.202334 | 0.001806 | 0.001841 | 0.001956 |
| std_array.test | RUN | 0.360265 | 0.861434 | 1.149315 | 0.001903 | 0.001696 | 0.001799 |
| tuple_comparison.test | RUN | 0.321128 | 0.773048 | 1.091650 | 0.001798 | 0.002048 | 0.001923 |
| tuple_construction.test | RUN | 0.325343 | 0.799148 | 1.109797 | 0.001842 | 0.002084 | 0.001942 |
| tuple_conversion.test | RUN | 0.699974 | 2.329333 | 3.493740 | 0.001750 | 0.001778 | 0.002013 |
| tuple_copy.test | RUN | 0.493460 | 1.380141 | 1.887079 | 0.001739 | 0.002116 | 0.001446 |
| tuple_element.test | RUN | 0.302099 | 0.712559 | 1.066460 | 0.001789 | 0.001907 | 0.001614 |
| tuple_make.test | RUN | 0.333824 | 0.823662 | 1.183950 | 0.001896 | 0.001880 | 0.001918 |
| tuple_misc.test | RUN | 0.410825 | 0.980239 | 1.398827 | 0.001995 | 0.001685 | 0.001829 |
| tuple_mutate.test | RUN | 0.290269 | 0.694442 | 0.994906 | 0.001848 | 0.002070 | 0.001871 |
| tuple_nest.test | RUN | 1.113879 | 4.608729 | 6.544065 | 0.001606 | 0.002072 | 0.001994 |
| tuple_hash.test | RUN | 0.442148 | 1.316979 | 1.511014 | 0.002083 | 0.002056 | 0.001976 |
| tuple_tie.test | RUN | 0.309204 | 0.764931 | 1.123819 | 0.001732 | 0.002052 | 0.001829 |
| tuple_traits__maybe_variadic.test | RUN | 0.332116 | 0.883321 | 1.173685 | 0.001774 | 0.001876 | 0.001562 |
| tuple_traits__no_variadic.test | RUN | 0.373333 | 0.918043 | 1.258460 | 0.001614 | 0.002010 | 0.001978 |
| transform_view.test | RUN | 0.489626 | 1.487574 | 1.918527 | 0.001887 | 0.001945 | 0.001419 |
| identity_view.test | RUN | 0.468749 | 1.345645 | 1.825505 | 0.001674 | 0.001903 | 0.001863 |
| vector_comparison.test | RUN | 0.307807 | 0.786366 | 1.085437 | 0.001830 | 0.001843 | 0.001911 |
| vector_construction.test | RUN | 0.306610 | 0.689792 | 1.011082 | 0.001904 | 0.001869 | 0.001968 |
| vector_conversion.test | RUN | 0.809804 | 3.039213 | 4.598867 | 0.001928 | 0.001899 | 0.002013 |
| vector_copy.test | RUN | 0.469388 | 1.337199 | 1.761286 | 0.001912 | 0.001993 | 0.001790 |
| vector_iterator.test | RUN | 0.290966 | 0.770814 | 1.029952 | 0.001728 | 0.001628 | 0.001686 |
| vector_make.test | RUN | 0.308141 | 0.783166 | 1.103858 | 0.001876 | 0.001874 | 0.001944 |
| vector_misc.test | RUN | 0.387509 | 1.020980 | 1.341104 | 0.001704 | 0.001850 | 0.002044 |
| vector_move.test | RUN | 0.317171 | 0.762067 | 1.020155 | 0.001806 | 0.001906 | 0.001995 |
| vector_mutate.test | RUN | 0.274206 | 0.641244 | 0.912029 | 0.001899 | 0.001784 | 0.002047 |
| vector_n.test | RUN | 0.350660 | 0.818059 | 1.163173 | 0.002199 | 0.001834 | 0.001954 |
| vector_nest.test | RUN | 1.173492 | 4.797761 | 6.497538 | 0.001980 | 0.001814 | 0.001930 |
| vector_hash.test | RUN | 0.413946 | 1.274468 | 1.505005 | 0.001952 | 0.002090 | 0.001813 |
| vector_tie.test | RUN | 0.294401 | 0.713819 | 1.000821 | 0.002016 | 0.001758 | 0.001680 |
| vector_traits__maybe_variadic.test | RUN | 0.314761 | 0.870103 | 1.052940 | 0.001932 | 0.001959 | 0.001956 |
| vector_traits__no_variadic.test | RUN | 0.360861 | 0.844630 | 1.116378 | 0.001894 | 0.001874 | 0.001931 |
| vector_value_at.test | RUN | 0.282070 | 0.668199 | 0.969583 | 0.001788 | 0.002047 | 0.001845 |
| zip_view.test | RUN | 0.592607 | 1.502559 | 2.376091 | 0.001898 | 0.001958 | 0.001696 |
| zip_view2.test | RUN | 0.482662 | 1.206402 | 1.755104 | 0.001764 | 0.001776 | 0.001557 |
| zip_view_ignore.test | RUN | 0.434426 | 1.174686 | 1.626337 | 0.001918 | 0.002062 | 0.001767 |
| repetitive_view.test | RUN | 0.748139 | 2.012994 | 3.038111 | 0.001867 | 0.001694 | 0.001938 |
| deduce_sequence.test | RUN | 0.387592 | 0.858601 | 1.290615 | 0.001742 | 0.001872 | 0.001780 |
| adapt_adt_named.test | RUN | 0.426033 | 1.174309 | 1.552763 | 0.001900 | 0.001935 | 0.001992 |
| adapt_adt_named_empty.test | RUN | 0.374992 | 0.996588 | 1.297460 | 0.001458 | 0.001987 | 0.002038 |
| adapt_adt.test | RUN | 0.473513 | 1.546958 | 1.814036 | 0.001765 | 0.001886 | 0.002008 |
| adapt_adt_empty.test | RUN | 0.368058 | 1.000073 | 1.297251 | 0.001896 | 0.001854 | 0.001905 |
| adapt_assoc_adt_named.test | RUN | 0.467512 | 1.224126 | 1.692042 | 0.001701 | 0.001722 | 0.001835 |
| adapt_assoc_adt_named_empty.test | RUN | 0.384749 | 0.970309 | 1.280622 | 0.001998 | 0.001887 | 0.001562 |
| adapt_assoc_adt.test | RUN | 0.479548 | 1.267934 | 1.740028 | 0.001842 | 0.001828 | 0.002033 |
| adapt_assoc_adt_empty.test | RUN | 0.366400 | 0.970688 | 1.262313 | 0.001950 | 0.001939 | 0.001838 |
| adapt_assoc_struct_named.test | RUN | 0.464429 | 1.226946 | 1.661979 | 0.001835 | 0.001882 | 0.002027 |
| adapt_assoc_struct_named_empty.test | RUN | 0.366943 | 0.957085 | 1.261014 | 0.001924 | 0.001815 | 0.001850 |
| adapt_assoc_struct.test | RUN | 0.429962 | 1.142223 | 1.531009 | 0.002038 | 0.001750 | 0.001756 |
| adapt_assoc_struct_empty.test | RUN | 0.359325 | 0.963046 | 1.244189 | 0.001688 | 0.001813 | 0.001648 |
| adapt_assoc_tpl_adt.test | RUN | 0.492630 | 1.314380 | 1.769402 | 0.001822 | 0.001890 | 0.001813 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.379339 | 0.969562 | 1.302369 | 0.001873 | 0.001724 | 0.002190 |
| adapt_assoc_tpl_struct.test | RUN | 0.414427 | 1.110035 | 1.488754 | 0.001937 | 0.001855 | 0.001848 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.374246 | 0.965424 | 1.307762 | 0.002148 | 0.001825 | 0.001758 |
| adapt_struct_named.test | RUN | 0.425779 | 1.131449 | 1.502796 | 0.001792 | 0.001806 | 0.002048 |
| adapt_struct_named_empty.test | RUN | 0.370400 | 0.931557 | 1.267735 | 0.001746 | 0.001848 | 0.001671 |
| adapt_struct.test | RUN | 0.460642 | 1.357203 | 1.687359 | 0.001941 | 0.002128 | 0.002042 |
| adapt_struct_empty.test | RUN | 0.362914 | 0.991087 | 1.270464 | 0.002215 | 0.002064 | 0.001783 |
| adapt_tpl_adt.test | RUN | 0.493049 | 1.522962 | 1.744849 | 0.001907 | 0.001841 | 0.001610 |
| adapt_tpl_adt_empty.test | RUN | 0.375128 | 0.940658 | 1.274631 | 0.001778 | 0.002061 | 0.001856 |
| adapt_tpl_struct.test | RUN | 0.384918 | 1.082587 | 1.429005 | 0.001828 | 0.001722 | 0.002002 |
| adapt_tpl_struct_empty.test | RUN | 0.367666 | 0.942452 | 1.269441 | 0.001876 | 0.001946 | 0.001665 |
| adt_attribute_proxy.test | RUN | 0.422709 | 0.952470 | 1.387372 | 0.001976 | 0.002130 | 0.001771 |
| define_struct.test | RUN | 0.509816 | 1.277365 | 1.763200 | 0.001956 | 0.002112 | 0.002052 |
| define_struct_empty.test | RUN | 0.433216 | 1.096821 | 1.449968 | 0.002058 | 0.001778 | 0.002058 |
| define_struct_move.test | RUN | 0.294562 | 0.620340 | 0.919478 | 0.001898 | 0.001892 | 0.001774 |
| define_struct_inline.test | RUN | 0.529655 | 1.549167 | 2.042506 | 0.002088 | 0.001944 | 0.002038 |
| define_struct_inline_empty.test | RUN | 0.433750 | 1.071424 | 1.456812 | 0.002036 | 0.001725 | 0.001705 |
| define_struct_inline_move.test | RUN | 0.287281 | 0.645560 | 0.926182 | 0.001670 | 0.001868 | 0.001862 |
| define_assoc_struct.test | RUN | 0.493118 | 1.249470 | 1.697470 | 0.001980 | 0.002108 | 0.002103 |
| define_assoc_struct_empty.test | RUN | 0.427154 | 1.065984 | 1.497145 | 0.001722 | 0.001896 | 0.001954 |
| define_assoc_struct_move.test | RUN | 0.277515 | 0.621604 | 0.941130 | 0.001858 | 0.001890 | 0.002037 |
| define_tpl_struct.test | RUN | 0.486311 | 1.290486 | 1.687576 | 0.001926 | 0.001824 | 0.001652 |
| define_tpl_struct_empty.test | RUN | 0.461202 | 1.082651 | 1.489779 | 0.002174 | 0.001889 | 0.002055 |
| define_tpl_struct_move.test | RUN | 0.277206 | 0.614672 | 0.903781 | 0.001886 | 0.001757 | 0.001772 |
| define_tpl_struct_inline.test | RUN | 0.520890 | 1.471760 | 1.855887 | 0.002153 | 0.001830 | 0.002032 |
| define_tpl_struct_inline_empty.test | RUN | 0.438319 | 1.066313 | 1.482406 | 0.001896 | 0.001730 | 0.002053 |
| define_tpl_struct_inline_move.test | RUN | 0.288354 | 0.662791 | 0.929122 | 0.001984 | 0.001961 | 0.001866 |
| define_assoc_tpl_struct.test | RUN | 0.489866 | 1.287811 | 1.735055 | 0.002058 | 0.002134 | 0.002048 |
| define_assoc_tpl_struct_empty.test | RUN | 0.443016 | 1.080714 | 1.497054 | 0.001934 | 0.001736 | 0.001825 |
| define_assoc_tpl_struct_move.test | RUN | 0.284294 | 0.638297 | 0.887311 | 0.001894 | 0.001964 | 0.002082 |
| std_tuple.test | RUN | 0.292021 | 0.715107 | 0.964547 | 0.001681 | 0.001868 | 0.001950 |
| std_tuple_iterator.test | RUN | 0.294788 | 0.719246 | 1.003198 | 0.001960 | 0.001840 | 0.001848 |
| ref_vector.test | RUN | 0.330791 | 0.756705 | 1.071462 | 0.001880 | 0.002057 | 0.001988 |
| flatten_view.test | RUN | 0.351050 | 0.911422 | 1.257243 | 0.001996 | 0.002109 | 0.002006 |
| github-159.test | COMPILE | 0.157809 | 0.335757 | 0.462212 | — | — | — |
| github-176.test | RUN | 0.326696 | 0.825563 | 1.103884 | 0.002004 | 0.001828 | 0.001806 |
| size.test | COMPILE | 0.274952 | 0.580618 | 0.888542 | — | — | — |
| fused.test | RUN | 0.396627 | 0.875653 | 1.284829 | 0.001635 | 0.001944 | 0.001904 |
| fused_function_object.test | RUN | 0.293849 | 0.654582 | 0.970792 | 0.001804 | 0.001838 | 0.002268 |
| fused_procedure.test | RUN | 0.375297 | 0.863587 | 1.203621 | 0.001860 | 0.001916 | 0.001910 |
| unfused.test | RUN | 0.301488 | 0.713228 | 1.006501 | 0.002022 | 0.002062 | 0.001994 |
| unfused_typed.test | RUN | 0.293604 | 0.728386 | 1.009039 | 0.001825 | 0.001908 | 0.002112 |
| make_fused.test | RUN | 0.385357 | 0.877334 | 1.265756 | 0.001931 | 0.002116 | 0.001993 |
| make_fused_function_object.test | RUN | 0.296974 | 0.688520 | 0.978174 | 0.001738 | 0.001791 | 0.001742 |
| make_fused_procedure.test | RUN | 0.368806 | 0.844098 | 1.241645 | 0.001886 | 0.001864 | 0.002052 |
| make_unfused.test | RUN | 0.294376 | 0.666680 | 0.975538 | 0.002058 | 0.002053 | 0.001779 |
| invoke.test | RUN | 0.769576 | 2.367366 | 3.299270 | 0.001876 | 0.001774 | 0.001950 |
| invoke_function_object.test | RUN | 0.364193 | 0.876458 | 1.256816 | 0.002122 | 0.001984 | 0.001977 |
| invoke_procedure.test | RUN | 0.636307 | 1.794732 | 2.470811 | 0.001812 | 0.001901 | 0.001864 |
| swap.test | RUN | 0.447828 | 1.139502 | 1.639331 | 0.001588 | 0.001946 | 0.001950 |
| is_sequence.test | COMPILE | 0.078407 | 0.164156 | 0.203874 | — | — | — |
| is_view.test | COMPILE | 0.077781 | 0.163434 | 0.204182 | — | — | — |
| pair_deque.test | COMPILE | 0.159829 | 0.373516 | 0.503766 | — | — | — |
| pair_list.test | COMPILE | 0.163145 | 0.345563 | 0.497410 | — | — | — |
| pair_map.test | COMPILE | 0.165243 | 0.361412 | 0.465710 | — | — | — |
| pair_set.test | COMPILE | 0.173243 | 0.368566 | 0.490077 | — | — | — |
| pair_vector.test | COMPILE | 0.166700 | 0.358735 | 0.440684 | — | — | — |
| pair_nest.test | COMPILE | 0.069573 | 0.148311 | 0.207009 | — | — | — |
| index_sequence.test | COMPILE | 0.057890 | 0.098738 | 0.140356 | — | — | — |
| and.test | COMPILE | 0.045234 | 0.078432 | 0.096636 | — | — | — |
| tag_of.test | COMPILE | 0.075742 | 0.154258 | 0.189252 | — | — | — |
| unused.test | COMPILE | 0.042484 | 0.101144 | 0.113205 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.054531 | 0.147058 | 0.163624 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.068133 | 0.095377 | 0.168555 | — | — | — |
| quick.test | RUN | 0.187628 | 0.475243 | 0.579403 | 0.000630 | 0.001517 | 0.001412 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.003×, 1.004× | 1.006× |
| clang | 1.000× | 1.001×, 0.998× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001255s | 0.001203s | 0.001245s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001243s | 0.001195s | 0.001271s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001219s | 0.001248s | 0.001249s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001232s | 0.001250s | 0.001251s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001254s | 0.001255s | 0.001247s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001198s | 0.001266s | 0.001239s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001216s | 0.001257s | 0.001229s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001209s | 0.001244s | 0.001191s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001237s | 0.001222s | 0.001275s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001245s | 0.001203s | 0.001192s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001233s | 0.001268s | 0.001165s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001238s | 0.001247s | 0.001165s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001282s | 0.001238s | 0.001231s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001243s | 0.001243s | 0.001205s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001233s | 0.001302s | 0.001246s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001276s | 0.001225s | 0.001239s | byte equality observed |
| adapt_struct.test | 10 | 0.001251s | 0.001289s | 0.001250s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001249s | 0.001267s | 0.001255s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001232s | 0.001224s | 0.001266s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001233s | 0.001212s | 0.001182s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001221s | 0.001210s | 0.001227s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001233s | 0.001220s | 0.001247s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001225s | 0.001271s | 0.001260s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001234s | 0.001263s | 0.001184s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001191s | 0.001237s | 0.001234s | byte equality observed |
| all.test | 10 | 0.001212s | 0.001159s | 0.001248s | byte equality observed |
| any.test | 10 | 0.001159s | 0.001208s | 0.001242s | byte equality observed |
| array.test | 10 | 0.001134s | 0.001232s | 0.001228s | byte equality observed |
| as_deque.test | 10 | 0.001214s | 0.001182s | 0.001225s | byte equality observed |
| as_list.test | 10 | 0.001256s | 0.001240s | 0.001226s | byte equality observed |
| as_map.test | 10 | 0.001284s | 0.001254s | 0.001242s | byte equality observed |
| as_map_assoc.test | 10 | 0.001241s | 0.001232s | 0.001217s | byte equality observed |
| as_set.test | 10 | 0.001244s | 0.001223s | 0.001184s | byte equality observed |
| as_vector.test | 10 | 0.001230s | 0.001271s | 0.001186s | byte equality observed |
| back_extended_deque.test | 10 | 0.001192s | 0.001189s | 0.001249s | byte equality observed |
| boost_array.test | 10 | 0.001211s | 0.001175s | 0.001176s | byte equality observed |
| boost_tuple.test | 10 | 0.001215s | 0.001220s | 0.001193s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001218s | 0.001168s | 0.001216s | byte equality observed |
| clear.test | 10 | 0.001244s | 0.001212s | 0.001158s | byte equality observed |
| cons.test | 10 | 0.001272s | 0.001219s | 0.001196s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001181s | 0.001191s | 0.001181s | byte equality observed |
| convert_deque.test | 10 | 0.001202s | 0.001178s | 0.001200s | byte equality observed |
| convert_list.test | 10 | 0.001168s | 0.001251s | 0.001225s | byte equality observed |
| convert_std_pair.test | 10 | 0.001205s | 0.001170s | 0.001226s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001181s | 0.001215s | 0.001206s | byte equality observed |
| convert_vector.test | 10 | 0.001183s | 0.001184s | 0.001226s | byte equality observed |
| copy.test | 10 | 0.001192s | 0.001217s | 0.001211s | byte equality observed |
| count.test | 10 | 0.001222s | 0.001207s | 0.001212s | byte equality observed |
| count_if.test | 10 | 0.001234s | 0.001176s | 0.001188s | byte equality observed |
| deduce_sequence.test | 10 | 0.001219s | 0.001236s | 0.001234s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001253s | 0.001198s | 0.001253s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001236s | 0.001228s | 0.001248s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001232s | 0.001196s | 0.001141s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001206s | 0.001218s | 0.001216s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001212s | 0.001182s | 0.001210s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001221s | 0.001172s | 0.001165s | byte equality observed |
| define_struct.test | 8 | 0.001199s | 0.001186s | 0.001242s | byte equality observed |
| define_struct_empty.test | 10 | 0.001267s | 0.001252s | 0.001303s | byte equality observed |
| define_struct_inline.test | 10 | 0.001235s | 0.001237s | 0.001239s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001202s | 0.001254s | 0.001197s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001220s | 0.001197s | 0.001185s | byte equality observed |
| define_struct_move.test | 10 | 0.001204s | 0.001182s | 0.001200s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001196s | 0.001236s | 0.001217s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001226s | 0.001246s | 0.001226s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001269s | 0.001240s | 0.001204s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001245s | 0.001234s | 0.001210s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001182s | 0.001187s | 0.001190s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001216s | 0.001173s | 0.001213s | byte equality observed |
| deque_comparison.test | 10 | 0.001173s | 0.001185s | 0.001202s | byte equality observed |
| deque_construction.test | 10 | 0.001198s | 0.001180s | 0.001226s | byte equality observed |
| deque_copy.test | 7 | 0.001178s | 0.001205s | 0.001201s | byte equality observed |
| deque_hash.test | 8 | 0.001203s | 0.001240s | 0.001259s | byte equality observed |
| deque_iterator.test | 10 | 0.001167s | 0.001189s | 0.001233s | byte equality observed |
| deque_make.test | 10 | 0.001220s | 0.001215s | 0.001239s | byte equality observed |
| deque_misc.test | 10 | 0.001218s | 0.001218s | 0.001219s | byte equality observed |
| deque_move.test | 10 | 0.001187s | 0.001203s | 0.001187s | byte equality observed |
| deque_mutate.test | 10 | 0.001202s | 0.001252s | 0.001246s | byte equality observed |
| deque_nest.test | 10 | 0.001209s | 0.001201s | 0.001219s | byte equality observed |
| deque_tie.test | 10 | 0.001207s | 0.001204s | 0.001214s | byte equality observed |
| deque_value_at.test | 10 | 0.001196s | 0.001183s | 0.001151s | byte equality observed |
| erase.test | 10 | 0.001203s | 0.001236s | 0.001183s | byte equality observed |
| erase_key.test | 10 | 0.001249s | 0.001245s | 0.001223s | byte equality observed |
| filter.test | 10 | 0.001208s | 0.001187s | 0.001233s | byte equality observed |
| filter_if.test | 10 | 0.001239s | 0.001244s | 0.001237s | byte equality observed |
| filter_view.test | 10 | 0.001221s | 0.001271s | 0.001238s | byte equality observed |
| find.test | 10 | 0.001230s | 0.001256s | 0.001278s | byte equality observed |
| find_if.test | 10 | 0.001194s | 0.001272s | 0.001295s | byte equality observed |
| flatten.test | 10 | 0.001227s | 0.001294s | 0.001295s | byte equality observed |
| flatten_view.test | 10 | 0.001245s | 0.001223s | 0.001260s | byte equality observed |
| fold.test | 10 | 0.001246s | 0.001198s | 0.001211s | byte equality observed |
| for_each.test | 10 | 0.001220s | 0.001193s | 0.001257s | byte equality observed |
| front_extended_deque.test | 10 | 0.001176s | 0.001141s | 0.001166s | byte equality observed |
| fused.test | 10 | 0.001204s | 0.001206s | 0.001203s | byte equality observed |
| fused_function_object.test | 10 | 0.001189s | 0.001161s | 0.001174s | byte equality observed |
| fused_procedure.test | 9 | 0.001184s | 0.001155s | 0.001181s | byte equality observed |
| github-176.test | 10 | 0.001215s | 0.001169s | 0.001199s | byte equality observed |
| hash.test | 10 | 0.001223s | 0.001198s | 0.001200s | byte equality observed |
| identity_view.test | 10 | 0.001211s | 0.001215s | 0.001279s | byte equality observed |
| insert.test | 10 | 0.001237s | 0.001238s | 0.001290s | byte equality observed |
| insert_range.test | 10 | 0.001236s | 0.001218s | 0.001237s | byte equality observed |
| invoke.test | 10 | 0.001200s | 0.001184s | 0.001159s | byte equality observed |
| invoke_function_object.test | 10 | 0.001224s | 0.001239s | 0.001176s | byte equality observed |
| invoke_procedure.test | 10 | 0.001213s | 0.001208s | 0.001250s | byte equality observed |
| io.test | 10 | 0.001347s | 0.001341s | 0.001356s | byte equality observed |
| iter_fold.test | 9 | 0.001174s | 0.001191s | 0.001186s | byte equality observed |
| iterator_range.test | 10 | 0.001239s | 0.001219s | 0.001235s | byte equality observed |
| join.test | 10 | 0.001173s | 0.001198s | 0.001231s | byte equality observed |
| joint_view.test | 10 | 0.001258s | 0.001234s | 0.001245s | byte equality observed |
| list_comparison.test | 10 | 0.001207s | 0.001131s | 0.001192s | byte equality observed |
| list_construction.test | 10 | 0.001190s | 0.001217s | 0.001162s | byte equality observed |
| list_copy.test | 10 | 0.001242s | 0.001201s | 0.001221s | byte equality observed |
| list_hash.test | 10 | 0.001205s | 0.001218s | 0.001204s | byte equality observed |
| list_iterator.test | 10 | 0.001233s | 0.001199s | 0.001213s | byte equality observed |
| list_make.test | 9 | 0.001191s | 0.001191s | 0.001234s | byte equality observed |
| list_misc.test | 10 | 0.001199s | 0.001219s | 0.001195s | byte equality observed |
| list_mutate.test | 10 | 0.001183s | 0.001212s | 0.001182s | byte equality observed |
| list_nest.test | 10 | 0.001180s | 0.001184s | 0.001174s | byte equality observed |
| list_tie.test | 10 | 0.001219s | 0.001202s | 0.001243s | byte equality observed |
| list_value_at.test | 10 | 0.001181s | 0.001200s | 0.001188s | byte equality observed |
| make_fused.test | 10 | 0.001222s | 0.001172s | 0.001213s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001197s | 0.001217s | 0.001201s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001205s | 0.001208s | 0.001195s | byte equality observed |
| make_list.test | 10 | 0.001196s | 0.001185s | 0.001191s | byte equality observed |
| make_unfused.test | 10 | 0.001217s | 0.001217s | 0.001176s | byte equality observed |
| make_vector.test | 9 | 0.001191s | 0.001241s | 0.001169s | byte equality observed |
| map.test | 10 | 0.001234s | 0.001207s | 0.001204s | byte equality observed |
| map_comparison.test | 10 | 0.001216s | 0.001273s | 0.001212s | byte equality observed |
| map_construction.test | 10 | 0.001179s | 0.001182s | 0.001164s | byte equality observed |
| map_copy.test | 10 | 0.001222s | 0.001207s | 0.001205s | byte equality observed |
| map_misc.test | 10 | 0.001210s | 0.001300s | 0.001257s | byte equality observed |
| map_move.test | 9 | 0.001209s | 0.001220s | 0.001202s | byte equality observed |
| map_mutate.test | 10 | 0.001170s | 0.001211s | 0.001213s | byte equality observed |
| map_tie.test | 10 | 0.001185s | 0.001226s | 0.001174s | byte equality observed |
| move.test | 10 | 0.001181s | 0.001200s | 0.001208s | byte equality observed |
| nil.test | 10 | 0.001206s | 0.001160s | 0.001182s | byte equality observed |
| none.test | 10 | 0.001213s | 0.001176s | 0.001200s | byte equality observed |
| nview.test | 10 | 0.001218s | 0.001214s | 0.001239s | byte equality observed |
| pop_back.test | 8 | 0.001261s | 0.001252s | 0.001216s | byte equality observed |
| pop_front.test | 10 | 0.001242s | 0.001227s | 0.001253s | byte equality observed |
| push_back.test | 10 | 0.001282s | 0.001289s | 0.001255s | byte equality observed |
| push_front.test | 10 | 0.001269s | 0.001288s | 0.001225s | byte equality observed |
| quick.test | 10 | 0.000573s | 0.001163s | 0.001229s | byte equality observed |
| ref_vector.test | 10 | 0.001252s | 0.001198s | 0.001252s | byte equality observed |
| remove.test | 9 | 0.001241s | 0.001215s | 0.001265s | byte equality observed |
| remove_if.test | 9 | 0.001235s | 0.001254s | 0.001267s | byte equality observed |
| repetitive_view.test | 9 | 0.001196s | 0.001242s | 0.001257s | byte equality observed |
| replace.test | 10 | 0.001233s | 0.001230s | 0.001208s | byte equality observed |
| replace_if.test | 10 | 0.001280s | 0.001214s | 0.001264s | byte equality observed |
| reverse.test | 10 | 0.001260s | 0.001295s | 0.001285s | byte equality observed |
| reverse_fold.test | 10 | 0.001220s | 0.001219s | 0.001206s | byte equality observed |
| reverse_iter_fold.test | 7 | 0.001194s | 0.001269s | 0.001206s | byte equality observed |
| reverse_view.test | 9 | 0.001199s | 0.001283s | 0.001224s | byte equality observed |
| segmented_find.test | 10 | 0.001161s | 0.001289s | 0.001145s | byte equality observed |
| segmented_find_if.test | 10 | 0.001162s | 0.001242s | 0.001174s | byte equality observed |
| segmented_fold.test | 10 | 0.001246s | 0.001251s | 0.001188s | byte equality observed |
| segmented_for_each.test | 10 | 0.001202s | 0.001256s | 0.001228s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001243s | 0.001293s | 0.001246s | byte equality observed |
| set.test | 10 | 0.001237s | 0.001246s | 0.001230s | byte equality observed |
| single_view.test | 10 | 0.001221s | 0.001230s | 0.001221s | byte equality observed |
| std_array.test | 9 | 0.001192s | 0.001191s | 0.001249s | byte equality observed |
| std_pair.test | 10 | 0.001224s | 0.001225s | 0.001191s | byte equality observed |
| std_tuple.test | 10 | 0.001197s | 0.001197s | 0.001231s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001177s | 0.001193s | 0.001186s | byte equality observed |
| swap.test | 10 | 0.001209s | 0.001214s | 0.001200s | byte equality observed |
| transform.test | 8 | 0.001237s | 0.001180s | 0.001190s | byte equality observed |
| transform_view.test | 10 | 0.001265s | 0.001228s | 0.001227s | byte equality observed |
| tuple_comparison.test | 10 | 0.001182s | 0.001164s | 0.001189s | byte equality observed |
| tuple_construction.test | 10 | 0.001177s | 0.001163s | 0.001225s | byte equality observed |
| tuple_conversion.test | 10 | 0.001206s | 0.001187s | 0.001216s | byte equality observed |
| tuple_copy.test | 10 | 0.001215s | 0.001197s | 0.001198s | byte equality observed |
| tuple_element.test | 10 | 0.001198s | 0.001154s | 0.001182s | byte equality observed |
| tuple_hash.test | 10 | 0.001199s | 0.001205s | 0.001225s | byte equality observed |
| tuple_make.test | 10 | 0.001263s | 0.001280s | 0.001231s | byte equality observed |
| tuple_misc.test | 10 | 0.001197s | 0.001208s | 0.001171s | byte equality observed |
| tuple_mutate.test | 10 | 0.001194s | 0.001243s | 0.001188s | byte equality observed |
| tuple_nest.test | 10 | 0.001196s | 0.001185s | 0.001178s | byte equality observed |
| tuple_tie.test | 10 | 0.001202s | 0.001190s | 0.001168s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001196s | 0.001159s | 0.001205s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001191s | 0.001216s | 0.001197s | byte equality observed |
| unfused.test | 10 | 0.001212s | 0.001225s | 0.001190s | byte equality observed |
| unfused_typed.test | 10 | 0.001212s | 0.001182s | 0.001255s | byte equality observed |
| vector_comparison.test | 10 | 0.001203s | 0.001171s | 0.001179s | byte equality observed |
| vector_construction.test | 10 | 0.001213s | 0.001191s | 0.001187s | byte equality observed |
| vector_conversion.test | 10 | 0.001194s | 0.001211s | 0.001212s | byte equality observed |
| vector_copy.test | 10 | 0.001211s | 0.001185s | 0.001204s | byte equality observed |
| vector_hash.test | 10 | 0.001231s | 0.001188s | 0.001239s | byte equality observed |
| vector_iterator.test | 10 | 0.001185s | 0.001265s | 0.001213s | byte equality observed |
| vector_make.test | 10 | 0.001192s | 0.001167s | 0.001206s | byte equality observed |
| vector_misc.test | 10 | 0.001254s | 0.001280s | 0.001226s | byte equality observed |
| vector_move.test | 10 | 0.001204s | 0.001189s | 0.001202s | byte equality observed |
| vector_mutate.test | 10 | 0.001194s | 0.001227s | 0.001180s | byte equality observed |
| vector_n.test | 10 | 0.001208s | 0.001198s | 0.001198s | byte equality observed |
| vector_nest.test | 10 | 0.001202s | 0.001140s | 0.001263s | byte equality observed |
| vector_tie.test | 10 | 0.001185s | 0.001198s | 0.001242s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001198s | 0.001194s | 0.001206s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001194s | 0.001157s | 0.001199s | byte equality observed |
| vector_value_at.test | 10 | 0.001214s | 0.001163s | 0.001234s | byte equality observed |
| zip.test | 10 | 0.001225s | 0.001210s | 0.001203s | byte equality observed |
| zip2.test | 10 | 0.001237s | 0.001187s | 0.001174s | byte equality observed |
| zip_ignore.test | 10 | 0.001230s | 0.001211s | 0.001198s | byte equality observed |
| zip_view.test | 10 | 0.001177s | 0.001205s | 0.001209s | byte equality observed |
| zip_view2.test | 10 | 0.001238s | 0.001212s | 0.001203s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001174s | 0.001176s | 0.001169s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
