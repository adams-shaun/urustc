# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.262599 | 0.638570 | 0.750446 | 0.001358 | 0.001565 | 0.001464 |
| any.test | RUN | 0.253561 | 0.619725 | 0.695201 | 0.001520 | 0.001416 | 0.001666 |
| clear.test | RUN | 0.184570 | 0.565715 | 0.596844 | 0.001422 | 0.001778 | 0.001599 |
| copy.test | RUN | 0.156575 | 0.419035 | 0.480107 | 0.001508 | 0.001600 | 0.001660 |
| count.test | RUN | 0.179476 | 0.460976 | 0.543019 | 0.001948 | 0.001860 | 0.001737 |
| count_if.test | RUN | 0.169313 | 0.427933 | 0.505491 | 0.001368 | 0.001821 | 0.001419 |
| erase.test | RUN | 0.238605 | 0.770490 | 0.831184 | 0.001690 | 0.001822 | 0.001560 |
| erase_key.test | RUN | 0.241768 | 0.752644 | 0.782855 | 0.001450 | 0.001702 | 0.001732 |
| filter.test | RUN | 0.210251 | 0.639347 | 0.747189 | 0.001560 | 0.002014 | 0.001752 |
| filter_if.test | RUN | 0.243359 | 0.768082 | 0.890426 | 0.001447 | 0.001668 | 0.001950 |
| find.test | RUN | 0.202228 | 0.538912 | 0.658627 | 0.001493 | 0.001889 | 0.001479 |
| find_if.test | RUN | 0.195878 | 0.466401 | 0.623629 | 0.001836 | 0.001754 | 0.001531 |
| fold.test | RUN | 0.223334 | 0.585160 | 0.703672 | 0.001626 | 0.002030 | 0.001802 |
| for_each.test | RUN | 0.197736 | 0.529224 | 0.600117 | 0.001495 | 0.002031 | 0.001793 |
| insert.test | RUN | 0.284237 | 0.975133 | 0.996457 | 0.001687 | 0.001950 | 0.001518 |
| insert_range.test | RUN | 0.287360 | 0.972594 | 0.989739 | 0.001766 | 0.001628 | 0.001826 |
| iter_fold.test | RUN | 0.356304 | 0.926481 | 1.175854 | 0.001606 | 0.001892 | 0.001732 |
| move.test | RUN | 0.170137 | 0.441925 | 0.507543 | 0.001788 | 0.001800 | 0.001684 |
| none.test | RUN | 0.286821 | 0.624278 | 0.724100 | 0.001616 | 0.001981 | 0.001663 |
| pop_back.test | RUN | 0.284804 | 0.849762 | 0.846000 | 0.001962 | 0.001694 | 0.001659 |
| pop_front.test | RUN | 0.238155 | 0.684328 | 0.700305 | 0.001650 | 0.002038 | 0.001549 |
| push_back.test | RUN | 0.284371 | 0.991661 | 0.933928 | 0.001868 | 0.002000 | 0.001824 |
| push_front.test | RUN | 0.244337 | 0.807211 | 0.811624 | 0.001562 | 0.001969 | 0.001547 |
| remove.test | RUN | 0.286458 | 0.892654 | 0.952007 | 0.001620 | 0.001620 | 0.001473 |
| remove_if.test | RUN | 0.253844 | 0.750347 | 0.809543 | 0.001750 | 0.001830 | 0.001638 |
| replace.test | RUN | 0.252661 | 0.769429 | 0.750765 | 0.001859 | 0.001789 | 0.001724 |
| replace_if.test | RUN | 0.253832 | 0.754050 | 0.754073 | 0.001792 | 0.001945 | 0.001830 |
| reverse_fold.test | RUN | 0.407272 | 1.029048 | 1.286846 | 0.001834 | 0.001804 | 0.001573 |
| reverse_iter_fold.test | RUN | 0.416439 | 1.073963 | 1.320414 | 0.001404 | 0.001828 | 0.001840 |
| reverse.test | RUN | 0.244655 | 0.731466 | 0.737487 | 0.001508 | 0.001827 | 0.001447 |
| segmented_for_each.test | RUN | 0.414345 | 1.381484 | 1.527060 | 0.001783 | 0.001624 | 0.001321 |
| segmented_find.test | RUN | 0.254809 | 0.720330 | 0.856901 | 0.001676 | 0.001479 | 0.001442 |
| segmented_find_if.test | RUN | 0.260537 | 0.728951 | 0.864542 | 0.001698 | 0.001630 | 0.001592 |
| segmented_fold.test | RUN | 0.309534 | 0.968757 | 1.107413 | 0.001791 | 0.001814 | 0.001698 |
| transform.test | RUN | 0.250642 | 0.780782 | 0.776753 | 0.001468 | 0.001790 | 0.001703 |
| join.test | RUN | 0.183777 | 0.459487 | 0.542615 | 0.001592 | 0.001648 | 0.001732 |
| zip.test | RUN | 0.304231 | 0.886319 | 1.030283 | 0.001534 | 0.001561 | 0.001530 |
| zip2.test | RUN | 0.295785 | 0.807226 | 0.968563 | 0.001585 | 0.001559 | 0.001504 |
| zip_ignore.test | RUN | 0.226812 | 0.570828 | 0.651872 | 0.001450 | 0.001426 | 0.001391 |
| flatten.test | RUN | 0.210436 | 0.668008 | 0.690146 | 0.001395 | 0.001798 | 0.001674 |
| ticket-5490.test | COMPILE | 0.112128 | 0.273409 | 0.309387 | — | — | — |
| as_deque.test | RUN | 0.218646 | 0.600326 | 0.695339 | 0.001548 | 0.001766 | 0.001284 |
| as_list.test | RUN | 0.238923 | 0.753088 | 0.800162 | 0.001446 | 0.001817 | 0.001600 |
| as_map.test | RUN | 0.236881 | 0.717968 | 0.787874 | 0.001746 | 0.001824 | 0.001593 |
| as_map_assoc.test | RUN | 0.241180 | 0.699585 | 0.741468 | 0.001348 | 0.001739 | 0.001683 |
| as_set.test | RUN | 0.271933 | 0.872864 | 0.938360 | 0.001463 | 0.001764 | 0.001438 |
| as_vector.test | RUN | 0.241389 | 0.769446 | 0.805446 | 0.001486 | 0.002014 | 0.001280 |
| boost_tuple.test | RUN | 0.242121 | 0.781312 | 0.777793 | 0.001276 | 0.001525 | 0.001832 |
| boost_tuple_iterator.test | RUN | 0.167874 | 0.464531 | 0.463986 | 0.001307 | 0.001720 | 0.001494 |
| cons.test | RUN | 0.315929 | 0.877888 | 0.941334 | 0.001675 | 0.001893 | 0.001629 |
| convert_boost_tuple.test | RUN | 0.198212 | 0.621928 | 0.620333 | 0.001411 | 0.001376 | 0.001550 |
| convert_deque.test | RUN | 0.199990 | 0.639009 | 0.618015 | 0.001348 | 0.001470 | 0.001482 |
| convert_list.test | RUN | 0.201435 | 0.621395 | 0.633299 | 0.001408 | 0.001504 | 0.001641 |
| convert_std_pair.test | RUN | 0.203164 | 0.693407 | 0.659330 | 0.001421 | 0.001667 | 0.001361 |
| convert_std_tuple.test | RUN | 0.192714 | 0.683276 | 0.632570 | 0.001547 | 0.001612 | 0.001432 |
| convert_vector.test | RUN | 0.193754 | 0.675688 | 0.619717 | 0.001247 | 0.001404 | 0.001699 |
| filter_view.test | RUN | 0.235409 | 0.746546 | 0.766353 | 0.001668 | 0.002396 | 0.001700 |
| hash.test | RUN | 0.233098 | 0.617888 | 0.683051 | 0.001573 | 0.001879 | 0.001657 |
| io.test | RUN | 0.255417 | 0.890757 | 0.855558 | 0.001510 | 0.002107 | 0.001658 |
| iterator_range.test | RUN | 0.226260 | 0.666359 | 0.716861 | 0.001410 | 0.001814 | 0.001545 |
| joint_view.test | RUN | 0.291436 | 1.110422 | 1.032079 | 0.001732 | 0.001442 | 0.001755 |
| list_comparison.test | RUN | 0.174042 | 0.477596 | 0.516348 | 0.001397 | 0.001488 | 0.001590 |
| list_construction.test | RUN | 0.170598 | 0.417034 | 0.502524 | 0.001562 | 0.001335 | 0.001723 |
| list_copy.test | RUN | 0.252457 | 0.775993 | 0.868918 | 0.001482 | 0.001503 | 0.001596 |
| list_iterator.test | RUN | 0.174418 | 0.417951 | 0.492173 | 0.001632 | 0.001468 | 0.001707 |
| list_hash.test | RUN | 0.239094 | 0.818291 | 0.697836 | 0.001803 | 0.001721 | 0.001559 |
| list_make.test | RUN | 0.179566 | 0.468164 | 0.552589 | 0.001922 | 0.001604 | 0.001539 |
| list_misc.test | RUN | 0.240707 | 0.561036 | 0.654239 | 0.001780 | 0.001794 | 0.001737 |
| list_mutate.test | RUN | 0.178527 | 0.368102 | 0.443750 | 0.001547 | 0.001648 | 0.001745 |
| list_nest.test | RUN | 0.320562 | 1.074142 | 1.248976 | 0.001542 | 0.001776 | 0.001499 |
| list_tie.test | RUN | 0.180129 | 0.426511 | 0.506824 | 0.001542 | 0.001951 | 0.001726 |
| list_value_at.test | RUN | 0.178154 | 0.413468 | 0.481692 | 0.001349 | 0.001758 | 0.001523 |
| deque_comparison.test | RUN | 0.178974 | 0.483966 | 0.518695 | 0.001500 | 0.001770 | 0.001715 |
| deque_construction.test | RUN | 0.178256 | 0.429992 | 0.544398 | 0.001791 | 0.001867 | 0.001423 |
| deque_copy.test | RUN | 0.252795 | 0.739669 | 0.787278 | 0.001419 | 0.001799 | 0.001662 |
| deque_iterator.test | RUN | 0.178629 | 0.461907 | 0.497735 | 0.001662 | 0.001707 | 0.001634 |
| deque_hash.test | RUN | 0.237268 | 0.831452 | 0.702104 | 0.001462 | 0.001987 | 0.001822 |
| deque_is_constructible.test | COMPILE | 0.090101 | 0.201135 | 0.221971 | — | — | — |
| deque_make.test | RUN | 0.184670 | 0.495392 | 0.514816 | 0.001566 | 0.001718 | 0.001546 |
| deque_misc.test | RUN | 0.236655 | 0.597560 | 0.644538 | 0.001357 | 0.001704 | 0.001433 |
| deque_move.test | RUN | 0.187197 | 0.494913 | 0.503807 | 0.001438 | 0.001864 | 0.001420 |
| deque_mutate.test | RUN | 0.168654 | 0.392866 | 0.436555 | 0.001661 | 0.001782 | 0.001639 |
| deque_nest.test | RUN | 0.469976 | 1.827300 | 1.977575 | 0.001700 | 0.001692 | 0.001574 |
| deque_tie.test | RUN | 0.169756 | 0.409403 | 0.473068 | 0.001564 | 0.001626 | 0.001556 |
| deque_value_at.test | RUN | 0.168289 | 0.397932 | 0.467766 | 0.001684 | 0.001625 | 0.001373 |
| front_extended_deque.test | RUN | 0.237048 | 0.628577 | 0.692661 | 0.001641 | 0.001844 | 0.001650 |
| back_extended_deque.test | RUN | 0.236828 | 0.627975 | 0.699954 | 0.001533 | 0.001857 | 0.001762 |
| make_list.test | RUN | 0.187397 | 0.507860 | 0.559991 | 0.001378 | 0.001730 | 0.001694 |
| make_vector.test | RUN | 0.185768 | 0.520613 | 0.550722 | 0.001372 | 0.001964 | 0.001630 |
| map.test | RUN | 0.248265 | 0.775335 | 0.784448 | 0.001827 | 0.001826 | 0.001568 |
| map_comparison.test | RUN | 0.183644 | 0.505408 | 0.505478 | 0.001685 | 0.001679 | 0.001688 |
| map_construction.test | RUN | 0.184228 | 0.473648 | 0.522851 | 0.001661 | 0.001731 | 0.001556 |
| map_copy.test | RUN | 0.217717 | 0.598515 | 0.624305 | 0.001663 | 0.001776 | 0.001707 |
| map_misc.test | RUN | 0.231094 | 0.581528 | 0.642868 | 0.001590 | 0.001565 | 0.001363 |
| map_move.test | RUN | 0.184148 | 0.489142 | 0.514232 | 0.001470 | 0.001694 | 0.001265 |
| map_mutate.test | RUN | 0.161001 | 0.393748 | 0.447629 | 0.001366 | 0.001772 | 0.001515 |
| map_tie.test | RUN | 0.168510 | 0.409490 | 0.462429 | 0.001402 | 0.001884 | 0.001643 |
| nil.test | RUN | 0.116021 | 0.291004 | 0.316655 | 0.002160 | 0.001773 | 0.001662 |
| nview.test | RUN | 0.233335 | 0.573772 | 0.650892 | 0.001828 | 0.001810 | 0.001665 |
| reverse_view.test | RUN | 0.306970 | 0.973173 | 1.004394 | 0.001768 | 0.001802 | 0.001514 |
| segmented_iterator_range.test | RUN | 0.365992 | 1.138991 | 1.241130 | 0.002051 | 0.001576 | 0.001475 |
| set.test | RUN | 0.233425 | 0.664256 | 0.685966 | 0.001709 | 0.001644 | 0.001713 |
| single_view.test | RUN | 0.205625 | 0.603301 | 0.625354 | 0.001953 | 0.001612 | 0.001444 |
| std_pair.test | RUN | 0.259022 | 0.760545 | 0.799756 | 0.001617 | 0.001677 | 0.001624 |
| boost_array.test | RUN | 0.218787 | 0.534354 | 0.597424 | 0.001720 | 0.001792 | 0.001670 |
| array.test | RUN | 0.215784 | 0.497296 | 0.580637 | 0.001764 | 0.001749 | 0.001643 |
| std_array.test | RUN | 0.212888 | 0.504875 | 0.581622 | 0.001986 | 0.001523 | 0.001638 |
| tuple_comparison.test | RUN | 0.209898 | 0.523717 | 0.530146 | 0.001746 | 0.001924 | 0.001619 |
| tuple_construction.test | RUN | 0.210651 | 0.543158 | 0.543223 | 0.001572 | 0.001748 | 0.001419 |
| tuple_conversion.test | RUN | 0.416162 | 1.588718 | 1.785251 | 0.001606 | 0.001896 | 0.001641 |
| tuple_copy.test | RUN | 0.274957 | 0.924964 | 0.917618 | 0.001451 | 0.001560 | 0.001614 |
| tuple_element.test | RUN | 0.180888 | 0.424093 | 0.514190 | 0.001536 | 0.001651 | 0.001549 |
| tuple_make.test | RUN | 0.199372 | 0.510558 | 0.544187 | 0.001710 | 0.002257 | 0.001384 |
| tuple_misc.test | RUN | 0.244066 | 0.641510 | 0.679934 | 0.001506 | 0.001407 | 0.001823 |
| tuple_mutate.test | RUN | 0.176215 | 0.449904 | 0.515075 | 0.001689 | 0.001647 | 0.001324 |
| tuple_nest.test | RUN | 0.666543 | 3.146938 | 3.519915 | 0.001550 | 0.001826 | 0.001664 |
| tuple_hash.test | RUN | 0.245981 | 0.853625 | 0.709423 | 0.001614 | 0.001722 | 0.001686 |
| tuple_tie.test | RUN | 0.199787 | 0.456861 | 0.523229 | 0.001741 | 0.001616 | 0.001519 |
| tuple_traits__maybe_variadic.test | RUN | 0.200670 | 0.542366 | 0.567053 | 0.001727 | 0.001738 | 0.001415 |
| tuple_traits__no_variadic.test | RUN | 0.239550 | 0.583485 | 0.624041 | 0.001756 | 0.001874 | 0.001613 |
| transform_view.test | RUN | 0.304927 | 0.983524 | 1.027727 | 0.002301 | 0.001738 | 0.001797 |
| identity_view.test | RUN | 0.288785 | 0.909443 | 0.929863 | 0.003009 | 0.001550 | 0.001858 |
| vector_comparison.test | RUN | 0.191053 | 0.487072 | 0.555512 | 0.002911 | 0.001740 | 0.001802 |
| vector_construction.test | RUN | 0.197955 | 0.419628 | 0.525575 | 0.001884 | 0.001860 | 0.001665 |
| vector_conversion.test | RUN | 0.499761 | 1.978148 | 2.434931 | 0.001806 | 0.001506 | 0.001722 |
| vector_copy.test | RUN | 0.274000 | 0.836756 | 0.893194 | 0.001770 | 0.001792 | 0.001716 |
| vector_iterator.test | RUN | 0.181666 | 0.457663 | 0.512817 | 0.001770 | 0.002005 | 0.001569 |
| vector_make.test | RUN | 0.204751 | 0.485684 | 0.540417 | 0.001574 | 0.001788 | 0.002038 |
| vector_misc.test | RUN | 0.252523 | 0.573076 | 0.670681 | 0.001843 | 0.001312 | 0.001648 |
| vector_move.test | RUN | 0.192755 | 0.503609 | 0.510591 | 0.001686 | 0.001352 | 0.001779 |
| vector_mutate.test | RUN | 0.177736 | 0.389045 | 0.477318 | 0.001601 | 0.001684 | 0.001716 |
| vector_n.test | RUN | 0.221690 | 0.492875 | 0.606180 | 0.001871 | 0.001736 | 0.001722 |
| vector_nest.test | RUN | 0.724906 | 3.310329 | 3.471128 | 0.001517 | 0.001509 | 0.001702 |
| vector_hash.test | RUN | 0.252507 | 0.828939 | 0.728101 | 0.001547 | 0.001938 | 0.001405 |
| vector_tie.test | RUN | 0.185154 | 0.419043 | 0.480613 | 0.001506 | 0.001558 | 0.001672 |
| vector_traits__maybe_variadic.test | RUN | 0.201889 | 0.499278 | 0.507580 | 0.001832 | 0.001503 | 0.001774 |
| vector_traits__no_variadic.test | RUN | 0.207330 | 0.539317 | 0.579627 | 0.001744 | 0.001711 | 0.001461 |
| vector_value_at.test | RUN | 0.176182 | 0.382267 | 0.456536 | 0.001574 | 0.001835 | 0.001588 |
| zip_view.test | RUN | 0.351270 | 1.038085 | 1.173573 | 0.001668 | 0.001726 | 0.001270 |
| zip_view2.test | RUN | 0.291143 | 0.782336 | 0.872899 | 0.001536 | 0.001614 | 0.001297 |
| zip_view_ignore.test | RUN | 0.263420 | 0.719664 | 0.773718 | 0.001790 | 0.001750 | 0.001233 |
| repetitive_view.test | RUN | 0.477700 | 1.272556 | 1.548567 | 0.001855 | 0.001750 | 0.001695 |
| deduce_sequence.test | RUN | 0.232068 | 0.524578 | 0.585350 | 0.001660 | 0.001766 | 0.001442 |
| adapt_adt_named.test | RUN | 0.260892 | 0.754867 | 0.735831 | 0.001616 | 0.001756 | 0.001716 |
| adapt_adt_named_empty.test | RUN | 0.235267 | 0.612032 | 0.619269 | 0.001814 | 0.001747 | 0.001762 |
| adapt_adt.test | RUN | 0.306741 | 0.958216 | 0.937509 | 0.001754 | 0.001803 | 0.001751 |
| adapt_adt_empty.test | RUN | 0.226831 | 0.608576 | 0.619633 | 0.001609 | 0.001634 | 0.001418 |
| adapt_assoc_adt_named.test | RUN | 0.291532 | 0.773548 | 0.870892 | 0.001471 | 0.001734 | 0.001357 |
| adapt_assoc_adt_named_empty.test | RUN | 0.231903 | 0.614280 | 0.669032 | 0.001695 | 0.001431 | 0.001600 |
| adapt_assoc_adt.test | RUN | 0.277389 | 0.825046 | 0.920144 | 0.001416 | 0.001662 | 0.001574 |
| adapt_assoc_adt_empty.test | RUN | 0.219917 | 0.627025 | 0.685131 | 0.001539 | 0.001715 | 0.001509 |
| adapt_assoc_struct_named.test | RUN | 0.275205 | 0.817460 | 0.854950 | 0.001445 | 0.001900 | 0.001438 |
| adapt_assoc_struct_named_empty.test | RUN | 0.212283 | 0.632069 | 0.662208 | 0.001644 | 0.001692 | 0.001570 |
| adapt_assoc_struct.test | RUN | 0.245017 | 0.765237 | 0.782743 | 0.001648 | 0.001776 | 0.001556 |
| adapt_assoc_struct_empty.test | RUN | 0.214576 | 0.630134 | 0.638890 | 0.001560 | 0.001782 | 0.001534 |
| adapt_assoc_tpl_adt.test | RUN | 0.297253 | 0.857015 | 0.865724 | 0.001737 | 0.001560 | 0.001565 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.221144 | 0.634508 | 0.609856 | 0.001788 | 0.001766 | 0.001509 |
| adapt_assoc_tpl_struct.test | RUN | 0.250528 | 0.748214 | 0.717675 | 0.001870 | 0.001720 | 0.001289 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.222735 | 0.635735 | 0.632444 | 0.001475 | 0.001986 | 0.001612 |
| adapt_struct_named.test | RUN | 0.257772 | 0.781435 | 0.766365 | 0.001716 | 0.001806 | 0.001752 |
| adapt_struct_named_empty.test | RUN | 0.225624 | 0.632475 | 0.654600 | 0.001508 | 0.001776 | 0.001557 |
| adapt_struct.test | RUN | 0.265624 | 0.875882 | 0.869864 | 0.001725 | 0.001883 | 0.001815 |
| adapt_struct_empty.test | RUN | 0.216983 | 0.633957 | 0.660793 | 0.001950 | 0.001923 | 0.001426 |
| adapt_tpl_adt.test | RUN | 0.283759 | 1.004178 | 0.883126 | 0.001501 | 0.001908 | 0.001596 |
| adapt_tpl_adt_empty.test | RUN | 0.224386 | 0.635143 | 0.629939 | 0.001711 | 0.001892 | 0.001602 |
| adapt_tpl_struct.test | RUN | 0.236323 | 0.714539 | 0.692344 | 0.001876 | 0.001904 | 0.001562 |
| adapt_tpl_struct_empty.test | RUN | 0.228722 | 0.661626 | 0.646412 | 0.001714 | 0.001840 | 0.001447 |
| adt_attribute_proxy.test | RUN | 0.257748 | 0.621090 | 0.657222 | 0.001566 | 0.001927 | 0.001548 |
| define_struct.test | RUN | 0.299287 | 0.881626 | 0.887587 | 0.001704 | 0.001850 | 0.001374 |
| define_struct_empty.test | RUN | 0.250559 | 0.706837 | 0.728969 | 0.001496 | 0.001616 | 0.001530 |
| define_struct_move.test | RUN | 0.168138 | 0.409965 | 0.425581 | 0.001571 | 0.001790 | 0.001289 |
| define_struct_inline.test | RUN | 0.309809 | 1.043823 | 1.015271 | 0.001415 | 0.001806 | 0.001742 |
| define_struct_inline_empty.test | RUN | 0.250478 | 0.702372 | 0.756732 | 0.001339 | 0.001447 | 0.001493 |
| define_struct_inline_move.test | RUN | 0.169004 | 0.389988 | 0.458733 | 0.001390 | 0.001699 | 0.001430 |
| define_assoc_struct.test | RUN | 0.286043 | 0.777918 | 0.873134 | 0.001768 | 0.001745 | 0.001806 |
| define_assoc_struct_empty.test | RUN | 0.248531 | 0.646732 | 0.733278 | 0.001477 | 0.001949 | 0.001758 |
| define_assoc_struct_move.test | RUN | 0.166375 | 0.355964 | 0.458026 | 0.001640 | 0.002006 | 0.001704 |
| define_tpl_struct.test | RUN | 0.283340 | 0.790954 | 0.863448 | 0.001902 | 0.001848 | 0.001575 |
| define_tpl_struct_empty.test | RUN | 0.305819 | 0.681571 | 0.762935 | 0.001682 | 0.001581 | 0.001419 |
| define_tpl_struct_move.test | RUN | 0.209715 | 0.395865 | 0.461848 | 0.001618 | 0.001787 | 0.001570 |
| define_tpl_struct_inline.test | RUN | 0.292133 | 0.909704 | 0.944615 | 0.001600 | 0.001884 | 0.001626 |
| define_tpl_struct_inline_empty.test | RUN | 0.255969 | 0.673616 | 0.731541 | 0.001708 | 0.001710 | 0.001616 |
| define_tpl_struct_inline_move.test | RUN | 0.165125 | 0.377164 | 0.450191 | 0.001468 | 0.002034 | 0.001712 |
| define_assoc_tpl_struct.test | RUN | 0.282333 | 0.825617 | 0.854889 | 0.001834 | 0.001847 | 0.001770 |
| define_assoc_tpl_struct_empty.test | RUN | 0.264500 | 0.676966 | 0.743103 | 0.001394 | 0.001622 | 0.001355 |
| define_assoc_tpl_struct_move.test | RUN | 0.167085 | 0.383411 | 0.446033 | 0.001607 | 0.001509 | 0.001667 |
| std_tuple.test | RUN | 0.172772 | 0.449858 | 0.480786 | 0.001596 | 0.001882 | 0.001541 |
| std_tuple_iterator.test | RUN | 0.180062 | 0.462023 | 0.522019 | 0.001576 | 0.001660 | 0.001761 |
| ref_vector.test | RUN | 0.195170 | 0.463265 | 0.529276 | 0.001552 | 0.002030 | 0.001751 |
| flatten_view.test | RUN | 0.218728 | 0.581225 | 0.653222 | 0.001442 | 0.001763 | 0.001372 |
| github-159.test | COMPILE | 0.096091 | 0.213003 | 0.250981 | — | — | — |
| github-176.test | RUN | 0.190772 | 0.511610 | 0.533242 | 0.001748 | 0.001848 | 0.001892 |
| size.test | COMPILE | 0.163305 | 0.369899 | 0.430455 | — | — | — |
| fused.test | RUN | 0.233283 | 0.542304 | 0.621354 | 0.001422 | 0.001787 | 0.001733 |
| fused_function_object.test | RUN | 0.170330 | 0.411916 | 0.497643 | 0.001466 | 0.001679 | 0.001486 |
| fused_procedure.test | RUN | 0.229581 | 0.522996 | 0.605180 | 0.001628 | 0.001507 | 0.001672 |
| unfused.test | RUN | 0.186248 | 0.427587 | 0.480246 | 0.001732 | 0.001782 | 0.001625 |
| unfused_typed.test | RUN | 0.184995 | 0.465571 | 0.490318 | 0.001595 | 0.001656 | 0.001677 |
| make_fused.test | RUN | 0.237215 | 0.548356 | 0.601304 | 0.001716 | 0.001528 | 0.001323 |
| make_fused_function_object.test | RUN | 0.179681 | 0.413329 | 0.469798 | 0.001533 | 0.001686 | 0.001559 |
| make_fused_procedure.test | RUN | 0.232252 | 0.529819 | 0.587730 | 0.001755 | 0.001718 | 0.001582 |
| make_unfused.test | RUN | 0.179667 | 0.408387 | 0.490916 | 0.001608 | 0.001898 | 0.001830 |
| invoke.test | RUN | 0.436146 | 1.507821 | 1.654993 | 0.001576 | 0.001674 | 0.001364 |
| invoke_function_object.test | RUN | 0.230433 | 0.529748 | 0.604355 | 0.001732 | 0.001832 | 0.001707 |
| invoke_procedure.test | RUN | 0.365301 | 1.110043 | 1.227632 | 0.001492 | 0.001740 | 0.001738 |
| swap.test | RUN | 0.270587 | 0.698702 | 0.791326 | 0.001455 | 0.001653 | 0.001667 |
| is_sequence.test | COMPILE | 0.048475 | 0.099515 | 0.102064 | — | — | — |
| is_view.test | COMPILE | 0.046331 | 0.098398 | 0.103333 | — | — | — |
| pair_deque.test | COMPILE | 0.096234 | 0.221852 | 0.260882 | — | — | — |
| pair_list.test | COMPILE | 0.098978 | 0.206662 | 0.227518 | — | — | — |
| pair_map.test | COMPILE | 0.098392 | 0.220600 | 0.237955 | — | — | — |
| pair_set.test | COMPILE | 0.105262 | 0.231553 | 0.234526 | — | — | — |
| pair_vector.test | COMPILE | 0.100641 | 0.210265 | 0.242184 | — | — | — |
| pair_nest.test | COMPILE | 0.044059 | 0.092871 | 0.094733 | — | — | — |
| index_sequence.test | COMPILE | 0.037856 | 0.063600 | 0.071814 | — | — | — |
| and.test | COMPILE | 0.027854 | 0.047830 | 0.056392 | — | — | — |
| tag_of.test | COMPILE | 0.044409 | 0.089196 | 0.093167 | — | — | — |
| unused.test | COMPILE | 0.027180 | 0.059813 | 0.062853 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.045827 | 0.088715 | 0.076153 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.036357 | 0.061646 | 0.087504 | — | — | — |
| quick.test | RUN | 0.133009 | 0.308952 | 0.336147 | 0.000525 | 0.001274 | 0.001074 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990×† | 0.988×, 0.991× | 1.063× |
| clang | 1.013× | 1.007×, 1.018× | 1.034× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000898s | 0.000863s | 0.000926s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000885s | 0.000854s | 0.000895s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000897s | 0.000871s | 0.000907s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000887s | 0.000866s | 0.000908s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000896s | 0.000851s | 0.000894s | byte equality observed |
| adapt_assoc_adt_empty.test | 6 | 0.000893s | 0.000863s | 0.000887s | byte equality observed |
| adapt_assoc_adt_named.test | 6 | 0.000889s | 0.000864s | 0.000910s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 9 | 0.000900s | 0.000859s | 0.000896s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000897s | 0.000870s | 0.000911s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000891s | 0.000890s | 0.000896s | byte equality observed |
| adapt_assoc_struct_named.test | 6 | 0.000889s | 0.000897s | 0.000908s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 7 | 0.000895s | 0.000865s | 0.000919s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000932s | 0.000875s | 0.000920s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000898s | 0.000852s | 0.000898s | byte equality observed |
| adapt_assoc_tpl_struct.test | 9 | 0.000919s | 0.000894s | 0.000918s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 7 | 0.000903s | 0.000866s | 0.000919s | byte equality observed |
| adapt_struct.test | 8 | 0.000920s | 0.000902s | 0.000920s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000888s | 0.000860s | 0.000915s | byte equality observed |
| adapt_struct_named.test | 9 | 0.000889s | 0.000848s | 0.000925s | byte equality observed |
| adapt_struct_named_empty.test | 8 | 0.000885s | 0.000882s | 0.000903s | byte equality observed |
| adapt_tpl_adt.test | 7 | 0.000893s | 0.000871s | 0.000931s | byte equality observed |
| adapt_tpl_adt_empty.test | 7 | 0.000890s | 0.000874s | 0.000913s | byte equality observed |
| adapt_tpl_struct.test | 9 | 0.000881s | 0.000854s | 0.000928s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000891s | 0.000876s | 0.000927s | byte equality observed |
| adt_attribute_proxy.test | 8 | 0.000876s | 0.000868s | 0.000879s | byte equality observed |
| all.test | 7 | 0.000884s | 0.000892s | 0.000887s | byte equality observed |
| any.test | 9 | 0.000869s | 0.000867s | 0.000896s | byte equality observed |
| array.test | 10 | 0.000895s | 0.000883s | 0.000899s | byte equality observed |
| as_deque.test | 10 | 0.000876s | 0.000859s | 0.000893s | byte equality observed |
| as_list.test | 10 | 0.000927s | 0.000926s | 0.000926s | byte equality observed |
| as_map.test | 10 | 0.000929s | 0.000908s | 0.000906s | byte equality observed |
| as_map_assoc.test | 10 | 0.000908s | 0.000896s | 0.000921s | byte equality observed |
| as_set.test | 10 | 0.000919s | 0.000904s | 0.000922s | byte equality observed |
| as_vector.test | 10 | 0.000917s | 0.000896s | 0.000942s | byte equality observed |
| back_extended_deque.test | 10 | 0.000886s | 0.000890s | 0.000886s | byte equality observed |
| boost_array.test | 10 | 0.000879s | 0.000883s | 0.000885s | byte equality observed |
| boost_tuple.test | 10 | 0.000903s | 0.000906s | 0.000916s | byte equality observed |
| boost_tuple_iterator.test | 9 | 0.000873s | 0.000896s | 0.000888s | byte equality observed |
| clear.test | 10 | 0.000896s | 0.000890s | 0.000921s | byte equality observed |
| cons.test | 10 | 0.000908s | 0.000892s | 0.000918s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000881s | 0.000878s | 0.000892s | byte equality observed |
| convert_deque.test | 10 | 0.000888s | 0.000874s | 0.000886s | byte equality observed |
| convert_list.test | 10 | 0.000902s | 0.000863s | 0.000903s | byte equality observed |
| convert_std_pair.test | 10 | 0.000887s | 0.000867s | 0.000910s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000887s | 0.000860s | 0.000918s | byte equality observed |
| convert_vector.test | 10 | 0.000879s | 0.000873s | 0.000922s | byte equality observed |
| copy.test | 10 | 0.000868s | 0.000866s | 0.000911s | byte equality observed |
| count.test | 10 | 0.000872s | 0.000894s | 0.000935s | byte equality observed |
| count_if.test | 10 | 0.000874s | 0.000881s | 0.000932s | byte equality observed |
| deduce_sequence.test | 10 | 0.000863s | 0.000870s | 0.000920s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000903s | 0.000903s | 0.000938s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000877s | 0.000894s | 0.000946s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000871s | 0.000879s | 0.000937s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000895s | 0.000885s | 0.000952s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000901s | 0.000886s | 0.000935s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000866s | 0.000878s | 0.000886s | byte equality observed |
| define_struct.test | 10 | 0.000905s | 0.000893s | 0.000932s | byte equality observed |
| define_struct_empty.test | 10 | 0.000899s | 0.000878s | 0.000933s | byte equality observed |
| define_struct_inline.test | 10 | 0.000905s | 0.000901s | 0.000915s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000930s | 0.000858s | 0.000933s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000881s | 0.000849s | 0.000905s | byte equality observed |
| define_struct_move.test | 10 | 0.000898s | 0.000855s | 0.000897s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000907s | 0.000887s | 0.000930s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000901s | 0.000875s | 0.000921s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000904s | 0.000894s | 0.000928s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000893s | 0.000865s | 0.000911s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000879s | 0.000851s | 0.000890s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000888s | 0.000840s | 0.000886s | byte equality observed |
| deque_comparison.test | 10 | 0.000879s | 0.000859s | 0.000950s | byte equality observed |
| deque_construction.test | 10 | 0.000889s | 0.000840s | 0.000932s | byte equality observed |
| deque_copy.test | 10 | 0.000890s | 0.000862s | 0.000934s | byte equality observed |
| deque_hash.test | 10 | 0.000902s | 0.000886s | 0.000905s | byte equality observed |
| deque_iterator.test | 10 | 0.000907s | 0.000845s | 0.000925s | byte equality observed |
| deque_make.test | 10 | 0.000877s | 0.000848s | 0.000905s | byte equality observed |
| deque_misc.test | 10 | 0.000885s | 0.000858s | 0.000909s | byte equality observed |
| deque_move.test | 10 | 0.000893s | 0.000873s | 0.000916s | byte equality observed |
| deque_mutate.test | 10 | 0.000873s | 0.000850s | 0.000883s | byte equality observed |
| deque_nest.test | 10 | 0.000877s | 0.000855s | 0.000881s | byte equality observed |
| deque_tie.test | 10 | 0.000887s | 0.000891s | 0.000897s | byte equality observed |
| deque_value_at.test | 10 | 0.000883s | 0.000846s | 0.000904s | byte equality observed |
| erase.test | 10 | 0.000891s | 0.000877s | 0.000917s | byte equality observed |
| erase_key.test | 10 | 0.000898s | 0.000901s | 0.000919s | byte equality observed |
| filter.test | 10 | 0.000891s | 0.000857s | 0.000903s | byte equality observed |
| filter_if.test | 10 | 0.000904s | 0.000887s | 0.000907s | byte equality observed |
| filter_view.test | 10 | 0.000905s | 0.000872s | 0.000904s | byte equality observed |
| find.test | 10 | 0.000896s | 0.000884s | 0.000927s | byte equality observed |
| find_if.test | 10 | 0.000878s | 0.000873s | 0.000895s | byte equality observed |
| flatten.test | 10 | 0.000883s | 0.000867s | 0.000912s | byte equality observed |
| flatten_view.test | 10 | 0.000882s | 0.000898s | 0.000915s | byte equality observed |
| fold.test | 10 | 0.000905s | 0.000885s | 0.000922s | byte equality observed |
| for_each.test | 10 | 0.000893s | 0.000894s | 0.000920s | byte equality observed |
| front_extended_deque.test | 10 | 0.000872s | 0.000869s | 0.000892s | byte equality observed |
| fused.test | 10 | 0.000881s | 0.000876s | 0.000908s | byte equality observed |
| fused_function_object.test | 10 | 0.000896s | 0.000853s | 0.000905s | byte equality observed |
| fused_procedure.test | 10 | 0.000885s | 0.000872s | 0.000885s | byte equality observed |
| github-176.test | 10 | 0.000881s | 0.000853s | 0.000901s | byte equality observed |
| hash.test | 10 | 0.000886s | 0.000850s | 0.000869s | byte equality observed |
| identity_view.test | 10 | 0.000900s | 0.000876s | 0.000924s | byte equality observed |
| insert.test | 10 | 0.000906s | 0.000913s | 0.000928s | byte equality observed |
| insert_range.test | 10 | 0.000897s | 0.000882s | 0.000934s | byte equality observed |
| invoke.test | 10 | 0.000887s | 0.000866s | 0.000905s | byte equality observed |
| invoke_function_object.test | 10 | 0.000888s | 0.000873s | 0.000885s | byte equality observed |
| invoke_procedure.test | 10 | 0.000869s | 0.000850s | 0.000894s | byte equality observed |
| io.test | 10 | 0.001009s | 0.000974s | 0.001016s | byte equality observed |
| iter_fold.test | 10 | 0.000902s | 0.000866s | 0.000907s | byte equality observed |
| iterator_range.test | 10 | 0.000910s | 0.000872s | 0.000907s | byte equality observed |
| join.test | 10 | 0.000859s | 0.000847s | 0.000871s | byte equality observed |
| joint_view.test | 10 | 0.000932s | 0.000921s | 0.000930s | byte equality observed |
| list_comparison.test | 10 | 0.000859s | 0.000843s | 0.000867s | byte equality observed |
| list_construction.test | 10 | 0.000867s | 0.000852s | 0.000877s | byte equality observed |
| list_copy.test | 10 | 0.000863s | 0.000865s | 0.000884s | byte equality observed |
| list_hash.test | 10 | 0.000889s | 0.000880s | 0.000882s | byte equality observed |
| list_iterator.test | 10 | 0.000876s | 0.000863s | 0.000872s | byte equality observed |
| list_make.test | 10 | 0.000872s | 0.000841s | 0.000864s | byte equality observed |
| list_misc.test | 10 | 0.000871s | 0.000872s | 0.000889s | byte equality observed |
| list_mutate.test | 10 | 0.000867s | 0.000876s | 0.000878s | byte equality observed |
| list_nest.test | 10 | 0.000860s | 0.000852s | 0.000865s | byte equality observed |
| list_tie.test | 10 | 0.000860s | 0.000860s | 0.000898s | byte equality observed |
| list_value_at.test | 10 | 0.000865s | 0.000881s | 0.000868s | byte equality observed |
| make_fused.test | 10 | 0.000862s | 0.000845s | 0.000880s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000857s | 0.000861s | 0.000867s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000846s | 0.000884s | 0.000869s | byte equality observed |
| make_list.test | 10 | 0.000885s | 0.000863s | 0.000885s | byte equality observed |
| make_unfused.test | 10 | 0.000856s | 0.000841s | 0.000863s | byte equality observed |
| make_vector.test | 10 | 0.000857s | 0.000887s | 0.000885s | byte equality observed |
| map.test | 10 | 0.000897s | 0.000888s | 0.000896s | byte equality observed |
| map_comparison.test | 10 | 0.000853s | 0.000870s | 0.000859s | byte equality observed |
| map_construction.test | 10 | 0.000854s | 0.000892s | 0.000889s | byte equality observed |
| map_copy.test | 10 | 0.000851s | 0.000883s | 0.000880s | byte equality observed |
| map_misc.test | 10 | 0.000868s | 0.000885s | 0.000886s | byte equality observed |
| map_move.test | 10 | 0.000886s | 0.000881s | 0.000880s | byte equality observed |
| map_mutate.test | 10 | 0.000874s | 0.000859s | 0.000877s | byte equality observed |
| map_tie.test | 10 | 0.000856s | 0.000844s | 0.000875s | byte equality observed |
| move.test | 10 | 0.000870s | 0.000844s | 0.000886s | byte equality observed |
| nil.test | 10 | 0.000878s | 0.000848s | 0.000865s | byte equality observed |
| none.test | 10 | 0.000863s | 0.000850s | 0.000876s | byte equality observed |
| nview.test | 10 | 0.000871s | 0.000860s | 0.000859s | byte equality observed |
| pop_back.test | 10 | 0.000899s | 0.000912s | 0.000911s | byte equality observed |
| pop_front.test | 10 | 0.000891s | 0.000901s | 0.000903s | byte equality observed |
| push_back.test | 10 | 0.000892s | 0.000918s | 0.000911s | byte equality observed |
| push_front.test | 10 | 0.000891s | 0.000900s | 0.000897s | byte equality observed |
| quick.test | 10 | 0.000403s | 0.000851s | 0.000863s | byte equality observed |
| ref_vector.test | 10 | 0.000877s | 0.000872s | 0.000881s | byte equality observed |
| remove.test | 10 | 0.000902s | 0.000917s | 0.000897s | byte equality observed |
| remove_if.test | 10 | 0.000905s | 0.000893s | 0.000888s | byte equality observed |
| repetitive_view.test | 10 | 0.000865s | 0.000861s | 0.000867s | byte equality observed |
| replace.test | 10 | 0.000900s | 0.000868s | 0.000885s | byte equality observed |
| replace_if.test | 10 | 0.000912s | 0.000897s | 0.000915s | byte equality observed |
| reverse.test | 10 | 0.000892s | 0.000885s | 0.000900s | byte equality observed |
| reverse_fold.test | 10 | 0.000893s | 0.000869s | 0.000891s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000888s | 0.000897s | 0.000905s | byte equality observed |
| reverse_view.test | 10 | 0.000884s | 0.000883s | 0.000900s | byte equality observed |
| segmented_find.test | 10 | 0.000872s | 0.000870s | 0.000878s | byte equality observed |
| segmented_find_if.test | 10 | 0.000889s | 0.000867s | 0.000865s | byte equality observed |
| segmented_fold.test | 10 | 0.000911s | 0.000891s | 0.000906s | byte equality observed |
| segmented_for_each.test | 10 | 0.000922s | 0.000907s | 0.000928s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000913s | 0.000912s | 0.000921s | byte equality observed |
| set.test | 10 | 0.000910s | 0.000901s | 0.000910s | byte equality observed |
| single_view.test | 10 | 0.000907s | 0.000886s | 0.000920s | byte equality observed |
| std_array.test | 10 | 0.000875s | 0.000863s | 0.000861s | byte equality observed |
| std_pair.test | 10 | 0.000899s | 0.000883s | 0.000904s | byte equality observed |
| std_tuple.test | 10 | 0.000876s | 0.000866s | 0.000874s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000888s | 0.000845s | 0.000871s | byte equality observed |
| swap.test | 10 | 0.000884s | 0.000849s | 0.000906s | byte equality observed |
| transform.test | 10 | 0.000900s | 0.000892s | 0.000912s | byte equality observed |
| transform_view.test | 10 | 0.000925s | 0.000888s | 0.000937s | byte equality observed |
| tuple_comparison.test | 10 | 0.000880s | 0.000859s | 0.000905s | byte equality observed |
| tuple_construction.test | 10 | 0.000877s | 0.000863s | 0.000899s | byte equality observed |
| tuple_conversion.test | 10 | 0.000882s | 0.000853s | 0.000917s | byte equality observed |
| tuple_copy.test | 10 | 0.000881s | 0.000848s | 0.000903s | byte equality observed |
| tuple_element.test | 10 | 0.000873s | 0.000852s | 0.000887s | byte equality observed |
| tuple_hash.test | 10 | 0.000873s | 0.000868s | 0.000882s | byte equality observed |
| tuple_make.test | 10 | 0.000879s | 0.000860s | 0.000904s | byte equality observed |
| tuple_misc.test | 10 | 0.000867s | 0.000864s | 0.000884s | byte equality observed |
| tuple_mutate.test | 10 | 0.000870s | 0.000846s | 0.000898s | byte equality observed |
| tuple_nest.test | 10 | 0.000870s | 0.000868s | 0.000885s | byte equality observed |
| tuple_tie.test | 10 | 0.000878s | 0.000851s | 0.000888s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000873s | 0.000858s | 0.000872s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000866s | 0.000861s | 0.000888s | byte equality observed |
| unfused.test | 10 | 0.000891s | 0.000867s | 0.000876s | byte equality observed |
| unfused_typed.test | 10 | 0.000855s | 0.000862s | 0.000891s | byte equality observed |
| vector_comparison.test | 10 | 0.000875s | 0.000850s | 0.000877s | byte equality observed |
| vector_construction.test | 10 | 0.000878s | 0.000853s | 0.000887s | byte equality observed |
| vector_conversion.test | 10 | 0.000884s | 0.000858s | 0.000896s | byte equality observed |
| vector_copy.test | 10 | 0.000877s | 0.000880s | 0.000895s | byte equality observed |
| vector_hash.test | 10 | 0.000871s | 0.000865s | 0.000877s | byte equality observed |
| vector_iterator.test | 10 | 0.000859s | 0.000875s | 0.000878s | byte equality observed |
| vector_make.test | 10 | 0.000854s | 0.000875s | 0.000883s | byte equality observed |
| vector_misc.test | 10 | 0.000877s | 0.000876s | 0.000883s | byte equality observed |
| vector_move.test | 10 | 0.000896s | 0.000878s | 0.000916s | byte equality observed |
| vector_mutate.test | 10 | 0.000864s | 0.000862s | 0.000913s | byte equality observed |
| vector_n.test | 10 | 0.000898s | 0.000881s | 0.000910s | byte equality observed |
| vector_nest.test | 10 | 0.000864s | 0.000853s | 0.000875s | byte equality observed |
| vector_tie.test | 10 | 0.000881s | 0.000867s | 0.000878s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000874s | 0.000855s | 0.000880s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000878s | 0.000860s | 0.000865s | byte equality observed |
| vector_value_at.test | 10 | 0.000884s | 0.000861s | 0.000884s | byte equality observed |
| zip.test | 10 | 0.000887s | 0.000847s | 0.000870s | byte equality observed |
| zip2.test | 10 | 0.000878s | 0.000841s | 0.000878s | byte equality observed |
| zip_ignore.test | 10 | 0.000885s | 0.000857s | 0.000888s | byte equality observed |
| zip_view.test | 10 | 0.000877s | 0.000861s | 0.000880s | byte equality observed |
| zip_view2.test | 10 | 0.000861s | 0.000870s | 0.000879s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000881s | 0.000846s | 0.000864s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
