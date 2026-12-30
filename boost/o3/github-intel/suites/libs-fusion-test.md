# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.436090 | 0.930367 | 1.222268 | 0.001496 | 0.001312 | 0.001291 |
| any.test | RUN | 0.421654 | 0.885282 | 1.161908 | 0.001683 | 0.001514 | 0.001604 |
| clear.test | RUN | 0.311200 | 0.802894 | 0.925995 | 0.001563 | 0.001482 | 0.001457 |
| copy.test | RUN | 0.265795 | 0.609359 | 0.751859 | 0.001493 | 0.001495 | 0.001406 |
| count.test | RUN | 0.291519 | 0.673671 | 0.856076 | 0.001710 | 0.001446 | 0.001386 |
| count_if.test | RUN | 0.275019 | 0.626274 | 0.778245 | 0.001577 | 0.001521 | 0.001234 |
| erase.test | RUN | 0.392068 | 1.087756 | 1.253386 | 0.001707 | 0.001735 | 0.001248 |
| erase_key.test | RUN | 0.376589 | 1.087878 | 1.183798 | 0.001801 | 0.001435 | 0.001439 |
| filter.test | RUN | 0.342498 | 0.911901 | 1.055373 | 0.001740 | 0.001464 | 0.001438 |
| filter_if.test | RUN | 0.379639 | 1.079646 | 1.246670 | 0.001590 | 0.001528 | 0.001455 |
| find.test | RUN | 0.331693 | 0.747331 | 0.959961 | 0.001592 | 0.001355 | 0.001326 |
| find_if.test | RUN | 0.311571 | 0.692781 | 0.891429 | 0.001605 | 0.001464 | 0.001625 |
| fold.test | RUN | 0.343108 | 0.847787 | 1.083381 | 0.001634 | 0.001511 | 0.001338 |
| for_each.test | RUN | 0.303434 | 0.785970 | 0.947417 | 0.001616 | 0.001480 | 0.001436 |
| insert.test | RUN | 0.450756 | 1.335393 | 1.509913 | 0.001699 | 0.001554 | 0.001645 |
| insert_range.test | RUN | 0.450716 | 1.337390 | 1.526571 | 0.001482 | 0.001026 | 0.001487 |
| iter_fold.test | RUN | 0.525454 | 1.286257 | 1.777608 | 0.001713 | 0.001648 | 0.001433 |
| move.test | RUN | 0.256639 | 0.624266 | 0.775367 | 0.001658 | 0.001491 | 0.001318 |
| none.test | RUN | 0.417300 | 0.900870 | 1.197299 | 0.001446 | 0.001473 | 0.001373 |
| pop_back.test | RUN | 0.413901 | 1.183907 | 1.354576 | 0.001612 | 0.001548 | 0.001466 |
| pop_front.test | RUN | 0.345029 | 0.962850 | 1.103803 | 0.001676 | 0.001591 | 0.001384 |
| push_back.test | RUN | 0.434993 | 1.363262 | 1.477743 | 0.001799 | 0.001625 | 0.001550 |
| push_front.test | RUN | 0.394505 | 1.138679 | 1.253635 | 0.001632 | 0.001566 | 0.001504 |
| remove.test | RUN | 0.429011 | 1.308215 | 1.469756 | 0.001495 | 0.001554 | 0.001312 |
| remove_if.test | RUN | 0.383551 | 1.060916 | 1.258378 | 0.001751 | 0.001518 | 0.001433 |
| replace.test | RUN | 0.364115 | 1.038199 | 1.166613 | 0.001640 | 0.001600 | 0.001420 |
| replace_if.test | RUN | 0.360766 | 1.024817 | 1.162533 | 0.001750 | 0.001646 | 0.001469 |
| reverse_fold.test | RUN | 0.592419 | 1.467503 | 1.961742 | 0.001699 | 0.001595 | 0.001396 |
| reverse_iter_fold.test | RUN | 0.596461 | 1.515400 | 2.058305 | 0.001680 | 0.001520 | 0.001358 |
| reverse.test | RUN | 0.363766 | 1.079963 | 1.183613 | 0.001690 | 0.001554 | 0.001380 |
| segmented_for_each.test | RUN | 0.627074 | 2.010065 | 2.398975 | 0.001774 | 0.001717 | 0.001252 |
| segmented_find.test | RUN | 0.388346 | 1.067166 | 1.354200 | 0.001392 | 0.001459 | 0.001377 |
| segmented_find_if.test | RUN | 0.401854 | 1.077473 | 1.359840 | 0.001688 | 0.001468 | 0.001439 |
| segmented_fold.test | RUN | 0.485371 | 1.409426 | 1.708423 | 0.001666 | 0.001499 | 0.001052 |
| transform.test | RUN | 0.389926 | 1.129519 | 1.248751 | 0.001563 | 0.001500 | 0.001483 |
| join.test | RUN | 0.294467 | 0.703736 | 0.882494 | 0.001578 | 0.001540 | 0.001428 |
| zip.test | RUN | 0.514478 | 1.288548 | 1.661667 | 0.001703 | 0.001602 | 0.001459 |
| zip2.test | RUN | 0.491921 | 1.262465 | 1.593974 | 0.002182 | 0.001550 | 0.001362 |
| zip_ignore.test | RUN | 0.379471 | 0.864078 | 1.068390 | 0.001794 | 0.001536 | 0.001347 |
| flatten.test | RUN | 0.345562 | 0.961224 | 1.085767 | 0.001542 | 0.001529 | 0.001367 |
| ticket-5490.test | COMPILE | 0.183866 | 0.405184 | 0.493745 | — | — | — |
| as_deque.test | RUN | 0.348303 | 0.903128 | 1.173448 | 0.001664 | 0.001515 | 0.001458 |
| as_list.test | RUN | 0.395982 | 1.114527 | 1.257699 | 0.001602 | 0.001544 | 0.001451 |
| as_map.test | RUN | 0.386526 | 1.096447 | 1.240927 | 0.001640 | 0.001681 | 0.001567 |
| as_map_assoc.test | RUN | 0.379053 | 1.024133 | 1.179670 | 0.001432 | 0.001470 | 0.001447 |
| as_set.test | RUN | 0.439872 | 1.271157 | 1.465155 | 0.001750 | 0.001487 | 0.001496 |
| as_vector.test | RUN | 0.402289 | 1.150831 | 1.297620 | 0.001688 | 0.001523 | 0.001233 |
| boost_tuple.test | RUN | 0.399004 | 1.106529 | 1.246666 | 0.001448 | 0.001481 | 0.001336 |
| boost_tuple_iterator.test | RUN | 0.269816 | 0.655889 | 0.768275 | 0.001633 | 0.001472 | 0.001452 |
| cons.test | RUN | 0.500146 | 1.256445 | 1.499108 | 0.001649 | 0.001444 | 0.001441 |
| convert_boost_tuple.test | RUN | 0.318842 | 0.972281 | 0.989149 | 0.001674 | 0.001498 | 0.001352 |
| convert_deque.test | RUN | 0.324015 | 0.967887 | 0.987235 | 0.001313 | 0.001515 | 0.001402 |
| convert_list.test | RUN | 0.322754 | 0.975088 | 0.988603 | 0.001465 | 0.001376 | 0.001379 |
| convert_std_pair.test | RUN | 0.332149 | 0.980602 | 1.019805 | 0.001712 | 0.001503 | 0.001327 |
| convert_std_tuple.test | RUN | 0.318846 | 0.953941 | 0.991641 | 0.001416 | 0.001328 | 0.001268 |
| convert_vector.test | RUN | 0.319168 | 0.963442 | 0.974010 | 0.001440 | 0.001020 | 0.001329 |
| filter_view.test | RUN | 0.379335 | 1.010795 | 1.176177 | 0.001480 | 0.001482 | 0.001469 |
| hash.test | RUN | 0.384853 | 0.918647 | 1.144421 | 0.001650 | 0.001592 | 0.001351 |
| io.test | RUN | 0.421120 | 1.311253 | 1.354634 | 0.001649 | 0.001780 | 0.001627 |
| iterator_range.test | RUN | 0.364857 | 0.966259 | 1.121967 | 0.001456 | 0.001548 | 0.001284 |
| joint_view.test | RUN | 0.478410 | 1.630485 | 1.673245 | 0.001682 | 0.001594 | 0.001404 |
| list_comparison.test | RUN | 0.277963 | 0.674859 | 0.819616 | 0.001427 | 0.001502 | 0.001265 |
| list_construction.test | RUN | 0.275544 | 0.663770 | 0.795613 | 0.001423 | 0.001528 | 0.001221 |
| list_copy.test | RUN | 0.410062 | 1.187187 | 1.381905 | 0.001540 | 0.001508 | 0.001400 |
| list_iterator.test | RUN | 0.268651 | 0.655308 | 0.786540 | 0.001637 | 0.001442 | 0.001379 |
| list_hash.test | RUN | 0.375520 | 1.294515 | 1.168845 | 0.001656 | 0.001567 | 0.001388 |
| list_make.test | RUN | 0.287494 | 0.731788 | 0.885475 | 0.001714 | 0.001540 | 0.001468 |
| list_misc.test | RUN | 0.372795 | 0.836214 | 1.053462 | 0.001652 | 0.001468 | 0.001367 |
| list_mutate.test | RUN | 0.254376 | 0.584483 | 0.715639 | 0.001598 | 0.001506 | 0.001448 |
| list_nest.test | RUN | 0.503877 | 1.632251 | 1.920559 | 0.001532 | 0.001477 | 0.001471 |
| list_tie.test | RUN | 0.274754 | 0.642913 | 0.810168 | 0.001438 | 0.001570 | 0.001384 |
| list_value_at.test | RUN | 0.264063 | 0.613680 | 0.746118 | 0.001624 | 0.001448 | 0.001412 |
| deque_comparison.test | RUN | 0.276333 | 0.696900 | 0.810114 | 0.001702 | 0.001478 | 0.001360 |
| deque_construction.test | RUN | 0.275845 | 0.645003 | 0.840985 | 0.001724 | 0.001641 | 0.001388 |
| deque_copy.test | RUN | 0.395272 | 1.116260 | 1.285505 | 0.001603 | 0.001500 | 0.001381 |
| deque_iterator.test | RUN | 0.263475 | 0.693372 | 0.795950 | 0.001591 | 0.001439 | 0.001400 |
| deque_hash.test | RUN | 0.382010 | 1.274657 | 1.159237 | 0.001523 | 0.001546 | 0.001429 |
| deque_is_constructible.test | COMPILE | 0.140339 | 0.299676 | 0.368235 | — | — | — |
| deque_make.test | RUN | 0.279344 | 0.693784 | 0.856813 | 0.001677 | 0.001526 | 0.001428 |
| deque_misc.test | RUN | 0.357088 | 0.836756 | 1.033821 | 0.001412 | 0.001438 | 0.001327 |
| deque_move.test | RUN | 0.286475 | 0.716107 | 0.814288 | 0.001197 | 0.001501 | 0.001386 |
| deque_mutate.test | RUN | 0.255990 | 0.577886 | 0.721288 | 0.001381 | 0.001644 | 0.001356 |
| deque_nest.test | RUN | 0.767881 | 2.556832 | 3.045712 | 0.001641 | 0.001561 | 0.001483 |
| deque_tie.test | RUN | 0.263629 | 0.627328 | 0.748930 | 0.001532 | 0.001550 | 0.001293 |
| deque_value_at.test | RUN | 0.262270 | 0.592349 | 0.742459 | 0.001568 | 0.001594 | 0.001384 |
| front_extended_deque.test | RUN | 0.383890 | 0.882581 | 1.097106 | 0.001661 | 0.001617 | 0.001394 |
| back_extended_deque.test | RUN | 0.369217 | 0.898181 | 1.095878 | 0.001574 | 0.001555 | 0.001427 |
| make_list.test | RUN | 0.300223 | 0.727490 | 0.876369 | 0.001684 | 0.001502 | 0.001450 |
| make_vector.test | RUN | 0.281037 | 0.700607 | 0.825302 | 0.001702 | 0.001456 | 0.001483 |
| map.test | RUN | 0.387226 | 1.099023 | 1.248236 | 0.001686 | 0.001670 | 0.001344 |
| map_comparison.test | RUN | 0.291408 | 0.685512 | 0.828694 | 0.001622 | 0.001646 | 0.001400 |
| map_construction.test | RUN | 0.283159 | 0.664835 | 0.822534 | 0.001453 | 0.001486 | 0.001360 |
| map_copy.test | RUN | 0.336733 | 0.861617 | 1.030945 | 0.001688 | 0.001546 | 0.001428 |
| map_misc.test | RUN | 0.360193 | 0.857864 | 1.022023 | 0.001528 | 0.001579 | 0.001331 |
| map_move.test | RUN | 0.286003 | 0.716477 | 0.824579 | 0.001563 | 0.001534 | 0.001351 |
| map_mutate.test | RUN | 0.257800 | 0.586384 | 0.726350 | 0.001446 | 0.001487 | 0.001627 |
| map_tie.test | RUN | 0.259341 | 0.589634 | 0.739482 | 0.001637 | 0.001581 | 0.001412 |
| nil.test | RUN | 0.183192 | 0.409424 | 0.502889 | 0.001645 | 0.001527 | 0.001399 |
| nview.test | RUN | 0.352749 | 0.854326 | 1.054448 | 0.001708 | 0.001532 | 0.001480 |
| reverse_view.test | RUN | 0.473242 | 1.378156 | 1.553624 | 0.001885 | 0.001470 | 0.001509 |
| segmented_iterator_range.test | RUN | 0.539175 | 1.636834 | 1.928097 | 0.001723 | 0.001540 | 0.001371 |
| set.test | RUN | 0.346219 | 0.949225 | 1.072836 | 0.001650 | 0.001526 | 0.001452 |
| single_view.test | RUN | 0.319695 | 0.852032 | 0.995526 | 0.001710 | 0.001474 | 0.001417 |
| std_pair.test | RUN | 0.396381 | 1.096824 | 1.251779 | 0.001678 | 0.001465 | 0.001406 |
| boost_array.test | RUN | 0.330527 | 0.765885 | 0.962881 | 0.001482 | 0.001528 | 0.001523 |
| array.test | RUN | 0.326719 | 0.774245 | 0.939880 | 0.001569 | 0.001502 | 0.001340 |
| std_array.test | RUN | 0.335715 | 0.761286 | 0.942442 | 0.001760 | 0.001458 | 0.001451 |
| tuple_comparison.test | RUN | 0.292919 | 0.727269 | 0.884610 | 0.001714 | 0.001521 | 0.001513 |
| tuple_construction.test | RUN | 0.301772 | 0.727779 | 0.890558 | 0.001703 | 0.001402 | 0.001348 |
| tuple_conversion.test | RUN | 0.633209 | 2.197168 | 2.786924 | 0.001678 | 0.001477 | 0.001414 |
| tuple_copy.test | RUN | 0.442342 | 1.285049 | 1.502357 | 0.001442 | 0.001648 | 0.001335 |
| tuple_element.test | RUN | 0.279027 | 0.629514 | 0.799488 | 0.001687 | 0.001582 | 0.001376 |
| tuple_make.test | RUN | 0.295128 | 0.740020 | 0.875145 | 0.001602 | 0.001537 | 0.001419 |
| tuple_misc.test | RUN | 0.388358 | 0.924988 | 1.099848 | 0.001521 | 0.001349 | 0.001194 |
| tuple_mutate.test | RUN | 0.273713 | 0.602048 | 0.774098 | 0.001730 | 0.001633 | 0.001412 |
| tuple_nest.test | RUN | 1.031070 | 4.295065 | 5.214557 | 0.001628 | 0.001521 | 0.001378 |
| tuple_hash.test | RUN | 0.385683 | 1.311898 | 1.175849 | 0.001650 | 0.001435 | 0.001033 |
| tuple_tie.test | RUN | 0.285307 | 0.672794 | 0.835742 | 0.001724 | 0.001536 | 0.001554 |
| tuple_traits__maybe_variadic.test | RUN | 0.305453 | 0.828483 | 0.892026 | 0.001597 | 0.001519 | 0.001305 |
| tuple_traits__no_variadic.test | RUN | 0.351019 | 0.874839 | 0.970590 | 0.001635 | 0.001568 | 0.001440 |
| transform_view.test | RUN | 0.447909 | 1.386756 | 1.559369 | 0.001482 | 0.001573 | 0.001374 |
| identity_view.test | RUN | 0.445836 | 1.272335 | 1.449138 | 0.001481 | 0.001544 | 0.001459 |
| vector_comparison.test | RUN | 0.277639 | 0.690153 | 0.839017 | 0.001458 | 0.001376 | 0.001406 |
| vector_construction.test | RUN | 0.278750 | 0.656817 | 0.839545 | 0.001490 | 0.001516 | 0.001476 |
| vector_conversion.test | RUN | 0.731142 | 2.884370 | 3.530762 | 0.001672 | 0.001544 | 0.001432 |
| vector_copy.test | RUN | 0.419261 | 1.237469 | 1.469067 | 0.001511 | 0.001602 | 0.001241 |
| vector_iterator.test | RUN | 0.272148 | 0.700208 | 0.807468 | 0.001753 | 0.001459 | 0.001339 |
| vector_make.test | RUN | 0.290076 | 0.705977 | 0.852680 | 0.001497 | 0.001467 | 0.001383 |
| vector_misc.test | RUN | 0.362046 | 0.899470 | 1.047852 | 0.001422 | 0.001425 | 0.001390 |
| vector_move.test | RUN | 0.282622 | 0.712090 | 0.819354 | 0.001560 | 0.001454 | 0.001433 |
| vector_mutate.test | RUN | 0.249300 | 0.582170 | 0.755021 | 0.001460 | 0.001231 | 0.001308 |
| vector_n.test | RUN | 0.306888 | 0.732401 | 0.957905 | 0.001688 | 0.001516 | 0.001420 |
| vector_nest.test | RUN | 1.077425 | 4.499144 | 5.206726 | 0.001666 | 0.001480 | 0.001407 |
| vector_hash.test | RUN | 0.372896 | 1.275104 | 1.109513 | 0.001728 | 0.001597 | 0.001269 |
| vector_tie.test | RUN | 0.267928 | 0.636141 | 0.789733 | 0.001598 | 0.001500 | 0.001384 |
| vector_traits__maybe_variadic.test | RUN | 0.285491 | 0.772977 | 0.828461 | 0.001645 | 0.001662 | 0.001415 |
| vector_traits__no_variadic.test | RUN | 0.314392 | 0.795784 | 0.863463 | 0.001562 | 0.001412 | 0.001357 |
| vector_value_at.test | RUN | 0.256670 | 0.602709 | 0.742887 | 0.001476 | 0.001438 | 0.001399 |
| zip_view.test | RUN | 0.519361 | 1.421114 | 1.841134 | 0.001512 | 0.001378 | 0.001440 |
| zip_view2.test | RUN | 0.428980 | 1.136447 | 1.409899 | 0.001425 | 0.001391 | 0.001191 |
| zip_view_ignore.test | RUN | 0.400588 | 1.033158 | 1.295925 | 0.001687 | 0.001419 | 0.001521 |
| repetitive_view.test | RUN | 0.669622 | 1.871056 | 2.428287 | 0.001652 | 0.001499 | 0.001453 |
| deduce_sequence.test | RUN | 0.325522 | 0.794976 | 1.030665 | 0.001611 | 0.001520 | 0.001364 |
| adapt_adt_named.test | RUN | 0.389687 | 1.110755 | 1.227173 | 0.001537 | 0.001472 | 0.001268 |
| adapt_adt_named_empty.test | RUN | 0.339015 | 0.882082 | 1.011180 | 0.001678 | 0.001429 | 0.001423 |
| adapt_adt.test | RUN | 0.447818 | 1.477751 | 1.469672 | 0.001644 | 0.001504 | 0.001490 |
| adapt_adt_empty.test | RUN | 0.336082 | 0.917923 | 1.041922 | 0.001725 | 0.001639 | 0.001436 |
| adapt_assoc_adt_named.test | RUN | 0.442203 | 1.167418 | 1.335964 | 0.001514 | 0.001601 | 0.001244 |
| adapt_assoc_adt_named_empty.test | RUN | 0.338553 | 0.903076 | 1.017739 | 0.001656 | 0.001475 | 0.001495 |
| adapt_assoc_adt.test | RUN | 0.447651 | 1.192620 | 1.394722 | 0.001478 | 0.001479 | 0.001410 |
| adapt_assoc_adt_empty.test | RUN | 0.340586 | 0.899958 | 1.023273 | 0.001529 | 0.001490 | 0.001434 |
| adapt_assoc_struct_named.test | RUN | 0.426194 | 1.135828 | 1.313450 | 0.001604 | 0.001496 | 0.001394 |
| adapt_assoc_struct_named_empty.test | RUN | 0.343848 | 0.889924 | 1.023428 | 0.001638 | 0.001644 | 0.001462 |
| adapt_assoc_struct.test | RUN | 0.385454 | 1.071773 | 1.233491 | 0.001421 | 0.001556 | 0.001389 |
| adapt_assoc_struct_empty.test | RUN | 0.336255 | 0.894656 | 1.020356 | 0.001682 | 0.001538 | 0.001408 |
| adapt_assoc_tpl_adt.test | RUN | 0.458842 | 1.239052 | 1.435110 | 0.001641 | 0.001502 | 0.001536 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.346139 | 0.894022 | 1.024191 | 0.001622 | 0.001497 | 0.001562 |
| adapt_assoc_tpl_struct.test | RUN | 0.370903 | 1.044506 | 1.195499 | 0.001513 | 0.001527 | 0.001412 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.333090 | 0.916212 | 1.030031 | 0.001622 | 0.001542 | 0.001502 |
| adapt_struct_named.test | RUN | 0.379481 | 1.082266 | 1.192357 | 0.001559 | 0.001545 | 0.001444 |
| adapt_struct_named_empty.test | RUN | 0.332566 | 0.886518 | 1.025964 | 0.001520 | 0.001527 | 0.001422 |
| adapt_struct.test | RUN | 0.417607 | 1.239804 | 1.367609 | 0.001454 | 0.001640 | 0.001413 |
| adapt_struct_empty.test | RUN | 0.336735 | 0.893565 | 1.022354 | 0.001691 | 0.001546 | 0.001412 |
| adapt_tpl_adt.test | RUN | 0.439806 | 1.421100 | 1.428656 | 0.001548 | 0.001446 | 0.001456 |
| adapt_tpl_adt_empty.test | RUN | 0.342958 | 0.894707 | 1.017861 | 0.001620 | 0.001570 | 0.001403 |
| adapt_tpl_struct.test | RUN | 0.359299 | 1.008881 | 1.140888 | 0.001691 | 0.001577 | 0.001275 |
| adapt_tpl_struct_empty.test | RUN | 0.342272 | 0.890251 | 1.023437 | 0.001696 | 0.001584 | 0.001335 |
| adt_attribute_proxy.test | RUN | 0.376567 | 0.892067 | 1.096429 | 0.001606 | 0.001597 | 0.001396 |
| define_struct.test | RUN | 0.465558 | 1.243979 | 1.441902 | 0.001702 | 0.001479 | 0.001446 |
| define_struct_empty.test | RUN | 0.400866 | 1.012587 | 1.185402 | 0.001661 | 0.001483 | 0.001406 |
| define_struct_move.test | RUN | 0.260132 | 0.571617 | 0.701207 | 0.001709 | 0.001527 | 0.001238 |
| define_struct_inline.test | RUN | 0.483550 | 1.470174 | 1.615397 | 0.001639 | 0.001518 | 0.001373 |
| define_struct_inline_empty.test | RUN | 0.406418 | 1.041599 | 1.178808 | 0.001570 | 0.001540 | 0.001392 |
| define_struct_inline_move.test | RUN | 0.260218 | 0.566317 | 0.725834 | 0.001492 | 0.001576 | 0.001445 |
| define_assoc_struct.test | RUN | 0.444852 | 1.157514 | 1.357063 | 0.001654 | 0.001580 | 0.001468 |
| define_assoc_struct_empty.test | RUN | 0.406568 | 1.011149 | 1.193399 | 0.001696 | 0.001606 | 0.001434 |
| define_assoc_struct_move.test | RUN | 0.264783 | 0.563246 | 0.722310 | 0.001624 | 0.001494 | 0.001439 |
| define_tpl_struct.test | RUN | 0.450833 | 1.177565 | 1.369278 | 0.001615 | 0.001502 | 0.001366 |
| define_tpl_struct_empty.test | RUN | 0.399940 | 1.021049 | 1.179014 | 0.001661 | 0.001498 | 0.001544 |
| define_tpl_struct_move.test | RUN | 0.262909 | 0.591872 | 0.711127 | 0.001696 | 0.001358 | 0.001462 |
| define_tpl_struct_inline.test | RUN | 0.472395 | 1.385839 | 1.491362 | 0.001719 | 0.001630 | 0.001432 |
| define_tpl_struct_inline_empty.test | RUN | 0.409474 | 1.038952 | 1.193788 | 0.001731 | 0.001594 | 0.001426 |
| define_tpl_struct_inline_move.test | RUN | 0.256858 | 0.565234 | 0.727944 | 0.001439 | 0.001501 | 0.001449 |
| define_assoc_tpl_struct.test | RUN | 0.446283 | 1.186101 | 1.396931 | 0.001606 | 0.001604 | 0.001477 |
| define_assoc_tpl_struct_empty.test | RUN | 0.406130 | 1.023137 | 1.207364 | 0.001514 | 0.001474 | 0.001344 |
| define_assoc_tpl_struct_move.test | RUN | 0.264616 | 0.587004 | 0.706118 | 0.001712 | 0.001566 | 0.001445 |
| std_tuple.test | RUN | 0.272410 | 0.637276 | 0.791140 | 0.001397 | 0.001652 | 0.001407 |
| std_tuple_iterator.test | RUN | 0.265565 | 0.685642 | 0.818708 | 0.001657 | 0.001524 | 0.001254 |
| ref_vector.test | RUN | 0.303506 | 0.701162 | 0.850689 | 0.001703 | 0.001496 | 0.001402 |
| flatten_view.test | RUN | 0.323316 | 0.862135 | 1.028234 | 0.001660 | 0.001445 | 0.001360 |
| github-159.test | COMPILE | 0.147452 | 0.317400 | 0.373409 | — | — | — |
| github-176.test | RUN | 0.300152 | 0.757058 | 0.855854 | 0.001673 | 0.001533 | 0.001456 |
| size.test | COMPILE | 0.252694 | 0.541974 | 0.682919 | — | — | — |
| fused.test | RUN | 0.355831 | 0.825210 | 1.023650 | 0.001542 | 0.001520 | 0.001413 |
| fused_function_object.test | RUN | 0.274639 | 0.624944 | 0.773984 | 0.001652 | 0.001384 | 0.001423 |
| fused_procedure.test | RUN | 0.345672 | 0.789372 | 0.974280 | 0.001696 | 0.001475 | 0.001401 |
| unfused.test | RUN | 0.271732 | 0.630279 | 0.784540 | 0.001448 | 0.001511 | 0.001424 |
| unfused_typed.test | RUN | 0.282693 | 0.687895 | 0.828059 | 0.001533 | 0.001581 | 0.001402 |
| make_fused.test | RUN | 0.360383 | 0.811165 | 1.007644 | 0.001602 | 0.001486 | 0.001357 |
| make_fused_function_object.test | RUN | 0.268022 | 0.629739 | 0.768840 | 0.001401 | 0.001416 | 0.001438 |
| make_fused_procedure.test | RUN | 0.356207 | 0.791642 | 0.966809 | 0.001570 | 0.001459 | 0.001552 |
| make_unfused.test | RUN | 0.274316 | 0.618433 | 0.791649 | 0.001694 | 0.001599 | 0.001397 |
| invoke.test | RUN | 0.684579 | 2.243336 | 2.632920 | 0.001702 | 0.001430 | 0.001475 |
| invoke_function_object.test | RUN | 0.343653 | 0.806914 | 1.000389 | 0.001720 | 0.001582 | 0.001515 |
| invoke_procedure.test | RUN | 0.558470 | 1.673585 | 1.974116 | 0.001466 | 0.001405 | 0.001407 |
| swap.test | RUN | 0.418320 | 1.024404 | 1.249498 | 0.001643 | 0.001524 | 0.001410 |
| is_sequence.test | COMPILE | 0.069446 | 0.146461 | 0.153890 | — | — | — |
| is_view.test | COMPILE | 0.066747 | 0.144635 | 0.154848 | — | — | — |
| pair_deque.test | COMPILE | 0.150220 | 0.339058 | 0.380302 | — | — | — |
| pair_list.test | COMPILE | 0.147240 | 0.322945 | 0.374366 | — | — | — |
| pair_map.test | COMPILE | 0.155913 | 0.338985 | 0.395215 | — | — | — |
| pair_set.test | COMPILE | 0.155335 | 0.339609 | 0.384924 | — | — | — |
| pair_vector.test | COMPILE | 0.150774 | 0.333232 | 0.384916 | — | — | — |
| pair_nest.test | COMPILE | 0.062566 | 0.134780 | 0.151282 | — | — | — |
| index_sequence.test | COMPILE | 0.051419 | 0.092607 | 0.107839 | — | — | — |
| and.test | COMPILE | 0.039263 | 0.070657 | 0.076545 | — | — | — |
| tag_of.test | COMPILE | 0.068845 | 0.141155 | 0.149087 | — | — | — |
| unused.test | COMPILE | 0.035475 | 0.090670 | 0.088156 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.067937 | 0.131374 | 0.135626 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.039207 | 0.101747 | 0.129177 | — | — | — |
| quick.test | RUN | 0.173136 | 0.398579 | 0.474119 | 0.000566 | 0.001163 | 0.000941 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.000×, 1.000× | 1.002× |
| clang | 1.010× | 1.003×, 1.018× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000992s | 0.001022s | 0.000954s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000978s | 0.000987s | 0.001003s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000960s | 0.001007s | 0.001004s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000977s | 0.000958s | 0.000982s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000979s | 0.000963s | 0.000986s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001008s | 0.000959s | 0.001027s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001000s | 0.000942s | 0.001024s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000992s | 0.000942s | 0.001006s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001003s | 0.000988s | 0.001018s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000992s | 0.000978s | 0.000992s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001003s | 0.000976s | 0.001000s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000978s | 0.000995s | 0.001003s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000982s | 0.000953s | 0.001006s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001006s | 0.001009s | 0.000974s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001002s | 0.001017s | 0.000956s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000959s | 0.000975s | 0.001014s | byte equality observed |
| adapt_struct.test | 10 | 0.000975s | 0.000975s | 0.000991s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000940s | 0.000982s | 0.000966s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000961s | 0.000936s | 0.000976s | byte equality observed |
| adapt_struct_named_empty.test | 9 | 0.000976s | 0.000988s | 0.000990s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000962s | 0.000964s | 0.000981s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001039s | 0.000937s | 0.000985s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000961s | 0.001035s | 0.000947s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000996s | 0.000955s | 0.000969s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000961s | 0.000966s | 0.000943s | byte equality observed |
| all.test | 10 | 0.000970s | 0.000978s | 0.000989s | byte equality observed |
| any.test | 10 | 0.000931s | 0.000945s | 0.000962s | byte equality observed |
| array.test | 10 | 0.000946s | 0.000966s | 0.000936s | byte equality observed |
| as_deque.test | 10 | 0.000965s | 0.000955s | 0.000928s | byte equality observed |
| as_list.test | 10 | 0.000999s | 0.000958s | 0.000979s | byte equality observed |
| as_map.test | 10 | 0.000993s | 0.000986s | 0.000999s | byte equality observed |
| as_map_assoc.test | 10 | 0.000994s | 0.000967s | 0.000965s | byte equality observed |
| as_set.test | 10 | 0.000959s | 0.001003s | 0.000976s | byte equality observed |
| as_vector.test | 10 | 0.000944s | 0.000999s | 0.000999s | byte equality observed |
| back_extended_deque.test | 10 | 0.000946s | 0.000919s | 0.000974s | byte equality observed |
| boost_array.test | 10 | 0.000945s | 0.000939s | 0.000934s | byte equality observed |
| boost_tuple.test | 10 | 0.000962s | 0.000973s | 0.000943s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000949s | 0.000957s | 0.001021s | byte equality observed |
| clear.test | 10 | 0.000965s | 0.000981s | 0.000960s | byte equality observed |
| cons.test | 10 | 0.000970s | 0.000991s | 0.000984s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001015s | 0.000959s | 0.000993s | byte equality observed |
| convert_deque.test | 10 | 0.000956s | 0.000927s | 0.000957s | byte equality observed |
| convert_list.test | 10 | 0.000937s | 0.000969s | 0.001001s | byte equality observed |
| convert_std_pair.test | 10 | 0.000972s | 0.000955s | 0.000961s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000976s | 0.000954s | 0.000965s | byte equality observed |
| convert_vector.test | 10 | 0.000970s | 0.000954s | 0.000960s | byte equality observed |
| copy.test | 10 | 0.000944s | 0.000937s | 0.000956s | byte equality observed |
| count.test | 10 | 0.000968s | 0.000998s | 0.000961s | byte equality observed |
| count_if.test | 10 | 0.000977s | 0.000928s | 0.000968s | byte equality observed |
| deduce_sequence.test | 10 | 0.000947s | 0.000916s | 0.000956s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000960s | 0.001022s | 0.000982s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000950s | 0.000990s | 0.000984s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000936s | 0.000957s | 0.000932s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000987s | 0.000939s | 0.000956s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000981s | 0.000981s | 0.000984s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000994s | 0.000953s | 0.001045s | byte equality observed |
| define_struct.test | 10 | 0.000956s | 0.000957s | 0.000982s | byte equality observed |
| define_struct_empty.test | 10 | 0.000997s | 0.000979s | 0.001005s | byte equality observed |
| define_struct_inline.test | 10 | 0.001017s | 0.000971s | 0.000982s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000992s | 0.000998s | 0.001021s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000952s | 0.000938s | 0.000965s | byte equality observed |
| define_struct_move.test | 10 | 0.000935s | 0.000937s | 0.000982s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001002s | 0.000993s | 0.000976s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000949s | 0.000967s | 0.000982s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000994s | 0.000975s | 0.000986s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000991s | 0.000982s | 0.001003s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000952s | 0.000961s | 0.000996s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000971s | 0.000917s | 0.000949s | byte equality observed |
| deque_comparison.test | 10 | 0.000944s | 0.000925s | 0.000940s | byte equality observed |
| deque_construction.test | 10 | 0.000956s | 0.000921s | 0.000956s | byte equality observed |
| deque_copy.test | 10 | 0.000992s | 0.000925s | 0.000968s | byte equality observed |
| deque_hash.test | 10 | 0.000978s | 0.000940s | 0.000953s | byte equality observed |
| deque_iterator.test | 10 | 0.000949s | 0.000931s | 0.001009s | byte equality observed |
| deque_make.test | 10 | 0.000951s | 0.000974s | 0.000935s | byte equality observed |
| deque_misc.test | 10 | 0.000969s | 0.000935s | 0.000958s | byte equality observed |
| deque_move.test | 10 | 0.000966s | 0.000970s | 0.000980s | byte equality observed |
| deque_mutate.test | 10 | 0.000968s | 0.000970s | 0.001017s | byte equality observed |
| deque_nest.test | 10 | 0.000960s | 0.000919s | 0.000952s | byte equality observed |
| deque_tie.test | 10 | 0.000967s | 0.000967s | 0.000957s | byte equality observed |
| deque_value_at.test | 10 | 0.000946s | 0.000947s | 0.000988s | byte equality observed |
| erase.test | 10 | 0.000980s | 0.000969s | 0.000953s | byte equality observed |
| erase_key.test | 10 | 0.000993s | 0.001010s | 0.001025s | byte equality observed |
| filter.test | 10 | 0.000983s | 0.000961s | 0.000999s | byte equality observed |
| filter_if.test | 10 | 0.001012s | 0.000965s | 0.001000s | byte equality observed |
| filter_view.test | 10 | 0.000997s | 0.000987s | 0.000989s | byte equality observed |
| find.test | 10 | 0.000979s | 0.000993s | 0.000991s | byte equality observed |
| find_if.test | 10 | 0.001003s | 0.000974s | 0.001021s | byte equality observed |
| flatten.test | 10 | 0.000997s | 0.000970s | 0.000963s | byte equality observed |
| flatten_view.test | 10 | 0.000997s | 0.000985s | 0.000974s | byte equality observed |
| fold.test | 10 | 0.000985s | 0.000979s | 0.001009s | byte equality observed |
| for_each.test | 10 | 0.000991s | 0.000978s | 0.000989s | byte equality observed |
| front_extended_deque.test | 10 | 0.000947s | 0.000950s | 0.000991s | byte equality observed |
| fused.test | 10 | 0.000935s | 0.000904s | 0.000941s | byte equality observed |
| fused_function_object.test | 10 | 0.001001s | 0.000922s | 0.000987s | byte equality observed |
| fused_procedure.test | 10 | 0.000945s | 0.000949s | 0.000982s | byte equality observed |
| github-176.test | 10 | 0.000954s | 0.000944s | 0.000954s | byte equality observed |
| hash.test | 10 | 0.000989s | 0.000989s | 0.001039s | byte equality observed |
| identity_view.test | 10 | 0.000969s | 0.000951s | 0.000971s | byte equality observed |
| insert.test | 10 | 0.001003s | 0.000992s | 0.001007s | byte equality observed |
| insert_range.test | 10 | 0.000994s | 0.001010s | 0.001021s | byte equality observed |
| invoke.test | 10 | 0.000985s | 0.000968s | 0.000946s | byte equality observed |
| invoke_function_object.test | 10 | 0.000940s | 0.000907s | 0.000988s | byte equality observed |
| invoke_procedure.test | 10 | 0.000948s | 0.000972s | 0.000970s | byte equality observed |
| io.test | 10 | 0.001080s | 0.001038s | 0.001092s | byte equality observed |
| iter_fold.test | 10 | 0.000980s | 0.000950s | 0.001030s | byte equality observed |
| iterator_range.test | 10 | 0.000977s | 0.001016s | 0.000976s | byte equality observed |
| join.test | 10 | 0.000963s | 0.000917s | 0.000966s | byte equality observed |
| joint_view.test | 10 | 0.001002s | 0.001005s | 0.000987s | byte equality observed |
| list_comparison.test | 10 | 0.000962s | 0.000959s | 0.000995s | byte equality observed |
| list_construction.test | 10 | 0.000953s | 0.000965s | 0.000956s | byte equality observed |
| list_copy.test | 10 | 0.000935s | 0.000977s | 0.000975s | byte equality observed |
| list_hash.test | 10 | 0.000968s | 0.000943s | 0.000960s | byte equality observed |
| list_iterator.test | 10 | 0.000962s | 0.000981s | 0.000944s | byte equality observed |
| list_make.test | 10 | 0.000932s | 0.000956s | 0.000955s | byte equality observed |
| list_misc.test | 10 | 0.000947s | 0.000981s | 0.000996s | byte equality observed |
| list_mutate.test | 10 | 0.000924s | 0.000924s | 0.000963s | byte equality observed |
| list_nest.test | 10 | 0.000948s | 0.000963s | 0.000979s | byte equality observed |
| list_tie.test | 10 | 0.000940s | 0.000942s | 0.000964s | byte equality observed |
| list_value_at.test | 10 | 0.000961s | 0.000933s | 0.000993s | byte equality observed |
| make_fused.test | 10 | 0.000940s | 0.000945s | 0.000979s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000956s | 0.000955s | 0.000971s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000936s | 0.000939s | 0.000918s | byte equality observed |
| make_list.test | 10 | 0.000955s | 0.000944s | 0.000957s | byte equality observed |
| make_unfused.test | 10 | 0.000952s | 0.000955s | 0.000989s | byte equality observed |
| make_vector.test | 10 | 0.000965s | 0.000983s | 0.001000s | byte equality observed |
| map.test | 10 | 0.000953s | 0.000956s | 0.000949s | byte equality observed |
| map_comparison.test | 10 | 0.000968s | 0.000973s | 0.000995s | byte equality observed |
| map_construction.test | 10 | 0.000934s | 0.000939s | 0.000946s | byte equality observed |
| map_copy.test | 10 | 0.000942s | 0.000962s | 0.000952s | byte equality observed |
| map_misc.test | 10 | 0.000949s | 0.000938s | 0.001014s | byte equality observed |
| map_move.test | 10 | 0.000967s | 0.000953s | 0.000971s | byte equality observed |
| map_mutate.test | 10 | 0.000974s | 0.000940s | 0.000973s | byte equality observed |
| map_tie.test | 10 | 0.000936s | 0.000933s | 0.000981s | byte equality observed |
| move.test | 10 | 0.000943s | 0.000963s | 0.000973s | byte equality observed |
| nil.test | 10 | 0.000936s | 0.000961s | 0.000970s | byte equality observed |
| none.test | 10 | 0.000948s | 0.000973s | 0.000962s | byte equality observed |
| nview.test | 10 | 0.000927s | 0.000967s | 0.000998s | byte equality observed |
| pop_back.test | 10 | 0.001000s | 0.000946s | 0.000988s | byte equality observed |
| pop_front.test | 10 | 0.000996s | 0.000983s | 0.001027s | byte equality observed |
| push_back.test | 10 | 0.000981s | 0.000979s | 0.001051s | byte equality observed |
| push_front.test | 10 | 0.001014s | 0.000970s | 0.000990s | byte equality observed |
| quick.test | 10 | 0.000431s | 0.000940s | 0.000996s | byte equality observed |
| ref_vector.test | 10 | 0.000954s | 0.000943s | 0.000943s | byte equality observed |
| remove.test | 10 | 0.000985s | 0.000990s | 0.001007s | byte equality observed |
| remove_if.test | 10 | 0.000960s | 0.000975s | 0.001033s | byte equality observed |
| repetitive_view.test | 10 | 0.000935s | 0.000963s | 0.001031s | byte equality observed |
| replace.test | 10 | 0.000971s | 0.000968s | 0.001009s | byte equality observed |
| replace_if.test | 10 | 0.000972s | 0.001027s | 0.001008s | byte equality observed |
| reverse.test | 10 | 0.001013s | 0.001007s | 0.000973s | byte equality observed |
| reverse_fold.test | 10 | 0.000972s | 0.000986s | 0.000965s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000964s | 0.001009s | 0.001003s | byte equality observed |
| reverse_view.test | 10 | 0.000995s | 0.000983s | 0.001008s | byte equality observed |
| segmented_find.test | 10 | 0.000940s | 0.000974s | 0.000977s | byte equality observed |
| segmented_find_if.test | 10 | 0.000940s | 0.000934s | 0.000951s | byte equality observed |
| segmented_fold.test | 10 | 0.000962s | 0.000982s | 0.001005s | byte equality observed |
| segmented_for_each.test | 10 | 0.000987s | 0.000966s | 0.000987s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001023s | 0.000999s | 0.001023s | byte equality observed |
| set.test | 10 | 0.001016s | 0.000982s | 0.000942s | byte equality observed |
| single_view.test | 10 | 0.000952s | 0.000967s | 0.001008s | byte equality observed |
| std_array.test | 10 | 0.000977s | 0.000993s | 0.000960s | byte equality observed |
| std_pair.test | 10 | 0.000942s | 0.000946s | 0.001000s | byte equality observed |
| std_tuple.test | 10 | 0.000955s | 0.001012s | 0.000934s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000924s | 0.000917s | 0.000997s | byte equality observed |
| swap.test | 10 | 0.000937s | 0.000955s | 0.000978s | byte equality observed |
| transform.test | 10 | 0.000986s | 0.000940s | 0.001015s | byte equality observed |
| transform_view.test | 10 | 0.000979s | 0.000964s | 0.000989s | byte equality observed |
| tuple_comparison.test | 10 | 0.000976s | 0.000919s | 0.000970s | byte equality observed |
| tuple_construction.test | 10 | 0.000922s | 0.000980s | 0.000949s | byte equality observed |
| tuple_conversion.test | 10 | 0.000945s | 0.000919s | 0.000957s | byte equality observed |
| tuple_copy.test | 10 | 0.000947s | 0.000956s | 0.000963s | byte equality observed |
| tuple_element.test | 10 | 0.000948s | 0.000955s | 0.000983s | byte equality observed |
| tuple_hash.test | 10 | 0.000958s | 0.000941s | 0.000978s | byte equality observed |
| tuple_make.test | 10 | 0.000968s | 0.000929s | 0.000971s | byte equality observed |
| tuple_misc.test | 10 | 0.000942s | 0.000955s | 0.000951s | byte equality observed |
| tuple_mutate.test | 10 | 0.000945s | 0.000981s | 0.000947s | byte equality observed |
| tuple_nest.test | 10 | 0.000965s | 0.000975s | 0.000968s | byte equality observed |
| tuple_tie.test | 10 | 0.000926s | 0.000936s | 0.000982s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000953s | 0.000942s | 0.000999s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000941s | 0.000951s | 0.000995s | byte equality observed |
| unfused.test | 10 | 0.000973s | 0.000968s | 0.000953s | byte equality observed |
| unfused_typed.test | 10 | 0.000949s | 0.000949s | 0.000956s | byte equality observed |
| vector_comparison.test | 10 | 0.000940s | 0.000945s | 0.000957s | byte equality observed |
| vector_construction.test | 10 | 0.000945s | 0.000920s | 0.000956s | byte equality observed |
| vector_conversion.test | 10 | 0.000942s | 0.000915s | 0.000944s | byte equality observed |
| vector_copy.test | 10 | 0.000924s | 0.000964s | 0.000954s | byte equality observed |
| vector_hash.test | 10 | 0.000967s | 0.000934s | 0.000987s | byte equality observed |
| vector_iterator.test | 10 | 0.000976s | 0.000936s | 0.000958s | byte equality observed |
| vector_make.test | 10 | 0.000948s | 0.000965s | 0.001003s | byte equality observed |
| vector_misc.test | 10 | 0.001028s | 0.000994s | 0.000991s | byte equality observed |
| vector_move.test | 10 | 0.000938s | 0.000940s | 0.000960s | byte equality observed |
| vector_mutate.test | 10 | 0.000971s | 0.000933s | 0.000971s | byte equality observed |
| vector_n.test | 10 | 0.000955s | 0.000947s | 0.000976s | byte equality observed |
| vector_nest.test | 10 | 0.000963s | 0.000930s | 0.000970s | byte equality observed |
| vector_tie.test | 10 | 0.000948s | 0.000962s | 0.000942s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000951s | 0.000958s | 0.000986s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000931s | 0.000933s | 0.000981s | byte equality observed |
| vector_value_at.test | 10 | 0.000944s | 0.000938s | 0.000964s | byte equality observed |
| zip.test | 10 | 0.000931s | 0.000988s | 0.000944s | byte equality observed |
| zip2.test | 10 | 0.000925s | 0.000956s | 0.000981s | byte equality observed |
| zip_ignore.test | 10 | 0.000940s | 0.000978s | 0.000953s | byte equality observed |
| zip_view.test | 10 | 0.000945s | 0.000949s | 0.000982s | byte equality observed |
| zip_view2.test | 10 | 0.000965s | 0.000931s | 0.000991s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000950s | 0.000930s | 0.000936s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
