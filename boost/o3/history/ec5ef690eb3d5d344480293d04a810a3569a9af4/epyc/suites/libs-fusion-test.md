# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.288508 | 0.593116 | 0.701680 | 0.001504 | 0.001388 | 0.001469 |
| any.test | RUN | 0.277186 | 0.569655 | 0.646680 | 0.001652 | 0.001304 | 0.001514 |
| clear.test | RUN | 0.202115 | 0.521751 | 0.551754 | 0.001504 | 0.001675 | 0.001395 |
| copy.test | RUN | 0.170112 | 0.383789 | 0.435380 | 0.001330 | 0.001621 | 0.001552 |
| count.test | RUN | 0.194114 | 0.418397 | 0.504970 | 0.001610 | 0.001828 | 0.001561 |
| count_if.test | RUN | 0.180183 | 0.394645 | 0.474559 | 0.001497 | 0.001769 | 0.001599 |
| erase.test | RUN | 0.257443 | 0.706579 | 0.759196 | 0.001532 | 0.001720 | 0.001403 |
| erase_key.test | RUN | 0.256227 | 0.704292 | 0.722483 | 0.001425 | 0.001502 | 0.001475 |
| filter.test | RUN | 0.224706 | 0.589271 | 0.647090 | 0.001857 | 0.001706 | 0.001554 |
| filter_if.test | RUN | 0.246656 | 0.688255 | 0.773022 | 0.001410 | 0.001450 | 0.001672 |
| find.test | RUN | 0.216499 | 0.486597 | 0.579795 | 0.001603 | 0.001496 | 0.001397 |
| find_if.test | RUN | 0.206619 | 0.425166 | 0.531913 | 0.001509 | 0.001631 | 0.001539 |
| fold.test | RUN | 0.226300 | 0.526136 | 0.657554 | 0.001747 | 0.001731 | 0.001368 |
| for_each.test | RUN | 0.202049 | 0.485854 | 0.573394 | 0.001431 | 0.001854 | 0.001520 |
| insert.test | RUN | 0.296401 | 0.883945 | 0.926019 | 0.001521 | 0.001667 | 0.001448 |
| insert_range.test | RUN | 0.284743 | 0.868973 | 0.930873 | 0.001728 | 0.001555 | 0.001478 |
| iter_fold.test | RUN | 0.336553 | 0.841265 | 1.093062 | 0.001658 | 0.001765 | 0.001584 |
| move.test | RUN | 0.174148 | 0.406631 | 0.478161 | 0.001780 | 0.001670 | 0.001515 |
| none.test | RUN | 0.274123 | 0.570191 | 0.685845 | 0.001682 | 0.001981 | 0.001388 |
| pop_back.test | RUN | 0.273561 | 0.768625 | 0.826480 | 0.001459 | 0.001498 | 0.001473 |
| pop_front.test | RUN | 0.234108 | 0.626308 | 0.647713 | 0.001746 | 0.001680 | 0.001569 |
| push_back.test | RUN | 0.284275 | 0.902902 | 0.893853 | 0.001532 | 0.001883 | 0.001605 |
| push_front.test | RUN | 0.258150 | 0.741573 | 0.762498 | 0.001630 | 0.001792 | 0.001425 |
| remove.test | RUN | 0.278702 | 0.839585 | 0.891012 | 0.001436 | 0.001806 | 0.001517 |
| remove_if.test | RUN | 0.254834 | 0.720108 | 0.772561 | 0.001773 | 0.001618 | 0.001588 |
| replace.test | RUN | 0.246653 | 0.682082 | 0.699010 | 0.001652 | 0.001840 | 0.001439 |
| replace_if.test | RUN | 0.239432 | 0.650539 | 0.693599 | 0.001908 | 0.001850 | 0.001278 |
| reverse_fold.test | RUN | 0.372095 | 0.932189 | 1.214501 | 0.001646 | 0.001802 | 0.001452 |
| reverse_iter_fold.test | RUN | 0.381976 | 0.984824 | 1.263893 | 0.002067 | 0.001652 | 0.001632 |
| reverse.test | RUN | 0.237933 | 0.689613 | 0.709442 | 0.001690 | 0.001788 | 0.001473 |
| segmented_for_each.test | RUN | 0.406785 | 1.279754 | 1.448329 | 0.001450 | 0.001668 | 0.001662 |
| segmented_find.test | RUN | 0.257635 | 0.694616 | 0.812705 | 0.001734 | 0.001554 | 0.001413 |
| segmented_find_if.test | RUN | 0.258833 | 0.674378 | 0.809994 | 0.001691 | 0.001197 | 0.001513 |
| segmented_fold.test | RUN | 0.318408 | 0.885468 | 1.046726 | 0.001790 | 0.001794 | 0.001504 |
| transform.test | RUN | 0.252722 | 0.720794 | 0.767310 | 0.001546 | 0.001639 | 0.001593 |
| join.test | RUN | 0.187381 | 0.438906 | 0.533339 | 0.001742 | 0.001700 | 0.001554 |
| zip.test | RUN | 0.324260 | 0.812630 | 1.024595 | 0.001559 | 0.001715 | 0.001620 |
| zip2.test | RUN | 0.310385 | 0.784370 | 0.967577 | 0.001618 | 0.001597 | 0.001316 |
| zip_ignore.test | RUN | 0.240921 | 0.531850 | 0.642781 | 0.001525 | 0.001412 | 0.001598 |
| flatten.test | RUN | 0.221267 | 0.593791 | 0.675298 | 0.001406 | 0.001728 | 0.001421 |
| ticket-5490.test | COMPILE | 0.117209 | 0.251596 | 0.293668 | — | — | — |
| as_deque.test | RUN | 0.223232 | 0.548371 | 0.692698 | 0.001514 | 0.001681 | 0.001584 |
| as_list.test | RUN | 0.251760 | 0.687943 | 0.765226 | 0.001595 | 0.001605 | 0.001584 |
| as_map.test | RUN | 0.249099 | 0.672865 | 0.757300 | 0.001475 | 0.001395 | 0.001340 |
| as_map_assoc.test | RUN | 0.241711 | 0.637137 | 0.720197 | 0.001426 | 0.001697 | 0.001479 |
| as_set.test | RUN | 0.285485 | 0.801614 | 0.882587 | 0.001480 | 0.001592 | 0.001383 |
| as_vector.test | RUN | 0.258754 | 0.703808 | 0.790139 | 0.001463 | 0.001326 | 0.001671 |
| boost_tuple.test | RUN | 0.254616 | 0.689690 | 0.783903 | 0.001369 | 0.001493 | 0.001682 |
| boost_tuple_iterator.test | RUN | 0.174727 | 0.415124 | 0.471049 | 0.001612 | 0.001343 | 0.001616 |
| cons.test | RUN | 0.333441 | 0.797100 | 0.946033 | 0.001499 | 0.001638 | 0.001525 |
| convert_boost_tuple.test | RUN | 0.208283 | 0.598003 | 0.611412 | 0.001684 | 0.001664 | 0.001672 |
| convert_deque.test | RUN | 0.210699 | 0.606611 | 0.622845 | 0.001451 | 0.001345 | 0.001374 |
| convert_list.test | RUN | 0.209994 | 0.603091 | 0.630036 | 0.001311 | 0.001367 | 0.001437 |
| convert_std_pair.test | RUN | 0.217208 | 0.605806 | 0.623489 | 0.001601 | 0.001522 | 0.001473 |
| convert_std_tuple.test | RUN | 0.204865 | 0.589446 | 0.611466 | 0.001407 | 0.001457 | 0.001410 |
| convert_vector.test | RUN | 0.208573 | 0.590627 | 0.624786 | 0.001192 | 0.001368 | 0.001463 |
| filter_view.test | RUN | 0.245359 | 0.638407 | 0.718952 | 0.001786 | 0.001579 | 0.001506 |
| hash.test | RUN | 0.253333 | 0.566657 | 0.674056 | 0.001589 | 0.001696 | 0.001656 |
| io.test | RUN | 0.266587 | 0.810042 | 0.852623 | 0.001518 | 0.001977 | 0.001844 |
| iterator_range.test | RUN | 0.231454 | 0.607548 | 0.700181 | 0.001492 | 0.001643 | 0.001522 |
| joint_view.test | RUN | 0.319210 | 0.995497 | 0.999236 | 0.001766 | 0.001598 | 0.001577 |
| list_comparison.test | RUN | 0.176411 | 0.408732 | 0.489336 | 0.001544 | 0.001661 | 0.001642 |
| list_construction.test | RUN | 0.173046 | 0.411235 | 0.484180 | 0.001161 | 0.001488 | 0.001605 |
| list_copy.test | RUN | 0.259335 | 0.722672 | 0.839414 | 0.001576 | 0.001369 | 0.001679 |
| list_iterator.test | RUN | 0.179432 | 0.406051 | 0.466552 | 0.001645 | 0.001526 | 0.001471 |
| list_hash.test | RUN | 0.240579 | 0.801666 | 0.708431 | 0.001496 | 0.001742 | 0.001535 |
| list_make.test | RUN | 0.187536 | 0.451902 | 0.521567 | 0.001774 | 0.001601 | 0.001090 |
| list_misc.test | RUN | 0.235897 | 0.546550 | 0.659441 | 0.001522 | 0.001739 | 0.001579 |
| list_mutate.test | RUN | 0.170676 | 0.364247 | 0.437504 | 0.001423 | 0.001589 | 0.001582 |
| list_nest.test | RUN | 0.320673 | 1.036149 | 1.174822 | 0.001507 | 0.001490 | 0.001596 |
| list_tie.test | RUN | 0.178102 | 0.402830 | 0.495485 | 0.001636 | 0.001514 | 0.001538 |
| list_value_at.test | RUN | 0.179848 | 0.393113 | 0.446585 | 0.001453 | 0.001610 | 0.001276 |
| deque_comparison.test | RUN | 0.181657 | 0.444581 | 0.525959 | 0.001347 | 0.001476 | 0.001429 |
| deque_construction.test | RUN | 0.183976 | 0.404744 | 0.487857 | 0.001713 | 0.001738 | 0.001363 |
| deque_copy.test | RUN | 0.252214 | 0.692586 | 0.780800 | 0.001452 | 0.001415 | 0.001510 |
| deque_iterator.test | RUN | 0.177682 | 0.431220 | 0.476471 | 0.001600 | 0.001470 | 0.001620 |
| deque_hash.test | RUN | 0.248371 | 0.770947 | 0.695174 | 0.001436 | 0.001688 | 0.001525 |
| deque_is_constructible.test | COMPILE | 0.096344 | 0.194500 | 0.229695 | — | — | — |
| deque_make.test | RUN | 0.183504 | 0.433371 | 0.511716 | 0.001726 | 0.001676 | 0.001508 |
| deque_misc.test | RUN | 0.231997 | 0.535131 | 0.609474 | 0.001415 | 0.001501 | 0.001413 |
| deque_move.test | RUN | 0.183837 | 0.453990 | 0.509014 | 0.001296 | 0.001413 | 0.001702 |
| deque_mutate.test | RUN | 0.166421 | 0.364038 | 0.435752 | 0.001445 | 0.001588 | 0.001581 |
| deque_nest.test | RUN | 0.481773 | 1.607630 | 1.965431 | 0.001788 | 0.001610 | 0.001634 |
| deque_tie.test | RUN | 0.169463 | 0.389157 | 0.471235 | 0.001674 | 0.001607 | 0.001456 |
| deque_value_at.test | RUN | 0.169804 | 0.362144 | 0.451584 | 0.001533 | 0.001580 | 0.001174 |
| front_extended_deque.test | RUN | 0.235925 | 0.541311 | 0.710077 | 0.001766 | 0.001652 | 0.001548 |
| back_extended_deque.test | RUN | 0.235929 | 0.535632 | 0.695195 | 0.001415 | 0.001545 | 0.001301 |
| make_list.test | RUN | 0.189260 | 0.459283 | 0.547965 | 0.001647 | 0.001733 | 0.001547 |
| make_vector.test | RUN | 0.191799 | 0.454084 | 0.568664 | 0.001500 | 0.001630 | 0.001465 |
| map.test | RUN | 0.253830 | 0.683153 | 0.751200 | 0.001709 | 0.001606 | 0.001658 |
| map_comparison.test | RUN | 0.182290 | 0.429909 | 0.511661 | 0.001663 | 0.001706 | 0.001526 |
| map_construction.test | RUN | 0.187513 | 0.435292 | 0.508003 | 0.001483 | 0.001530 | 0.001656 |
| map_copy.test | RUN | 0.220011 | 0.517923 | 0.625496 | 0.001654 | 0.001690 | 0.001503 |
| map_misc.test | RUN | 0.236009 | 0.541719 | 0.629480 | 0.001694 | 0.001607 | 0.001309 |
| map_move.test | RUN | 0.180543 | 0.457427 | 0.516726 | 0.001458 | 0.001454 | 0.001604 |
| map_mutate.test | RUN | 0.173697 | 0.375526 | 0.456160 | 0.001413 | 0.001438 | 0.001653 |
| map_tie.test | RUN | 0.170141 | 0.368940 | 0.460155 | 0.001481 | 0.001610 | 0.001417 |
| nil.test | RUN | 0.118680 | 0.256984 | 0.317699 | 0.001660 | 0.001661 | 0.001514 |
| nview.test | RUN | 0.227088 | 0.534874 | 0.641615 | 0.001676 | 0.001697 | 0.001544 |
| reverse_view.test | RUN | 0.306098 | 0.859964 | 0.950237 | 0.001752 | 0.001758 | 0.001438 |
| segmented_iterator_range.test | RUN | 0.355739 | 1.018864 | 1.204633 | 0.001784 | 0.001497 | 0.001307 |
| set.test | RUN | 0.216701 | 0.590993 | 0.679746 | 0.001391 | 0.001738 | 0.001609 |
| single_view.test | RUN | 0.206288 | 0.540229 | 0.629406 | 0.001693 | 0.001586 | 0.001513 |
| std_pair.test | RUN | 0.259281 | 0.687528 | 0.763496 | 0.001576 | 0.001547 | 0.001334 |
| boost_array.test | RUN | 0.217364 | 0.471553 | 0.587146 | 0.001665 | 0.001622 | 0.001537 |
| array.test | RUN | 0.211538 | 0.479034 | 0.570371 | 0.001476 | 0.001444 | 0.001454 |
| std_array.test | RUN | 0.217713 | 0.485806 | 0.570124 | 0.001687 | 0.001420 | 0.001349 |
| tuple_comparison.test | RUN | 0.195619 | 0.447813 | 0.521026 | 0.001591 | 0.001510 | 0.001541 |
| tuple_construction.test | RUN | 0.197163 | 0.446001 | 0.522278 | 0.002037 | 0.001608 | 0.001404 |
| tuple_conversion.test | RUN | 0.413614 | 1.387555 | 1.721342 | 0.001424 | 0.001601 | 0.001329 |
| tuple_copy.test | RUN | 0.275146 | 0.823225 | 0.888595 | 0.001756 | 0.001256 | 0.001539 |
| tuple_element.test | RUN | 0.173889 | 0.430217 | 0.498145 | 0.001379 | 0.001424 | 0.001456 |
| tuple_make.test | RUN | 0.203972 | 0.493344 | 0.543680 | 0.001714 | 0.001583 | 0.001464 |
| tuple_misc.test | RUN | 0.248142 | 0.574212 | 0.695127 | 0.001563 | 0.001596 | 0.001451 |
| tuple_mutate.test | RUN | 0.178287 | 0.377375 | 0.460279 | 0.001738 | 0.001739 | 0.001525 |
| tuple_nest.test | RUN | 0.653324 | 2.846622 | 3.303954 | 0.001422 | 0.001589 | 0.001536 |
| tuple_hash.test | RUN | 0.253677 | 0.782325 | 0.725865 | 0.001727 | 0.001375 | 0.001384 |
| tuple_tie.test | RUN | 0.186124 | 0.431990 | 0.492652 | 0.001690 | 0.001747 | 0.001404 |
| tuple_traits__maybe_variadic.test | RUN | 0.195878 | 0.501578 | 0.527098 | 0.001506 | 0.001564 | 0.001567 |
| tuple_traits__no_variadic.test | RUN | 0.229377 | 0.509275 | 0.562756 | 0.001740 | 0.001726 | 0.001520 |
| transform_view.test | RUN | 0.293895 | 0.852919 | 0.939286 | 0.001406 | 0.001420 | 0.001340 |
| identity_view.test | RUN | 0.278122 | 0.792487 | 0.866044 | 0.001473 | 0.001410 | 0.001644 |
| vector_comparison.test | RUN | 0.179852 | 0.453284 | 0.522392 | 0.001520 | 0.001636 | 0.001568 |
| vector_construction.test | RUN | 0.182432 | 0.400030 | 0.543471 | 0.001619 | 0.001616 | 0.001562 |
| vector_conversion.test | RUN | 0.464028 | 1.795381 | 2.204073 | 0.001700 | 0.001518 | 0.001499 |
| vector_copy.test | RUN | 0.268273 | 0.773518 | 0.906718 | 0.001406 | 0.001639 | 0.001406 |
| vector_iterator.test | RUN | 0.176073 | 0.437307 | 0.456572 | 0.001585 | 0.001566 | 0.001472 |
| vector_make.test | RUN | 0.189553 | 0.446502 | 0.495635 | 0.001497 | 0.001522 | 0.001634 |
| vector_misc.test | RUN | 0.229207 | 0.537186 | 0.670495 | 0.001685 | 0.001411 | 0.001506 |
| vector_move.test | RUN | 0.182854 | 0.477915 | 0.483666 | 0.001358 | 0.001466 | 0.001446 |
| vector_mutate.test | RUN | 0.164664 | 0.369873 | 0.427739 | 0.001404 | 0.001470 | 0.001521 |
| vector_n.test | RUN | 0.229970 | 0.453267 | 0.580514 | 0.001756 | 0.001587 | 0.001594 |
| vector_nest.test | RUN | 0.664103 | 2.993950 | 3.263411 | 0.001823 | 0.001573 | 0.001386 |
| vector_hash.test | RUN | 0.237633 | 0.776572 | 0.655255 | 0.001376 | 0.001679 | 0.001202 |
| vector_tie.test | RUN | 0.176201 | 0.407401 | 0.480420 | 0.001415 | 0.001630 | 0.001439 |
| vector_traits__maybe_variadic.test | RUN | 0.186130 | 0.452422 | 0.518260 | 0.001816 | 0.001568 | 0.001555 |
| vector_traits__no_variadic.test | RUN | 0.198579 | 0.495882 | 0.516538 | 0.001578 | 0.001608 | 0.001271 |
| vector_value_at.test | RUN | 0.168641 | 0.364802 | 0.452476 | 0.001629 | 0.001633 | 0.001548 |
| zip_view.test | RUN | 0.349616 | 0.869203 | 1.128558 | 0.001777 | 0.001588 | 0.001623 |
| zip_view2.test | RUN | 0.276782 | 0.705694 | 0.846554 | 0.001421 | 0.001422 | 0.001492 |
| zip_view_ignore.test | RUN | 0.259460 | 0.634510 | 0.753418 | 0.001634 | 0.001528 | 0.001586 |
| repetitive_view.test | RUN | 0.455005 | 1.193789 | 1.458488 | 0.001504 | 0.001678 | 0.001432 |
| deduce_sequence.test | RUN | 0.222800 | 0.481662 | 0.577544 | 0.001711 | 0.001658 | 0.001408 |
| adapt_adt_named.test | RUN | 0.254023 | 0.717848 | 0.762366 | 0.001481 | 0.001695 | 0.001525 |
| adapt_adt_named_empty.test | RUN | 0.226300 | 0.563591 | 0.605907 | 0.001609 | 0.001590 | 0.001544 |
| adapt_adt.test | RUN | 0.284208 | 0.921997 | 0.893436 | 0.001772 | 0.001725 | 0.001374 |
| adapt_adt_empty.test | RUN | 0.220242 | 0.572057 | 0.624791 | 0.001474 | 0.001716 | 0.001596 |
| adapt_assoc_adt_named.test | RUN | 0.282905 | 0.731070 | 0.804115 | 0.001478 | 0.001735 | 0.001436 |
| adapt_assoc_adt_named_empty.test | RUN | 0.222761 | 0.579641 | 0.616555 | 0.001754 | 0.001706 | 0.001270 |
| adapt_assoc_adt.test | RUN | 0.293429 | 0.772879 | 0.867244 | 0.001475 | 0.001532 | 0.001554 |
| adapt_assoc_adt_empty.test | RUN | 0.222916 | 0.550984 | 0.621394 | 0.001743 | 0.001704 | 0.001542 |
| adapt_assoc_struct_named.test | RUN | 0.287447 | 0.757558 | 0.814437 | 0.001357 | 0.001534 | 0.001427 |
| adapt_assoc_struct_named_empty.test | RUN | 0.218582 | 0.603310 | 0.613733 | 0.001580 | 0.001907 | 0.001545 |
| adapt_assoc_struct.test | RUN | 0.251962 | 0.720234 | 0.752306 | 0.001628 | 0.001705 | 0.001535 |
| adapt_assoc_struct_empty.test | RUN | 0.218289 | 0.593462 | 0.615221 | 0.001464 | 0.001721 | 0.001511 |
| adapt_assoc_tpl_adt.test | RUN | 0.296819 | 0.800461 | 0.885061 | 0.001538 | 0.001790 | 0.001684 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.227631 | 0.582547 | 0.610995 | 0.001713 | 0.001698 | 0.001594 |
| adapt_assoc_tpl_struct.test | RUN | 0.244331 | 0.696451 | 0.723320 | 0.001428 | 0.001537 | 0.001239 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.219752 | 0.576235 | 0.635189 | 0.001626 | 0.001628 | 0.001332 |
| adapt_struct_named.test | RUN | 0.247300 | 0.718885 | 0.750535 | 0.001551 | 0.001644 | 0.001647 |
| adapt_struct_named_empty.test | RUN | 0.224008 | 0.566532 | 0.623597 | 0.001488 | 0.001461 | 0.001600 |
| adapt_struct.test | RUN | 0.273771 | 0.775234 | 0.867963 | 0.001528 | 0.001772 | 0.001556 |
| adapt_struct_empty.test | RUN | 0.223861 | 0.569544 | 0.622468 | 0.001630 | 0.001734 | 0.001483 |
| adapt_tpl_adt.test | RUN | 0.290517 | 0.935634 | 0.902747 | 0.001557 | 0.001540 | 0.001539 |
| adapt_tpl_adt_empty.test | RUN | 0.225322 | 0.572820 | 0.643649 | 0.001872 | 0.001678 | 0.001387 |
| adapt_tpl_struct.test | RUN | 0.236802 | 0.665037 | 0.699190 | 0.001669 | 0.001467 | 0.001440 |
| adapt_tpl_struct_empty.test | RUN | 0.230071 | 0.566730 | 0.651887 | 0.001486 | 0.001649 | 0.001577 |
| adt_attribute_proxy.test | RUN | 0.252966 | 0.575154 | 0.666938 | 0.001597 | 0.001647 | 0.001686 |
| define_struct.test | RUN | 0.317065 | 0.787065 | 0.880333 | 0.001802 | 0.001518 | 0.001657 |
| define_struct_empty.test | RUN | 0.269378 | 0.648137 | 0.714991 | 0.001735 | 0.001694 | 0.001686 |
| define_struct_move.test | RUN | 0.177714 | 0.352799 | 0.433886 | 0.001665 | 0.001587 | 0.001415 |
| define_struct_inline.test | RUN | 0.330094 | 0.920647 | 0.994080 | 0.001678 | 0.001435 | 0.001696 |
| define_struct_inline_empty.test | RUN | 0.269350 | 0.661052 | 0.724697 | 0.001534 | 0.001519 | 0.001629 |
| define_struct_inline_move.test | RUN | 0.178911 | 0.353697 | 0.435597 | 0.001739 | 0.001592 | 0.001574 |
| define_assoc_struct.test | RUN | 0.292632 | 0.731205 | 0.836359 | 0.001724 | 0.001772 | 0.001618 |
| define_assoc_struct_empty.test | RUN | 0.263952 | 0.642681 | 0.733216 | 0.001625 | 0.001757 | 0.001528 |
| define_assoc_struct_move.test | RUN | 0.173947 | 0.355639 | 0.431786 | 0.001813 | 0.001722 | 0.001614 |
| define_tpl_struct.test | RUN | 0.298194 | 0.744002 | 0.846649 | 0.001730 | 0.001600 | 0.001486 |
| define_tpl_struct_empty.test | RUN | 0.263085 | 0.649339 | 0.730988 | 0.001770 | 0.001698 | 0.001213 |
| define_tpl_struct_move.test | RUN | 0.173757 | 0.375077 | 0.448109 | 0.001473 | 0.001552 | 0.001251 |
| define_tpl_struct_inline.test | RUN | 0.307010 | 0.879900 | 0.929077 | 0.001593 | 0.001603 | 0.001548 |
| define_tpl_struct_inline_empty.test | RUN | 0.264293 | 0.643478 | 0.728406 | 0.001758 | 0.001598 | 0.001512 |
| define_tpl_struct_inline_move.test | RUN | 0.168505 | 0.381896 | 0.462280 | 0.001614 | 0.001632 | 0.001358 |
| define_assoc_tpl_struct.test | RUN | 0.291578 | 0.783438 | 0.862533 | 0.001734 | 0.001685 | 0.001625 |
| define_assoc_tpl_struct_empty.test | RUN | 0.269066 | 0.664378 | 0.710943 | 0.001573 | 0.001602 | 0.001615 |
| define_assoc_tpl_struct_move.test | RUN | 0.173524 | 0.370131 | 0.453954 | 0.001441 | 0.001743 | 0.001532 |
| std_tuple.test | RUN | 0.188976 | 0.426641 | 0.470339 | 0.001634 | 0.001718 | 0.001473 |
| std_tuple_iterator.test | RUN | 0.181623 | 0.431905 | 0.491398 | 0.001788 | 0.001631 | 0.001605 |
| ref_vector.test | RUN | 0.194409 | 0.446960 | 0.517815 | 0.001702 | 0.001730 | 0.001674 |
| flatten_view.test | RUN | 0.213887 | 0.548255 | 0.631309 | 0.001426 | 0.001539 | 0.001381 |
| github-159.test | COMPILE | 0.096547 | 0.204169 | 0.225465 | — | — | — |
| github-176.test | RUN | 0.196015 | 0.491178 | 0.522971 | 0.001668 | 0.001800 | 0.001420 |
| size.test | COMPILE | 0.167046 | 0.341425 | 0.423209 | — | — | — |
| fused.test | RUN | 0.231251 | 0.515429 | 0.610994 | 0.001394 | 0.001662 | 0.001553 |
| fused_function_object.test | RUN | 0.173122 | 0.400237 | 0.457872 | 0.001597 | 0.001450 | 0.001462 |
| fused_procedure.test | RUN | 0.225197 | 0.507899 | 0.560101 | 0.001454 | 0.001654 | 0.001604 |
| unfused.test | RUN | 0.180787 | 0.404939 | 0.488086 | 0.001532 | 0.001604 | 0.001426 |
| unfused_typed.test | RUN | 0.176954 | 0.437711 | 0.504273 | 0.001528 | 0.001695 | 0.001622 |
| make_fused.test | RUN | 0.228745 | 0.504108 | 0.622437 | 0.001704 | 0.001624 | 0.001388 |
| make_fused_function_object.test | RUN | 0.175881 | 0.393078 | 0.478262 | 0.001480 | 0.001264 | 0.001584 |
| make_fused_procedure.test | RUN | 0.226846 | 0.498169 | 0.584403 | 0.001690 | 0.001474 | 0.001653 |
| make_unfused.test | RUN | 0.180071 | 0.404321 | 0.473582 | 0.001751 | 0.001606 | 0.001612 |
| invoke.test | RUN | 0.463972 | 1.387986 | 1.641038 | 0.001455 | 0.001586 | 0.001466 |
| invoke_function_object.test | RUN | 0.217465 | 0.511521 | 0.615186 | 0.001722 | 0.001710 | 0.001650 |
| invoke_procedure.test | RUN | 0.360514 | 1.020278 | 1.211428 | 0.001517 | 0.001468 | 0.001643 |
| swap.test | RUN | 0.276365 | 0.634379 | 0.798618 | 0.001429 | 0.001625 | 0.001633 |
| is_sequence.test | COMPILE | 0.045652 | 0.096765 | 0.106361 | — | — | — |
| is_view.test | COMPILE | 0.046211 | 0.097805 | 0.103989 | — | — | — |
| pair_deque.test | COMPILE | 0.099138 | 0.215208 | 0.239336 | — | — | — |
| pair_list.test | COMPILE | 0.096682 | 0.201670 | 0.233334 | — | — | — |
| pair_map.test | COMPILE | 0.103088 | 0.203661 | 0.235723 | — | — | — |
| pair_set.test | COMPILE | 0.105441 | 0.210320 | 0.239001 | — | — | — |
| pair_vector.test | COMPILE | 0.101677 | 0.203863 | 0.235092 | — | — | — |
| pair_nest.test | COMPILE | 0.044508 | 0.085963 | 0.096620 | — | — | — |
| index_sequence.test | COMPILE | 0.036596 | 0.062655 | 0.073382 | — | — | — |
| and.test | COMPILE | 0.032077 | 0.048838 | 0.054387 | — | — | — |
| tag_of.test | COMPILE | 0.049584 | 0.088992 | 0.097668 | — | — | — |
| unused.test | COMPILE | 0.026796 | 0.058645 | 0.058507 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.045909 | 0.089285 | 0.098725 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.034289 | 0.076287 | 0.083506 | — | — | — |
| quick.test | RUN | 0.130942 | 0.279149 | 0.307403 | 0.000571 | 0.001130 | 0.001101 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.004×, 0.997× | 1.011× |
| clang | 1.012× | 1.013×, 1.012× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000931s | 0.000948s | 0.000955s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000921s | 0.000910s | 0.000930s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000905s | 0.000938s | 0.000947s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000915s | 0.000916s | 0.000928s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000915s | 0.000911s | 0.000934s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000929s | 0.000921s | 0.000907s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000921s | 0.000929s | 0.000915s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000932s | 0.000921s | 0.000919s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000913s | 0.000928s | 0.000927s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000914s | 0.000926s | 0.000927s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000937s | 0.000938s | 0.000952s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000914s | 0.000923s | 0.000944s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000925s | 0.000924s | 0.000921s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000910s | 0.000900s | 0.000912s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000934s | 0.000953s | 0.000939s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000901s | 0.000912s | 0.000940s | byte equality observed |
| adapt_struct.test | 10 | 0.000921s | 0.000942s | 0.000939s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000920s | 0.000912s | 0.000935s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000908s | 0.000915s | 0.000950s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000914s | 0.000917s | 0.000923s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000917s | 0.000920s | 0.000954s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000907s | 0.000905s | 0.000932s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000912s | 0.000908s | 0.000938s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000910s | 0.000913s | 0.000930s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000904s | 0.000896s | 0.000927s | byte equality observed |
| all.test | 10 | 0.000898s | 0.000887s | 0.000942s | byte equality observed |
| any.test | 10 | 0.000899s | 0.000902s | 0.000898s | byte equality observed |
| array.test | 10 | 0.000906s | 0.000897s | 0.000905s | byte equality observed |
| as_deque.test | 10 | 0.000894s | 0.000893s | 0.000896s | byte equality observed |
| as_list.test | 10 | 0.000944s | 0.000949s | 0.000963s | byte equality observed |
| as_map.test | 10 | 0.000919s | 0.000923s | 0.000927s | byte equality observed |
| as_map_assoc.test | 10 | 0.000939s | 0.000917s | 0.000932s | byte equality observed |
| as_set.test | 10 | 0.000935s | 0.000922s | 0.000953s | byte equality observed |
| as_vector.test | 10 | 0.000947s | 0.000946s | 0.000946s | byte equality observed |
| back_extended_deque.test | 10 | 0.000916s | 0.000912s | 0.000930s | byte equality observed |
| boost_array.test | 10 | 0.000899s | 0.000888s | 0.000925s | byte equality observed |
| boost_tuple.test | 10 | 0.000934s | 0.000931s | 0.000943s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000907s | 0.000892s | 0.000917s | byte equality observed |
| clear.test | 10 | 0.000931s | 0.000899s | 0.000971s | byte equality observed |
| cons.test | 10 | 0.000924s | 0.000942s | 0.000943s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000900s | 0.000904s | 0.000911s | byte equality observed |
| convert_deque.test | 10 | 0.000911s | 0.000897s | 0.000926s | byte equality observed |
| convert_list.test | 10 | 0.000911s | 0.000894s | 0.000941s | byte equality observed |
| convert_std_pair.test | 10 | 0.000903s | 0.000894s | 0.000949s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000921s | 0.000898s | 0.000930s | byte equality observed |
| convert_vector.test | 10 | 0.000899s | 0.000885s | 0.000930s | byte equality observed |
| copy.test | 10 | 0.000912s | 0.000884s | 0.000927s | byte equality observed |
| count.test | 10 | 0.000919s | 0.000925s | 0.000902s | byte equality observed |
| count_if.test | 10 | 0.000902s | 0.000900s | 0.000931s | byte equality observed |
| deduce_sequence.test | 10 | 0.000897s | 0.000881s | 0.000930s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000922s | 0.000925s | 0.000950s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000913s | 0.000912s | 0.000938s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000912s | 0.000888s | 0.000919s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000932s | 0.000933s | 0.000958s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000928s | 0.000910s | 0.000957s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000902s | 0.000889s | 0.000929s | byte equality observed |
| define_struct.test | 10 | 0.000926s | 0.000912s | 0.000952s | byte equality observed |
| define_struct_empty.test | 10 | 0.000913s | 0.000928s | 0.000949s | byte equality observed |
| define_struct_inline.test | 10 | 0.000916s | 0.000907s | 0.000942s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000919s | 0.000917s | 0.000924s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000903s | 0.000892s | 0.000923s | byte equality observed |
| define_struct_move.test | 10 | 0.000898s | 0.000886s | 0.000923s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000941s | 0.000929s | 0.000948s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000933s | 0.000931s | 0.000916s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000946s | 0.000922s | 0.000942s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000931s | 0.000926s | 0.000928s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000902s | 0.000903s | 0.000917s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000896s | 0.000889s | 0.000902s | byte equality observed |
| deque_comparison.test | 10 | 0.000908s | 0.000918s | 0.000933s | byte equality observed |
| deque_construction.test | 10 | 0.000905s | 0.000894s | 0.000928s | byte equality observed |
| deque_copy.test | 10 | 0.000910s | 0.000891s | 0.000924s | byte equality observed |
| deque_hash.test | 10 | 0.000919s | 0.000901s | 0.000915s | byte equality observed |
| deque_iterator.test | 10 | 0.000906s | 0.000888s | 0.000930s | byte equality observed |
| deque_make.test | 10 | 0.000904s | 0.000894s | 0.000900s | byte equality observed |
| deque_misc.test | 10 | 0.000898s | 0.000899s | 0.000926s | byte equality observed |
| deque_move.test | 10 | 0.000933s | 0.000923s | 0.000918s | byte equality observed |
| deque_mutate.test | 10 | 0.000894s | 0.000899s | 0.000901s | byte equality observed |
| deque_nest.test | 10 | 0.000911s | 0.000908s | 0.000936s | byte equality observed |
| deque_tie.test | 10 | 0.000901s | 0.000888s | 0.000924s | byte equality observed |
| deque_value_at.test | 10 | 0.000918s | 0.000901s | 0.000909s | byte equality observed |
| erase.test | 10 | 0.000932s | 0.000912s | 0.000938s | byte equality observed |
| erase_key.test | 10 | 0.000939s | 0.000929s | 0.000976s | byte equality observed |
| filter.test | 10 | 0.000917s | 0.000905s | 0.000927s | byte equality observed |
| filter_if.test | 10 | 0.000916s | 0.000924s | 0.000958s | byte equality observed |
| filter_view.test | 10 | 0.000910s | 0.000917s | 0.000930s | byte equality observed |
| find.test | 10 | 0.000929s | 0.000913s | 0.000925s | byte equality observed |
| find_if.test | 10 | 0.000927s | 0.000901s | 0.000925s | byte equality observed |
| flatten.test | 10 | 0.000903s | 0.000902s | 0.000938s | byte equality observed |
| flatten_view.test | 9 | 0.000916s | 0.000931s | 0.000931s | byte equality observed |
| fold.test | 10 | 0.000925s | 0.000930s | 0.000924s | byte equality observed |
| for_each.test | 10 | 0.000942s | 0.000955s | 0.000945s | byte equality observed |
| front_extended_deque.test | 10 | 0.000906s | 0.000890s | 0.000911s | byte equality observed |
| fused.test | 10 | 0.000913s | 0.000906s | 0.000899s | byte equality observed |
| fused_function_object.test | 10 | 0.000900s | 0.000891s | 0.000906s | byte equality observed |
| fused_procedure.test | 10 | 0.000904s | 0.000912s | 0.000895s | byte equality observed |
| github-176.test | 10 | 0.000903s | 0.000905s | 0.000906s | byte equality observed |
| hash.test | 10 | 0.000907s | 0.000904s | 0.000900s | byte equality observed |
| identity_view.test | 10 | 0.000932s | 0.000948s | 0.000943s | byte equality observed |
| insert.test | 10 | 0.000942s | 0.000929s | 0.000941s | byte equality observed |
| insert_range.test | 10 | 0.000931s | 0.000938s | 0.000948s | byte equality observed |
| invoke.test | 10 | 0.000905s | 0.000895s | 0.000910s | byte equality observed |
| invoke_function_object.test | 10 | 0.000912s | 0.000891s | 0.000926s | byte equality observed |
| invoke_procedure.test | 10 | 0.000907s | 0.000888s | 0.000915s | byte equality observed |
| io.test | 10 | 0.001037s | 0.001012s | 0.001042s | byte equality observed |
| iter_fold.test | 10 | 0.000914s | 0.000920s | 0.000936s | byte equality observed |
| iterator_range.test | 10 | 0.000947s | 0.000932s | 0.000954s | byte equality observed |
| join.test | 10 | 0.000893s | 0.000885s | 0.000917s | byte equality observed |
| joint_view.test | 10 | 0.000959s | 0.000938s | 0.000990s | byte equality observed |
| list_comparison.test | 10 | 0.000895s | 0.000894s | 0.000917s | byte equality observed |
| list_construction.test | 10 | 0.000934s | 0.000894s | 0.000923s | byte equality observed |
| list_copy.test | 10 | 0.000916s | 0.000904s | 0.000928s | byte equality observed |
| list_hash.test | 10 | 0.000931s | 0.000906s | 0.000943s | byte equality observed |
| list_iterator.test | 10 | 0.000904s | 0.000895s | 0.000899s | byte equality observed |
| list_make.test | 10 | 0.000898s | 0.000910s | 0.000950s | byte equality observed |
| list_misc.test | 10 | 0.000926s | 0.000919s | 0.000921s | byte equality observed |
| list_mutate.test | 10 | 0.000906s | 0.000908s | 0.000923s | byte equality observed |
| list_nest.test | 10 | 0.000908s | 0.000919s | 0.000926s | byte equality observed |
| list_tie.test | 10 | 0.000909s | 0.000900s | 0.000930s | byte equality observed |
| list_value_at.test | 10 | 0.000905s | 0.000879s | 0.000916s | byte equality observed |
| make_fused.test | 10 | 0.000907s | 0.000885s | 0.000927s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000896s | 0.000900s | 0.000931s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000897s | 0.000892s | 0.000941s | byte equality observed |
| make_list.test | 10 | 0.000910s | 0.000892s | 0.000939s | byte equality observed |
| make_unfused.test | 10 | 0.000914s | 0.000888s | 0.000954s | byte equality observed |
| make_vector.test | 10 | 0.000918s | 0.000903s | 0.000966s | byte equality observed |
| map.test | 10 | 0.000939s | 0.000924s | 0.000968s | byte equality observed |
| map_comparison.test | 10 | 0.000900s | 0.000890s | 0.000929s | byte equality observed |
| map_construction.test | 10 | 0.000943s | 0.000883s | 0.000942s | byte equality observed |
| map_copy.test | 10 | 0.000921s | 0.000885s | 0.000908s | byte equality observed |
| map_misc.test | 10 | 0.000919s | 0.000886s | 0.000954s | byte equality observed |
| map_move.test | 10 | 0.000935s | 0.000890s | 0.000949s | byte equality observed |
| map_mutate.test | 10 | 0.000899s | 0.000889s | 0.000927s | byte equality observed |
| map_tie.test | 10 | 0.000917s | 0.000891s | 0.000908s | byte equality observed |
| move.test | 10 | 0.000919s | 0.000898s | 0.000933s | byte equality observed |
| nil.test | 10 | 0.000897s | 0.000886s | 0.000926s | byte equality observed |
| none.test | 10 | 0.000916s | 0.000892s | 0.000908s | byte equality observed |
| nview.test | 10 | 0.000929s | 0.000904s | 0.000935s | byte equality observed |
| pop_back.test | 10 | 0.000962s | 0.000948s | 0.000975s | byte equality observed |
| pop_front.test | 10 | 0.000940s | 0.000935s | 0.000948s | byte equality observed |
| push_back.test | 10 | 0.000953s | 0.000954s | 0.000953s | byte equality observed |
| push_front.test | 10 | 0.000947s | 0.000947s | 0.000960s | byte equality observed |
| quick.test | 10 | 0.000436s | 0.000878s | 0.000902s | byte equality observed |
| ref_vector.test | 10 | 0.000923s | 0.000910s | 0.000926s | byte equality observed |
| remove.test | 10 | 0.000952s | 0.000932s | 0.000956s | byte equality observed |
| remove_if.test | 10 | 0.000943s | 0.000927s | 0.000940s | byte equality observed |
| repetitive_view.test | 10 | 0.000904s | 0.000893s | 0.000928s | byte equality observed |
| replace.test | 10 | 0.000940s | 0.000912s | 0.000942s | byte equality observed |
| replace_if.test | 10 | 0.000934s | 0.000927s | 0.000966s | byte equality observed |
| reverse.test | 10 | 0.000941s | 0.000911s | 0.000951s | byte equality observed |
| reverse_fold.test | 10 | 0.000907s | 0.000928s | 0.000939s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000933s | 0.000911s | 0.000925s | byte equality observed |
| reverse_view.test | 10 | 0.000928s | 0.000937s | 0.000956s | byte equality observed |
| segmented_find.test | 10 | 0.000894s | 0.000902s | 0.000904s | byte equality observed |
| segmented_find_if.test | 10 | 0.000904s | 0.000882s | 0.000917s | byte equality observed |
| segmented_fold.test | 10 | 0.000932s | 0.000939s | 0.000946s | byte equality observed |
| segmented_for_each.test | 10 | 0.000935s | 0.000956s | 0.000939s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000949s | 0.000949s | 0.000942s | byte equality observed |
| set.test | 10 | 0.000949s | 0.000949s | 0.000954s | byte equality observed |
| single_view.test | 10 | 0.000938s | 0.000938s | 0.000951s | byte equality observed |
| std_array.test | 10 | 0.000910s | 0.000907s | 0.000905s | byte equality observed |
| std_pair.test | 10 | 0.000937s | 0.000917s | 0.000948s | byte equality observed |
| std_tuple.test | 10 | 0.000913s | 0.000909s | 0.000921s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000904s | 0.000892s | 0.000929s | byte equality observed |
| swap.test | 10 | 0.000922s | 0.000891s | 0.000912s | byte equality observed |
| transform.test | 10 | 0.000937s | 0.000917s | 0.000952s | byte equality observed |
| transform_view.test | 10 | 0.000954s | 0.000945s | 0.000961s | byte equality observed |
| tuple_comparison.test | 10 | 0.000908s | 0.000890s | 0.000921s | byte equality observed |
| tuple_construction.test | 10 | 0.000898s | 0.000901s | 0.000918s | byte equality observed |
| tuple_conversion.test | 10 | 0.000886s | 0.000907s | 0.000929s | byte equality observed |
| tuple_copy.test | 10 | 0.000905s | 0.000912s | 0.000929s | byte equality observed |
| tuple_element.test | 10 | 0.000908s | 0.000917s | 0.000911s | byte equality observed |
| tuple_hash.test | 10 | 0.000908s | 0.000931s | 0.000918s | byte equality observed |
| tuple_make.test | 10 | 0.000914s | 0.000913s | 0.000938s | byte equality observed |
| tuple_misc.test | 10 | 0.000910s | 0.000894s | 0.000921s | byte equality observed |
| tuple_mutate.test | 10 | 0.000901s | 0.000917s | 0.000935s | byte equality observed |
| tuple_nest.test | 10 | 0.000911s | 0.000894s | 0.000915s | byte equality observed |
| tuple_tie.test | 10 | 0.000924s | 0.000913s | 0.000893s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000913s | 0.000906s | 0.000909s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000913s | 0.000890s | 0.000914s | byte equality observed |
| unfused.test | 10 | 0.000912s | 0.000900s | 0.000894s | byte equality observed |
| unfused_typed.test | 10 | 0.000917s | 0.000914s | 0.000921s | byte equality observed |
| vector_comparison.test | 10 | 0.000912s | 0.000901s | 0.000915s | byte equality observed |
| vector_construction.test | 10 | 0.000910s | 0.000892s | 0.000915s | byte equality observed |
| vector_conversion.test | 10 | 0.000905s | 0.000884s | 0.000916s | byte equality observed |
| vector_copy.test | 10 | 0.000894s | 0.000902s | 0.000922s | byte equality observed |
| vector_hash.test | 10 | 0.000903s | 0.000886s | 0.000922s | byte equality observed |
| vector_iterator.test | 10 | 0.000910s | 0.000909s | 0.000931s | byte equality observed |
| vector_make.test | 10 | 0.000905s | 0.000906s | 0.000913s | byte equality observed |
| vector_misc.test | 10 | 0.000897s | 0.000913s | 0.000929s | byte equality observed |
| vector_move.test | 10 | 0.000918s | 0.000915s | 0.000937s | byte equality observed |
| vector_mutate.test | 10 | 0.000905s | 0.000897s | 0.000913s | byte equality observed |
| vector_n.test | 10 | 0.000943s | 0.000922s | 0.000934s | byte equality observed |
| vector_nest.test | 10 | 0.000907s | 0.000885s | 0.000893s | byte equality observed |
| vector_tie.test | 10 | 0.000907s | 0.000912s | 0.000900s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000903s | 0.000893s | 0.000914s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000919s | 0.000887s | 0.000909s | byte equality observed |
| vector_value_at.test | 10 | 0.000897s | 0.000897s | 0.000924s | byte equality observed |
| zip.test | 10 | 0.000920s | 0.000891s | 0.000921s | byte equality observed |
| zip2.test | 10 | 0.000904s | 0.000878s | 0.000909s | byte equality observed |
| zip_ignore.test | 10 | 0.000908s | 0.000880s | 0.000909s | byte equality observed |
| zip_view.test | 10 | 0.000894s | 0.000895s | 0.000897s | byte equality observed |
| zip_view2.test | 10 | 0.000891s | 0.000901s | 0.000931s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000883s | 0.000871s | 0.000905s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
