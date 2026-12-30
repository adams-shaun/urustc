# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.295604 | 0.593484 | 0.711769 | 0.001518 | 0.001423 | 0.001271 |
| any.test | RUN | 0.296029 | 0.554250 | 0.673393 | 0.001500 | 0.001466 | 0.001582 |
| clear.test | RUN | 0.222170 | 0.510375 | 0.561946 | 0.001380 | 0.001607 | 0.001521 |
| copy.test | RUN | 0.190997 | 0.374897 | 0.438274 | 0.001185 | 0.001780 | 0.001369 |
| count.test | RUN | 0.183743 | 0.458033 | 0.520352 | 0.001459 | 0.001647 | 0.001468 |
| count_if.test | RUN | 0.172988 | 0.428038 | 0.471996 | 0.001480 | 0.001423 | 0.001444 |
| erase.test | RUN | 0.249142 | 0.735310 | 0.775106 | 0.001686 | 0.001541 | 0.001479 |
| erase_key.test | RUN | 0.241850 | 0.720305 | 0.742151 | 0.001430 | 0.001390 | 0.001168 |
| filter.test | RUN | 0.218756 | 0.579717 | 0.644431 | 0.001612 | 0.001761 | 0.001541 |
| filter_if.test | RUN | 0.246535 | 0.692120 | 0.763096 | 0.001531 | 0.001711 | 0.001644 |
| find.test | RUN | 0.223257 | 0.476630 | 0.573550 | 0.001486 | 0.001665 | 0.001326 |
| find_if.test | RUN | 0.201447 | 0.442452 | 0.523794 | 0.001660 | 0.001431 | 0.001628 |
| fold.test | RUN | 0.218060 | 0.529163 | 0.637426 | 0.001779 | 0.001448 | 0.001484 |
| for_each.test | RUN | 0.194961 | 0.483632 | 0.566891 | 0.001549 | 0.001779 | 0.001540 |
| insert.test | RUN | 0.285830 | 0.851597 | 0.926022 | 0.001532 | 0.001739 | 0.001568 |
| insert_range.test | RUN | 0.287245 | 0.858399 | 0.931487 | 0.001544 | 0.001247 | 0.001395 |
| iter_fold.test | RUN | 0.336988 | 0.822079 | 1.081160 | 0.001541 | 0.001744 | 0.001632 |
| move.test | RUN | 0.174281 | 0.404546 | 0.468081 | 0.001699 | 0.001644 | 0.001532 |
| none.test | RUN | 0.279784 | 0.566169 | 0.715867 | 0.001470 | 0.001597 | 0.001465 |
| pop_back.test | RUN | 0.268293 | 0.749526 | 0.832084 | 0.001544 | 0.001454 | 0.001416 |
| pop_front.test | RUN | 0.231528 | 0.608984 | 0.679997 | 0.001727 | 0.001419 | 0.001578 |
| push_back.test | RUN | 0.278561 | 0.860998 | 0.916769 | 0.001513 | 0.001728 | 0.001615 |
| push_front.test | RUN | 0.256761 | 0.707535 | 0.763883 | 0.001650 | 0.001734 | 0.001599 |
| remove.test | RUN | 0.282473 | 0.807264 | 0.910481 | 0.001415 | 0.001601 | 0.001496 |
| remove_if.test | RUN | 0.255666 | 0.688063 | 0.762646 | 0.001780 | 0.001577 | 0.001559 |
| replace.test | RUN | 0.243239 | 0.662381 | 0.716067 | 0.001840 | 0.001798 | 0.001517 |
| replace_if.test | RUN | 0.236900 | 0.646986 | 0.691840 | 0.001621 | 0.001760 | 0.001431 |
| reverse_fold.test | RUN | 0.384214 | 0.919855 | 1.194225 | 0.002457 | 0.001523 | 0.001620 |
| reverse_iter_fold.test | RUN | 0.383061 | 0.951939 | 1.261764 | 0.001684 | 0.001484 | 0.001640 |
| reverse.test | RUN | 0.242562 | 0.682887 | 0.709898 | 0.001667 | 0.001672 | 0.001429 |
| segmented_for_each.test | RUN | 0.411466 | 1.253042 | 1.477823 | 0.001830 | 0.001496 | 0.001298 |
| segmented_find.test | RUN | 0.259398 | 0.693231 | 0.793158 | 0.001426 | 0.001417 | 0.001592 |
| segmented_find_if.test | RUN | 0.266522 | 0.655865 | 0.824851 | 0.001623 | 0.001555 | 0.001483 |
| segmented_fold.test | RUN | 0.317562 | 0.878180 | 1.048126 | 0.001951 | 0.001846 | 0.001530 |
| transform.test | RUN | 0.257426 | 0.775822 | 0.744120 | 0.001536 | 0.001746 | 0.001547 |
| join.test | RUN | 0.187872 | 0.474184 | 0.544529 | 0.001689 | 0.001626 | 0.001574 |
| zip.test | RUN | 0.328153 | 0.842375 | 0.989602 | 0.001710 | 0.001688 | 0.001565 |
| zip2.test | RUN | 0.323032 | 0.756405 | 0.956465 | 0.001508 | 0.001583 | 0.001458 |
| zip_ignore.test | RUN | 0.252610 | 0.537602 | 0.648441 | 0.001458 | 0.001534 | 0.001338 |
| flatten.test | RUN | 0.220911 | 0.595625 | 0.660492 | 0.001369 | 0.001752 | 0.001383 |
| ticket-5490.test | COMPILE | 0.119901 | 0.255449 | 0.289957 | — | — | — |
| as_deque.test | RUN | 0.220373 | 0.556920 | 0.695915 | 0.001529 | 0.001675 | 0.001416 |
| as_list.test | RUN | 0.248250 | 0.696273 | 0.758102 | 0.002033 | 0.001455 | 0.001465 |
| as_map.test | RUN | 0.248877 | 0.678071 | 0.751584 | 0.001422 | 0.001482 | 0.001577 |
| as_map_assoc.test | RUN | 0.241285 | 0.636299 | 0.714083 | 0.001244 | 0.001833 | 0.001378 |
| as_set.test | RUN | 0.277532 | 0.808524 | 0.866396 | 0.001426 | 0.001352 | 0.001239 |
| as_vector.test | RUN | 0.252980 | 0.715476 | 0.780014 | 0.001456 | 0.001435 | 0.001440 |
| boost_tuple.test | RUN | 0.256463 | 0.714971 | 0.775864 | 0.001512 | 0.001376 | 0.001519 |
| boost_tuple_iterator.test | RUN | 0.173155 | 0.419376 | 0.461637 | 0.001654 | 0.001495 | 0.001622 |
| cons.test | RUN | 0.325680 | 0.837935 | 0.896439 | 0.001580 | 0.001470 | 0.001333 |
| convert_boost_tuple.test | RUN | 0.201802 | 0.619154 | 0.597285 | 0.001563 | 0.001589 | 0.001311 |
| convert_deque.test | RUN | 0.203596 | 0.615223 | 0.588996 | 0.001356 | 0.001289 | 0.001200 |
| convert_list.test | RUN | 0.204726 | 0.634902 | 0.611066 | 0.001467 | 0.001407 | 0.001360 |
| convert_std_pair.test | RUN | 0.215052 | 0.622281 | 0.611563 | 0.001643 | 0.001241 | 0.001234 |
| convert_std_tuple.test | RUN | 0.206426 | 0.613059 | 0.595173 | 0.001323 | 0.001393 | 0.001383 |
| convert_vector.test | RUN | 0.207363 | 0.611040 | 0.608713 | 0.001417 | 0.001344 | 0.001436 |
| filter_view.test | RUN | 0.251561 | 0.654583 | 0.707364 | 0.001758 | 0.001558 | 0.001508 |
| hash.test | RUN | 0.249655 | 0.608099 | 0.684661 | 0.002448 | 0.001768 | 0.001356 |
| io.test | RUN | 0.267584 | 0.863823 | 0.819179 | 0.001629 | 0.001957 | 0.001547 |
| iterator_range.test | RUN | 0.238363 | 0.647335 | 0.687046 | 0.001480 | 0.001575 | 0.001547 |
| joint_view.test | RUN | 0.336190 | 1.060607 | 1.010275 | 0.001746 | 0.001473 | 0.001684 |
| list_comparison.test | RUN | 0.178089 | 0.421447 | 0.495053 | 0.001682 | 0.001661 | 0.001528 |
| list_construction.test | RUN | 0.175200 | 0.420381 | 0.477627 | 0.001279 | 0.001490 | 0.001586 |
| list_copy.test | RUN | 0.257946 | 0.760058 | 0.848949 | 0.001503 | 0.001512 | 0.001529 |
| list_iterator.test | RUN | 0.180588 | 0.409903 | 0.488037 | 0.001614 | 0.001771 | 0.001290 |
| list_hash.test | RUN | 0.243488 | 0.828426 | 0.691854 | 0.001367 | 0.001710 | 0.001436 |
| list_make.test | RUN | 0.187643 | 0.462752 | 0.536149 | 0.001616 | 0.001473 | 0.001622 |
| list_misc.test | RUN | 0.243147 | 0.549713 | 0.637242 | 0.001550 | 0.001609 | 0.001586 |
| list_mutate.test | RUN | 0.172993 | 0.371887 | 0.432111 | 0.001433 | 0.001440 | 0.001556 |
| list_nest.test | RUN | 0.313747 | 1.022743 | 1.181685 | 0.001187 | 0.001628 | 0.001285 |
| list_tie.test | RUN | 0.175491 | 0.429873 | 0.490299 | 0.001540 | 0.002809 | 0.001618 |
| list_value_at.test | RUN | 0.167720 | 0.382120 | 0.451276 | 0.001490 | 0.001682 | 0.001638 |
| deque_comparison.test | RUN | 0.183896 | 0.444562 | 0.500993 | 0.001400 | 0.001538 | 0.001568 |
| deque_construction.test | RUN | 0.180204 | 0.415095 | 0.518154 | 0.002724 | 0.001794 | 0.001610 |
| deque_copy.test | RUN | 0.279369 | 0.724934 | 0.776037 | 0.001408 | 0.001509 | 0.001236 |
| deque_iterator.test | RUN | 0.189992 | 0.443965 | 0.496787 | 0.001645 | 0.001584 | 0.001516 |
| deque_hash.test | RUN | 0.278690 | 0.801254 | 0.675029 | 0.001440 | 0.001737 | 0.001583 |
| deque_is_constructible.test | COMPILE | 0.095502 | 0.192468 | 0.222995 | — | — | — |
| deque_make.test | RUN | 0.181119 | 0.446281 | 0.513188 | 0.001678 | 0.001457 | 0.001482 |
| deque_misc.test | RUN | 0.228875 | 0.547771 | 0.627038 | 0.001412 | 0.001739 | 0.001424 |
| deque_move.test | RUN | 0.182125 | 0.447449 | 0.498302 | 0.001380 | 0.001367 | 0.001468 |
| deque_mutate.test | RUN | 0.165931 | 0.375439 | 0.431426 | 0.001365 | 0.001613 | 0.001614 |
| deque_nest.test | RUN | 0.478479 | 1.649205 | 1.877967 | 0.001702 | 0.001803 | 0.001436 |
| deque_tie.test | RUN | 0.170835 | 0.377191 | 0.471924 | 0.001677 | 0.001642 | 0.001648 |
| deque_value_at.test | RUN | 0.170620 | 0.382633 | 0.438836 | 0.001401 | 0.001419 | 0.001397 |
| front_extended_deque.test | RUN | 0.237716 | 0.554316 | 0.649751 | 0.001748 | 0.001751 | 0.001528 |
| back_extended_deque.test | RUN | 0.240849 | 0.543601 | 0.667456 | 0.001471 | 0.001492 | 0.001749 |
| make_list.test | RUN | 0.194203 | 0.472309 | 0.511154 | 0.001578 | 0.001871 | 0.001554 |
| make_vector.test | RUN | 0.192477 | 0.461488 | 0.511300 | 0.001418 | 0.001828 | 0.001464 |
| map.test | RUN | 0.265588 | 0.701168 | 0.744250 | 0.001650 | 0.001370 | 0.001667 |
| map_comparison.test | RUN | 0.192964 | 0.443841 | 0.508903 | 0.001630 | 0.001666 | 0.001421 |
| map_construction.test | RUN | 0.196982 | 0.430678 | 0.501736 | 0.001455 | 0.001456 | 0.001525 |
| map_copy.test | RUN | 0.222159 | 0.550412 | 0.616608 | 0.001664 | 0.001706 | 0.001659 |
| map_misc.test | RUN | 0.238644 | 0.545336 | 0.617818 | 0.001738 | 0.001729 | 0.001352 |
| map_move.test | RUN | 0.190847 | 0.469806 | 0.501585 | 0.001432 | 0.001803 | 0.001204 |
| map_mutate.test | RUN | 0.168636 | 0.361652 | 0.445778 | 0.001544 | 0.001447 | 0.001392 |
| map_tie.test | RUN | 0.177812 | 0.379197 | 0.437543 | 0.001531 | 0.001620 | 0.001463 |
| nil.test | RUN | 0.122724 | 0.267839 | 0.306260 | 0.002260 | 0.001737 | 0.001520 |
| nview.test | RUN | 0.232363 | 0.535233 | 0.626930 | 0.001716 | 0.001667 | 0.001559 |
| reverse_view.test | RUN | 0.316277 | 0.916110 | 0.933596 | 0.001698 | 0.001445 | 0.001648 |
| segmented_iterator_range.test | RUN | 0.368203 | 1.080377 | 1.187108 | 0.001704 | 0.001372 | 0.001398 |
| set.test | RUN | 0.235096 | 0.649722 | 0.658865 | 0.001707 | 0.001510 | 0.001582 |
| single_view.test | RUN | 0.214672 | 0.585907 | 0.615886 | 0.001755 | 0.001664 | 0.001653 |
| std_pair.test | RUN | 0.268799 | 0.705226 | 0.769307 | 0.001756 | 0.001610 | 0.001287 |
| boost_array.test | RUN | 0.221191 | 0.502601 | 0.576595 | 0.001360 | 0.001543 | 0.001603 |
| array.test | RUN | 0.222483 | 0.483750 | 0.572156 | 0.001722 | 0.001340 | 0.001365 |
| std_array.test | RUN | 0.223250 | 0.472464 | 0.552683 | 0.001696 | 0.001665 | 0.001437 |
| tuple_comparison.test | RUN | 0.204369 | 0.443175 | 0.522174 | 0.001731 | 0.001762 | 0.001463 |
| tuple_construction.test | RUN | 0.208665 | 0.454112 | 0.534324 | 0.001648 | 0.001822 | 0.001495 |
| tuple_conversion.test | RUN | 0.421139 | 1.391704 | 1.741345 | 0.001632 | 0.001679 | 0.001582 |
| tuple_copy.test | RUN | 0.287314 | 0.830409 | 0.941907 | 0.001197 | 0.001406 | 0.001317 |
| tuple_element.test | RUN | 0.183729 | 0.414529 | 0.473953 | 0.001524 | 0.001652 | 0.001355 |
| tuple_make.test | RUN | 0.201265 | 0.467766 | 0.523323 | 0.003960 | 0.001692 | 0.001494 |
| tuple_misc.test | RUN | 0.296436 | 0.579124 | 0.679110 | 0.001624 | 0.001667 | 0.001407 |
| tuple_mutate.test | RUN | 0.219287 | 0.391888 | 0.456250 | 0.001796 | 0.001386 | 0.001461 |
| tuple_nest.test | RUN | 0.705021 | 2.888450 | 3.341495 | 0.001397 | 0.001377 | 0.001616 |
| tuple_hash.test | RUN | 0.267826 | 0.790041 | 0.690052 | 0.001705 | 0.001690 | 0.001355 |
| tuple_tie.test | RUN | 0.194820 | 0.422560 | 0.516672 | 0.001442 | 0.001637 | 0.001640 |
| tuple_traits__maybe_variadic.test | RUN | 0.205329 | 0.507132 | 0.537304 | 0.001697 | 0.001647 | 0.001274 |
| tuple_traits__no_variadic.test | RUN | 0.229109 | 0.527527 | 0.572927 | 0.001719 | 0.001880 | 0.001729 |
| transform_view.test | RUN | 0.303920 | 0.887564 | 0.971957 | 0.001518 | 0.001597 | 0.001579 |
| identity_view.test | RUN | 0.286081 | 0.803986 | 0.895167 | 0.001512 | 0.001601 | 0.001662 |
| vector_comparison.test | RUN | 0.183617 | 0.441793 | 0.510244 | 0.001658 | 0.001410 | 0.001480 |
| vector_construction.test | RUN | 0.189211 | 0.425928 | 0.540139 | 0.001518 | 0.001696 | 0.001526 |
| vector_conversion.test | RUN | 0.488160 | 1.851906 | 2.229996 | 0.001854 | 0.001706 | 0.001548 |
| vector_copy.test | RUN | 0.266329 | 0.812240 | 0.931802 | 0.001487 | 0.001745 | 0.001349 |
| vector_iterator.test | RUN | 0.179476 | 0.420440 | 0.474352 | 0.001491 | 0.001590 | 0.001622 |
| vector_make.test | RUN | 0.196062 | 0.452896 | 0.499423 | 0.001504 | 0.001620 | 0.001640 |
| vector_misc.test | RUN | 0.244816 | 0.532569 | 0.668072 | 0.001496 | 0.001460 | 0.001503 |
| vector_move.test | RUN | 0.187994 | 0.477719 | 0.491030 | 0.001674 | 0.001439 | 0.001676 |
| vector_mutate.test | RUN | 0.170176 | 0.359169 | 0.430242 | 0.001485 | 0.001705 | 0.001260 |
| vector_n.test | RUN | 0.215806 | 0.459461 | 0.548869 | 0.001798 | 0.001795 | 0.001742 |
| vector_nest.test | RUN | 0.699259 | 3.095615 | 3.305308 | 0.001336 | 0.001718 | 0.001186 |
| vector_hash.test | RUN | 0.251517 | 0.797924 | 0.687390 | 0.001562 | 0.001635 | 0.001436 |
| vector_tie.test | RUN | 0.182095 | 0.408781 | 0.468403 | 0.001701 | 0.001644 | 0.001478 |
| vector_traits__maybe_variadic.test | RUN | 0.196963 | 0.468957 | 0.474376 | 0.001810 | 0.001746 | 0.001482 |
| vector_traits__no_variadic.test | RUN | 0.209150 | 0.497802 | 0.495404 | 0.001558 | 0.001503 | 0.001571 |
| vector_value_at.test | RUN | 0.172475 | 0.378783 | 0.459752 | 0.001688 | 0.001689 | 0.001428 |
| zip_view.test | RUN | 0.360035 | 0.918327 | 1.136582 | 0.001641 | 0.001642 | 0.001252 |
| zip_view2.test | RUN | 0.284054 | 0.712860 | 0.872991 | 0.001676 | 0.001343 | 0.001210 |
| zip_view_ignore.test | RUN | 0.272269 | 0.664539 | 0.754844 | 0.001539 | 0.001644 | 0.001606 |
| repetitive_view.test | RUN | 0.452318 | 1.229271 | 1.544258 | 0.001499 | 0.001910 | 0.001252 |
| deduce_sequence.test | RUN | 0.218045 | 0.505863 | 0.589997 | 0.001734 | 0.001814 | 0.001586 |
| adapt_adt_named.test | RUN | 0.254529 | 0.765024 | 0.740651 | 0.001364 | 0.001761 | 0.001672 |
| adapt_adt_named_empty.test | RUN | 0.223519 | 0.609055 | 0.634255 | 0.001571 | 0.001776 | 0.001430 |
| adapt_adt.test | RUN | 0.291883 | 0.977806 | 0.900539 | 0.001729 | 0.001766 | 0.001542 |
| adapt_adt_empty.test | RUN | 0.227869 | 0.615203 | 0.624272 | 0.001700 | 0.001787 | 0.001250 |
| adapt_assoc_adt_named.test | RUN | 0.290883 | 0.761702 | 0.817080 | 0.001429 | 0.001501 | 0.001642 |
| adapt_assoc_adt_named_empty.test | RUN | 0.230173 | 0.567412 | 0.622260 | 0.001615 | 0.001664 | 0.001596 |
| adapt_assoc_adt.test | RUN | 0.299377 | 0.753087 | 0.845457 | 0.001433 | 0.001813 | 0.001540 |
| adapt_assoc_adt_empty.test | RUN | 0.229685 | 0.563687 | 0.627335 | 0.001804 | 0.001453 | 0.001593 |
| adapt_assoc_struct_named.test | RUN | 0.290158 | 0.735091 | 0.786130 | 0.001486 | 0.001857 | 0.001447 |
| adapt_assoc_struct_named_empty.test | RUN | 0.223586 | 0.579383 | 0.612906 | 0.001683 | 0.001539 | 0.001310 |
| adapt_assoc_struct.test | RUN | 0.255877 | 0.672247 | 0.756956 | 0.001521 | 0.001803 | 0.001420 |
| adapt_assoc_struct_empty.test | RUN | 0.219374 | 0.563980 | 0.623098 | 0.001713 | 0.001462 | 0.001590 |
| adapt_assoc_tpl_adt.test | RUN | 0.299881 | 0.814568 | 0.875181 | 0.001486 | 0.001662 | 0.001431 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.226510 | 0.583887 | 0.620964 | 0.001642 | 0.001670 | 0.001678 |
| adapt_assoc_tpl_struct.test | RUN | 0.256608 | 0.697264 | 0.727960 | 0.001712 | 0.001369 | 0.001482 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.223504 | 0.586456 | 0.617294 | 0.001686 | 0.001841 | 0.001553 |
| adapt_struct_named.test | RUN | 0.254894 | 0.734581 | 0.742438 | 0.001717 | 0.001729 | 0.001598 |
| adapt_struct_named_empty.test | RUN | 0.229746 | 0.593450 | 0.630213 | 0.001437 | 0.001674 | 0.001648 |
| adapt_struct.test | RUN | 0.289821 | 0.822631 | 0.835720 | 0.001632 | 0.001740 | 0.001610 |
| adapt_struct_empty.test | RUN | 0.227021 | 0.599201 | 0.621418 | 0.001724 | 0.001699 | 0.001459 |
| adapt_tpl_adt.test | RUN | 0.304323 | 0.948566 | 0.870429 | 0.001529 | 0.001781 | 0.001274 |
| adapt_tpl_adt_empty.test | RUN | 0.237713 | 0.603564 | 0.635405 | 0.001769 | 0.001848 | 0.001360 |
| adapt_tpl_struct.test | RUN | 0.247331 | 0.663709 | 0.684940 | 0.001756 | 0.001648 | 0.001358 |
| adapt_tpl_struct_empty.test | RUN | 0.231042 | 0.622751 | 0.636962 | 0.001758 | 0.001550 | 0.001406 |
| adt_attribute_proxy.test | RUN | 0.256266 | 0.582501 | 0.657448 | 0.001892 | 0.001936 | 0.001378 |
| define_struct.test | RUN | 0.321443 | 0.819540 | 0.874495 | 0.001670 | 0.001696 | 0.001675 |
| define_struct_empty.test | RUN | 0.275296 | 0.667934 | 0.712346 | 0.001630 | 0.001703 | 0.001660 |
| define_struct_move.test | RUN | 0.178912 | 0.388985 | 0.421123 | 0.001718 | 0.001694 | 0.001459 |
| define_struct_inline.test | RUN | 0.324850 | 1.001248 | 0.991450 | 0.001653 | 0.001801 | 0.001900 |
| define_struct_inline_empty.test | RUN | 0.276380 | 0.708185 | 0.746829 | 0.001568 | 0.001606 | 0.001650 |
| define_struct_inline_move.test | RUN | 0.179922 | 0.369270 | 0.442313 | 0.001626 | 0.001797 | 0.001624 |
| define_assoc_struct.test | RUN | 0.314210 | 0.779783 | 0.872037 | 0.001782 | 0.001840 | 0.001674 |
| define_assoc_struct_empty.test | RUN | 0.277355 | 0.661947 | 0.757881 | 0.001819 | 0.001944 | 0.001754 |
| define_assoc_struct_move.test | RUN | 0.177077 | 0.369709 | 0.428450 | 0.001780 | 0.001562 | 0.001578 |
| define_tpl_struct.test | RUN | 0.296463 | 0.796769 | 0.838732 | 0.001785 | 0.001748 | 0.001647 |
| define_tpl_struct_empty.test | RUN | 0.286553 | 0.666434 | 0.740608 | 0.001664 | 0.001661 | 0.001774 |
| define_tpl_struct_move.test | RUN | 0.206685 | 0.392638 | 0.445867 | 0.001790 | 0.001593 | 0.001288 |
| define_tpl_struct_inline.test | RUN | 0.336246 | 0.890004 | 0.947429 | 0.001840 | 0.001597 | 0.001389 |
| define_tpl_struct_inline_empty.test | RUN | 0.284869 | 0.658211 | 0.746168 | 0.001410 | 0.001828 | 0.001712 |
| define_tpl_struct_inline_move.test | RUN | 0.180391 | 0.377241 | 0.456875 | 0.001563 | 0.001680 | 0.001678 |
| define_assoc_tpl_struct.test | RUN | 0.302130 | 0.803350 | 0.880421 | 0.001761 | 0.001846 | 0.001646 |
| define_assoc_tpl_struct_empty.test | RUN | 0.268776 | 0.662678 | 0.767569 | 0.001414 | 0.001570 | 0.001522 |
| define_assoc_tpl_struct_move.test | RUN | 0.175433 | 0.379405 | 0.431178 | 0.001718 | 0.001724 | 0.001704 |
| std_tuple.test | RUN | 0.188547 | 0.419536 | 0.511045 | 0.001639 | 0.001762 | 0.001540 |
| std_tuple_iterator.test | RUN | 0.185819 | 0.441192 | 0.499679 | 0.001579 | 0.001756 | 0.001433 |
| ref_vector.test | RUN | 0.210421 | 0.441729 | 0.523397 | 0.001900 | 0.001646 | 0.001700 |
| flatten_view.test | RUN | 0.228804 | 0.552995 | 0.686013 | 0.001708 | 0.001635 | 0.001782 |
| github-159.test | COMPILE | 0.100200 | 0.206354 | 0.251452 | — | — | — |
| github-176.test | RUN | 0.211043 | 0.485707 | 0.562920 | 0.001744 | 0.001715 | 0.001932 |
| size.test | COMPILE | 0.178458 | 0.341175 | 0.435238 | — | — | — |
| fused.test | RUN | 0.245189 | 0.533028 | 0.680692 | 0.001723 | 0.001695 | 0.001723 |
| fused_function_object.test | RUN | 0.183028 | 0.404416 | 0.521033 | 0.001498 | 0.001596 | 0.001740 |
| fused_procedure.test | RUN | 0.238401 | 0.502935 | 0.633883 | 0.001689 | 0.001748 | 0.002331 |
| unfused.test | RUN | 0.196194 | 0.425471 | 0.505037 | 0.001808 | 0.001580 | 0.001904 |
| unfused_typed.test | RUN | 0.196262 | 0.427041 | 0.548378 | 0.001652 | 0.001758 | 0.001664 |
| make_fused.test | RUN | 0.240403 | 0.519200 | 0.667668 | 0.001533 | 0.001527 | 0.001698 |
| make_fused_function_object.test | RUN | 0.186643 | 0.384694 | 0.476753 | 0.001734 | 0.001650 | 0.001594 |
| make_fused_procedure.test | RUN | 0.246202 | 0.502300 | 0.607138 | 0.001740 | 0.001570 | 0.001714 |
| make_unfused.test | RUN | 0.191450 | 0.390099 | 0.500664 | 0.001971 | 0.001764 | 0.001761 |
| invoke.test | RUN | 0.512239 | 1.416198 | 1.763149 | 0.001455 | 0.001555 | 0.001442 |
| invoke_function_object.test | RUN | 0.240422 | 0.501517 | 0.623168 | 0.002156 | 0.001780 | 0.001764 |
| invoke_procedure.test | RUN | 0.412538 | 1.052248 | 1.312534 | 0.001672 | 0.001469 | 0.001271 |
| swap.test | RUN | 0.288607 | 0.650606 | 0.803006 | 0.001478 | 0.001748 | 0.001765 |
| is_sequence.test | COMPILE | 0.048860 | 0.096928 | 0.108578 | — | — | — |
| is_view.test | COMPILE | 0.048448 | 0.098731 | 0.109687 | — | — | — |
| pair_deque.test | COMPILE | 0.101053 | 0.218414 | 0.256877 | — | — | — |
| pair_list.test | COMPILE | 0.100803 | 0.197098 | 0.242168 | — | — | — |
| pair_map.test | COMPILE | 0.102312 | 0.210293 | 0.239184 | — | — | — |
| pair_set.test | COMPILE | 0.103036 | 0.216301 | 0.239057 | — | — | — |
| pair_vector.test | COMPILE | 0.101145 | 0.206860 | 0.226379 | — | — | — |
| pair_nest.test | COMPILE | 0.043976 | 0.088619 | 0.096640 | — | — | — |
| index_sequence.test | COMPILE | 0.036216 | 0.064137 | 0.070316 | — | — | — |
| and.test | COMPILE | 0.028717 | 0.049441 | 0.055070 | — | — | — |
| tag_of.test | COMPILE | 0.047084 | 0.093355 | 0.104825 | — | — | — |
| unused.test | COMPILE | 0.026028 | 0.060529 | 0.062894 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.044613 | 0.088452 | 0.098411 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.042743 | 0.075967 | 0.074531 | — | — | — |
| quick.test | RUN | 0.138062 | 0.283525 | 0.357229 | 0.000561 | 0.001116 | 0.001237 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.999×, 0.999× | 1.001× |
| clang | 1.020×† | 1.045×, 0.995× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000940s | 0.000962s | 0.000929s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000926s | 0.000984s | 0.000911s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000917s | 0.000948s | 0.000945s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000927s | 0.000915s | 0.000936s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000921s | 0.000940s | 0.000934s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000904s | 0.000943s | 0.000935s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000912s | 0.000934s | 0.000934s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000904s | 0.000924s | 0.000927s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000914s | 0.000917s | 0.000919s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000901s | 0.000942s | 0.000926s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000915s | 0.000921s | 0.000912s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000912s | 0.000923s | 0.000902s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000924s | 0.000933s | 0.000916s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000893s | 0.000900s | 0.000898s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000933s | 0.000944s | 0.000935s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000935s | 0.000909s | 0.000919s | byte equality observed |
| adapt_struct.test | 10 | 0.000935s | 0.000920s | 0.000935s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000913s | 0.000930s | 0.000908s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000939s | 0.000910s | 0.000919s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000935s | 0.000918s | 0.000920s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000928s | 0.000919s | 0.000927s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000935s | 0.000924s | 0.000919s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000919s | 0.000918s | 0.000917s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000925s | 0.000916s | 0.000909s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000902s | 0.000908s | 0.000910s | byte equality observed |
| all.test | 10 | 0.000900s | 0.000886s | 0.000886s | byte equality observed |
| any.test | 10 | 0.000892s | 0.000889s | 0.000903s | byte equality observed |
| array.test | 10 | 0.000905s | 0.000875s | 0.000884s | byte equality observed |
| as_deque.test | 10 | 0.000900s | 0.000885s | 0.000919s | byte equality observed |
| as_list.test | 10 | 0.000942s | 0.000956s | 0.000942s | byte equality observed |
| as_map.test | 10 | 0.000921s | 0.000912s | 0.000923s | byte equality observed |
| as_map_assoc.test | 10 | 0.000893s | 0.000887s | 0.000920s | byte equality observed |
| as_set.test | 10 | 0.000921s | 0.000909s | 0.000911s | byte equality observed |
| as_vector.test | 10 | 0.000928s | 0.000922s | 0.000924s | byte equality observed |
| back_extended_deque.test | 10 | 0.000896s | 0.000911s | 0.000882s | byte equality observed |
| boost_array.test | 10 | 0.000901s | 0.000875s | 0.000890s | byte equality observed |
| boost_tuple.test | 10 | 0.000934s | 0.000925s | 0.000944s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000884s | 0.000879s | 0.000920s | byte equality observed |
| clear.test | 10 | 0.000932s | 0.000899s | 0.000924s | byte equality observed |
| cons.test | 10 | 0.000930s | 0.000924s | 0.000938s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000901s | 0.000909s | 0.000901s | byte equality observed |
| convert_deque.test | 10 | 0.000902s | 0.000885s | 0.000903s | byte equality observed |
| convert_list.test | 10 | 0.000910s | 0.000887s | 0.000910s | byte equality observed |
| convert_std_pair.test | 10 | 0.000910s | 0.000939s | 0.000904s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000906s | 0.000877s | 0.000886s | byte equality observed |
| convert_vector.test | 10 | 0.000895s | 0.000907s | 0.000919s | byte equality observed |
| copy.test | 10 | 0.000884s | 0.000881s | 0.000898s | byte equality observed |
| count.test | 10 | 0.000912s | 0.000926s | 0.000912s | byte equality observed |
| count_if.test | 10 | 0.000917s | 0.000905s | 0.000904s | byte equality observed |
| deduce_sequence.test | 10 | 0.000908s | 0.000903s | 0.000907s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000933s | 0.000961s | 0.000928s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000926s | 0.000942s | 0.000917s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000899s | 0.000896s | 0.000899s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000930s | 0.000922s | 0.000926s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000907s | 0.000928s | 0.000924s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000906s | 0.000903s | 0.000895s | byte equality observed |
| define_struct.test | 10 | 0.000961s | 0.000938s | 0.000918s | byte equality observed |
| define_struct_empty.test | 10 | 0.000921s | 0.000922s | 0.000920s | byte equality observed |
| define_struct_inline.test | 10 | 0.000939s | 0.000938s | 0.000922s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000916s | 0.000942s | 0.000929s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000896s | 0.000927s | 0.000911s | byte equality observed |
| define_struct_move.test | 10 | 0.000926s | 0.000910s | 0.000876s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000917s | 0.000939s | 0.000917s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000938s | 0.000929s | 0.000911s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000935s | 0.000905s | 0.000919s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000932s | 0.000915s | 0.000909s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000904s | 0.000898s | 0.000888s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000899s | 0.000905s | 0.000891s | byte equality observed |
| deque_comparison.test | 10 | 0.000891s | 0.000880s | 0.000898s | byte equality observed |
| deque_construction.test | 10 | 0.000897s | 0.000913s | 0.000900s | byte equality observed |
| deque_copy.test | 10 | 0.000909s | 0.000906s | 0.000913s | byte equality observed |
| deque_hash.test | 10 | 0.000905s | 0.000912s | 0.000899s | byte equality observed |
| deque_iterator.test | 10 | 0.000881s | 0.000926s | 0.000892s | byte equality observed |
| deque_make.test | 10 | 0.000897s | 0.000902s | 0.000886s | byte equality observed |
| deque_misc.test | 10 | 0.000894s | 0.000911s | 0.000909s | byte equality observed |
| deque_move.test | 10 | 0.000915s | 0.000909s | 0.000915s | byte equality observed |
| deque_mutate.test | 10 | 0.000889s | 0.000903s | 0.000901s | byte equality observed |
| deque_nest.test | 10 | 0.000903s | 0.000891s | 0.000928s | byte equality observed |
| deque_tie.test | 10 | 0.000886s | 0.000893s | 0.000907s | byte equality observed |
| deque_value_at.test | 10 | 0.000887s | 0.000912s | 0.000927s | byte equality observed |
| erase.test | 10 | 0.000921s | 0.000926s | 0.000921s | byte equality observed |
| erase_key.test | 10 | 0.000941s | 0.000936s | 0.000921s | byte equality observed |
| filter.test | 10 | 0.000912s | 0.000912s | 0.000915s | byte equality observed |
| filter_if.test | 10 | 0.000924s | 0.000901s | 0.000925s | byte equality observed |
| filter_view.test | 10 | 0.000934s | 0.000887s | 0.000929s | byte equality observed |
| find.test | 10 | 0.000922s | 0.000902s | 0.000926s | byte equality observed |
| find_if.test | 10 | 0.000910s | 0.000898s | 0.000922s | byte equality observed |
| flatten.test | 10 | 0.000909s | 0.000886s | 0.000906s | byte equality observed |
| flatten_view.test | 10 | 0.000905s | 0.000904s | 0.000908s | byte equality observed |
| fold.test | 10 | 0.000917s | 0.000915s | 0.000912s | byte equality observed |
| for_each.test | 10 | 0.000927s | 0.000927s | 0.000935s | byte equality observed |
| front_extended_deque.test | 10 | 0.000894s | 0.000897s | 0.000902s | byte equality observed |
| fused.test | 10 | 0.000897s | 0.000882s | 0.000887s | byte equality observed |
| fused_function_object.test | 10 | 0.000886s | 0.000891s | 0.000885s | byte equality observed |
| fused_procedure.test | 10 | 0.000913s | 0.000896s | 0.000908s | byte equality observed |
| github-176.test | 10 | 0.000902s | 0.000898s | 0.000909s | byte equality observed |
| hash.test | 10 | 0.000918s | 0.000891s | 0.000895s | byte equality observed |
| identity_view.test | 10 | 0.000928s | 0.000926s | 0.000946s | byte equality observed |
| insert.test | 10 | 0.000936s | 0.000933s | 0.000939s | byte equality observed |
| insert_range.test | 10 | 0.000953s | 0.000921s | 0.000962s | byte equality observed |
| invoke.test | 10 | 0.000901s | 0.000900s | 0.000944s | byte equality observed |
| invoke_function_object.test | 10 | 0.000921s | 0.000906s | 0.000926s | byte equality observed |
| invoke_procedure.test | 10 | 0.000909s | 0.000914s | 0.000937s | byte equality observed |
| io.test | 10 | 0.001039s | 0.001023s | 0.001071s | byte equality observed |
| iter_fold.test | 10 | 0.000916s | 0.000915s | 0.000961s | byte equality observed |
| iterator_range.test | 10 | 0.000946s | 0.000912s | 0.000976s | byte equality observed |
| join.test | 10 | 0.000880s | 0.000889s | 0.000927s | byte equality observed |
| joint_view.test | 10 | 0.000969s | 0.000948s | 0.000976s | byte equality observed |
| list_comparison.test | 10 | 0.000900s | 0.000889s | 0.000939s | byte equality observed |
| list_construction.test | 10 | 0.000903s | 0.000896s | 0.000956s | byte equality observed |
| list_copy.test | 10 | 0.000897s | 0.000891s | 0.000954s | byte equality observed |
| list_hash.test | 10 | 0.000900s | 0.000925s | 0.000962s | byte equality observed |
| list_iterator.test | 10 | 0.000920s | 0.000943s | 0.000910s | byte equality observed |
| list_make.test | 10 | 0.000921s | 0.000897s | 0.000914s | byte equality observed |
| list_misc.test | 10 | 0.000906s | 0.000901s | 0.000925s | byte equality observed |
| list_mutate.test | 10 | 0.000920s | 0.000919s | 0.000905s | byte equality observed |
| list_nest.test | 10 | 0.000899s | 0.000927s | 0.000882s | byte equality observed |
| list_tie.test | 10 | 0.000911s | 0.000916s | 0.000903s | byte equality observed |
| list_value_at.test | 10 | 0.000911s | 0.000917s | 0.000920s | byte equality observed |
| make_fused.test | 10 | 0.000897s | 0.000933s | 0.000915s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000894s | 0.000920s | 0.000906s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000899s | 0.000935s | 0.000925s | byte equality observed |
| make_list.test | 10 | 0.000922s | 0.000947s | 0.000919s | byte equality observed |
| make_unfused.test | 10 | 0.000915s | 0.000934s | 0.000929s | byte equality observed |
| make_vector.test | 10 | 0.000927s | 0.000945s | 0.000922s | byte equality observed |
| map.test | 10 | 0.000943s | 0.000936s | 0.000948s | byte equality observed |
| map_comparison.test | 10 | 0.000876s | 0.000890s | 0.000904s | byte equality observed |
| map_construction.test | 10 | 0.000897s | 0.000891s | 0.000912s | byte equality observed |
| map_copy.test | 10 | 0.000907s | 0.000899s | 0.000908s | byte equality observed |
| map_misc.test | 10 | 0.000904s | 0.000896s | 0.000897s | byte equality observed |
| map_move.test | 10 | 0.000921s | 0.000926s | 0.000932s | byte equality observed |
| map_mutate.test | 10 | 0.000904s | 0.000898s | 0.000897s | byte equality observed |
| map_tie.test | 10 | 0.000904s | 0.000898s | 0.000917s | byte equality observed |
| move.test | 10 | 0.000910s | 0.000884s | 0.000898s | byte equality observed |
| nil.test | 10 | 0.000891s | 0.000910s | 0.000898s | byte equality observed |
| none.test | 10 | 0.000893s | 0.000890s | 0.000893s | byte equality observed |
| nview.test | 10 | 0.000904s | 0.000916s | 0.000907s | byte equality observed |
| pop_back.test | 10 | 0.000945s | 0.000925s | 0.000947s | byte equality observed |
| pop_front.test | 10 | 0.000942s | 0.000919s | 0.000956s | byte equality observed |
| push_back.test | 10 | 0.000933s | 0.000930s | 0.000949s | byte equality observed |
| push_front.test | 10 | 0.000924s | 0.000925s | 0.000924s | byte equality observed |
| quick.test | 10 | 0.000420s | 0.000888s | 0.000894s | byte equality observed |
| ref_vector.test | 10 | 0.000900s | 0.000925s | 0.000899s | byte equality observed |
| remove.test | 10 | 0.000930s | 0.000941s | 0.000923s | byte equality observed |
| remove_if.test | 10 | 0.000918s | 0.000934s | 0.000933s | byte equality observed |
| repetitive_view.test | 10 | 0.000908s | 0.000904s | 0.000890s | byte equality observed |
| replace.test | 10 | 0.000928s | 0.000913s | 0.000924s | byte equality observed |
| replace_if.test | 10 | 0.000925s | 0.000940s | 0.000941s | byte equality observed |
| reverse.test | 10 | 0.000911s | 0.000909s | 0.000928s | byte equality observed |
| reverse_fold.test | 10 | 0.000904s | 0.000900s | 0.000911s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000915s | 0.000912s | 0.000926s | byte equality observed |
| reverse_view.test | 10 | 0.000919s | 0.000930s | 0.000932s | byte equality observed |
| segmented_find.test | 10 | 0.000881s | 0.000885s | 0.000916s | byte equality observed |
| segmented_find_if.test | 10 | 0.000890s | 0.000886s | 0.000913s | byte equality observed |
| segmented_fold.test | 10 | 0.000902s | 0.000906s | 0.000921s | byte equality observed |
| segmented_for_each.test | 10 | 0.000935s | 0.000933s | 0.000942s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000935s | 0.000930s | 0.000949s | byte equality observed |
| set.test | 10 | 0.000916s | 0.000922s | 0.000932s | byte equality observed |
| single_view.test | 10 | 0.000919s | 0.000938s | 0.000931s | byte equality observed |
| std_array.test | 10 | 0.000893s | 0.000881s | 0.000897s | byte equality observed |
| std_pair.test | 10 | 0.000936s | 0.000933s | 0.000960s | byte equality observed |
| std_tuple.test | 10 | 0.000890s | 0.000902s | 0.000926s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000891s | 0.000904s | 0.000933s | byte equality observed |
| swap.test | 10 | 0.000907s | 0.000912s | 0.000903s | byte equality observed |
| transform.test | 10 | 0.000928s | 0.000899s | 0.000941s | byte equality observed |
| transform_view.test | 10 | 0.000947s | 0.000950s | 0.000968s | byte equality observed |
| tuple_comparison.test | 10 | 0.000892s | 0.000917s | 0.000902s | byte equality observed |
| tuple_construction.test | 10 | 0.000931s | 0.000905s | 0.000920s | byte equality observed |
| tuple_conversion.test | 10 | 0.000892s | 0.000891s | 0.000905s | byte equality observed |
| tuple_copy.test | 10 | 0.000891s | 0.000917s | 0.000897s | byte equality observed |
| tuple_element.test | 10 | 0.000892s | 0.000922s | 0.000888s | byte equality observed |
| tuple_hash.test | 10 | 0.000897s | 0.000939s | 0.000903s | byte equality observed |
| tuple_make.test | 10 | 0.000884s | 0.000920s | 0.000892s | byte equality observed |
| tuple_misc.test | 10 | 0.000893s | 0.000902s | 0.000904s | byte equality observed |
| tuple_mutate.test | 10 | 0.000884s | 0.000881s | 0.000893s | byte equality observed |
| tuple_nest.test | 10 | 0.000885s | 0.000921s | 0.000896s | byte equality observed |
| tuple_tie.test | 10 | 0.000904s | 0.000892s | 0.000901s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000892s | 0.000906s | 0.000913s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000903s | 0.000920s | 0.000905s | byte equality observed |
| unfused.test | 10 | 0.000893s | 0.000903s | 0.000884s | byte equality observed |
| unfused_typed.test | 10 | 0.000903s | 0.000880s | 0.000899s | byte equality observed |
| vector_comparison.test | 10 | 0.000893s | 0.000896s | 0.000907s | byte equality observed |
| vector_construction.test | 10 | 0.000895s | 0.000899s | 0.000901s | byte equality observed |
| vector_conversion.test | 10 | 0.000897s | 0.000891s | 0.000915s | byte equality observed |
| vector_copy.test | 10 | 0.000907s | 0.000944s | 0.000878s | byte equality observed |
| vector_hash.test | 10 | 0.000904s | 0.000940s | 0.000891s | byte equality observed |
| vector_iterator.test | 10 | 0.000894s | 0.000904s | 0.000896s | byte equality observed |
| vector_make.test | 10 | 0.000914s | 0.000886s | 0.000893s | byte equality observed |
| vector_misc.test | 10 | 0.000897s | 0.000885s | 0.000919s | byte equality observed |
| vector_move.test | 10 | 0.000910s | 0.000933s | 0.000911s | byte equality observed |
| vector_mutate.test | 10 | 0.000895s | 0.000884s | 0.000906s | byte equality observed |
| vector_n.test | 10 | 0.000919s | 0.000932s | 0.000943s | byte equality observed |
| vector_nest.test | 10 | 0.000883s | 0.000891s | 0.000903s | byte equality observed |
| vector_tie.test | 10 | 0.000904s | 0.000880s | 0.000922s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000889s | 0.000900s | 0.000919s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000900s | 0.000904s | 0.000911s | byte equality observed |
| vector_value_at.test | 10 | 0.000903s | 0.000901s | 0.000917s | byte equality observed |
| zip.test | 10 | 0.000890s | 0.000882s | 0.000902s | byte equality observed |
| zip2.test | 10 | 0.000900s | 0.000896s | 0.000896s | byte equality observed |
| zip_ignore.test | 10 | 0.000897s | 0.000868s | 0.000911s | byte equality observed |
| zip_view.test | 10 | 0.000885s | 0.000885s | 0.000899s | byte equality observed |
| zip_view2.test | 10 | 0.000883s | 0.000887s | 0.000921s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000898s | 0.000876s | 0.000901s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
