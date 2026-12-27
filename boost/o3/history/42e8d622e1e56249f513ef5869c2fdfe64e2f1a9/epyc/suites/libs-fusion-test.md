# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.483822 | 1.033164 | 1.582031 | 0.001826 | 0.001852 | 0.001592 |
| any.test | RUN | 0.469084 | 0.971057 | 1.466344 | 0.001457 | 0.001852 | 0.001698 |
| clear.test | RUN | 0.334854 | 0.868285 | 1.170486 | 0.001844 | 0.001898 | 0.002016 |
| copy.test | RUN | 0.284887 | 0.654652 | 0.975983 | 0.001826 | 0.002192 | 0.001981 |
| count.test | RUN | 0.326328 | 0.716063 | 1.080803 | 0.001740 | 0.002052 | 0.002058 |
| count_if.test | RUN | 0.309347 | 0.668005 | 0.967893 | 0.001725 | 0.002141 | 0.001964 |
| erase.test | RUN | 0.417934 | 1.159422 | 1.578424 | 0.001648 | 0.001805 | 0.001783 |
| erase_key.test | RUN | 0.406943 | 1.169991 | 1.470408 | 0.002034 | 0.001744 | 0.001429 |
| filter.test | RUN | 0.374501 | 0.999338 | 1.358526 | 0.001896 | 0.002231 | 0.001968 |
| filter_if.test | RUN | 0.420835 | 1.191790 | 1.600728 | 0.001796 | 0.001824 | 0.002084 |
| find.test | RUN | 0.367190 | 0.814110 | 1.233106 | 0.001897 | 0.001748 | 0.002042 |
| find_if.test | RUN | 0.339499 | 0.727756 | 1.130100 | 0.002060 | 0.001860 | 0.001744 |
| fold.test | RUN | 0.394021 | 0.923213 | 1.359425 | 0.001946 | 0.002032 | 0.001712 |
| for_each.test | RUN | 0.350974 | 0.868619 | 1.198287 | 0.002118 | 0.001942 | 0.001856 |
| insert.test | RUN | 0.499177 | 1.439383 | 1.907030 | 0.001860 | 0.001904 | 0.002056 |
| insert_range.test | RUN | 0.486618 | 1.452297 | 1.918954 | 0.002134 | 0.001926 | 0.002040 |
| iter_fold.test | RUN | 0.591939 | 1.422143 | 2.258448 | 0.001838 | 0.002144 | 0.002064 |
| move.test | RUN | 0.300012 | 0.673664 | 1.035634 | 0.001965 | 0.001840 | 0.001870 |
| none.test | RUN | 0.471303 | 0.966661 | 1.580987 | 0.001754 | 0.001907 | 0.001888 |
| pop_back.test | RUN | 0.472880 | 1.274761 | 1.763134 | 0.001770 | 0.002093 | 0.002093 |
| pop_front.test | RUN | 0.401895 | 1.034399 | 1.428282 | 0.002084 | 0.001855 | 0.001636 |
| push_back.test | RUN | 0.486848 | 1.475859 | 1.853352 | 0.002086 | 0.002146 | 0.002240 |
| push_front.test | RUN | 0.438977 | 1.207640 | 1.614583 | 0.001772 | 0.002092 | 0.002008 |
| remove.test | RUN | 0.481223 | 1.411643 | 1.892236 | 0.001771 | 0.002062 | 0.002082 |
| remove_if.test | RUN | 0.442089 | 1.145408 | 1.610353 | 0.002018 | 0.001992 | 0.001766 |
| replace.test | RUN | 0.414134 | 1.097738 | 1.492606 | 0.001996 | 0.001734 | 0.002169 |
| replace_if.test | RUN | 0.414684 | 1.091680 | 1.454221 | 0.002096 | 0.001876 | 0.002067 |
| reverse_fold.test | RUN | 0.633172 | 1.637408 | 2.542396 | 0.001960 | 0.001916 | 0.001950 |
| reverse_iter_fold.test | RUN | 0.679872 | 1.642586 | 2.689782 | 0.002186 | 0.001969 | 0.001927 |
| reverse.test | RUN | 0.418297 | 1.148629 | 1.497411 | 0.002100 | 0.002152 | 0.002178 |
| segmented_for_each.test | RUN | 0.707946 | 2.175626 | 3.070808 | 0.002084 | 0.001860 | 0.001748 |
| segmented_find.test | RUN | 0.442879 | 1.151534 | 1.719066 | 0.001796 | 0.001875 | 0.001970 |
| segmented_find_if.test | RUN | 0.459034 | 1.166371 | 1.745615 | 0.002188 | 0.001696 | 0.002198 |
| segmented_fold.test | RUN | 0.568402 | 1.508513 | 2.199203 | 0.002142 | 0.002102 | 0.002146 |
| transform.test | RUN | 0.437421 | 1.191484 | 1.607896 | 0.002048 | 0.002029 | 0.002074 |
| join.test | RUN | 0.330310 | 0.759562 | 1.137718 | 0.001960 | 0.002086 | 0.001856 |
| zip.test | RUN | 0.569501 | 1.406477 | 2.143806 | 0.002065 | 0.001976 | 0.001761 |
| zip2.test | RUN | 0.550717 | 1.379917 | 2.006999 | 0.001882 | 0.001891 | 0.002068 |
| zip_ignore.test | RUN | 0.419545 | 0.927892 | 1.369728 | 0.001884 | 0.001934 | 0.001787 |
| flatten.test | RUN | 0.399087 | 1.041053 | 1.377101 | 0.001766 | 0.002100 | 0.002021 |
| ticket-5490.test | COMPILE | 0.205003 | 0.450987 | 0.598549 | — | — | — |
| as_deque.test | RUN | 0.395283 | 0.972048 | 1.469064 | 0.001938 | 0.002036 | 0.002198 |
| as_list.test | RUN | 0.441741 | 1.193336 | 1.611038 | 0.002086 | 0.001768 | 0.002106 |
| as_map.test | RUN | 0.430421 | 1.160370 | 1.570012 | 0.001770 | 0.002106 | 0.001932 |
| as_map_assoc.test | RUN | 0.428600 | 1.119370 | 1.500204 | 0.001784 | 0.002051 | 0.001814 |
| as_set.test | RUN | 0.505211 | 1.363551 | 1.836372 | 0.002130 | 0.001982 | 0.001685 |
| as_vector.test | RUN | 0.440361 | 1.202983 | 1.646783 | 0.001772 | 0.001888 | 0.001450 |
| boost_tuple.test | RUN | 0.450204 | 1.235855 | 1.589541 | 0.001704 | 0.001746 | 0.001878 |
| boost_tuple_iterator.test | RUN | 0.317838 | 0.750183 | 1.001906 | 0.001765 | 0.001788 | 0.001980 |
| cons.test | RUN | 0.552616 | 1.381610 | 1.941995 | 0.002060 | 0.001973 | 0.001968 |
| convert_boost_tuple.test | RUN | 0.352390 | 1.040554 | 1.250325 | 0.001848 | 0.001942 | 0.001926 |
| convert_deque.test | RUN | 0.358327 | 1.048571 | 1.262831 | 0.001794 | 0.002056 | 0.001853 |
| convert_list.test | RUN | 0.347752 | 1.069271 | 1.270252 | 0.001553 | 0.001764 | 0.001806 |
| convert_std_pair.test | RUN | 0.364186 | 1.058224 | 1.241526 | 0.001979 | 0.001916 | 0.001962 |
| convert_std_tuple.test | RUN | 0.345112 | 1.031472 | 1.260302 | 0.001776 | 0.001734 | 0.001602 |
| convert_vector.test | RUN | 0.344869 | 1.037881 | 1.257705 | 0.001579 | 0.001754 | 0.001807 |
| filter_view.test | RUN | 0.415768 | 1.107574 | 1.498467 | 0.001932 | 0.001956 | 0.001812 |
| hash.test | RUN | 0.424104 | 0.984751 | 1.468983 | 0.001772 | 0.002078 | 0.001960 |
| io.test | RUN | 0.447454 | 1.371431 | 1.701639 | 0.001800 | 0.002243 | 0.002129 |
| iterator_range.test | RUN | 0.403903 | 1.052488 | 1.458430 | 0.001889 | 0.002054 | 0.001792 |
| joint_view.test | RUN | 0.534998 | 1.757363 | 2.127300 | 0.002200 | 0.001792 | 0.001830 |
| list_comparison.test | RUN | 0.308865 | 0.751814 | 1.097626 | 0.002014 | 0.002050 | 0.001572 |
| list_construction.test | RUN | 0.302737 | 0.691942 | 1.010725 | 0.001642 | 0.001692 | 0.001712 |
| list_copy.test | RUN | 0.463833 | 1.292504 | 1.760141 | 0.001978 | 0.001938 | 0.001802 |
| list_iterator.test | RUN | 0.315677 | 0.746877 | 1.009707 | 0.002035 | 0.001834 | 0.001822 |
| list_hash.test | RUN | 0.421211 | 1.337835 | 1.460076 | 0.001956 | 0.002264 | 0.001992 |
| list_make.test | RUN | 0.333437 | 0.771174 | 1.129008 | 0.002047 | 0.001778 | 0.001592 |
| list_misc.test | RUN | 0.410467 | 0.946599 | 1.328677 | 0.002073 | 0.001965 | 0.001998 |
| list_mutate.test | RUN | 0.290405 | 0.610467 | 0.933301 | 0.002085 | 0.001940 | 0.001734 |
| list_nest.test | RUN | 0.568467 | 1.755547 | 2.416376 | 0.001844 | 0.002004 | 0.001608 |
| list_tie.test | RUN | 0.309159 | 0.708959 | 1.034280 | 0.002032 | 0.002004 | 0.001968 |
| list_value_at.test | RUN | 0.317713 | 0.696903 | 0.946342 | 0.001754 | 0.002016 | 0.001878 |
| deque_comparison.test | RUN | 0.305606 | 0.787215 | 1.035638 | 0.001757 | 0.002062 | 0.001896 |
| deque_construction.test | RUN | 0.304433 | 0.722902 | 1.057275 | 0.002076 | 0.002117 | 0.001896 |
| deque_copy.test | RUN | 0.439225 | 1.223129 | 1.611585 | 0.001556 | 0.001961 | 0.002126 |
| deque_iterator.test | RUN | 0.304491 | 0.757151 | 1.033630 | 0.002001 | 0.001751 | 0.002026 |
| deque_hash.test | RUN | 0.438126 | 1.322935 | 1.481458 | 0.001856 | 0.002134 | 0.001702 |
| deque_is_constructible.test | COMPILE | 0.168036 | 0.357038 | 0.469746 | — | — | — |
| deque_make.test | RUN | 0.311458 | 0.734266 | 1.073248 | 0.001861 | 0.001876 | 0.001996 |
| deque_misc.test | RUN | 0.399095 | 0.932528 | 1.261444 | 0.001734 | 0.001950 | 0.001812 |
| deque_move.test | RUN | 0.315084 | 0.779627 | 1.044169 | 0.001876 | 0.001737 | 0.002010 |
| deque_mutate.test | RUN | 0.284291 | 0.620776 | 0.886426 | 0.001798 | 0.002052 | 0.002034 |
| deque_nest.test | RUN | 0.822234 | 2.743924 | 3.799722 | 0.001957 | 0.001867 | 0.001813 |
| deque_tie.test | RUN | 0.313055 | 0.661730 | 0.952196 | 0.001760 | 0.001808 | 0.001858 |
| deque_value_at.test | RUN | 0.287834 | 0.646481 | 0.967295 | 0.001523 | 0.001757 | 0.001812 |
| front_extended_deque.test | RUN | 0.403616 | 1.002017 | 1.379493 | 0.001890 | 0.002116 | 0.001952 |
| back_extended_deque.test | RUN | 0.415284 | 0.969828 | 1.367456 | 0.001900 | 0.002127 | 0.001763 |
| make_list.test | RUN | 0.326978 | 0.772864 | 1.140910 | 0.001866 | 0.001941 | 0.001902 |
| make_vector.test | RUN | 0.331119 | 0.777205 | 1.038180 | 0.001877 | 0.002062 | 0.001843 |
| map.test | RUN | 0.434545 | 1.177451 | 1.541155 | 0.001962 | 0.002191 | 0.001878 |
| map_comparison.test | RUN | 0.320380 | 0.749394 | 1.048807 | 0.001862 | 0.002078 | 0.002305 |
| map_construction.test | RUN | 0.325453 | 0.744435 | 1.049991 | 0.001820 | 0.001889 | 0.001874 |
| map_copy.test | RUN | 0.364253 | 0.918288 | 1.282817 | 0.001785 | 0.002070 | 0.001871 |
| map_misc.test | RUN | 0.401827 | 0.946429 | 1.277630 | 0.001850 | 0.002108 | 0.001758 |
| map_move.test | RUN | 0.321356 | 0.778805 | 1.054913 | 0.001967 | 0.001734 | 0.001986 |
| map_mutate.test | RUN | 0.285402 | 0.659979 | 0.913013 | 0.001788 | 0.001832 | 0.001682 |
| map_tie.test | RUN | 0.296737 | 0.640332 | 0.933408 | 0.001810 | 0.002109 | 0.002109 |
| nil.test | RUN | 0.205260 | 0.452910 | 0.662706 | 0.001992 | 0.002056 | 0.001862 |
| nview.test | RUN | 0.391008 | 0.903236 | 1.339702 | 0.001740 | 0.002098 | 0.001935 |
| reverse_view.test | RUN | 0.492299 | 1.520122 | 1.936098 | 0.002110 | 0.001992 | 0.001832 |
| segmented_iterator_range.test | RUN | 0.611679 | 1.812295 | 2.355082 | 0.001875 | 0.001925 | 0.001823 |
| set.test | RUN | 0.402855 | 1.006325 | 1.353205 | 0.001855 | 0.001774 | 0.001932 |
| single_view.test | RUN | 0.355038 | 0.966596 | 1.264661 | 0.002191 | 0.001852 | 0.001858 |
| std_pair.test | RUN | 0.439019 | 1.182349 | 1.578131 | 0.001896 | 0.001855 | 0.001843 |
| boost_array.test | RUN | 0.376983 | 0.850463 | 1.198792 | 0.002126 | 0.002102 | 0.001854 |
| array.test | RUN | 0.378382 | 0.826937 | 1.144668 | 0.001848 | 0.001958 | 0.002088 |
| std_array.test | RUN | 0.367449 | 0.834399 | 1.220488 | 0.001986 | 0.001748 | 0.001984 |
| tuple_comparison.test | RUN | 0.334989 | 0.775357 | 1.080445 | 0.002006 | 0.002134 | 0.001928 |
| tuple_construction.test | RUN | 0.338360 | 0.775336 | 1.099030 | 0.001956 | 0.002106 | 0.002105 |
| tuple_conversion.test | RUN | 0.698663 | 2.381011 | 3.507082 | 0.001672 | 0.001989 | 0.001893 |
| tuple_copy.test | RUN | 0.483987 | 1.400977 | 1.876758 | 0.001850 | 0.002037 | 0.001832 |
| tuple_element.test | RUN | 0.331996 | 0.739272 | 1.074760 | 0.001612 | 0.002189 | 0.001753 |
| tuple_make.test | RUN | 0.345444 | 0.835010 | 1.165151 | 0.002000 | 0.001943 | 0.001746 |
| tuple_misc.test | RUN | 0.421887 | 1.001907 | 1.367803 | 0.002052 | 0.001968 | 0.001876 |
| tuple_mutate.test | RUN | 0.294220 | 0.684942 | 1.003275 | 0.001994 | 0.001782 | 0.001542 |
| tuple_nest.test | RUN | 1.105873 | 4.689275 | 6.478343 | 0.001786 | 0.001937 | 0.001974 |
| tuple_hash.test | RUN | 0.439644 | 1.346064 | 1.504039 | 0.002094 | 0.001878 | 0.001934 |
| tuple_tie.test | RUN | 0.326207 | 0.775182 | 1.085996 | 0.001772 | 0.002064 | 0.002200 |
| tuple_traits__maybe_variadic.test | RUN | 0.344632 | 0.903173 | 1.216036 | 0.001972 | 0.001775 | 0.002170 |
| tuple_traits__no_variadic.test | RUN | 0.395676 | 0.966314 | 1.241922 | 0.001873 | 0.002152 | 0.001862 |
| transform_view.test | RUN | 0.520271 | 1.514963 | 1.981036 | 0.001816 | 0.002182 | 0.001999 |
| identity_view.test | RUN | 0.493410 | 1.373099 | 1.793376 | 0.001874 | 0.001934 | 0.001874 |
| vector_comparison.test | RUN | 0.317680 | 0.801792 | 1.021952 | 0.001802 | 0.001839 | 0.001993 |
| vector_construction.test | RUN | 0.318615 | 0.689291 | 1.106955 | 0.001712 | 0.002134 | 0.001965 |
| vector_conversion.test | RUN | 0.830727 | 3.072749 | 4.321062 | 0.002081 | 0.001998 | 0.001950 |
| vector_copy.test | RUN | 0.464027 | 1.370936 | 1.868714 | 0.001730 | 0.001819 | 0.001883 |
| vector_iterator.test | RUN | 0.307493 | 0.781861 | 1.031212 | 0.001901 | 0.001970 | 0.001823 |
| vector_make.test | RUN | 0.335726 | 0.802388 | 1.103500 | 0.001766 | 0.001922 | 0.002006 |
| vector_misc.test | RUN | 0.404341 | 1.017317 | 1.374226 | 0.001778 | 0.001826 | 0.001997 |
| vector_move.test | RUN | 0.320341 | 0.778397 | 1.064330 | 0.001709 | 0.001878 | 0.002023 |
| vector_mutate.test | RUN | 0.282577 | 0.645640 | 0.934215 | 0.002017 | 0.001626 | 0.001793 |
| vector_n.test | RUN | 0.356067 | 0.815712 | 1.221123 | 0.002175 | 0.002113 | 0.002046 |
| vector_nest.test | RUN | 1.180579 | 4.820697 | 6.429556 | 0.002030 | 0.002130 | 0.001830 |
| vector_hash.test | RUN | 0.424739 | 1.317093 | 1.420598 | 0.002066 | 0.002146 | 0.001628 |
| vector_tie.test | RUN | 0.310106 | 0.729271 | 1.037417 | 0.002098 | 0.002074 | 0.001755 |
| vector_traits__maybe_variadic.test | RUN | 0.315512 | 0.834109 | 1.107813 | 0.002015 | 0.002082 | 0.002042 |
| vector_traits__no_variadic.test | RUN | 0.367013 | 0.897021 | 1.094469 | 0.001988 | 0.001822 | 0.001814 |
| vector_value_at.test | RUN | 0.292429 | 0.654553 | 0.979030 | 0.001760 | 0.002036 | 0.002056 |
| zip_view.test | RUN | 0.615303 | 1.541911 | 2.318355 | 0.001886 | 0.001911 | 0.001789 |
| zip_view2.test | RUN | 0.495924 | 1.250573 | 1.845701 | 0.001884 | 0.001758 | 0.001650 |
| zip_view_ignore.test | RUN | 0.459680 | 1.192605 | 1.616705 | 0.001854 | 0.001718 | 0.001747 |
| repetitive_view.test | RUN | 0.766013 | 2.046709 | 2.982364 | 0.002122 | 0.001858 | 0.001850 |
| deduce_sequence.test | RUN | 0.368726 | 0.854346 | 1.225395 | 0.001864 | 0.002058 | 0.002020 |
| adapt_adt_named.test | RUN | 0.441546 | 1.196560 | 1.571966 | 0.002090 | 0.001886 | 0.001943 |
| adapt_adt_named_empty.test | RUN | 0.372480 | 0.964359 | 1.331353 | 0.001820 | 0.002146 | 0.001622 |
| adapt_adt.test | RUN | 0.478887 | 1.586092 | 1.824347 | 0.001874 | 0.002143 | 0.001762 |
| adapt_adt_empty.test | RUN | 0.379253 | 0.973578 | 1.306518 | 0.002107 | 0.001862 | 0.001810 |
| adapt_assoc_adt_named.test | RUN | 0.498557 | 1.232305 | 1.652535 | 0.002012 | 0.002230 | 0.001815 |
| adapt_assoc_adt_named_empty.test | RUN | 0.381284 | 0.941447 | 1.277845 | 0.001916 | 0.002150 | 0.002039 |
| adapt_assoc_adt.test | RUN | 0.482613 | 1.294322 | 1.790332 | 0.002068 | 0.001730 | 0.001809 |
| adapt_assoc_adt_empty.test | RUN | 0.378649 | 0.961560 | 1.309181 | 0.001956 | 0.001834 | 0.002003 |
| adapt_assoc_struct_named.test | RUN | 0.485336 | 1.253399 | 1.641278 | 0.001920 | 0.001967 | 0.001896 |
| adapt_assoc_struct_named_empty.test | RUN | 0.381249 | 0.985666 | 1.250513 | 0.001860 | 0.001939 | 0.002072 |
| adapt_assoc_struct.test | RUN | 0.431184 | 1.126219 | 1.530447 | 0.001917 | 0.002126 | 0.001859 |
| adapt_assoc_struct_empty.test | RUN | 0.381079 | 0.939712 | 1.275787 | 0.001910 | 0.001773 | 0.001975 |
| adapt_assoc_tpl_adt.test | RUN | 0.520482 | 1.299859 | 1.773136 | 0.002059 | 0.002190 | 0.001934 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.386600 | 0.971550 | 1.249992 | 0.001830 | 0.002072 | 0.001994 |
| adapt_assoc_tpl_struct.test | RUN | 0.419686 | 1.125968 | 1.486742 | 0.002157 | 0.001998 | 0.001655 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.383258 | 0.985831 | 1.332794 | 0.001904 | 0.001790 | 0.001943 |
| adapt_struct_named.test | RUN | 0.436608 | 1.163920 | 1.535895 | 0.001946 | 0.001944 | 0.001956 |
| adapt_struct_named_empty.test | RUN | 0.382162 | 0.939859 | 1.285278 | 0.001787 | 0.001832 | 0.002122 |
| adapt_struct.test | RUN | 0.482664 | 1.357268 | 1.708428 | 0.002082 | 0.001941 | 0.001942 |
| adapt_struct_empty.test | RUN | 0.378245 | 0.987729 | 1.313501 | 0.001982 | 0.002062 | 0.002005 |
| adapt_tpl_adt.test | RUN | 0.502359 | 1.494750 | 1.735398 | 0.001998 | 0.001867 | 0.001743 |
| adapt_tpl_adt_empty.test | RUN | 0.384021 | 0.963981 | 1.291031 | 0.001957 | 0.002085 | 0.001817 |
| adapt_tpl_struct.test | RUN | 0.416576 | 1.059470 | 1.399346 | 0.001970 | 0.001850 | 0.002104 |
| adapt_tpl_struct_empty.test | RUN | 0.373032 | 1.002385 | 1.285195 | 0.001834 | 0.001889 | 0.001763 |
| adt_attribute_proxy.test | RUN | 0.436144 | 0.934032 | 1.377192 | 0.001763 | 0.002086 | 0.001346 |
| define_struct.test | RUN | 0.512650 | 1.330964 | 1.761018 | 0.001814 | 0.002146 | 0.001886 |
| define_struct_empty.test | RUN | 0.443491 | 1.076388 | 1.489671 | 0.001813 | 0.002044 | 0.002006 |
| define_struct_move.test | RUN | 0.302824 | 0.643477 | 0.905879 | 0.001942 | 0.002004 | 0.001668 |
| define_struct_inline.test | RUN | 0.529967 | 1.572944 | 1.978911 | 0.001982 | 0.002144 | 0.002004 |
| define_struct_inline_empty.test | RUN | 0.445923 | 1.089184 | 1.457016 | 0.001900 | 0.002186 | 0.002018 |
| define_struct_inline_move.test | RUN | 0.290447 | 0.625022 | 0.920803 | 0.001730 | 0.001877 | 0.001940 |
| define_assoc_struct.test | RUN | 0.494948 | 1.279934 | 1.708167 | 0.002036 | 0.002162 | 0.001943 |
| define_assoc_struct_empty.test | RUN | 0.441421 | 1.060740 | 1.463421 | 0.002001 | 0.001835 | 0.002026 |
| define_assoc_struct_move.test | RUN | 0.288898 | 0.627520 | 0.908037 | 0.001789 | 0.001854 | 0.001828 |
| define_tpl_struct.test | RUN | 0.495176 | 1.284929 | 1.717614 | 0.001811 | 0.001790 | 0.001802 |
| define_tpl_struct_empty.test | RUN | 0.464942 | 1.118340 | 1.505411 | 0.001964 | 0.002077 | 0.001852 |
| define_tpl_struct_move.test | RUN | 0.296608 | 0.601362 | 0.925390 | 0.001984 | 0.001981 | 0.001628 |
| define_tpl_struct_inline.test | RUN | 0.519555 | 1.485943 | 1.880123 | 0.001929 | 0.001756 | 0.001861 |
| define_tpl_struct_inline_empty.test | RUN | 0.443871 | 1.075633 | 1.474611 | 0.001734 | 0.002096 | 0.001923 |
| define_tpl_struct_inline_move.test | RUN | 0.303133 | 0.649313 | 0.926684 | 0.001984 | 0.001920 | 0.002063 |
| define_assoc_tpl_struct.test | RUN | 0.515968 | 1.296917 | 1.755878 | 0.001840 | 0.002006 | 0.001870 |
| define_assoc_tpl_struct_empty.test | RUN | 0.463226 | 1.080429 | 1.505267 | 0.001808 | 0.001826 | 0.001949 |
| define_assoc_tpl_struct_move.test | RUN | 0.297928 | 0.617729 | 0.886459 | 0.001828 | 0.001932 | 0.001876 |
| std_tuple.test | RUN | 0.302668 | 0.695929 | 0.986389 | 0.002016 | 0.001795 | 0.001952 |
| std_tuple_iterator.test | RUN | 0.306505 | 0.749460 | 1.004148 | 0.002153 | 0.001921 | 0.001939 |
| ref_vector.test | RUN | 0.339985 | 0.766007 | 1.043009 | 0.001880 | 0.001874 | 0.001848 |
| flatten_view.test | RUN | 0.372861 | 0.914178 | 1.266179 | 0.002142 | 0.001935 | 0.002011 |
| github-159.test | COMPILE | 0.165866 | 0.348986 | 0.464003 | — | — | — |
| github-176.test | RUN | 0.340465 | 0.818616 | 1.067398 | 0.002126 | 0.001861 | 0.002062 |
| size.test | COMPILE | 0.289512 | 0.593267 | 0.866274 | — | — | — |
| fused.test | RUN | 0.412258 | 0.871714 | 1.304768 | 0.001874 | 0.002017 | 0.001788 |
| fused_function_object.test | RUN | 0.303896 | 0.692206 | 0.953024 | 0.001705 | 0.002076 | 0.001950 |
| fused_procedure.test | RUN | 0.385061 | 0.828375 | 1.235961 | 0.001988 | 0.001835 | 0.001676 |
| unfused.test | RUN | 0.308770 | 0.697278 | 1.028933 | 0.001930 | 0.002064 | 0.001974 |
| unfused_typed.test | RUN | 0.317806 | 0.748278 | 0.987280 | 0.001852 | 0.001880 | 0.001866 |
| make_fused.test | RUN | 0.404522 | 0.902217 | 1.281965 | 0.001914 | 0.001917 | 0.001724 |
| make_fused_function_object.test | RUN | 0.307576 | 0.698966 | 0.966103 | 0.001886 | 0.002092 | 0.001894 |
| make_fused_procedure.test | RUN | 0.402777 | 0.854789 | 1.220935 | 0.001809 | 0.002030 | 0.002036 |
| make_unfused.test | RUN | 0.311330 | 0.713460 | 0.946508 | 0.002326 | 0.001873 | 0.001779 |
| invoke.test | RUN | 0.781776 | 2.432829 | 3.340845 | 0.001880 | 0.002149 | 0.001682 |
| invoke_function_object.test | RUN | 0.385992 | 0.891637 | 1.246767 | 0.002028 | 0.002102 | 0.001954 |
| invoke_procedure.test | RUN | 0.634686 | 1.787584 | 2.495489 | 0.001817 | 0.001922 | 0.001871 |
| swap.test | RUN | 0.495446 | 1.116710 | 1.559553 | 0.001781 | 0.002210 | 0.001858 |
| is_sequence.test | COMPILE | 0.077227 | 0.167838 | 0.202499 | — | — | — |
| is_view.test | COMPILE | 0.083154 | 0.166000 | 0.201705 | — | — | — |
| pair_deque.test | COMPILE | 0.169920 | 0.374328 | 0.452282 | — | — | — |
| pair_list.test | COMPILE | 0.165966 | 0.349589 | 0.473621 | — | — | — |
| pair_map.test | COMPILE | 0.174339 | 0.362833 | 0.485161 | — | — | — |
| pair_set.test | COMPILE | 0.178386 | 0.363985 | 0.485582 | — | — | — |
| pair_vector.test | COMPILE | 0.172139 | 0.365809 | 0.464027 | — | — | — |
| pair_nest.test | COMPILE | 0.070837 | 0.150375 | 0.196047 | — | — | — |
| index_sequence.test | COMPILE | 0.061793 | 0.108453 | 0.140393 | — | — | — |
| and.test | COMPILE | 0.046129 | 0.082046 | 0.097330 | — | — | — |
| tag_of.test | COMPILE | 0.079623 | 0.155630 | 0.176587 | — | — | — |
| unused.test | COMPILE | 0.043628 | 0.098156 | 0.111317 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.067518 | 0.157252 | 0.114587 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.059233 | 0.117861 | 0.170836 | — | — | — |
| quick.test | RUN | 0.200845 | 0.456329 | 0.621596 | 0.000704 | 0.001588 | 0.001217 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.997×, 1.003× | 1.006× |
| clang | 0.997× | 0.995×, 0.999× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001207s | 0.001209s | 0.001219s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001201s | 0.001257s | 0.001188s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001241s | 0.001231s | 0.001215s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001264s | 0.001195s | 0.001239s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001228s | 0.001275s | 0.001248s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001299s | 0.001252s | 0.001225s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001272s | 0.001237s | 0.001234s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001293s | 0.001246s | 0.001188s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001228s | 0.001240s | 0.001266s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001222s | 0.001231s | 0.001238s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001238s | 0.001225s | 0.001272s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001232s | 0.001216s | 0.001297s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001226s | 0.001238s | 0.001202s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001193s | 0.001249s | 0.001188s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001198s | 0.001237s | 0.001287s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001205s | 0.001232s | 0.001213s | byte equality observed |
| adapt_struct.test | 10 | 0.001245s | 0.001270s | 0.001203s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001298s | 0.001205s | 0.001178s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001237s | 0.001249s | 0.001185s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001240s | 0.001244s | 0.001181s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001240s | 0.001215s | 0.001269s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001278s | 0.001199s | 0.001238s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001277s | 0.001213s | 0.001205s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001218s | 0.001211s | 0.001208s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001217s | 0.001195s | 0.001207s | byte equality observed |
| all.test | 10 | 0.001167s | 0.001176s | 0.001195s | byte equality observed |
| any.test | 10 | 0.001178s | 0.001228s | 0.001190s | byte equality observed |
| array.test | 10 | 0.001220s | 0.001176s | 0.001193s | byte equality observed |
| as_deque.test | 10 | 0.001184s | 0.001189s | 0.001195s | byte equality observed |
| as_list.test | 10 | 0.001211s | 0.001225s | 0.001208s | byte equality observed |
| as_map.test | 10 | 0.001263s | 0.001239s | 0.001294s | byte equality observed |
| as_map_assoc.test | 10 | 0.001229s | 0.001274s | 0.001270s | byte equality observed |
| as_set.test | 10 | 0.001253s | 0.001218s | 0.001258s | byte equality observed |
| as_vector.test | 10 | 0.001256s | 0.001238s | 0.001265s | byte equality observed |
| back_extended_deque.test | 10 | 0.001160s | 0.001210s | 0.001233s | byte equality observed |
| boost_array.test | 10 | 0.001164s | 0.001153s | 0.001169s | byte equality observed |
| boost_tuple.test | 10 | 0.001226s | 0.001210s | 0.001201s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001157s | 0.001167s | 0.001151s | byte equality observed |
| clear.test | 10 | 0.001234s | 0.001263s | 0.001207s | byte equality observed |
| cons.test | 10 | 0.001272s | 0.001243s | 0.001207s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001224s | 0.001193s | 0.001182s | byte equality observed |
| convert_deque.test | 10 | 0.001207s | 0.001199s | 0.001264s | byte equality observed |
| convert_list.test | 10 | 0.001205s | 0.001213s | 0.001237s | byte equality observed |
| convert_std_pair.test | 10 | 0.001207s | 0.001173s | 0.001217s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001228s | 0.001216s | 0.001189s | byte equality observed |
| convert_vector.test | 10 | 0.001226s | 0.001183s | 0.001221s | byte equality observed |
| copy.test | 10 | 0.001224s | 0.001153s | 0.001179s | byte equality observed |
| count.test | 10 | 0.001226s | 0.001194s | 0.001215s | byte equality observed |
| count_if.test | 9 | 0.001184s | 0.001174s | 0.001170s | byte equality observed |
| deduce_sequence.test | 10 | 0.001184s | 0.001169s | 0.001190s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001221s | 0.001200s | 0.001229s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001230s | 0.001264s | 0.001211s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001215s | 0.001158s | 0.001143s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001232s | 0.001182s | 0.001183s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001233s | 0.001210s | 0.001198s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001257s | 0.001232s | 0.001199s | byte equality observed |
| define_struct.test | 10 | 0.001273s | 0.001186s | 0.001248s | byte equality observed |
| define_struct_empty.test | 10 | 0.001212s | 0.001191s | 0.001227s | byte equality observed |
| define_struct_inline.test | 10 | 0.001237s | 0.001214s | 0.001250s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001246s | 0.001197s | 0.001257s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001224s | 0.001181s | 0.001222s | byte equality observed |
| define_struct_move.test | 10 | 0.001199s | 0.001241s | 0.001196s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001254s | 0.001247s | 0.001217s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001257s | 0.001223s | 0.001236s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001247s | 0.001196s | 0.001247s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001231s | 0.001200s | 0.001249s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001203s | 0.001185s | 0.001203s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001215s | 0.001222s | 0.001214s | byte equality observed |
| deque_comparison.test | 10 | 0.001236s | 0.001240s | 0.001173s | byte equality observed |
| deque_construction.test | 10 | 0.001183s | 0.001189s | 0.001171s | byte equality observed |
| deque_copy.test | 10 | 0.001194s | 0.001230s | 0.001185s | byte equality observed |
| deque_hash.test | 10 | 0.001187s | 0.001222s | 0.001224s | byte equality observed |
| deque_iterator.test | 10 | 0.001190s | 0.001160s | 0.001181s | byte equality observed |
| deque_make.test | 10 | 0.001169s | 0.001196s | 0.001214s | byte equality observed |
| deque_misc.test | 10 | 0.001223s | 0.001235s | 0.001191s | byte equality observed |
| deque_move.test | 10 | 0.001197s | 0.001206s | 0.001195s | byte equality observed |
| deque_mutate.test | 10 | 0.001226s | 0.001195s | 0.001197s | byte equality observed |
| deque_nest.test | 10 | 0.001202s | 0.001210s | 0.001171s | byte equality observed |
| deque_tie.test | 10 | 0.001218s | 0.001213s | 0.001195s | byte equality observed |
| deque_value_at.test | 10 | 0.001263s | 0.001239s | 0.001193s | byte equality observed |
| erase.test | 10 | 0.001233s | 0.001223s | 0.001245s | byte equality observed |
| erase_key.test | 10 | 0.001226s | 0.001243s | 0.001325s | byte equality observed |
| filter.test | 10 | 0.001222s | 0.001202s | 0.001217s | byte equality observed |
| filter_if.test | 10 | 0.001258s | 0.001219s | 0.001212s | byte equality observed |
| filter_view.test | 10 | 0.001226s | 0.001210s | 0.001239s | byte equality observed |
| find.test | 10 | 0.001240s | 0.001186s | 0.001175s | byte equality observed |
| find_if.test | 8 | 0.001190s | 0.001216s | 0.001189s | byte equality observed |
| flatten.test | 10 | 0.001201s | 0.001163s | 0.001226s | byte equality observed |
| flatten_view.test | 10 | 0.001199s | 0.001194s | 0.001262s | byte equality observed |
| fold.test | 10 | 0.001232s | 0.001172s | 0.001244s | byte equality observed |
| for_each.test | 10 | 0.001246s | 0.001222s | 0.001242s | byte equality observed |
| front_extended_deque.test | 10 | 0.001214s | 0.001149s | 0.001158s | byte equality observed |
| fused.test | 10 | 0.001180s | 0.001169s | 0.001219s | byte equality observed |
| fused_function_object.test | 10 | 0.001161s | 0.001202s | 0.001221s | byte equality observed |
| fused_procedure.test | 10 | 0.001210s | 0.001182s | 0.001249s | byte equality observed |
| github-176.test | 10 | 0.001224s | 0.001205s | 0.001181s | byte equality observed |
| hash.test | 10 | 0.001188s | 0.001143s | 0.001163s | byte equality observed |
| identity_view.test | 10 | 0.001250s | 0.001210s | 0.001222s | byte equality observed |
| insert.test | 10 | 0.001264s | 0.001191s | 0.001240s | byte equality observed |
| insert_range.test | 10 | 0.001235s | 0.001225s | 0.001254s | byte equality observed |
| invoke.test | 10 | 0.001195s | 0.001150s | 0.001207s | byte equality observed |
| invoke_function_object.test | 10 | 0.001206s | 0.001184s | 0.001181s | byte equality observed |
| invoke_procedure.test | 10 | 0.001205s | 0.001222s | 0.001184s | byte equality observed |
| io.test | 10 | 0.001330s | 0.001336s | 0.001350s | byte equality observed |
| iter_fold.test | 10 | 0.001221s | 0.001240s | 0.001260s | byte equality observed |
| iterator_range.test | 10 | 0.001216s | 0.001304s | 0.001217s | byte equality observed |
| join.test | 10 | 0.001188s | 0.001238s | 0.001244s | byte equality observed |
| joint_view.test | 10 | 0.001258s | 0.001233s | 0.001271s | byte equality observed |
| list_comparison.test | 10 | 0.001158s | 0.001209s | 0.001192s | byte equality observed |
| list_construction.test | 10 | 0.001198s | 0.001207s | 0.001165s | byte equality observed |
| list_copy.test | 10 | 0.001179s | 0.001255s | 0.001182s | byte equality observed |
| list_hash.test | 10 | 0.001196s | 0.001229s | 0.001196s | byte equality observed |
| list_iterator.test | 10 | 0.001191s | 0.001234s | 0.001249s | byte equality observed |
| list_make.test | 10 | 0.001214s | 0.001181s | 0.001216s | byte equality observed |
| list_misc.test | 10 | 0.001212s | 0.001154s | 0.001205s | byte equality observed |
| list_mutate.test | 10 | 0.001205s | 0.001198s | 0.001201s | byte equality observed |
| list_nest.test | 10 | 0.001203s | 0.001214s | 0.001174s | byte equality observed |
| list_tie.test | 10 | 0.001183s | 0.001203s | 0.001232s | byte equality observed |
| list_value_at.test | 10 | 0.001180s | 0.001210s | 0.001238s | byte equality observed |
| make_fused.test | 9 | 0.001157s | 0.001189s | 0.001225s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001211s | 0.001164s | 0.001261s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001193s | 0.001189s | 0.001200s | byte equality observed |
| make_list.test | 10 | 0.001210s | 0.001226s | 0.001205s | byte equality observed |
| make_unfused.test | 10 | 0.001197s | 0.001211s | 0.001197s | byte equality observed |
| make_vector.test | 10 | 0.001190s | 0.001205s | 0.001195s | byte equality observed |
| map.test | 10 | 0.001207s | 0.001224s | 0.001206s | byte equality observed |
| map_comparison.test | 10 | 0.001177s | 0.001222s | 0.001175s | byte equality observed |
| map_construction.test | 10 | 0.001193s | 0.001171s | 0.001143s | byte equality observed |
| map_copy.test | 10 | 0.001209s | 0.001174s | 0.001201s | byte equality observed |
| map_misc.test | 10 | 0.001165s | 0.001195s | 0.001186s | byte equality observed |
| map_move.test | 10 | 0.001208s | 0.001215s | 0.001199s | byte equality observed |
| map_mutate.test | 10 | 0.001183s | 0.001219s | 0.001211s | byte equality observed |
| map_tie.test | 10 | 0.001204s | 0.001175s | 0.001197s | byte equality observed |
| move.test | 10 | 0.001176s | 0.001203s | 0.001183s | byte equality observed |
| nil.test | 10 | 0.001197s | 0.001229s | 0.001196s | byte equality observed |
| none.test | 10 | 0.001228s | 0.001246s | 0.001236s | byte equality observed |
| nview.test | 10 | 0.001164s | 0.001216s | 0.001152s | byte equality observed |
| pop_back.test | 10 | 0.001220s | 0.001200s | 0.001248s | byte equality observed |
| pop_front.test | 10 | 0.001216s | 0.001262s | 0.001261s | byte equality observed |
| push_back.test | 10 | 0.001231s | 0.001311s | 0.001279s | byte equality observed |
| push_front.test | 10 | 0.001275s | 0.001258s | 0.001255s | byte equality observed |
| quick.test | 10 | 0.000571s | 0.001144s | 0.001150s | byte equality observed |
| ref_vector.test | 10 | 0.001197s | 0.001195s | 0.001182s | byte equality observed |
| remove.test | 10 | 0.001212s | 0.001244s | 0.001228s | byte equality observed |
| remove_if.test | 9 | 0.001243s | 0.001284s | 0.001234s | byte equality observed |
| repetitive_view.test | 10 | 0.001169s | 0.001171s | 0.001174s | byte equality observed |
| replace.test | 10 | 0.001198s | 0.001226s | 0.001229s | byte equality observed |
| replace_if.test | 10 | 0.001233s | 0.001199s | 0.001268s | byte equality observed |
| reverse.test | 10 | 0.001275s | 0.001260s | 0.001207s | byte equality observed |
| reverse_fold.test | 10 | 0.001254s | 0.001192s | 0.001250s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001240s | 0.001171s | 0.001259s | byte equality observed |
| reverse_view.test | 10 | 0.001255s | 0.001211s | 0.001265s | byte equality observed |
| segmented_find.test | 10 | 0.001191s | 0.001195s | 0.001204s | byte equality observed |
| segmented_find_if.test | 10 | 0.001167s | 0.001186s | 0.001174s | byte equality observed |
| segmented_fold.test | 10 | 0.001189s | 0.001204s | 0.001233s | byte equality observed |
| segmented_for_each.test | 10 | 0.001204s | 0.001154s | 0.001200s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001237s | 0.001204s | 0.001237s | byte equality observed |
| set.test | 10 | 0.001202s | 0.001218s | 0.001236s | byte equality observed |
| single_view.test | 10 | 0.001235s | 0.001209s | 0.001240s | byte equality observed |
| std_array.test | 10 | 0.001223s | 0.001207s | 0.001168s | byte equality observed |
| std_pair.test | 10 | 0.001203s | 0.001229s | 0.001203s | byte equality observed |
| std_tuple.test | 10 | 0.001197s | 0.001181s | 0.001185s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001210s | 0.001145s | 0.001166s | byte equality observed |
| swap.test | 10 | 0.001191s | 0.001211s | 0.001254s | byte equality observed |
| transform.test | 10 | 0.001242s | 0.001238s | 0.001239s | byte equality observed |
| transform_view.test | 9 | 0.001268s | 0.001280s | 0.001254s | byte equality observed |
| tuple_comparison.test | 10 | 0.001174s | 0.001201s | 0.001186s | byte equality observed |
| tuple_construction.test | 10 | 0.001163s | 0.001157s | 0.001266s | byte equality observed |
| tuple_conversion.test | 10 | 0.001179s | 0.001183s | 0.001195s | byte equality observed |
| tuple_copy.test | 10 | 0.001166s | 0.001199s | 0.001185s | byte equality observed |
| tuple_element.test | 10 | 0.001197s | 0.001196s | 0.001179s | byte equality observed |
| tuple_hash.test | 9 | 0.001212s | 0.001200s | 0.001256s | byte equality observed |
| tuple_make.test | 9 | 0.001195s | 0.001262s | 0.001206s | byte equality observed |
| tuple_misc.test | 10 | 0.001218s | 0.001187s | 0.001178s | byte equality observed |
| tuple_mutate.test | 10 | 0.001219s | 0.001189s | 0.001181s | byte equality observed |
| tuple_nest.test | 10 | 0.001231s | 0.001183s | 0.001211s | byte equality observed |
| tuple_tie.test | 10 | 0.001205s | 0.001162s | 0.001185s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001215s | 0.001207s | 0.001221s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001217s | 0.001169s | 0.001223s | byte equality observed |
| unfused.test | 10 | 0.001190s | 0.001166s | 0.001180s | byte equality observed |
| unfused_typed.test | 10 | 0.001191s | 0.001153s | 0.001186s | byte equality observed |
| vector_comparison.test | 10 | 0.001194s | 0.001171s | 0.001169s | byte equality observed |
| vector_construction.test | 10 | 0.001186s | 0.001220s | 0.001177s | byte equality observed |
| vector_conversion.test | 10 | 0.001168s | 0.001225s | 0.001152s | byte equality observed |
| vector_copy.test | 10 | 0.001205s | 0.001193s | 0.001169s | byte equality observed |
| vector_hash.test | 10 | 0.001210s | 0.001218s | 0.001198s | byte equality observed |
| vector_iterator.test | 10 | 0.001212s | 0.001188s | 0.001217s | byte equality observed |
| vector_make.test | 9 | 0.001227s | 0.001254s | 0.001174s | byte equality observed |
| vector_misc.test | 10 | 0.001194s | 0.001227s | 0.001160s | byte equality observed |
| vector_move.test | 10 | 0.001211s | 0.001185s | 0.001204s | byte equality observed |
| vector_mutate.test | 10 | 0.001225s | 0.001197s | 0.001219s | byte equality observed |
| vector_n.test | 10 | 0.001229s | 0.001222s | 0.001215s | byte equality observed |
| vector_nest.test | 10 | 0.001230s | 0.001163s | 0.001178s | byte equality observed |
| vector_tie.test | 10 | 0.001184s | 0.001159s | 0.001220s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001171s | 0.001174s | 0.001180s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001179s | 0.001201s | 0.001178s | byte equality observed |
| vector_value_at.test | 10 | 0.001179s | 0.001231s | 0.001170s | byte equality observed |
| zip.test | 10 | 0.001206s | 0.001193s | 0.001204s | byte equality observed |
| zip2.test | 10 | 0.001206s | 0.001227s | 0.001172s | byte equality observed |
| zip_ignore.test | 10 | 0.001246s | 0.001232s | 0.001173s | byte equality observed |
| zip_view.test | 10 | 0.001227s | 0.001211s | 0.001190s | byte equality observed |
| zip_view2.test | 10 | 0.001175s | 0.001220s | 0.001186s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001153s | 0.001173s | 0.001147s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
