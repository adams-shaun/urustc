# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.469025 | 1.027535 | 1.651558 | 0.001865 | 0.001756 | 0.001778 |
| any.test | RUN | 0.457495 | 0.967329 | 1.548585 | 0.002012 | 0.001796 | 0.001674 |
| clear.test | RUN | 0.347576 | 0.864362 | 1.186091 | 0.001723 | 0.001846 | 0.002056 |
| copy.test | RUN | 0.291740 | 0.646628 | 0.976936 | 0.001721 | 0.002125 | 0.002068 |
| count.test | RUN | 0.325867 | 0.721844 | 1.090173 | 0.002088 | 0.001886 | 0.001912 |
| count_if.test | RUN | 0.303752 | 0.675626 | 1.015996 | 0.001885 | 0.001953 | 0.002065 |
| erase.test | RUN | 0.425338 | 1.182374 | 1.634119 | 0.001783 | 0.002172 | 0.001789 |
| erase_key.test | RUN | 0.423708 | 1.190358 | 1.541003 | 0.001844 | 0.001917 | 0.001786 |
| filter.test | RUN | 0.378605 | 0.965754 | 1.368971 | 0.002146 | 0.002054 | 0.001858 |
| filter_if.test | RUN | 0.428787 | 1.144710 | 1.609845 | 0.002039 | 0.002208 | 0.002149 |
| find.test | RUN | 0.369413 | 0.806540 | 1.246941 | 0.001934 | 0.001966 | 0.001720 |
| find_if.test | RUN | 0.361220 | 0.767458 | 1.163954 | 0.001737 | 0.001807 | 0.001818 |
| fold.test | RUN | 0.384182 | 0.922151 | 1.391770 | 0.001970 | 0.002184 | 0.002066 |
| for_each.test | RUN | 0.346154 | 0.831105 | 1.214615 | 0.001784 | 0.002258 | 0.002097 |
| insert.test | RUN | 0.497750 | 1.467609 | 1.940361 | 0.001899 | 0.002248 | 0.001728 |
| insert_range.test | RUN | 0.495057 | 1.499401 | 1.982774 | 0.001794 | 0.001677 | 0.001695 |
| iter_fold.test | RUN | 0.577566 | 1.436112 | 2.269396 | 0.002080 | 0.002070 | 0.002026 |
| move.test | RUN | 0.295082 | 0.706785 | 1.016818 | 0.002075 | 0.001881 | 0.001872 |
| none.test | RUN | 0.483838 | 1.001065 | 1.611378 | 0.001776 | 0.001913 | 0.001617 |
| pop_back.test | RUN | 0.462471 | 1.287420 | 1.770604 | 0.001892 | 0.002093 | 0.002046 |
| pop_front.test | RUN | 0.392328 | 1.038535 | 1.425568 | 0.002616 | 0.002002 | 0.001852 |
| push_back.test | RUN | 0.498170 | 1.529178 | 1.913388 | 0.002176 | 0.002403 | 0.002210 |
| push_front.test | RUN | 0.432143 | 1.237430 | 1.637580 | 0.002104 | 0.002176 | 0.002211 |
| remove.test | RUN | 0.475279 | 1.403544 | 1.925395 | 0.001904 | 0.002014 | 0.001863 |
| remove_if.test | RUN | 0.421239 | 1.211494 | 1.628584 | 0.002265 | 0.001840 | 0.002088 |
| replace.test | RUN | 0.408335 | 1.127545 | 1.516816 | 0.002106 | 0.002170 | 0.002046 |
| replace_if.test | RUN | 0.418256 | 1.155171 | 1.459125 | 0.002130 | 0.002188 | 0.002104 |
| reverse_fold.test | RUN | 0.658438 | 1.580535 | 2.573192 | 0.002130 | 0.001827 | 0.001708 |
| reverse_iter_fold.test | RUN | 0.676565 | 1.641260 | 2.660672 | 0.002106 | 0.001859 | 0.001621 |
| reverse.test | RUN | 0.406158 | 1.159967 | 1.535551 | 0.001794 | 0.002210 | 0.001715 |
| segmented_for_each.test | RUN | 0.715113 | 2.208455 | 3.092692 | 0.002044 | 0.002218 | 0.001648 |
| segmented_find.test | RUN | 0.447706 | 1.166064 | 1.748656 | 0.001870 | 0.002000 | 0.001392 |
| segmented_find_if.test | RUN | 0.445852 | 1.233029 | 1.777902 | 0.002053 | 0.001802 | 0.001789 |
| segmented_fold.test | RUN | 0.566268 | 1.550257 | 2.161529 | 0.002021 | 0.002125 | 0.002137 |
| transform.test | RUN | 0.450760 | 1.194483 | 1.563393 | 0.002012 | 0.002079 | 0.002152 |
| join.test | RUN | 0.317278 | 0.774542 | 1.138678 | 0.002070 | 0.002087 | 0.002114 |
| zip.test | RUN | 0.554835 | 1.456571 | 2.165293 | 0.002004 | 0.002159 | 0.001993 |
| zip2.test | RUN | 0.548137 | 1.413339 | 2.070753 | 0.001826 | 0.001820 | 0.002051 |
| zip_ignore.test | RUN | 0.408670 | 0.941577 | 1.349094 | 0.001626 | 0.001673 | 0.001991 |
| flatten.test | RUN | 0.385249 | 1.053244 | 1.372028 | 0.001692 | 0.001955 | 0.002102 |
| ticket-5490.test | COMPILE | 0.215027 | 0.452411 | 0.639683 | — | — | — |
| as_deque.test | RUN | 0.393574 | 0.980844 | 1.516417 | 0.002113 | 0.002080 | 0.002144 |
| as_list.test | RUN | 0.442275 | 1.206571 | 1.591511 | 0.001613 | 0.002210 | 0.002136 |
| as_map.test | RUN | 0.429551 | 1.191614 | 1.589384 | 0.001840 | 0.002158 | 0.001690 |
| as_map_assoc.test | RUN | 0.432826 | 1.145942 | 1.554515 | 0.001777 | 0.001818 | 0.002094 |
| as_set.test | RUN | 0.494994 | 1.378793 | 1.850515 | 0.002021 | 0.001948 | 0.001718 |
| as_vector.test | RUN | 0.436684 | 1.228022 | 1.659089 | 0.001896 | 0.001777 | 0.001657 |
| boost_tuple.test | RUN | 0.468859 | 1.252638 | 1.629840 | 0.001856 | 0.001944 | 0.002065 |
| boost_tuple_iterator.test | RUN | 0.307097 | 0.756786 | 1.053995 | 0.001742 | 0.001748 | 0.001743 |
| cons.test | RUN | 0.557653 | 1.374613 | 1.989858 | 0.001829 | 0.001806 | 0.002235 |
| convert_boost_tuple.test | RUN | 0.349798 | 1.034241 | 1.282524 | 0.001861 | 0.002010 | 0.001892 |
| convert_deque.test | RUN | 0.354449 | 1.023885 | 1.262175 | 0.001799 | 0.001790 | 0.001770 |
| convert_list.test | RUN | 0.352758 | 1.087523 | 1.289014 | 0.001796 | 0.001986 | 0.001984 |
| convert_std_pair.test | RUN | 0.366580 | 1.044583 | 1.296155 | 0.002112 | 0.001686 | 0.002104 |
| convert_std_tuple.test | RUN | 0.352922 | 1.019642 | 1.268898 | 0.001726 | 0.001911 | 0.001853 |
| convert_vector.test | RUN | 0.354662 | 1.027861 | 1.285355 | 0.001812 | 0.001886 | 0.002131 |
| filter_view.test | RUN | 0.417762 | 1.107160 | 1.533186 | 0.002004 | 0.002068 | 0.002012 |
| hash.test | RUN | 0.426225 | 1.017553 | 1.493853 | 0.002034 | 0.001930 | 0.001692 |
| io.test | RUN | 0.450937 | 1.374235 | 1.734428 | 0.002082 | 0.002494 | 0.002104 |
| iterator_range.test | RUN | 0.419067 | 1.050560 | 1.402818 | 0.001712 | 0.001941 | 0.001874 |
| joint_view.test | RUN | 0.554039 | 1.740845 | 2.151984 | 0.002208 | 0.001892 | 0.001790 |
| list_comparison.test | RUN | 0.312295 | 0.737735 | 1.121108 | 0.001973 | 0.002071 | 0.001697 |
| list_construction.test | RUN | 0.301600 | 0.734755 | 1.020437 | 0.001894 | 0.001880 | 0.001754 |
| list_copy.test | RUN | 0.450076 | 1.281700 | 1.754005 | 0.001910 | 0.002009 | 0.002130 |
| list_iterator.test | RUN | 0.307652 | 0.711247 | 1.002871 | 0.001966 | 0.001846 | 0.002133 |
| list_hash.test | RUN | 0.412992 | 1.356097 | 1.510097 | 0.001888 | 0.002072 | 0.002026 |
| list_make.test | RUN | 0.322935 | 0.806643 | 1.117268 | 0.001995 | 0.001834 | 0.002042 |
| list_misc.test | RUN | 0.408658 | 0.934850 | 1.362953 | 0.001643 | 0.001898 | 0.002000 |
| list_mutate.test | RUN | 0.290322 | 0.644497 | 0.922331 | 0.001952 | 0.001774 | 0.001920 |
| list_nest.test | RUN | 0.567395 | 1.737569 | 2.455499 | 0.001754 | 0.002026 | 0.002018 |
| list_tie.test | RUN | 0.308014 | 0.760734 | 1.034061 | 0.001832 | 0.002236 | 0.002048 |
| list_value_at.test | RUN | 0.290689 | 0.656858 | 1.039308 | 0.001931 | 0.002119 | 0.002036 |
| deque_comparison.test | RUN | 0.327192 | 0.760504 | 1.039506 | 0.001923 | 0.001909 | 0.002069 |
| deque_construction.test | RUN | 0.314145 | 0.697191 | 1.044067 | 0.002102 | 0.002154 | 0.002052 |
| deque_copy.test | RUN | 0.438505 | 1.203966 | 1.644214 | 0.001583 | 0.001848 | 0.001996 |
| deque_iterator.test | RUN | 0.303197 | 0.769341 | 1.026056 | 0.001839 | 0.002010 | 0.002000 |
| deque_hash.test | RUN | 0.423070 | 1.353165 | 1.535386 | 0.001746 | 0.002078 | 0.002036 |
| deque_is_constructible.test | COMPILE | 0.164008 | 0.326487 | 0.474763 | — | — | — |
| deque_make.test | RUN | 0.316582 | 0.757383 | 1.105382 | 0.001756 | 0.002024 | 0.002036 |
| deque_misc.test | RUN | 0.404612 | 0.946869 | 1.345564 | 0.001734 | 0.001664 | 0.001990 |
| deque_move.test | RUN | 0.315166 | 0.766026 | 1.030573 | 0.001842 | 0.002032 | 0.002022 |
| deque_mutate.test | RUN | 0.285189 | 0.638616 | 0.923203 | 0.001806 | 0.002097 | 0.001827 |
| deque_nest.test | RUN | 0.818438 | 2.729186 | 3.864615 | 0.002130 | 0.001918 | 0.002049 |
| deque_tie.test | RUN | 0.303856 | 0.661434 | 0.987114 | 0.001749 | 0.001704 | 0.001934 |
| deque_value_at.test | RUN | 0.290721 | 0.647100 | 0.955333 | 0.001759 | 0.001660 | 0.001954 |
| front_extended_deque.test | RUN | 0.415807 | 0.987488 | 1.408912 | 0.001869 | 0.002103 | 0.002136 |
| back_extended_deque.test | RUN | 0.417421 | 0.962957 | 1.458417 | 0.001996 | 0.002143 | 0.002136 |
| make_list.test | RUN | 0.330254 | 0.827216 | 1.049852 | 0.001844 | 0.001861 | 0.002097 |
| make_vector.test | RUN | 0.329402 | 0.764068 | 1.064985 | 0.001893 | 0.002172 | 0.001931 |
| map.test | RUN | 0.460521 | 1.164271 | 1.587761 | 0.002026 | 0.002206 | 0.001960 |
| map_comparison.test | RUN | 0.327732 | 0.767759 | 1.073342 | 0.001762 | 0.002131 | 0.002198 |
| map_construction.test | RUN | 0.322998 | 0.732591 | 1.058118 | 0.001860 | 0.001960 | 0.001978 |
| map_copy.test | RUN | 0.384125 | 0.933396 | 1.264498 | 0.001924 | 0.002214 | 0.001964 |
| map_misc.test | RUN | 0.397912 | 0.941080 | 1.302306 | 0.001676 | 0.001855 | 0.001684 |
| map_move.test | RUN | 0.316746 | 0.783426 | 1.067156 | 0.001733 | 0.001976 | 0.001730 |
| map_mutate.test | RUN | 0.290710 | 0.662058 | 0.961246 | 0.001668 | 0.001982 | 0.001907 |
| map_tie.test | RUN | 0.299235 | 0.644103 | 0.947092 | 0.001935 | 0.001984 | 0.001848 |
| nil.test | RUN | 0.202586 | 0.447783 | 0.681362 | 0.001990 | 0.002104 | 0.001976 |
| nview.test | RUN | 0.385808 | 0.926531 | 1.344540 | 0.002086 | 0.002200 | 0.002030 |
| reverse_view.test | RUN | 0.527688 | 1.562456 | 1.996166 | 0.002166 | 0.001758 | 0.002092 |
| segmented_iterator_range.test | RUN | 0.600102 | 1.856722 | 2.429853 | 0.002163 | 0.001852 | 0.001943 |
| set.test | RUN | 0.392652 | 1.022169 | 1.379034 | 0.001904 | 0.002352 | 0.002126 |
| single_view.test | RUN | 0.368027 | 0.942056 | 1.273872 | 0.002139 | 0.001925 | 0.001870 |
| std_pair.test | RUN | 0.446300 | 1.171997 | 1.566007 | 0.001890 | 0.001952 | 0.001630 |
| boost_array.test | RUN | 0.383320 | 0.844541 | 1.241467 | 0.002154 | 0.002035 | 0.001859 |
| array.test | RUN | 0.375168 | 0.827601 | 1.220155 | 0.001986 | 0.002195 | 0.001677 |
| std_array.test | RUN | 0.379326 | 0.836632 | 1.204151 | 0.002024 | 0.001698 | 0.001886 |
| tuple_comparison.test | RUN | 0.335919 | 0.790482 | 1.162949 | 0.001734 | 0.002044 | 0.001255 |
| tuple_construction.test | RUN | 0.335879 | 0.806807 | 1.168899 | 0.001982 | 0.001906 | 0.002036 |
| tuple_conversion.test | RUN | 0.704773 | 2.397244 | 3.517548 | 0.001812 | 0.002022 | 0.001698 |
| tuple_copy.test | RUN | 0.499024 | 1.398226 | 1.952274 | 0.001798 | 0.002259 | 0.001260 |
| tuple_element.test | RUN | 0.314053 | 0.689445 | 1.100810 | 0.001686 | 0.002100 | 0.001902 |
| tuple_make.test | RUN | 0.343736 | 0.830363 | 1.189050 | 0.001959 | 0.001942 | 0.001886 |
| tuple_misc.test | RUN | 0.431738 | 0.992505 | 1.454257 | 0.002163 | 0.001845 | 0.002098 |
| tuple_mutate.test | RUN | 0.301502 | 0.699358 | 1.023195 | 0.001928 | 0.002100 | 0.002080 |
| tuple_nest.test | RUN | 1.146227 | 4.691263 | 6.621667 | 0.001951 | 0.001983 | 0.002050 |
| tuple_hash.test | RUN | 0.452066 | 1.348540 | 1.543962 | 0.002054 | 0.001956 | 0.001861 |
| tuple_tie.test | RUN | 0.321602 | 0.777444 | 1.117082 | 0.001838 | 0.002194 | 0.002017 |
| tuple_traits__maybe_variadic.test | RUN | 0.339883 | 0.899202 | 1.240191 | 0.001810 | 0.001943 | 0.001821 |
| tuple_traits__no_variadic.test | RUN | 0.398983 | 0.918116 | 1.255828 | 0.002036 | 0.002093 | 0.002116 |
| transform_view.test | RUN | 0.514843 | 1.521759 | 1.912032 | 0.002000 | 0.002318 | 0.001627 |
| identity_view.test | RUN | 0.501783 | 1.373932 | 1.871203 | 0.001664 | 0.002032 | 0.001930 |
| vector_comparison.test | RUN | 0.324536 | 0.775337 | 1.104807 | 0.001951 | 0.002190 | 0.002056 |
| vector_construction.test | RUN | 0.315717 | 0.713266 | 1.061151 | 0.001916 | 0.002152 | 0.002064 |
| vector_conversion.test | RUN | 0.818787 | 3.112050 | 4.489414 | 0.002162 | 0.002210 | 0.002012 |
| vector_copy.test | RUN | 0.468140 | 1.364719 | 1.930889 | 0.001792 | 0.002175 | 0.001864 |
| vector_iterator.test | RUN | 0.309378 | 0.786137 | 1.076271 | 0.001920 | 0.002038 | 0.001668 |
| vector_make.test | RUN | 0.333026 | 0.794896 | 1.133069 | 0.001804 | 0.001917 | 0.001878 |
| vector_misc.test | RUN | 0.418690 | 1.036825 | 1.331769 | 0.001809 | 0.001814 | 0.002232 |
| vector_move.test | RUN | 0.318892 | 0.770928 | 1.089276 | 0.001551 | 0.001832 | 0.001885 |
| vector_mutate.test | RUN | 0.283379 | 0.644776 | 0.921606 | 0.001729 | 0.002055 | 0.001594 |
| vector_n.test | RUN | 0.357135 | 0.810393 | 1.247563 | 0.002053 | 0.002170 | 0.002152 |
| vector_nest.test | RUN | 1.196970 | 4.844152 | 6.584009 | 0.002005 | 0.002065 | 0.001844 |
| vector_hash.test | RUN | 0.420802 | 1.334123 | 1.440744 | 0.002084 | 0.002168 | 0.001921 |
| vector_tie.test | RUN | 0.298369 | 0.732073 | 1.073395 | 0.001952 | 0.002159 | 0.002053 |
| vector_traits__maybe_variadic.test | RUN | 0.327852 | 0.868348 | 1.057981 | 0.002058 | 0.002113 | 0.002094 |
| vector_traits__no_variadic.test | RUN | 0.379036 | 0.887893 | 1.094274 | 0.001928 | 0.001922 | 0.002059 |
| vector_value_at.test | RUN | 0.293068 | 0.664595 | 1.011156 | 0.001695 | 0.001966 | 0.001826 |
| zip_view.test | RUN | 0.599716 | 1.542007 | 2.363002 | 0.001670 | 0.001675 | 0.001951 |
| zip_view2.test | RUN | 0.494697 | 1.241182 | 1.846165 | 0.001932 | 0.001516 | 0.001986 |
| zip_view_ignore.test | RUN | 0.445770 | 1.193008 | 1.671541 | 0.001840 | 0.001694 | 0.001777 |
| repetitive_view.test | RUN | 0.769085 | 2.047364 | 3.086127 | 0.002049 | 0.002134 | 0.002119 |
| deduce_sequence.test | RUN | 0.380299 | 0.886809 | 1.281295 | 0.001795 | 0.001996 | 0.002098 |
| adapt_adt_named.test | RUN | 0.439392 | 1.165954 | 1.613094 | 0.001834 | 0.001981 | 0.002124 |
| adapt_adt_named_empty.test | RUN | 0.378048 | 0.950833 | 1.332050 | 0.002038 | 0.001924 | 0.001800 |
| adapt_adt.test | RUN | 0.503272 | 1.604097 | 1.880891 | 0.002020 | 0.002210 | 0.001703 |
| adapt_adt_empty.test | RUN | 0.373339 | 0.990689 | 1.325512 | 0.002003 | 0.002002 | 0.001790 |
| adapt_assoc_adt_named.test | RUN | 0.486913 | 1.250845 | 1.707379 | 0.001806 | 0.002124 | 0.002160 |
| adapt_assoc_adt_named_empty.test | RUN | 0.395166 | 0.945748 | 1.333589 | 0.001968 | 0.002148 | 0.001792 |
| adapt_assoc_adt.test | RUN | 0.500445 | 1.332836 | 1.783663 | 0.001902 | 0.001910 | 0.002138 |
| adapt_assoc_adt_empty.test | RUN | 0.383317 | 0.991756 | 1.331428 | 0.001657 | 0.001920 | 0.002063 |
| adapt_assoc_struct_named.test | RUN | 0.478461 | 1.264043 | 1.671172 | 0.001770 | 0.002026 | 0.002235 |
| adapt_assoc_struct_named_empty.test | RUN | 0.380020 | 0.954073 | 1.309188 | 0.002020 | 0.002108 | 0.001763 |
| adapt_assoc_struct.test | RUN | 0.425870 | 1.163260 | 1.546065 | 0.002068 | 0.001900 | 0.001958 |
| adapt_assoc_struct_empty.test | RUN | 0.367889 | 0.977195 | 1.320896 | 0.001934 | 0.001867 | 0.002010 |
| adapt_assoc_tpl_adt.test | RUN | 0.518943 | 1.405170 | 1.838424 | 0.002029 | 0.001930 | 0.001743 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.385407 | 1.014135 | 1.278586 | 0.002112 | 0.002066 | 0.002116 |
| adapt_assoc_tpl_struct.test | RUN | 0.419756 | 1.148583 | 1.550528 | 0.001994 | 0.001858 | 0.002024 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.379168 | 0.977002 | 1.312192 | 0.001998 | 0.002252 | 0.001982 |
| adapt_struct_named.test | RUN | 0.427310 | 1.182500 | 1.550292 | 0.001940 | 0.002196 | 0.002110 |
| adapt_struct_named_empty.test | RUN | 0.378076 | 0.968740 | 1.302951 | 0.001963 | 0.002204 | 0.001965 |
| adapt_struct.test | RUN | 0.475145 | 1.381969 | 1.766083 | 0.001973 | 0.002023 | 0.002163 |
| adapt_struct_empty.test | RUN | 0.378951 | 0.997099 | 1.291118 | 0.002266 | 0.002204 | 0.002102 |
| adapt_tpl_adt.test | RUN | 0.486016 | 1.529218 | 1.845211 | 0.001924 | 0.001806 | 0.002176 |
| adapt_tpl_adt_empty.test | RUN | 0.382706 | 1.001832 | 1.252606 | 0.001943 | 0.002142 | 0.001848 |
| adapt_tpl_struct.test | RUN | 0.395407 | 1.089464 | 1.467150 | 0.002060 | 0.002019 | 0.001937 |
| adapt_tpl_struct_empty.test | RUN | 0.377371 | 1.027591 | 1.292371 | 0.001884 | 0.002108 | 0.002499 |
| adt_attribute_proxy.test | RUN | 0.434804 | 0.947438 | 1.414579 | 0.001873 | 0.002116 | 0.001994 |
| define_struct.test | RUN | 0.518755 | 1.322850 | 1.784510 | 0.002249 | 0.002192 | 0.002032 |
| define_struct_empty.test | RUN | 0.467813 | 1.123589 | 1.529320 | 0.002020 | 0.001930 | 0.001858 |
| define_struct_move.test | RUN | 0.288065 | 0.638529 | 0.939407 | 0.001909 | 0.002109 | 0.002113 |
| define_struct_inline.test | RUN | 0.547097 | 1.609925 | 2.052511 | 0.001954 | 0.001974 | 0.002114 |
| define_struct_inline_empty.test | RUN | 0.450482 | 1.096659 | 1.510810 | 0.001788 | 0.001940 | 0.001959 |
| define_struct_inline_move.test | RUN | 0.298745 | 0.646594 | 0.941790 | 0.001832 | 0.001851 | 0.001800 |
| define_assoc_struct.test | RUN | 0.490928 | 1.302561 | 1.755242 | 0.002044 | 0.002106 | 0.002014 |
| define_assoc_struct_empty.test | RUN | 0.448018 | 1.104642 | 1.497495 | 0.001898 | 0.002174 | 0.001871 |
| define_assoc_struct_move.test | RUN | 0.288418 | 0.608008 | 0.931990 | 0.001876 | 0.002103 | 0.002071 |
| define_tpl_struct.test | RUN | 0.493946 | 1.260031 | 1.727685 | 0.002168 | 0.001940 | 0.002050 |
| define_tpl_struct_empty.test | RUN | 0.462013 | 1.119427 | 1.496473 | 0.002115 | 0.002130 | 0.002128 |
| define_tpl_struct_move.test | RUN | 0.304867 | 0.647679 | 0.882621 | 0.001950 | 0.001893 | 0.001862 |
| define_tpl_struct_inline.test | RUN | 0.530884 | 1.504430 | 1.882672 | 0.001769 | 0.001975 | 0.002088 |
| define_tpl_struct_inline_empty.test | RUN | 0.447653 | 1.154262 | 1.471875 | 0.001820 | 0.002114 | 0.002096 |
| define_tpl_struct_inline_move.test | RUN | 0.300075 | 0.612249 | 0.955976 | 0.002211 | 0.002170 | 0.001898 |
| define_assoc_tpl_struct.test | RUN | 0.511933 | 1.283062 | 1.765051 | 0.002067 | 0.002173 | 0.002054 |
| define_assoc_tpl_struct_empty.test | RUN | 0.466082 | 1.127222 | 1.535778 | 0.002112 | 0.002174 | 0.001702 |
| define_assoc_tpl_struct_move.test | RUN | 0.296868 | 0.633955 | 0.883235 | 0.001838 | 0.001904 | 0.002096 |
| std_tuple.test | RUN | 0.306229 | 0.729496 | 1.034696 | 0.001670 | 0.002019 | 0.001695 |
| std_tuple_iterator.test | RUN | 0.308871 | 0.763532 | 1.036418 | 0.001765 | 0.001936 | 0.001924 |
| ref_vector.test | RUN | 0.344487 | 0.760933 | 1.098123 | 0.002010 | 0.002020 | 0.002107 |
| flatten_view.test | RUN | 0.371334 | 0.941092 | 1.302753 | 0.002084 | 0.001932 | 0.001897 |
| github-159.test | COMPILE | 0.158727 | 0.355445 | 0.507234 | — | — | — |
| github-176.test | RUN | 0.341811 | 0.824140 | 1.112491 | 0.002039 | 0.001917 | 0.001942 |
| size.test | COMPILE | 0.297767 | 0.611608 | 0.852618 | — | — | — |
| fused.test | RUN | 0.414567 | 0.914341 | 1.314199 | 0.001936 | 0.002263 | 0.002048 |
| fused_function_object.test | RUN | 0.314638 | 0.712942 | 1.008916 | 0.001914 | 0.001939 | 0.002080 |
| fused_procedure.test | RUN | 0.389885 | 0.851519 | 1.239668 | 0.001835 | 0.002098 | 0.001826 |
| unfused.test | RUN | 0.315554 | 0.711102 | 1.017785 | 0.001978 | 0.001955 | 0.001676 |
| unfused_typed.test | RUN | 0.323273 | 0.744596 | 1.070838 | 0.001868 | 0.001978 | 0.001971 |
| make_fused.test | RUN | 0.415886 | 0.917152 | 1.364313 | 0.001988 | 0.001866 | 0.002040 |
| make_fused_function_object.test | RUN | 0.307493 | 0.704865 | 0.982595 | 0.001554 | 0.002020 | 0.001953 |
| make_fused_procedure.test | RUN | 0.411733 | 0.857556 | 1.181560 | 0.002018 | 0.002204 | 0.001872 |
| make_unfused.test | RUN | 0.317953 | 0.721955 | 0.993350 | 0.002159 | 0.001986 | 0.002018 |
| invoke.test | RUN | 0.759621 | 2.452489 | 3.367549 | 0.001728 | 0.001988 | 0.002114 |
| invoke_function_object.test | RUN | 0.379146 | 0.897607 | 1.284370 | 0.002118 | 0.002114 | 0.002138 |
| invoke_procedure.test | RUN | 0.626270 | 1.814198 | 2.608332 | 0.001878 | 0.002162 | 0.002060 |
| swap.test | RUN | 0.477545 | 1.155260 | 1.577378 | 0.001678 | 0.002070 | 0.002109 |
| is_sequence.test | COMPILE | 0.077462 | 0.169014 | 0.201795 | — | — | — |
| is_view.test | COMPILE | 0.075101 | 0.165136 | 0.209499 | — | — | — |
| pair_deque.test | COMPILE | 0.170166 | 0.381560 | 0.471927 | — | — | — |
| pair_list.test | COMPILE | 0.162253 | 0.357655 | 0.470153 | — | — | — |
| pair_map.test | COMPILE | 0.177866 | 0.367030 | 0.495813 | — | — | — |
| pair_set.test | COMPILE | 0.174371 | 0.369999 | 0.475222 | — | — | — |
| pair_vector.test | COMPILE | 0.178391 | 0.364304 | 0.489144 | — | — | — |
| pair_nest.test | COMPILE | 0.073346 | 0.145660 | 0.201711 | — | — | — |
| index_sequence.test | COMPILE | 0.060094 | 0.108044 | 0.137514 | — | — | — |
| and.test | COMPILE | 0.045712 | 0.081160 | 0.094829 | — | — | — |
| tag_of.test | COMPILE | 0.075984 | 0.157909 | 0.184795 | — | — | — |
| unused.test | COMPILE | 0.043223 | 0.103398 | 0.110727 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.079215 | 0.156890 | 0.182169 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.071095 | 0.134858 | 0.123742 | — | — | — |
| quick.test | RUN | 0.196793 | 0.455757 | 0.580837 | 0.000816 | 0.001409 | 0.001367 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.993×, 0.995× | 0.993× |
| clang | 1.008× | 1.009×, 1.008× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001278s | 0.001254s | 0.001230s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001256s | 0.001300s | 0.001206s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001277s | 0.001249s | 0.001212s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001303s | 0.001244s | 0.001237s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001247s | 0.001241s | 0.001315s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001260s | 0.001297s | 0.001288s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001245s | 0.001282s | 0.001242s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001235s | 0.001284s | 0.001251s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001299s | 0.001275s | 0.001275s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001242s | 0.001302s | 0.001277s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001226s | 0.001284s | 0.001324s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001253s | 0.001297s | 0.001283s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001245s | 0.001268s | 0.001300s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001293s | 0.001219s | 0.001244s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001331s | 0.001235s | 0.001272s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001310s | 0.001247s | 0.001310s | byte equality observed |
| adapt_struct.test | 10 | 0.001258s | 0.001243s | 0.001310s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001250s | 0.001266s | 0.001332s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001255s | 0.001249s | 0.001231s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001248s | 0.001283s | 0.001283s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001321s | 0.001220s | 0.001302s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001267s | 0.001216s | 0.001285s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001286s | 0.001223s | 0.001288s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001242s | 0.001251s | 0.001267s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001223s | 0.001234s | 0.001230s | byte equality observed |
| all.test | 10 | 0.001240s | 0.001260s | 0.001261s | byte equality observed |
| any.test | 10 | 0.001205s | 0.001217s | 0.001258s | byte equality observed |
| array.test | 10 | 0.001227s | 0.001217s | 0.001237s | byte equality observed |
| as_deque.test | 10 | 0.001209s | 0.001182s | 0.001230s | byte equality observed |
| as_list.test | 10 | 0.001264s | 0.001236s | 0.001274s | byte equality observed |
| as_map.test | 10 | 0.001245s | 0.001208s | 0.001332s | byte equality observed |
| as_map_assoc.test | 10 | 0.001282s | 0.001221s | 0.001318s | byte equality observed |
| as_set.test | 10 | 0.001304s | 0.001300s | 0.001250s | byte equality observed |
| as_vector.test | 10 | 0.001265s | 0.001307s | 0.001230s | byte equality observed |
| back_extended_deque.test | 10 | 0.001235s | 0.001184s | 0.001225s | byte equality observed |
| boost_array.test | 10 | 0.001253s | 0.001236s | 0.001194s | byte equality observed |
| boost_tuple.test | 10 | 0.001246s | 0.001217s | 0.001248s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001261s | 0.001173s | 0.001216s | byte equality observed |
| clear.test | 10 | 0.001234s | 0.001224s | 0.001245s | byte equality observed |
| cons.test | 10 | 0.001231s | 0.001214s | 0.001271s | byte equality observed |
| convert_boost_tuple.test | 8 | 0.001227s | 0.001281s | 0.001333s | byte equality observed |
| convert_deque.test | 10 | 0.001225s | 0.001245s | 0.001267s | byte equality observed |
| convert_list.test | 10 | 0.001224s | 0.001202s | 0.001249s | byte equality observed |
| convert_std_pair.test | 10 | 0.001224s | 0.001234s | 0.001224s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001203s | 0.001223s | 0.001228s | byte equality observed |
| convert_vector.test | 10 | 0.001269s | 0.001270s | 0.001217s | byte equality observed |
| copy.test | 10 | 0.001230s | 0.001235s | 0.001216s | byte equality observed |
| count.test | 10 | 0.001225s | 0.001223s | 0.001274s | byte equality observed |
| count_if.test | 10 | 0.001228s | 0.001245s | 0.001286s | byte equality observed |
| deduce_sequence.test | 10 | 0.001238s | 0.001255s | 0.001281s | byte equality observed |
| define_assoc_struct.test | 9 | 0.001272s | 0.001260s | 0.001272s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001246s | 0.001263s | 0.001233s | byte equality observed |
| define_assoc_struct_move.test | 9 | 0.001261s | 0.001230s | 0.001268s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001264s | 0.001277s | 0.001244s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001245s | 0.001334s | 0.001289s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001262s | 0.001216s | 0.001237s | byte equality observed |
| define_struct.test | 10 | 0.001244s | 0.001236s | 0.001261s | byte equality observed |
| define_struct_empty.test | 10 | 0.001298s | 0.001287s | 0.001278s | byte equality observed |
| define_struct_inline.test | 10 | 0.001307s | 0.001239s | 0.001282s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001280s | 0.001241s | 0.001230s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001228s | 0.001251s | 0.001275s | byte equality observed |
| define_struct_move.test | 10 | 0.001214s | 0.001192s | 0.001306s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001255s | 0.001200s | 0.001234s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001269s | 0.001245s | 0.001296s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001265s | 0.001254s | 0.001312s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001245s | 0.001269s | 0.001269s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001230s | 0.001174s | 0.001246s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001193s | 0.001164s | 0.001245s | byte equality observed |
| deque_comparison.test | 10 | 0.001183s | 0.001190s | 0.001229s | byte equality observed |
| deque_construction.test | 10 | 0.001249s | 0.001237s | 0.001254s | byte equality observed |
| deque_copy.test | 10 | 0.001250s | 0.001244s | 0.001201s | byte equality observed |
| deque_hash.test | 9 | 0.001259s | 0.001268s | 0.001269s | byte equality observed |
| deque_iterator.test | 9 | 0.001229s | 0.001213s | 0.001219s | byte equality observed |
| deque_make.test | 10 | 0.001218s | 0.001203s | 0.001235s | byte equality observed |
| deque_misc.test | 10 | 0.001256s | 0.001229s | 0.001209s | byte equality observed |
| deque_move.test | 10 | 0.001229s | 0.001206s | 0.001239s | byte equality observed |
| deque_mutate.test | 10 | 0.001208s | 0.001202s | 0.001204s | byte equality observed |
| deque_nest.test | 10 | 0.001218s | 0.001220s | 0.001260s | byte equality observed |
| deque_tie.test | 10 | 0.001236s | 0.001184s | 0.001269s | byte equality observed |
| deque_value_at.test | 10 | 0.001251s | 0.001175s | 0.001217s | byte equality observed |
| erase.test | 10 | 0.001235s | 0.001220s | 0.001257s | byte equality observed |
| erase_key.test | 10 | 0.001255s | 0.001214s | 0.001256s | byte equality observed |
| filter.test | 10 | 0.001254s | 0.001254s | 0.001279s | byte equality observed |
| filter_if.test | 10 | 0.001261s | 0.001279s | 0.001238s | byte equality observed |
| filter_view.test | 10 | 0.001265s | 0.001255s | 0.001246s | byte equality observed |
| find.test | 10 | 0.001273s | 0.001306s | 0.001289s | byte equality observed |
| find_if.test | 10 | 0.001264s | 0.001299s | 0.001293s | byte equality observed |
| flatten.test | 10 | 0.001244s | 0.001288s | 0.001264s | byte equality observed |
| flatten_view.test | 10 | 0.001264s | 0.001240s | 0.001270s | byte equality observed |
| fold.test | 10 | 0.001235s | 0.001286s | 0.001272s | byte equality observed |
| for_each.test | 10 | 0.001247s | 0.001290s | 0.001311s | byte equality observed |
| front_extended_deque.test | 10 | 0.001250s | 0.001215s | 0.001274s | byte equality observed |
| fused.test | 10 | 0.001251s | 0.001217s | 0.001250s | byte equality observed |
| fused_function_object.test | 10 | 0.001264s | 0.001217s | 0.001245s | byte equality observed |
| fused_procedure.test | 10 | 0.001203s | 0.001246s | 0.001227s | byte equality observed |
| github-176.test | 10 | 0.001218s | 0.001230s | 0.001204s | byte equality observed |
| hash.test | 10 | 0.001241s | 0.001181s | 0.001181s | byte equality observed |
| identity_view.test | 10 | 0.001303s | 0.001272s | 0.001308s | byte equality observed |
| insert.test | 10 | 0.001311s | 0.001276s | 0.001259s | byte equality observed |
| insert_range.test | 10 | 0.001259s | 0.001299s | 0.001250s | byte equality observed |
| invoke.test | 10 | 0.001213s | 0.001206s | 0.001234s | byte equality observed |
| invoke_function_object.test | 10 | 0.001231s | 0.001221s | 0.001196s | byte equality observed |
| invoke_procedure.test | 10 | 0.001233s | 0.001195s | 0.001273s | byte equality observed |
| io.test | 10 | 0.001393s | 0.001391s | 0.001404s | byte equality observed |
| iter_fold.test | 10 | 0.001266s | 0.001215s | 0.001270s | byte equality observed |
| iterator_range.test | 10 | 0.001290s | 0.001247s | 0.001315s | byte equality observed |
| join.test | 10 | 0.001209s | 0.001224s | 0.001277s | byte equality observed |
| joint_view.test | 10 | 0.001272s | 0.001295s | 0.001272s | byte equality observed |
| list_comparison.test | 10 | 0.001221s | 0.001212s | 0.001247s | byte equality observed |
| list_construction.test | 10 | 0.001194s | 0.001286s | 0.001207s | byte equality observed |
| list_copy.test | 10 | 0.001218s | 0.001246s | 0.001216s | byte equality observed |
| list_hash.test | 10 | 0.001238s | 0.001206s | 0.001250s | byte equality observed |
| list_iterator.test | 10 | 0.001211s | 0.001234s | 0.001249s | byte equality observed |
| list_make.test | 10 | 0.001252s | 0.001194s | 0.001245s | byte equality observed |
| list_misc.test | 10 | 0.001254s | 0.001191s | 0.001301s | byte equality observed |
| list_mutate.test | 10 | 0.001243s | 0.001252s | 0.001247s | byte equality observed |
| list_nest.test | 10 | 0.001270s | 0.001218s | 0.001245s | byte equality observed |
| list_tie.test | 7 | 0.001223s | 0.001202s | 0.001205s | byte equality observed |
| list_value_at.test | 9 | 0.001275s | 0.001299s | 0.001309s | byte equality observed |
| make_fused.test | 10 | 0.001249s | 0.001238s | 0.001309s | byte equality observed |
| make_fused_function_object.test | 8 | 0.001250s | 0.001192s | 0.001310s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001247s | 0.001233s | 0.001235s | byte equality observed |
| make_list.test | 10 | 0.001212s | 0.001208s | 0.001230s | byte equality observed |
| make_unfused.test | 10 | 0.001239s | 0.001220s | 0.001190s | byte equality observed |
| make_vector.test | 10 | 0.001236s | 0.001239s | 0.001188s | byte equality observed |
| map.test | 10 | 0.001234s | 0.001279s | 0.001254s | byte equality observed |
| map_comparison.test | 10 | 0.001225s | 0.001185s | 0.001222s | byte equality observed |
| map_construction.test | 10 | 0.001254s | 0.001250s | 0.001205s | byte equality observed |
| map_copy.test | 10 | 0.001272s | 0.001245s | 0.001235s | byte equality observed |
| map_misc.test | 9 | 0.001221s | 0.001243s | 0.001199s | byte equality observed |
| map_move.test | 9 | 0.001214s | 0.001240s | 0.001250s | byte equality observed |
| map_mutate.test | 10 | 0.001241s | 0.001205s | 0.001263s | byte equality observed |
| map_tie.test | 10 | 0.001202s | 0.001202s | 0.001278s | byte equality observed |
| move.test | 9 | 0.001228s | 0.001216s | 0.001295s | byte equality observed |
| nil.test | 10 | 0.001243s | 0.001266s | 0.001237s | byte equality observed |
| none.test | 10 | 0.001204s | 0.001225s | 0.001289s | byte equality observed |
| nview.test | 10 | 0.001201s | 0.001235s | 0.001286s | byte equality observed |
| pop_back.test | 10 | 0.001279s | 0.001226s | 0.001284s | byte equality observed |
| pop_front.test | 10 | 0.001303s | 0.001192s | 0.001306s | byte equality observed |
| push_back.test | 10 | 0.001292s | 0.001277s | 0.001300s | byte equality observed |
| push_front.test | 10 | 0.001301s | 0.001242s | 0.001255s | byte equality observed |
| quick.test | 10 | 0.000583s | 0.001228s | 0.001197s | byte equality observed |
| ref_vector.test | 10 | 0.001241s | 0.001201s | 0.001189s | byte equality observed |
| remove.test | 10 | 0.001255s | 0.001325s | 0.001301s | byte equality observed |
| remove_if.test | 10 | 0.001262s | 0.001250s | 0.001280s | byte equality observed |
| repetitive_view.test | 10 | 0.001215s | 0.001275s | 0.001306s | byte equality observed |
| replace.test | 10 | 0.001216s | 0.001230s | 0.001240s | byte equality observed |
| replace_if.test | 10 | 0.001251s | 0.001311s | 0.001275s | byte equality observed |
| reverse.test | 10 | 0.001264s | 0.001245s | 0.001284s | byte equality observed |
| reverse_fold.test | 10 | 0.001298s | 0.001229s | 0.001301s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001323s | 0.001272s | 0.001280s | byte equality observed |
| reverse_view.test | 10 | 0.001251s | 0.001232s | 0.001254s | byte equality observed |
| segmented_find.test | 10 | 0.001248s | 0.001184s | 0.001237s | byte equality observed |
| segmented_find_if.test | 10 | 0.001235s | 0.001299s | 0.001285s | byte equality observed |
| segmented_fold.test | 10 | 0.001245s | 0.001239s | 0.001253s | byte equality observed |
| segmented_for_each.test | 10 | 0.001294s | 0.001210s | 0.001286s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001278s | 0.001270s | 0.001313s | byte equality observed |
| set.test | 10 | 0.001310s | 0.001275s | 0.001278s | byte equality observed |
| single_view.test | 10 | 0.001292s | 0.001229s | 0.001299s | byte equality observed |
| std_array.test | 10 | 0.001214s | 0.001300s | 0.001203s | byte equality observed |
| std_pair.test | 10 | 0.001235s | 0.001209s | 0.001252s | byte equality observed |
| std_tuple.test | 10 | 0.001230s | 0.001270s | 0.001210s | byte equality observed |
| std_tuple_iterator.test | 9 | 0.001233s | 0.001189s | 0.001253s | byte equality observed |
| swap.test | 10 | 0.001254s | 0.001252s | 0.001219s | byte equality observed |
| transform.test | 10 | 0.001266s | 0.001218s | 0.001233s | byte equality observed |
| transform_view.test | 10 | 0.001290s | 0.001258s | 0.001278s | byte equality observed |
| tuple_comparison.test | 10 | 0.001269s | 0.001179s | 0.001222s | byte equality observed |
| tuple_construction.test | 10 | 0.001241s | 0.001241s | 0.001201s | byte equality observed |
| tuple_conversion.test | 10 | 0.001230s | 0.001238s | 0.001276s | byte equality observed |
| tuple_copy.test | 10 | 0.001225s | 0.001249s | 0.001247s | byte equality observed |
| tuple_element.test | 10 | 0.001199s | 0.001229s | 0.001277s | byte equality observed |
| tuple_hash.test | 10 | 0.001220s | 0.001205s | 0.001232s | byte equality observed |
| tuple_make.test | 10 | 0.001230s | 0.001245s | 0.001217s | byte equality observed |
| tuple_misc.test | 10 | 0.001292s | 0.001197s | 0.001267s | byte equality observed |
| tuple_mutate.test | 10 | 0.001219s | 0.001196s | 0.001228s | byte equality observed |
| tuple_nest.test | 10 | 0.001233s | 0.001214s | 0.001213s | byte equality observed |
| tuple_tie.test | 10 | 0.001234s | 0.001270s | 0.001237s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001259s | 0.001219s | 0.001256s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001200s | 0.001256s | 0.001208s | byte equality observed |
| unfused.test | 10 | 0.001231s | 0.001208s | 0.001212s | byte equality observed |
| unfused_typed.test | 10 | 0.001219s | 0.001243s | 0.001247s | byte equality observed |
| vector_comparison.test | 10 | 0.001206s | 0.001285s | 0.001261s | byte equality observed |
| vector_construction.test | 10 | 0.001209s | 0.001255s | 0.001250s | byte equality observed |
| vector_conversion.test | 10 | 0.001262s | 0.001236s | 0.001243s | byte equality observed |
| vector_copy.test | 10 | 0.001259s | 0.001173s | 0.001228s | byte equality observed |
| vector_hash.test | 10 | 0.001233s | 0.001201s | 0.001213s | byte equality observed |
| vector_iterator.test | 10 | 0.001251s | 0.001219s | 0.001206s | byte equality observed |
| vector_make.test | 10 | 0.001226s | 0.001230s | 0.001232s | byte equality observed |
| vector_misc.test | 8 | 0.001272s | 0.001184s | 0.001236s | byte equality observed |
| vector_move.test | 10 | 0.001234s | 0.001235s | 0.001267s | byte equality observed |
| vector_mutate.test | 10 | 0.001240s | 0.001209s | 0.001332s | byte equality observed |
| vector_n.test | 10 | 0.001237s | 0.001237s | 0.001266s | byte equality observed |
| vector_nest.test | 10 | 0.001230s | 0.001223s | 0.001325s | byte equality observed |
| vector_tie.test | 10 | 0.001225s | 0.001201s | 0.001295s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001245s | 0.001200s | 0.001223s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001275s | 0.001234s | 0.001303s | byte equality observed |
| vector_value_at.test | 10 | 0.001224s | 0.001211s | 0.001248s | byte equality observed |
| zip.test | 10 | 0.001228s | 0.001225s | 0.001220s | byte equality observed |
| zip2.test | 10 | 0.001243s | 0.001190s | 0.001247s | byte equality observed |
| zip_ignore.test | 10 | 0.001232s | 0.001210s | 0.001218s | byte equality observed |
| zip_view.test | 10 | 0.001238s | 0.001244s | 0.001258s | byte equality observed |
| zip_view2.test | 10 | 0.001207s | 0.001237s | 0.001265s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001224s | 0.001267s | 0.001260s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
