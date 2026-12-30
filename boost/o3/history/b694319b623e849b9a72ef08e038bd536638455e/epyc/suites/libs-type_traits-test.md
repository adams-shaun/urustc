# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.124589 | 0.319771 | 0.495239 | 0.001810 | 0.001339 | 0.001704 |
| type_traits_test.test | RUN | 0.165420 | 0.332814 | 0.502228 | 0.000591 | 0.000534 | 0.001297 |
| type_identity_test.test | RUN | 0.339276 | 1.148466 | 2.930788 | 0.001662 | 0.001669 | 0.001597 |
| tricky_rvalue_test.test | RUN | 0.112196 | 0.257841 | 0.386594 | 0.001381 | 0.001706 | 0.001511 |
| tricky_partial_spec_test.test | RUN | 0.138524 | 0.371961 | 0.664708 | 0.001442 | 0.001557 | 0.001704 |
| tricky_is_enum_test.test | RUN | 0.109093 | 0.236029 | 0.353904 | 0.001480 | 0.001674 | 0.001564 |
| tricky_incomplete_type_test.test | RUN | 0.175576 | 0.374270 | 0.573060 | 0.001462 | 0.001692 | 0.001514 |
| tricky_function_type_test.test | RUN | 0.149300 | 0.381093 | 0.689271 | 0.001644 | 0.001692 | 0.001584 |
| tricky_add_pointer_test.test | RUN | 0.224698 | 0.698164 | 1.647222 | 0.001739 | 0.001828 | 0.001608 |
| tricky_abstract_type_test.test | RUN | 0.109613 | 0.258715 | 0.372098 | 0.001620 | 0.001599 | 0.001626 |
| remove_volatile_test.test | RUN | 0.310877 | 0.978783 | 2.545143 | 0.001739 | 0.001772 | 0.001648 |
| remove_reference_test.test | RUN | 0.310825 | 1.030101 | 2.671853 | 0.001764 | 0.001708 | 0.001599 |
| remove_pointer_test.test | RUN | 0.334022 | 1.115270 | 2.863996 | 0.001686 | 0.001817 | 0.001499 |
| remove_extent_test.test | RUN | 0.323936 | 1.064414 | 2.711152 | 0.001681 | 0.001725 | 0.001678 |
| remove_cv_test.test | RUN | 0.314944 | 1.043387 | 2.685629 | 0.001725 | 0.001788 | 0.001628 |
| remove_cv_ref_test.test | RUN | 0.676499 | 2.485219 | 6.631820 | 0.001305 | 0.001694 | 0.001649 |
| remove_const_test.test | RUN | 0.311201 | 0.994936 | 2.609104 | 0.001448 | 0.001792 | 0.001635 |
| remove_bounds_test.test | RUN | 0.323805 | 1.044113 | 2.708308 | 0.001666 | 0.001651 | 0.001561 |
| remove_all_extents_test.test | RUN | 0.323587 | 1.078140 | 2.631397 | 0.001704 | 0.001511 | 0.001464 |
| rank_test.test | RUN | 0.116434 | 0.266776 | 0.397934 | 0.001676 | 0.001795 | 0.001589 |
| promote_mpl_test.test | RUN | 0.090412 | 0.228218 | 0.276225 | 0.000572 | 0.000599 | 0.001658 |
| promote_enum_test.test | RUN | 0.021807 | 0.061233 | 0.070000 | 0.000677 | 0.000668 | 0.001484 |
| promote_enum_msvc_bug_test.test | RUN | 0.019177 | 0.049945 | 0.057637 | 0.000612 | 0.000603 | 0.001527 |
| promote_basic_test.test | RUN | 0.024791 | 0.065583 | 0.073387 | 0.000671 | 0.000591 | 0.001614 |
| negation_test.test | RUN | 0.107257 | 0.235111 | 0.354475 | 0.001544 | 0.001321 | 0.001468 |
| mpl_interop_test3.test | RUN | 0.086934 | 0.226686 | 0.259322 | 0.000611 | 0.000578 | 0.001662 |
| mpl_interop_test2.test | RUN | 0.032018 | 0.061504 | 0.063928 | 0.000623 | 0.000625 | 0.001192 |
| mpl_interop_test1.test | RUN | 0.017632 | 0.046721 | 0.044708 | 0.000561 | 0.000682 | 0.001539 |
| make_void_test.test | RUN | 0.112102 | 0.256962 | 0.409767 | 0.001666 | 0.001556 | 0.001599 |
| make_unsigned_test.test | RUN | 0.133872 | 0.338844 | 0.573109 | 0.001621 | 0.001616 | 0.001457 |
| make_signed_test.test | RUN | 0.133046 | 0.337258 | 0.521861 | 0.001560 | 0.001554 | 0.001708 |
| is_volatile_test.test | RUN | 0.115354 | 0.289291 | 0.429419 | 0.001159 | 0.001593 | 0.001545 |
| is_void_test.test | RUN | 0.113155 | 0.271117 | 0.422506 | 0.001728 | 0.001642 | 0.001615 |
| is_virtual_base_of_test.test | RUN | 0.130998 | 0.325946 | 0.572300 | 0.001383 | 0.001538 | 0.001723 |
| is_unsigned_test.test | RUN | 0.114967 | 0.283570 | 0.423132 | 0.001454 | 0.001551 | 0.001486 |
| is_unscoped_enum_test.test | RUN | 0.110622 | 0.256454 | 0.360372 | 0.001708 | 0.001383 | 0.001563 |
| is_union_test.test | RUN | 0.123757 | 0.313417 | 0.519920 | 0.001396 | 0.001630 | 0.001498 |
| is_unbounded_array_test.test | RUN | 0.114679 | 0.269855 | 0.403631 | 0.001554 | 0.001787 | 0.001410 |
| is_trivially_copyable_test.test | RUN | 0.184935 | 0.554087 | 1.043516 | 0.001563 | 0.001651 | 0.001428 |
| is_swappable_test.test | RUN | 0.147897 | 0.417888 | 0.790601 | 0.001490 | 0.001705 | 0.001754 |
| is_stateless_test.test | RUN | 0.173246 | 0.489783 | 0.868335 | 0.001356 | 0.001654 | 0.001658 |
| is_signed_test.test | RUN | 0.116966 | 0.291525 | 0.443934 | 0.001658 | 0.001535 | 0.001672 |
| is_scoped_enum_test.test | RUN | 0.114135 | 0.245321 | 0.358531 | 0.001455 | 0.001464 | 0.001553 |
| is_scalar_test.test | RUN | 0.149874 | 0.449428 | 0.784485 | 0.001626 | 0.001719 | 0.001353 |
| is_same_test.test | RUN | 0.113394 | 0.266256 | 0.368787 | 0.001676 | 0.001480 | 0.001756 |
| is_rvalue_reference_test.test | RUN | 0.117137 | 0.291628 | 0.468404 | 0.001274 | 0.001478 | 0.001347 |
| is_reference_test.test | RUN | 0.120971 | 0.295868 | 0.463106 | 0.001509 | 0.001584 | 0.001738 |
| is_polymorphic_test.test | RUN | 0.121912 | 0.308491 | 0.506177 | 0.001600 | 0.001498 | 0.001571 |
| is_pointer_test.test | RUN | 0.121293 | 0.308013 | 0.502984 | 0.001712 | 0.001648 | 0.001789 |
| is_pod_test.test | RUN | 0.159679 | 0.503559 | 0.887245 | 0.001534 | 0.001714 | 0.001690 |
| is_object_test.test | RUN | 0.113088 | 0.252833 | 0.387905 | 0.001214 | 0.001742 | 0.001501 |
| is_nothrow_swappable_test.test | RUN | 0.159006 | 0.463779 | 0.848104 | 0.001718 | 0.001705 | 0.001645 |
| is_nothrow_move_constructible_test.test | RUN | 0.156352 | 0.482809 | 0.897290 | 0.001447 | 0.001402 | 0.001536 |
| is_nothrow_move_assignable_test.test | RUN | 0.156042 | 0.487960 | 0.925714 | 0.001435 | 0.001656 | 0.001460 |
| is_noncopyable_test.test | RUN | 0.109684 | 0.272160 | 0.352987 | 0.001516 | 0.001351 | 0.001465 |
| is_member_pointer_test.test | RUN | 0.114068 | 0.268885 | 0.379359 | 0.001616 | 0.001574 | 0.001695 |
| is_member_obj_test.test | RUN | 0.114768 | 0.272146 | 0.409204 | 0.001538 | 0.001510 | 0.001538 |
| is_member_func_test.test | RUN | 0.117828 | 0.274024 | 0.436358 | 0.001566 | 0.001502 | 0.001628 |
| is_lvalue_reference_test.test | RUN | 0.120068 | 0.289383 | 0.464723 | 0.001443 | 0.001559 | 0.001528 |
| is_list_constructible_test.test | RUN | 0.143749 | 0.348195 | 0.508113 | 0.001680 | 0.001468 | 0.001562 |
| is_integral_test.test | RUN | 0.145563 | 0.417199 | 0.750767 | 0.001652 | 0.001685 | 0.001468 |
| is_fundamental_test.test | RUN | 0.147181 | 0.434460 | 0.767646 | 0.001449 | 0.001736 | 0.001330 |
| is_function_test.test | RUN | 0.116201 | 0.282395 | 0.428532 | 0.001472 | 0.001556 | 0.001555 |
| is_floating_point_test.test | RUN | 0.121035 | 0.300639 | 0.496439 | 0.001533 | 0.001537 | 0.001445 |
| is_float_test.test | RUN | 0.120505 | 0.309884 | 0.504554 | 0.001569 | 0.001699 | 0.001438 |
| is_final_test.test | RUN | 0.120673 | 0.311639 | 0.512690 | 0.001319 | 0.001616 | 0.001540 |
| is_enum_test.test | RUN | 0.111104 | 0.255084 | 0.389898 | 0.001347 | 0.001493 | 0.001363 |
| is_empty_test.test | RUN | 0.119002 | 0.279011 | 0.449493 | 0.001622 | 0.001710 | 0.001382 |
| is_detected_test.test | RUN | 0.109277 | 0.240747 | 0.352388 | 0.001620 | 0.001669 | 0.001576 |
| is_detected_exact_test.test | RUN | 0.108499 | 0.242833 | 0.353102 | 0.001575 | 0.001513 | 0.001462 |
| is_destructible_test.test | RUN | 0.149344 | 0.463177 | 0.898982 | 0.001248 | 0.001819 | 0.001290 |
| is_default_constr_test.test | RUN | 0.109962 | 0.486438 | 0.910097 | 0.001343 | 0.001594 | 0.001531 |
| is_copy_constructible_test.test | RUN | 0.169188 | 0.520638 | 0.984215 | 0.001292 | 0.001535 | 0.001619 |
| is_copy_assignable_test.test | RUN | 0.168898 | 0.499845 | 0.973063 | 0.001399 | 0.001372 | 0.001508 |
| is_convertible_test.test | RUN | 0.159894 | 0.438416 | 0.770847 | 0.001465 | 0.001780 | 0.001607 |
| is_constructible_test.test | RUN | 0.128462 | 0.322563 | 0.545202 | 0.001482 | 0.001800 | 0.001434 |
| is_const_test.test | RUN | 0.112856 | 0.285039 | 0.466245 | 0.001456 | 0.001541 | 0.001504 |
| is_compound_test.test | RUN | 0.105817 | 0.253659 | 0.377305 | 0.001702 | 0.001427 | 0.001657 |
| is_complex_test.test | RUN | 0.141345 | 0.325526 | 0.461803 | 0.001231 | 0.001790 | 0.001790 |
| is_complete_test.test | RUN | 0.127272 | 0.340462 | 0.573408 | 0.001456 | 0.001386 | 0.001415 |
| is_class_test.test | RUN | 0.120388 | 0.292229 | 0.475294 | 0.001508 | 0.001543 | 0.001520 |
| is_bounded_array_test.test | RUN | 0.113505 | 0.275648 | 0.371127 | 0.001607 | 0.001698 | 0.001582 |
| is_base_of_test.test | RUN | 0.119723 | 0.292201 | 0.458318 | 0.001234 | 0.001762 | 0.001696 |
| is_base_and_derived_test.test | RUN | 0.118207 | 0.282643 | 0.485826 | 0.001446 | 0.001534 | 0.001577 |
| is_assignable_test.test | RUN | 0.146986 | 0.403476 | 0.734524 | 0.001419 | 0.001566 | 0.001615 |
| is_array_test.test | RUN | 0.117300 | 0.277192 | 0.435205 | 0.001720 | 0.001501 | 0.001619 |
| is_arithmetic_test.test | RUN | 0.146515 | 0.416045 | 0.747858 | 0.001460 | 0.001731 | 0.001638 |
| is_abstract_test.test | RUN | 0.262115 | 1.147634 | 2.533561 | 0.001666 | 0.001579 | 0.001520 |
| integral_constant_test.test | RUN | 0.017845 | 0.049523 | 0.046329 | 0.000632 | 0.000775 | 0.001438 |
| has_virtual_destructor_test.test | RUN | 0.125483 | 0.320336 | 0.550522 | 0.001635 | 0.001772 | 0.001570 |
| has_unary_plus_test.test | RUN | 0.241119 | 1.217322 | 1.925445 | 0.001760 | 0.001797 | 0.001636 |
| has_unary_minus_test.test | RUN | 0.243069 | 1.245804 | 1.919942 | 0.001525 | 0.001671 | 0.001678 |
| has_trivial_move_constructor_test.test | RUN | 0.165602 | 0.503321 | 0.943708 | 0.001727 | 0.001428 | 0.001561 |
| has_trivial_move_assign_test.test | RUN | 0.163159 | 0.474323 | 0.855479 | 0.001682 | 0.001734 | 0.001676 |
| has_trivial_destructor_test.test | RUN | 0.164976 | 0.468521 | 0.878040 | 0.001745 | 0.001218 | 0.001491 |
| has_trivial_copy_test.test | RUN | 0.166372 | 0.536415 | 0.981566 | 0.001712 | 0.001548 | 0.001649 |
| has_trivial_constr_test.test | RUN | 0.168213 | 0.515063 | 0.977284 | 0.001538 | 0.001671 | 0.001702 |
| has_trivial_assign_test.test | RUN | 0.168693 | 0.523432 | 0.952776 | 0.001926 | 0.001893 | 0.001793 |
| has_right_shift_test.test | RUN | 0.239025 | 0.966344 | 2.048560 | 0.001790 | 0.001780 | 0.001518 |
| has_right_shift_assign_test.test | RUN | 0.248946 | 0.875575 | 1.939157 | 0.001433 | 0.001556 | 0.001656 |
| has_prefix_classes3_test.test | RUN | 0.184577 | 0.548248 | 1.023963 | 0.001534 | 0.001733 | 0.001689 |
| has_prefix_classes2_test.test | RUN | 0.179687 | 0.544695 | 0.995161 | 0.001644 | 0.001405 | 0.001590 |
| has_prefix_classes1_test.test | RUN | 0.179288 | 0.530584 | 0.987937 | 0.001534 | 0.001670 | 0.001572 |
| has_prefix_classes0_test.test | RUN | 0.181006 | 0.539302 | 0.985824 | 0.001736 | 0.001744 | 0.001616 |
| has_pre_increment_test.test | RUN | 0.245016 | 1.239721 | 1.953826 | 0.001548 | 0.001654 | 0.001650 |
| has_pre_decrement_test.test | RUN | 0.247553 | 1.234532 | 1.915727 | 0.001742 | 0.001395 | 0.001500 |
| has_postfix_classes3_test.test | RUN | 0.179020 | 0.529607 | 0.985361 | 0.001710 | 0.001516 | 0.001612 |
| has_postfix_classes2_test.test | RUN | 0.175719 | 0.519032 | 0.965264 | 0.001786 | 0.001401 | 0.001603 |
| has_postfix_classes1_test.test | RUN | 0.177131 | 0.532184 | 1.011388 | 0.001520 | 0.001660 | 0.001684 |
| has_postfix_classes0_test.test | RUN | 0.176902 | 0.553217 | 1.028289 | 0.001712 | 0.001872 | 0.001706 |
| has_post_increment_test.test | RUN | 0.251522 | 1.269414 | 1.940515 | 0.001798 | 0.001526 | 0.001600 |
| has_post_decrement_test.test | RUN | 0.251169 | 1.286229 | 1.972052 | 0.001555 | 0.001791 | 0.001569 |
| has_plus_test.test | RUN | 0.248564 | 0.885724 | 1.931525 | 0.001607 | 0.001528 | 0.001534 |
| has_plus_assign_test.test | RUN | 0.258539 | 0.873910 | 1.980680 | 0.001744 | 0.003693 | 0.001582 |
| has_operator_new_test.test | RUN | 0.164342 | 0.504372 | 0.836232 | 0.001508 | 0.001480 | 0.001703 |
| has_nothrow_destructor_test.test | RUN | 0.166288 | 0.559723 | 0.969693 | 0.001568 | 0.001623 | 0.001351 |
| has_nothrow_copy_test.test | RUN | 0.166437 | 0.528976 | 0.923219 | 0.001622 | 0.001447 | 0.001540 |
| has_nothrow_constr_test.test | RUN | 0.158498 | 0.483049 | 0.900430 | 0.001719 | 0.001712 | 0.001600 |
| has_nothrow_assign_test.test | RUN | 0.157400 | 0.472598 | 0.913453 | 0.001670 | 0.001797 | 0.001578 |
| has_not_equal_to_test.test | RUN | 0.249861 | 1.183420 | 1.979178 | 0.001731 | 0.001628 | 0.001739 |
| has_negate_test.test | RUN | 0.242032 | 0.860374 | 1.795089 | 0.001686 | 0.001774 | 0.001687 |
| has_multiplies_test.test | RUN | 0.240306 | 0.936714 | 1.983841 | 0.001589 | 0.001690 | 0.001310 |
| has_multiplies_assign_test.test | RUN | 0.242868 | 0.918026 | 1.950475 | 0.001761 | 0.001698 | 0.001581 |
| has_modulus_test.test | RUN | 0.234881 | 0.886908 | 1.926174 | 0.001551 | 0.001782 | 0.001571 |
| has_modulus_assign_test.test | RUN | 0.251856 | 0.919309 | 1.910674 | 0.001786 | 0.001543 | 0.001756 |
| has_minus_test.test | RUN | 0.250565 | 0.908514 | 1.987722 | 0.001745 | 0.001647 | 0.001310 |
| has_minus_assign_test.test | RUN | 0.251736 | 0.916673 | 1.989037 | 0.001513 | 0.001723 | 0.001513 |
| has_logical_or_test.test | RUN | 0.244026 | 0.886456 | 1.950603 | 0.001721 | 0.001808 | 0.001598 |
| has_logical_not_test.test | RUN | 0.236417 | 0.899700 | 1.861957 | 0.001559 | 0.001628 | 0.001594 |
| has_logical_and_test.test | RUN | 0.244580 | 0.904630 | 1.985021 | 0.001587 | 0.001650 | 0.001430 |
| has_less_test.test | RUN | 0.244834 | 1.222121 | 1.990576 | 0.001738 | 0.001678 | 0.001604 |
| has_less_equal_test.test | RUN | 0.244508 | 1.199077 | 1.931572 | 0.001639 | 0.001508 | 0.001626 |
| has_left_shift_test.test | RUN | 0.267937 | 1.142976 | 2.415642 | 0.001643 | 0.001844 | 0.001561 |
| has_left_shift_assign_test.test | RUN | 0.242851 | 0.882092 | 1.973110 | 0.001469 | 0.001726 | 0.001713 |
| has_greater_test.test | RUN | 0.253266 | 1.220390 | 1.980526 | 0.001627 | 0.001691 | 0.001627 |
| has_greater_equal_test.test | RUN | 0.253484 | 1.242090 | 1.893621 | 0.001711 | 0.001646 | 0.001588 |
| has_equal_to_test.test | RUN | 0.255715 | 1.236931 | 1.979932 | 0.001477 | 0.001454 | 0.001418 |
| has_divides_test.test | RUN | 0.245124 | 0.863621 | 1.909637 | 0.001496 | 0.001807 | 0.001524 |
| has_divides_assign_test.test | RUN | 0.248455 | 0.918299 | 1.958597 | 0.001734 | 0.001602 | 0.001670 |
| has_dereference_test.test | RUN | 0.247379 | 0.880123 | 1.855939 | 0.001635 | 0.001762 | 0.001605 |
| has_complement_test.test | RUN | 0.244507 | 1.225824 | 1.941873 | 0.001646 | 0.001704 | 0.001676 |
| has_bit_xor_test.test | RUN | 0.234844 | 0.918936 | 1.905139 | 0.001421 | 0.001706 | 0.001319 |
| has_bit_xor_assign_test.test | RUN | 0.241496 | 0.926542 | 1.953399 | 0.001742 | 0.001586 | 0.001624 |
| has_bit_or_test.test | RUN | 0.244142 | 0.895886 | 1.921086 | 0.001688 | 0.001761 | 0.001664 |
| has_bit_or_assign_test.test | RUN | 0.240576 | 0.926227 | 1.960060 | 0.001689 | 0.001702 | 0.001518 |
| has_bit_and_test.test | RUN | 0.244251 | 0.896019 | 1.914718 | 0.001426 | 0.001846 | 0.001645 |
| has_bit_and_assign_test.test | RUN | 0.241191 | 0.918227 | 1.951420 | 0.001731 | 0.001643 | 0.001648 |
| has_binary_classes9_test.test | RUN | 0.262605 | 1.048970 | 2.094772 | 0.001538 | 0.001779 | 0.001539 |
| has_binary_classes8_test.test | RUN | 0.272260 | 1.070838 | 2.095595 | 0.001618 | 0.001594 | 0.001621 |
| has_binary_classes7_test.test | RUN | 0.257484 | 1.040816 | 2.169066 | 0.001548 | 0.001747 | 0.001590 |
| has_binary_classes6_test.test | RUN | 0.262426 | 1.042872 | 2.166937 | 0.001728 | 0.001677 | 0.001609 |
| has_binary_classes5_test.test | RUN | 0.266787 | 1.017713 | 2.111225 | 0.001532 | 0.001820 | 0.001595 |
| has_binary_classes4_test.test | RUN | 0.264883 | 1.078969 | 2.118466 | 0.001542 | 0.001624 | 0.001545 |
| has_binary_classes3_test.test | RUN | 0.266846 | 1.055650 | 2.147860 | 0.001467 | 0.001793 | 0.001543 |
| has_binary_classes2_test.test | RUN | 0.269948 | 1.094360 | 2.128320 | 0.001739 | 0.001916 | 0.001629 |
| has_binary_classes1_test.test | RUN | 0.268007 | 1.055184 | 2.128804 | 0.001543 | 0.001629 | 0.001665 |
| has_binary_classes0_test.test | RUN | 0.266819 | 1.082855 | 2.088334 | 0.001596 | 0.001628 | 0.001656 |
| function_traits_test.test | RUN | 0.121371 | 0.288693 | 0.442359 | 0.001571 | 0.001626 | 0.001364 |
| floating_point_promotion_test.test | RUN | 0.113479 | 0.273251 | 0.409981 | 0.001760 | 0.001672 | 0.001683 |
| extent_test.test | RUN | 0.117916 | 0.281944 | 0.446766 | 0.001574 | 0.001616 | 0.001446 |
| enable_if_test.test | RUN | 0.107923 | 0.238785 | 0.349212 | 0.001584 | 0.001519 | 0.001400 |
| disjunction_test.test | RUN | 0.109395 | 0.245474 | 0.388104 | 0.001662 | 0.001529 | 0.001610 |
| detected_test.test | RUN | 0.109489 | 0.237704 | 0.351977 | 0.001645 | 0.001518 | 0.001549 |
| detected_or_test.test | RUN | 0.110445 | 0.255841 | 0.384132 | 0.001809 | 0.001561 | 0.001538 |
| decay_test.test | RUN | 0.297083 | 0.976252 | 2.302513 | 0.001474 | 0.001624 | 0.001436 |
| cxx14_aliases_test.test | RUN | 0.184217 | 0.381197 | 0.569686 | 0.001572 | 0.001669 | 0.001457 |
| copy_reference_test.test | RUN | 0.109237 | 0.244533 | 0.377832 | 0.001297 | 0.001571 | 0.001566 |
| copy_cv_test.test | RUN | 0.114084 | 0.260157 | 0.430493 | 0.001705 | 0.001468 | 0.001563 |
| copy_cv_ref_test.test | RUN | 0.165376 | 0.441360 | 0.884588 | 0.001506 | 0.001605 | 0.001603 |
| conjunction_test.test | RUN | 0.108664 | 0.256274 | 0.385157 | 0.001675 | 0.001508 | 0.001394 |
| conditional_test.test | RUN | 0.110315 | 0.245762 | 0.374664 | 0.001488 | 0.001657 | 0.001649 |
| common_type_test.test | RUN | 0.148741 | 0.383151 | 0.750021 | 0.001571 | 0.001538 | 0.001333 |
| common_type_sfinae_test.test | RUN | 0.110381 | 0.230677 | 0.309153 | 0.001694 | 0.001475 | 0.001570 |
| common_type_sfinae2_test.test | RUN | 0.114707 | 0.259221 | 0.335199 | 0.001428 | 0.001447 | 0.001505 |
| common_type_6_test.test | RUN | 0.113053 | 0.252148 | 0.366854 | 0.001494 | 0.001381 | 0.001561 |
| common_type_5_test.test | RUN | 0.116010 | 0.254571 | 0.380447 | 0.001768 | 0.001660 | 0.001571 |
| common_type_4_test.test | RUN | 0.125972 | 0.287822 | 0.430730 | 0.001466 | 0.001635 | 0.001196 |
| common_type_3_test.test | RUN | 0.110499 | 0.231275 | 0.337258 | 0.001503 | 0.001294 | 0.001533 |
| common_type_2_test.test | RUN | 0.150012 | 0.374376 | 0.717821 | 0.001296 | 0.001639 | 0.001384 |
| alignment_of_test.test | RUN | 0.117105 | 0.305025 | 0.463458 | 0.001751 | 0.001702 | 0.001597 |
| alignment_of_a2_test.test | RUN | 0.120157 | 0.297484 | 0.464457 | 0.001457 | 0.001403 | 0.001178 |
| aligned_storage_test.test | RUN | 0.123358 | 0.296654 | 0.420773 | 0.001619 | 0.001598 | 0.001614 |
| aligned_storage_empy_test.test | RUN | 0.141387 | 0.339806 | 0.566421 | 0.001566 | 0.001788 | 0.001551 |
| aligned_storage_a2_test.test | RUN | 0.122449 | 0.287978 | 0.417816 | 0.001690 | 0.001847 | 0.001779 |
| add_volatile_test.test | RUN | 0.273967 | 0.859213 | 2.149206 | 0.001554 | 0.001702 | 0.001620 |
| add_rvalue_reference_test.test | RUN | 0.304962 | 0.983860 | 2.483913 | 0.001714 | 0.001453 | 0.001590 |
| add_reference_test.test | RUN | 0.299585 | 0.946857 | 2.413856 | 0.001494 | 0.001631 | 0.001621 |
| add_pointer_test.test | RUN | 0.194997 | 0.544436 | 1.263292 | 0.001487 | 0.001540 | 0.001668 |
| add_lvalue_reference_test.test | RUN | 0.307443 | 0.970451 | 2.491088 | 0.001482 | 0.001639 | 0.001556 |
| add_cv_test.test | RUN | 0.285665 | 0.875407 | 2.344507 | 0.001506 | 0.001345 | 0.001309 |
| add_const_test.test | RUN | 0.289463 | 0.882462 | 2.278662 | 0.001498 | 0.001422 | 0.001727 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.107224 | 0.233361 | 0.335823 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.107233 | 0.237012 | 0.348314 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.102550 | 0.216954 | 0.334004 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.104357 | 0.224700 | 0.310915 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.105302 | 0.216347 | 0.291638 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.104573 | 0.213662 | 0.326341 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.104338 | 0.227961 | 0.327542 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.101997 | 0.222893 | 0.315282 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.101650 | 0.210220 | 0.327821 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.101154 | 0.210579 | 0.329586 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.101542 | 0.220269 | 0.314165 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.104263 | 0.224233 | 0.313819 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.103482 | 0.226958 | 0.328536 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.102737 | 0.226776 | 0.333251 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.100887 | 0.224944 | 0.314053 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.103320 | 0.225828 | 0.317175 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.105471 | 0.226271 | 0.329861 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.104907 | 0.230409 | 0.334772 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.102292 | 0.229084 | 0.316889 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.102928 | 0.226918 | 0.323022 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.104062 | 0.223374 | 0.320913 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.103917 | 0.227401 | 0.332956 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.166088 | 0.483634 | 0.941129 | 0.001710 | 0.001787 | 0.001635 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.159193 | 0.483560 | 0.922316 | 0.001466 | 0.001186 | 0.001323 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.162603 | 0.484725 | 0.899031 | 0.001771 | 0.001662 | 0.001383 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.163759 | 0.479514 | 0.908227 | 0.001378 | 0.001377 | 0.001151 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.102775 | 0.372056 | 0.595735 | 0.001246 | 0.001273 | 0.001175 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 0.991×, 1.037× | 1.007× |
| clang | 1.019×† | 0.993×, 1.046× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000949s | 0.000943s | 0.000931s | byte equality observed |
| add_cv_test.test | 10 | 0.000935s | 0.000949s | 0.000934s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000956s | 0.000997s | 0.000955s | byte equality observed |
| add_pointer_test.test | 10 | 0.000971s | 0.000966s | 0.000968s | byte equality observed |
| add_reference_test.test | 10 | 0.000951s | 0.000960s | 0.000955s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000990s | 0.000973s | 0.000978s | byte equality observed |
| add_volatile_test.test | 10 | 0.000949s | 0.000963s | 0.000944s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001059s | 0.001058s | 0.001051s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000957s | 0.000991s | 0.000969s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001047s | 0.001047s | 0.001055s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000963s | 0.000944s | 0.000969s | byte equality observed |
| alignment_of_test.test | 10 | 0.000986s | 0.000991s | 0.000936s | byte equality observed |
| common_type_2_test.test | 10 | 0.001012s | 0.000956s | 0.000928s | byte equality observed |
| common_type_3_test.test | 10 | 0.000955s | 0.000969s | 0.000945s | byte equality observed |
| common_type_4_test.test | 10 | 0.000972s | 0.000947s | 0.000938s | byte equality observed |
| common_type_5_test.test | 10 | 0.000983s | 0.000965s | 0.000933s | byte equality observed |
| common_type_6_test.test | 10 | 0.000935s | 0.000954s | 0.000972s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000980s | 0.000961s | 0.000935s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000960s | 0.000968s | 0.000944s | byte equality observed |
| common_type_test.test | 10 | 0.000983s | 0.000973s | 0.000949s | byte equality observed |
| conditional_test.test | 10 | 0.000943s | 0.000993s | 0.000945s | byte equality observed |
| conjunction_test.test | 10 | 0.000965s | 0.000951s | 0.000951s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000978s | 0.000984s | 0.000943s | byte equality observed |
| copy_cv_test.test | 10 | 0.000946s | 0.000995s | 0.000945s | byte equality observed |
| copy_reference_test.test | 10 | 0.000981s | 0.000957s | 0.000944s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000973s | 0.000953s | 0.000938s | byte equality observed |
| decay_test.test | 10 | 0.000948s | 0.000978s | 0.000976s | byte equality observed |
| detected_or_test.test | 10 | 0.000971s | 0.000958s | 0.000932s | byte equality observed |
| detected_test.test | 10 | 0.000951s | 0.000964s | 0.000943s | byte equality observed |
| disjunction_test.test | 10 | 0.000945s | 0.000953s | 0.000947s | byte equality observed |
| enable_if_test.test | 10 | 0.000958s | 0.000977s | 0.000981s | byte equality observed |
| extent_test.test | 10 | 0.000939s | 0.000967s | 0.000954s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000961s | 0.000985s | 0.000967s | byte equality observed |
| function_traits_test.test | 10 | 0.000985s | 0.000988s | 0.000964s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000946s | 0.000979s | 0.000960s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000990s | 0.000942s | 0.000965s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000954s | 0.000992s | 0.000967s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000951s | 0.000972s | 0.000982s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000978s | 0.000957s | 0.000932s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000965s | 0.001009s | 0.000975s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000950s | 0.000950s | 0.000958s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000960s | 0.000942s | 0.000958s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000977s | 0.001007s | 0.000989s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000955s | 0.001004s | 0.000954s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000979s | 0.000953s | 0.000950s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000970s | 0.000961s | 0.000985s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000958s | 0.000988s | 0.000933s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000973s | 0.000954s | 0.000970s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000976s | 0.000970s | 0.000952s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000976s | 0.000945s | 0.000950s | byte equality observed |
| has_complement_test.test | 10 | 0.000956s | 0.000970s | 0.000972s | byte equality observed |
| has_dereference_test.test | 10 | 0.000974s | 0.000985s | 0.000937s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000979s | 0.000987s | 0.000986s | byte equality observed |
| has_divides_test.test | 10 | 0.000953s | 0.000978s | 0.000950s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000997s | 0.000981s | 0.000948s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000954s | 0.001003s | 0.000949s | byte equality observed |
| has_greater_test.test | 10 | 0.000986s | 0.000942s | 0.000964s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000962s | 0.000960s | 0.000971s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000984s | 0.000997s | 0.000965s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000958s | 0.000954s | 0.001002s | byte equality observed |
| has_less_test.test | 10 | 0.000990s | 0.000980s | 0.000941s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000963s | 0.001009s | 0.000967s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000962s | 0.000948s | 0.000983s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000963s | 0.000985s | 0.000946s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000985s | 0.000990s | 0.001002s | byte equality observed |
| has_minus_test.test | 10 | 0.000974s | 0.000981s | 0.000984s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000966s | 0.000967s | 0.000938s | byte equality observed |
| has_modulus_test.test | 10 | 0.000967s | 0.000953s | 0.000948s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000964s | 0.000941s | 0.000984s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000957s | 0.000972s | 0.000938s | byte equality observed |
| has_negate_test.test | 10 | 0.000994s | 0.000948s | 0.000964s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000972s | 0.000947s | 0.000995s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000982s | 0.000924s | 0.000942s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000951s | 0.000945s | 0.000961s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001003s | 0.000936s | 0.000962s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001025s | 0.000981s | 0.000954s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000940s | 0.000945s | 0.000983s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000972s | 0.000956s | 0.000985s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000963s | 0.000955s | 0.000960s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000951s | 0.000985s | 0.000937s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000991s | 0.000971s | 0.000989s | byte equality observed |
| has_plus_test.test | 10 | 0.000991s | 0.000976s | 0.000951s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000959s | 0.000975s | 0.000960s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000983s | 0.000972s | 0.000932s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000956s | 0.000975s | 0.000985s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000975s | 0.000957s | 0.000947s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000965s | 0.000984s | 0.000976s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000963s | 0.000969s | 0.000942s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001005s | 0.000979s | 0.000957s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000964s | 0.000951s | 0.000970s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000958s | 0.000956s | 0.000971s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001006s | 0.000967s | 0.000995s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000972s | 0.000959s | 0.000964s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000956s | 0.000977s | 0.000963s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000980s | 0.000958s | 0.000979s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000965s | 0.000989s | 0.000986s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001022s | 0.001013s | 0.001013s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001042s | 0.001018s | 0.001039s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001014s | 0.000995s | 0.001062s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000994s | 0.000968s | 0.000968s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000997s | 0.000933s | 0.000969s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000957s | 0.000942s | 0.001029s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001011s | 0.000963s | 0.001005s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001000s | 0.000966s | 0.000943s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000981s | 0.000972s | 0.000982s | byte equality observed |
| integral_constant_test.test | 10 | 0.000467s | 0.000490s | 0.000999s | byte equality observed |
| is_abstract_test.test | 10 | 0.000980s | 0.001065s | 0.000947s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000969s | 0.001037s | 0.000947s | byte equality observed |
| is_array_test.test | 10 | 0.000973s | 0.001055s | 0.000958s | byte equality observed |
| is_assignable_test.test | 10 | 0.000966s | 0.001053s | 0.000966s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000964s | 0.001084s | 0.000969s | byte equality observed |
| is_base_of_test.test | 10 | 0.000977s | 0.001102s | 0.000964s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000992s | 0.001095s | 0.001006s | byte equality observed |
| is_class_test.test | 10 | 0.000963s | 0.001085s | 0.000967s | byte equality observed |
| is_complete_test.test | 10 | 0.000971s | 0.001089s | 0.000992s | byte equality observed |
| is_complex_test.test | 10 | 0.001002s | 0.001080s | 0.000938s | byte equality observed |
| is_compound_test.test | 10 | 0.001035s | 0.001078s | 0.000966s | byte equality observed |
| is_const_test.test | 10 | 0.001019s | 0.001070s | 0.001009s | byte equality observed |
| is_constructible_test.test | 10 | 0.001009s | 0.001071s | 0.000945s | byte equality observed |
| is_convertible_test.test | 10 | 0.001010s | 0.001106s | 0.000957s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001007s | 0.001091s | 0.000996s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001042s | 0.001083s | 0.000941s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001027s | 0.001100s | 0.000950s | byte equality observed |
| is_destructible_test.test | 10 | 0.001046s | 0.001093s | 0.000996s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001010s | 0.001098s | 0.000982s | byte equality observed |
| is_detected_test.test | 10 | 0.001020s | 0.001090s | 0.000949s | byte equality observed |
| is_empty_test.test | 10 | 0.001036s | 0.001076s | 0.000979s | byte equality observed |
| is_enum_test.test | 10 | 0.001051s | 0.001085s | 0.000986s | byte equality observed |
| is_final_test.test | 10 | 0.001046s | 0.001080s | 0.000948s | byte equality observed |
| is_float_test.test | 10 | 0.001038s | 0.001064s | 0.000942s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001039s | 0.001096s | 0.001002s | byte equality observed |
| is_function_test.test | 10 | 0.001023s | 0.001106s | 0.000973s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001054s | 0.001092s | 0.000982s | byte equality observed |
| is_integral_test.test | 10 | 0.001042s | 0.001077s | 0.000971s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001027s | 0.001087s | 0.000977s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001024s | 0.001098s | 0.000982s | byte equality observed |
| is_member_func_test.test | 10 | 0.001008s | 0.001102s | 0.000947s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001026s | 0.001084s | 0.000994s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001023s | 0.001077s | 0.001035s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001006s | 0.001092s | 0.001007s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001021s | 0.001087s | 0.001061s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001021s | 0.001085s | 0.001074s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001025s | 0.001073s | 0.001070s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001017s | 0.001084s | 0.001058s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001018s | 0.001090s | 0.001062s | byte equality observed |
| is_object_test.test | 10 | 0.001043s | 0.001087s | 0.001103s | byte equality observed |
| is_pod_test.test | 10 | 0.001035s | 0.001092s | 0.001074s | byte equality observed |
| is_pointer_test.test | 10 | 0.001043s | 0.001098s | 0.001073s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001064s | 0.001104s | 0.001087s | byte equality observed |
| is_reference_test.test | 10 | 0.001071s | 0.001073s | 0.001089s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001064s | 0.001091s | 0.001097s | byte equality observed |
| is_same_test.test | 10 | 0.001055s | 0.001094s | 0.001106s | byte equality observed |
| is_scalar_test.test | 10 | 0.001053s | 0.001065s | 0.001088s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001073s | 0.001077s | 0.001107s | byte equality observed |
| is_signed_test.test | 10 | 0.001084s | 0.001077s | 0.001092s | byte equality observed |
| is_stateless_test.test | 10 | 0.001081s | 0.001104s | 0.001084s | byte equality observed |
| is_swappable_test.test | 10 | 0.001092s | 0.001095s | 0.001092s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001109s | 0.001128s | 0.001107s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001080s | 0.001093s | 0.001079s | byte equality observed |
| is_union_test.test | 10 | 0.001095s | 0.001097s | 0.001093s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001089s | 0.001091s | 0.001090s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001083s | 0.001085s | 0.001061s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001070s | 0.001085s | 0.001086s | byte equality observed |
| is_void_test.test | 10 | 0.001084s | 0.001083s | 0.001094s | byte equality observed |
| is_volatile_test.test | 10 | 0.001090s | 0.001082s | 0.001108s | byte equality observed |
| make_signed_test.test | 10 | 0.001094s | 0.001096s | 0.001073s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001090s | 0.001099s | 0.001083s | byte equality observed |
| make_void_test.test | 10 | 0.001104s | 0.001102s | 0.001073s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000513s | 0.000506s | 0.001092s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000510s | 0.000510s | 0.001092s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000507s | 0.000509s | 0.001096s | byte equality observed |
| negation_test.test | 10 | 0.001125s | 0.001121s | 0.001091s | byte equality observed |
| promote_basic_test.test | 10 | 0.000522s | 0.000501s | 0.001096s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000510s | 0.000512s | 0.001084s | byte equality observed |
| promote_enum_test.test | 10 | 0.000512s | 0.000506s | 0.001089s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000514s | 0.000508s | 0.001073s | byte equality observed |
| rank_test.test | 10 | 0.001109s | 0.001093s | 0.001098s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001112s | 0.001107s | 0.001102s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001092s | 0.001089s | 0.001081s | byte equality observed |
| remove_const_test.test | 10 | 0.001110s | 0.001089s | 0.001091s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001099s | 0.001101s | 0.001080s | byte equality observed |
| remove_cv_test.test | 10 | 0.001100s | 0.001077s | 0.001096s | byte equality observed |
| remove_extent_test.test | 10 | 0.001104s | 0.001098s | 0.001080s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001093s | 0.001101s | 0.001092s | byte equality observed |
| remove_reference_test.test | 10 | 0.001107s | 0.001087s | 0.001107s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001090s | 0.001123s | 0.001089s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001094s | 0.001084s | 0.001083s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001088s | 0.001083s | 0.001088s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001113s | 0.001104s | 0.001082s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001087s | 0.001087s | 0.001086s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001098s | 0.001098s | 0.001061s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001111s | 0.001103s | 0.001107s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001093s | 0.001107s | 0.001088s | byte equality observed |
| type_identity_test.test | 10 | 0.001121s | 0.001114s | 0.001087s | byte equality observed |
| type_traits_test.test | 10 | 0.000505s | 0.000509s | 0.001113s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001241s | 0.001259s | 0.001241s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
