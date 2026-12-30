# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.393715 | 0.898380 | 1.116159 | 0.001572 | 0.001608 | 0.001462 |
| any.test | RUN | 0.383391 | 0.838915 | 1.052438 | 0.001641 | 0.001347 | 0.001794 |
| clear.test | RUN | 0.289819 | 0.788804 | 0.877579 | 0.001483 | 0.001717 | 0.001652 |
| copy.test | RUN | 0.245287 | 0.577027 | 0.709662 | 0.001536 | 0.001883 | 0.001674 |
| count.test | RUN | 0.272440 | 0.645217 | 0.789529 | 0.001495 | 0.001580 | 0.001500 |
| count_if.test | RUN | 0.255703 | 0.600221 | 0.720364 | 0.001540 | 0.001819 | 0.001693 |
| erase.test | RUN | 0.365017 | 1.079982 | 1.195226 | 0.001705 | 0.001712 | 0.001415 |
| erase_key.test | RUN | 0.354272 | 1.064856 | 1.129891 | 0.001560 | 0.001646 | 0.001668 |
| filter.test | RUN | 0.322902 | 0.891803 | 1.004018 | 0.001664 | 0.001843 | 0.001706 |
| filter_if.test | RUN | 0.359687 | 1.051677 | 1.184685 | 0.001632 | 0.001743 | 0.001680 |
| find.test | RUN | 0.311006 | 0.737608 | 0.898296 | 0.001554 | 0.001532 | 0.001466 |
| find_if.test | RUN | 0.291394 | 0.655782 | 0.827591 | 0.001633 | 0.001727 | 0.001866 |
| fold.test | RUN | 0.319477 | 0.823558 | 1.007992 | 0.001696 | 0.001858 | 0.001620 |
| for_each.test | RUN | 0.287734 | 0.751682 | 0.880171 | 0.001687 | 0.001876 | 0.001688 |
| insert.test | RUN | 0.418222 | 1.327793 | 1.438550 | 0.001692 | 0.001653 | 0.001833 |
| insert_range.test | RUN | 0.416037 | 1.328532 | 1.448216 | 0.001483 | 0.001547 | 0.001496 |
| iter_fold.test | RUN | 0.492976 | 1.260060 | 1.658966 | 0.001699 | 0.001717 | 0.001736 |
| move.test | RUN | 0.246143 | 0.608888 | 0.721770 | 0.001759 | 0.001694 | 0.001573 |
| none.test | RUN | 0.402140 | 0.860811 | 1.091371 | 0.001507 | 0.001760 | 0.001545 |
| pop_back.test | RUN | 0.393940 | 1.167375 | 1.268735 | 0.001742 | 0.001788 | 0.001683 |
| pop_front.test | RUN | 0.336057 | 0.928121 | 1.031561 | 0.001728 | 0.001664 | 0.001574 |
| push_back.test | RUN | 0.409530 | 1.329758 | 1.397571 | 0.001814 | 0.001805 | 0.001758 |
| push_front.test | RUN | 0.366408 | 1.104644 | 1.184057 | 0.001706 | 0.001768 | 0.001741 |
| remove.test | RUN | 0.410319 | 1.274989 | 1.418339 | 0.001568 | 0.001700 | 0.001631 |
| remove_if.test | RUN | 0.363593 | 1.032517 | 1.189290 | 0.001714 | 0.001651 | 0.001716 |
| replace.test | RUN | 0.349510 | 1.015887 | 1.127555 | 0.001708 | 0.001824 | 0.001703 |
| replace_if.test | RUN | 0.337677 | 1.010527 | 1.096474 | 0.001860 | 0.001834 | 0.001722 |
| reverse_fold.test | RUN | 0.541451 | 1.414926 | 1.860502 | 0.001574 | 0.001715 | 0.001728 |
| reverse_iter_fold.test | RUN | 0.554382 | 1.446243 | 1.986779 | 0.001768 | 0.001633 | 0.001396 |
| reverse.test | RUN | 0.344958 | 1.046703 | 1.139093 | 0.001838 | 0.001711 | 0.001784 |
| segmented_for_each.test | RUN | 0.582756 | 1.943094 | 2.293978 | 0.001690 | 0.001610 | 0.001611 |
| segmented_find.test | RUN | 0.356470 | 1.042591 | 1.294755 | 0.001560 | 0.001596 | 0.001604 |
| segmented_find_if.test | RUN | 0.365854 | 1.034593 | 1.272631 | 0.001517 | 0.001650 | 0.001634 |
| segmented_fold.test | RUN | 0.447966 | 1.359569 | 1.635214 | 0.001833 | 0.001870 | 0.001668 |
| transform.test | RUN | 0.376285 | 1.114139 | 1.190529 | 0.001854 | 0.001772 | 0.001713 |
| join.test | RUN | 0.253047 | 0.664259 | 0.832024 | 0.001704 | 0.001635 | 0.001692 |
| zip.test | RUN | 0.460642 | 1.268582 | 1.560201 | 0.001720 | 0.001798 | 0.001656 |
| zip2.test | RUN | 0.440717 | 1.202407 | 1.500799 | 0.001579 | 0.001829 | 0.001570 |
| zip_ignore.test | RUN | 0.347991 | 0.852523 | 1.004612 | 0.001518 | 0.001696 | 0.001549 |
| flatten.test | RUN | 0.323304 | 0.914625 | 1.032295 | 0.001574 | 0.001751 | 0.001688 |
| ticket-5490.test | COMPILE | 0.169860 | 0.392756 | 0.456369 | — | — | — |
| as_deque.test | RUN | 0.318814 | 0.878251 | 1.077238 | 0.001736 | 0.001679 | 0.001498 |
| as_list.test | RUN | 0.367643 | 1.089474 | 1.201280 | 0.001777 | 0.001510 | 0.001657 |
| as_map.test | RUN | 0.362038 | 0.951770 | 1.195902 | 0.001570 | 0.001732 | 0.001550 |
| as_map_assoc.test | RUN | 0.351742 | 0.998017 | 1.111836 | 0.001585 | 0.001801 | 0.001713 |
| as_set.test | RUN | 0.408571 | 1.223894 | 1.387641 | 0.001876 | 0.001600 | 0.001499 |
| as_vector.test | RUN | 0.381039 | 1.114129 | 1.227596 | 0.001594 | 0.001724 | 0.001600 |
| boost_tuple.test | RUN | 0.372857 | 1.087688 | 1.189233 | 0.001342 | 0.001449 | 0.001533 |
| boost_tuple_iterator.test | RUN | 0.253382 | 0.637552 | 0.721363 | 0.001632 | 0.001660 | 0.001694 |
| cons.test | RUN | 0.478625 | 1.243353 | 1.426839 | 0.001720 | 0.001683 | 0.001706 |
| convert_boost_tuple.test | RUN | 0.297432 | 0.943498 | 0.954226 | 0.001585 | 0.001548 | 0.001356 |
| convert_deque.test | RUN | 0.299267 | 0.946114 | 0.939413 | 0.001550 | 0.001458 | 0.001574 |
| convert_list.test | RUN | 0.298824 | 0.951561 | 0.946365 | 0.001509 | 0.001739 | 0.001653 |
| convert_std_pair.test | RUN | 0.315891 | 0.938624 | 0.959991 | 0.001688 | 0.001488 | 0.001528 |
| convert_std_tuple.test | RUN | 0.292995 | 0.913644 | 0.938937 | 0.001379 | 0.001621 | 0.001774 |
| convert_vector.test | RUN | 0.297064 | 0.935923 | 0.926443 | 0.001624 | 0.001512 | 0.001498 |
| filter_view.test | RUN | 0.358146 | 0.981039 | 1.112997 | 0.001754 | 0.001802 | 0.001677 |
| hash.test | RUN | 0.352340 | 0.884675 | 1.050970 | 0.001575 | 0.001582 | 0.001778 |
| io.test | RUN | 0.389417 | 1.276814 | 1.303993 | 0.001828 | 0.002041 | 0.002082 |
| iterator_range.test | RUN | 0.336189 | 0.934205 | 1.050243 | 0.001514 | 0.001748 | 0.001571 |
| joint_view.test | RUN | 0.465112 | 1.574909 | 1.603259 | 0.001866 | 0.001685 | 0.001800 |
| list_comparison.test | RUN | 0.257747 | 0.652345 | 0.766524 | 0.001432 | 0.001657 | 0.001698 |
| list_construction.test | RUN | 0.255606 | 0.641550 | 0.744642 | 0.001508 | 0.001595 | 0.001461 |
| list_copy.test | RUN | 0.381597 | 1.154502 | 1.311080 | 0.001652 | 0.001602 | 0.001629 |
| list_iterator.test | RUN | 0.252907 | 0.650247 | 0.723419 | 0.001701 | 0.001442 | 0.001676 |
| list_hash.test | RUN | 0.346707 | 1.278938 | 1.072141 | 0.001517 | 0.001744 | 0.001586 |
| list_make.test | RUN | 0.272496 | 0.705999 | 0.798395 | 0.002156 | 0.001634 | 0.001708 |
| list_misc.test | RUN | 0.350996 | 0.838048 | 0.988137 | 0.001731 | 0.001638 | 0.001840 |
| list_mutate.test | RUN | 0.241542 | 0.557022 | 0.667929 | 0.001575 | 0.001700 | 0.001524 |
| list_nest.test | RUN | 0.467488 | 1.563755 | 1.815411 | 0.001676 | 0.001422 | 0.001433 |
| list_tie.test | RUN | 0.255264 | 0.643042 | 0.749721 | 0.001695 | 0.001648 | 0.001656 |
| list_value_at.test | RUN | 0.248921 | 0.578641 | 0.689653 | 0.001528 | 0.001696 | 0.001738 |
| deque_comparison.test | RUN | 0.255502 | 0.663857 | 0.801214 | 0.001548 | 0.001808 | 0.001586 |
| deque_construction.test | RUN | 0.260680 | 0.629670 | 0.758813 | 0.001642 | 0.001760 | 0.001633 |
| deque_copy.test | RUN | 0.365456 | 1.077416 | 1.213637 | 0.001711 | 0.001586 | 0.001703 |
| deque_iterator.test | RUN | 0.253742 | 0.667473 | 0.741588 | 0.001736 | 0.001763 | 0.001609 |
| deque_hash.test | RUN | 0.347128 | 1.237072 | 1.057859 | 0.001544 | 0.001791 | 0.001670 |
| deque_is_constructible.test | COMPILE | 0.136656 | 0.292456 | 0.341552 | — | — | — |
| deque_make.test | RUN | 0.262848 | 0.669063 | 0.792338 | 0.001642 | 0.001754 | 0.001640 |
| deque_misc.test | RUN | 0.337008 | 0.843083 | 0.960505 | 0.001431 | 0.001637 | 0.001743 |
| deque_move.test | RUN | 0.266093 | 0.676383 | 0.760864 | 0.001567 | 0.001689 | 0.001546 |
| deque_mutate.test | RUN | 0.239058 | 0.551719 | 0.672038 | 0.001435 | 0.001720 | 0.001194 |
| deque_nest.test | RUN | 0.706803 | 2.509752 | 2.930890 | 0.001746 | 0.001693 | 0.001736 |
| deque_tie.test | RUN | 0.245648 | 0.599147 | 0.717645 | 0.001642 | 0.001741 | 0.001521 |
| deque_value_at.test | RUN | 0.244452 | 0.572566 | 0.673323 | 0.001528 | 0.001606 | 0.001619 |
| front_extended_deque.test | RUN | 0.349578 | 0.851463 | 1.004821 | 0.001670 | 0.001738 | 0.001702 |
| back_extended_deque.test | RUN | 0.344372 | 0.859851 | 1.051470 | 0.001644 | 0.001716 | 0.001772 |
| make_list.test | RUN | 0.269430 | 0.701571 | 0.788824 | 0.001758 | 0.001660 | 0.001669 |
| make_vector.test | RUN | 0.267300 | 0.671313 | 0.769477 | 0.001617 | 0.001674 | 0.001609 |
| map.test | RUN | 0.371187 | 1.072037 | 1.167300 | 0.001846 | 0.001698 | 0.001587 |
| map_comparison.test | RUN | 0.263339 | 0.667309 | 0.773885 | 0.001619 | 0.001663 | 0.001710 |
| map_construction.test | RUN | 0.265273 | 0.652190 | 0.759581 | 0.001551 | 0.001608 | 0.001411 |
| map_copy.test | RUN | 0.308428 | 0.812014 | 0.957851 | 0.001607 | 0.001798 | 0.001657 |
| map_misc.test | RUN | 0.334400 | 0.845171 | 0.968764 | 0.001564 | 0.001689 | 0.001557 |
| map_move.test | RUN | 0.266084 | 0.699117 | 0.767317 | 0.001752 | 0.001758 | 0.001518 |
| map_mutate.test | RUN | 0.240133 | 0.573569 | 0.669775 | 0.001578 | 0.001528 | 0.001389 |
| map_tie.test | RUN | 0.241735 | 0.549659 | 0.671631 | 0.001642 | 0.001608 | 0.001667 |
| nil.test | RUN | 0.168384 | 0.389852 | 0.472703 | 0.001788 | 0.001606 | 0.001693 |
| nview.test | RUN | 0.323692 | 0.831713 | 0.988087 | 0.001756 | 0.001762 | 0.001610 |
| reverse_view.test | RUN | 0.439213 | 1.344977 | 1.440596 | 0.001591 | 0.001806 | 0.001952 |
| segmented_iterator_range.test | RUN | 0.491989 | 1.584616 | 1.810832 | 0.001834 | 0.001694 | 0.001562 |
| set.test | RUN | 0.319839 | 0.929645 | 1.020318 | 0.001633 | 0.001600 | 0.001827 |
| single_view.test | RUN | 0.302625 | 0.828740 | 0.933171 | 0.001709 | 0.001595 | 0.001639 |
| std_pair.test | RUN | 0.381335 | 1.078419 | 1.199838 | 0.001773 | 0.001614 | 0.001570 |
| boost_array.test | RUN | 0.310665 | 0.740618 | 0.900554 | 0.001578 | 0.001726 | 0.001589 |
| array.test | RUN | 0.309790 | 0.742578 | 0.877416 | 0.001365 | 0.001607 | 0.001632 |
| std_array.test | RUN | 0.309829 | 0.740707 | 0.888988 | 0.001785 | 0.001524 | 0.001483 |
| tuple_comparison.test | RUN | 0.283065 | 0.698452 | 0.816660 | 0.001795 | 0.001751 | 0.001693 |
| tuple_construction.test | RUN | 0.281544 | 0.703303 | 0.817029 | 0.001656 | 0.001746 | 0.001563 |
| tuple_conversion.test | RUN | 0.581552 | 2.076867 | 2.655142 | 0.001494 | 0.001594 | 0.001705 |
| tuple_copy.test | RUN | 0.405360 | 1.221383 | 1.403698 | 0.001582 | 0.001696 | 0.001436 |
| tuple_element.test | RUN | 0.258815 | 0.641769 | 0.757327 | 0.001456 | 0.001224 | 0.001603 |
| tuple_make.test | RUN | 0.280808 | 0.741823 | 0.838651 | 0.001606 | 0.001560 | 0.001540 |
| tuple_misc.test | RUN | 0.355081 | 0.692277 | 1.030272 | 0.001703 | 0.001598 | 0.001618 |
| tuple_mutate.test | RUN | 0.252536 | 0.582010 | 0.748063 | 0.001748 | 0.001750 | 0.001732 |
| tuple_nest.test | RUN | 0.959341 | 4.248841 | 4.977194 | 0.001632 | 0.001790 | 0.001688 |
| tuple_hash.test | RUN | 0.358488 | 1.304122 | 1.064327 | 0.001716 | 0.001510 | 0.001620 |
| tuple_tie.test | RUN | 0.271729 | 0.640371 | 0.781622 | 0.001802 | 0.001696 | 0.001761 |
| tuple_traits__maybe_variadic.test | RUN | 0.278230 | 0.781593 | 0.844891 | 0.001616 | 0.001715 | 0.001461 |
| tuple_traits__no_variadic.test | RUN | 0.319899 | 0.836554 | 0.899911 | 0.001606 | 0.001805 | 0.001634 |
| transform_view.test | RUN | 0.427234 | 1.360911 | 1.449261 | 0.001671 | 0.001638 | 0.001621 |
| identity_view.test | RUN | 0.407861 | 1.235761 | 1.356755 | 0.001586 | 0.001793 | 0.001625 |
| vector_comparison.test | RUN | 0.261630 | 0.677760 | 0.772227 | 0.001474 | 0.001689 | 0.001666 |
| vector_construction.test | RUN | 0.263305 | 0.618930 | 0.804783 | 0.001440 | 0.001791 | 0.001712 |
| vector_conversion.test | RUN | 0.689272 | 2.817944 | 3.417558 | 0.001780 | 0.001712 | 0.001609 |
| vector_copy.test | RUN | 0.390797 | 1.218573 | 1.411009 | 0.001465 | 0.001618 | 0.001528 |
| vector_iterator.test | RUN | 0.249368 | 0.667536 | 0.714623 | 0.001523 | 0.001633 | 0.001657 |
| vector_make.test | RUN | 0.266348 | 0.697656 | 0.763661 | 0.001523 | 0.001710 | 0.001730 |
| vector_misc.test | RUN | 0.333289 | 0.843506 | 1.010021 | 0.001459 | 0.001673 | 0.001492 |
| vector_move.test | RUN | 0.263646 | 0.692996 | 0.751853 | 0.001614 | 0.001464 | 0.001874 |
| vector_mutate.test | RUN | 0.238391 | 0.571585 | 0.657533 | 0.001381 | 0.001544 | 0.001557 |
| vector_n.test | RUN | 0.293239 | 0.704447 | 0.891391 | 0.001772 | 0.001810 | 0.001800 |
| vector_nest.test | RUN | 0.992089 | 4.480786 | 5.112303 | 0.001723 | 0.001655 | 0.001466 |
| vector_hash.test | RUN | 0.346060 | 1.260711 | 1.022916 | 0.001772 | 0.001652 | 0.001808 |
| vector_tie.test | RUN | 0.254624 | 0.635737 | 0.746568 | 0.001628 | 0.001759 | 0.001571 |
| vector_traits__maybe_variadic.test | RUN | 0.266550 | 0.703969 | 0.761796 | 0.001704 | 0.001678 | 0.001738 |
| vector_traits__no_variadic.test | RUN | 0.286517 | 0.781201 | 0.819938 | 0.001662 | 0.001666 | 0.001465 |
| vector_value_at.test | RUN | 0.246205 | 0.574948 | 0.704844 | 0.001605 | 0.001783 | 0.001740 |
| zip_view.test | RUN | 0.487593 | 1.405783 | 1.788665 | 0.001617 | 0.001732 | 0.001505 |
| zip_view2.test | RUN | 0.390505 | 1.096215 | 1.353564 | 0.001597 | 0.001662 | 0.001724 |
| zip_view_ignore.test | RUN | 0.375484 | 1.008020 | 1.203560 | 0.001586 | 0.001572 | 0.001542 |
| repetitive_view.test | RUN | 0.608892 | 1.826823 | 2.279044 | 0.001681 | 0.001597 | 0.001763 |
| deduce_sequence.test | RUN | 0.303073 | 0.763300 | 0.997938 | 0.001547 | 0.001576 | 0.001663 |
| adapt_adt_named.test | RUN | 0.364410 | 1.083188 | 1.151756 | 0.001573 | 0.001717 | 0.001604 |
| adapt_adt_named_empty.test | RUN | 0.323284 | 0.865889 | 0.963447 | 0.001593 | 0.001683 | 0.001426 |
| adapt_adt.test | RUN | 0.417125 | 1.436222 | 1.390098 | 0.001454 | 0.001672 | 0.001756 |
| adapt_adt_empty.test | RUN | 0.321386 | 0.891628 | 0.968665 | 0.001612 | 0.001684 | 0.001703 |
| adapt_assoc_adt_named.test | RUN | 0.405347 | 1.118806 | 1.260296 | 0.001451 | 0.001596 | 0.001744 |
| adapt_assoc_adt_named_empty.test | RUN | 0.330834 | 0.880488 | 0.964575 | 0.001777 | 0.001782 | 0.001583 |
| adapt_assoc_adt.test | RUN | 0.414640 | 1.151745 | 1.314522 | 0.001616 | 0.001866 | 0.001427 |
| adapt_assoc_adt_empty.test | RUN | 0.317964 | 0.868811 | 0.969583 | 0.001682 | 0.001610 | 0.001603 |
| adapt_assoc_struct_named.test | RUN | 0.404001 | 1.119990 | 1.233677 | 0.001511 | 0.001786 | 0.001507 |
| adapt_assoc_struct_named_empty.test | RUN | 0.318228 | 0.858275 | 0.958129 | 0.001602 | 0.001794 | 0.001683 |
| adapt_assoc_struct.test | RUN | 0.369263 | 1.044834 | 1.165768 | 0.001633 | 0.001620 | 0.001604 |
| adapt_assoc_struct_empty.test | RUN | 0.319828 | 0.863477 | 0.952079 | 0.001495 | 0.001669 | 0.001596 |
| adapt_assoc_tpl_adt.test | RUN | 0.427132 | 1.211111 | 1.363046 | 0.001667 | 0.001860 | 0.001532 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.322298 | 0.865086 | 0.953706 | 0.001717 | 0.001624 | 0.001734 |
| adapt_assoc_tpl_struct.test | RUN | 0.356881 | 1.026208 | 1.122755 | 0.001639 | 0.001826 | 0.001521 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.316601 | 0.866808 | 0.969888 | 0.001703 | 0.001621 | 0.001538 |
| adapt_struct_named.test | RUN | 0.367545 | 1.060895 | 1.135818 | 0.001537 | 0.001607 | 0.001702 |
| adapt_struct_named_empty.test | RUN | 0.321159 | 0.866396 | 0.972327 | 0.001565 | 0.001721 | 0.001660 |
| adapt_struct.test | RUN | 0.400679 | 1.209047 | 1.309551 | 0.001629 | 0.001855 | 0.001674 |
| adapt_struct_empty.test | RUN | 0.314315 | 0.873707 | 0.972267 | 0.001914 | 0.001759 | 0.001570 |
| adapt_tpl_adt.test | RUN | 0.425946 | 1.408219 | 1.366903 | 0.001796 | 0.001602 | 0.001634 |
| adapt_tpl_adt_empty.test | RUN | 0.321045 | 0.871034 | 0.976657 | 0.001719 | 0.001820 | 0.001479 |
| adapt_tpl_struct.test | RUN | 0.338920 | 0.995578 | 1.056453 | 0.001756 | 0.001707 | 0.001527 |
| adapt_tpl_struct_empty.test | RUN | 0.316266 | 0.865610 | 0.965040 | 0.001540 | 0.001513 | 0.001628 |
| adt_attribute_proxy.test | RUN | 0.365903 | 0.859225 | 1.020385 | 0.001558 | 0.001797 | 0.001403 |
| define_struct.test | RUN | 0.440207 | 1.200933 | 1.360770 | 0.002008 | 0.001638 | 0.001690 |
| define_struct_empty.test | RUN | 0.386954 | 0.975487 | 1.122435 | 0.001694 | 0.001671 | 0.001605 |
| define_struct_move.test | RUN | 0.245539 | 0.554359 | 0.658807 | 0.001774 | 0.002034 | 0.001415 |
| define_struct_inline.test | RUN | 0.461678 | 1.444359 | 1.541267 | 0.001730 | 0.001687 | 0.001722 |
| define_struct_inline_empty.test | RUN | 0.385411 | 0.974057 | 1.131585 | 0.001579 | 0.001633 | 0.001786 |
| define_struct_inline_move.test | RUN | 0.244268 | 0.567075 | 0.669234 | 0.001611 | 0.001565 | 0.001605 |
| define_assoc_struct.test | RUN | 0.415444 | 1.142648 | 1.279176 | 0.001790 | 0.001598 | 0.001700 |
| define_assoc_struct_empty.test | RUN | 0.381594 | 0.983188 | 1.124031 | 0.001464 | 0.001758 | 0.001679 |
| define_assoc_struct_move.test | RUN | 0.247281 | 0.552946 | 0.655172 | 0.001714 | 0.001636 | 0.001673 |
| define_tpl_struct.test | RUN | 0.413581 | 1.157673 | 1.275590 | 0.001694 | 0.001908 | 0.001541 |
| define_tpl_struct_empty.test | RUN | 0.370700 | 0.973324 | 1.126964 | 0.001660 | 0.001782 | 0.001464 |
| define_tpl_struct_move.test | RUN | 0.243896 | 0.563135 | 0.673181 | 0.001720 | 0.001627 | 0.001704 |
| define_tpl_struct_inline.test | RUN | 0.436475 | 1.336151 | 1.413457 | 0.001652 | 0.001590 | 0.001774 |
| define_tpl_struct_inline_empty.test | RUN | 0.382984 | 0.985333 | 1.117041 | 0.001685 | 0.001685 | 0.001798 |
| define_tpl_struct_inline_move.test | RUN | 0.251186 | 0.553273 | 0.690145 | 0.001709 | 0.001731 | 0.001405 |
| define_assoc_tpl_struct.test | RUN | 0.412662 | 1.159828 | 1.302030 | 0.001592 | 0.001759 | 0.001694 |
| define_assoc_tpl_struct_empty.test | RUN | 0.386374 | 0.980477 | 1.116804 | 0.001810 | 0.001582 | 0.001799 |
| define_assoc_tpl_struct_move.test | RUN | 0.242365 | 0.559162 | 0.668561 | 0.001612 | 0.001814 | 0.001672 |
| std_tuple.test | RUN | 0.257599 | 0.631857 | 0.736664 | 0.001532 | 0.001438 | 0.001442 |
| std_tuple_iterator.test | RUN | 0.247900 | 0.650894 | 0.739488 | 0.001531 | 0.001769 | 0.001638 |
| ref_vector.test | RUN | 0.287486 | 0.665503 | 0.793468 | 0.001744 | 0.001834 | 0.001710 |
| flatten_view.test | RUN | 0.303971 | 0.838852 | 0.952517 | 0.001734 | 0.001708 | 0.001404 |
| github-159.test | COMPILE | 0.135984 | 0.294751 | 0.358388 | — | — | — |
| github-176.test | RUN | 0.278971 | 0.755797 | 0.790825 | 0.001718 | 0.001569 | 0.001588 |
| size.test | COMPILE | 0.239309 | 0.514371 | 0.630193 | — | — | — |
| fused.test | RUN | 0.334871 | 0.776476 | 0.947033 | 0.001640 | 0.001790 | 0.001682 |
| fused_function_object.test | RUN | 0.251706 | 0.591143 | 0.697125 | 0.001544 | 0.001645 | 0.001658 |
| fused_procedure.test | RUN | 0.320208 | 0.761841 | 0.890161 | 0.001632 | 0.001571 | 0.001606 |
| unfused.test | RUN | 0.260795 | 0.618057 | 0.743330 | 0.001686 | 0.001699 | 0.001521 |
| unfused_typed.test | RUN | 0.267130 | 0.649746 | 0.742622 | 0.001721 | 0.001656 | 0.001616 |
| make_fused.test | RUN | 0.331772 | 0.782671 | 0.937003 | 0.001693 | 0.001563 | 0.001601 |
| make_fused_function_object.test | RUN | 0.253410 | 0.606008 | 0.724686 | 0.001598 | 0.001581 | 0.001672 |
| make_fused_procedure.test | RUN | 0.329611 | 0.754695 | 0.892929 | 0.001709 | 0.001608 | 0.001618 |
| make_unfused.test | RUN | 0.252604 | 0.597669 | 0.735358 | 0.001683 | 0.001734 | 0.001666 |
| invoke.test | RUN | 0.637978 | 2.196956 | 2.481194 | 0.001621 | 0.001476 | 0.001640 |
| invoke_function_object.test | RUN | 0.314673 | 0.771143 | 0.922591 | 0.001766 | 0.001790 | 0.001718 |
| invoke_procedure.test | RUN | 0.508431 | 1.617681 | 1.883157 | 0.001766 | 0.001701 | 0.001718 |
| swap.test | RUN | 0.390982 | 1.006981 | 1.147871 | 0.001548 | 0.001558 | 0.001715 |
| is_sequence.test | COMPILE | 0.066992 | 0.140746 | 0.145474 | — | — | — |
| is_view.test | COMPILE | 0.063356 | 0.137505 | 0.145908 | — | — | — |
| pair_deque.test | COMPILE | 0.140945 | 0.319379 | 0.345330 | — | — | — |
| pair_list.test | COMPILE | 0.138226 | 0.309592 | 0.345378 | — | — | — |
| pair_map.test | COMPILE | 0.141812 | 0.334637 | 0.364335 | — | — | — |
| pair_set.test | COMPILE | 0.148913 | 0.318777 | 0.353909 | — | — | — |
| pair_vector.test | COMPILE | 0.142759 | 0.319080 | 0.352611 | — | — | — |
| pair_nest.test | COMPILE | 0.058378 | 0.127216 | 0.138925 | — | — | — |
| index_sequence.test | COMPILE | 0.047076 | 0.091692 | 0.101095 | — | — | — |
| and.test | COMPILE | 0.036895 | 0.067488 | 0.073026 | — | — | — |
| tag_of.test | COMPILE | 0.062964 | 0.135770 | 0.137722 | — | — | — |
| unused.test | COMPILE | 0.034463 | 0.084345 | 0.081158 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.060132 | 0.130194 | 0.107781 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.041544 | 0.096396 | 0.127568 | — | — | — |
| quick.test | RUN | 0.168667 | 0.426036 | 0.475217 | 0.000566 | 0.001129 | 0.001174 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 1.002×, 0.991× | 0.998× |
| clang | 1.005× | 1.000×, 1.009× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001051s | 0.001048s | 0.001068s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001047s | 0.001051s | 0.001047s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001060s | 0.001079s | 0.001067s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001039s | 0.001025s | 0.001029s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001034s | 0.001040s | 0.001022s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001049s | 0.001054s | 0.001037s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001048s | 0.001063s | 0.001020s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001035s | 0.001047s | 0.001047s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001050s | 0.001061s | 0.001043s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001045s | 0.001030s | 0.001023s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001043s | 0.001032s | 0.001038s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001042s | 0.001018s | 0.001037s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001041s | 0.001045s | 0.001032s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001048s | 0.001038s | 0.001065s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001061s | 0.001076s | 0.001058s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001046s | 0.001039s | 0.001024s | byte equality observed |
| adapt_struct.test | 10 | 0.001064s | 0.001050s | 0.001052s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001024s | 0.001043s | 0.001030s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001071s | 0.001033s | 0.001051s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001047s | 0.001025s | 0.001022s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001083s | 0.001048s | 0.001041s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001038s | 0.001050s | 0.001062s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001052s | 0.001033s | 0.001049s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001062s | 0.001049s | 0.001013s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001038s | 0.001047s | 0.001033s | byte equality observed |
| all.test | 10 | 0.001049s | 0.001017s | 0.001083s | byte equality observed |
| any.test | 10 | 0.001039s | 0.001069s | 0.001026s | byte equality observed |
| array.test | 10 | 0.001034s | 0.001049s | 0.001077s | byte equality observed |
| as_deque.test | 10 | 0.001025s | 0.001045s | 0.001024s | byte equality observed |
| as_list.test | 10 | 0.001071s | 0.001052s | 0.001082s | byte equality observed |
| as_map.test | 10 | 0.001061s | 0.001057s | 0.001065s | byte equality observed |
| as_map_assoc.test | 10 | 0.001029s | 0.001035s | 0.001065s | byte equality observed |
| as_set.test | 10 | 0.001064s | 0.001052s | 0.001070s | byte equality observed |
| as_vector.test | 10 | 0.001059s | 0.001065s | 0.001072s | byte equality observed |
| back_extended_deque.test | 10 | 0.001024s | 0.001007s | 0.001017s | byte equality observed |
| boost_array.test | 10 | 0.001042s | 0.001011s | 0.001043s | byte equality observed |
| boost_tuple.test | 10 | 0.001055s | 0.001056s | 0.001058s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001030s | 0.001013s | 0.001033s | byte equality observed |
| clear.test | 10 | 0.001042s | 0.001074s | 0.001046s | byte equality observed |
| cons.test | 10 | 0.001070s | 0.001061s | 0.001052s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001029s | 0.001043s | 0.001018s | byte equality observed |
| convert_deque.test | 10 | 0.001034s | 0.001047s | 0.001045s | byte equality observed |
| convert_list.test | 10 | 0.001017s | 0.001030s | 0.001005s | byte equality observed |
| convert_std_pair.test | 10 | 0.001073s | 0.001045s | 0.001062s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001027s | 0.001030s | 0.001039s | byte equality observed |
| convert_vector.test | 10 | 0.001025s | 0.001053s | 0.001003s | byte equality observed |
| copy.test | 10 | 0.001034s | 0.001011s | 0.001031s | byte equality observed |
| count.test | 10 | 0.001026s | 0.001017s | 0.001051s | byte equality observed |
| count_if.test | 10 | 0.001068s | 0.001045s | 0.001028s | byte equality observed |
| deduce_sequence.test | 10 | 0.001030s | 0.001038s | 0.001073s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001072s | 0.001062s | 0.001034s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001058s | 0.001066s | 0.001041s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001043s | 0.001020s | 0.001014s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001050s | 0.001065s | 0.001064s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001065s | 0.001050s | 0.001056s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001040s | 0.001002s | 0.001005s | byte equality observed |
| define_struct.test | 10 | 0.001072s | 0.001060s | 0.001056s | byte equality observed |
| define_struct_empty.test | 10 | 0.001056s | 0.001047s | 0.001054s | byte equality observed |
| define_struct_inline.test | 10 | 0.001067s | 0.001058s | 0.001038s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001054s | 0.001033s | 0.001033s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001024s | 0.001000s | 0.001018s | byte equality observed |
| define_struct_move.test | 10 | 0.001035s | 0.001017s | 0.001087s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001044s | 0.001035s | 0.001042s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001061s | 0.001087s | 0.001033s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001054s | 0.001045s | 0.001047s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001058s | 0.001068s | 0.001061s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001029s | 0.001033s | 0.001030s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001039s | 0.001041s | 0.001063s | byte equality observed |
| deque_comparison.test | 10 | 0.001030s | 0.001031s | 0.001041s | byte equality observed |
| deque_construction.test | 10 | 0.001051s | 0.001043s | 0.001015s | byte equality observed |
| deque_copy.test | 10 | 0.001062s | 0.001046s | 0.001043s | byte equality observed |
| deque_hash.test | 10 | 0.001046s | 0.001037s | 0.001028s | byte equality observed |
| deque_iterator.test | 10 | 0.001001s | 0.001020s | 0.001003s | byte equality observed |
| deque_make.test | 10 | 0.001046s | 0.001051s | 0.001057s | byte equality observed |
| deque_misc.test | 10 | 0.001021s | 0.001037s | 0.001031s | byte equality observed |
| deque_move.test | 10 | 0.001056s | 0.001068s | 0.001050s | byte equality observed |
| deque_mutate.test | 10 | 0.001040s | 0.001027s | 0.001023s | byte equality observed |
| deque_nest.test | 10 | 0.001030s | 0.001049s | 0.001056s | byte equality observed |
| deque_tie.test | 10 | 0.001022s | 0.001054s | 0.001012s | byte equality observed |
| deque_value_at.test | 10 | 0.001063s | 0.001056s | 0.001054s | byte equality observed |
| erase.test | 10 | 0.001047s | 0.001063s | 0.001064s | byte equality observed |
| erase_key.test | 10 | 0.001061s | 0.001087s | 0.001069s | byte equality observed |
| filter.test | 10 | 0.001058s | 0.001061s | 0.001071s | byte equality observed |
| filter_if.test | 10 | 0.001047s | 0.001071s | 0.001050s | byte equality observed |
| filter_view.test | 10 | 0.001061s | 0.001080s | 0.001091s | byte equality observed |
| find.test | 10 | 0.001060s | 0.001061s | 0.001084s | byte equality observed |
| find_if.test | 10 | 0.001050s | 0.001052s | 0.001064s | byte equality observed |
| flatten.test | 10 | 0.001019s | 0.001027s | 0.001042s | byte equality observed |
| flatten_view.test | 10 | 0.001048s | 0.001080s | 0.001024s | byte equality observed |
| fold.test | 10 | 0.001042s | 0.001050s | 0.001027s | byte equality observed |
| for_each.test | 10 | 0.001041s | 0.001048s | 0.001068s | byte equality observed |
| front_extended_deque.test | 10 | 0.001025s | 0.001030s | 0.001035s | byte equality observed |
| fused.test | 10 | 0.001018s | 0.001017s | 0.001020s | byte equality observed |
| fused_function_object.test | 10 | 0.001057s | 0.001020s | 0.001005s | byte equality observed |
| fused_procedure.test | 8 | 0.001029s | 0.001002s | 0.001029s | byte equality observed |
| github-176.test | 10 | 0.001034s | 0.001075s | 0.001041s | byte equality observed |
| hash.test | 10 | 0.001033s | 0.001051s | 0.001024s | byte equality observed |
| identity_view.test | 10 | 0.001040s | 0.001047s | 0.001085s | byte equality observed |
| insert.test | 10 | 0.001046s | 0.001084s | 0.001081s | byte equality observed |
| insert_range.test | 10 | 0.001074s | 0.001084s | 0.001081s | byte equality observed |
| invoke.test | 9 | 0.001034s | 0.001052s | 0.001021s | byte equality observed |
| invoke_function_object.test | 10 | 0.001028s | 0.001024s | 0.001090s | byte equality observed |
| invoke_procedure.test | 10 | 0.001032s | 0.001048s | 0.001057s | byte equality observed |
| io.test | 9 | 0.001197s | 0.001202s | 0.001234s | byte equality observed |
| iter_fold.test | 10 | 0.001029s | 0.001019s | 0.001055s | byte equality observed |
| iterator_range.test | 10 | 0.001083s | 0.001062s | 0.001078s | byte equality observed |
| join.test | 10 | 0.001024s | 0.001035s | 0.001002s | byte equality observed |
| joint_view.test | 10 | 0.001090s | 0.001079s | 0.001106s | byte equality observed |
| list_comparison.test | 10 | 0.001025s | 0.001021s | 0.001028s | byte equality observed |
| list_construction.test | 10 | 0.001023s | 0.001018s | 0.001017s | byte equality observed |
| list_copy.test | 10 | 0.001042s | 0.001023s | 0.001073s | byte equality observed |
| list_hash.test | 10 | 0.001038s | 0.001054s | 0.001050s | byte equality observed |
| list_iterator.test | 10 | 0.001046s | 0.000999s | 0.001031s | byte equality observed |
| list_make.test | 10 | 0.001027s | 0.001029s | 0.001069s | byte equality observed |
| list_misc.test | 10 | 0.001030s | 0.001046s | 0.001031s | byte equality observed |
| list_mutate.test | 10 | 0.001027s | 0.001041s | 0.001035s | byte equality observed |
| list_nest.test | 10 | 0.001064s | 0.001027s | 0.001070s | byte equality observed |
| list_tie.test | 10 | 0.001014s | 0.000992s | 0.001063s | byte equality observed |
| list_value_at.test | 10 | 0.001018s | 0.001060s | 0.001061s | byte equality observed |
| make_fused.test | 10 | 0.001009s | 0.001010s | 0.001073s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001073s | 0.001054s | 0.001056s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001018s | 0.001027s | 0.001032s | byte equality observed |
| make_list.test | 10 | 0.001055s | 0.001059s | 0.001010s | byte equality observed |
| make_unfused.test | 10 | 0.001045s | 0.001019s | 0.001004s | byte equality observed |
| make_vector.test | 10 | 0.001050s | 0.001062s | 0.001003s | byte equality observed |
| map.test | 10 | 0.001071s | 0.001073s | 0.001085s | byte equality observed |
| map_comparison.test | 10 | 0.001024s | 0.001021s | 0.001043s | byte equality observed |
| map_construction.test | 10 | 0.001022s | 0.001051s | 0.001046s | byte equality observed |
| map_copy.test | 10 | 0.001063s | 0.001035s | 0.001051s | byte equality observed |
| map_misc.test | 10 | 0.001022s | 0.001004s | 0.001029s | byte equality observed |
| map_move.test | 10 | 0.001053s | 0.001052s | 0.001039s | byte equality observed |
| map_mutate.test | 10 | 0.001029s | 0.001005s | 0.001028s | byte equality observed |
| map_tie.test | 10 | 0.001039s | 0.001034s | 0.001033s | byte equality observed |
| move.test | 10 | 0.001055s | 0.001035s | 0.001049s | byte equality observed |
| nil.test | 10 | 0.001039s | 0.001035s | 0.001034s | byte equality observed |
| none.test | 10 | 0.001024s | 0.001046s | 0.001000s | byte equality observed |
| nview.test | 10 | 0.001041s | 0.001046s | 0.001019s | byte equality observed |
| pop_back.test | 10 | 0.001050s | 0.001065s | 0.001091s | byte equality observed |
| pop_front.test | 10 | 0.001052s | 0.001075s | 0.001069s | byte equality observed |
| push_back.test | 10 | 0.001050s | 0.001057s | 0.001047s | byte equality observed |
| push_front.test | 10 | 0.001047s | 0.001074s | 0.001049s | byte equality observed |
| quick.test | 10 | 0.000477s | 0.000986s | 0.001015s | byte equality observed |
| ref_vector.test | 10 | 0.001047s | 0.001030s | 0.001039s | byte equality observed |
| remove.test | 10 | 0.001063s | 0.001063s | 0.001071s | byte equality observed |
| remove_if.test | 10 | 0.001075s | 0.001037s | 0.001052s | byte equality observed |
| repetitive_view.test | 10 | 0.001033s | 0.001044s | 0.001028s | byte equality observed |
| replace.test | 10 | 0.001045s | 0.001054s | 0.001062s | byte equality observed |
| replace_if.test | 10 | 0.001055s | 0.001047s | 0.001067s | byte equality observed |
| reverse.test | 10 | 0.001049s | 0.001052s | 0.001066s | byte equality observed |
| reverse_fold.test | 10 | 0.001026s | 0.001035s | 0.001055s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001042s | 0.001031s | 0.001065s | byte equality observed |
| reverse_view.test | 10 | 0.001066s | 0.001055s | 0.001043s | byte equality observed |
| segmented_find.test | 10 | 0.001037s | 0.001000s | 0.001054s | byte equality observed |
| segmented_find_if.test | 10 | 0.001023s | 0.001010s | 0.001030s | byte equality observed |
| segmented_fold.test | 10 | 0.001076s | 0.001049s | 0.001077s | byte equality observed |
| segmented_for_each.test | 10 | 0.001064s | 0.001053s | 0.001088s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001082s | 0.001045s | 0.001068s | byte equality observed |
| set.test | 10 | 0.001037s | 0.001019s | 0.001049s | byte equality observed |
| single_view.test | 10 | 0.001070s | 0.001057s | 0.001050s | byte equality observed |
| std_array.test | 10 | 0.001028s | 0.001016s | 0.001005s | byte equality observed |
| std_pair.test | 10 | 0.001059s | 0.001074s | 0.001046s | byte equality observed |
| std_tuple.test | 10 | 0.001041s | 0.001031s | 0.001042s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001032s | 0.001006s | 0.001038s | byte equality observed |
| swap.test | 10 | 0.001062s | 0.001035s | 0.001043s | byte equality observed |
| transform.test | 10 | 0.001055s | 0.001043s | 0.001044s | byte equality observed |
| transform_view.test | 10 | 0.001095s | 0.001069s | 0.001083s | byte equality observed |
| tuple_comparison.test | 10 | 0.001018s | 0.001026s | 0.001030s | byte equality observed |
| tuple_construction.test | 10 | 0.001017s | 0.001054s | 0.001037s | byte equality observed |
| tuple_conversion.test | 10 | 0.001055s | 0.001036s | 0.001028s | byte equality observed |
| tuple_copy.test | 10 | 0.001066s | 0.001038s | 0.001046s | byte equality observed |
| tuple_element.test | 10 | 0.001048s | 0.001007s | 0.001030s | byte equality observed |
| tuple_hash.test | 10 | 0.001052s | 0.001025s | 0.001041s | byte equality observed |
| tuple_make.test | 10 | 0.001053s | 0.001018s | 0.001033s | byte equality observed |
| tuple_misc.test | 10 | 0.001068s | 0.001068s | 0.001054s | byte equality observed |
| tuple_mutate.test | 10 | 0.001035s | 0.001046s | 0.001011s | byte equality observed |
| tuple_nest.test | 10 | 0.001038s | 0.001026s | 0.001047s | byte equality observed |
| tuple_tie.test | 10 | 0.001046s | 0.001077s | 0.001060s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001030s | 0.001025s | 0.001024s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001037s | 0.001069s | 0.001007s | byte equality observed |
| unfused.test | 10 | 0.001045s | 0.001035s | 0.001072s | byte equality observed |
| unfused_typed.test | 10 | 0.001038s | 0.001077s | 0.001047s | byte equality observed |
| vector_comparison.test | 10 | 0.001030s | 0.001019s | 0.001017s | byte equality observed |
| vector_construction.test | 10 | 0.001039s | 0.001036s | 0.001058s | byte equality observed |
| vector_conversion.test | 10 | 0.001053s | 0.001035s | 0.001066s | byte equality observed |
| vector_copy.test | 10 | 0.001039s | 0.001060s | 0.001032s | byte equality observed |
| vector_hash.test | 10 | 0.001045s | 0.001040s | 0.001028s | byte equality observed |
| vector_iterator.test | 10 | 0.001009s | 0.001023s | 0.001062s | byte equality observed |
| vector_make.test | 10 | 0.001048s | 0.001107s | 0.001048s | byte equality observed |
| vector_misc.test | 10 | 0.001046s | 0.001021s | 0.001055s | byte equality observed |
| vector_move.test | 10 | 0.001046s | 0.001045s | 0.001027s | byte equality observed |
| vector_mutate.test | 10 | 0.001013s | 0.001033s | 0.001023s | byte equality observed |
| vector_n.test | 9 | 0.001083s | 0.001050s | 0.001041s | byte equality observed |
| vector_nest.test | 10 | 0.001034s | 0.001033s | 0.001033s | byte equality observed |
| vector_tie.test | 10 | 0.001024s | 0.001020s | 0.001009s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001037s | 0.001030s | 0.001031s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001019s | 0.001024s | 0.001065s | byte equality observed |
| vector_value_at.test | 10 | 0.001028s | 0.001012s | 0.001008s | byte equality observed |
| zip.test | 10 | 0.001040s | 0.001054s | 0.001052s | byte equality observed |
| zip2.test | 10 | 0.001031s | 0.001036s | 0.001039s | byte equality observed |
| zip_ignore.test | 10 | 0.001044s | 0.001035s | 0.001045s | byte equality observed |
| zip_view.test | 10 | 0.001026s | 0.001057s | 0.001042s | byte equality observed |
| zip_view2.test | 10 | 0.001039s | 0.001052s | 0.001007s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001020s | 0.001038s | 0.001022s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
