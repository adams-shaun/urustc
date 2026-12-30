# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.109089 | 0.249472 | 0.344335 | 0.001808 | 0.001533 | 0.001518 |
| type_traits_test.test | RUN | 0.145324 | 0.273954 | 0.325449 | 0.000638 | 0.000638 | 0.001357 |
| type_identity_test.test | RUN | 0.277957 | 0.901821 | 1.780965 | 0.001585 | 0.001686 | 0.001634 |
| tricky_rvalue_test.test | RUN | 0.098007 | 0.198503 | 0.259733 | 0.001816 | 0.001613 | 0.001487 |
| tricky_partial_spec_test.test | RUN | 0.122572 | 0.317367 | 0.418924 | 0.001659 | 0.001567 | 0.001455 |
| tricky_is_enum_test.test | RUN | 0.093723 | 0.210565 | 0.253871 | 0.001857 | 0.001632 | 0.001490 |
| tricky_incomplete_type_test.test | RUN | 0.156626 | 0.337534 | 0.414133 | 0.001619 | 0.001465 | 0.001618 |
| tricky_function_type_test.test | RUN | 0.123597 | 0.310931 | 0.470513 | 0.001583 | 0.001731 | 0.001552 |
| tricky_add_pointer_test.test | RUN | 0.188959 | 0.509397 | 1.028009 | 0.001821 | 0.001823 | 0.001644 |
| tricky_abstract_type_test.test | RUN | 0.097982 | 0.202465 | 0.263579 | 0.001920 | 0.001362 | 0.001470 |
| remove_volatile_test.test | RUN | 0.243913 | 0.789650 | 1.567708 | 0.001819 | 0.001730 | 0.001384 |
| remove_reference_test.test | RUN | 0.251538 | 0.824750 | 1.645932 | 0.001836 | 0.001674 | 0.001494 |
| remove_pointer_test.test | RUN | 0.262616 | 0.865533 | 1.740560 | 0.001898 | 0.001304 | 0.001571 |
| remove_extent_test.test | RUN | 0.255015 | 0.843353 | 1.612118 | 0.001646 | 0.001707 | 0.001526 |
| remove_cv_test.test | RUN | 0.239775 | 0.788440 | 1.669401 | 0.001909 | 0.001770 | 0.001628 |
| remove_cv_ref_test.test | RUN | 0.524461 | 1.967980 | 4.087520 | 0.001546 | 0.001503 | 0.001489 |
| remove_const_test.test | RUN | 0.248121 | 0.763060 | 1.566536 | 0.001774 | 0.001898 | 0.001638 |
| remove_bounds_test.test | RUN | 0.257977 | 0.823424 | 1.650813 | 0.001599 | 0.001796 | 0.001647 |
| remove_all_extents_test.test | RUN | 0.262869 | 0.837039 | 1.690132 | 0.001576 | 0.001621 | 0.001619 |
| rank_test.test | RUN | 0.095050 | 0.205090 | 0.255815 | 0.001793 | 0.001807 | 0.001664 |
| promote_mpl_test.test | RUN | 0.071602 | 0.184411 | 0.188763 | 0.000536 | 0.000761 | 0.001590 |
| promote_enum_test.test | RUN | 0.019706 | 0.046470 | 0.051193 | 0.000546 | 0.000652 | 0.001451 |
| promote_enum_msvc_bug_test.test | RUN | 0.018095 | 0.040116 | 0.043188 | 0.000633 | 0.000611 | 0.001496 |
| promote_basic_test.test | RUN | 0.022004 | 0.055217 | 0.052239 | 0.000679 | 0.000518 | 0.001329 |
| negation_test.test | RUN | 0.094725 | 0.188283 | 0.239533 | 0.001432 | 0.001353 | 0.001343 |
| mpl_interop_test3.test | RUN | 0.068874 | 0.174775 | 0.187739 | 0.000600 | 0.000544 | 0.001358 |
| mpl_interop_test2.test | RUN | 0.027607 | 0.054146 | 0.056620 | 0.000725 | 0.000631 | 0.001589 |
| mpl_interop_test1.test | RUN | 0.015910 | 0.038948 | 0.044111 | 0.000836 | 0.000743 | 0.001445 |
| make_void_test.test | RUN | 0.099790 | 0.205295 | 0.267633 | 0.001597 | 0.001705 | 0.001471 |
| make_unsigned_test.test | RUN | 0.117018 | 0.257789 | 0.370710 | 0.001453 | 0.001720 | 0.001397 |
| make_signed_test.test | RUN | 0.116834 | 0.265924 | 0.362390 | 0.001449 | 0.001399 | 0.001406 |
| is_volatile_test.test | RUN | 0.104868 | 0.232700 | 0.325875 | 0.001654 | 0.001653 | 0.001477 |
| is_void_test.test | RUN | 0.100192 | 0.227180 | 0.296115 | 0.001600 | 0.001703 | 0.001396 |
| is_virtual_base_of_test.test | RUN | 0.115544 | 0.274013 | 0.405496 | 0.001506 | 0.001469 | 0.001537 |
| is_unsigned_test.test | RUN | 0.103290 | 0.228136 | 0.310084 | 0.001472 | 0.001570 | 0.001412 |
| is_unscoped_enum_test.test | RUN | 0.100796 | 0.205840 | 0.265402 | 0.001792 | 0.001704 | 0.001600 |
| is_union_test.test | RUN | 0.106844 | 0.256575 | 0.355144 | 0.001609 | 0.001610 | 0.001581 |
| is_unbounded_array_test.test | RUN | 0.100582 | 0.222118 | 0.297023 | 0.001658 | 0.001692 | 0.001702 |
| is_trivially_copyable_test.test | RUN | 0.159852 | 0.446452 | 0.720980 | 0.001678 | 0.002046 | 0.001295 |
| is_swappable_test.test | RUN | 0.134198 | 0.346450 | 0.534685 | 0.001477 | 0.001614 | 0.001556 |
| is_stateless_test.test | RUN | 0.148796 | 0.390227 | 0.603622 | 0.001594 | 0.001322 | 0.001632 |
| is_signed_test.test | RUN | 0.105836 | 0.234632 | 0.306304 | 0.001740 | 0.001802 | 0.001295 |
| is_scoped_enum_test.test | RUN | 0.101316 | 0.203178 | 0.264434 | 0.001416 | 0.001789 | 0.001671 |
| is_scalar_test.test | RUN | 0.125166 | 0.354599 | 0.522531 | 0.001760 | 0.001771 | 0.001391 |
| is_same_test.test | RUN | 0.100115 | 0.222683 | 0.275991 | 0.001695 | 0.001776 | 0.001458 |
| is_rvalue_reference_test.test | RUN | 0.105545 | 0.250439 | 0.321995 | 0.001572 | 0.001576 | 0.001427 |
| is_reference_test.test | RUN | 0.111013 | 0.266202 | 0.321749 | 0.001496 | 0.002045 | 0.001417 |
| is_polymorphic_test.test | RUN | 0.106600 | 0.289654 | 0.352077 | 0.001760 | 0.001801 | 0.001349 |
| is_pointer_test.test | RUN | 0.106253 | 0.271395 | 0.338363 | 0.001750 | 0.001692 | 0.001597 |
| is_pod_test.test | RUN | 0.133410 | 0.418909 | 0.629459 | 0.001549 | 0.001842 | 0.001372 |
| is_object_test.test | RUN | 0.097532 | 0.212373 | 0.293195 | 0.001504 | 0.001762 | 0.001288 |
| is_nothrow_swappable_test.test | RUN | 0.138294 | 0.390266 | 0.599669 | 0.002997 | 0.002164 | 0.001527 |
| is_nothrow_move_constructible_test.test | RUN | 0.158790 | 0.399955 | 0.601452 | 0.001600 | 0.001811 | 0.001519 |
| is_nothrow_move_assignable_test.test | RUN | 0.155828 | 0.402554 | 0.595346 | 0.001517 | 0.001588 | 0.001492 |
| is_noncopyable_test.test | RUN | 0.115016 | 0.220645 | 0.293439 | 0.001569 | 0.001401 | 0.001292 |
| is_member_pointer_test.test | RUN | 0.106625 | 0.220333 | 0.280969 | 0.001976 | 0.001811 | 0.001824 |
| is_member_obj_test.test | RUN | 0.105703 | 0.219267 | 0.277648 | 0.001722 | 0.001534 | 0.001571 |
| is_member_func_test.test | RUN | 0.106290 | 0.229715 | 0.308030 | 0.001445 | 0.001434 | 0.001455 |
| is_lvalue_reference_test.test | RUN | 0.109277 | 0.250456 | 0.327478 | 0.001499 | 0.001798 | 0.001580 |
| is_list_constructible_test.test | RUN | 0.123180 | 0.298979 | 0.386920 | 0.001867 | 0.001350 | 0.001544 |
| is_integral_test.test | RUN | 0.125860 | 0.357748 | 0.503854 | 0.001588 | 0.001606 | 0.001541 |
| is_fundamental_test.test | RUN | 0.133159 | 0.346954 | 0.533541 | 0.001482 | 0.001393 | 0.001392 |
| is_function_test.test | RUN | 0.108707 | 0.234077 | 0.316254 | 0.001428 | 0.001420 | 0.001228 |
| is_floating_point_test.test | RUN | 0.107863 | 0.239560 | 0.329277 | 0.001817 | 0.002630 | 0.001480 |
| is_float_test.test | RUN | 0.105936 | 0.243970 | 0.342403 | 0.001569 | 0.001651 | 0.001349 |
| is_final_test.test | RUN | 0.104925 | 0.246493 | 0.344989 | 0.001471 | 0.001287 | 0.001409 |
| is_enum_test.test | RUN | 0.099420 | 0.207796 | 0.273714 | 0.001401 | 0.001209 | 0.001268 |
| is_empty_test.test | RUN | 0.107651 | 0.232804 | 0.302879 | 0.001820 | 0.001615 | 0.001535 |
| is_detected_test.test | RUN | 0.097120 | 0.202042 | 0.251008 | 0.001753 | 0.001597 | 0.001137 |
| is_detected_exact_test.test | RUN | 0.096795 | 0.202918 | 0.240975 | 0.001434 | 0.001371 | 0.001244 |
| is_destructible_test.test | RUN | 0.132986 | 0.370238 | 0.587886 | 0.001492 | 0.001773 | 0.001570 |
| is_default_constr_test.test | RUN | 0.138755 | 0.392512 | 0.583394 | 0.001973 | 0.001571 | 0.001614 |
| is_copy_constructible_test.test | RUN | 0.144391 | 0.398400 | 0.620906 | 0.001561 | 0.001448 | 0.001774 |
| is_copy_assignable_test.test | RUN | 0.144128 | 0.405259 | 0.645941 | 0.001630 | 0.001432 | 0.001396 |
| is_convertible_test.test | RUN | 0.136181 | 0.361158 | 0.497581 | 0.001474 | 0.001750 | 0.001378 |
| is_constructible_test.test | RUN | 0.112853 | 0.262519 | 0.344487 | 0.001603 | 0.001783 | 0.001475 |
| is_const_test.test | RUN | 0.106292 | 0.221161 | 0.300163 | 0.001616 | 0.001234 | 0.001389 |
| is_compound_test.test | RUN | 0.096921 | 0.201568 | 0.244407 | 0.001636 | 0.001385 | 0.001457 |
| is_complex_test.test | RUN | 0.130265 | 0.268966 | 0.340033 | 0.001484 | 0.001751 | 0.001677 |
| is_complete_test.test | RUN | 0.117386 | 0.268937 | 0.385487 | 0.001829 | 0.001387 | 0.001360 |
| is_class_test.test | RUN | 0.106871 | 0.237607 | 0.310412 | 0.001671 | 0.001301 | 0.001186 |
| is_bounded_array_test.test | RUN | 0.100410 | 0.210817 | 0.277620 | 0.001561 | 0.001435 | 0.001617 |
| is_base_of_test.test | RUN | 0.107037 | 0.236386 | 0.322541 | 0.001810 | 0.001760 | 0.001312 |
| is_base_and_derived_test.test | RUN | 0.103091 | 0.252224 | 0.316264 | 0.002004 | 0.001421 | 0.001377 |
| is_assignable_test.test | RUN | 0.128585 | 0.358358 | 0.468060 | 0.001610 | 0.001607 | 0.001409 |
| is_array_test.test | RUN | 0.107185 | 0.247288 | 0.297559 | 0.001656 | 0.001664 | 0.001453 |
| is_arithmetic_test.test | RUN | 0.126360 | 0.347368 | 0.453516 | 0.001593 | 0.001730 | 0.001536 |
| is_abstract_test.test | RUN | 0.213672 | 0.960080 | 1.607603 | 0.001440 | 0.001221 | 0.001398 |
| integral_constant_test.test | RUN | 0.016198 | 0.038882 | 0.042355 | 0.000698 | 0.000722 | 0.001495 |
| has_virtual_destructor_test.test | RUN | 0.110200 | 0.257218 | 0.370168 | 0.001744 | 0.001756 | 0.001407 |
| has_unary_plus_test.test | RUN | 0.202903 | 1.018819 | 1.186757 | 0.001537 | 0.001546 | 0.001621 |
| has_unary_minus_test.test | RUN | 0.192982 | 0.981348 | 1.173844 | 0.001435 | 0.001592 | 0.001622 |
| has_trivial_move_constructor_test.test | RUN | 0.139288 | 0.401782 | 0.589957 | 0.001726 | 0.001758 | 0.001449 |
| has_trivial_move_assign_test.test | RUN | 0.134811 | 0.378645 | 0.622527 | 0.001665 | 0.001486 | 0.001486 |
| has_trivial_destructor_test.test | RUN | 0.133520 | 0.388735 | 0.605166 | 0.001508 | 0.001367 | 0.001395 |
| has_trivial_copy_test.test | RUN | 0.137291 | 0.424911 | 0.632292 | 0.001811 | 0.001671 | 0.001523 |
| has_trivial_constr_test.test | RUN | 0.140021 | 0.413593 | 0.628959 | 0.001606 | 0.001694 | 0.001670 |
| has_trivial_assign_test.test | RUN | 0.141706 | 0.423716 | 0.602676 | 0.001924 | 0.001743 | 0.001731 |
| has_right_shift_test.test | RUN | 0.225277 | 0.779875 | 1.323747 | 0.001748 | 0.001913 | 0.001406 |
| has_right_shift_assign_test.test | RUN | 0.211865 | 0.783345 | 1.266107 | 0.001543 | 0.001633 | 0.001205 |
| has_prefix_classes3_test.test | RUN | 0.161853 | 0.453183 | 0.669378 | 0.001564 | 0.001738 | 0.001610 |
| has_prefix_classes2_test.test | RUN | 0.149783 | 0.446125 | 0.632143 | 0.001572 | 0.001920 | 0.001298 |
| has_prefix_classes1_test.test | RUN | 0.151433 | 0.466858 | 0.625193 | 0.001672 | 0.001910 | 0.001637 |
| has_prefix_classes0_test.test | RUN | 0.153269 | 0.456812 | 0.656137 | 0.001616 | 0.001530 | 0.001708 |
| has_pre_increment_test.test | RUN | 0.201734 | 1.057172 | 1.189227 | 0.001751 | 0.001711 | 0.001293 |
| has_pre_decrement_test.test | RUN | 0.199804 | 1.047645 | 1.257605 | 0.001548 | 0.001658 | 0.001246 |
| has_postfix_classes3_test.test | RUN | 0.150407 | 0.454141 | 0.680257 | 0.001708 | 0.001742 | 0.001380 |
| has_postfix_classes2_test.test | RUN | 0.146061 | 0.455636 | 0.615997 | 0.001494 | 0.001422 | 0.002359 |
| has_postfix_classes1_test.test | RUN | 0.148067 | 0.448433 | 0.660788 | 0.001732 | 0.001784 | 0.001650 |
| has_postfix_classes0_test.test | RUN | 0.145892 | 0.447407 | 0.680205 | 0.001518 | 0.001629 | 0.001435 |
| has_post_increment_test.test | RUN | 0.197200 | 1.046425 | 1.246190 | 0.001703 | 0.001668 | 0.001528 |
| has_post_decrement_test.test | RUN | 0.195350 | 1.052798 | 1.246721 | 0.001468 | 0.001516 | 0.001461 |
| has_plus_test.test | RUN | 0.199597 | 0.756829 | 1.226444 | 0.001813 | 0.001929 | 0.001597 |
| has_plus_assign_test.test | RUN | 0.204046 | 0.743708 | 1.239928 | 0.001594 | 0.001495 | 0.001437 |
| has_operator_new_test.test | RUN | 0.136001 | 0.389921 | 0.571212 | 0.001734 | 0.001826 | 0.001362 |
| has_nothrow_destructor_test.test | RUN | 0.139914 | 0.436655 | 0.612609 | 0.001388 | 0.001595 | 0.001509 |
| has_nothrow_copy_test.test | RUN | 0.134338 | 0.428880 | 0.610998 | 0.001842 | 0.001546 | 0.001541 |
| has_nothrow_constr_test.test | RUN | 0.130014 | 0.412962 | 0.612586 | 0.001820 | 0.001549 | 0.001340 |
| has_nothrow_assign_test.test | RUN | 0.133916 | 0.400852 | 0.591284 | 0.001642 | 0.001773 | 0.001209 |
| has_not_equal_to_test.test | RUN | 0.203146 | 0.993239 | 1.264458 | 0.001754 | 0.001357 | 0.001474 |
| has_negate_test.test | RUN | 0.194559 | 0.751459 | 1.170957 | 0.001814 | 0.001653 | 0.001570 |
| has_multiplies_test.test | RUN | 0.202305 | 0.779750 | 1.279787 | 0.001788 | 0.001720 | 0.001041 |
| has_multiplies_assign_test.test | RUN | 0.200648 | 0.757432 | 1.261947 | 0.001668 | 0.001798 | 0.001495 |
| has_modulus_test.test | RUN | 0.199250 | 0.745402 | 1.259552 | 0.001658 | 0.001691 | 0.001528 |
| has_modulus_assign_test.test | RUN | 0.199307 | 0.725217 | 1.200350 | 0.001717 | 0.001336 | 0.001482 |
| has_minus_test.test | RUN | 0.202312 | 0.744904 | 1.269488 | 0.001502 | 0.001376 | 0.001394 |
| has_minus_assign_test.test | RUN | 0.207877 | 0.707459 | 1.282811 | 0.001748 | 0.001750 | 0.001242 |
| has_logical_or_test.test | RUN | 0.208043 | 0.741984 | 1.239917 | 0.001591 | 0.001685 | 0.001486 |
| has_logical_not_test.test | RUN | 0.197789 | 0.734440 | 1.177073 | 0.001750 | 0.001410 | 0.001592 |
| has_logical_and_test.test | RUN | 0.205215 | 0.721765 | 1.262672 | 0.001573 | 0.001390 | 0.001413 |
| has_less_test.test | RUN | 0.198671 | 0.962634 | 1.278591 | 0.001705 | 0.001817 | 0.001297 |
| has_less_equal_test.test | RUN | 0.197640 | 0.978899 | 1.247559 | 0.001848 | 0.001592 | 0.001518 |
| has_left_shift_test.test | RUN | 0.223590 | 0.957213 | 1.545193 | 0.001826 | 0.001549 | 0.001250 |
| has_left_shift_assign_test.test | RUN | 0.202945 | 0.737197 | 1.235330 | 0.001546 | 0.001578 | 0.001502 |
| has_greater_test.test | RUN | 0.205721 | 1.028327 | 1.261197 | 0.001709 | 0.001760 | 0.001298 |
| has_greater_equal_test.test | RUN | 0.202543 | 1.008470 | 1.218024 | 0.001825 | 0.001433 | 0.001514 |
| has_equal_to_test.test | RUN | 0.199934 | 0.993965 | 1.275585 | 0.001785 | 0.001739 | 0.001311 |
| has_divides_test.test | RUN | 0.201969 | 0.765612 | 1.215402 | 0.001815 | 0.001597 | 0.001313 |
| has_divides_assign_test.test | RUN | 0.201971 | 0.762021 | 1.253549 | 0.001675 | 0.001776 | 0.001230 |
| has_dereference_test.test | RUN | 0.193344 | 0.776655 | 1.186618 | 0.001826 | 0.001743 | 0.001513 |
| has_complement_test.test | RUN | 0.199760 | 1.015461 | 1.195388 | 0.001764 | 0.001757 | 0.001449 |
| has_bit_xor_test.test | RUN | 0.183653 | 0.756444 | 1.285482 | 0.001558 | 0.001814 | 0.001142 |
| has_bit_xor_assign_test.test | RUN | 0.188353 | 0.766930 | 1.264088 | 0.001752 | 0.001675 | 0.001168 |
| has_bit_or_test.test | RUN | 0.198120 | 0.754048 | 1.240470 | 0.001718 | 0.001825 | 0.001497 |
| has_bit_or_assign_test.test | RUN | 0.194529 | 0.792606 | 1.197756 | 0.001665 | 0.001763 | 0.001467 |
| has_bit_and_test.test | RUN | 0.197160 | 0.766806 | 1.248849 | 0.001519 | 0.001414 | 0.001246 |
| has_bit_and_assign_test.test | RUN | 0.194100 | 0.778505 | 1.242467 | 0.001580 | 0.001684 | 0.001591 |
| has_binary_classes9_test.test | RUN | 0.212383 | 0.886136 | 1.331395 | 0.002005 | 0.002024 | 0.001557 |
| has_binary_classes8_test.test | RUN | 0.211218 | 0.941844 | 1.435897 | 0.001795 | 0.001545 | 0.002070 |
| has_binary_classes7_test.test | RUN | 0.210235 | 0.923997 | 1.399414 | 0.001652 | 0.001328 | 0.001118 |
| has_binary_classes6_test.test | RUN | 0.210846 | 0.919990 | 1.369580 | 0.001700 | 0.001708 | 0.001280 |
| has_binary_classes5_test.test | RUN | 0.216860 | 0.826284 | 1.374035 | 0.001814 | 0.001734 | 0.001557 |
| has_binary_classes4_test.test | RUN | 0.219702 | 0.890314 | 1.362302 | 0.001848 | 0.001727 | 0.001400 |
| has_binary_classes3_test.test | RUN | 0.219856 | 0.900526 | 1.413187 | 0.001521 | 0.001356 | 0.001457 |
| has_binary_classes2_test.test | RUN | 0.225046 | 0.897100 | 1.445118 | 0.001633 | 0.001726 | 0.001306 |
| has_binary_classes1_test.test | RUN | 0.223809 | 0.851534 | 1.420690 | 0.001712 | 0.001800 | 0.001597 |
| has_binary_classes0_test.test | RUN | 0.219889 | 0.911997 | 1.360523 | 0.001457 | 0.001676 | 0.001324 |
| function_traits_test.test | RUN | 0.110581 | 0.232788 | 0.322629 | 0.001592 | 0.001452 | 0.001295 |
| floating_point_promotion_test.test | RUN | 0.104819 | 0.228651 | 0.292735 | 0.001607 | 0.001686 | 0.001513 |
| extent_test.test | RUN | 0.105505 | 0.232609 | 0.321580 | 0.001459 | 0.001862 | 0.001417 |
| enable_if_test.test | RUN | 0.099443 | 0.208345 | 0.258146 | 0.001553 | 0.001397 | 0.001475 |
| disjunction_test.test | RUN | 0.096267 | 0.212563 | 0.257610 | 0.001454 | 0.001720 | 0.001436 |
| detected_test.test | RUN | 0.098763 | 0.208116 | 0.238120 | 0.001612 | 0.001710 | 0.001374 |
| detected_or_test.test | RUN | 0.099810 | 0.207903 | 0.254810 | 0.001556 | 0.001770 | 0.001522 |
| decay_test.test | RUN | 0.242077 | 0.760808 | 1.382950 | 0.001772 | 0.001487 | 0.001501 |
| cxx14_aliases_test.test | RUN | 0.148931 | 0.295179 | 0.367232 | 0.001649 | 0.001392 | 0.001309 |
| copy_reference_test.test | RUN | 0.096616 | 0.203566 | 0.249653 | 0.001773 | 0.001622 | 0.001488 |
| copy_cv_test.test | RUN | 0.098548 | 0.222091 | 0.281883 | 0.001601 | 0.001712 | 0.001544 |
| copy_cv_ref_test.test | RUN | 0.135681 | 0.348482 | 0.575112 | 0.001520 | 0.001793 | 0.001631 |
| conjunction_test.test | RUN | 0.094529 | 0.205789 | 0.258125 | 0.001657 | 0.001602 | 0.001434 |
| conditional_test.test | RUN | 0.099628 | 0.207561 | 0.250648 | 0.001507 | 0.001566 | 0.001655 |
| common_type_test.test | RUN | 0.126020 | 0.303668 | 0.483222 | 0.001556 | 0.001546 | 0.001400 |
| common_type_sfinae_test.test | RUN | 0.097470 | 0.195564 | 0.221999 | 0.001742 | 0.001484 | 0.001288 |
| common_type_sfinae2_test.test | RUN | 0.098231 | 0.206092 | 0.267268 | 0.001433 | 0.001635 | 0.001425 |
| common_type_6_test.test | RUN | 0.096914 | 0.205516 | 0.272130 | 0.001550 | 0.001410 | 0.001489 |
| common_type_5_test.test | RUN | 0.101539 | 0.213174 | 0.275357 | 0.001994 | 0.001593 | 0.001358 |
| common_type_4_test.test | RUN | 0.139695 | 0.231404 | 0.306101 | 0.001675 | 0.001356 | 0.001366 |
| common_type_3_test.test | RUN | 0.120885 | 0.191526 | 0.241613 | 0.001585 | 0.001642 | 0.001620 |
| common_type_2_test.test | RUN | 0.131661 | 0.297495 | 0.474385 | 0.001730 | 0.001830 | 0.001372 |
| alignment_of_test.test | RUN | 0.104522 | 0.253201 | 0.329464 | 0.002098 | 0.001664 | 0.001333 |
| alignment_of_a2_test.test | RUN | 0.106406 | 0.253840 | 0.320256 | 0.001686 | 0.001552 | 0.001462 |
| aligned_storage_test.test | RUN | 0.108053 | 0.248737 | 0.296244 | 0.001602 | 0.001817 | 0.001443 |
| aligned_storage_empy_test.test | RUN | 0.138959 | 0.280937 | 0.365299 | 0.001780 | 0.001804 | 0.001577 |
| aligned_storage_a2_test.test | RUN | 0.103393 | 0.253423 | 0.285524 | 0.001884 | 0.001913 | 0.001490 |
| add_volatile_test.test | RUN | 0.219992 | 0.681622 | 1.276582 | 0.001855 | 0.001812 | 0.001513 |
| add_rvalue_reference_test.test | RUN | 0.245785 | 0.775703 | 1.491006 | 0.001448 | 0.001341 | 0.001462 |
| add_reference_test.test | RUN | 0.236215 | 0.731022 | 1.483267 | 0.001553 | 0.001721 | 0.001502 |
| add_pointer_test.test | RUN | 0.149795 | 0.427705 | 0.756306 | 0.001550 | 0.001602 | 0.001390 |
| add_lvalue_reference_test.test | RUN | 0.234563 | 0.752617 | 1.453655 | 0.001698 | 0.001453 | 0.001393 |
| add_cv_test.test | RUN | 0.226681 | 0.703539 | 1.379941 | 0.001419 | 0.001623 | 0.001404 |
| add_const_test.test | RUN | 0.224242 | 0.698907 | 1.433176 | 0.001714 | 0.001600 | 0.001473 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.086456 | 0.191046 | 0.236975 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.091338 | 0.194433 | 0.246049 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.086526 | 0.182086 | 0.228439 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.087882 | 0.184947 | 0.218750 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.086892 | 0.186223 | 0.218780 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.087339 | 0.181238 | 0.215425 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.087330 | 0.187167 | 0.224286 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.085706 | 0.187785 | 0.223026 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.085335 | 0.185226 | 0.217981 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.085502 | 0.182178 | 0.224594 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.084226 | 0.185921 | 0.223035 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.087386 | 0.188962 | 0.226242 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.086895 | 0.178313 | 0.225407 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.083820 | 0.175362 | 0.225663 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.082584 | 0.182806 | 0.228709 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.084778 | 0.186785 | 0.232588 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.087246 | 0.184781 | 0.227125 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.088421 | 0.184291 | 0.233916 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.087909 | 0.185222 | 0.236485 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.086358 | 0.183865 | 0.235020 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.089972 | 0.179668 | 0.229468 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.087955 | 0.182277 | 0.234120 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.134995 | 0.397949 | 0.627545 | 0.001726 | 0.001463 | 0.001230 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.130874 | 0.382591 | 0.604416 | 0.001467 | 0.001402 | 0.001242 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.135110 | 0.384023 | 0.610214 | 0.001235 | 0.001329 | 0.001146 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.133710 | 0.379521 | 0.592728 | 0.001468 | 0.001687 | 0.001047 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.091262 | 0.292632 | 0.327153 | 0.001314 | 0.001248 | 0.001065 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.963× | 0.953×, 0.973× | 1.038× |
| clang | 1.006× | 1.005×, 1.008× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000934s | 0.000888s | 0.000877s | byte equality observed |
| add_cv_test.test | 10 | 0.000916s | 0.000908s | 0.000895s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000932s | 0.000904s | 0.000882s | byte equality observed |
| add_pointer_test.test | 10 | 0.000933s | 0.000897s | 0.000888s | byte equality observed |
| add_reference_test.test | 10 | 0.000930s | 0.000882s | 0.000872s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000911s | 0.000920s | 0.000893s | byte equality observed |
| add_volatile_test.test | 10 | 0.000926s | 0.000908s | 0.000874s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001005s | 0.001033s | 0.000976s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000940s | 0.000925s | 0.000886s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001015s | 0.001015s | 0.000967s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000907s | 0.000922s | 0.000866s | byte equality observed |
| alignment_of_test.test | 10 | 0.000906s | 0.000911s | 0.000862s | byte equality observed |
| common_type_2_test.test | 10 | 0.000917s | 0.000918s | 0.000885s | byte equality observed |
| common_type_3_test.test | 10 | 0.000919s | 0.000905s | 0.000882s | byte equality observed |
| common_type_4_test.test | 10 | 0.000935s | 0.000924s | 0.000904s | byte equality observed |
| common_type_5_test.test | 10 | 0.000930s | 0.000900s | 0.000870s | byte equality observed |
| common_type_6_test.test | 10 | 0.000913s | 0.000892s | 0.000905s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000910s | 0.000924s | 0.000884s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000929s | 0.000907s | 0.000883s | byte equality observed |
| common_type_test.test | 10 | 0.000931s | 0.000922s | 0.000885s | byte equality observed |
| conditional_test.test | 10 | 0.000918s | 0.000889s | 0.000875s | byte equality observed |
| conjunction_test.test | 10 | 0.000915s | 0.000895s | 0.000865s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000942s | 0.000914s | 0.000891s | byte equality observed |
| copy_cv_test.test | 10 | 0.000908s | 0.000909s | 0.000871s | byte equality observed |
| copy_reference_test.test | 10 | 0.000911s | 0.000922s | 0.000891s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000913s | 0.000906s | 0.000884s | byte equality observed |
| decay_test.test | 10 | 0.000919s | 0.000922s | 0.000879s | byte equality observed |
| detected_or_test.test | 10 | 0.000907s | 0.000893s | 0.000897s | byte equality observed |
| detected_test.test | 10 | 0.000915s | 0.000897s | 0.000886s | byte equality observed |
| disjunction_test.test | 10 | 0.000919s | 0.000906s | 0.000886s | byte equality observed |
| enable_if_test.test | 10 | 0.000925s | 0.000911s | 0.000870s | byte equality observed |
| extent_test.test | 10 | 0.000908s | 0.000895s | 0.000896s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000933s | 0.000917s | 0.000902s | byte equality observed |
| function_traits_test.test | 10 | 0.000930s | 0.000901s | 0.000888s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000905s | 0.000905s | 0.000886s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000915s | 0.000892s | 0.000892s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000926s | 0.000902s | 0.000890s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000920s | 0.000889s | 0.000876s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000915s | 0.000921s | 0.000903s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000922s | 0.000895s | 0.000881s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000917s | 0.000900s | 0.000905s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000933s | 0.000887s | 0.000884s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000937s | 0.000909s | 0.000884s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000911s | 0.000885s | 0.000896s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000913s | 0.000901s | 0.000926s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000921s | 0.000901s | 0.000912s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000910s | 0.000915s | 0.000913s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000931s | 0.000915s | 0.000878s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000902s | 0.000898s | 0.000887s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000924s | 0.000888s | 0.000867s | byte equality observed |
| has_complement_test.test | 10 | 0.000928s | 0.000918s | 0.000892s | byte equality observed |
| has_dereference_test.test | 10 | 0.000918s | 0.000898s | 0.000891s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000929s | 0.000913s | 0.000875s | byte equality observed |
| has_divides_test.test | 10 | 0.000903s | 0.000914s | 0.000905s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000936s | 0.000917s | 0.000869s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000927s | 0.000919s | 0.000880s | byte equality observed |
| has_greater_test.test | 10 | 0.000929s | 0.000911s | 0.000868s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000910s | 0.000901s | 0.000887s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000916s | 0.000925s | 0.000873s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000912s | 0.000894s | 0.000883s | byte equality observed |
| has_less_test.test | 10 | 0.000930s | 0.000907s | 0.000879s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000924s | 0.000911s | 0.000889s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000915s | 0.000902s | 0.000893s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000920s | 0.000917s | 0.000854s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000917s | 0.000910s | 0.000883s | byte equality observed |
| has_minus_test.test | 10 | 0.000915s | 0.000897s | 0.000874s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000905s | 0.000917s | 0.000907s | byte equality observed |
| has_modulus_test.test | 10 | 0.000917s | 0.000882s | 0.000883s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000901s | 0.000919s | 0.000883s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000916s | 0.000908s | 0.000866s | byte equality observed |
| has_negate_test.test | 10 | 0.000922s | 0.000890s | 0.000879s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000899s | 0.000904s | 0.000863s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000931s | 0.000896s | 0.000900s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000910s | 0.000896s | 0.000915s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000918s | 0.000941s | 0.000898s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000921s | 0.000910s | 0.000888s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000935s | 0.000914s | 0.000897s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000907s | 0.000904s | 0.000896s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000928s | 0.000937s | 0.000887s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000926s | 0.000901s | 0.000912s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000926s | 0.000907s | 0.000878s | byte equality observed |
| has_plus_test.test | 10 | 0.000907s | 0.000896s | 0.000902s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000921s | 0.000880s | 0.000892s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000939s | 0.000909s | 0.000891s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000909s | 0.000877s | 0.000895s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000938s | 0.000893s | 0.000860s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000915s | 0.000927s | 0.000889s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000927s | 0.000910s | 0.000903s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000923s | 0.000883s | 0.000880s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000923s | 0.000891s | 0.000884s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000932s | 0.000892s | 0.000904s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000919s | 0.000898s | 0.000890s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000939s | 0.000904s | 0.000870s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000928s | 0.000907s | 0.000882s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000931s | 0.000887s | 0.000869s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000915s | 0.000898s | 0.000887s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000979s | 0.000965s | 0.000942s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000966s | 0.000945s | 0.000927s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000977s | 0.000964s | 0.000952s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000917s | 0.000880s | 0.000872s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000912s | 0.000915s | 0.000890s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000932s | 0.000917s | 0.000886s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000913s | 0.000927s | 0.000892s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000916s | 0.000943s | 0.000891s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000925s | 0.000908s | 0.000880s | byte equality observed |
| integral_constant_test.test | 10 | 0.000457s | 0.000444s | 0.000889s | byte equality observed |
| is_abstract_test.test | 10 | 0.000939s | 0.000911s | 0.000906s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000921s | 0.000905s | 0.000893s | byte equality observed |
| is_array_test.test | 10 | 0.000925s | 0.000920s | 0.000889s | byte equality observed |
| is_assignable_test.test | 10 | 0.000920s | 0.000918s | 0.000873s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000931s | 0.000890s | 0.000881s | byte equality observed |
| is_base_of_test.test | 10 | 0.000929s | 0.000901s | 0.000886s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000939s | 0.000894s | 0.000896s | byte equality observed |
| is_class_test.test | 10 | 0.000931s | 0.000892s | 0.000885s | byte equality observed |
| is_complete_test.test | 10 | 0.000922s | 0.000905s | 0.000877s | byte equality observed |
| is_complex_test.test | 10 | 0.000911s | 0.000914s | 0.000877s | byte equality observed |
| is_compound_test.test | 10 | 0.000933s | 0.000904s | 0.000894s | byte equality observed |
| is_const_test.test | 10 | 0.000907s | 0.000918s | 0.000875s | byte equality observed |
| is_constructible_test.test | 10 | 0.000920s | 0.000927s | 0.000901s | byte equality observed |
| is_convertible_test.test | 10 | 0.000927s | 0.000903s | 0.000890s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000925s | 0.000884s | 0.000914s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000895s | 0.000923s | 0.000888s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000909s | 0.000894s | 0.000896s | byte equality observed |
| is_destructible_test.test | 10 | 0.000930s | 0.000909s | 0.000889s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000916s | 0.000916s | 0.000887s | byte equality observed |
| is_detected_test.test | 10 | 0.000923s | 0.000892s | 0.000889s | byte equality observed |
| is_empty_test.test | 10 | 0.000906s | 0.000889s | 0.000898s | byte equality observed |
| is_enum_test.test | 10 | 0.000915s | 0.000945s | 0.000908s | byte equality observed |
| is_final_test.test | 10 | 0.000916s | 0.000874s | 0.000878s | byte equality observed |
| is_float_test.test | 10 | 0.000905s | 0.000917s | 0.000899s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000905s | 0.000903s | 0.000887s | byte equality observed |
| is_function_test.test | 10 | 0.000925s | 0.000918s | 0.000875s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000926s | 0.000891s | 0.000894s | byte equality observed |
| is_integral_test.test | 10 | 0.000908s | 0.000924s | 0.000889s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000906s | 0.000913s | 0.000881s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000907s | 0.000931s | 0.000894s | byte equality observed |
| is_member_func_test.test | 10 | 0.000932s | 0.000897s | 0.000869s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000906s | 0.000917s | 0.000910s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000908s | 0.000906s | 0.000877s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000917s | 0.000901s | 0.000890s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000910s | 0.000909s | 0.000897s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000913s | 0.000914s | 0.000891s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000904s | 0.000925s | 0.000882s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000936s | 0.000904s | 0.000891s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000908s | 0.000902s | 0.000885s | byte equality observed |
| is_object_test.test | 10 | 0.000919s | 0.000925s | 0.000891s | byte equality observed |
| is_pod_test.test | 10 | 0.000898s | 0.000903s | 0.000881s | byte equality observed |
| is_pointer_test.test | 10 | 0.000914s | 0.000901s | 0.000891s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000920s | 0.000916s | 0.000867s | byte equality observed |
| is_reference_test.test | 10 | 0.000909s | 0.000902s | 0.000902s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000909s | 0.000923s | 0.000886s | byte equality observed |
| is_same_test.test | 10 | 0.000926s | 0.000936s | 0.000891s | byte equality observed |
| is_scalar_test.test | 10 | 0.000913s | 0.000930s | 0.000886s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000922s | 0.000944s | 0.000895s | byte equality observed |
| is_signed_test.test | 10 | 0.000939s | 0.000933s | 0.000859s | byte equality observed |
| is_stateless_test.test | 10 | 0.000915s | 0.000911s | 0.000890s | byte equality observed |
| is_swappable_test.test | 10 | 0.000924s | 0.000926s | 0.000887s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000964s | 0.000985s | 0.000901s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000924s | 0.000943s | 0.000888s | byte equality observed |
| is_union_test.test | 10 | 0.000943s | 0.000940s | 0.000890s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000908s | 0.000921s | 0.000895s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000916s | 0.000942s | 0.000925s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000907s | 0.000923s | 0.000888s | byte equality observed |
| is_void_test.test | 10 | 0.000934s | 0.000939s | 0.000919s | byte equality observed |
| is_volatile_test.test | 10 | 0.000912s | 0.000927s | 0.000860s | byte equality observed |
| make_signed_test.test | 10 | 0.000912s | 0.000927s | 0.000910s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000928s | 0.000917s | 0.000882s | byte equality observed |
| make_void_test.test | 10 | 0.000924s | 0.000933s | 0.000896s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000457s | 0.000461s | 0.000905s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000459s | 0.000467s | 0.000886s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000445s | 0.000456s | 0.000871s | byte equality observed |
| negation_test.test | 10 | 0.001035s | 0.001013s | 0.000884s | byte equality observed |
| promote_basic_test.test | 10 | 0.000446s | 0.000441s | 0.000869s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000457s | 0.000446s | 0.000884s | byte equality observed |
| promote_enum_test.test | 10 | 0.000451s | 0.000451s | 0.000879s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000442s | 0.000462s | 0.000895s | byte equality observed |
| rank_test.test | 10 | 0.000985s | 0.000964s | 0.000895s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000946s | 0.000925s | 0.000902s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000919s | 0.000911s | 0.000886s | byte equality observed |
| remove_const_test.test | 10 | 0.000918s | 0.000902s | 0.000902s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000930s | 0.000940s | 0.000882s | byte equality observed |
| remove_cv_test.test | 10 | 0.000921s | 0.000935s | 0.000870s | byte equality observed |
| remove_extent_test.test | 10 | 0.000940s | 0.000921s | 0.000896s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000910s | 0.000929s | 0.000867s | byte equality observed |
| remove_reference_test.test | 10 | 0.000915s | 0.000952s | 0.000878s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000935s | 0.000966s | 0.000878s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000906s | 0.000977s | 0.000875s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000935s | 0.000991s | 0.000872s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000931s | 0.000956s | 0.000871s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000920s | 0.000991s | 0.000884s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000927s | 0.000970s | 0.000868s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000963s | 0.000995s | 0.000883s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000916s | 0.000972s | 0.000863s | byte equality observed |
| type_identity_test.test | 10 | 0.000937s | 0.000969s | 0.000882s | byte equality observed |
| type_traits_test.test | 10 | 0.000449s | 0.000476s | 0.000866s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001048s | 0.001127s | 0.000978s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
