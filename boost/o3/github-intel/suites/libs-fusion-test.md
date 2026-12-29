# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.379355 | 0.893125 | 1.114861 | 0.001650 | 0.001424 | 0.001539 |
| any.test | RUN | 0.377508 | 0.833081 | 1.041102 | 0.001768 | 0.001457 | 0.001567 |
| clear.test | RUN | 0.272782 | 0.785242 | 0.877640 | 0.001288 | 0.001462 | 0.001455 |
| copy.test | RUN | 0.231111 | 0.578521 | 0.701019 | 0.001449 | 0.001698 | 0.001511 |
| count.test | RUN | 0.270680 | 0.626033 | 0.769170 | 0.001662 | 0.001537 | 0.001435 |
| count_if.test | RUN | 0.259614 | 0.576129 | 0.707084 | 0.001510 | 0.001839 | 0.001462 |
| erase.test | RUN | 0.361021 | 1.057101 | 1.164972 | 0.001402 | 0.001732 | 0.001673 |
| erase_key.test | RUN | 0.358063 | 1.037516 | 1.087620 | 0.001495 | 0.001593 | 0.001612 |
| filter.test | RUN | 0.306776 | 0.876636 | 0.988699 | 0.001767 | 0.001670 | 0.001593 |
| filter_if.test | RUN | 0.343627 | 1.017772 | 1.174930 | 0.001441 | 0.001894 | 0.001628 |
| find.test | RUN | 0.299423 | 0.695094 | 0.894767 | 0.001566 | 0.001496 | 0.001620 |
| find_if.test | RUN | 0.267174 | 0.648987 | 0.811939 | 0.001524 | 0.001383 | 0.001624 |
| fold.test | RUN | 0.309679 | 0.813592 | 0.978583 | 0.001896 | 0.001648 | 0.001514 |
| for_each.test | RUN | 0.275140 | 0.728808 | 0.859237 | 0.001734 | 0.001740 | 0.001623 |
| insert.test | RUN | 0.427994 | 1.291279 | 1.400281 | 0.001478 | 0.001672 | 0.001640 |
| insert_range.test | RUN | 0.420843 | 1.302250 | 1.392475 | 0.001447 | 0.001604 | 0.001445 |
| iter_fold.test | RUN | 0.471331 | 1.221657 | 1.637178 | 0.001594 | 0.001594 | 0.001466 |
| move.test | RUN | 0.241831 | 0.591856 | 0.726799 | 0.001555 | 0.001582 | 0.001400 |
| none.test | RUN | 0.386832 | 0.835511 | 1.073272 | 0.001423 | 0.001525 | 0.001446 |
| pop_back.test | RUN | 0.370923 | 1.126258 | 1.247877 | 0.001295 | 0.001611 | 0.001600 |
| pop_front.test | RUN | 0.321861 | 0.916662 | 0.997235 | 0.001609 | 0.001540 | 0.001506 |
| push_back.test | RUN | 0.390394 | 1.310730 | 1.355401 | 0.001634 | 0.001678 | 0.001542 |
| push_front.test | RUN | 0.365132 | 1.092520 | 1.144972 | 0.001528 | 0.001594 | 0.001608 |
| remove.test | RUN | 0.390754 | 1.215144 | 1.390194 | 0.001621 | 0.001578 | 0.001474 |
| remove_if.test | RUN | 0.351947 | 1.034236 | 1.146099 | 0.001588 | 0.001474 | 0.001457 |
| replace.test | RUN | 0.333993 | 1.014644 | 1.099011 | 0.001655 | 0.001556 | 0.001508 |
| replace_if.test | RUN | 0.338324 | 1.017591 | 1.057016 | 0.001641 | 0.001733 | 0.001591 |
| reverse_fold.test | RUN | 0.493732 | 1.365833 | 1.782736 | 0.001566 | 0.001586 | 0.001577 |
| reverse_iter_fold.test | RUN | 0.512015 | 1.407621 | 1.912122 | 0.001569 | 0.001606 | 0.001271 |
| reverse.test | RUN | 0.331688 | 1.019994 | 1.086017 | 0.001677 | 0.001637 | 0.001331 |
| segmented_for_each.test | RUN | 0.563386 | 1.931396 | 2.194189 | 0.001462 | 0.001597 | 0.001627 |
| segmented_find.test | RUN | 0.368632 | 1.035920 | 1.222335 | 0.001667 | 0.001663 | 0.001438 |
| segmented_find_if.test | RUN | 0.362963 | 1.051064 | 1.241974 | 0.001536 | 0.001535 | 0.001549 |
| segmented_fold.test | RUN | 0.438937 | 1.333814 | 1.589828 | 0.001640 | 0.001934 | 0.001584 |
| transform.test | RUN | 0.353982 | 1.084180 | 1.167235 | 0.001632 | 0.001734 | 0.001531 |
| join.test | RUN | 0.261359 | 0.651386 | 0.817732 | 0.001605 | 0.001666 | 0.001562 |
| zip.test | RUN | 0.432609 | 1.199213 | 1.536012 | 0.001680 | 0.001782 | 0.001444 |
| zip2.test | RUN | 0.435442 | 1.185860 | 1.484813 | 0.001524 | 0.001729 | 0.001454 |
| zip_ignore.test | RUN | 0.336027 | 0.835059 | 0.994107 | 0.001478 | 0.001487 | 0.001315 |
| flatten.test | RUN | 0.310359 | 0.928316 | 0.991232 | 0.001480 | 0.001756 | 0.001486 |
| ticket-5490.test | COMPILE | 0.171539 | 0.400598 | 0.444308 | — | — | — |
| as_deque.test | RUN | 0.324329 | 0.848538 | 1.053138 | 0.001639 | 0.001773 | 0.001530 |
| as_list.test | RUN | 0.367232 | 1.067607 | 1.132439 | 0.001552 | 0.001572 | 0.001632 |
| as_map.test | RUN | 0.356218 | 1.054447 | 1.142733 | 0.001444 | 0.001710 | 0.001495 |
| as_map_assoc.test | RUN | 0.359191 | 0.967522 | 1.096826 | 0.001478 | 0.001614 | 0.001515 |
| as_set.test | RUN | 0.402314 | 1.202008 | 1.342991 | 0.001797 | 0.001460 | 0.001463 |
| as_vector.test | RUN | 0.357927 | 1.069929 | 1.173796 | 0.001732 | 0.001517 | 0.001478 |
| boost_tuple.test | RUN | 0.361799 | 1.077224 | 1.173232 | 0.001381 | 0.001522 | 0.001446 |
| boost_tuple_iterator.test | RUN | 0.249586 | 0.627135 | 0.719135 | 0.001668 | 0.001455 | 0.001337 |
| cons.test | RUN | 0.448075 | 1.209794 | 1.361203 | 0.001470 | 0.001508 | 0.001540 |
| convert_boost_tuple.test | RUN | 0.287394 | 0.919661 | 0.920725 | 0.001778 | 0.001661 | 0.001504 |
| convert_deque.test | RUN | 0.292860 | 0.895567 | 0.909679 | 0.001414 | 0.001449 | 0.001374 |
| convert_list.test | RUN | 0.288675 | 0.932813 | 0.911828 | 0.001416 | 0.001497 | 0.001428 |
| convert_std_pair.test | RUN | 0.294318 | 0.929745 | 0.917427 | 0.001586 | 0.001646 | 0.001530 |
| convert_std_tuple.test | RUN | 0.284629 | 0.896179 | 0.911829 | 0.001602 | 0.001500 | 0.001315 |
| convert_vector.test | RUN | 0.282877 | 0.920929 | 0.917297 | 0.001498 | 0.001466 | 0.001581 |
| filter_view.test | RUN | 0.331810 | 0.966443 | 1.046893 | 0.001597 | 0.001429 | 0.001673 |
| hash.test | RUN | 0.347985 | 0.859343 | 1.029953 | 0.001541 | 0.001602 | 0.001547 |
| io.test | RUN | 0.381520 | 1.250276 | 1.267891 | 0.001772 | 0.001766 | 0.001728 |
| iterator_range.test | RUN | 0.330268 | 0.923861 | 1.024326 | 0.001542 | 0.001598 | 0.001654 |
| joint_view.test | RUN | 0.435509 | 1.525443 | 1.531870 | 0.001686 | 0.001464 | 0.001582 |
| list_comparison.test | RUN | 0.247778 | 0.643458 | 0.737337 | 0.001470 | 0.001496 | 0.001454 |
| list_construction.test | RUN | 0.246065 | 0.606252 | 0.729609 | 0.001553 | 0.001545 | 0.001533 |
| list_copy.test | RUN | 0.372685 | 1.133129 | 1.262030 | 0.001548 | 0.001643 | 0.001538 |
| list_iterator.test | RUN | 0.252051 | 0.618853 | 0.715030 | 0.001449 | 0.001475 | 0.001626 |
| list_hash.test | RUN | 0.332120 | 1.264386 | 1.040555 | 0.001795 | 0.001587 | 0.001305 |
| list_make.test | RUN | 0.258086 | 0.692459 | 0.817901 | 0.001726 | 0.001502 | 0.001376 |
| list_misc.test | RUN | 0.328320 | 0.771163 | 0.961620 | 0.001444 | 0.001555 | 0.001544 |
| list_mutate.test | RUN | 0.233262 | 0.536221 | 0.654002 | 0.001954 | 0.001528 | 0.001369 |
| list_nest.test | RUN | 0.449172 | 1.532876 | 1.803437 | 0.001445 | 0.001576 | 0.001384 |
| list_tie.test | RUN | 0.250750 | 0.637910 | 0.724416 | 0.001545 | 0.001536 | 0.001529 |
| list_value_at.test | RUN | 0.244171 | 0.567564 | 0.673291 | 0.001565 | 0.001582 | 0.001574 |
| deque_comparison.test | RUN | 0.255202 | 0.639997 | 0.733650 | 0.001444 | 0.001577 | 0.001549 |
| deque_construction.test | RUN | 0.245415 | 0.610449 | 0.782552 | 0.001469 | 0.001654 | 0.001425 |
| deque_copy.test | RUN | 0.351255 | 1.046452 | 1.152959 | 0.001642 | 0.001533 | 0.001499 |
| deque_iterator.test | RUN | 0.244820 | 0.652837 | 0.724807 | 0.001429 | 0.001400 | 0.001536 |
| deque_hash.test | RUN | 0.330190 | 1.217059 | 1.045234 | 0.001570 | 0.001470 | 0.001628 |
| deque_is_constructible.test | COMPILE | 0.132263 | 0.277901 | 0.325814 | — | — | — |
| deque_make.test | RUN | 0.255991 | 0.658312 | 0.771025 | 0.001626 | 0.001438 | 0.001379 |
| deque_misc.test | RUN | 0.320243 | 0.780484 | 0.940345 | 0.001337 | 0.001443 | 0.001362 |
| deque_move.test | RUN | 0.258331 | 0.692319 | 0.733557 | 0.001582 | 0.001443 | 0.001466 |
| deque_mutate.test | RUN | 0.233854 | 0.526220 | 0.657899 | 0.001404 | 0.001555 | 0.001574 |
| deque_nest.test | RUN | 0.652209 | 2.426648 | 2.898225 | 0.001712 | 0.001347 | 0.001422 |
| deque_tie.test | RUN | 0.240480 | 0.567837 | 0.677120 | 0.001434 | 0.001686 | 0.001323 |
| deque_value_at.test | RUN | 0.231906 | 0.559287 | 0.660029 | 0.001580 | 0.001484 | 0.001334 |
| front_extended_deque.test | RUN | 0.318087 | 0.850132 | 1.022792 | 0.001614 | 0.001588 | 0.001644 |
| back_extended_deque.test | RUN | 0.344754 | 0.827742 | 0.995807 | 0.001551 | 0.001573 | 0.001694 |
| make_list.test | RUN | 0.270181 | 0.670097 | 0.787788 | 0.001769 | 0.001461 | 0.001675 |
| make_vector.test | RUN | 0.267847 | 0.682387 | 0.826300 | 0.001452 | 0.001394 | 0.001693 |
| map.test | RUN | 0.359879 | 1.041539 | 1.114817 | 0.001610 | 0.001512 | 0.001590 |
| map_comparison.test | RUN | 0.258919 | 0.672499 | 0.773586 | 0.001538 | 0.001548 | 0.001449 |
| map_construction.test | RUN | 0.251254 | 0.625855 | 0.754610 | 0.001556 | 0.001651 | 0.001594 |
| map_copy.test | RUN | 0.301813 | 0.797797 | 0.928060 | 0.001432 | 0.001505 | 0.001620 |
| map_misc.test | RUN | 0.315873 | 0.815033 | 0.952174 | 0.001680 | 0.001668 | 0.001572 |
| map_move.test | RUN | 0.259828 | 0.693918 | 0.767038 | 0.001494 | 0.001506 | 0.001774 |
| map_mutate.test | RUN | 0.223929 | 0.544866 | 0.662806 | 0.001400 | 0.001489 | 0.001640 |
| map_tie.test | RUN | 0.229400 | 0.548528 | 0.680718 | 0.001407 | 0.001492 | 0.001588 |
| nil.test | RUN | 0.159614 | 0.382635 | 0.449334 | 0.001655 | 0.001508 | 0.001519 |
| nview.test | RUN | 0.325306 | 0.802464 | 0.977527 | 0.001536 | 0.001715 | 0.001604 |
| reverse_view.test | RUN | 0.412198 | 1.314990 | 1.444577 | 0.001554 | 0.001465 | 0.001509 |
| segmented_iterator_range.test | RUN | 0.479202 | 1.580155 | 1.773797 | 0.001610 | 0.001570 | 0.001377 |
| set.test | RUN | 0.308865 | 0.908162 | 1.011727 | 0.001607 | 0.001584 | 0.001486 |
| single_view.test | RUN | 0.285337 | 0.824923 | 0.918734 | 0.001607 | 0.001663 | 0.001666 |
| std_pair.test | RUN | 0.356045 | 1.054534 | 1.167967 | 0.001783 | 0.001516 | 0.001584 |
| boost_array.test | RUN | 0.291549 | 0.750644 | 0.867833 | 0.001550 | 0.001514 | 0.001583 |
| array.test | RUN | 0.298073 | 0.713512 | 0.866920 | 0.001533 | 0.001565 | 0.001412 |
| std_array.test | RUN | 0.300210 | 0.722903 | 0.836873 | 0.001699 | 0.001579 | 0.001445 |
| tuple_comparison.test | RUN | 0.284213 | 0.679246 | 0.783911 | 0.001612 | 0.001578 | 0.001566 |
| tuple_construction.test | RUN | 0.278358 | 0.692097 | 0.793167 | 0.001686 | 0.001685 | 0.001516 |
| tuple_conversion.test | RUN | 0.584388 | 2.075846 | 2.615669 | 0.001479 | 0.001684 | 0.001381 |
| tuple_copy.test | RUN | 0.387771 | 1.197866 | 1.391068 | 0.001530 | 0.001546 | 0.001564 |
| tuple_element.test | RUN | 0.253615 | 0.617186 | 0.759333 | 0.001402 | 0.001673 | 0.001626 |
| tuple_make.test | RUN | 0.274102 | 0.718514 | 0.834564 | 0.001558 | 0.001576 | 0.001504 |
| tuple_misc.test | RUN | 0.350499 | 0.867960 | 1.018433 | 0.001745 | 0.001545 | 0.001540 |
| tuple_mutate.test | RUN | 0.246022 | 0.573478 | 0.741483 | 0.002018 | 0.001539 | 0.001581 |
| tuple_nest.test | RUN | 0.940764 | 4.221084 | 4.870958 | 0.001501 | 0.001496 | 0.001577 |
| tuple_hash.test | RUN | 0.367782 | 1.246800 | 1.040997 | 0.001711 | 0.001514 | 0.001423 |
| tuple_tie.test | RUN | 0.260037 | 0.651937 | 0.758258 | 0.001593 | 0.001553 | 0.001588 |
| tuple_traits__maybe_variadic.test | RUN | 0.275529 | 0.767450 | 0.841893 | 0.001514 | 0.001536 | 0.001512 |
| tuple_traits__no_variadic.test | RUN | 0.316666 | 0.797922 | 0.904149 | 0.001626 | 0.001771 | 0.001478 |
| transform_view.test | RUN | 0.413228 | 1.292006 | 1.408500 | 0.001768 | 0.001552 | 0.001550 |
| identity_view.test | RUN | 0.390494 | 1.252973 | 1.329597 | 0.001717 | 0.001580 | 0.001635 |
| vector_comparison.test | RUN | 0.247059 | 0.643806 | 0.811659 | 0.001674 | 0.001540 | 0.001540 |
| vector_construction.test | RUN | 0.255206 | 0.618352 | 0.723721 | 0.001462 | 0.001710 | 0.001464 |
| vector_conversion.test | RUN | 0.677354 | 2.727791 | 3.268846 | 0.001698 | 0.001591 | 0.001452 |
| vector_copy.test | RUN | 0.384805 | 1.172816 | 1.379360 | 0.001505 | 0.001543 | 0.001644 |
| vector_iterator.test | RUN | 0.245407 | 0.652094 | 0.721800 | 0.001773 | 0.001675 | 0.001546 |
| vector_make.test | RUN | 0.266759 | 0.662676 | 0.787650 | 0.001478 | 0.001466 | 0.001502 |
| vector_misc.test | RUN | 0.330377 | 0.825618 | 0.985968 | 0.001426 | 0.001387 | 0.001617 |
| vector_move.test | RUN | 0.255042 | 0.695897 | 0.743009 | 0.001568 | 0.001471 | 0.001397 |
| vector_mutate.test | RUN | 0.225553 | 0.554521 | 0.644555 | 0.001418 | 0.001712 | 0.001512 |
| vector_n.test | RUN | 0.279275 | 0.699233 | 0.847672 | 0.001952 | 0.001528 | 0.001545 |
| vector_nest.test | RUN | 0.999392 | 4.416724 | 4.939993 | 0.001641 | 0.001270 | 0.001608 |
| vector_hash.test | RUN | 0.343643 | 1.234563 | 1.019765 | 0.001521 | 0.001664 | 0.001421 |
| vector_tie.test | RUN | 0.253312 | 0.628299 | 0.699446 | 0.001615 | 0.001559 | 0.001535 |
| vector_traits__maybe_variadic.test | RUN | 0.261793 | 0.692264 | 0.723864 | 0.001734 | 0.001573 | 0.001481 |
| vector_traits__no_variadic.test | RUN | 0.283816 | 0.782994 | 0.777833 | 0.001594 | 0.001513 | 0.001618 |
| vector_value_at.test | RUN | 0.233572 | 0.561680 | 0.676706 | 0.001495 | 0.001628 | 0.001451 |
| zip_view.test | RUN | 0.461918 | 1.346637 | 1.743393 | 0.001862 | 0.001441 | 0.001517 |
| zip_view2.test | RUN | 0.384030 | 1.081656 | 1.268241 | 0.001457 | 0.001482 | 0.001397 |
| zip_view_ignore.test | RUN | 0.357004 | 0.965630 | 1.134075 | 0.001858 | 0.001428 | 0.001612 |
| repetitive_view.test | RUN | 0.629124 | 1.742734 | 2.168117 | 0.001605 | 0.001671 | 0.001436 |
| deduce_sequence.test | RUN | 0.301344 | 0.748170 | 0.875045 | 0.001443 | 0.001447 | 0.001530 |
| adapt_adt_named.test | RUN | 0.363011 | 1.066821 | 1.182415 | 0.001517 | 0.001698 | 0.001453 |
| adapt_adt_named_empty.test | RUN | 0.323418 | 0.858858 | 0.946205 | 0.001571 | 0.001537 | 0.001353 |
| adapt_adt.test | RUN | 0.399706 | 1.388609 | 1.375324 | 0.001506 | 0.001695 | 0.001508 |
| adapt_adt_empty.test | RUN | 0.309707 | 0.868050 | 0.931306 | 0.001708 | 0.001463 | 0.001499 |
| adapt_assoc_adt_named.test | RUN | 0.406390 | 1.093414 | 1.235693 | 0.001632 | 0.001551 | 0.001634 |
| adapt_assoc_adt_named_empty.test | RUN | 0.315698 | 0.838204 | 0.951443 | 0.001786 | 0.001617 | 0.001569 |
| adapt_assoc_adt.test | RUN | 0.409162 | 1.141000 | 1.302296 | 0.001553 | 0.001548 | 0.001486 |
| adapt_assoc_adt_empty.test | RUN | 0.313354 | 0.841240 | 0.931014 | 0.001536 | 0.001622 | 0.001526 |
| adapt_assoc_struct_named.test | RUN | 0.400368 | 1.086960 | 1.218021 | 0.001446 | 0.001574 | 0.001501 |
| adapt_assoc_struct_named_empty.test | RUN | 0.309027 | 0.859755 | 0.955442 | 0.001618 | 0.001589 | 0.001461 |
| adapt_assoc_struct.test | RUN | 0.353651 | 1.019130 | 1.123038 | 0.001452 | 0.001598 | 0.001457 |
| adapt_assoc_struct_empty.test | RUN | 0.306068 | 0.857129 | 0.936810 | 0.001642 | 0.001754 | 0.001372 |
| adapt_assoc_tpl_adt.test | RUN | 0.406605 | 1.168396 | 1.326302 | 0.001530 | 0.001601 | 0.001510 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.312462 | 0.850557 | 0.950700 | 0.001661 | 0.001798 | 0.001554 |
| adapt_assoc_tpl_struct.test | RUN | 0.334911 | 0.995096 | 1.092391 | 0.001480 | 0.001475 | 0.001493 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.311290 | 0.868638 | 0.936681 | 0.001624 | 0.001496 | 0.001532 |
| adapt_struct_named.test | RUN | 0.354540 | 1.032399 | 1.114870 | 0.001513 | 0.001499 | 0.001559 |
| adapt_struct_named_empty.test | RUN | 0.321564 | 0.846783 | 0.949606 | 0.001595 | 0.002014 | 0.001530 |
| adapt_struct.test | RUN | 0.392639 | 1.185835 | 1.257767 | 0.001646 | 0.001527 | 0.001508 |
| adapt_struct_empty.test | RUN | 0.309461 | 0.868225 | 0.930803 | 0.001721 | 0.001676 | 0.001456 |
| adapt_tpl_adt.test | RUN | 0.399768 | 1.363207 | 1.328583 | 0.001578 | 0.001580 | 0.001470 |
| adapt_tpl_adt_empty.test | RUN | 0.306034 | 0.857976 | 0.945791 | 0.001720 | 0.001644 | 0.001560 |
| adapt_tpl_struct.test | RUN | 0.329159 | 0.951126 | 1.039650 | 0.001640 | 0.001439 | 0.001489 |
| adapt_tpl_struct_empty.test | RUN | 0.307124 | 0.867691 | 0.935627 | 0.001534 | 0.001560 | 0.001482 |
| adt_attribute_proxy.test | RUN | 0.350152 | 0.831967 | 1.003896 | 0.001704 | 0.001573 | 0.001383 |
| define_struct.test | RUN | 0.439165 | 1.171166 | 1.297447 | 0.001578 | 0.001568 | 0.001619 |
| define_struct_empty.test | RUN | 0.389678 | 0.952373 | 1.070381 | 0.001881 | 0.001580 | 0.001550 |
| define_struct_move.test | RUN | 0.239309 | 0.539524 | 0.632641 | 0.001533 | 0.001604 | 0.001406 |
| define_struct_inline.test | RUN | 0.461851 | 1.398343 | 1.508529 | 0.001673 | 0.001584 | 0.001661 |
| define_struct_inline_empty.test | RUN | 0.368839 | 0.947145 | 1.088739 | 0.001517 | 0.001557 | 0.001530 |
| define_struct_inline_move.test | RUN | 0.236451 | 0.550790 | 0.656469 | 0.001566 | 0.001590 | 0.001493 |
| define_assoc_struct.test | RUN | 0.405303 | 1.114108 | 1.249277 | 0.001774 | 0.001592 | 0.001517 |
| define_assoc_struct_empty.test | RUN | 0.373852 | 0.953616 | 1.100128 | 0.001576 | 0.001672 | 0.001570 |
| define_assoc_struct_move.test | RUN | 0.237964 | 0.540749 | 0.642104 | 0.001804 | 0.001525 | 0.001608 |
| define_tpl_struct.test | RUN | 0.419249 | 1.122614 | 1.260575 | 0.001703 | 0.001452 | 0.001616 |
| define_tpl_struct_empty.test | RUN | 0.377907 | 0.960671 | 1.088959 | 0.001743 | 0.001455 | 0.001347 |
| define_tpl_struct_move.test | RUN | 0.240783 | 0.552649 | 0.656106 | 0.001729 | 0.001521 | 0.001351 |
| define_tpl_struct_inline.test | RUN | 0.421873 | 1.289837 | 1.383792 | 0.001782 | 0.001486 | 0.001470 |
| define_tpl_struct_inline_empty.test | RUN | 0.364959 | 0.973117 | 1.094085 | 0.001572 | 0.001549 | 0.001584 |
| define_tpl_struct_inline_move.test | RUN | 0.238457 | 0.525610 | 0.666958 | 0.001692 | 0.001721 | 0.001617 |
| define_assoc_tpl_struct.test | RUN | 0.401410 | 1.129758 | 1.280442 | 0.001635 | 0.001648 | 0.001581 |
| define_assoc_tpl_struct_empty.test | RUN | 0.363505 | 0.976793 | 1.089731 | 0.001587 | 0.001511 | 0.001564 |
| define_assoc_tpl_struct_move.test | RUN | 0.232567 | 0.542936 | 0.671805 | 0.001767 | 0.001539 | 0.001487 |
| std_tuple.test | RUN | 0.250853 | 0.611987 | 0.719375 | 0.001559 | 0.001560 | 0.001574 |
| std_tuple_iterator.test | RUN | 0.259517 | 0.636245 | 0.719620 | 0.001824 | 0.001766 | 0.001483 |
| ref_vector.test | RUN | 0.285206 | 0.650693 | 0.784820 | 0.001532 | 0.001556 | 0.001431 |
| flatten_view.test | RUN | 0.312811 | 0.814924 | 0.932559 | 0.001628 | 0.001672 | 0.001596 |
| github-159.test | COMPILE | 0.137029 | 0.303217 | 0.341907 | — | — | — |
| github-176.test | RUN | 0.283574 | 0.726102 | 0.783066 | 0.001697 | 0.001576 | 0.001441 |
| size.test | COMPILE | 0.230847 | 0.494368 | 0.614733 | — | — | — |
| fused.test | RUN | 0.335751 | 0.773236 | 0.937077 | 0.001681 | 0.001482 | 0.001551 |
| fused_function_object.test | RUN | 0.242984 | 0.574747 | 0.694846 | 0.001513 | 0.001538 | 0.001528 |
| fused_procedure.test | RUN | 0.316508 | 0.742366 | 0.884444 | 0.001494 | 0.001521 | 0.001475 |
| unfused.test | RUN | 0.251533 | 0.605205 | 0.722750 | 0.001746 | 0.001586 | 0.001381 |
| unfused_typed.test | RUN | 0.259341 | 0.654987 | 0.728372 | 0.001612 | 0.001617 | 0.001554 |
| make_fused.test | RUN | 0.339352 | 0.757064 | 0.905844 | 0.001698 | 0.001650 | 0.001330 |
| make_fused_function_object.test | RUN | 0.259038 | 0.581825 | 0.702159 | 0.001663 | 0.001431 | 0.001346 |
| make_fused_procedure.test | RUN | 0.336108 | 0.730177 | 0.881415 | 0.001543 | 0.001484 | 0.001412 |
| make_unfused.test | RUN | 0.248471 | 0.592917 | 0.705674 | 0.001632 | 0.001631 | 0.001526 |
| invoke.test | RUN | 0.622345 | 2.114458 | 2.392494 | 0.001506 | 0.002000 | 0.001536 |
| invoke_function_object.test | RUN | 0.314368 | 0.761134 | 0.903293 | 0.001684 | 0.001591 | 0.001512 |
| invoke_procedure.test | RUN | 0.482167 | 1.577039 | 1.802600 | 0.001763 | 0.001401 | 0.001540 |
| swap.test | RUN | 0.374587 | 0.944646 | 1.147826 | 0.001765 | 0.001692 | 0.001588 |
| is_sequence.test | COMPILE | 0.063145 | 0.135300 | 0.140951 | — | — | — |
| is_view.test | COMPILE | 0.065028 | 0.139813 | 0.143553 | — | — | — |
| pair_deque.test | COMPILE | 0.142310 | 0.303060 | 0.357417 | — | — | — |
| pair_list.test | COMPILE | 0.138657 | 0.302950 | 0.334507 | — | — | — |
| pair_map.test | COMPILE | 0.145160 | 0.316381 | 0.372546 | — | — | — |
| pair_set.test | COMPILE | 0.144591 | 0.315770 | 0.363857 | — | — | — |
| pair_vector.test | COMPILE | 0.142123 | 0.308574 | 0.351229 | — | — | — |
| pair_nest.test | COMPILE | 0.057391 | 0.126746 | 0.132485 | — | — | — |
| index_sequence.test | COMPILE | 0.050505 | 0.089246 | 0.101282 | — | — | — |
| and.test | COMPILE | 0.037911 | 0.063506 | 0.070330 | — | — | — |
| tag_of.test | COMPILE | 0.061790 | 0.138789 | 0.138562 | — | — | — |
| unused.test | COMPILE | 0.032615 | 0.088397 | 0.083284 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.043709 | 0.141484 | 0.117463 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.052977 | 0.114983 | 0.121076 | — | — | — |
| quick.test | RUN | 0.168355 | 0.393267 | 0.430820 | 0.000540 | 0.001098 | 0.001072 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.008×, 0.994× | 0.994× |
| clang | 1.000× | 1.002×, 0.998× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001049s | 0.001071s | 0.001035s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001028s | 0.001060s | 0.001036s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001049s | 0.001032s | 0.001031s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001039s | 0.001031s | 0.001043s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001036s | 0.001054s | 0.001042s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001014s | 0.001037s | 0.001007s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001018s | 0.001009s | 0.001061s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001023s | 0.001048s | 0.001008s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001026s | 0.001047s | 0.001017s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001043s | 0.001027s | 0.001009s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001035s | 0.001049s | 0.001028s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001028s | 0.001037s | 0.001027s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001016s | 0.001045s | 0.001021s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001052s | 0.001007s | 0.001034s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001072s | 0.001071s | 0.001020s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001033s | 0.001028s | 0.001015s | byte equality observed |
| adapt_struct.test | 10 | 0.001042s | 0.001090s | 0.001041s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001021s | 0.001027s | 0.001023s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001025s | 0.001057s | 0.001071s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001026s | 0.001039s | 0.001013s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001042s | 0.001060s | 0.001046s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001014s | 0.001026s | 0.001029s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001024s | 0.001045s | 0.001029s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001033s | 0.001044s | 0.001025s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001011s | 0.001049s | 0.000998s | byte equality observed |
| all.test | 10 | 0.001033s | 0.001025s | 0.000987s | byte equality observed |
| any.test | 10 | 0.001041s | 0.001059s | 0.001034s | byte equality observed |
| array.test | 10 | 0.001016s | 0.001026s | 0.001040s | byte equality observed |
| as_deque.test | 10 | 0.001042s | 0.001016s | 0.001044s | byte equality observed |
| as_list.test | 10 | 0.001062s | 0.001113s | 0.001066s | byte equality observed |
| as_map.test | 10 | 0.001044s | 0.001048s | 0.001041s | byte equality observed |
| as_map_assoc.test | 10 | 0.001046s | 0.001025s | 0.001047s | byte equality observed |
| as_set.test | 10 | 0.001063s | 0.001043s | 0.001063s | byte equality observed |
| as_vector.test | 10 | 0.001066s | 0.001067s | 0.001047s | byte equality observed |
| back_extended_deque.test | 10 | 0.001043s | 0.001032s | 0.001031s | byte equality observed |
| boost_array.test | 10 | 0.001045s | 0.001056s | 0.001005s | byte equality observed |
| boost_tuple.test | 10 | 0.001063s | 0.001055s | 0.001044s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001015s | 0.001034s | 0.001036s | byte equality observed |
| clear.test | 10 | 0.001035s | 0.001090s | 0.001027s | byte equality observed |
| cons.test | 10 | 0.001058s | 0.001083s | 0.001030s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001039s | 0.001051s | 0.001001s | byte equality observed |
| convert_deque.test | 10 | 0.001044s | 0.001039s | 0.001059s | byte equality observed |
| convert_list.test | 10 | 0.001046s | 0.001026s | 0.001014s | byte equality observed |
| convert_std_pair.test | 10 | 0.001053s | 0.001093s | 0.001049s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001022s | 0.001032s | 0.000994s | byte equality observed |
| convert_vector.test | 10 | 0.001021s | 0.001032s | 0.001015s | byte equality observed |
| copy.test | 10 | 0.001047s | 0.001039s | 0.001023s | byte equality observed |
| count.test | 10 | 0.001035s | 0.001001s | 0.001015s | byte equality observed |
| count_if.test | 10 | 0.001029s | 0.000993s | 0.001061s | byte equality observed |
| deduce_sequence.test | 10 | 0.001016s | 0.001014s | 0.001005s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001064s | 0.001052s | 0.001028s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001059s | 0.001040s | 0.001034s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001026s | 0.001011s | 0.001025s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001055s | 0.001059s | 0.001054s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001044s | 0.001048s | 0.001026s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001005s | 0.001034s | 0.000994s | byte equality observed |
| define_struct.test | 10 | 0.001058s | 0.001072s | 0.001023s | byte equality observed |
| define_struct_empty.test | 10 | 0.001034s | 0.001026s | 0.001039s | byte equality observed |
| define_struct_inline.test | 10 | 0.001032s | 0.001038s | 0.001053s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001040s | 0.001055s | 0.001017s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001010s | 0.000998s | 0.001000s | byte equality observed |
| define_struct_move.test | 10 | 0.001010s | 0.000993s | 0.001003s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001052s | 0.001039s | 0.001032s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001028s | 0.001035s | 0.001046s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001035s | 0.001056s | 0.001032s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001054s | 0.001050s | 0.001036s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001003s | 0.001033s | 0.001028s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001041s | 0.001050s | 0.001034s | byte equality observed |
| deque_comparison.test | 10 | 0.001017s | 0.001025s | 0.001039s | byte equality observed |
| deque_construction.test | 10 | 0.001044s | 0.001037s | 0.001056s | byte equality observed |
| deque_copy.test | 10 | 0.001046s | 0.001054s | 0.001059s | byte equality observed |
| deque_hash.test | 10 | 0.001060s | 0.001042s | 0.001032s | byte equality observed |
| deque_iterator.test | 10 | 0.001017s | 0.001018s | 0.001030s | byte equality observed |
| deque_make.test | 10 | 0.001041s | 0.001044s | 0.001025s | byte equality observed |
| deque_misc.test | 10 | 0.001045s | 0.001037s | 0.001031s | byte equality observed |
| deque_move.test | 10 | 0.001047s | 0.001001s | 0.001040s | byte equality observed |
| deque_mutate.test | 10 | 0.001021s | 0.000994s | 0.001018s | byte equality observed |
| deque_nest.test | 10 | 0.001016s | 0.001024s | 0.000992s | byte equality observed |
| deque_tie.test | 10 | 0.001023s | 0.001008s | 0.001001s | byte equality observed |
| deque_value_at.test | 10 | 0.001012s | 0.001040s | 0.001011s | byte equality observed |
| erase.test | 10 | 0.001042s | 0.001027s | 0.001008s | byte equality observed |
| erase_key.test | 10 | 0.001044s | 0.001024s | 0.001083s | byte equality observed |
| filter.test | 10 | 0.001032s | 0.001031s | 0.001000s | byte equality observed |
| filter_if.test | 10 | 0.001052s | 0.001041s | 0.001058s | byte equality observed |
| filter_view.test | 10 | 0.001025s | 0.001021s | 0.001034s | byte equality observed |
| find.test | 10 | 0.001041s | 0.001031s | 0.001028s | byte equality observed |
| find_if.test | 10 | 0.001031s | 0.001018s | 0.001027s | byte equality observed |
| flatten.test | 10 | 0.001050s | 0.001003s | 0.001045s | byte equality observed |
| flatten_view.test | 10 | 0.001020s | 0.001008s | 0.001014s | byte equality observed |
| fold.test | 10 | 0.001019s | 0.001015s | 0.001083s | byte equality observed |
| for_each.test | 10 | 0.001041s | 0.001059s | 0.001032s | byte equality observed |
| front_extended_deque.test | 10 | 0.001013s | 0.001022s | 0.001029s | byte equality observed |
| fused.test | 10 | 0.001035s | 0.001000s | 0.001009s | byte equality observed |
| fused_function_object.test | 10 | 0.001026s | 0.001048s | 0.001005s | byte equality observed |
| fused_procedure.test | 10 | 0.001056s | 0.001015s | 0.001004s | byte equality observed |
| github-176.test | 10 | 0.001011s | 0.000984s | 0.001032s | byte equality observed |
| hash.test | 10 | 0.001035s | 0.001019s | 0.001017s | byte equality observed |
| identity_view.test | 10 | 0.001063s | 0.001040s | 0.001010s | byte equality observed |
| insert.test | 10 | 0.001043s | 0.001052s | 0.001036s | byte equality observed |
| insert_range.test | 10 | 0.001059s | 0.001058s | 0.001060s | byte equality observed |
| invoke.test | 9 | 0.001014s | 0.001011s | 0.001014s | byte equality observed |
| invoke_function_object.test | 10 | 0.001007s | 0.001000s | 0.001023s | byte equality observed |
| invoke_procedure.test | 10 | 0.001045s | 0.000981s | 0.001029s | byte equality observed |
| io.test | 9 | 0.001185s | 0.001162s | 0.001191s | byte equality observed |
| iter_fold.test | 10 | 0.001017s | 0.001007s | 0.000996s | byte equality observed |
| iterator_range.test | 10 | 0.001050s | 0.001070s | 0.001074s | byte equality observed |
| join.test | 10 | 0.001036s | 0.001016s | 0.001024s | byte equality observed |
| joint_view.test | 10 | 0.001071s | 0.001076s | 0.001072s | byte equality observed |
| list_comparison.test | 10 | 0.001008s | 0.001030s | 0.001008s | byte equality observed |
| list_construction.test | 10 | 0.001000s | 0.001007s | 0.001024s | byte equality observed |
| list_copy.test | 10 | 0.001031s | 0.001053s | 0.001031s | byte equality observed |
| list_hash.test | 10 | 0.001024s | 0.001010s | 0.001035s | byte equality observed |
| list_iterator.test | 10 | 0.001028s | 0.001007s | 0.001049s | byte equality observed |
| list_make.test | 10 | 0.001049s | 0.001021s | 0.001017s | byte equality observed |
| list_misc.test | 10 | 0.001012s | 0.001006s | 0.001017s | byte equality observed |
| list_mutate.test | 10 | 0.001007s | 0.001025s | 0.001060s | byte equality observed |
| list_nest.test | 9 | 0.001007s | 0.001006s | 0.001033s | byte equality observed |
| list_tie.test | 10 | 0.001027s | 0.001012s | 0.001044s | byte equality observed |
| list_value_at.test | 10 | 0.001004s | 0.000982s | 0.001035s | byte equality observed |
| make_fused.test | 10 | 0.001023s | 0.001008s | 0.000989s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001024s | 0.001027s | 0.001068s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001030s | 0.001031s | 0.001068s | byte equality observed |
| make_list.test | 10 | 0.001053s | 0.001036s | 0.001018s | byte equality observed |
| make_unfused.test | 10 | 0.001040s | 0.001044s | 0.001041s | byte equality observed |
| make_vector.test | 10 | 0.001049s | 0.001025s | 0.001064s | byte equality observed |
| map.test | 10 | 0.001026s | 0.001043s | 0.001082s | byte equality observed |
| map_comparison.test | 10 | 0.001009s | 0.001015s | 0.001024s | byte equality observed |
| map_construction.test | 10 | 0.001024s | 0.001043s | 0.001033s | byte equality observed |
| map_copy.test | 10 | 0.001007s | 0.001047s | 0.001019s | byte equality observed |
| map_misc.test | 10 | 0.001017s | 0.001010s | 0.001011s | byte equality observed |
| map_move.test | 10 | 0.001028s | 0.001012s | 0.001038s | byte equality observed |
| map_mutate.test | 10 | 0.001001s | 0.001005s | 0.001028s | byte equality observed |
| map_tie.test | 10 | 0.000997s | 0.001059s | 0.001015s | byte equality observed |
| move.test | 10 | 0.001031s | 0.001051s | 0.001074s | byte equality observed |
| nil.test | 10 | 0.001040s | 0.001002s | 0.001015s | byte equality observed |
| none.test | 10 | 0.001012s | 0.001029s | 0.001004s | byte equality observed |
| nview.test | 10 | 0.001008s | 0.001025s | 0.001006s | byte equality observed |
| pop_back.test | 10 | 0.001040s | 0.001051s | 0.001068s | byte equality observed |
| pop_front.test | 10 | 0.001034s | 0.001055s | 0.001043s | byte equality observed |
| push_back.test | 10 | 0.001068s | 0.001038s | 0.001063s | byte equality observed |
| push_front.test | 10 | 0.001051s | 0.001045s | 0.001096s | byte equality observed |
| quick.test | 10 | 0.000479s | 0.000981s | 0.001000s | byte equality observed |
| ref_vector.test | 10 | 0.001030s | 0.001013s | 0.001049s | byte equality observed |
| remove.test | 10 | 0.001069s | 0.001063s | 0.001030s | byte equality observed |
| remove_if.test | 9 | 0.001036s | 0.001033s | 0.001074s | byte equality observed |
| repetitive_view.test | 10 | 0.001001s | 0.000993s | 0.000992s | byte equality observed |
| replace.test | 10 | 0.001043s | 0.001057s | 0.001032s | byte equality observed |
| replace_if.test | 10 | 0.001047s | 0.001055s | 0.001085s | byte equality observed |
| reverse.test | 10 | 0.001033s | 0.001042s | 0.001041s | byte equality observed |
| reverse_fold.test | 10 | 0.001017s | 0.001026s | 0.001032s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001037s | 0.001048s | 0.001026s | byte equality observed |
| reverse_view.test | 10 | 0.001041s | 0.001054s | 0.001023s | byte equality observed |
| segmented_find.test | 10 | 0.001018s | 0.000995s | 0.001009s | byte equality observed |
| segmented_find_if.test | 10 | 0.001022s | 0.001007s | 0.001060s | byte equality observed |
| segmented_fold.test | 10 | 0.001094s | 0.001032s | 0.001049s | byte equality observed |
| segmented_for_each.test | 10 | 0.001047s | 0.001055s | 0.001093s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001064s | 0.001093s | 0.001060s | byte equality observed |
| set.test | 10 | 0.001027s | 0.001035s | 0.001073s | byte equality observed |
| single_view.test | 10 | 0.001058s | 0.001048s | 0.001038s | byte equality observed |
| std_array.test | 10 | 0.001009s | 0.000989s | 0.001042s | byte equality observed |
| std_pair.test | 10 | 0.001049s | 0.001050s | 0.001052s | byte equality observed |
| std_tuple.test | 10 | 0.001018s | 0.000998s | 0.001028s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001074s | 0.001004s | 0.001022s | byte equality observed |
| swap.test | 10 | 0.001020s | 0.000992s | 0.001009s | byte equality observed |
| transform.test | 10 | 0.001016s | 0.001021s | 0.001027s | byte equality observed |
| transform_view.test | 10 | 0.001058s | 0.001041s | 0.001041s | byte equality observed |
| tuple_comparison.test | 10 | 0.001022s | 0.001009s | 0.000996s | byte equality observed |
| tuple_construction.test | 10 | 0.001024s | 0.001049s | 0.001014s | byte equality observed |
| tuple_conversion.test | 10 | 0.001033s | 0.001034s | 0.001004s | byte equality observed |
| tuple_copy.test | 10 | 0.001022s | 0.001025s | 0.001058s | byte equality observed |
| tuple_element.test | 10 | 0.001008s | 0.001041s | 0.001020s | byte equality observed |
| tuple_hash.test | 10 | 0.001020s | 0.001019s | 0.001007s | byte equality observed |
| tuple_make.test | 10 | 0.001012s | 0.001056s | 0.001026s | byte equality observed |
| tuple_misc.test | 10 | 0.001044s | 0.001019s | 0.001000s | byte equality observed |
| tuple_mutate.test | 10 | 0.001004s | 0.001020s | 0.001017s | byte equality observed |
| tuple_nest.test | 10 | 0.001008s | 0.000992s | 0.001038s | byte equality observed |
| tuple_tie.test | 10 | 0.000995s | 0.000997s | 0.001014s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001048s | 0.000993s | 0.001005s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001018s | 0.001037s | 0.000994s | byte equality observed |
| unfused.test | 10 | 0.001035s | 0.000976s | 0.000978s | byte equality observed |
| unfused_typed.test | 10 | 0.001020s | 0.001035s | 0.000988s | byte equality observed |
| vector_comparison.test | 10 | 0.001027s | 0.001011s | 0.001017s | byte equality observed |
| vector_construction.test | 10 | 0.001028s | 0.001021s | 0.001002s | byte equality observed |
| vector_conversion.test | 10 | 0.001054s | 0.001034s | 0.000999s | byte equality observed |
| vector_copy.test | 10 | 0.001033s | 0.001025s | 0.000988s | byte equality observed |
| vector_hash.test | 10 | 0.001014s | 0.001005s | 0.001019s | byte equality observed |
| vector_iterator.test | 10 | 0.000995s | 0.001016s | 0.000999s | byte equality observed |
| vector_make.test | 10 | 0.001018s | 0.001007s | 0.001055s | byte equality observed |
| vector_misc.test | 10 | 0.001017s | 0.001038s | 0.001022s | byte equality observed |
| vector_move.test | 10 | 0.001023s | 0.001024s | 0.001046s | byte equality observed |
| vector_mutate.test | 10 | 0.001002s | 0.001003s | 0.001017s | byte equality observed |
| vector_n.test | 10 | 0.001038s | 0.001045s | 0.001032s | byte equality observed |
| vector_nest.test | 10 | 0.001010s | 0.000990s | 0.001030s | byte equality observed |
| vector_tie.test | 10 | 0.001038s | 0.001058s | 0.001028s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001021s | 0.001013s | 0.001059s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000995s | 0.001002s | 0.001027s | byte equality observed |
| vector_value_at.test | 10 | 0.001012s | 0.001005s | 0.001023s | byte equality observed |
| zip.test | 10 | 0.001007s | 0.001014s | 0.001021s | byte equality observed |
| zip2.test | 10 | 0.001037s | 0.001021s | 0.001035s | byte equality observed |
| zip_ignore.test | 10 | 0.000999s | 0.000991s | 0.001015s | byte equality observed |
| zip_view.test | 10 | 0.001034s | 0.001039s | 0.001000s | byte equality observed |
| zip_view2.test | 10 | 0.001035s | 0.001029s | 0.001015s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000994s | 0.001001s | 0.001023s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
