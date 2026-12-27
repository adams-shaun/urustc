# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.293010 | 0.598040 | 0.659835 | 0.001505 | 0.001386 | 0.001234 |
| any.test | RUN | 0.284141 | 0.570209 | 0.649483 | 0.001514 | 0.001537 | 0.001503 |
| clear.test | RUN | 0.206553 | 0.525304 | 0.537678 | 0.001476 | 0.001787 | 0.001450 |
| copy.test | RUN | 0.173674 | 0.385917 | 0.424612 | 0.001483 | 0.001497 | 0.001382 |
| count.test | RUN | 0.195640 | 0.446455 | 0.484100 | 0.001646 | 0.001756 | 0.001485 |
| count_if.test | RUN | 0.181556 | 0.416211 | 0.454139 | 0.001623 | 0.001698 | 0.001418 |
| erase.test | RUN | 0.262711 | 0.732081 | 0.739578 | 0.001365 | 0.001776 | 0.001418 |
| erase_key.test | RUN | 0.253328 | 0.725771 | 0.679839 | 0.001702 | 0.001523 | 0.001684 |
| filter.test | RUN | 0.233936 | 0.611814 | 0.634412 | 0.001923 | 0.001784 | 0.001571 |
| filter_if.test | RUN | 0.264005 | 0.728580 | 0.745697 | 0.001538 | 0.001844 | 0.001645 |
| find.test | RUN | 0.229601 | 0.489204 | 0.586159 | 0.001512 | 0.001570 | 0.001362 |
| find_if.test | RUN | 0.212062 | 0.445391 | 0.490950 | 0.001826 | 0.001677 | 0.001588 |
| fold.test | RUN | 0.236745 | 0.554764 | 0.623967 | 0.001542 | 0.001928 | 0.001528 |
| for_each.test | RUN | 0.208700 | 0.503171 | 0.540793 | 0.001566 | 0.001779 | 0.001641 |
| insert.test | RUN | 0.299597 | 0.884934 | 0.870259 | 0.001415 | 0.001602 | 0.001623 |
| insert_range.test | RUN | 0.297306 | 0.870433 | 0.873083 | 0.001664 | 0.001778 | 0.001398 |
| iter_fold.test | RUN | 0.352392 | 0.845881 | 1.055538 | 0.001668 | 0.001808 | 0.001566 |
| move.test | RUN | 0.180904 | 0.404495 | 0.448573 | 0.001728 | 0.001682 | 0.001637 |
| none.test | RUN | 0.287729 | 0.581887 | 0.659819 | 0.001674 | 0.001733 | 0.001636 |
| pop_back.test | RUN | 0.281239 | 0.796178 | 0.791690 | 0.001186 | 0.001783 | 0.001381 |
| pop_front.test | RUN | 0.238737 | 0.645022 | 0.627984 | 0.001742 | 0.001826 | 0.001419 |
| push_back.test | RUN | 0.287625 | 0.922068 | 0.859452 | 0.001726 | 0.001844 | 0.001370 |
| push_front.test | RUN | 0.258411 | 0.740015 | 0.720716 | 0.001802 | 0.001830 | 0.001398 |
| remove.test | RUN | 0.293803 | 0.871555 | 0.841682 | 0.001500 | 0.001893 | 0.001326 |
| remove_if.test | RUN | 0.260172 | 0.730080 | 0.738831 | 0.001747 | 0.001646 | 0.001467 |
| replace.test | RUN | 0.251667 | 0.710037 | 0.660727 | 0.001814 | 0.001782 | 0.001492 |
| replace_if.test | RUN | 0.248625 | 0.674579 | 0.647949 | 0.001837 | 0.001838 | 0.001271 |
| reverse_fold.test | RUN | 0.389042 | 0.962996 | 1.135140 | 0.001802 | 0.001858 | 0.001566 |
| reverse_iter_fold.test | RUN | 0.403319 | 0.991185 | 1.190432 | 0.001855 | 0.001665 | 0.001632 |
| reverse.test | RUN | 0.241761 | 0.720231 | 0.676450 | 0.001576 | 0.001733 | 0.001416 |
| segmented_for_each.test | RUN | 0.427793 | 1.349212 | 1.376579 | 0.001484 | 0.001917 | 0.001632 |
| segmented_find.test | RUN | 0.265460 | 0.683902 | 0.755954 | 0.001776 | 0.001731 | 0.001273 |
| segmented_find_if.test | RUN | 0.269608 | 0.711006 | 0.767838 | 0.001734 | 0.001484 | 0.001449 |
| segmented_fold.test | RUN | 0.338922 | 0.907997 | 0.983920 | 0.001759 | 0.001823 | 0.001442 |
| transform.test | RUN | 0.262027 | 0.731822 | 0.718527 | 0.001525 | 0.001837 | 0.001566 |
| join.test | RUN | 0.197438 | 0.452254 | 0.501388 | 0.001750 | 0.001842 | 0.001464 |
| zip.test | RUN | 0.344498 | 0.802887 | 0.934676 | 0.001679 | 0.001860 | 0.001388 |
| zip2.test | RUN | 0.329086 | 0.821748 | 0.876477 | 0.001595 | 0.001930 | 0.001440 |
| zip_ignore.test | RUN | 0.245184 | 0.558472 | 0.607940 | 0.001722 | 0.001366 | 0.001333 |
| flatten.test | RUN | 0.235289 | 0.619402 | 0.603226 | 0.001514 | 0.001807 | 0.001516 |
| ticket-5490.test | COMPILE | 0.126684 | 0.264878 | 0.272606 | — | — | — |
| as_deque.test | RUN | 0.243745 | 0.576753 | 0.698819 | 0.001642 | 0.001763 | 0.001506 |
| as_list.test | RUN | 0.265386 | 0.727445 | 0.750625 | 0.001539 | 0.001538 | 0.001264 |
| as_map.test | RUN | 0.258082 | 0.705122 | 0.704624 | 0.001449 | 0.001681 | 0.001444 |
| as_map_assoc.test | RUN | 0.267136 | 0.675945 | 0.679940 | 0.001411 | 0.001752 | 0.001370 |
| as_set.test | RUN | 0.295904 | 0.829227 | 0.873794 | 0.001555 | 0.001802 | 0.001343 |
| as_vector.test | RUN | 0.268019 | 0.766576 | 0.748199 | 0.001538 | 0.001577 | 0.001271 |
| boost_tuple.test | RUN | 0.259788 | 0.710000 | 0.732170 | 0.001494 | 0.001434 | 0.001373 |
| boost_tuple_iterator.test | RUN | 0.179845 | 0.421729 | 0.437331 | 0.001770 | 0.001653 | 0.001532 |
| cons.test | RUN | 0.334074 | 0.816115 | 0.850559 | 0.001697 | 0.001740 | 0.001426 |
| convert_boost_tuple.test | RUN | 0.211183 | 0.613331 | 0.570049 | 0.001454 | 0.001400 | 0.001307 |
| convert_deque.test | RUN | 0.213047 | 0.612492 | 0.569106 | 0.001261 | 0.001416 | 0.001208 |
| convert_list.test | RUN | 0.208929 | 0.630904 | 0.588572 | 0.001535 | 0.001466 | 0.001429 |
| convert_std_pair.test | RUN | 0.222067 | 0.635052 | 0.571296 | 0.001529 | 0.001646 | 0.001380 |
| convert_std_tuple.test | RUN | 0.209018 | 0.614531 | 0.558703 | 0.001514 | 0.001208 | 0.001087 |
| convert_vector.test | RUN | 0.212762 | 0.624069 | 0.568010 | 0.001412 | 0.001716 | 0.001309 |
| filter_view.test | RUN | 0.256240 | 0.664487 | 0.662911 | 0.001728 | 0.001540 | 0.001445 |
| hash.test | RUN | 0.257183 | 0.586719 | 0.634157 | 0.001678 | 0.001781 | 0.001236 |
| io.test | RUN | 0.274265 | 0.853459 | 0.762168 | 0.001595 | 0.001942 | 0.001525 |
| iterator_range.test | RUN | 0.241921 | 0.659983 | 0.635030 | 0.001662 | 0.001565 | 0.001450 |
| joint_view.test | RUN | 0.324387 | 1.049703 | 0.984044 | 0.001785 | 0.001722 | 0.001642 |
| list_comparison.test | RUN | 0.186592 | 0.450283 | 0.474046 | 0.001382 | 0.001537 | 0.001250 |
| list_construction.test | RUN | 0.183711 | 0.417488 | 0.462332 | 0.001469 | 0.001831 | 0.001375 |
| list_copy.test | RUN | 0.268075 | 0.764932 | 0.786684 | 0.001722 | 0.001651 | 0.001358 |
| list_iterator.test | RUN | 0.182836 | 0.418192 | 0.442014 | 0.001564 | 0.001722 | 0.001439 |
| list_hash.test | RUN | 0.256410 | 0.824128 | 0.637963 | 0.001562 | 0.001600 | 0.001346 |
| list_make.test | RUN | 0.201372 | 0.470762 | 0.497509 | 0.001602 | 0.001666 | 0.001470 |
| list_misc.test | RUN | 0.241922 | 0.550433 | 0.609018 | 0.001680 | 0.001716 | 0.001424 |
| list_mutate.test | RUN | 0.172519 | 0.369764 | 0.419882 | 0.001803 | 0.001815 | 0.001327 |
| list_nest.test | RUN | 0.322539 | 1.038543 | 1.098699 | 0.001222 | 0.001699 | 0.001428 |
| list_tie.test | RUN | 0.184623 | 0.407224 | 0.467068 | 0.001950 | 0.001710 | 0.001480 |
| list_value_at.test | RUN | 0.178997 | 0.408685 | 0.426635 | 0.001514 | 0.001722 | 0.001418 |
| deque_comparison.test | RUN | 0.186113 | 0.427938 | 0.457422 | 0.001544 | 0.001506 | 0.001498 |
| deque_construction.test | RUN | 0.188176 | 0.420949 | 0.477877 | 0.001652 | 0.001772 | 0.001472 |
| deque_copy.test | RUN | 0.262797 | 0.697192 | 0.727629 | 0.001550 | 0.001443 | 0.001502 |
| deque_iterator.test | RUN | 0.185499 | 0.451593 | 0.467960 | 0.001616 | 0.001421 | 0.001332 |
| deque_hash.test | RUN | 0.249745 | 0.780208 | 0.633849 | 0.001644 | 0.001834 | 0.001558 |
| deque_is_constructible.test | COMPILE | 0.098865 | 0.193313 | 0.209206 | — | — | — |
| deque_make.test | RUN | 0.190465 | 0.441223 | 0.480208 | 0.001638 | 0.001634 | 0.001505 |
| deque_misc.test | RUN | 0.237871 | 0.546636 | 0.592685 | 0.001385 | 0.001616 | 0.001169 |
| deque_move.test | RUN | 0.191070 | 0.460936 | 0.468330 | 0.001758 | 0.001741 | 0.001512 |
| deque_mutate.test | RUN | 0.172664 | 0.367185 | 0.406464 | 0.001339 | 0.001879 | 0.001637 |
| deque_nest.test | RUN | 0.485800 | 1.678109 | 1.857388 | 0.001703 | 0.001273 | 0.001598 |
| deque_tie.test | RUN | 0.180248 | 0.389174 | 0.449330 | 0.001589 | 0.001729 | 0.001087 |
| deque_value_at.test | RUN | 0.174628 | 0.390495 | 0.442428 | 0.001472 | 0.001580 | 0.001380 |
| front_extended_deque.test | RUN | 0.252081 | 0.562777 | 0.652677 | 0.001784 | 0.001781 | 0.001615 |
| back_extended_deque.test | RUN | 0.247334 | 0.607309 | 0.639511 | 0.001547 | 0.001784 | 0.001520 |
| make_list.test | RUN | 0.198576 | 0.476506 | 0.510790 | 0.001549 | 0.001601 | 0.001401 |
| make_vector.test | RUN | 0.200924 | 0.453458 | 0.530717 | 0.001576 | 0.001393 | 0.001495 |
| map.test | RUN | 0.273630 | 0.717031 | 0.704749 | 0.001543 | 0.001710 | 0.001400 |
| map_comparison.test | RUN | 0.194277 | 0.450917 | 0.483800 | 0.001565 | 0.001527 | 0.001314 |
| map_construction.test | RUN | 0.190977 | 0.448101 | 0.471995 | 0.001357 | 0.001646 | 0.001554 |
| map_copy.test | RUN | 0.220871 | 0.566138 | 0.564236 | 0.001747 | 0.001828 | 0.001415 |
| map_misc.test | RUN | 0.249611 | 0.538830 | 0.587859 | 0.001489 | 0.001780 | 0.001237 |
| map_move.test | RUN | 0.194992 | 0.462534 | 0.477022 | 0.001194 | 0.001760 | 0.001386 |
| map_mutate.test | RUN | 0.177197 | 0.406847 | 0.404873 | 0.001381 | 0.001518 | 0.001481 |
| map_tie.test | RUN | 0.182167 | 0.419183 | 0.434874 | 0.001737 | 0.001650 | 0.001373 |
| nil.test | RUN | 0.123891 | 0.267173 | 0.287399 | 0.001659 | 0.001756 | 0.001557 |
| nview.test | RUN | 0.236532 | 0.549906 | 0.613503 | 0.001788 | 0.001852 | 0.001490 |
| reverse_view.test | RUN | 0.298855 | 0.919066 | 0.880935 | 0.001444 | 0.001747 | 0.001376 |
| segmented_iterator_range.test | RUN | 0.370598 | 1.095033 | 1.111830 | 0.001762 | 0.001652 | 0.001347 |
| set.test | RUN | 0.235703 | 0.607663 | 0.625984 | 0.001784 | 0.001569 | 0.001293 |
| single_view.test | RUN | 0.215623 | 0.559114 | 0.570069 | 0.001735 | 0.001440 | 0.001473 |
| std_pair.test | RUN | 0.266033 | 0.717562 | 0.725401 | 0.001774 | 0.001542 | 0.001440 |
| boost_array.test | RUN | 0.225480 | 0.490664 | 0.534273 | 0.001682 | 0.001746 | 0.001472 |
| array.test | RUN | 0.219367 | 0.480750 | 0.530591 | 0.001586 | 0.004090 | 0.001346 |
| std_array.test | RUN | 0.218811 | 0.493848 | 0.506432 | 0.001782 | 0.001505 | 0.001296 |
| tuple_comparison.test | RUN | 0.202378 | 0.488486 | 0.485383 | 0.001719 | 0.001872 | 0.001426 |
| tuple_construction.test | RUN | 0.206921 | 0.461687 | 0.493647 | 0.001936 | 0.001517 | 0.001446 |
| tuple_conversion.test | RUN | 0.422079 | 1.428398 | 1.576047 | 0.001397 | 0.001810 | 0.001303 |
| tuple_copy.test | RUN | 0.281755 | 0.822087 | 0.831665 | 0.001510 | 0.001530 | 0.001164 |
| tuple_element.test | RUN | 0.191205 | 0.406863 | 0.463826 | 0.001662 | 0.001573 | 0.001507 |
| tuple_make.test | RUN | 0.212581 | 0.488306 | 0.508209 | 0.001759 | 0.001735 | 0.001455 |
| tuple_misc.test | RUN | 0.256898 | 0.584850 | 0.635351 | 0.001510 | 0.001678 | 0.001458 |
| tuple_mutate.test | RUN | 0.188945 | 0.384759 | 0.418145 | 0.001831 | 0.001454 | 0.001391 |
| tuple_nest.test | RUN | 0.697502 | 2.954880 | 3.130810 | 0.001504 | 0.001652 | 0.001485 |
| tuple_hash.test | RUN | 0.265023 | 0.828066 | 0.679855 | 0.001766 | 0.001542 | 0.001327 |
| tuple_tie.test | RUN | 0.202396 | 0.422603 | 0.463465 | 0.001704 | 0.001832 | 0.001312 |
| tuple_traits__maybe_variadic.test | RUN | 0.204888 | 0.518749 | 0.490882 | 0.001585 | 0.001808 | 0.001085 |
| tuple_traits__no_variadic.test | RUN | 0.227937 | 0.535352 | 0.551105 | 0.001758 | 0.001853 | 0.001403 |
| transform_view.test | RUN | 0.312427 | 0.903596 | 0.870949 | 0.001621 | 0.001653 | 0.001406 |
| identity_view.test | RUN | 0.292652 | 0.834784 | 0.812335 | 0.001716 | 0.001575 | 0.001466 |
| vector_comparison.test | RUN | 0.191928 | 0.450826 | 0.499304 | 0.001533 | 0.001353 | 0.001522 |
| vector_construction.test | RUN | 0.193849 | 0.439375 | 0.504929 | 0.001348 | 0.001507 | 0.001500 |
| vector_conversion.test | RUN | 0.488274 | 1.848582 | 2.081280 | 0.001746 | 0.001622 | 0.001371 |
| vector_copy.test | RUN | 0.273184 | 0.818007 | 0.828372 | 0.001787 | 0.001609 | 0.001324 |
| vector_iterator.test | RUN | 0.182806 | 0.430591 | 0.452250 | 0.001610 | 0.001554 | 0.001544 |
| vector_make.test | RUN | 0.192962 | 0.455071 | 0.479557 | 0.001440 | 0.001702 | 0.001516 |
| vector_misc.test | RUN | 0.244953 | 0.586226 | 0.622584 | 0.001423 | 0.001543 | 0.001394 |
| vector_move.test | RUN | 0.193671 | 0.452239 | 0.450386 | 0.001496 | 0.001629 | 0.001517 |
| vector_mutate.test | RUN | 0.173300 | 0.373619 | 0.401874 | 0.001387 | 0.001263 | 0.001534 |
| vector_n.test | RUN | 0.214429 | 0.468456 | 0.532974 | 0.001767 | 0.001590 | 0.001510 |
| vector_nest.test | RUN | 0.695017 | 3.111796 | 3.016500 | 0.001509 | 0.001651 | 0.001395 |
| vector_hash.test | RUN | 0.255863 | 0.812240 | 0.604184 | 0.001410 | 0.001831 | 0.001328 |
| vector_tie.test | RUN | 0.180375 | 0.402991 | 0.455300 | 0.001600 | 0.001620 | 0.001460 |
| vector_traits__maybe_variadic.test | RUN | 0.186225 | 0.478694 | 0.444605 | 0.001880 | 0.001769 | 0.001418 |
| vector_traits__no_variadic.test | RUN | 0.212104 | 0.515087 | 0.466342 | 0.001757 | 0.001745 | 0.001335 |
| vector_value_at.test | RUN | 0.180639 | 0.383245 | 0.427016 | 0.001480 | 0.001674 | 0.001293 |
| zip_view.test | RUN | 0.355213 | 0.902951 | 1.049517 | 0.001632 | 0.001388 | 0.001151 |
| zip_view2.test | RUN | 0.285906 | 0.707811 | 0.817300 | 0.001554 | 0.001657 | 0.001118 |
| zip_view_ignore.test | RUN | 0.263020 | 0.702681 | 0.714343 | 0.001371 | 0.001820 | 0.001360 |
| repetitive_view.test | RUN | 0.463837 | 1.223234 | 1.398491 | 0.001810 | 0.001700 | 0.001294 |
| deduce_sequence.test | RUN | 0.223698 | 0.534946 | 0.541224 | 0.001860 | 0.001590 | 0.001358 |
| adapt_adt_named.test | RUN | 0.258275 | 0.731290 | 0.681679 | 0.001586 | 0.001873 | 0.001509 |
| adapt_adt_named_empty.test | RUN | 0.233204 | 0.582252 | 0.581670 | 0.001798 | 0.001770 | 0.001210 |
| adapt_adt.test | RUN | 0.307343 | 0.956625 | 0.823423 | 0.001804 | 0.001742 | 0.001412 |
| adapt_adt_empty.test | RUN | 0.228853 | 0.565000 | 0.574785 | 0.001512 | 0.001800 | 0.001353 |
| adapt_assoc_adt_named.test | RUN | 0.291578 | 0.752596 | 0.733034 | 0.001497 | 0.001532 | 0.001374 |
| adapt_assoc_adt_named_empty.test | RUN | 0.232916 | 0.595743 | 0.571732 | 0.001768 | 0.001561 | 0.001376 |
| adapt_assoc_adt.test | RUN | 0.281843 | 0.774930 | 0.785486 | 0.001479 | 0.001558 | 0.001449 |
| adapt_assoc_adt_empty.test | RUN | 0.226045 | 0.577997 | 0.573905 | 0.001793 | 0.001871 | 0.001335 |
| adapt_assoc_struct_named.test | RUN | 0.270476 | 0.753427 | 0.740389 | 0.001428 | 0.001722 | 0.001182 |
| adapt_assoc_struct_named_empty.test | RUN | 0.215773 | 0.593182 | 0.574495 | 0.001525 | 0.001798 | 0.001343 |
| adapt_assoc_struct.test | RUN | 0.243914 | 0.734154 | 0.686690 | 0.001724 | 0.001642 | 0.001157 |
| adapt_assoc_struct_empty.test | RUN | 0.207748 | 0.588598 | 0.577027 | 0.001591 | 0.001595 | 0.001308 |
| adapt_assoc_tpl_adt.test | RUN | 0.290815 | 0.809281 | 0.800690 | 0.001897 | 0.004298 | 0.001289 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.216033 | 0.598074 | 0.574566 | 0.001739 | 0.001531 | 0.001536 |
| adapt_assoc_tpl_struct.test | RUN | 0.246691 | 0.708438 | 0.674439 | 0.001631 | 0.001875 | 0.001350 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.223412 | 0.629668 | 0.582511 | 0.001740 | 0.001537 | 0.001206 |
| adapt_struct_named.test | RUN | 0.258565 | 0.734465 | 0.678553 | 0.001833 | 0.001423 | 0.001491 |
| adapt_struct_named_empty.test | RUN | 0.231252 | 0.573993 | 0.588867 | 0.001828 | 0.001660 | 0.001170 |
| adapt_struct.test | RUN | 0.291751 | 0.793274 | 0.763883 | 0.001516 | 0.001820 | 0.001482 |
| adapt_struct_empty.test | RUN | 0.232224 | 0.579358 | 0.578590 | 0.001790 | 0.001736 | 0.001197 |
| adapt_tpl_adt.test | RUN | 0.302618 | 0.884909 | 0.849401 | 0.001143 | 0.001636 | 0.001438 |
| adapt_tpl_adt_empty.test | RUN | 0.227435 | 0.576649 | 0.605791 | 0.001673 | 0.001742 | 0.001342 |
| adapt_tpl_struct.test | RUN | 0.245453 | 0.657051 | 0.644114 | 0.001486 | 0.001581 | 0.001692 |
| adapt_tpl_struct_empty.test | RUN | 0.234189 | 0.593993 | 0.611682 | 0.001410 | 0.001751 | 0.001612 |
| adt_attribute_proxy.test | RUN | 0.252497 | 0.563973 | 0.647981 | 0.001772 | 0.001738 | 0.001357 |
| define_struct.test | RUN | 0.302861 | 0.765477 | 0.876590 | 0.001485 | 0.001725 | 0.001726 |
| define_struct_empty.test | RUN | 0.273838 | 0.645329 | 0.715627 | 0.001640 | 0.001396 | 0.001200 |
| define_struct_move.test | RUN | 0.180422 | 0.360758 | 0.420793 | 0.001752 | 0.001698 | 0.001248 |
| define_struct_inline.test | RUN | 0.328574 | 0.935991 | 0.942165 | 0.001634 | 0.001699 | 0.001452 |
| define_struct_inline_empty.test | RUN | 0.275898 | 0.655087 | 0.688417 | 0.001602 | 0.001558 | 0.001371 |
| define_struct_inline_move.test | RUN | 0.180091 | 0.349001 | 0.417044 | 0.001498 | 0.001710 | 0.001496 |
| define_assoc_struct.test | RUN | 0.304159 | 0.742963 | 0.778781 | 0.001792 | 0.001724 | 0.001433 |
| define_assoc_struct_empty.test | RUN | 0.268755 | 0.614074 | 0.674289 | 0.001755 | 0.003788 | 0.001403 |
| define_assoc_struct_move.test | RUN | 0.177560 | 0.348233 | 0.384203 | 0.001657 | 0.001396 | 0.001494 |
| define_tpl_struct.test | RUN | 0.296214 | 0.785975 | 0.760863 | 0.001443 | 0.001523 | 0.001297 |
| define_tpl_struct_empty.test | RUN | 0.279133 | 0.684809 | 0.665363 | 0.001641 | 0.001623 | 0.001377 |
| define_tpl_struct_move.test | RUN | 0.183495 | 0.415139 | 0.407589 | 0.001804 | 0.001534 | 0.001162 |
| define_tpl_struct_inline.test | RUN | 0.317758 | 0.859106 | 0.833484 | 0.001810 | 0.001475 | 0.001528 |
| define_tpl_struct_inline_empty.test | RUN | 0.274889 | 0.671177 | 0.654140 | 0.001649 | 0.001606 | 0.001486 |
| define_tpl_struct_inline_move.test | RUN | 0.186272 | 0.361146 | 0.401384 | 0.001786 | 0.003818 | 0.001377 |
| define_assoc_tpl_struct.test | RUN | 0.313005 | 0.789967 | 0.789721 | 0.002106 | 0.001704 | 0.001383 |
| define_assoc_tpl_struct_empty.test | RUN | 0.282332 | 0.623939 | 0.675588 | 0.001486 | 0.001391 | 0.001309 |
| define_assoc_tpl_struct_move.test | RUN | 0.179015 | 0.358475 | 0.398569 | 0.001719 | 0.001639 | 0.001478 |
| std_tuple.test | RUN | 0.189601 | 0.405560 | 0.434833 | 0.001592 | 0.001608 | 0.001393 |
| std_tuple_iterator.test | RUN | 0.191046 | 0.412800 | 0.440576 | 0.001493 | 0.001674 | 0.001405 |
| ref_vector.test | RUN | 0.206074 | 0.434765 | 0.475650 | 0.001618 | 0.001572 | 0.001424 |
| flatten_view.test | RUN | 0.224189 | 0.522426 | 0.570649 | 0.001744 | 0.001431 | 0.001232 |
| github-159.test | COMPILE | 0.099398 | 0.194217 | 0.202014 | — | — | — |
| github-176.test | RUN | 0.209184 | 0.477963 | 0.471117 | 0.001800 | 0.001588 | 0.001418 |
| size.test | COMPILE | 0.180485 | 0.321059 | 0.374461 | — | — | — |
| fused.test | RUN | 0.251908 | 0.504466 | 0.550790 | 0.001609 | 0.001724 | 0.001496 |
| fused_function_object.test | RUN | 0.189761 | 0.393350 | 0.428096 | 0.001492 | 0.001592 | 0.001408 |
| fused_procedure.test | RUN | 0.240849 | 0.475028 | 0.524432 | 0.001829 | 0.001498 | 0.001442 |
| unfused.test | RUN | 0.186866 | 0.405111 | 0.436410 | 0.001728 | 0.001616 | 0.001322 |
| unfused_typed.test | RUN | 0.201267 | 0.431666 | 0.452355 | 0.001788 | 0.001713 | 0.001403 |
| make_fused.test | RUN | 0.252016 | 0.505601 | 0.550393 | 0.001608 | 0.001398 | 0.001372 |
| make_fused_function_object.test | RUN | 0.189027 | 0.378625 | 0.417182 | 0.001553 | 0.001546 | 0.001358 |
| make_fused_procedure.test | RUN | 0.252447 | 0.491441 | 0.528067 | 0.001719 | 0.001638 | 0.001441 |
| make_unfused.test | RUN | 0.190863 | 0.392908 | 0.439318 | 0.001942 | 0.001586 | 0.001396 |
| invoke.test | RUN | 0.465079 | 1.356252 | 1.480526 | 0.001712 | 0.001465 | 0.001405 |
| invoke_function_object.test | RUN | 0.237216 | 0.501588 | 0.552983 | 0.001768 | 0.001681 | 0.001708 |
| invoke_procedure.test | RUN | 0.364922 | 1.008621 | 1.087686 | 0.001406 | 0.001564 | 0.001394 |
| swap.test | RUN | 0.287572 | 0.626946 | 0.700856 | 0.001627 | 0.001660 | 0.001559 |
| is_sequence.test | COMPILE | 0.047496 | 0.093401 | 0.094773 | — | — | — |
| is_view.test | COMPILE | 0.049403 | 0.095155 | 0.092304 | — | — | — |
| pair_deque.test | COMPILE | 0.101635 | 0.204072 | 0.224018 | — | — | — |
| pair_list.test | COMPILE | 0.098866 | 0.197441 | 0.205863 | — | — | — |
| pair_map.test | COMPILE | 0.101442 | 0.206357 | 0.224035 | — | — | — |
| pair_set.test | COMPILE | 0.102496 | 0.204511 | 0.216421 | — | — | — |
| pair_vector.test | COMPILE | 0.099763 | 0.201378 | 0.217084 | — | — | — |
| pair_nest.test | COMPILE | 0.044114 | 0.083727 | 0.086934 | — | — | — |
| index_sequence.test | COMPILE | 0.036538 | 0.060169 | 0.067067 | — | — | — |
| and.test | COMPILE | 0.028405 | 0.046919 | 0.051847 | — | — | — |
| tag_of.test | COMPILE | 0.045473 | 0.085841 | 0.090291 | — | — | — |
| unused.test | COMPILE | 0.027294 | 0.058438 | 0.056497 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.047551 | 0.085580 | 0.085310 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.031417 | 0.067085 | 0.073742 | — | — | — |
| quick.test | RUN | 0.138021 | 0.261584 | 0.262781 | 0.000602 | 0.001072 | 0.001011 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 0.989×, 1.020× | 0.997× |
| clang | 0.987× | 0.969×, 1.005× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000862s | 0.000862s | 0.000847s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000850s | 0.000844s | 0.000842s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000844s | 0.000849s | 0.000853s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000847s | 0.000837s | 0.000864s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000868s | 0.000856s | 0.000870s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000854s | 0.000865s | 0.000871s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000861s | 0.000847s | 0.000870s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000846s | 0.000834s | 0.000870s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000849s | 0.000845s | 0.000867s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000842s | 0.000854s | 0.000861s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000847s | 0.000850s | 0.000848s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000841s | 0.000850s | 0.000840s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000841s | 0.000849s | 0.000847s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000845s | 0.000842s | 0.000842s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000870s | 0.000879s | 0.000874s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000841s | 0.000886s | 0.000854s | byte equality observed |
| adapt_struct.test | 10 | 0.000860s | 0.000841s | 0.000877s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000852s | 0.000877s | 0.000849s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000840s | 0.000860s | 0.000867s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000840s | 0.000867s | 0.000862s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000855s | 0.000896s | 0.000870s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000838s | 0.000830s | 0.000863s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000851s | 0.000848s | 0.000863s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000840s | 0.000859s | 0.000876s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000831s | 0.000841s | 0.000853s | byte equality observed |
| all.test | 10 | 0.000826s | 0.000830s | 0.000846s | byte equality observed |
| any.test | 10 | 0.000815s | 0.000823s | 0.000857s | byte equality observed |
| array.test | 10 | 0.000822s | 0.000836s | 0.000849s | byte equality observed |
| as_deque.test | 10 | 0.000824s | 0.000811s | 0.000830s | byte equality observed |
| as_list.test | 10 | 0.000868s | 0.000862s | 0.000882s | byte equality observed |
| as_map.test | 10 | 0.000874s | 0.000898s | 0.000849s | byte equality observed |
| as_map_assoc.test | 10 | 0.000847s | 0.000853s | 0.000852s | byte equality observed |
| as_set.test | 10 | 0.000847s | 0.000867s | 0.000864s | byte equality observed |
| as_vector.test | 10 | 0.000879s | 0.000880s | 0.000869s | byte equality observed |
| back_extended_deque.test | 10 | 0.000835s | 0.000838s | 0.000837s | byte equality observed |
| boost_array.test | 10 | 0.000832s | 0.000842s | 0.000839s | byte equality observed |
| boost_tuple.test | 10 | 0.000858s | 0.000861s | 0.000870s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000828s | 0.000831s | 0.000819s | byte equality observed |
| clear.test | 10 | 0.000857s | 0.000859s | 0.000856s | byte equality observed |
| cons.test | 10 | 0.000863s | 0.000854s | 0.000863s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000842s | 0.000854s | 0.000848s | byte equality observed |
| convert_deque.test | 10 | 0.000839s | 0.000853s | 0.000838s | byte equality observed |
| convert_list.test | 10 | 0.000856s | 0.000843s | 0.000837s | byte equality observed |
| convert_std_pair.test | 10 | 0.000853s | 0.000864s | 0.000832s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000828s | 0.000837s | 0.000838s | byte equality observed |
| convert_vector.test | 10 | 0.000858s | 0.000848s | 0.000823s | byte equality observed |
| copy.test | 10 | 0.000835s | 0.000840s | 0.000826s | byte equality observed |
| count.test | 10 | 0.000829s | 0.000861s | 0.000825s | byte equality observed |
| count_if.test | 10 | 0.000865s | 0.000870s | 0.000830s | byte equality observed |
| deduce_sequence.test | 10 | 0.000849s | 0.000884s | 0.000843s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000858s | 0.000913s | 0.000855s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000857s | 0.000900s | 0.000835s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000835s | 0.000871s | 0.000829s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000851s | 0.000903s | 0.000862s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000850s | 0.000882s | 0.000849s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000831s | 0.000886s | 0.000819s | byte equality observed |
| define_struct.test | 10 | 0.000858s | 0.000875s | 0.000857s | byte equality observed |
| define_struct_empty.test | 10 | 0.000865s | 0.000880s | 0.000854s | byte equality observed |
| define_struct_inline.test | 10 | 0.000863s | 0.000868s | 0.000860s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000859s | 0.000858s | 0.000844s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000836s | 0.000842s | 0.000831s | byte equality observed |
| define_struct_move.test | 10 | 0.000844s | 0.000840s | 0.000849s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000864s | 0.000862s | 0.000843s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000871s | 0.000883s | 0.000869s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000859s | 0.000880s | 0.000853s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000835s | 0.000883s | 0.000851s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000827s | 0.000859s | 0.000829s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000856s | 0.000869s | 0.000842s | byte equality observed |
| deque_comparison.test | 10 | 0.000835s | 0.000866s | 0.000824s | byte equality observed |
| deque_construction.test | 10 | 0.000830s | 0.000849s | 0.000827s | byte equality observed |
| deque_copy.test | 10 | 0.000854s | 0.000877s | 0.000837s | byte equality observed |
| deque_hash.test | 10 | 0.000837s | 0.000868s | 0.000840s | byte equality observed |
| deque_iterator.test | 10 | 0.000837s | 0.000844s | 0.000836s | byte equality observed |
| deque_make.test | 10 | 0.000849s | 0.000847s | 0.000818s | byte equality observed |
| deque_misc.test | 10 | 0.000836s | 0.000846s | 0.000867s | byte equality observed |
| deque_move.test | 10 | 0.000862s | 0.000848s | 0.000837s | byte equality observed |
| deque_mutate.test | 10 | 0.000845s | 0.000862s | 0.000818s | byte equality observed |
| deque_nest.test | 10 | 0.000833s | 0.000829s | 0.000843s | byte equality observed |
| deque_tie.test | 10 | 0.000833s | 0.000818s | 0.000829s | byte equality observed |
| deque_value_at.test | 10 | 0.000833s | 0.000852s | 0.000835s | byte equality observed |
| erase.test | 10 | 0.000879s | 0.000871s | 0.000846s | byte equality observed |
| erase_key.test | 10 | 0.000864s | 0.000879s | 0.000860s | byte equality observed |
| filter.test | 10 | 0.000866s | 0.000848s | 0.000844s | byte equality observed |
| filter_if.test | 10 | 0.000861s | 0.000847s | 0.000857s | byte equality observed |
| filter_view.test | 10 | 0.000850s | 0.000873s | 0.000851s | byte equality observed |
| find.test | 10 | 0.000867s | 0.000849s | 0.000860s | byte equality observed |
| find_if.test | 10 | 0.000865s | 0.000857s | 0.000835s | byte equality observed |
| flatten.test | 10 | 0.000862s | 0.000841s | 0.000860s | byte equality observed |
| flatten_view.test | 10 | 0.000844s | 0.000844s | 0.000841s | byte equality observed |
| fold.test | 10 | 0.000873s | 0.000877s | 0.000869s | byte equality observed |
| for_each.test | 10 | 0.000856s | 0.000858s | 0.000882s | byte equality observed |
| front_extended_deque.test | 10 | 0.000855s | 0.000851s | 0.000852s | byte equality observed |
| fused.test | 10 | 0.000859s | 0.000843s | 0.000841s | byte equality observed |
| fused_function_object.test | 10 | 0.000847s | 0.000843s | 0.000848s | byte equality observed |
| fused_procedure.test | 10 | 0.000837s | 0.000849s | 0.000834s | byte equality observed |
| github-176.test | 10 | 0.000842s | 0.000837s | 0.000853s | byte equality observed |
| hash.test | 10 | 0.000849s | 0.000825s | 0.000831s | byte equality observed |
| identity_view.test | 10 | 0.000871s | 0.000858s | 0.000838s | byte equality observed |
| insert.test | 10 | 0.000891s | 0.000872s | 0.000854s | byte equality observed |
| insert_range.test | 10 | 0.000884s | 0.000858s | 0.000878s | byte equality observed |
| invoke.test | 10 | 0.000845s | 0.000852s | 0.000848s | byte equality observed |
| invoke_function_object.test | 10 | 0.000864s | 0.000832s | 0.000824s | byte equality observed |
| invoke_procedure.test | 10 | 0.000833s | 0.000821s | 0.000834s | byte equality observed |
| io.test | 10 | 0.000955s | 0.000951s | 0.000963s | byte equality observed |
| iter_fold.test | 10 | 0.000842s | 0.000868s | 0.000854s | byte equality observed |
| iterator_range.test | 10 | 0.000865s | 0.000866s | 0.000862s | byte equality observed |
| join.test | 10 | 0.000823s | 0.000851s | 0.000830s | byte equality observed |
| joint_view.test | 10 | 0.000885s | 0.000897s | 0.000887s | byte equality observed |
| list_comparison.test | 10 | 0.000825s | 0.000832s | 0.000821s | byte equality observed |
| list_construction.test | 10 | 0.000839s | 0.000818s | 0.000827s | byte equality observed |
| list_copy.test | 10 | 0.000842s | 0.000820s | 0.000860s | byte equality observed |
| list_hash.test | 10 | 0.000840s | 0.000837s | 0.000858s | byte equality observed |
| list_iterator.test | 10 | 0.000837s | 0.000825s | 0.000825s | byte equality observed |
| list_make.test | 10 | 0.000837s | 0.000833s | 0.000827s | byte equality observed |
| list_misc.test | 10 | 0.000846s | 0.000830s | 0.000839s | byte equality observed |
| list_mutate.test | 10 | 0.000840s | 0.000836s | 0.000827s | byte equality observed |
| list_nest.test | 10 | 0.000846s | 0.000830s | 0.000866s | byte equality observed |
| list_tie.test | 10 | 0.000833s | 0.000860s | 0.000843s | byte equality observed |
| list_value_at.test | 10 | 0.000829s | 0.000834s | 0.000833s | byte equality observed |
| make_fused.test | 10 | 0.000819s | 0.000824s | 0.000831s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000837s | 0.000828s | 0.000845s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000823s | 0.000827s | 0.000858s | byte equality observed |
| make_list.test | 10 | 0.000823s | 0.000859s | 0.000858s | byte equality observed |
| make_unfused.test | 10 | 0.000835s | 0.000832s | 0.000871s | byte equality observed |
| make_vector.test | 10 | 0.000832s | 0.000815s | 0.000855s | byte equality observed |
| map.test | 10 | 0.000852s | 0.000870s | 0.000858s | byte equality observed |
| map_comparison.test | 10 | 0.000839s | 0.000842s | 0.000842s | byte equality observed |
| map_construction.test | 10 | 0.000832s | 0.000820s | 0.000844s | byte equality observed |
| map_copy.test | 10 | 0.000854s | 0.000836s | 0.000852s | byte equality observed |
| map_misc.test | 10 | 0.000831s | 0.000847s | 0.000834s | byte equality observed |
| map_move.test | 10 | 0.000843s | 0.000859s | 0.000848s | byte equality observed |
| map_mutate.test | 10 | 0.000821s | 0.000848s | 0.000840s | byte equality observed |
| map_tie.test | 10 | 0.000822s | 0.000819s | 0.000822s | byte equality observed |
| move.test | 10 | 0.000836s | 0.000868s | 0.000840s | byte equality observed |
| nil.test | 10 | 0.000826s | 0.000828s | 0.000851s | byte equality observed |
| none.test | 10 | 0.000826s | 0.000827s | 0.000847s | byte equality observed |
| nview.test | 10 | 0.000834s | 0.000864s | 0.000839s | byte equality observed |
| pop_back.test | 10 | 0.000865s | 0.000879s | 0.000861s | byte equality observed |
| pop_front.test | 10 | 0.000872s | 0.000851s | 0.000857s | byte equality observed |
| push_back.test | 10 | 0.000877s | 0.000869s | 0.000863s | byte equality observed |
| push_front.test | 10 | 0.000868s | 0.000860s | 0.000866s | byte equality observed |
| quick.test | 10 | 0.000396s | 0.000805s | 0.000819s | byte equality observed |
| ref_vector.test | 10 | 0.000850s | 0.000869s | 0.000850s | byte equality observed |
| remove.test | 10 | 0.000874s | 0.000887s | 0.000869s | byte equality observed |
| remove_if.test | 10 | 0.000867s | 0.000861s | 0.000873s | byte equality observed |
| repetitive_view.test | 10 | 0.000828s | 0.000822s | 0.000827s | byte equality observed |
| replace.test | 10 | 0.000853s | 0.000849s | 0.000850s | byte equality observed |
| replace_if.test | 10 | 0.000887s | 0.000875s | 0.000873s | byte equality observed |
| reverse.test | 10 | 0.000859s | 0.000873s | 0.000850s | byte equality observed |
| reverse_fold.test | 10 | 0.000853s | 0.000851s | 0.000857s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000850s | 0.000853s | 0.000861s | byte equality observed |
| reverse_view.test | 10 | 0.000860s | 0.000871s | 0.000854s | byte equality observed |
| segmented_find.test | 10 | 0.000831s | 0.000838s | 0.000840s | byte equality observed |
| segmented_find_if.test | 10 | 0.000832s | 0.000852s | 0.000843s | byte equality observed |
| segmented_fold.test | 10 | 0.000863s | 0.000878s | 0.000868s | byte equality observed |
| segmented_for_each.test | 10 | 0.000865s | 0.000867s | 0.000846s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000868s | 0.000883s | 0.000873s | byte equality observed |
| set.test | 10 | 0.000876s | 0.000865s | 0.000846s | byte equality observed |
| single_view.test | 10 | 0.000874s | 0.000875s | 0.000868s | byte equality observed |
| std_array.test | 10 | 0.000838s | 0.000848s | 0.000832s | byte equality observed |
| std_pair.test | 10 | 0.000872s | 0.000871s | 0.000854s | byte equality observed |
| std_tuple.test | 10 | 0.000837s | 0.000843s | 0.000822s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000824s | 0.000850s | 0.000815s | byte equality observed |
| swap.test | 10 | 0.000847s | 0.000845s | 0.000836s | byte equality observed |
| transform.test | 10 | 0.000871s | 0.000849s | 0.000865s | byte equality observed |
| transform_view.test | 10 | 0.000875s | 0.000869s | 0.000885s | byte equality observed |
| tuple_comparison.test | 10 | 0.000840s | 0.000815s | 0.000845s | byte equality observed |
| tuple_construction.test | 10 | 0.000836s | 0.000876s | 0.000827s | byte equality observed |
| tuple_conversion.test | 10 | 0.000832s | 0.000857s | 0.000855s | byte equality observed |
| tuple_copy.test | 10 | 0.000827s | 0.000846s | 0.000814s | byte equality observed |
| tuple_element.test | 10 | 0.000835s | 0.000828s | 0.000827s | byte equality observed |
| tuple_hash.test | 10 | 0.000827s | 0.000839s | 0.000818s | byte equality observed |
| tuple_make.test | 10 | 0.000846s | 0.000867s | 0.000829s | byte equality observed |
| tuple_misc.test | 10 | 0.000837s | 0.000836s | 0.000842s | byte equality observed |
| tuple_mutate.test | 10 | 0.000836s | 0.000849s | 0.000829s | byte equality observed |
| tuple_nest.test | 10 | 0.000847s | 0.000828s | 0.000835s | byte equality observed |
| tuple_tie.test | 10 | 0.000832s | 0.000821s | 0.000832s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000866s | 0.000823s | 0.000822s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000845s | 0.000819s | 0.000845s | byte equality observed |
| unfused.test | 10 | 0.000863s | 0.000819s | 0.000831s | byte equality observed |
| unfused_typed.test | 10 | 0.000823s | 0.000820s | 0.000826s | byte equality observed |
| vector_comparison.test | 10 | 0.000838s | 0.000843s | 0.000839s | byte equality observed |
| vector_construction.test | 10 | 0.000831s | 0.000820s | 0.000821s | byte equality observed |
| vector_conversion.test | 10 | 0.000846s | 0.000836s | 0.000855s | byte equality observed |
| vector_copy.test | 10 | 0.000846s | 0.000813s | 0.000832s | byte equality observed |
| vector_hash.test | 10 | 0.000862s | 0.000862s | 0.000837s | byte equality observed |
| vector_iterator.test | 10 | 0.000846s | 0.000850s | 0.000846s | byte equality observed |
| vector_make.test | 10 | 0.000851s | 0.000853s | 0.000830s | byte equality observed |
| vector_misc.test | 10 | 0.000831s | 0.000839s | 0.000839s | byte equality observed |
| vector_move.test | 10 | 0.000843s | 0.000849s | 0.000844s | byte equality observed |
| vector_mutate.test | 10 | 0.000834s | 0.000853s | 0.000816s | byte equality observed |
| vector_n.test | 10 | 0.000849s | 0.000859s | 0.000860s | byte equality observed |
| vector_nest.test | 10 | 0.000838s | 0.000854s | 0.000827s | byte equality observed |
| vector_tie.test | 10 | 0.000835s | 0.000842s | 0.000844s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000850s | 0.000835s | 0.000841s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000833s | 0.000842s | 0.000843s | byte equality observed |
| vector_value_at.test | 10 | 0.000826s | 0.000827s | 0.000825s | byte equality observed |
| zip.test | 10 | 0.000824s | 0.000833s | 0.000856s | byte equality observed |
| zip2.test | 10 | 0.000830s | 0.000826s | 0.000828s | byte equality observed |
| zip_ignore.test | 10 | 0.000862s | 0.000834s | 0.000833s | byte equality observed |
| zip_view.test | 10 | 0.000836s | 0.000856s | 0.000830s | byte equality observed |
| zip_view2.test | 10 | 0.000841s | 0.000844s | 0.000841s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000834s | 0.000835s | 0.000834s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
