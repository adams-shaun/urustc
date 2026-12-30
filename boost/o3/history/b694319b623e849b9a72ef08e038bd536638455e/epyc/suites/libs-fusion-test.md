# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.492235 | 0.963337 | 1.257204 | 0.002064 | 0.002112 | 0.002088 |
| any.test | RUN | 0.475057 | 0.923354 | 1.174335 | 0.002340 | 0.002173 | 0.002047 |
| clear.test | RUN | 0.346767 | 0.825023 | 0.911920 | 0.001963 | 0.002316 | 0.002220 |
| copy.test | RUN | 0.294173 | 0.623513 | 0.767271 | 0.002198 | 0.002346 | 0.001644 |
| count.test | RUN | 0.326279 | 0.692532 | 0.860922 | 0.002509 | 0.002254 | 0.002388 |
| count_if.test | RUN | 0.306938 | 0.622329 | 0.789472 | 0.002491 | 0.002170 | 0.002122 |
| erase.test | RUN | 0.446905 | 1.179616 | 1.258167 | 0.002154 | 0.002544 | 0.002343 |
| erase_key.test | RUN | 0.420432 | 1.168576 | 1.185919 | 0.002282 | 0.002362 | 0.002373 |
| filter.test | RUN | 0.378663 | 0.926316 | 1.069762 | 0.002640 | 0.002540 | 0.002194 |
| filter_if.test | RUN | 0.421581 | 1.096537 | 1.283206 | 0.002269 | 0.002464 | 0.002194 |
| find.test | RUN | 0.365953 | 0.745519 | 0.932942 | 0.002194 | 0.002135 | 0.001718 |
| find_if.test | RUN | 0.351723 | 0.693207 | 0.930441 | 0.002310 | 0.002262 | 0.002146 |
| fold.test | RUN | 0.390292 | 0.871272 | 1.096211 | 0.002582 | 0.002232 | 0.002037 |
| for_each.test | RUN | 0.348345 | 0.771112 | 0.943721 | 0.001890 | 0.002576 | 0.002359 |
| insert.test | RUN | 0.484595 | 1.430149 | 1.525649 | 0.002486 | 0.002063 | 0.002379 |
| insert_range.test | RUN | 0.490387 | 1.420829 | 1.518100 | 0.001922 | 0.002427 | 0.001518 |
| iter_fold.test | RUN | 0.589584 | 1.407901 | 1.832389 | 0.002556 | 0.002672 | 0.002365 |
| move.test | RUN | 0.289698 | 0.681186 | 0.799852 | 0.002540 | 0.001905 | 0.002091 |
| none.test | RUN | 0.479885 | 0.937929 | 1.203808 | 0.001924 | 0.002248 | 0.002050 |
| pop_back.test | RUN | 0.460148 | 1.220124 | 1.369054 | 0.002368 | 0.002418 | 0.001838 |
| pop_front.test | RUN | 0.408491 | 0.982265 | 1.105405 | 0.002274 | 0.001946 | 0.001832 |
| push_back.test | RUN | 0.484595 | 1.416874 | 1.471144 | 0.002463 | 0.002638 | 0.002294 |
| push_front.test | RUN | 0.435374 | 1.167793 | 1.273802 | 0.002044 | 0.002572 | 0.002082 |
| remove.test | RUN | 0.488026 | 1.330769 | 1.537603 | 0.002247 | 0.002220 | 0.002269 |
| remove_if.test | RUN | 0.433586 | 1.170096 | 1.262233 | 0.002474 | 0.001864 | 0.002108 |
| replace.test | RUN | 0.398162 | 1.076234 | 1.175687 | 0.002090 | 0.002722 | 0.002344 |
| replace_if.test | RUN | 0.400193 | 1.042390 | 1.168353 | 0.002446 | 0.002496 | 0.002282 |
| reverse_fold.test | RUN | 0.628347 | 1.450621 | 2.072211 | 0.002041 | 0.002060 | 0.001837 |
| reverse_iter_fold.test | RUN | 0.653334 | 1.492028 | 2.147879 | 0.003141 | 0.002074 | 0.001886 |
| reverse.test | RUN | 0.407519 | 1.031650 | 1.167880 | 0.002902 | 0.002344 | 0.002398 |
| segmented_for_each.test | RUN | 0.707177 | 2.024514 | 2.421045 | 0.002070 | 0.002220 | 0.002112 |
| segmented_find.test | RUN | 0.435587 | 1.085161 | 1.381556 | 0.001888 | 0.002425 | 0.001521 |
| segmented_find_if.test | RUN | 0.436766 | 1.052930 | 1.388488 | 0.002498 | 0.002145 | 0.002156 |
| segmented_fold.test | RUN | 0.540094 | 1.411797 | 1.740363 | 0.002449 | 0.002571 | 0.002413 |
| transform.test | RUN | 0.428739 | 1.131658 | 1.274254 | 0.002252 | 0.002395 | 0.002506 |
| join.test | RUN | 0.319464 | 0.690594 | 0.890333 | 0.002275 | 0.002270 | 0.002144 |
| zip.test | RUN | 0.570376 | 1.378275 | 1.727254 | 0.002565 | 0.002392 | 0.002496 |
| zip2.test | RUN | 0.563369 | 1.272020 | 1.615199 | 0.002622 | 0.002366 | 0.002002 |
| zip_ignore.test | RUN | 0.412357 | 0.923396 | 1.109104 | 0.002198 | 0.002140 | 0.001413 |
| flatten.test | RUN | 0.382938 | 1.030090 | 1.081036 | 0.002284 | 0.002564 | 0.002140 |
| ticket-5490.test | COMPILE | 0.213145 | 0.443459 | 0.532674 | — | — | — |
| as_deque.test | RUN | 0.392876 | 0.993300 | 1.138258 | 0.002179 | 0.002218 | 0.001886 |
| as_list.test | RUN | 0.431408 | 1.184775 | 1.254128 | 0.001868 | 0.002338 | 0.002248 |
| as_map.test | RUN | 0.417961 | 1.123221 | 1.284508 | 0.002498 | 0.002244 | 0.002184 |
| as_map_assoc.test | RUN | 0.424188 | 1.070015 | 1.198956 | 0.002234 | 0.002139 | 0.002027 |
| as_set.test | RUN | 0.494824 | 1.323602 | 1.493780 | 0.002144 | 0.002641 | 0.001944 |
| as_vector.test | RUN | 0.425923 | 1.204043 | 1.311182 | 0.001980 | 0.002009 | 0.001840 |
| boost_tuple.test | RUN | 0.428056 | 1.111741 | 1.235824 | 0.002004 | 0.002371 | 0.002110 |
| boost_tuple_iterator.test | RUN | 0.295766 | 0.659569 | 0.790848 | 0.001944 | 0.001907 | 0.002056 |
| cons.test | RUN | 0.545687 | 1.270892 | 1.524647 | 0.002562 | 0.002322 | 0.002067 |
| convert_boost_tuple.test | RUN | 0.344395 | 0.976558 | 1.018109 | 0.002382 | 0.002578 | 0.001731 |
| convert_deque.test | RUN | 0.342575 | 0.964239 | 1.005538 | 0.001962 | 0.002116 | 0.001554 |
| convert_list.test | RUN | 0.337849 | 1.016534 | 1.020213 | 0.001940 | 0.002102 | 0.001937 |
| convert_std_pair.test | RUN | 0.367005 | 0.990105 | 1.014842 | 0.002244 | 0.002160 | 0.001858 |
| convert_std_tuple.test | RUN | 0.351046 | 0.980038 | 1.005542 | 0.001600 | 0.002126 | 0.001879 |
| convert_vector.test | RUN | 0.350335 | 0.994802 | 1.014599 | 0.002200 | 0.002630 | 0.001910 |
| filter_view.test | RUN | 0.425487 | 1.036017 | 1.194603 | 0.002319 | 0.002254 | 0.002115 |
| hash.test | RUN | 0.407014 | 0.921922 | 1.110577 | 0.002506 | 0.002532 | 0.002209 |
| io.test | RUN | 0.441496 | 1.303047 | 1.342070 | 0.002337 | 0.002524 | 0.002176 |
| iterator_range.test | RUN | 0.384585 | 1.000344 | 1.143697 | 0.001918 | 0.002799 | 0.002490 |
| joint_view.test | RUN | 0.506087 | 1.634176 | 1.646549 | 0.002446 | 0.002314 | 0.001967 |
| list_comparison.test | RUN | 0.290020 | 0.663948 | 0.819710 | 0.002192 | 0.001848 | 0.001816 |
| list_construction.test | RUN | 0.284443 | 0.668912 | 0.785315 | 0.002192 | 0.002246 | 0.001871 |
| list_copy.test | RUN | 0.430779 | 1.199899 | 1.398500 | 0.001982 | 0.002048 | 0.002088 |
| list_iterator.test | RUN | 0.305250 | 0.638248 | 0.798411 | 0.002235 | 0.002207 | 0.002277 |
| list_hash.test | RUN | 0.405974 | 1.285117 | 1.142539 | 0.002218 | 0.002110 | 0.002108 |
| list_make.test | RUN | 0.316606 | 0.720062 | 0.891377 | 0.002292 | 0.002012 | 0.001621 |
| list_misc.test | RUN | 0.399066 | 0.865523 | 1.074850 | 0.002250 | 0.002326 | 0.001932 |
| list_mutate.test | RUN | 0.281447 | 0.593029 | 0.728560 | 0.002658 | 0.002322 | 0.001792 |
| list_nest.test | RUN | 0.531103 | 1.629304 | 1.936575 | 0.002199 | 0.002528 | 0.002064 |
| list_tie.test | RUN | 0.307803 | 0.703704 | 0.837786 | 0.002104 | 0.002399 | 0.002160 |
| list_value_at.test | RUN | 0.285789 | 0.613728 | 0.737801 | 0.002230 | 0.002338 | 0.002110 |
| deque_comparison.test | RUN | 0.301140 | 0.705010 | 0.789096 | 0.002040 | 0.002304 | 0.002261 |
| deque_construction.test | RUN | 0.307051 | 0.674210 | 0.845135 | 0.002018 | 0.002416 | 0.002038 |
| deque_copy.test | RUN | 0.404838 | 1.152781 | 1.252008 | 0.002097 | 0.002408 | 0.002140 |
| deque_iterator.test | RUN | 0.294666 | 0.674071 | 0.820280 | 0.002180 | 0.002079 | 0.001890 |
| deque_hash.test | RUN | 0.399438 | 1.239358 | 1.126659 | 0.001965 | 0.002234 | 0.002389 |
| deque_is_constructible.test | COMPILE | 0.152955 | 0.294419 | 0.376551 | — | — | — |
| deque_make.test | RUN | 0.319087 | 0.687840 | 0.883438 | 0.002323 | 0.002182 | 0.002530 |
| deque_misc.test | RUN | 0.406586 | 0.858846 | 1.000757 | 0.001882 | 0.001902 | 0.001783 |
| deque_move.test | RUN | 0.314278 | 0.690421 | 0.825101 | 0.002108 | 0.002228 | 0.001808 |
| deque_mutate.test | RUN | 0.285679 | 0.564327 | 0.725340 | 0.001955 | 0.002650 | 0.002208 |
| deque_nest.test | RUN | 0.784437 | 2.601774 | 3.126222 | 0.002038 | 0.001737 | 0.002170 |
| deque_tie.test | RUN | 0.274643 | 0.624905 | 0.760340 | 0.002385 | 0.002296 | 0.001730 |
| deque_value_at.test | RUN | 0.274784 | 0.623383 | 0.747603 | 0.002064 | 0.001983 | 0.001740 |
| front_extended_deque.test | RUN | 0.389324 | 0.898444 | 1.160248 | 0.002240 | 0.002391 | 0.002280 |
| back_extended_deque.test | RUN | 0.412160 | 0.895103 | 1.092606 | 0.002170 | 0.002112 | 0.002293 |
| make_list.test | RUN | 0.316616 | 0.737626 | 0.918862 | 0.002379 | 0.002284 | 0.002200 |
| make_vector.test | RUN | 0.318489 | 0.757231 | 0.862548 | 0.002497 | 0.002080 | 0.001954 |
| map.test | RUN | 0.425627 | 1.087946 | 1.248325 | 0.002422 | 0.002522 | 0.002269 |
| map_comparison.test | RUN | 0.315468 | 0.710405 | 0.874997 | 0.002191 | 0.002281 | 0.002013 |
| map_construction.test | RUN | 0.311186 | 0.704516 | 0.790726 | 0.002058 | 0.002188 | 0.002108 |
| map_copy.test | RUN | 0.370502 | 0.898631 | 0.994147 | 0.002420 | 0.002362 | 0.002284 |
| map_misc.test | RUN | 0.385345 | 0.876839 | 1.037565 | 0.001773 | 0.002104 | 0.001751 |
| map_move.test | RUN | 0.301482 | 0.739471 | 0.824239 | 0.002028 | 0.002520 | 0.001882 |
| map_mutate.test | RUN | 0.271227 | 0.578744 | 0.722417 | 0.002160 | 0.002499 | 0.001994 |
| map_tie.test | RUN | 0.283477 | 0.587228 | 0.708953 | 0.002356 | 0.002337 | 0.002132 |
| nil.test | RUN | 0.191233 | 0.426726 | 0.520189 | 0.002464 | 0.002726 | 0.002220 |
| nview.test | RUN | 0.369442 | 0.884799 | 1.054191 | 0.002149 | 0.002614 | 0.002316 |
| reverse_view.test | RUN | 0.474293 | 1.389870 | 1.564511 | 0.002326 | 0.002428 | 0.002062 |
| segmented_iterator_range.test | RUN | 0.573176 | 1.742624 | 1.997898 | 0.002376 | 0.002058 | 0.002368 |
| set.test | RUN | 0.365727 | 0.980740 | 1.087084 | 0.002181 | 0.002304 | 0.002108 |
| single_view.test | RUN | 0.334081 | 0.901362 | 1.014904 | 0.002476 | 0.002151 | 0.002377 |
| std_pair.test | RUN | 0.430524 | 1.088850 | 1.273655 | 0.002499 | 0.002268 | 0.002075 |
| boost_array.test | RUN | 0.360413 | 0.772675 | 0.984484 | 0.001809 | 0.002182 | 0.001860 |
| array.test | RUN | 0.346454 | 0.763218 | 0.986636 | 0.002122 | 0.002154 | 0.001814 |
| std_array.test | RUN | 0.358727 | 0.772159 | 0.948574 | 0.002533 | 0.002040 | 0.002110 |
| tuple_comparison.test | RUN | 0.324140 | 0.718455 | 0.884231 | 0.002373 | 0.002448 | 0.002164 |
| tuple_construction.test | RUN | 0.321568 | 0.730778 | 0.909476 | 0.002408 | 0.002404 | 0.002142 |
| tuple_conversion.test | RUN | 0.680207 | 2.206763 | 2.889179 | 0.002142 | 0.002506 | 0.001956 |
| tuple_copy.test | RUN | 0.464847 | 1.295474 | 1.543854 | 0.002409 | 0.002396 | 0.002206 |
| tuple_element.test | RUN | 0.322641 | 0.680462 | 0.808573 | 0.002003 | 0.002359 | 0.002262 |
| tuple_make.test | RUN | 0.344856 | 0.768165 | 0.887907 | 0.002532 | 0.002390 | 0.002048 |
| tuple_misc.test | RUN | 0.424873 | 0.976574 | 1.105108 | 0.002258 | 0.002455 | 0.001930 |
| tuple_mutate.test | RUN | 0.291396 | 0.623784 | 0.788517 | 0.002290 | 0.001998 | 0.002154 |
| tuple_nest.test | RUN | 1.172545 | 4.638524 | 5.515834 | 0.002286 | 0.002600 | 0.002360 |
| tuple_hash.test | RUN | 0.433708 | 1.347895 | 1.167445 | 0.002357 | 0.002334 | 0.002003 |
| tuple_tie.test | RUN | 0.315800 | 0.681125 | 0.878352 | 0.002742 | 0.002264 | 0.002221 |
| tuple_traits__maybe_variadic.test | RUN | 0.345650 | 0.797448 | 0.948523 | 0.002020 | 0.002490 | 0.001806 |
| tuple_traits__no_variadic.test | RUN | 0.371090 | 0.864844 | 0.987085 | 0.002279 | 0.002635 | 0.002448 |
| transform_view.test | RUN | 0.507300 | 1.381590 | 1.532266 | 0.002472 | 0.001974 | 0.002208 |
| identity_view.test | RUN | 0.480718 | 1.286198 | 1.443062 | 0.002353 | 0.002361 | 0.002257 |
| vector_comparison.test | RUN | 0.317006 | 0.697036 | 0.813907 | 0.002161 | 0.001914 | 0.002335 |
| vector_construction.test | RUN | 0.316854 | 0.702690 | 0.783970 | 0.002156 | 0.002208 | 0.002376 |
| vector_conversion.test | RUN | 0.830106 | 2.982463 | 3.788660 | 0.002463 | 0.002514 | 0.002293 |
| vector_copy.test | RUN | 0.452218 | 1.284553 | 1.515035 | 0.001997 | 0.002443 | 0.001844 |
| vector_iterator.test | RUN | 0.302329 | 0.718958 | 0.859246 | 0.002748 | 0.002685 | 0.001964 |
| vector_make.test | RUN | 0.315769 | 0.714808 | 0.927857 | 0.002414 | 0.002168 | 0.002234 |
| vector_misc.test | RUN | 0.396559 | 0.889630 | 1.050033 | 0.002004 | 0.002034 | 0.002004 |
| vector_move.test | RUN | 0.317874 | 0.787537 | 0.835927 | 0.002313 | 0.002598 | 0.002022 |
| vector_mutate.test | RUN | 0.290947 | 0.591959 | 0.781974 | 0.002085 | 0.002040 | 0.002298 |
| vector_n.test | RUN | 0.345361 | 0.782308 | 0.990902 | 0.002457 | 0.002409 | 0.002254 |
| vector_nest.test | RUN | 1.175550 | 4.860586 | 5.483700 | 0.002344 | 0.002215 | 0.001902 |
| vector_hash.test | RUN | 0.424654 | 1.245152 | 1.114372 | 0.002351 | 0.002462 | 0.001820 |
| vector_tie.test | RUN | 0.308158 | 0.675268 | 0.817930 | 0.002316 | 0.002226 | 0.001594 |
| vector_traits__maybe_variadic.test | RUN | 0.316148 | 0.816479 | 0.866811 | 0.002668 | 0.002401 | 0.002331 |
| vector_traits__no_variadic.test | RUN | 0.345797 | 0.805674 | 0.880939 | 0.002158 | 0.002501 | 0.002121 |
| vector_value_at.test | RUN | 0.286952 | 0.618289 | 0.775869 | 0.002066 | 0.002836 | 0.002032 |
| zip_view.test | RUN | 0.592704 | 1.478512 | 1.932711 | 0.002266 | 0.001830 | 0.002419 |
| zip_view2.test | RUN | 0.466959 | 1.133621 | 1.444396 | 0.002147 | 0.002287 | 0.001603 |
| zip_view_ignore.test | RUN | 0.429045 | 1.029986 | 1.308217 | 0.002220 | 0.001823 | 0.002016 |
| repetitive_view.test | RUN | 0.738267 | 1.954304 | 2.496738 | 0.002514 | 0.002244 | 0.002121 |
| deduce_sequence.test | RUN | 0.357120 | 0.781216 | 1.047636 | 0.002126 | 0.002445 | 0.001878 |
| adapt_adt_named.test | RUN | 0.421242 | 1.101543 | 1.213917 | 0.002292 | 0.002382 | 0.001819 |
| adapt_adt_named_empty.test | RUN | 0.372167 | 0.962224 | 1.065944 | 0.002394 | 0.002264 | 0.002130 |
| adapt_adt.test | RUN | 0.468793 | 1.470048 | 1.465282 | 0.002133 | 0.002155 | 0.002219 |
| adapt_adt_empty.test | RUN | 0.368209 | 0.907961 | 1.029642 | 0.002241 | 0.002542 | 0.002226 |
| adapt_assoc_adt_named.test | RUN | 0.461351 | 1.164298 | 1.373077 | 0.002208 | 0.002305 | 0.002392 |
| adapt_assoc_adt_named_empty.test | RUN | 0.367364 | 0.883198 | 1.032038 | 0.002312 | 0.002060 | 0.002323 |
| adapt_assoc_adt.test | RUN | 0.479742 | 1.206262 | 1.424411 | 0.001779 | 0.002248 | 0.002334 |
| adapt_assoc_adt_empty.test | RUN | 0.363100 | 0.921322 | 1.005001 | 0.002746 | 0.002425 | 0.001820 |
| adapt_assoc_struct_named.test | RUN | 0.475604 | 1.169428 | 1.333090 | 0.002434 | 0.002008 | 0.001637 |
| adapt_assoc_struct_named_empty.test | RUN | 0.375321 | 0.923903 | 1.017612 | 0.001719 | 0.002326 | 0.002158 |
| adapt_assoc_struct.test | RUN | 0.448979 | 1.081538 | 1.206151 | 0.002308 | 0.001898 | 0.002196 |
| adapt_assoc_struct_empty.test | RUN | 0.375219 | 0.913216 | 1.010707 | 0.002022 | 0.002238 | 0.002396 |
| adapt_assoc_tpl_adt.test | RUN | 0.505639 | 1.222337 | 1.452591 | 0.002309 | 0.002524 | 0.002010 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.386046 | 0.890974 | 1.002449 | 0.002304 | 0.002516 | 0.002202 |
| adapt_assoc_tpl_struct.test | RUN | 0.405672 | 1.129060 | 1.210281 | 0.002003 | 0.002301 | 0.001418 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.365582 | 0.964011 | 1.011391 | 0.002452 | 0.002646 | 0.002112 |
| adapt_struct_named.test | RUN | 0.420020 | 1.146828 | 1.207476 | 0.002532 | 0.002373 | 0.002016 |
| adapt_struct_named_empty.test | RUN | 0.384001 | 0.973467 | 1.017212 | 0.002324 | 0.002221 | 0.002078 |
| adapt_struct.test | RUN | 0.446166 | 1.227966 | 1.329535 | 0.002364 | 0.002457 | 0.002080 |
| adapt_struct_empty.test | RUN | 0.359149 | 0.903601 | 1.007853 | 0.002482 | 0.002208 | 0.001949 |
| adapt_tpl_adt.test | RUN | 0.471650 | 1.427243 | 1.435379 | 0.001924 | 0.002372 | 0.001651 |
| adapt_tpl_adt_empty.test | RUN | 0.373104 | 0.908245 | 1.025939 | 0.002292 | 0.002683 | 0.001834 |
| adapt_tpl_struct.test | RUN | 0.391632 | 0.997913 | 1.135745 | 0.002008 | 0.002375 | 0.001938 |
| adapt_tpl_struct_empty.test | RUN | 0.364719 | 0.939475 | 1.057252 | 0.002022 | 0.002230 | 0.002240 |
| adt_attribute_proxy.test | RUN | 0.407648 | 0.925098 | 1.117361 | 0.002292 | 0.002740 | 0.001687 |
| define_struct.test | RUN | 0.491249 | 1.312199 | 1.494795 | 0.002191 | 0.002280 | 0.002058 |
| define_struct_empty.test | RUN | 0.440551 | 1.093093 | 1.235072 | 0.002408 | 0.002250 | 0.002169 |
| define_struct_move.test | RUN | 0.292197 | 0.618502 | 0.727751 | 0.002078 | 0.002520 | 0.002156 |
| define_struct_inline.test | RUN | 0.514044 | 1.537120 | 1.642351 | 0.002538 | 0.002314 | 0.002218 |
| define_struct_inline_empty.test | RUN | 0.425386 | 1.037502 | 1.189765 | 0.002009 | 0.002074 | 0.001898 |
| define_struct_inline_move.test | RUN | 0.283813 | 0.612682 | 0.739648 | 0.002416 | 0.002520 | 0.001849 |
| define_assoc_struct.test | RUN | 0.476366 | 1.237111 | 1.371106 | 0.002468 | 0.002646 | 0.002274 |
| define_assoc_struct_empty.test | RUN | 0.440647 | 1.023001 | 1.255929 | 0.002367 | 0.002478 | 0.002176 |
| define_assoc_struct_move.test | RUN | 0.277010 | 0.576853 | 0.730777 | 0.002056 | 0.002402 | 0.002192 |
| define_tpl_struct.test | RUN | 0.471266 | 1.209664 | 1.402386 | 0.002464 | 0.002496 | 0.001953 |
| define_tpl_struct_empty.test | RUN | 0.450831 | 1.036889 | 1.196614 | 0.002404 | 0.002450 | 0.001764 |
| define_tpl_struct_move.test | RUN | 0.286415 | 0.614832 | 0.724649 | 0.002010 | 0.002454 | 0.002212 |
| define_tpl_struct_inline.test | RUN | 0.507018 | 1.381251 | 1.537678 | 0.002466 | 0.002032 | 0.001866 |
| define_tpl_struct_inline_empty.test | RUN | 0.445231 | 1.054929 | 1.218809 | 0.002606 | 0.002135 | 0.002250 |
| define_tpl_struct_inline_move.test | RUN | 0.300867 | 0.566749 | 0.759602 | 0.002300 | 0.002516 | 0.002040 |
| define_assoc_tpl_struct.test | RUN | 0.492893 | 1.200389 | 1.433461 | 0.002310 | 0.002428 | 0.002386 |
| define_assoc_tpl_struct_empty.test | RUN | 0.444434 | 1.074454 | 1.211831 | 0.002286 | 0.002227 | 0.001824 |
| define_assoc_tpl_struct_move.test | RUN | 0.291995 | 0.575924 | 0.723457 | 0.002428 | 0.002210 | 0.002551 |
| std_tuple.test | RUN | 0.291489 | 0.677071 | 0.783482 | 0.001977 | 0.002048 | 0.002228 |
| std_tuple_iterator.test | RUN | 0.292641 | 0.690773 | 0.801367 | 0.002601 | 0.002320 | 0.002218 |
| ref_vector.test | RUN | 0.340860 | 0.713156 | 0.833815 | 0.002134 | 0.002445 | 0.002343 |
| flatten_view.test | RUN | 0.356890 | 0.872230 | 1.020618 | 0.002076 | 0.002323 | 0.002121 |
| github-159.test | COMPILE | 0.162740 | 0.303155 | 0.380729 | — | — | — |
| github-176.test | RUN | 0.345529 | 0.776397 | 0.873593 | 0.002484 | 0.002076 | 0.002118 |
| size.test | COMPILE | 0.284978 | 0.549101 | 0.657538 | — | — | — |
| fused.test | RUN | 0.387122 | 0.822295 | 1.049737 | 0.002085 | 0.002018 | 0.002214 |
| fused_function_object.test | RUN | 0.295053 | 0.640904 | 0.775476 | 0.002362 | 0.002203 | 0.002206 |
| fused_procedure.test | RUN | 0.369709 | 0.778723 | 0.967706 | 0.002254 | 0.002388 | 0.001552 |
| unfused.test | RUN | 0.294574 | 0.662071 | 0.766932 | 0.002360 | 0.002342 | 0.002095 |
| unfused_typed.test | RUN | 0.313373 | 0.695283 | 0.848348 | 0.002326 | 0.002304 | 0.002278 |
| make_fused.test | RUN | 0.391404 | 0.850025 | 1.019660 | 0.002077 | 0.002060 | 0.001920 |
| make_fused_function_object.test | RUN | 0.294758 | 0.636539 | 0.786052 | 0.002360 | 0.002404 | 0.001874 |
| make_fused_procedure.test | RUN | 0.392557 | 0.803766 | 0.970923 | 0.002190 | 0.002296 | 0.002112 |
| make_unfused.test | RUN | 0.314994 | 0.647454 | 0.781387 | 0.002745 | 0.002325 | 0.002198 |
| invoke.test | RUN | 0.740148 | 2.344897 | 2.809066 | 0.002376 | 0.002068 | 0.002458 |
| invoke_function_object.test | RUN | 0.369742 | 0.845243 | 1.011875 | 0.002438 | 0.002398 | 0.002098 |
| invoke_procedure.test | RUN | 0.591800 | 1.671822 | 2.072739 | 0.002051 | 0.002318 | 0.002152 |
| swap.test | RUN | 0.458215 | 1.066952 | 1.226056 | 0.002502 | 0.002375 | 0.002212 |
| is_sequence.test | COMPILE | 0.073478 | 0.151590 | 0.168720 | — | — | — |
| is_view.test | COMPILE | 0.077022 | 0.160594 | 0.171583 | — | — | — |
| pair_deque.test | COMPILE | 0.162689 | 0.340065 | 0.366980 | — | — | — |
| pair_list.test | COMPILE | 0.158671 | 0.329278 | 0.367192 | — | — | — |
| pair_map.test | COMPILE | 0.158156 | 0.346907 | 0.451595 | — | — | — |
| pair_set.test | COMPILE | 0.165312 | 0.361270 | 0.414934 | — | — | — |
| pair_vector.test | COMPILE | 0.160192 | 0.337156 | 0.401851 | — | — | — |
| pair_nest.test | COMPILE | 0.068048 | 0.138227 | 0.150768 | — | — | — |
| index_sequence.test | COMPILE | 0.057057 | 0.098297 | 0.117272 | — | — | — |
| and.test | COMPILE | 0.043296 | 0.075382 | 0.087500 | — | — | — |
| tag_of.test | COMPILE | 0.076100 | 0.143617 | 0.156016 | — | — | — |
| unused.test | COMPILE | 0.042316 | 0.094082 | 0.097417 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.070894 | 0.116065 | 0.170050 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.049714 | 0.134067 | 0.161166 | — | — | — |
| quick.test | RUN | 0.221794 | 0.486559 | 0.508505 | 0.000689 | 0.001708 | 0.001732 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.020× | 1.021×, 1.019× | 0.995× |
| clang | 1.018× | 1.020×, 1.016× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001170s | 0.001190s | 0.001180s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001149s | 0.001172s | 0.001187s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001138s | 0.001196s | 0.001201s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001142s | 0.001228s | 0.001148s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001145s | 0.001223s | 0.001156s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001141s | 0.001169s | 0.001171s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001153s | 0.001228s | 0.001165s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001141s | 0.001229s | 0.001209s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001144s | 0.001200s | 0.001170s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001132s | 0.001185s | 0.001179s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001174s | 0.001189s | 0.001135s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001164s | 0.001187s | 0.001148s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001181s | 0.001222s | 0.001142s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001164s | 0.001218s | 0.001163s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001185s | 0.001211s | 0.001193s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001152s | 0.001175s | 0.001189s | byte equality observed |
| adapt_struct.test | 10 | 0.001207s | 0.001227s | 0.001217s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001185s | 0.001187s | 0.001172s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001219s | 0.001211s | 0.001156s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001173s | 0.001219s | 0.001157s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001202s | 0.001233s | 0.001142s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001187s | 0.001151s | 0.001123s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001200s | 0.001139s | 0.001146s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001188s | 0.001169s | 0.001155s | byte equality observed |
| adt_attribute_proxy.test | 9 | 0.001170s | 0.001127s | 0.001154s | byte equality observed |
| all.test | 10 | 0.001172s | 0.001133s | 0.001174s | byte equality observed |
| any.test | 10 | 0.001179s | 0.001108s | 0.001157s | byte equality observed |
| array.test | 9 | 0.001136s | 0.001122s | 0.001187s | byte equality observed |
| as_deque.test | 10 | 0.001132s | 0.001173s | 0.001147s | byte equality observed |
| as_list.test | 10 | 0.001177s | 0.001192s | 0.001148s | byte equality observed |
| as_map.test | 10 | 0.001144s | 0.001172s | 0.001145s | byte equality observed |
| as_map_assoc.test | 10 | 0.001168s | 0.001157s | 0.001159s | byte equality observed |
| as_set.test | 10 | 0.001190s | 0.001152s | 0.001162s | byte equality observed |
| as_vector.test | 10 | 0.001204s | 0.001151s | 0.001170s | byte equality observed |
| back_extended_deque.test | 10 | 0.001147s | 0.001126s | 0.001140s | byte equality observed |
| boost_array.test | 10 | 0.001157s | 0.001153s | 0.001124s | byte equality observed |
| boost_tuple.test | 10 | 0.001158s | 0.001171s | 0.001154s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001161s | 0.001131s | 0.001171s | byte equality observed |
| clear.test | 10 | 0.001187s | 0.001180s | 0.001186s | byte equality observed |
| cons.test | 10 | 0.001211s | 0.001217s | 0.001209s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001171s | 0.001193s | 0.001150s | byte equality observed |
| convert_deque.test | 10 | 0.001125s | 0.001143s | 0.001191s | byte equality observed |
| convert_list.test | 10 | 0.001186s | 0.001158s | 0.001146s | byte equality observed |
| convert_std_pair.test | 10 | 0.001218s | 0.001160s | 0.001142s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001223s | 0.001150s | 0.001166s | byte equality observed |
| convert_vector.test | 10 | 0.001202s | 0.001182s | 0.001174s | byte equality observed |
| copy.test | 10 | 0.001177s | 0.001102s | 0.001210s | byte equality observed |
| count.test | 10 | 0.001183s | 0.001135s | 0.001194s | byte equality observed |
| count_if.test | 10 | 0.001151s | 0.001162s | 0.001203s | byte equality observed |
| deduce_sequence.test | 10 | 0.001119s | 0.001153s | 0.001159s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001146s | 0.001232s | 0.001181s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001143s | 0.001178s | 0.001215s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001092s | 0.001167s | 0.001218s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001144s | 0.001195s | 0.001224s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001156s | 0.001163s | 0.001236s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001118s | 0.001167s | 0.001171s | byte equality observed |
| define_struct.test | 10 | 0.001155s | 0.001161s | 0.001206s | byte equality observed |
| define_struct_empty.test | 10 | 0.001175s | 0.001145s | 0.001198s | byte equality observed |
| define_struct_inline.test | 10 | 0.001181s | 0.001197s | 0.001216s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001148s | 0.001174s | 0.001165s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001111s | 0.001137s | 0.001173s | byte equality observed |
| define_struct_move.test | 10 | 0.001104s | 0.001151s | 0.001186s | byte equality observed |
| define_tpl_struct.test | 9 | 0.001182s | 0.001198s | 0.001200s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001185s | 0.001179s | 0.001234s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001158s | 0.001157s | 0.001177s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001142s | 0.001153s | 0.001198s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001137s | 0.001102s | 0.001143s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001146s | 0.001105s | 0.001198s | byte equality observed |
| deque_comparison.test | 10 | 0.001124s | 0.001123s | 0.001148s | byte equality observed |
| deque_construction.test | 10 | 0.001151s | 0.001139s | 0.001202s | byte equality observed |
| deque_copy.test | 10 | 0.001152s | 0.001167s | 0.001173s | byte equality observed |
| deque_hash.test | 10 | 0.001136s | 0.001168s | 0.001194s | byte equality observed |
| deque_iterator.test | 10 | 0.001146s | 0.001155s | 0.001219s | byte equality observed |
| deque_make.test | 10 | 0.001138s | 0.001162s | 0.001210s | byte equality observed |
| deque_misc.test | 10 | 0.001153s | 0.001172s | 0.001270s | byte equality observed |
| deque_move.test | 10 | 0.001170s | 0.001177s | 0.001227s | byte equality observed |
| deque_mutate.test | 10 | 0.001150s | 0.001159s | 0.001211s | byte equality observed |
| deque_nest.test | 10 | 0.001125s | 0.001167s | 0.001174s | byte equality observed |
| deque_tie.test | 10 | 0.001116s | 0.001132s | 0.001168s | byte equality observed |
| deque_value_at.test | 10 | 0.001123s | 0.001266s | 0.001136s | byte equality observed |
| erase.test | 10 | 0.001140s | 0.001247s | 0.001162s | byte equality observed |
| erase_key.test | 10 | 0.001136s | 0.001253s | 0.001194s | byte equality observed |
| filter.test | 10 | 0.001143s | 0.001236s | 0.001203s | byte equality observed |
| filter_if.test | 10 | 0.001155s | 0.001287s | 0.001194s | byte equality observed |
| filter_view.test | 10 | 0.001162s | 0.001243s | 0.001228s | byte equality observed |
| find.test | 10 | 0.001201s | 0.001217s | 0.001195s | byte equality observed |
| find_if.test | 10 | 0.001161s | 0.001211s | 0.001173s | byte equality observed |
| flatten.test | 10 | 0.001148s | 0.001195s | 0.001178s | byte equality observed |
| flatten_view.test | 10 | 0.001152s | 0.001187s | 0.001165s | byte equality observed |
| fold.test | 10 | 0.001173s | 0.001249s | 0.001213s | byte equality observed |
| for_each.test | 10 | 0.001167s | 0.001230s | 0.001216s | byte equality observed |
| front_extended_deque.test | 10 | 0.001134s | 0.001169s | 0.001187s | byte equality observed |
| fused.test | 10 | 0.001134s | 0.001178s | 0.001145s | byte equality observed |
| fused_function_object.test | 10 | 0.001128s | 0.001182s | 0.001180s | byte equality observed |
| fused_procedure.test | 10 | 0.001104s | 0.001190s | 0.001147s | byte equality observed |
| github-176.test | 10 | 0.001103s | 0.001215s | 0.001158s | byte equality observed |
| hash.test | 10 | 0.001127s | 0.001199s | 0.001151s | byte equality observed |
| identity_view.test | 10 | 0.001182s | 0.001229s | 0.001195s | byte equality observed |
| insert.test | 10 | 0.001206s | 0.001240s | 0.001204s | byte equality observed |
| insert_range.test | 10 | 0.001191s | 0.001262s | 0.001200s | byte equality observed |
| invoke.test | 10 | 0.001169s | 0.001199s | 0.001153s | byte equality observed |
| invoke_function_object.test | 10 | 0.001165s | 0.001178s | 0.001159s | byte equality observed |
| invoke_procedure.test | 10 | 0.001133s | 0.001203s | 0.001156s | byte equality observed |
| io.test | 10 | 0.001326s | 0.001360s | 0.001323s | byte equality observed |
| iter_fold.test | 10 | 0.001182s | 0.001209s | 0.001163s | byte equality observed |
| iterator_range.test | 10 | 0.001224s | 0.001233s | 0.001238s | byte equality observed |
| join.test | 10 | 0.001179s | 0.001175s | 0.001187s | byte equality observed |
| joint_view.test | 10 | 0.001252s | 0.001244s | 0.001250s | byte equality observed |
| list_comparison.test | 10 | 0.001186s | 0.001175s | 0.001199s | byte equality observed |
| list_construction.test | 10 | 0.001167s | 0.001106s | 0.001135s | byte equality observed |
| list_copy.test | 10 | 0.001186s | 0.001161s | 0.001154s | byte equality observed |
| list_hash.test | 10 | 0.001196s | 0.001155s | 0.001178s | byte equality observed |
| list_iterator.test | 10 | 0.001204s | 0.001164s | 0.001191s | byte equality observed |
| list_make.test | 10 | 0.001196s | 0.001204s | 0.001187s | byte equality observed |
| list_misc.test | 10 | 0.001173s | 0.001233s | 0.001180s | byte equality observed |
| list_mutate.test | 8 | 0.001163s | 0.001153s | 0.001182s | byte equality observed |
| list_nest.test | 8 | 0.001167s | 0.001171s | 0.001165s | byte equality observed |
| list_tie.test | 10 | 0.001212s | 0.001159s | 0.001186s | byte equality observed |
| list_value_at.test | 10 | 0.001176s | 0.001165s | 0.001157s | byte equality observed |
| make_fused.test | 10 | 0.001169s | 0.001203s | 0.001150s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001194s | 0.001118s | 0.001176s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001166s | 0.001146s | 0.001177s | byte equality observed |
| make_list.test | 10 | 0.001187s | 0.001200s | 0.001179s | byte equality observed |
| make_unfused.test | 10 | 0.001159s | 0.001124s | 0.001132s | byte equality observed |
| make_vector.test | 10 | 0.001209s | 0.001153s | 0.001139s | byte equality observed |
| map.test | 10 | 0.001246s | 0.001162s | 0.001182s | byte equality observed |
| map_comparison.test | 10 | 0.001236s | 0.001152s | 0.001148s | byte equality observed |
| map_construction.test | 10 | 0.001203s | 0.001114s | 0.001149s | byte equality observed |
| map_copy.test | 10 | 0.001233s | 0.001131s | 0.001144s | byte equality observed |
| map_misc.test | 10 | 0.001189s | 0.001125s | 0.001184s | byte equality observed |
| map_move.test | 6 | 0.001205s | 0.001156s | 0.001215s | byte equality observed |
| map_mutate.test | 10 | 0.001188s | 0.001099s | 0.001128s | byte equality observed |
| map_tie.test | 10 | 0.001132s | 0.001079s | 0.001144s | byte equality observed |
| move.test | 10 | 0.001126s | 0.001111s | 0.001145s | byte equality observed |
| nil.test | 10 | 0.001124s | 0.001120s | 0.001142s | byte equality observed |
| none.test | 10 | 0.001132s | 0.001125s | 0.001139s | byte equality observed |
| nview.test | 10 | 0.001128s | 0.001148s | 0.001160s | byte equality observed |
| pop_back.test | 10 | 0.001186s | 0.001167s | 0.001237s | byte equality observed |
| pop_front.test | 10 | 0.001197s | 0.001159s | 0.001284s | byte equality observed |
| push_back.test | 10 | 0.001214s | 0.001177s | 0.001218s | byte equality observed |
| push_front.test | 10 | 0.001204s | 0.001142s | 0.001254s | byte equality observed |
| quick.test | 10 | 0.000544s | 0.001089s | 0.001147s | byte equality observed |
| ref_vector.test | 10 | 0.001145s | 0.001142s | 0.001210s | byte equality observed |
| remove.test | 10 | 0.001190s | 0.001173s | 0.001197s | byte equality observed |
| remove_if.test | 10 | 0.001183s | 0.001169s | 0.001192s | byte equality observed |
| repetitive_view.test | 10 | 0.001160s | 0.001134s | 0.001199s | byte equality observed |
| replace.test | 10 | 0.001176s | 0.001175s | 0.001172s | byte equality observed |
| replace_if.test | 10 | 0.001194s | 0.001195s | 0.001176s | byte equality observed |
| reverse.test | 10 | 0.001202s | 0.001199s | 0.001208s | byte equality observed |
| reverse_fold.test | 9 | 0.001180s | 0.001177s | 0.001167s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001144s | 0.001155s | 0.001189s | byte equality observed |
| reverse_view.test | 10 | 0.001168s | 0.001189s | 0.001192s | byte equality observed |
| segmented_find.test | 10 | 0.001126s | 0.001113s | 0.001180s | byte equality observed |
| segmented_find_if.test | 10 | 0.001123s | 0.001157s | 0.001195s | byte equality observed |
| segmented_fold.test | 10 | 0.001161s | 0.001205s | 0.001236s | byte equality observed |
| segmented_for_each.test | 10 | 0.001165s | 0.001180s | 0.001254s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001217s | 0.001195s | 0.001275s | byte equality observed |
| set.test | 10 | 0.001210s | 0.001177s | 0.001231s | byte equality observed |
| single_view.test | 10 | 0.001171s | 0.001175s | 0.001258s | byte equality observed |
| std_array.test | 10 | 0.001137s | 0.001126s | 0.001250s | byte equality observed |
| std_pair.test | 10 | 0.001179s | 0.001152s | 0.001261s | byte equality observed |
| std_tuple.test | 10 | 0.001177s | 0.001145s | 0.001251s | byte equality observed |
| std_tuple_iterator.test | 9 | 0.001124s | 0.001132s | 0.001278s | byte equality observed |
| swap.test | 10 | 0.001164s | 0.001116s | 0.001233s | byte equality observed |
| transform.test | 10 | 0.001173s | 0.001191s | 0.001227s | byte equality observed |
| transform_view.test | 10 | 0.001184s | 0.001194s | 0.001238s | byte equality observed |
| tuple_comparison.test | 10 | 0.001123s | 0.001162s | 0.001217s | byte equality observed |
| tuple_construction.test | 10 | 0.001156s | 0.001185s | 0.001194s | byte equality observed |
| tuple_conversion.test | 10 | 0.001153s | 0.001200s | 0.001202s | byte equality observed |
| tuple_copy.test | 10 | 0.001179s | 0.001206s | 0.001194s | byte equality observed |
| tuple_element.test | 10 | 0.001116s | 0.001253s | 0.001200s | byte equality observed |
| tuple_hash.test | 10 | 0.001127s | 0.001246s | 0.001131s | byte equality observed |
| tuple_make.test | 10 | 0.001135s | 0.001175s | 0.001188s | byte equality observed |
| tuple_misc.test | 10 | 0.001127s | 0.001209s | 0.001174s | byte equality observed |
| tuple_mutate.test | 10 | 0.001096s | 0.001196s | 0.001170s | byte equality observed |
| tuple_nest.test | 10 | 0.001104s | 0.001208s | 0.001147s | byte equality observed |
| tuple_tie.test | 10 | 0.001119s | 0.001238s | 0.001201s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001126s | 0.001196s | 0.001143s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001154s | 0.001182s | 0.001151s | byte equality observed |
| unfused.test | 10 | 0.001121s | 0.001153s | 0.001187s | byte equality observed |
| unfused_typed.test | 10 | 0.001142s | 0.001161s | 0.001172s | byte equality observed |
| vector_comparison.test | 10 | 0.001155s | 0.001145s | 0.001148s | byte equality observed |
| vector_construction.test | 10 | 0.001161s | 0.001162s | 0.001171s | byte equality observed |
| vector_conversion.test | 10 | 0.001136s | 0.001123s | 0.001158s | byte equality observed |
| vector_copy.test | 10 | 0.001193s | 0.001187s | 0.001192s | byte equality observed |
| vector_hash.test | 10 | 0.001151s | 0.001179s | 0.001152s | byte equality observed |
| vector_iterator.test | 10 | 0.001120s | 0.001193s | 0.001136s | byte equality observed |
| vector_make.test | 10 | 0.001155s | 0.001199s | 0.001107s | byte equality observed |
| vector_misc.test | 10 | 0.001117s | 0.001167s | 0.001178s | byte equality observed |
| vector_move.test | 10 | 0.001167s | 0.001205s | 0.001146s | byte equality observed |
| vector_mutate.test | 10 | 0.001135s | 0.001176s | 0.001158s | byte equality observed |
| vector_n.test | 10 | 0.001201s | 0.001262s | 0.001165s | byte equality observed |
| vector_nest.test | 10 | 0.001151s | 0.001188s | 0.001137s | byte equality observed |
| vector_tie.test | 10 | 0.001135s | 0.001168s | 0.001159s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001120s | 0.001191s | 0.001180s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001135s | 0.001188s | 0.001162s | byte equality observed |
| vector_value_at.test | 10 | 0.001150s | 0.001184s | 0.001194s | byte equality observed |
| zip.test | 10 | 0.001126s | 0.001218s | 0.001192s | byte equality observed |
| zip2.test | 10 | 0.001146s | 0.001196s | 0.001193s | byte equality observed |
| zip_ignore.test | 10 | 0.001153s | 0.001260s | 0.001164s | byte equality observed |
| zip_view.test | 10 | 0.001215s | 0.001286s | 0.001201s | byte equality observed |
| zip_view2.test | 10 | 0.001209s | 0.001223s | 0.001247s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001174s | 0.001237s | 0.001179s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
