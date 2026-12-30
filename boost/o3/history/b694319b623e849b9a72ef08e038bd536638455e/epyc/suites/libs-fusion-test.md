# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.346132 | 0.727570 | 1.048684 | 0.001372 | 0.001686 | 0.001393 |
| any.test | RUN | 0.333257 | 0.695866 | 1.000074 | 0.001605 | 0.001621 | 0.001578 |
| clear.test | RUN | 0.246395 | 0.626627 | 0.781589 | 0.001503 | 0.001739 | 0.001602 |
| copy.test | RUN | 0.209730 | 0.474217 | 0.653381 | 0.001470 | 0.001624 | 0.001328 |
| count.test | RUN | 0.236402 | 0.524040 | 0.729329 | 0.001704 | 0.001724 | 0.001764 |
| count_if.test | RUN | 0.218650 | 0.489528 | 0.675851 | 0.001458 | 0.001646 | 0.001515 |
| erase.test | RUN | 0.309047 | 0.865285 | 1.071757 | 0.001704 | 0.001664 | 0.001675 |
| erase_key.test | RUN | 0.306212 | 0.853805 | 1.016358 | 0.001555 | 0.001636 | 0.001651 |
| filter.test | RUN | 0.267524 | 0.716708 | 0.916564 | 0.001812 | 0.001801 | 0.001620 |
| filter_if.test | RUN | 0.301436 | 0.842976 | 1.062871 | 0.001574 | 0.001644 | 0.001738 |
| find.test | RUN | 0.261147 | 0.580293 | 0.835823 | 0.001320 | 0.001653 | 0.001588 |
| find_if.test | RUN | 0.255549 | 0.547016 | 0.752731 | 0.001682 | 0.001553 | 0.001603 |
| fold.test | RUN | 0.278605 | 0.671065 | 0.923044 | 0.001794 | 0.001762 | 0.001528 |
| for_each.test | RUN | 0.246083 | 0.603035 | 0.814273 | 0.001603 | 0.001724 | 0.001670 |
| insert.test | RUN | 0.359180 | 1.073298 | 1.292008 | 0.001438 | 0.001896 | 0.001505 |
| insert_range.test | RUN | 0.355936 | 1.085213 | 1.304603 | 0.001702 | 0.001644 | 0.001555 |
| iter_fold.test | RUN | 0.428848 | 1.023385 | 1.516750 | 0.001834 | 0.001865 | 0.001569 |
| move.test | RUN | 0.216084 | 0.493375 | 0.669446 | 0.001685 | 0.001478 | 0.001491 |
| none.test | RUN | 0.338073 | 0.705766 | 1.032073 | 0.001658 | 0.001658 | 0.001471 |
| pop_back.test | RUN | 0.340343 | 0.929205 | 1.174692 | 0.001440 | 0.001560 | 0.001604 |
| pop_front.test | RUN | 0.280971 | 0.715716 | 0.931697 | 0.001816 | 0.001367 | 0.001422 |
| push_back.test | RUN | 0.349814 | 1.106973 | 1.261504 | 0.001663 | 0.001844 | 0.001778 |
| push_front.test | RUN | 0.323741 | 0.905073 | 1.069987 | 0.001574 | 0.001771 | 0.001778 |
| remove.test | RUN | 0.343095 | 0.993951 | 1.263540 | 0.001596 | 0.001710 | 0.001407 |
| remove_if.test | RUN | 0.318322 | 0.846432 | 1.079157 | 0.001706 | 0.001749 | 0.001514 |
| replace.test | RUN | 0.297690 | 0.822425 | 0.994999 | 0.001703 | 0.001788 | 0.001643 |
| replace_if.test | RUN | 0.292541 | 0.803905 | 0.971445 | 0.001830 | 0.001886 | 0.001734 |
| reverse_fold.test | RUN | 0.459062 | 1.175585 | 1.695385 | 0.001590 | 0.001760 | 0.001579 |
| reverse_iter_fold.test | RUN | 0.469380 | 1.220383 | 1.792460 | 0.001869 | 0.001771 | 0.001562 |
| reverse.test | RUN | 0.294730 | 0.857140 | 1.019123 | 0.001800 | 0.001782 | 0.001499 |
| segmented_for_each.test | RUN | 0.492036 | 1.629065 | 2.052765 | 0.001747 | 0.001674 | 0.001774 |
| segmented_find.test | RUN | 0.307703 | 0.887299 | 1.149455 | 0.001390 | 0.001590 | 0.001466 |
| segmented_find_if.test | RUN | 0.324083 | 0.855137 | 1.155151 | 0.001689 | 0.001798 | 0.001579 |
| segmented_fold.test | RUN | 0.403987 | 1.121088 | 1.472636 | 0.001598 | 0.001827 | 0.001614 |
| transform.test | RUN | 0.313444 | 0.866197 | 1.056248 | 0.001822 | 0.001721 | 0.001698 |
| join.test | RUN | 0.236624 | 0.550660 | 0.744785 | 0.001772 | 0.001822 | 0.001768 |
| zip.test | RUN | 0.416423 | 1.060701 | 1.430660 | 0.001776 | 0.001848 | 0.001660 |
| zip2.test | RUN | 0.403757 | 1.023429 | 1.368758 | 0.001615 | 0.001713 | 0.001600 |
| zip_ignore.test | RUN | 0.292353 | 0.693763 | 0.914324 | 0.001491 | 0.001608 | 0.001439 |
| flatten.test | RUN | 0.284098 | 0.763230 | 0.944651 | 0.001504 | 0.001678 | 0.001708 |
| ticket-5490.test | COMPILE | 0.147623 | 0.323068 | 0.399863 | — | — | — |
| as_deque.test | RUN | 0.280846 | 0.724085 | 0.985032 | 0.001583 | 0.001720 | 0.001810 |
| as_list.test | RUN | 0.314085 | 0.878817 | 1.072322 | 0.001556 | 0.001438 | 0.001593 |
| as_map.test | RUN | 0.312578 | 0.867282 | 1.077987 | 0.001374 | 0.001709 | 0.001713 |
| as_map_assoc.test | RUN | 0.305299 | 0.813023 | 0.992726 | 0.001598 | 0.001672 | 0.001587 |
| as_set.test | RUN | 0.353523 | 1.040684 | 1.202880 | 0.001594 | 0.001636 | 0.001398 |
| as_vector.test | RUN | 0.320442 | 0.950764 | 1.103286 | 0.001584 | 0.001531 | 0.001475 |
| boost_tuple.test | RUN | 0.312246 | 0.892290 | 1.087422 | 0.001482 | 0.001724 | 0.001770 |
| boost_tuple_iterator.test | RUN | 0.216240 | 0.544567 | 0.682261 | 0.001737 | 0.001640 | 0.001375 |
| cons.test | RUN | 0.399043 | 0.997633 | 1.299261 | 0.001621 | 0.001552 | 0.001756 |
| convert_boost_tuple.test | RUN | 0.254081 | 0.774773 | 0.854920 | 0.001528 | 0.001625 | 0.001562 |
| convert_deque.test | RUN | 0.254677 | 0.749174 | 0.838761 | 0.001486 | 0.001635 | 0.001222 |
| convert_list.test | RUN | 0.254964 | 0.771305 | 0.850399 | 0.001483 | 0.001360 | 0.001718 |
| convert_std_pair.test | RUN | 0.264989 | 0.769635 | 0.839195 | 0.001606 | 0.001650 | 0.001511 |
| convert_std_tuple.test | RUN | 0.251068 | 0.745631 | 0.842477 | 0.001333 | 0.001582 | 0.001357 |
| convert_vector.test | RUN | 0.250559 | 0.750592 | 0.855635 | 0.001463 | 0.001492 | 0.001658 |
| filter_view.test | RUN | 0.305007 | 0.797319 | 0.978629 | 0.001759 | 0.001589 | 0.001734 |
| hash.test | RUN | 0.301560 | 0.723535 | 0.981440 | 0.001353 | 0.001700 | 0.001622 |
| io.test | RUN | 0.327836 | 1.006038 | 1.139693 | 0.001748 | 0.001895 | 0.001794 |
| iterator_range.test | RUN | 0.287238 | 0.765105 | 0.928602 | 0.001682 | 0.001760 | 0.001462 |
| joint_view.test | RUN | 0.382495 | 1.270096 | 1.424501 | 0.001779 | 0.001734 | 0.001333 |
| list_comparison.test | RUN | 0.222842 | 0.541379 | 0.677129 | 0.001220 | 0.001646 | 0.001491 |
| list_construction.test | RUN | 0.220406 | 0.501886 | 0.692121 | 0.001506 | 0.001626 | 0.001332 |
| list_copy.test | RUN | 0.325388 | 0.942627 | 1.159650 | 0.001610 | 0.001607 | 0.001694 |
| list_iterator.test | RUN | 0.220479 | 0.512063 | 0.660718 | 0.001681 | 0.001786 | 0.001748 |
| list_hash.test | RUN | 0.299567 | 1.025270 | 0.970686 | 0.001584 | 0.001676 | 0.001641 |
| list_make.test | RUN | 0.236510 | 0.572823 | 0.733308 | 0.001802 | 0.001644 | 0.001587 |
| list_misc.test | RUN | 0.295197 | 0.676709 | 0.949645 | 0.001625 | 0.001788 | 0.001509 |
| list_mutate.test | RUN | 0.208087 | 0.438026 | 0.625508 | 0.001556 | 0.001808 | 0.001768 |
| list_nest.test | RUN | 0.402400 | 1.269721 | 1.595615 | 0.001207 | 0.001448 | 0.001490 |
| list_tie.test | RUN | 0.228859 | 0.507765 | 0.666230 | 0.001596 | 0.001652 | 0.001752 |
| list_value_at.test | RUN | 0.212279 | 0.511116 | 0.663198 | 0.001528 | 0.001776 | 0.003249 |
| deque_comparison.test | RUN | 0.221162 | 0.532668 | 0.710297 | 0.001358 | 0.001662 | 0.001750 |
| deque_construction.test | RUN | 0.222781 | 0.506728 | 0.711224 | 0.001763 | 0.001816 | 0.001648 |
| deque_copy.test | RUN | 0.321972 | 0.884709 | 1.035434 | 0.001315 | 0.001592 | 0.001667 |
| deque_iterator.test | RUN | 0.226553 | 0.547572 | 0.682410 | 0.001591 | 0.001486 | 0.001648 |
| deque_hash.test | RUN | 0.309931 | 0.986968 | 0.986184 | 0.001648 | 0.001788 | 0.001717 |
| deque_is_constructible.test | COMPILE | 0.118593 | 0.240486 | 0.311484 | — | — | — |
| deque_make.test | RUN | 0.224904 | 0.544198 | 0.708118 | 0.001716 | 0.001708 | 0.001594 |
| deque_misc.test | RUN | 0.286912 | 0.682064 | 0.844654 | 0.001614 | 0.001649 | 0.001326 |
| deque_move.test | RUN | 0.225043 | 0.555377 | 0.712781 | 0.001572 | 0.001398 | 0.001305 |
| deque_mutate.test | RUN | 0.203366 | 0.457018 | 0.595921 | 0.001799 | 0.001655 | 0.001530 |
| deque_nest.test | RUN | 0.594360 | 2.020164 | 2.591843 | 0.001726 | 0.001760 | 0.002576 |
| deque_tie.test | RUN | 0.210309 | 0.468579 | 0.637961 | 0.001481 | 0.001654 | 0.001584 |
| deque_value_at.test | RUN | 0.208557 | 0.484807 | 0.626583 | 0.001490 | 0.001586 | 0.001517 |
| front_extended_deque.test | RUN | 0.306910 | 0.692394 | 0.974157 | 0.001617 | 0.001756 | 0.001478 |
| back_extended_deque.test | RUN | 0.301971 | 0.730030 | 0.914265 | 0.001452 | 0.001786 | 0.001604 |
| make_list.test | RUN | 0.233489 | 0.564933 | 0.734817 | 0.001682 | 0.001800 | 0.001543 |
| make_vector.test | RUN | 0.234935 | 0.551646 | 0.764034 | 0.001669 | 0.001708 | 0.001448 |
| map.test | RUN | 0.317272 | 0.846107 | 1.018517 | 0.001704 | 0.001804 | 0.001633 |
| map_comparison.test | RUN | 0.233967 | 0.537331 | 0.723397 | 0.001695 | 0.001858 | 0.001467 |
| map_construction.test | RUN | 0.223439 | 0.534871 | 0.700304 | 0.001558 | 0.001704 | 0.001604 |
| map_copy.test | RUN | 0.268632 | 0.672331 | 0.847589 | 0.001660 | 0.001809 | 0.001649 |
| map_misc.test | RUN | 0.292046 | 0.676276 | 0.868407 | 0.001383 | 0.001743 | 0.001488 |
| map_move.test | RUN | 0.228611 | 0.570016 | 0.702854 | 0.001714 | 0.001494 | 0.001284 |
| map_mutate.test | RUN | 0.213851 | 0.477019 | 0.591148 | 0.001484 | 0.001623 | 0.001630 |
| map_tie.test | RUN | 0.213614 | 0.462691 | 0.621980 | 0.001645 | 0.001692 | 0.001672 |
| nil.test | RUN | 0.144886 | 0.320590 | 0.438350 | 0.001683 | 0.001786 | 0.001712 |
| nview.test | RUN | 0.283803 | 0.672620 | 0.900389 | 0.001623 | 0.001860 | 0.001678 |
| reverse_view.test | RUN | 0.374056 | 1.103484 | 1.274500 | 0.001866 | 0.001751 | 0.001772 |
| segmented_iterator_range.test | RUN | 0.436607 | 1.325646 | 1.656673 | 0.001613 | 0.001526 | 0.001712 |
| set.test | RUN | 0.277754 | 0.764974 | 0.902463 | 0.001543 | 0.001724 | 0.001770 |
| single_view.test | RUN | 0.262938 | 0.699959 | 0.838131 | 0.001771 | 0.001476 | 0.001328 |
| std_pair.test | RUN | 0.318250 | 0.862883 | 1.048819 | 0.001798 | 0.001754 | 0.001406 |
| boost_array.test | RUN | 0.270212 | 0.629743 | 0.819334 | 0.001588 | 0.001610 | 0.001496 |
| array.test | RUN | 0.263585 | 0.602443 | 0.803997 | 0.001538 | 0.001492 | 0.001481 |
| std_array.test | RUN | 0.265728 | 0.606738 | 0.801807 | 0.001794 | 0.001502 | 0.001527 |
| tuple_comparison.test | RUN | 0.242243 | 0.581498 | 0.751463 | 0.001787 | 0.001490 | 0.001524 |
| tuple_construction.test | RUN | 0.243773 | 0.583213 | 0.754194 | 0.001797 | 0.001651 | 0.001210 |
| tuple_conversion.test | RUN | 0.502978 | 1.734858 | 2.404333 | 0.001550 | 0.001653 | 0.001683 |
| tuple_copy.test | RUN | 0.346084 | 1.022777 | 1.296105 | 0.001755 | 0.001537 | 0.001373 |
| tuple_element.test | RUN | 0.236006 | 0.503204 | 0.676541 | 0.001438 | 0.001803 | 0.001612 |
| tuple_make.test | RUN | 0.242761 | 0.596827 | 0.735378 | 0.001771 | 0.001812 | 0.001489 |
| tuple_misc.test | RUN | 0.311324 | 0.728605 | 0.917056 | 0.001650 | 0.001669 | 0.001468 |
| tuple_mutate.test | RUN | 0.220093 | 0.479045 | 0.654106 | 0.001820 | 0.001489 | 0.001679 |
| tuple_nest.test | RUN | 0.821241 | 3.499992 | 4.536836 | 0.001726 | 0.001546 | 0.001590 |
| tuple_hash.test | RUN | 0.313519 | 1.026659 | 0.967214 | 0.001720 | 0.001760 | 0.001562 |
| tuple_tie.test | RUN | 0.238458 | 0.519922 | 0.727274 | 0.001746 | 0.001877 | 0.001426 |
| tuple_traits__maybe_variadic.test | RUN | 0.245693 | 0.650348 | 0.799434 | 0.001534 | 0.001811 | 0.001622 |
| tuple_traits__no_variadic.test | RUN | 0.280392 | 0.661253 | 0.831632 | 0.001766 | 0.001765 | 0.001788 |
| transform_view.test | RUN | 0.369028 | 1.090674 | 1.290952 | 0.001740 | 0.001767 | 0.001686 |
| identity_view.test | RUN | 0.350341 | 1.024522 | 1.240858 | 0.001513 | 0.001598 | 0.001588 |
| vector_comparison.test | RUN | 0.223313 | 0.577179 | 0.683596 | 0.001306 | 0.001612 | 0.001297 |
| vector_construction.test | RUN | 0.226461 | 0.513920 | 0.746322 | 0.001683 | 0.001695 | 0.001469 |
| vector_conversion.test | RUN | 0.589693 | 2.326748 | 3.057097 | 0.001759 | 0.001665 | 0.001632 |
| vector_copy.test | RUN | 0.337645 | 1.028758 | 1.292508 | 0.001504 | 0.002481 | 0.001605 |
| vector_iterator.test | RUN | 0.216850 | 0.546763 | 0.651743 | 0.001782 | 0.001560 | 0.001650 |
| vector_make.test | RUN | 0.230473 | 0.585033 | 0.701442 | 0.001579 | 0.001521 | 0.001682 |
| vector_misc.test | RUN | 0.300821 | 0.727818 | 0.870246 | 0.001594 | 0.001256 | 0.001518 |
| vector_move.test | RUN | 0.225815 | 0.561040 | 0.721660 | 0.001673 | 0.001510 | 0.001328 |
| vector_mutate.test | RUN | 0.209181 | 0.464219 | 0.613852 | 0.001730 | 0.001461 | 0.001584 |
| vector_n.test | RUN | 0.257049 | 0.592609 | 0.814740 | 0.001804 | 0.001846 | 0.001723 |
| vector_nest.test | RUN | 0.848253 | 3.705304 | 4.595424 | 0.001568 | 0.001632 | 0.001659 |
| vector_hash.test | RUN | 0.302296 | 0.956384 | 0.956563 | 0.001527 | 0.001632 | 0.001756 |
| vector_tie.test | RUN | 0.222798 | 0.502566 | 0.661006 | 0.001636 | 0.001681 | 0.001532 |
| vector_traits__maybe_variadic.test | RUN | 0.229614 | 0.628542 | 0.680501 | 0.001668 | 0.001762 | 0.001754 |
| vector_traits__no_variadic.test | RUN | 0.262035 | 0.627546 | 0.715627 | 0.001636 | 0.001644 | 0.001408 |
| vector_value_at.test | RUN | 0.206256 | 0.486339 | 0.663782 | 0.001560 | 0.001460 | 0.001123 |
| zip_view.test | RUN | 0.430867 | 1.150666 | 1.653321 | 0.001493 | 0.001490 | 0.001720 |
| zip_view2.test | RUN | 0.344055 | 0.873994 | 1.198452 | 0.001633 | 0.001469 | 0.001617 |
| zip_view_ignore.test | RUN | 0.321869 | 0.790975 | 1.085796 | 0.001538 | 0.001275 | 0.001211 |
| repetitive_view.test | RUN | 0.559469 | 1.524868 | 2.064232 | 0.001804 | 0.001634 | 0.001441 |
| deduce_sequence.test | RUN | 0.262841 | 0.629528 | 0.831681 | 0.001571 | 0.001706 | 0.001651 |
| adapt_adt_named.test | RUN | 0.314707 | 0.887268 | 1.085517 | 0.001360 | 0.001896 | 0.001690 |
| adapt_adt_named_empty.test | RUN | 0.279320 | 0.712902 | 0.861014 | 0.001719 | 0.001670 | 0.001499 |
| adapt_adt.test | RUN | 0.354135 | 1.172179 | 1.259739 | 0.001540 | 0.001735 | 0.001561 |
| adapt_adt_empty.test | RUN | 0.271269 | 0.709897 | 0.891087 | 0.001634 | 0.001792 | 0.001536 |
| adapt_assoc_adt_named.test | RUN | 0.359356 | 0.913815 | 1.117941 | 0.001724 | 0.001491 | 0.001509 |
| adapt_assoc_adt_named_empty.test | RUN | 0.279432 | 0.724672 | 0.872350 | 0.001665 | 0.001550 | 0.001677 |
| adapt_assoc_adt.test | RUN | 0.361835 | 0.939641 | 1.185765 | 0.001577 | 0.001609 | 0.001587 |
| adapt_assoc_adt_empty.test | RUN | 0.272641 | 0.725225 | 0.865306 | 0.001755 | 0.001492 | 0.001694 |
| adapt_assoc_struct_named.test | RUN | 0.354950 | 0.896146 | 1.095187 | 0.001371 | 0.001708 | 0.001579 |
| adapt_assoc_struct_named_empty.test | RUN | 0.273929 | 0.710888 | 0.854240 | 0.001732 | 0.001583 | 0.001574 |
| adapt_assoc_struct.test | RUN | 0.310434 | 0.850331 | 1.036269 | 0.001644 | 0.001704 | 0.001628 |
| adapt_assoc_struct_empty.test | RUN | 0.271798 | 0.702938 | 0.869089 | 0.001945 | 0.001543 | 0.001663 |
| adapt_assoc_tpl_adt.test | RUN | 0.377283 | 0.973642 | 1.212347 | 0.001743 | 0.001675 | 0.001776 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.277888 | 0.720810 | 0.877558 | 0.001655 | 0.001700 | 0.001735 |
| adapt_assoc_tpl_struct.test | RUN | 0.304599 | 0.848299 | 1.012104 | 0.001725 | 0.001664 | 0.001538 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.271978 | 0.745517 | 0.864906 | 0.001340 | 0.001631 | 0.001782 |
| adapt_struct_named.test | RUN | 0.321095 | 0.856743 | 1.010722 | 0.001788 | 0.001501 | 0.001546 |
| adapt_struct_named_empty.test | RUN | 0.286883 | 0.709539 | 0.859324 | 0.001736 | 0.001497 | 0.001535 |
| adapt_struct.test | RUN | 0.346642 | 0.995116 | 1.162892 | 0.001542 | 0.001885 | 0.001704 |
| adapt_struct_empty.test | RUN | 0.267823 | 0.735181 | 0.845928 | 0.001654 | 0.001778 | 0.001699 |
| adapt_tpl_adt.test | RUN | 0.363120 | 1.100541 | 1.240374 | 0.001452 | 0.001601 | 0.001691 |
| adapt_tpl_adt_empty.test | RUN | 0.283412 | 0.699746 | 0.834011 | 0.001787 | 0.001808 | 0.001676 |
| adapt_tpl_struct.test | RUN | 0.317195 | 0.774635 | 0.963792 | 0.001664 | 0.001584 | 0.001724 |
| adapt_tpl_struct_empty.test | RUN | 0.297145 | 0.712857 | 0.866603 | 0.001833 | 0.001710 | 0.001639 |
| adt_attribute_proxy.test | RUN | 0.301790 | 0.696937 | 0.915699 | 0.001666 | 0.001779 | 0.001696 |
| define_struct.test | RUN | 0.375682 | 0.961157 | 1.182999 | 0.001690 | 0.001707 | 0.001602 |
| define_struct_empty.test | RUN | 0.333468 | 0.791470 | 1.012597 | 0.001568 | 0.001547 | 0.001444 |
| define_struct_move.test | RUN | 0.210327 | 0.460586 | 0.607017 | 0.001572 | 0.001756 | 0.001678 |
| define_struct_inline.test | RUN | 0.395473 | 1.158835 | 1.319387 | 0.001581 | 0.001615 | 0.001813 |
| define_struct_inline_empty.test | RUN | 0.321725 | 0.782488 | 0.985268 | 0.001466 | 0.001640 | 0.001642 |
| define_struct_inline_move.test | RUN | 0.222455 | 0.477122 | 0.631071 | 0.001668 | 0.001668 | 0.001358 |
| define_assoc_struct.test | RUN | 0.359803 | 0.934383 | 1.141477 | 0.001722 | 0.001696 | 0.001715 |
| define_assoc_struct_empty.test | RUN | 0.324948 | 0.801680 | 0.979474 | 0.001635 | 0.001784 | 0.001666 |
| define_assoc_struct_move.test | RUN | 0.209897 | 0.455654 | 0.608330 | 0.001788 | 0.001853 | 0.001675 |
| define_tpl_struct.test | RUN | 0.355314 | 0.917099 | 1.142238 | 0.001574 | 0.001783 | 0.001725 |
| define_tpl_struct_empty.test | RUN | 0.327289 | 0.808308 | 0.990756 | 0.001684 | 0.001832 | 0.001572 |
| define_tpl_struct_move.test | RUN | 0.217200 | 0.454608 | 0.598712 | 0.001674 | 0.001827 | 0.001416 |
| define_tpl_struct_inline.test | RUN | 0.367835 | 1.084881 | 1.252115 | 0.001722 | 0.001554 | 0.001660 |
| define_tpl_struct_inline_empty.test | RUN | 0.329526 | 0.784532 | 0.972907 | 0.001344 | 0.001854 | 0.001687 |
| define_tpl_struct_inline_move.test | RUN | 0.215073 | 0.464317 | 0.612840 | 0.001756 | 0.001547 | 0.001579 |
| define_assoc_tpl_struct.test | RUN | 0.373403 | 0.954996 | 1.187728 | 0.001842 | 0.001854 | 0.001636 |
| define_assoc_tpl_struct_empty.test | RUN | 0.335891 | 0.802062 | 1.004738 | 0.001481 | 0.001735 | 0.001725 |
| define_assoc_tpl_struct_move.test | RUN | 0.210627 | 0.469593 | 0.613258 | 0.001666 | 0.001698 | 0.001480 |
| std_tuple.test | RUN | 0.216796 | 0.502929 | 0.663744 | 0.001474 | 0.001788 | 0.001727 |
| std_tuple_iterator.test | RUN | 0.223520 | 0.533039 | 0.673260 | 0.001569 | 0.001602 | 0.001575 |
| ref_vector.test | RUN | 0.247075 | 0.542532 | 0.725311 | 0.001600 | 0.001732 | 0.001686 |
| flatten_view.test | RUN | 0.265859 | 0.683853 | 0.816074 | 0.001574 | 0.001806 | 0.001579 |
| github-159.test | COMPILE | 0.119442 | 0.256206 | 0.322859 | — | — | — |
| github-176.test | RUN | 0.245494 | 0.594413 | 0.744997 | 0.001697 | 0.001766 | 0.001580 |
| size.test | COMPILE | 0.208248 | 0.427766 | 0.598294 | — | — | — |
| fused.test | RUN | 0.286491 | 0.645640 | 0.848247 | 0.001817 | 0.001798 | 0.001592 |
| fused_function_object.test | RUN | 0.215966 | 0.485364 | 0.662911 | 0.001578 | 0.001578 | 0.001373 |
| fused_procedure.test | RUN | 0.276639 | 0.638388 | 0.822399 | 0.001680 | 0.001736 | 0.001416 |
| unfused.test | RUN | 0.228649 | 0.502870 | 0.673068 | 0.001689 | 0.001646 | 0.001276 |
| unfused_typed.test | RUN | 0.227847 | 0.549234 | 0.682547 | 0.001597 | 0.001864 | 0.001692 |
| make_fused.test | RUN | 0.289689 | 0.671202 | 0.867103 | 0.001574 | 0.001804 | 0.001706 |
| make_fused_function_object.test | RUN | 0.221291 | 0.480335 | 0.676343 | 0.001496 | 0.001486 | 0.001586 |
| make_fused_procedure.test | RUN | 0.278860 | 0.626982 | 0.804188 | 0.001746 | 0.001713 | 0.001682 |
| make_unfused.test | RUN | 0.222708 | 0.502566 | 0.622191 | 0.001906 | 0.001779 | 0.001607 |
| invoke.test | RUN | 0.560646 | 1.775052 | 2.154017 | 0.001712 | 0.001556 | 0.001516 |
| invoke_function_object.test | RUN | 0.270254 | 0.638342 | 0.873300 | 0.001810 | 0.001819 | 0.001454 |
| invoke_procedure.test | RUN | 0.448084 | 1.317063 | 1.705164 | 0.001492 | 0.001660 | 0.001607 |
| swap.test | RUN | 0.351241 | 0.825320 | 1.110917 | 0.001576 | 0.001694 | 0.001741 |
| is_sequence.test | COMPILE | 0.060045 | 0.120884 | 0.137751 | — | — | — |
| is_view.test | COMPILE | 0.058105 | 0.118176 | 0.134691 | — | — | — |
| pair_deque.test | COMPILE | 0.122409 | 0.271276 | 0.338172 | — | — | — |
| pair_list.test | COMPILE | 0.121614 | 0.257234 | 0.322328 | — | — | — |
| pair_map.test | COMPILE | 0.125563 | 0.263221 | 0.331635 | — | — | — |
| pair_set.test | COMPILE | 0.130219 | 0.263381 | 0.332096 | — | — | — |
| pair_vector.test | COMPILE | 0.125234 | 0.261080 | 0.321940 | — | — | — |
| pair_nest.test | COMPILE | 0.054351 | 0.110019 | 0.130060 | — | — | — |
| index_sequence.test | COMPILE | 0.044850 | 0.073918 | 0.091738 | — | — | — |
| and.test | COMPILE | 0.034278 | 0.059167 | 0.067788 | — | — | — |
| tag_of.test | COMPILE | 0.055606 | 0.113064 | 0.128101 | — | — | — |
| unused.test | COMPILE | 0.026148 | 0.075342 | 0.078790 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.051195 | 0.094730 | 0.131875 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.036146 | 0.099688 | 0.124355 | — | — | — |
| quick.test | RUN | 0.155000 | 0.348699 | 0.398055 | 0.000510 | 0.001237 | 0.001164 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 0.998×, 1.013× | 1.004× |
| clang | 1.004× | 1.006×, 1.001× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001008s | 0.000999s | 0.001015s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000987s | 0.001004s | 0.000985s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000987s | 0.000987s | 0.000996s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000996s | 0.001013s | 0.000995s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000990s | 0.000983s | 0.001002s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000987s | 0.000973s | 0.000998s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000971s | 0.000985s | 0.000983s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000972s | 0.000973s | 0.000991s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000982s | 0.001000s | 0.000984s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000969s | 0.000985s | 0.000963s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000981s | 0.000995s | 0.000997s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000966s | 0.000990s | 0.000986s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000971s | 0.000996s | 0.000987s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000996s | 0.000996s | 0.000984s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001008s | 0.001000s | 0.000985s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000987s | 0.001000s | 0.001025s | byte equality observed |
| adapt_struct.test | 10 | 0.001015s | 0.001014s | 0.000990s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000996s | 0.001008s | 0.000982s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000979s | 0.000987s | 0.000986s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001001s | 0.001017s | 0.000979s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001001s | 0.001023s | 0.000999s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000978s | 0.001017s | 0.000963s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000994s | 0.001000s | 0.000984s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000989s | 0.000998s | 0.001006s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000984s | 0.000991s | 0.000961s | byte equality observed |
| all.test | 10 | 0.000981s | 0.000978s | 0.000973s | byte equality observed |
| any.test | 10 | 0.000973s | 0.000994s | 0.000970s | byte equality observed |
| array.test | 10 | 0.000965s | 0.000978s | 0.000974s | byte equality observed |
| as_deque.test | 10 | 0.000973s | 0.000981s | 0.000977s | byte equality observed |
| as_list.test | 10 | 0.001014s | 0.001026s | 0.000996s | byte equality observed |
| as_map.test | 10 | 0.001007s | 0.001020s | 0.001022s | byte equality observed |
| as_map_assoc.test | 10 | 0.001001s | 0.000976s | 0.001009s | byte equality observed |
| as_set.test | 10 | 0.000988s | 0.001001s | 0.001010s | byte equality observed |
| as_vector.test | 10 | 0.000998s | 0.001016s | 0.001012s | byte equality observed |
| back_extended_deque.test | 10 | 0.000966s | 0.000970s | 0.000979s | byte equality observed |
| boost_array.test | 10 | 0.000960s | 0.000955s | 0.000950s | byte equality observed |
| boost_tuple.test | 10 | 0.000983s | 0.001017s | 0.000984s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000971s | 0.000992s | 0.000998s | byte equality observed |
| clear.test | 10 | 0.000991s | 0.001003s | 0.000991s | byte equality observed |
| cons.test | 10 | 0.001017s | 0.001048s | 0.000987s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000963s | 0.000986s | 0.000976s | byte equality observed |
| convert_deque.test | 10 | 0.000972s | 0.000989s | 0.000981s | byte equality observed |
| convert_list.test | 10 | 0.000984s | 0.000985s | 0.000995s | byte equality observed |
| convert_std_pair.test | 10 | 0.000981s | 0.001002s | 0.000973s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000981s | 0.000992s | 0.000982s | byte equality observed |
| convert_vector.test | 10 | 0.000962s | 0.000966s | 0.001008s | byte equality observed |
| copy.test | 10 | 0.000979s | 0.000953s | 0.000963s | byte equality observed |
| count.test | 10 | 0.000969s | 0.000969s | 0.000965s | byte equality observed |
| count_if.test | 10 | 0.000947s | 0.000982s | 0.000980s | byte equality observed |
| deduce_sequence.test | 10 | 0.000964s | 0.000966s | 0.000983s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000986s | 0.001025s | 0.000988s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000993s | 0.000993s | 0.000976s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000964s | 0.000961s | 0.000964s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000992s | 0.000998s | 0.000987s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000989s | 0.000998s | 0.000980s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000958s | 0.000974s | 0.000966s | byte equality observed |
| define_struct.test | 10 | 0.001000s | 0.001010s | 0.000986s | byte equality observed |
| define_struct_empty.test | 10 | 0.000981s | 0.000979s | 0.000991s | byte equality observed |
| define_struct_inline.test | 10 | 0.001002s | 0.001018s | 0.000986s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000983s | 0.000985s | 0.000994s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000961s | 0.000948s | 0.000955s | byte equality observed |
| define_struct_move.test | 10 | 0.000964s | 0.000950s | 0.000979s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000998s | 0.000998s | 0.001007s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000995s | 0.000998s | 0.000989s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001025s | 0.000996s | 0.001029s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000991s | 0.000978s | 0.000998s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000959s | 0.000968s | 0.000980s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000959s | 0.000972s | 0.000986s | byte equality observed |
| deque_comparison.test | 10 | 0.000961s | 0.000959s | 0.001002s | byte equality observed |
| deque_construction.test | 10 | 0.000971s | 0.000980s | 0.000994s | byte equality observed |
| deque_copy.test | 10 | 0.000979s | 0.000973s | 0.000970s | byte equality observed |
| deque_hash.test | 10 | 0.000996s | 0.000968s | 0.000964s | byte equality observed |
| deque_iterator.test | 10 | 0.000966s | 0.000991s | 0.000988s | byte equality observed |
| deque_make.test | 10 | 0.000964s | 0.000991s | 0.000983s | byte equality observed |
| deque_misc.test | 10 | 0.000959s | 0.000989s | 0.000977s | byte equality observed |
| deque_move.test | 10 | 0.000984s | 0.000995s | 0.000990s | byte equality observed |
| deque_mutate.test | 10 | 0.000964s | 0.000962s | 0.000990s | byte equality observed |
| deque_nest.test | 10 | 0.000989s | 0.000954s | 0.000981s | byte equality observed |
| deque_tie.test | 10 | 0.000985s | 0.000962s | 0.000976s | byte equality observed |
| deque_value_at.test | 10 | 0.000982s | 0.000967s | 0.000970s | byte equality observed |
| erase.test | 10 | 0.000992s | 0.001005s | 0.000983s | byte equality observed |
| erase_key.test | 10 | 0.000998s | 0.001005s | 0.001021s | byte equality observed |
| filter.test | 10 | 0.001008s | 0.000998s | 0.000971s | byte equality observed |
| filter_if.test | 10 | 0.000997s | 0.001004s | 0.001001s | byte equality observed |
| filter_view.test | 10 | 0.001014s | 0.001026s | 0.000986s | byte equality observed |
| find.test | 10 | 0.000998s | 0.000992s | 0.001006s | byte equality observed |
| find_if.test | 10 | 0.000998s | 0.000978s | 0.000986s | byte equality observed |
| flatten.test | 10 | 0.000986s | 0.000966s | 0.000985s | byte equality observed |
| flatten_view.test | 10 | 0.000981s | 0.000961s | 0.000974s | byte equality observed |
| fold.test | 10 | 0.001000s | 0.001007s | 0.001014s | byte equality observed |
| for_each.test | 10 | 0.000991s | 0.001007s | 0.001013s | byte equality observed |
| front_extended_deque.test | 10 | 0.000973s | 0.000965s | 0.000966s | byte equality observed |
| fused.test | 10 | 0.000967s | 0.000949s | 0.000993s | byte equality observed |
| fused_function_object.test | 10 | 0.000966s | 0.000951s | 0.000968s | byte equality observed |
| fused_procedure.test | 10 | 0.000979s | 0.000976s | 0.000972s | byte equality observed |
| github-176.test | 10 | 0.000957s | 0.000980s | 0.000986s | byte equality observed |
| hash.test | 10 | 0.000980s | 0.000989s | 0.000974s | byte equality observed |
| identity_view.test | 10 | 0.000993s | 0.001017s | 0.001031s | byte equality observed |
| insert.test | 10 | 0.001015s | 0.000997s | 0.001008s | byte equality observed |
| insert_range.test | 10 | 0.001020s | 0.000987s | 0.000992s | byte equality observed |
| invoke.test | 10 | 0.000971s | 0.000978s | 0.000986s | byte equality observed |
| invoke_function_object.test | 10 | 0.000966s | 0.000963s | 0.000971s | byte equality observed |
| invoke_procedure.test | 10 | 0.000959s | 0.000974s | 0.000992s | byte equality observed |
| io.test | 10 | 0.001106s | 0.001102s | 0.001103s | byte equality observed |
| iter_fold.test | 10 | 0.000984s | 0.000974s | 0.001027s | byte equality observed |
| iterator_range.test | 10 | 0.001001s | 0.000986s | 0.001013s | byte equality observed |
| join.test | 10 | 0.000978s | 0.000986s | 0.000964s | byte equality observed |
| joint_view.test | 10 | 0.001018s | 0.001012s | 0.001028s | byte equality observed |
| list_comparison.test | 10 | 0.000953s | 0.000972s | 0.000970s | byte equality observed |
| list_construction.test | 10 | 0.000965s | 0.000963s | 0.000974s | byte equality observed |
| list_copy.test | 10 | 0.000972s | 0.000958s | 0.000991s | byte equality observed |
| list_hash.test | 10 | 0.000986s | 0.000992s | 0.000971s | byte equality observed |
| list_iterator.test | 10 | 0.000962s | 0.000964s | 0.000966s | byte equality observed |
| list_make.test | 10 | 0.000968s | 0.000971s | 0.000992s | byte equality observed |
| list_misc.test | 10 | 0.000985s | 0.000970s | 0.000972s | byte equality observed |
| list_mutate.test | 10 | 0.000977s | 0.000979s | 0.000993s | byte equality observed |
| list_nest.test | 10 | 0.000963s | 0.000960s | 0.000982s | byte equality observed |
| list_tie.test | 10 | 0.000974s | 0.000942s | 0.001035s | byte equality observed |
| list_value_at.test | 10 | 0.000983s | 0.000993s | 0.000985s | byte equality observed |
| make_fused.test | 10 | 0.000964s | 0.000981s | 0.000984s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000983s | 0.000989s | 0.000978s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000966s | 0.000963s | 0.000985s | byte equality observed |
| make_list.test | 10 | 0.001009s | 0.000968s | 0.000974s | byte equality observed |
| make_unfused.test | 10 | 0.000960s | 0.001004s | 0.000973s | byte equality observed |
| make_vector.test | 10 | 0.000980s | 0.000983s | 0.000973s | byte equality observed |
| map.test | 10 | 0.000992s | 0.000996s | 0.001013s | byte equality observed |
| map_comparison.test | 10 | 0.000959s | 0.000955s | 0.000972s | byte equality observed |
| map_construction.test | 10 | 0.000969s | 0.000947s | 0.000975s | byte equality observed |
| map_copy.test | 10 | 0.000975s | 0.001000s | 0.000994s | byte equality observed |
| map_misc.test | 10 | 0.000981s | 0.000962s | 0.001014s | byte equality observed |
| map_move.test | 10 | 0.000992s | 0.000984s | 0.000989s | byte equality observed |
| map_mutate.test | 10 | 0.000974s | 0.000978s | 0.000960s | byte equality observed |
| map_tie.test | 10 | 0.000983s | 0.000950s | 0.000991s | byte equality observed |
| move.test | 10 | 0.000974s | 0.000950s | 0.000961s | byte equality observed |
| nil.test | 10 | 0.000979s | 0.000963s | 0.000975s | byte equality observed |
| none.test | 10 | 0.000964s | 0.000944s | 0.000951s | byte equality observed |
| nview.test | 9 | 0.000959s | 0.000982s | 0.000950s | byte equality observed |
| pop_back.test | 10 | 0.000998s | 0.000995s | 0.001023s | byte equality observed |
| pop_front.test | 10 | 0.000989s | 0.001014s | 0.001020s | byte equality observed |
| push_back.test | 10 | 0.000985s | 0.001024s | 0.001002s | byte equality observed |
| push_front.test | 10 | 0.001016s | 0.001006s | 0.001025s | byte equality observed |
| quick.test | 10 | 0.000459s | 0.000941s | 0.000972s | byte equality observed |
| ref_vector.test | 10 | 0.000975s | 0.000982s | 0.000970s | byte equality observed |
| remove.test | 10 | 0.001014s | 0.001017s | 0.001009s | byte equality observed |
| remove_if.test | 10 | 0.001007s | 0.001005s | 0.001012s | byte equality observed |
| repetitive_view.test | 10 | 0.000970s | 0.000965s | 0.000969s | byte equality observed |
| replace.test | 10 | 0.000986s | 0.000989s | 0.000993s | byte equality observed |
| replace_if.test | 10 | 0.000999s | 0.000978s | 0.000996s | byte equality observed |
| reverse.test | 10 | 0.001000s | 0.000985s | 0.001027s | byte equality observed |
| reverse_fold.test | 10 | 0.000973s | 0.000974s | 0.000987s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000989s | 0.000974s | 0.001019s | byte equality observed |
| reverse_view.test | 10 | 0.001004s | 0.000998s | 0.001011s | byte equality observed |
| segmented_find.test | 10 | 0.000977s | 0.000990s | 0.000954s | byte equality observed |
| segmented_find_if.test | 10 | 0.000955s | 0.000942s | 0.000969s | byte equality observed |
| segmented_fold.test | 10 | 0.000992s | 0.001000s | 0.000975s | byte equality observed |
| segmented_for_each.test | 10 | 0.001000s | 0.000985s | 0.000994s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000997s | 0.000994s | 0.000995s | byte equality observed |
| set.test | 10 | 0.000996s | 0.001003s | 0.001008s | byte equality observed |
| single_view.test | 10 | 0.001010s | 0.001007s | 0.001010s | byte equality observed |
| std_array.test | 10 | 0.000962s | 0.000970s | 0.000955s | byte equality observed |
| std_pair.test | 10 | 0.001011s | 0.000987s | 0.001014s | byte equality observed |
| std_tuple.test | 10 | 0.000967s | 0.000977s | 0.000961s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000970s | 0.000970s | 0.000963s | byte equality observed |
| swap.test | 10 | 0.000970s | 0.000971s | 0.000949s | byte equality observed |
| transform.test | 10 | 0.001032s | 0.000993s | 0.001000s | byte equality observed |
| transform_view.test | 10 | 0.001011s | 0.001032s | 0.000995s | byte equality observed |
| tuple_comparison.test | 10 | 0.000996s | 0.000964s | 0.000985s | byte equality observed |
| tuple_construction.test | 10 | 0.000968s | 0.000961s | 0.000996s | byte equality observed |
| tuple_conversion.test | 10 | 0.000978s | 0.000975s | 0.000966s | byte equality observed |
| tuple_copy.test | 10 | 0.000993s | 0.000976s | 0.001027s | byte equality observed |
| tuple_element.test | 10 | 0.000975s | 0.000974s | 0.000995s | byte equality observed |
| tuple_hash.test | 10 | 0.000970s | 0.001001s | 0.000985s | byte equality observed |
| tuple_make.test | 10 | 0.000995s | 0.000978s | 0.001000s | byte equality observed |
| tuple_misc.test | 10 | 0.000962s | 0.000977s | 0.000993s | byte equality observed |
| tuple_mutate.test | 10 | 0.000958s | 0.000969s | 0.000992s | byte equality observed |
| tuple_nest.test | 10 | 0.000972s | 0.000962s | 0.000992s | byte equality observed |
| tuple_tie.test | 10 | 0.000958s | 0.000971s | 0.000995s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000953s | 0.000972s | 0.000963s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000962s | 0.000963s | 0.000973s | byte equality observed |
| unfused.test | 10 | 0.000947s | 0.000954s | 0.000976s | byte equality observed |
| unfused_typed.test | 10 | 0.000971s | 0.000952s | 0.000980s | byte equality observed |
| vector_comparison.test | 10 | 0.000975s | 0.000964s | 0.000991s | byte equality observed |
| vector_construction.test | 10 | 0.000970s | 0.000947s | 0.000972s | byte equality observed |
| vector_conversion.test | 10 | 0.000983s | 0.000951s | 0.000950s | byte equality observed |
| vector_copy.test | 10 | 0.000981s | 0.000966s | 0.000967s | byte equality observed |
| vector_hash.test | 10 | 0.000982s | 0.000990s | 0.000988s | byte equality observed |
| vector_iterator.test | 10 | 0.000955s | 0.000981s | 0.000975s | byte equality observed |
| vector_make.test | 10 | 0.000963s | 0.000966s | 0.000984s | byte equality observed |
| vector_misc.test | 10 | 0.000974s | 0.000959s | 0.001006s | byte equality observed |
| vector_move.test | 10 | 0.000993s | 0.001033s | 0.000986s | byte equality observed |
| vector_mutate.test | 10 | 0.000955s | 0.000954s | 0.000987s | byte equality observed |
| vector_n.test | 10 | 0.001008s | 0.001008s | 0.001007s | byte equality observed |
| vector_nest.test | 10 | 0.000983s | 0.000949s | 0.000986s | byte equality observed |
| vector_tie.test | 10 | 0.000992s | 0.000953s | 0.000968s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000994s | 0.000986s | 0.000989s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000983s | 0.000958s | 0.000989s | byte equality observed |
| vector_value_at.test | 10 | 0.000964s | 0.000940s | 0.000976s | byte equality observed |
| zip.test | 10 | 0.000990s | 0.000958s | 0.000999s | byte equality observed |
| zip2.test | 10 | 0.000963s | 0.000962s | 0.000976s | byte equality observed |
| zip_ignore.test | 10 | 0.000991s | 0.000977s | 0.000960s | byte equality observed |
| zip_view.test | 10 | 0.000948s | 0.000940s | 0.000971s | byte equality observed |
| zip_view2.test | 10 | 0.000962s | 0.000957s | 0.000999s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000958s | 0.000951s | 0.000974s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
