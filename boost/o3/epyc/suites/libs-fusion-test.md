# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.297317 | 0.587010 | 0.754883 | 0.001587 | 0.001428 | 0.001721 |
| any.test | RUN | 0.286628 | 0.556648 | 0.699676 | 0.001568 | 0.001402 | 0.001765 |
| clear.test | RUN | 0.216177 | 0.525917 | 0.593869 | 0.001593 | 0.001606 | 0.001652 |
| copy.test | RUN | 0.181739 | 0.393171 | 0.478620 | 0.001685 | 0.001544 | 0.001666 |
| count.test | RUN | 0.201071 | 0.436587 | 0.543574 | 0.001884 | 0.001761 | 0.001766 |
| count_if.test | RUN | 0.189675 | 0.401445 | 0.493621 | 0.001609 | 0.001676 | 0.001445 |
| erase.test | RUN | 0.277616 | 0.719658 | 0.820305 | 0.001603 | 0.001668 | 0.001614 |
| erase_key.test | RUN | 0.255505 | 0.718212 | 0.770904 | 0.001847 | 0.001439 | 0.001361 |
| filter.test | RUN | 0.241492 | 0.612407 | 0.693170 | 0.001738 | 0.001874 | 0.001721 |
| filter_if.test | RUN | 0.270475 | 0.726420 | 0.808097 | 0.001377 | 0.003591 | 0.001756 |
| find.test | RUN | 0.228029 | 0.483769 | 0.609741 | 0.001853 | 0.001528 | 0.001507 |
| find_if.test | RUN | 0.224252 | 0.447109 | 0.579192 | 0.001434 | 0.001672 | 0.001162 |
| fold.test | RUN | 0.248071 | 0.570694 | 0.698323 | 0.001913 | 0.001764 | 0.001806 |
| for_each.test | RUN | 0.220417 | 0.502378 | 0.594675 | 0.001521 | 0.001868 | 0.001588 |
| insert.test | RUN | 0.318638 | 0.885653 | 0.967835 | 0.001678 | 0.001707 | 0.001702 |
| insert_range.test | RUN | 0.305706 | 0.882231 | 0.987085 | 0.001706 | 0.001601 | 0.001448 |
| iter_fold.test | RUN | 0.370751 | 0.836330 | 1.165013 | 0.001851 | 0.001806 | 0.001711 |
| move.test | RUN | 0.189291 | 0.404096 | 0.509751 | 0.001870 | 0.001681 | 0.001815 |
| none.test | RUN | 0.297281 | 0.564709 | 0.731857 | 0.001712 | 0.001774 | 0.001327 |
| pop_back.test | RUN | 0.299294 | 0.770239 | 0.861238 | 0.001472 | 0.001737 | 0.001548 |
| pop_front.test | RUN | 0.241734 | 0.636040 | 0.704437 | 0.001940 | 0.001459 | 0.001830 |
| push_back.test | RUN | 0.304231 | 0.890671 | 0.949979 | 0.001891 | 0.001801 | 0.001872 |
| push_front.test | RUN | 0.275374 | 0.750717 | 0.814524 | 0.001533 | 0.001742 | 0.001456 |
| remove.test | RUN | 0.305822 | 0.833595 | 0.963256 | 0.001556 | 0.001778 | 0.001708 |
| remove_if.test | RUN | 0.282468 | 0.691256 | 0.816228 | 0.001762 | 0.001736 | 0.001567 |
| replace.test | RUN | 0.263836 | 0.676211 | 0.754727 | 0.001794 | 0.001751 | 0.001660 |
| replace_if.test | RUN | 0.250805 | 0.662493 | 0.747932 | 0.002221 | 0.001808 | 0.001734 |
| reverse_fold.test | RUN | 0.409440 | 0.934993 | 1.278569 | 0.001884 | 0.001786 | 0.001790 |
| reverse_iter_fold.test | RUN | 0.427262 | 0.971755 | 1.332852 | 0.001644 | 0.001756 | 0.001684 |
| reverse.test | RUN | 0.252747 | 0.694629 | 0.744334 | 0.001787 | 0.001828 | 0.001518 |
| segmented_for_each.test | RUN | 0.431045 | 1.288806 | 1.597223 | 0.002043 | 0.001631 | 0.001540 |
| segmented_find.test | RUN | 0.280177 | 0.669786 | 0.888281 | 0.001548 | 0.001796 | 0.001714 |
| segmented_find_if.test | RUN | 0.277431 | 0.713159 | 0.871172 | 0.001836 | 0.001333 | 0.001772 |
| segmented_fold.test | RUN | 0.346166 | 0.894600 | 1.124832 | 0.001683 | 0.001755 | 0.001806 |
| transform.test | RUN | 0.280640 | 0.749413 | 0.808636 | 0.001475 | 0.001830 | 0.001791 |
| join.test | RUN | 0.202177 | 0.448627 | 0.563914 | 0.001828 | 0.001801 | 0.001667 |
| zip.test | RUN | 0.349084 | 0.837304 | 1.072258 | 0.001678 | 0.001710 | 0.001694 |
| zip2.test | RUN | 0.350385 | 0.814157 | 1.011277 | 0.001686 | 0.001757 | 0.001543 |
| zip_ignore.test | RUN | 0.262670 | 0.547424 | 0.678313 | 0.001759 | 0.001488 | 0.001453 |
| flatten.test | RUN | 0.240245 | 0.654287 | 0.689279 | 0.001445 | 0.001852 | 0.001747 |
| ticket-5490.test | COMPILE | 0.127178 | 0.278253 | 0.295041 | — | — | — |
| as_deque.test | RUN | 0.247124 | 0.607044 | 0.753799 | 0.001996 | 0.001602 | 0.001646 |
| as_list.test | RUN | 0.272773 | 0.754075 | 0.790752 | 0.001457 | 0.001560 | 0.001514 |
| as_map.test | RUN | 0.271540 | 0.738129 | 0.817907 | 0.001634 | 0.001888 | 0.001706 |
| as_map_assoc.test | RUN | 0.280118 | 0.698988 | 0.782314 | 0.001882 | 0.001840 | 0.001632 |
| as_set.test | RUN | 0.328465 | 0.848949 | 0.918143 | 0.001760 | 0.001239 | 0.001541 |
| as_vector.test | RUN | 0.284658 | 0.749090 | 0.833190 | 0.001778 | 0.001176 | 0.001315 |
| boost_tuple.test | RUN | 0.286280 | 0.741418 | 0.811129 | 0.001520 | 0.001377 | 0.001671 |
| boost_tuple_iterator.test | RUN | 0.204251 | 0.444213 | 0.495209 | 0.001400 | 0.001591 | 0.001560 |
| cons.test | RUN | 0.357312 | 0.848116 | 0.969869 | 0.001983 | 0.001732 | 0.001786 |
| convert_boost_tuple.test | RUN | 0.224809 | 0.638670 | 0.636820 | 0.001766 | 0.001585 | 0.001482 |
| convert_deque.test | RUN | 0.222725 | 0.635224 | 0.635041 | 0.001592 | 0.001215 | 0.001414 |
| convert_list.test | RUN | 0.225173 | 0.644500 | 0.637954 | 0.001518 | 0.001517 | 0.001621 |
| convert_std_pair.test | RUN | 0.242104 | 0.632597 | 0.669599 | 0.001628 | 0.001538 | 0.001422 |
| convert_std_tuple.test | RUN | 0.232817 | 0.608463 | 0.637656 | 0.001735 | 0.001540 | 0.001612 |
| convert_vector.test | RUN | 0.231878 | 0.619240 | 0.630375 | 0.001433 | 0.001468 | 0.001419 |
| filter_view.test | RUN | 0.284575 | 0.665681 | 0.757189 | 0.001884 | 0.001725 | 0.001770 |
| hash.test | RUN | 0.276052 | 0.582838 | 0.723357 | 0.001549 | 0.001622 | 0.001397 |
| io.test | RUN | 0.291492 | 0.841548 | 0.880586 | 0.001848 | 0.001924 | 0.001864 |
| iterator_range.test | RUN | 0.265635 | 0.624213 | 0.726201 | 0.001542 | 0.001744 | 0.001806 |
| joint_view.test | RUN | 0.342222 | 1.045556 | 1.095843 | 0.001918 | 0.001446 | 0.001786 |
| list_comparison.test | RUN | 0.200224 | 0.420691 | 0.519549 | 0.001832 | 0.001504 | 0.001651 |
| list_construction.test | RUN | 0.189800 | 0.414387 | 0.518269 | 0.001608 | 0.001683 | 0.001814 |
| list_copy.test | RUN | 0.283751 | 0.757863 | 0.893421 | 0.001820 | 0.001605 | 0.001538 |
| list_iterator.test | RUN | 0.192747 | 0.419870 | 0.487404 | 0.002087 | 0.001480 | 0.001656 |
| list_hash.test | RUN | 0.269556 | 0.809078 | 0.709580 | 0.001404 | 0.001830 | 0.001386 |
| list_make.test | RUN | 0.207846 | 0.468480 | 0.557074 | 0.001843 | 0.001574 | 0.001372 |
| list_misc.test | RUN | 0.265056 | 0.582773 | 0.676658 | 0.001623 | 0.001918 | 0.001525 |
| list_mutate.test | RUN | 0.181272 | 0.373681 | 0.455199 | 0.001528 | 0.001795 | 0.001567 |
| list_nest.test | RUN | 0.338307 | 1.145991 | 1.241060 | 0.001682 | 0.001607 | 0.001417 |
| list_tie.test | RUN | 0.193116 | 0.488593 | 0.512848 | 0.001760 | 0.001864 | 0.001725 |
| list_value_at.test | RUN | 0.189146 | 0.478134 | 0.468106 | 0.001484 | 0.001678 | 0.001614 |
| deque_comparison.test | RUN | 0.191565 | 0.430765 | 0.501487 | 0.001446 | 0.001429 | 0.001718 |
| deque_construction.test | RUN | 0.196002 | 0.428665 | 0.540131 | 0.001402 | 0.001846 | 0.001468 |
| deque_copy.test | RUN | 0.276349 | 0.729037 | 0.787772 | 0.001824 | 0.001737 | 0.001663 |
| deque_iterator.test | RUN | 0.190141 | 0.442425 | 0.504606 | 0.001784 | 0.001642 | 0.001634 |
| deque_hash.test | RUN | 0.267185 | 0.814118 | 0.698758 | 0.001493 | 0.001869 | 0.001537 |
| deque_is_constructible.test | COMPILE | 0.103237 | 0.198315 | 0.230368 | — | — | — |
| deque_make.test | RUN | 0.195343 | 0.459066 | 0.522333 | 0.001790 | 0.001792 | 0.001724 |
| deque_misc.test | RUN | 0.246011 | 0.566286 | 0.643292 | 0.001521 | 0.001636 | 0.001631 |
| deque_move.test | RUN | 0.195901 | 0.483246 | 0.510731 | 0.001370 | 0.001628 | 0.001385 |
| deque_mutate.test | RUN | 0.175728 | 0.385451 | 0.436622 | 0.001602 | 0.001950 | 0.001624 |
| deque_nest.test | RUN | 0.524571 | 1.739807 | 2.071445 | 0.001861 | 0.001673 | 0.001878 |
| deque_tie.test | RUN | 0.182298 | 0.392117 | 0.510694 | 0.001455 | 0.001334 | 0.001474 |
| deque_value_at.test | RUN | 0.179273 | 0.386348 | 0.467319 | 0.001675 | 0.001415 | 0.001535 |
| front_extended_deque.test | RUN | 0.249958 | 0.606678 | 0.697345 | 0.001896 | 0.001838 | 0.001784 |
| back_extended_deque.test | RUN | 0.268932 | 0.610778 | 0.721758 | 0.001459 | 0.001766 | 0.001823 |
| make_list.test | RUN | 0.217951 | 0.494217 | 0.546732 | 0.001687 | 0.001575 | 0.001780 |
| make_vector.test | RUN | 0.206498 | 0.504560 | 0.541256 | 0.001653 | 0.001949 | 0.001384 |
| map.test | RUN | 0.283075 | 0.794107 | 0.804646 | 0.001960 | 0.001924 | 0.001694 |
| map_comparison.test | RUN | 0.211507 | 0.524219 | 0.539504 | 0.001652 | 0.001630 | 0.001664 |
| map_construction.test | RUN | 0.209531 | 0.468814 | 0.539003 | 0.001620 | 0.001789 | 0.001756 |
| map_copy.test | RUN | 0.249609 | 0.616623 | 0.645854 | 0.001682 | 0.001907 | 0.001677 |
| map_misc.test | RUN | 0.254327 | 0.584287 | 0.640855 | 0.001869 | 0.001491 | 0.001710 |
| map_move.test | RUN | 0.202595 | 0.493293 | 0.534012 | 0.001585 | 0.001426 | 0.001527 |
| map_mutate.test | RUN | 0.185142 | 0.354795 | 0.459350 | 0.001964 | 0.001464 | 0.001468 |
| map_tie.test | RUN | 0.197547 | 0.376949 | 0.447081 | 0.001836 | 0.001582 | 0.001690 |
| nil.test | RUN | 0.155196 | 0.268994 | 0.330692 | 0.001843 | 0.001756 | 0.001735 |
| nview.test | RUN | 0.274641 | 0.557727 | 0.667420 | 0.001974 | 0.001760 | 0.001813 |
| reverse_view.test | RUN | 0.356731 | 0.920322 | 1.009963 | 0.001859 | 0.001822 | 0.001734 |
| segmented_iterator_range.test | RUN | 0.398749 | 1.109880 | 1.243120 | 0.001828 | 0.001892 | 0.001550 |
| set.test | RUN | 0.252096 | 0.618889 | 0.707093 | 0.001746 | 0.001837 | 0.001815 |
| single_view.test | RUN | 0.230378 | 0.585491 | 0.649478 | 0.002008 | 0.001887 | 0.001516 |
| std_pair.test | RUN | 0.286101 | 0.756229 | 0.840436 | 0.002058 | 0.001896 | 0.001722 |
| boost_array.test | RUN | 0.239122 | 0.498852 | 0.645454 | 0.001576 | 0.001859 | 0.001447 |
| array.test | RUN | 0.240551 | 0.515154 | 0.614660 | 0.001799 | 0.001725 | 0.001511 |
| std_array.test | RUN | 0.234631 | 0.508522 | 0.616080 | 0.001790 | 0.001738 | 0.001762 |
| tuple_comparison.test | RUN | 0.218268 | 0.481186 | 0.564230 | 0.001883 | 0.001680 | 0.001534 |
| tuple_construction.test | RUN | 0.218505 | 0.477854 | 0.558575 | 0.001562 | 0.001746 | 0.001692 |
| tuple_conversion.test | RUN | 0.466611 | 1.482045 | 2.001815 | 0.001696 | 0.001763 | 0.001344 |
| tuple_copy.test | RUN | 0.317776 | 0.871092 | 1.033386 | 0.001640 | 0.001702 | 0.001472 |
| tuple_element.test | RUN | 0.209470 | 0.445671 | 0.569442 | 0.001680 | 0.001842 | 0.001626 |
| tuple_make.test | RUN | 0.227246 | 0.539311 | 0.606759 | 0.001972 | 0.001860 | 0.001527 |
| tuple_misc.test | RUN | 0.281630 | 0.596173 | 0.717451 | 0.001597 | 0.001680 | 0.001380 |
| tuple_mutate.test | RUN | 0.201882 | 0.406777 | 0.500952 | 0.001758 | 0.001425 | 0.001581 |
| tuple_nest.test | RUN | 0.767308 | 2.995792 | 3.739474 | 0.001580 | 0.001519 | 0.001788 |
| tuple_hash.test | RUN | 0.279909 | 0.850205 | 0.791152 | 0.001872 | 0.001780 | 0.001942 |
| tuple_tie.test | RUN | 0.212092 | 0.439865 | 0.557550 | 0.001350 | 0.001695 | 0.001820 |
| tuple_traits__maybe_variadic.test | RUN | 0.220169 | 0.530257 | 0.578851 | 0.001722 | 0.001591 | 0.001465 |
| tuple_traits__no_variadic.test | RUN | 0.250223 | 0.542626 | 0.644421 | 0.001883 | 0.001814 | 0.001767 |
| transform_view.test | RUN | 0.342917 | 0.931926 | 1.035164 | 0.001700 | 0.001624 | 0.001780 |
| identity_view.test | RUN | 0.312342 | 0.866202 | 0.950670 | 0.001532 | 0.001570 | 0.001536 |
| vector_comparison.test | RUN | 0.201452 | 0.474213 | 0.542431 | 0.001908 | 0.001666 | 0.001770 |
| vector_construction.test | RUN | 0.208635 | 0.428757 | 0.589626 | 0.002016 | 0.001843 | 0.001824 |
| vector_conversion.test | RUN | 0.528264 | 1.903283 | 2.482836 | 0.001871 | 0.001676 | 0.001811 |
| vector_copy.test | RUN | 0.299483 | 0.816166 | 1.004577 | 0.001522 | 0.001816 | 0.001759 |
| vector_iterator.test | RUN | 0.198993 | 0.448833 | 0.505222 | 0.001683 | 0.001681 | 0.001492 |
| vector_make.test | RUN | 0.204483 | 0.477110 | 0.553987 | 0.001448 | 0.001826 | 0.001823 |
| vector_misc.test | RUN | 0.261142 | 0.562059 | 0.676733 | 0.001660 | 0.001584 | 0.001648 |
| vector_move.test | RUN | 0.201289 | 0.473957 | 0.544272 | 0.001531 | 0.001630 | 0.001810 |
| vector_mutate.test | RUN | 0.180585 | 0.402325 | 0.461001 | 0.001866 | 0.001491 | 0.001706 |
| vector_n.test | RUN | 0.225124 | 0.479771 | 0.665826 | 0.001968 | 0.001830 | 0.001968 |
| vector_nest.test | RUN | 0.765349 | 3.172130 | 3.839994 | 0.001821 | 0.001611 | 0.001660 |
| vector_hash.test | RUN | 0.266031 | 0.813109 | 0.717287 | 0.001536 | 0.001810 | 0.001741 |
| vector_tie.test | RUN | 0.193249 | 0.419798 | 0.549067 | 0.001772 | 0.001716 | 0.001725 |
| vector_traits__maybe_variadic.test | RUN | 0.205970 | 0.498020 | 0.537701 | 0.001855 | 0.001868 | 0.001777 |
| vector_traits__no_variadic.test | RUN | 0.216585 | 0.524442 | 0.602547 | 0.001558 | 0.001696 | 0.001751 |
| vector_value_at.test | RUN | 0.182503 | 0.393926 | 0.483095 | 0.001580 | 0.001776 | 0.001750 |
| zip_view.test | RUN | 0.370642 | 0.928341 | 1.308397 | 0.001736 | 0.001439 | 0.001826 |
| zip_view2.test | RUN | 0.295151 | 0.765990 | 0.980631 | 0.001469 | 0.001758 | 0.001678 |
| zip_view_ignore.test | RUN | 0.274664 | 0.670293 | 0.871703 | 0.001794 | 0.001920 | 0.001189 |
| repetitive_view.test | RUN | 0.499463 | 1.259071 | 1.713001 | 0.001778 | 0.001874 | 0.001600 |
| deduce_sequence.test | RUN | 0.243116 | 0.514055 | 0.672644 | 0.001788 | 0.001854 | 0.001698 |
| adapt_adt_named.test | RUN | 0.275531 | 0.751291 | 0.881722 | 0.001640 | 0.001860 | 0.001917 |
| adapt_adt_named_empty.test | RUN | 0.240699 | 0.599767 | 0.705711 | 0.001652 | 0.001763 | 0.001883 |
| adapt_adt.test | RUN | 0.314980 | 1.022183 | 0.994700 | 0.001563 | 0.001889 | 0.001900 |
| adapt_adt_empty.test | RUN | 0.241823 | 0.622836 | 0.699253 | 0.001494 | 0.002019 | 0.001666 |
| adapt_assoc_adt_named.test | RUN | 0.308768 | 0.824386 | 0.951118 | 0.001544 | 0.001920 | 0.001755 |
| adapt_assoc_adt_named_empty.test | RUN | 0.244323 | 0.611327 | 0.728739 | 0.001816 | 0.001852 | 0.001795 |
| adapt_assoc_adt.test | RUN | 0.317561 | 0.832320 | 0.951851 | 0.001823 | 0.001774 | 0.001894 |
| adapt_assoc_adt_empty.test | RUN | 0.244447 | 0.613084 | 0.716930 | 0.001719 | 0.001646 | 0.001788 |
| adapt_assoc_struct_named.test | RUN | 0.309871 | 0.782064 | 0.904718 | 0.001723 | 0.001585 | 0.001609 |
| adapt_assoc_struct_named_empty.test | RUN | 0.245931 | 0.609406 | 0.693396 | 0.001706 | 0.001876 | 0.001652 |
| adapt_assoc_struct.test | RUN | 0.281624 | 0.730864 | 0.840955 | 0.001835 | 0.002494 | 0.001880 |
| adapt_assoc_struct_empty.test | RUN | 0.245149 | 0.599515 | 0.704263 | 0.001790 | 0.001672 | 0.001784 |
| adapt_assoc_tpl_adt.test | RUN | 0.331442 | 0.861661 | 0.996127 | 0.001928 | 0.001833 | 0.001506 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.250713 | 0.623881 | 0.686699 | 0.001786 | 0.001920 | 0.001862 |
| adapt_assoc_tpl_struct.test | RUN | 0.275195 | 0.738746 | 0.856480 | 0.001835 | 0.001577 | 0.001808 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.242671 | 0.616267 | 0.693811 | 0.002080 | 0.001724 | 0.001528 |
| adapt_struct_named.test | RUN | 0.276442 | 0.760082 | 0.863371 | 0.001876 | 0.001678 | 0.001786 |
| adapt_struct_named_empty.test | RUN | 0.261756 | 0.589719 | 0.711135 | 0.001504 | 0.001536 | 0.001914 |
| adapt_struct.test | RUN | 0.293877 | 0.794088 | 0.967712 | 0.001648 | 0.001820 | 0.001950 |
| adapt_struct_empty.test | RUN | 0.236524 | 0.578422 | 0.718777 | 0.001762 | 0.001702 | 0.001562 |
| adapt_tpl_adt.test | RUN | 0.305828 | 0.918800 | 1.033871 | 0.001587 | 0.001685 | 0.001898 |
| adapt_tpl_adt_empty.test | RUN | 0.240825 | 0.565987 | 0.719659 | 0.001882 | 0.001601 | 0.002016 |
| adapt_tpl_struct.test | RUN | 0.238548 | 0.662048 | 0.816428 | 0.001606 | 0.001447 | 0.001710 |
| adapt_tpl_struct_empty.test | RUN | 0.231375 | 0.564267 | 0.701011 | 0.001483 | 0.001684 | 0.001271 |
| adt_attribute_proxy.test | RUN | 0.268402 | 0.568448 | 0.752029 | 0.001626 | 0.001750 | 0.001479 |
| define_struct.test | RUN | 0.324651 | 0.795591 | 0.977417 | 0.001852 | 0.001450 | 0.001858 |
| define_struct_empty.test | RUN | 0.280767 | 0.647014 | 0.809965 | 0.001869 | 0.001738 | 0.001634 |
| define_struct_move.test | RUN | 0.182268 | 0.356114 | 0.471497 | 0.001822 | 0.001750 | 0.001835 |
| define_struct_inline.test | RUN | 0.339380 | 0.975525 | 1.102296 | 0.001976 | 0.001771 | 0.001945 |
| define_struct_inline_empty.test | RUN | 0.278978 | 0.698109 | 0.820132 | 0.001674 | 0.001814 | 0.001601 |
| define_struct_inline_move.test | RUN | 0.188845 | 0.376995 | 0.499018 | 0.001509 | 0.001766 | 0.001908 |
| define_assoc_struct.test | RUN | 0.324691 | 0.796690 | 0.948226 | 0.001836 | 0.001808 | 0.001760 |
| define_assoc_struct_empty.test | RUN | 0.284395 | 0.670175 | 0.780320 | 0.001605 | 0.001785 | 0.001870 |
| define_assoc_struct_move.test | RUN | 0.178857 | 0.382574 | 0.486450 | 0.001594 | 0.001762 | 0.001772 |
| define_tpl_struct.test | RUN | 0.315513 | 0.778653 | 0.910052 | 0.001851 | 0.001811 | 0.001863 |
| define_tpl_struct_empty.test | RUN | 0.290625 | 0.670245 | 0.797603 | 0.001789 | 0.001397 | 0.001812 |
| define_tpl_struct_move.test | RUN | 0.184975 | 0.366128 | 0.470008 | 0.001849 | 0.001527 | 0.001677 |
| define_tpl_struct_inline.test | RUN | 0.319767 | 0.925790 | 0.996733 | 0.001907 | 0.002090 | 0.001610 |
| define_tpl_struct_inline_empty.test | RUN | 0.281839 | 0.701513 | 0.758535 | 0.001498 | 0.001540 | 0.001843 |
| define_tpl_struct_inline_move.test | RUN | 0.191029 | 0.379400 | 0.477950 | 0.001916 | 0.001664 | 0.001634 |
| define_assoc_tpl_struct.test | RUN | 0.316177 | 0.801519 | 0.917476 | 0.001685 | 0.001834 | 0.001797 |
| define_assoc_tpl_struct_empty.test | RUN | 0.285330 | 0.661511 | 0.785775 | 0.001578 | 0.001545 | 0.001401 |
| define_assoc_tpl_struct_move.test | RUN | 0.186391 | 0.374437 | 0.461598 | 0.001768 | 0.001470 | 0.001854 |
| std_tuple.test | RUN | 0.200339 | 0.425009 | 0.530677 | 0.001690 | 0.001876 | 0.001676 |
| std_tuple_iterator.test | RUN | 0.193954 | 0.449533 | 0.521987 | 0.001774 | 0.001760 | 0.001856 |
| ref_vector.test | RUN | 0.223036 | 0.442057 | 0.561996 | 0.001878 | 0.001670 | 0.001842 |
| flatten_view.test | RUN | 0.243960 | 0.554624 | 0.713945 | 0.001607 | 0.001524 | 0.001923 |
| github-159.test | COMPILE | 0.101346 | 0.205196 | 0.263367 | — | — | — |
| github-176.test | RUN | 0.216891 | 0.507387 | 0.580396 | 0.001752 | 0.001647 | 0.001760 |
| size.test | COMPILE | 0.187207 | 0.345539 | 0.455450 | — | — | — |
| fused.test | RUN | 0.249801 | 0.520739 | 0.668389 | 0.001430 | 0.001766 | 0.001617 |
| fused_function_object.test | RUN | 0.190982 | 0.406698 | 0.493571 | 0.001739 | 0.001750 | 0.001721 |
| fused_procedure.test | RUN | 0.244844 | 0.500417 | 0.618017 | 0.001833 | 0.001624 | 0.001600 |
| unfused.test | RUN | 0.195140 | 0.431073 | 0.509056 | 0.001824 | 0.001724 | 0.001758 |
| unfused_typed.test | RUN | 0.195550 | 0.448723 | 0.531061 | 0.001842 | 0.001766 | 0.001920 |
| make_fused.test | RUN | 0.249954 | 0.543968 | 0.645374 | 0.001514 | 0.001556 | 0.001851 |
| make_fused_function_object.test | RUN | 0.193674 | 0.397960 | 0.510952 | 0.002252 | 0.001798 | 0.001818 |
| make_fused_procedure.test | RUN | 0.251563 | 0.524278 | 0.647293 | 0.001794 | 0.001699 | 0.001828 |
| make_unfused.test | RUN | 0.195411 | 0.403920 | 0.522905 | 0.001885 | 0.001797 | 0.001833 |
| invoke.test | RUN | 0.503466 | 1.426088 | 1.803368 | 0.001300 | 0.001554 | 0.001537 |
| invoke_function_object.test | RUN | 0.242100 | 0.514175 | 0.662302 | 0.001830 | 0.001662 | 0.001850 |
| invoke_procedure.test | RUN | 0.397799 | 1.083492 | 1.353972 | 0.001321 | 0.001448 | 0.001853 |
| swap.test | RUN | 0.289476 | 0.641705 | 0.865291 | 0.001512 | 0.001774 | 0.001776 |
| is_sequence.test | COMPILE | 0.050573 | 0.096024 | 0.111285 | — | — | — |
| is_view.test | COMPILE | 0.047631 | 0.099301 | 0.111654 | — | — | — |
| pair_deque.test | COMPILE | 0.101895 | 0.209148 | 0.291137 | — | — | — |
| pair_list.test | COMPILE | 0.101473 | 0.207533 | 0.254637 | — | — | — |
| pair_map.test | COMPILE | 0.104430 | 0.219952 | 0.259643 | — | — | — |
| pair_set.test | COMPILE | 0.104043 | 0.214295 | 0.254413 | — | — | — |
| pair_vector.test | COMPILE | 0.105148 | 0.207060 | 0.254230 | — | — | — |
| pair_nest.test | COMPILE | 0.044918 | 0.089727 | 0.107662 | — | — | — |
| index_sequence.test | COMPILE | 0.038978 | 0.063058 | 0.079690 | — | — | — |
| and.test | COMPILE | 0.029398 | 0.048863 | 0.062397 | — | — | — |
| tag_of.test | COMPILE | 0.048870 | 0.093710 | 0.106662 | — | — | — |
| unused.test | COMPILE | 0.027160 | 0.062451 | 0.068915 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.042833 | 0.080607 | 0.086196 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.040685 | 0.086107 | 0.097637 | — | — | — |
| quick.test | RUN | 0.142498 | 0.283589 | 0.328930 | 0.000620 | 0.001182 | 0.001344 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.940×† | 0.881×, 0.999× | 0.995× |
| clang | 0.982× | 0.997×, 0.968× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000973s | 0.000971s | 0.000961s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000955s | 0.000956s | 0.000952s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000953s | 0.000959s | 0.000942s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000958s | 0.000955s | 0.000917s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000953s | 0.000940s | 0.000923s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000960s | 0.000942s | 0.000923s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000954s | 0.000929s | 0.000934s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000932s | 0.000953s | 0.000929s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000942s | 0.000960s | 0.000934s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000947s | 0.000960s | 0.000921s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000959s | 0.000959s | 0.000942s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000948s | 0.001003s | 0.000920s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000974s | 0.000974s | 0.000957s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000955s | 0.000954s | 0.000932s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000972s | 0.001007s | 0.000964s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000942s | 0.000989s | 0.000940s | byte equality observed |
| adapt_struct.test | 10 | 0.000952s | 0.000965s | 0.000940s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000958s | 0.000962s | 0.000928s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000961s | 0.000946s | 0.000939s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000947s | 0.000944s | 0.000936s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000959s | 0.000981s | 0.000945s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000944s | 0.000953s | 0.000929s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000951s | 0.000933s | 0.000935s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000935s | 0.000943s | 0.000937s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000953s | 0.000945s | 0.000908s | byte equality observed |
| all.test | 10 | 0.000941s | 0.000951s | 0.000895s | byte equality observed |
| any.test | 10 | 0.000932s | 0.000945s | 0.000909s | byte equality observed |
| array.test | 10 | 0.000930s | 0.000947s | 0.000915s | byte equality observed |
| as_deque.test | 10 | 0.000922s | 0.000925s | 0.000888s | byte equality observed |
| as_list.test | 10 | 0.000979s | 0.000956s | 0.000932s | byte equality observed |
| as_map.test | 10 | 0.000956s | 0.000950s | 0.000936s | byte equality observed |
| as_map_assoc.test | 10 | 0.000952s | 0.000959s | 0.000915s | byte equality observed |
| as_set.test | 10 | 0.000944s | 0.000973s | 0.000921s | byte equality observed |
| as_vector.test | 10 | 0.000939s | 0.000979s | 0.000968s | byte equality observed |
| back_extended_deque.test | 10 | 0.000928s | 0.000929s | 0.000886s | byte equality observed |
| boost_array.test | 10 | 0.000929s | 0.000933s | 0.000902s | byte equality observed |
| boost_tuple.test | 10 | 0.000970s | 0.000962s | 0.000939s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000922s | 0.000947s | 0.000901s | byte equality observed |
| clear.test | 10 | 0.000948s | 0.000965s | 0.000924s | byte equality observed |
| cons.test | 10 | 0.000977s | 0.000976s | 0.000939s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000941s | 0.000926s | 0.000900s | byte equality observed |
| convert_deque.test | 10 | 0.000959s | 0.000950s | 0.000920s | byte equality observed |
| convert_list.test | 10 | 0.000931s | 0.000943s | 0.000906s | byte equality observed |
| convert_std_pair.test | 10 | 0.000941s | 0.000927s | 0.000898s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000941s | 0.000937s | 0.000907s | byte equality observed |
| convert_vector.test | 10 | 0.000933s | 0.000926s | 0.000905s | byte equality observed |
| copy.test | 10 | 0.000929s | 0.000923s | 0.000907s | byte equality observed |
| count.test | 10 | 0.000952s | 0.000922s | 0.000902s | byte equality observed |
| count_if.test | 10 | 0.000934s | 0.000921s | 0.000914s | byte equality observed |
| deduce_sequence.test | 10 | 0.000928s | 0.000923s | 0.000928s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000961s | 0.000962s | 0.000917s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000946s | 0.000974s | 0.000944s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000933s | 0.000941s | 0.000900s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000958s | 0.000952s | 0.000911s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000962s | 0.000951s | 0.000918s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000932s | 0.000928s | 0.000919s | byte equality observed |
| define_struct.test | 10 | 0.000955s | 0.000969s | 0.000927s | byte equality observed |
| define_struct_empty.test | 10 | 0.000963s | 0.000956s | 0.000912s | byte equality observed |
| define_struct_inline.test | 10 | 0.000964s | 0.000978s | 0.000925s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000952s | 0.000943s | 0.000910s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000922s | 0.000942s | 0.000890s | byte equality observed |
| define_struct_move.test | 10 | 0.000913s | 0.000942s | 0.000901s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000975s | 0.000975s | 0.000935s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000945s | 0.000963s | 0.000950s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000956s | 0.000966s | 0.000961s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000926s | 0.000971s | 0.000954s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000936s | 0.000939s | 0.000911s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000933s | 0.000926s | 0.000923s | byte equality observed |
| deque_comparison.test | 10 | 0.000934s | 0.000943s | 0.000897s | byte equality observed |
| deque_construction.test | 10 | 0.000935s | 0.000922s | 0.000903s | byte equality observed |
| deque_copy.test | 10 | 0.000933s | 0.000939s | 0.000908s | byte equality observed |
| deque_hash.test | 9 | 0.000933s | 0.000976s | 0.000896s | byte equality observed |
| deque_iterator.test | 10 | 0.000944s | 0.000944s | 0.000917s | byte equality observed |
| deque_make.test | 10 | 0.000943s | 0.000996s | 0.000902s | byte equality observed |
| deque_misc.test | 10 | 0.000948s | 0.000985s | 0.000917s | byte equality observed |
| deque_move.test | 10 | 0.000951s | 0.000963s | 0.000917s | byte equality observed |
| deque_mutate.test | 10 | 0.000959s | 0.000948s | 0.000904s | byte equality observed |
| deque_nest.test | 10 | 0.000933s | 0.000941s | 0.000920s | byte equality observed |
| deque_tie.test | 10 | 0.000928s | 0.000958s | 0.000901s | byte equality observed |
| deque_value_at.test | 10 | 0.000921s | 0.000947s | 0.000944s | byte equality observed |
| erase.test | 10 | 0.000958s | 0.000967s | 0.000927s | byte equality observed |
| erase_key.test | 10 | 0.000971s | 0.000964s | 0.000940s | byte equality observed |
| filter.test | 10 | 0.000949s | 0.000956s | 0.000913s | byte equality observed |
| filter_if.test | 10 | 0.000964s | 0.000969s | 0.000928s | byte equality observed |
| filter_view.test | 10 | 0.000966s | 0.000968s | 0.000921s | byte equality observed |
| find.test | 10 | 0.000974s | 0.000960s | 0.000925s | byte equality observed |
| find_if.test | 10 | 0.000962s | 0.000955s | 0.000921s | byte equality observed |
| flatten.test | 10 | 0.000956s | 0.000953s | 0.000940s | byte equality observed |
| flatten_view.test | 10 | 0.000965s | 0.000945s | 0.000902s | byte equality observed |
| fold.test | 10 | 0.000947s | 0.000982s | 0.000910s | byte equality observed |
| for_each.test | 10 | 0.000976s | 0.000959s | 0.000922s | byte equality observed |
| front_extended_deque.test | 10 | 0.000925s | 0.000955s | 0.000905s | byte equality observed |
| fused.test | 10 | 0.000910s | 0.000945s | 0.000935s | byte equality observed |
| fused_function_object.test | 10 | 0.000940s | 0.000955s | 0.000922s | byte equality observed |
| fused_procedure.test | 10 | 0.000940s | 0.000945s | 0.000911s | byte equality observed |
| github-176.test | 10 | 0.000944s | 0.000955s | 0.000904s | byte equality observed |
| hash.test | 10 | 0.000944s | 0.000927s | 0.000898s | byte equality observed |
| identity_view.test | 10 | 0.000955s | 0.000971s | 0.000923s | byte equality observed |
| insert.test | 10 | 0.000979s | 0.000987s | 0.000930s | byte equality observed |
| insert_range.test | 10 | 0.000971s | 0.000991s | 0.000935s | byte equality observed |
| invoke.test | 10 | 0.000926s | 0.000960s | 0.000930s | byte equality observed |
| invoke_function_object.test | 10 | 0.000969s | 0.000932s | 0.000923s | byte equality observed |
| invoke_procedure.test | 10 | 0.000915s | 0.000954s | 0.000917s | byte equality observed |
| io.test | 6 | 0.001079s | 0.001098s | 0.001043s | byte equality observed |
| iter_fold.test | 10 | 0.000973s | 0.000958s | 0.000915s | byte equality observed |
| iterator_range.test | 10 | 0.000968s | 0.001003s | 0.000936s | byte equality observed |
| join.test | 10 | 0.000938s | 0.000952s | 0.000902s | byte equality observed |
| joint_view.test | 10 | 0.000982s | 0.001002s | 0.000957s | byte equality observed |
| list_comparison.test | 10 | 0.000942s | 0.000943s | 0.000916s | byte equality observed |
| list_construction.test | 10 | 0.000946s | 0.000914s | 0.000896s | byte equality observed |
| list_copy.test | 10 | 0.000939s | 0.000919s | 0.000922s | byte equality observed |
| list_hash.test | 10 | 0.000915s | 0.000947s | 0.000914s | byte equality observed |
| list_iterator.test | 10 | 0.000937s | 0.000920s | 0.000943s | byte equality observed |
| list_make.test | 10 | 0.000917s | 0.000943s | 0.000908s | byte equality observed |
| list_misc.test | 10 | 0.000938s | 0.000937s | 0.000936s | byte equality observed |
| list_mutate.test | 10 | 0.000920s | 0.000960s | 0.000899s | byte equality observed |
| list_nest.test | 10 | 0.000931s | 0.000940s | 0.000921s | byte equality observed |
| list_tie.test | 10 | 0.000936s | 0.000918s | 0.000918s | byte equality observed |
| list_value_at.test | 10 | 0.000940s | 0.000913s | 0.000896s | byte equality observed |
| make_fused.test | 10 | 0.000940s | 0.000910s | 0.000901s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000925s | 0.000918s | 0.000912s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000922s | 0.000925s | 0.000885s | byte equality observed |
| make_list.test | 10 | 0.000945s | 0.000922s | 0.000899s | byte equality observed |
| make_unfused.test | 10 | 0.000917s | 0.000935s | 0.000910s | byte equality observed |
| make_vector.test | 10 | 0.000929s | 0.000934s | 0.000916s | byte equality observed |
| map.test | 10 | 0.000977s | 0.000968s | 0.000933s | byte equality observed |
| map_comparison.test | 10 | 0.000919s | 0.000933s | 0.000909s | byte equality observed |
| map_construction.test | 10 | 0.000928s | 0.000922s | 0.000896s | byte equality observed |
| map_copy.test | 10 | 0.000941s | 0.000937s | 0.000923s | byte equality observed |
| map_misc.test | 10 | 0.000932s | 0.000942s | 0.000894s | byte equality observed |
| map_move.test | 10 | 0.000966s | 0.000951s | 0.000911s | byte equality observed |
| map_mutate.test | 10 | 0.000924s | 0.000932s | 0.000914s | byte equality observed |
| map_tie.test | 10 | 0.000936s | 0.000919s | 0.000903s | byte equality observed |
| move.test | 10 | 0.000943s | 0.000915s | 0.000913s | byte equality observed |
| nil.test | 10 | 0.000941s | 0.000901s | 0.000916s | byte equality observed |
| none.test | 10 | 0.000927s | 0.000973s | 0.000900s | byte equality observed |
| nview.test | 10 | 0.000957s | 0.000936s | 0.000890s | byte equality observed |
| pop_back.test | 10 | 0.000971s | 0.000952s | 0.000941s | byte equality observed |
| pop_front.test | 10 | 0.000970s | 0.000952s | 0.000936s | byte equality observed |
| push_back.test | 10 | 0.000965s | 0.000947s | 0.000946s | byte equality observed |
| push_front.test | 10 | 0.000987s | 0.000942s | 0.000933s | byte equality observed |
| quick.test | 10 | 0.000440s | 0.000913s | 0.000870s | byte equality observed |
| ref_vector.test | 10 | 0.000955s | 0.000950s | 0.000895s | byte equality observed |
| remove.test | 10 | 0.000979s | 0.000957s | 0.000944s | byte equality observed |
| remove_if.test | 10 | 0.000964s | 0.000971s | 0.000927s | byte equality observed |
| repetitive_view.test | 10 | 0.000946s | 0.000915s | 0.000901s | byte equality observed |
| replace.test | 10 | 0.000968s | 0.000972s | 0.000921s | byte equality observed |
| replace_if.test | 10 | 0.000975s | 0.001007s | 0.000942s | byte equality observed |
| reverse.test | 10 | 0.000977s | 0.001004s | 0.000930s | byte equality observed |
| reverse_fold.test | 10 | 0.000962s | 0.000967s | 0.000936s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000985s | 0.000954s | 0.000932s | byte equality observed |
| reverse_view.test | 10 | 0.000981s | 0.000951s | 0.000940s | byte equality observed |
| segmented_find.test | 10 | 0.000933s | 0.000926s | 0.000887s | byte equality observed |
| segmented_find_if.test | 10 | 0.000930s | 0.000917s | 0.000924s | byte equality observed |
| segmented_fold.test | 10 | 0.000975s | 0.000949s | 0.000944s | byte equality observed |
| segmented_for_each.test | 10 | 0.000978s | 0.000961s | 0.000937s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000979s | 0.000967s | 0.000952s | byte equality observed |
| set.test | 10 | 0.000968s | 0.000954s | 0.000941s | byte equality observed |
| single_view.test | 10 | 0.000967s | 0.000969s | 0.000940s | byte equality observed |
| std_array.test | 10 | 0.000926s | 0.000947s | 0.000907s | byte equality observed |
| std_pair.test | 10 | 0.000964s | 0.000973s | 0.000927s | byte equality observed |
| std_tuple.test | 10 | 0.000937s | 0.000931s | 0.000889s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000925s | 0.000921s | 0.000919s | byte equality observed |
| swap.test | 10 | 0.000927s | 0.000946s | 0.000905s | byte equality observed |
| transform.test | 10 | 0.000954s | 0.000961s | 0.000937s | byte equality observed |
| transform_view.test | 10 | 0.000977s | 0.000969s | 0.000976s | byte equality observed |
| tuple_comparison.test | 9 | 0.000936s | 0.000931s | 0.000900s | byte equality observed |
| tuple_construction.test | 10 | 0.000954s | 0.000949s | 0.000936s | byte equality observed |
| tuple_conversion.test | 10 | 0.000935s | 0.000960s | 0.000918s | byte equality observed |
| tuple_copy.test | 10 | 0.000943s | 0.000945s | 0.000911s | byte equality observed |
| tuple_element.test | 10 | 0.000924s | 0.000942s | 0.000929s | byte equality observed |
| tuple_hash.test | 10 | 0.000937s | 0.000963s | 0.000921s | byte equality observed |
| tuple_make.test | 10 | 0.000939s | 0.000971s | 0.000911s | byte equality observed |
| tuple_misc.test | 10 | 0.000933s | 0.000959s | 0.000892s | byte equality observed |
| tuple_mutate.test | 10 | 0.000934s | 0.000988s | 0.000909s | byte equality observed |
| tuple_nest.test | 10 | 0.000951s | 0.000943s | 0.000894s | byte equality observed |
| tuple_tie.test | 10 | 0.000950s | 0.001007s | 0.000900s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000924s | 0.000992s | 0.000896s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000926s | 0.000952s | 0.000911s | byte equality observed |
| unfused.test | 10 | 0.000955s | 0.000942s | 0.000900s | byte equality observed |
| unfused_typed.test | 10 | 0.000925s | 0.000918s | 0.000905s | byte equality observed |
| vector_comparison.test | 10 | 0.000924s | 0.000923s | 0.000922s | byte equality observed |
| vector_construction.test | 10 | 0.000941s | 0.000932s | 0.000909s | byte equality observed |
| vector_conversion.test | 10 | 0.000929s | 0.000936s | 0.000891s | byte equality observed |
| vector_copy.test | 10 | 0.000931s | 0.000922s | 0.000883s | byte equality observed |
| vector_hash.test | 10 | 0.000983s | 0.000929s | 0.000896s | byte equality observed |
| vector_iterator.test | 10 | 0.000966s | 0.000916s | 0.000924s | byte equality observed |
| vector_make.test | 10 | 0.000934s | 0.000922s | 0.000919s | byte equality observed |
| vector_misc.test | 10 | 0.000949s | 0.000918s | 0.000905s | byte equality observed |
| vector_move.test | 10 | 0.000940s | 0.000969s | 0.000924s | byte equality observed |
| vector_mutate.test | 10 | 0.000930s | 0.000951s | 0.000914s | byte equality observed |
| vector_n.test | 10 | 0.000965s | 0.000981s | 0.000924s | byte equality observed |
| vector_nest.test | 10 | 0.000935s | 0.000949s | 0.000917s | byte equality observed |
| vector_tie.test | 10 | 0.000930s | 0.000953s | 0.000896s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000949s | 0.000950s | 0.000919s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000958s | 0.000939s | 0.000892s | byte equality observed |
| vector_value_at.test | 10 | 0.000948s | 0.000925s | 0.000918s | byte equality observed |
| zip.test | 10 | 0.000925s | 0.000914s | 0.000927s | byte equality observed |
| zip2.test | 10 | 0.000939s | 0.000966s | 0.000926s | byte equality observed |
| zip_ignore.test | 10 | 0.000926s | 0.000938s | 0.000892s | byte equality observed |
| zip_view.test | 10 | 0.000937s | 0.000917s | 0.000884s | byte equality observed |
| zip_view2.test | 10 | 0.000931s | 0.000913s | 0.000909s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000918s | 0.000925s | 0.000883s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
