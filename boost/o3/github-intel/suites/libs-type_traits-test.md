# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.146477 | 0.378016 | 0.527300 | 0.001483 | 0.001436 | 0.001552 |
| type_traits_test.test | RUN | 0.186052 | 0.384601 | 0.494332 | 0.000571 | 0.000601 | 0.001433 |
| type_identity_test.test | RUN | 0.410074 | 1.323451 | 2.713800 | 0.001518 | 0.001634 | 0.001455 |
| tricky_rvalue_test.test | RUN | 0.129113 | 0.302327 | 0.395748 | 0.001460 | 0.001586 | 0.001428 |
| tricky_partial_spec_test.test | RUN | 0.154892 | 0.424433 | 0.640678 | 0.001351 | 0.001525 | 0.001502 |
| tricky_is_enum_test.test | RUN | 0.118023 | 0.287368 | 0.363082 | 0.001574 | 0.001610 | 0.001564 |
| tricky_incomplete_type_test.test | RUN | 0.192710 | 0.434951 | 0.590141 | 0.001423 | 0.001396 | 0.001429 |
| tricky_function_type_test.test | RUN | 0.158105 | 0.446981 | 0.724035 | 0.001624 | 0.001438 | 0.001536 |
| tricky_add_pointer_test.test | RUN | 0.250274 | 0.780491 | 1.551306 | 0.001487 | 0.001774 | 0.001501 |
| tricky_abstract_type_test.test | RUN | 0.120595 | 0.291222 | 0.371027 | 0.001343 | 0.001490 | 0.001507 |
| remove_volatile_test.test | RUN | 0.347693 | 1.143238 | 2.411245 | 0.001652 | 0.001608 | 0.001499 |
| remove_reference_test.test | RUN | 0.370409 | 1.194330 | 2.570767 | 0.001788 | 0.001551 | 0.001454 |
| remove_pointer_test.test | RUN | 0.392834 | 1.278969 | 2.709606 | 0.001604 | 0.001467 | 0.001522 |
| remove_extent_test.test | RUN | 0.380689 | 1.216294 | 2.578213 | 0.001584 | 0.001631 | 0.001575 |
| remove_cv_test.test | RUN | 0.373790 | 1.209692 | 2.586320 | 0.001639 | 0.001646 | 0.001523 |
| remove_cv_ref_test.test | RUN | 0.833501 | 2.952025 | 6.340122 | 0.001589 | 0.001479 | 0.001399 |
| remove_const_test.test | RUN | 0.356896 | 1.160210 | 2.506848 | 0.001552 | 0.001541 | 0.001478 |
| remove_bounds_test.test | RUN | 0.371191 | 1.237862 | 2.596054 | 0.001608 | 0.001542 | 0.001557 |
| remove_all_extents_test.test | RUN | 0.363640 | 1.219342 | 2.548401 | 0.001634 | 0.001474 | 0.001461 |
| rank_test.test | RUN | 0.118738 | 0.302798 | 0.411610 | 0.001506 | 0.001542 | 0.001473 |
| promote_mpl_test.test | RUN | 0.104185 | 0.286014 | 0.299212 | 0.000656 | 0.000642 | 0.001558 |
| promote_enum_test.test | RUN | 0.024549 | 0.067872 | 0.066507 | 0.000565 | 0.000692 | 0.001350 |
| promote_enum_msvc_bug_test.test | RUN | 0.021902 | 0.054189 | 0.056742 | 0.000639 | 0.000562 | 0.001583 |
| promote_basic_test.test | RUN | 0.026648 | 0.077070 | 0.066974 | 0.000653 | 0.000601 | 0.001482 |
| negation_test.test | RUN | 0.120098 | 0.280255 | 0.348309 | 0.001621 | 0.001398 | 0.001394 |
| mpl_interop_test3.test | RUN | 0.096436 | 0.257799 | 0.280790 | 0.000655 | 0.000610 | 0.001224 |
| mpl_interop_test2.test | RUN | 0.033159 | 0.069080 | 0.068949 | 0.000556 | 0.000609 | 0.001346 |
| mpl_interop_test1.test | RUN | 0.018991 | 0.051930 | 0.049638 | 0.000636 | 0.000624 | 0.001418 |
| make_void_test.test | RUN | 0.125822 | 0.297220 | 0.411071 | 0.001607 | 0.001460 | 0.001483 |
| make_unsigned_test.test | RUN | 0.147502 | 0.395544 | 0.564868 | 0.001346 | 0.001457 | 0.001469 |
| make_signed_test.test | RUN | 0.147685 | 0.396253 | 0.562893 | 0.001386 | 0.001396 | 0.001393 |
| is_volatile_test.test | RUN | 0.128179 | 0.334699 | 0.444951 | 0.001404 | 0.001474 | 0.001523 |
| is_void_test.test | RUN | 0.124642 | 0.311006 | 0.433025 | 0.001736 | 0.001634 | 0.001340 |
| is_virtual_base_of_test.test | RUN | 0.144177 | 0.394936 | 0.594975 | 0.001418 | 0.001448 | 0.001558 |
| is_unsigned_test.test | RUN | 0.127912 | 0.319825 | 0.433752 | 0.001270 | 0.001288 | 0.001505 |
| is_unscoped_enum_test.test | RUN | 0.121314 | 0.289574 | 0.369199 | 0.001393 | 0.001530 | 0.001457 |
| is_union_test.test | RUN | 0.141768 | 0.362998 | 0.549021 | 0.001614 | 0.001562 | 0.001499 |
| is_unbounded_array_test.test | RUN | 0.129475 | 0.311893 | 0.418727 | 0.001499 | 0.001510 | 0.001515 |
| is_trivially_copyable_test.test | RUN | 0.216955 | 0.645722 | 1.082578 | 0.001555 | 0.001708 | 0.001482 |
| is_swappable_test.test | RUN | 0.175855 | 0.488496 | 0.772818 | 0.001412 | 0.001499 | 0.001460 |
| is_stateless_test.test | RUN | 0.190156 | 0.547834 | 0.906780 | 0.001514 | 0.001461 | 0.001369 |
| is_signed_test.test | RUN | 0.131700 | 0.326285 | 0.446057 | 0.001462 | 0.001431 | 0.001310 |
| is_scoped_enum_test.test | RUN | 0.126192 | 0.291887 | 0.381976 | 0.001411 | 0.001424 | 0.001499 |
| is_scalar_test.test | RUN | 0.170659 | 0.503477 | 0.817230 | 0.001630 | 0.001634 | 0.001439 |
| is_same_test.test | RUN | 0.123800 | 0.311067 | 0.406897 | 0.001627 | 0.001474 | 0.001477 |
| is_rvalue_reference_test.test | RUN | 0.128723 | 0.347282 | 0.475877 | 0.001443 | 0.001506 | 0.001370 |
| is_reference_test.test | RUN | 0.129077 | 0.343183 | 0.494470 | 0.001413 | 0.001530 | 0.001433 |
| is_polymorphic_test.test | RUN | 0.137675 | 0.364491 | 0.523765 | 0.001497 | 0.001539 | 0.001616 |
| is_pointer_test.test | RUN | 0.132765 | 0.360020 | 0.519933 | 0.001644 | 0.001360 | 0.001145 |
| is_pod_test.test | RUN | 0.176279 | 0.570769 | 0.966265 | 0.001499 | 0.001598 | 0.001637 |
| is_object_test.test | RUN | 0.119710 | 0.298996 | 0.387879 | 0.001473 | 0.001509 | 0.001445 |
| is_nothrow_swappable_test.test | RUN | 0.179509 | 0.533915 | 0.903170 | 0.001736 | 0.001612 | 0.001556 |
| is_nothrow_move_constructible_test.test | RUN | 0.182311 | 0.553505 | 0.890853 | 0.001491 | 0.001441 | 0.001314 |
| is_nothrow_move_assignable_test.test | RUN | 0.181160 | 0.561857 | 0.899727 | 0.001563 | 0.001439 | 0.001412 |
| is_noncopyable_test.test | RUN | 0.130234 | 0.301499 | 0.403844 | 0.001425 | 0.001454 | 0.001421 |
| is_member_pointer_test.test | RUN | 0.129455 | 0.299065 | 0.399243 | 0.001638 | 0.001570 | 0.001476 |
| is_member_obj_test.test | RUN | 0.127968 | 0.310348 | 0.430035 | 0.001552 | 0.001329 | 0.001423 |
| is_member_func_test.test | RUN | 0.131687 | 0.328735 | 0.465060 | 0.001358 | 0.001592 | 0.001393 |
| is_lvalue_reference_test.test | RUN | 0.133925 | 0.346623 | 0.491523 | 0.001411 | 0.001524 | 0.001432 |
| is_list_constructible_test.test | RUN | 0.155445 | 0.407172 | 0.534843 | 0.001624 | 0.001553 | 0.001585 |
| is_integral_test.test | RUN | 0.159256 | 0.484308 | 0.785342 | 0.001622 | 0.001457 | 0.001346 |
| is_fundamental_test.test | RUN | 0.162209 | 0.499061 | 0.777321 | 0.001443 | 0.001530 | 0.001416 |
| is_function_test.test | RUN | 0.127682 | 0.331145 | 0.419560 | 0.001550 | 0.001424 | 0.001347 |
| is_floating_point_test.test | RUN | 0.135802 | 0.355948 | 0.506188 | 0.001827 | 0.001504 | 0.001398 |
| is_float_test.test | RUN | 0.141976 | 0.361259 | 0.491211 | 0.001588 | 0.001466 | 0.001551 |
| is_final_test.test | RUN | 0.140679 | 0.356321 | 0.521161 | 0.001550 | 0.001495 | 0.001437 |
| is_enum_test.test | RUN | 0.129416 | 0.306014 | 0.404758 | 0.001467 | 0.001405 | 0.001450 |
| is_empty_test.test | RUN | 0.136366 | 0.331502 | 0.440823 | 0.001686 | 0.001600 | 0.001031 |
| is_detected_test.test | RUN | 0.122513 | 0.277708 | 0.349603 | 0.001620 | 0.001553 | 0.001492 |
| is_detected_exact_test.test | RUN | 0.120960 | 0.286122 | 0.368816 | 0.001616 | 0.001498 | 0.001614 |
| is_destructible_test.test | RUN | 0.175518 | 0.555606 | 0.896674 | 0.001442 | 0.001616 | 0.001475 |
| is_default_constr_test.test | RUN | 0.178756 | 0.567009 | 0.908934 | 0.001638 | 0.002263 | 0.001317 |
| is_copy_constructible_test.test | RUN | 0.184606 | 0.591086 | 0.950067 | 0.001550 | 0.001444 | 0.001508 |
| is_copy_assignable_test.test | RUN | 0.188508 | 0.571786 | 0.952463 | 0.001626 | 0.001456 | 0.001505 |
| is_convertible_test.test | RUN | 0.181275 | 0.532762 | 0.774731 | 0.001510 | 0.001512 | 0.001510 |
| is_constructible_test.test | RUN | 0.144618 | 0.380997 | 0.540296 | 0.001637 | 0.001511 | 0.001421 |
| is_const_test.test | RUN | 0.131931 | 0.329520 | 0.457359 | 0.001672 | 0.001404 | 0.001314 |
| is_compound_test.test | RUN | 0.122607 | 0.283071 | 0.368534 | 0.001802 | 0.001474 | 0.001540 |
| is_complex_test.test | RUN | 0.163077 | 0.378389 | 0.513636 | 0.001612 | 0.001652 | 0.001617 |
| is_complete_test.test | RUN | 0.147047 | 0.391187 | 0.584623 | 0.001668 | 0.001472 | 0.001340 |
| is_class_test.test | RUN | 0.133683 | 0.343921 | 0.501308 | 0.001572 | 0.001562 | 0.001434 |
| is_bounded_array_test.test | RUN | 0.126663 | 0.311680 | 0.411704 | 0.001486 | 0.001509 | 0.001428 |
| is_base_of_test.test | RUN | 0.134579 | 0.344203 | 0.485461 | 0.001689 | 0.001411 | 0.001546 |
| is_base_and_derived_test.test | RUN | 0.134130 | 0.337603 | 0.475555 | 0.001477 | 0.001460 | 0.001557 |
| is_assignable_test.test | RUN | 0.159443 | 0.479759 | 0.713622 | 0.001565 | 0.001562 | 0.001639 |
| is_array_test.test | RUN | 0.129237 | 0.345985 | 0.457960 | 0.001582 | 0.001439 | 0.001461 |
| is_arithmetic_test.test | RUN | 0.160574 | 0.488828 | 0.773753 | 0.001476 | 0.001495 | 0.001632 |
| is_abstract_test.test | RUN | 0.295794 | 1.278343 | 2.655394 | 0.001475 | 0.001473 | 0.001583 |
| integral_constant_test.test | RUN | 0.018802 | 0.050631 | 0.050531 | 0.000819 | 0.000744 | 0.001378 |
| has_virtual_destructor_test.test | RUN | 0.138712 | 0.382893 | 0.563442 | 0.001924 | 0.001667 | 0.001480 |
| has_unary_plus_test.test | RUN | 0.270648 | 1.363330 | 2.008498 | 0.001508 | 0.001609 | 0.001514 |
| has_unary_minus_test.test | RUN | 0.280705 | 1.330977 | 1.912334 | 0.001698 | 0.001574 | 0.001479 |
| has_trivial_move_constructor_test.test | RUN | 0.186595 | 0.559670 | 0.953212 | 0.001514 | 0.001440 | 0.001570 |
| has_trivial_move_assign_test.test | RUN | 0.187072 | 0.575646 | 0.931825 | 0.001667 | 0.001484 | 0.001441 |
| has_trivial_destructor_test.test | RUN | 0.183479 | 0.574875 | 0.939023 | 0.001462 | 0.001484 | 0.001524 |
| has_trivial_copy_test.test | RUN | 0.187937 | 0.602998 | 0.997099 | 0.001596 | 0.001639 | 0.001588 |
| has_trivial_constr_test.test | RUN | 0.186962 | 0.600395 | 0.987457 | 0.001664 | 0.001632 | 0.001444 |
| has_trivial_assign_test.test | RUN | 0.184282 | 0.598323 | 0.967975 | 0.001786 | 0.001606 | 0.001552 |
| has_right_shift_test.test | RUN | 0.291016 | 1.084197 | 2.159032 | 0.001651 | 0.001498 | 0.001532 |
| has_right_shift_assign_test.test | RUN | 0.272925 | 1.054466 | 1.985902 | 0.001513 | 0.001575 | 0.001527 |
| has_prefix_classes3_test.test | RUN | 0.192634 | 0.618978 | 1.021943 | 0.001640 | 0.001514 | 0.001568 |
| has_prefix_classes2_test.test | RUN | 0.195728 | 0.623990 | 1.032342 | 0.001513 | 0.001524 | 0.001451 |
| has_prefix_classes1_test.test | RUN | 0.202103 | 0.616770 | 0.935400 | 0.001465 | 0.001509 | 0.001436 |
| has_prefix_classes0_test.test | RUN | 0.200831 | 0.627874 | 1.021844 | 0.001474 | 0.001554 | 0.001506 |
| has_pre_increment_test.test | RUN | 0.279329 | 1.308628 | 2.002929 | 0.001534 | 0.001405 | 0.001424 |
| has_pre_decrement_test.test | RUN | 0.278837 | 1.314561 | 1.936894 | 0.001485 | 0.001437 | 0.001358 |
| has_postfix_classes3_test.test | RUN | 0.196443 | 0.607465 | 1.039977 | 0.001514 | 0.001488 | 0.001536 |
| has_postfix_classes2_test.test | RUN | 0.198884 | 0.603933 | 0.982189 | 0.001581 | 0.001545 | 0.001260 |
| has_postfix_classes1_test.test | RUN | 0.198870 | 0.638808 | 0.955858 | 0.001509 | 0.001561 | 0.001522 |
| has_postfix_classes0_test.test | RUN | 0.194803 | 0.631774 | 1.030123 | 0.001622 | 0.001994 | 0.001402 |
| has_post_increment_test.test | RUN | 0.272105 | 1.320462 | 2.042605 | 0.001570 | 0.001430 | 0.001586 |
| has_post_decrement_test.test | RUN | 0.274315 | 1.335005 | 1.940965 | 0.001494 | 0.001544 | 0.001371 |
| has_plus_test.test | RUN | 0.270863 | 1.015223 | 1.966343 | 0.001990 | 0.001605 | 0.001614 |
| has_plus_assign_test.test | RUN | 0.278489 | 1.040292 | 1.969035 | 0.001550 | 0.001662 | 0.001503 |
| has_operator_new_test.test | RUN | 0.189260 | 0.546723 | 0.840587 | 0.001607 | 0.001575 | 0.001472 |
| has_nothrow_destructor_test.test | RUN | 0.194182 | 0.595101 | 0.964442 | 0.001536 | 0.001484 | 0.001347 |
| has_nothrow_copy_test.test | RUN | 0.185423 | 0.566723 | 0.927497 | 0.001536 | 0.001576 | 0.001543 |
| has_nothrow_constr_test.test | RUN | 0.179149 | 0.566055 | 0.900728 | 0.001452 | 0.001696 | 0.001542 |
| has_nothrow_assign_test.test | RUN | 0.177511 | 0.555968 | 0.933886 | 0.001694 | 0.001413 | 0.001611 |
| has_not_equal_to_test.test | RUN | 0.276119 | 1.320562 | 2.005032 | 0.001758 | 0.001708 | 0.001457 |
| has_negate_test.test | RUN | 0.263806 | 0.993585 | 1.953391 | 0.001574 | 0.001500 | 0.001584 |
| has_multiplies_test.test | RUN | 0.269209 | 1.057015 | 1.974845 | 0.001502 | 0.001494 | 0.001523 |
| has_multiplies_assign_test.test | RUN | 0.276244 | 1.040917 | 1.924468 | 0.001638 | 0.001520 | 0.001522 |
| has_modulus_test.test | RUN | 0.268409 | 1.024585 | 1.928462 | 0.001657 | 0.001624 | 0.001532 |
| has_modulus_assign_test.test | RUN | 0.269616 | 1.023433 | 2.045282 | 0.001913 | 0.001354 | 0.001548 |
| has_minus_test.test | RUN | 0.278567 | 1.042934 | 2.014459 | 0.001465 | 0.001452 | 0.001480 |
| has_minus_assign_test.test | RUN | 0.291989 | 1.018079 | 1.969966 | 0.001664 | 0.001484 | 0.001345 |
| has_logical_or_test.test | RUN | 0.278605 | 1.032452 | 1.944556 | 0.001606 | 0.001539 | 0.001563 |
| has_logical_not_test.test | RUN | 0.270088 | 1.004468 | 1.965168 | 0.001591 | 0.001311 | 0.001482 |
| has_logical_and_test.test | RUN | 0.279289 | 1.042689 | 2.008144 | 0.001586 | 0.001529 | 0.001506 |
| has_less_test.test | RUN | 0.279332 | 1.278111 | 1.953287 | 0.001531 | 0.001520 | 0.001522 |
| has_less_equal_test.test | RUN | 0.276707 | 1.297991 | 1.953942 | 0.001724 | 0.001197 | 0.001470 |
| has_left_shift_test.test | RUN | 0.302042 | 1.316925 | 2.563193 | 0.001564 | 0.001079 | 0.001479 |
| has_left_shift_assign_test.test | RUN | 0.273771 | 1.036458 | 1.941825 | 0.001437 | 0.001420 | 0.001590 |
| has_greater_test.test | RUN | 0.273121 | 1.288581 | 2.067055 | 0.001767 | 0.001557 | 0.001573 |
| has_greater_equal_test.test | RUN | 0.276327 | 1.286751 | 1.916856 | 0.001888 | 0.001522 | 0.001516 |
| has_equal_to_test.test | RUN | 0.278459 | 1.268116 | 2.057446 | 0.001585 | 0.001351 | 0.001456 |
| has_divides_test.test | RUN | 0.281324 | 1.032215 | 1.938262 | 0.001516 | 0.001639 | 0.001411 |
| has_divides_assign_test.test | RUN | 0.283028 | 1.012160 | 2.020459 | 0.001660 | 0.001454 | 0.001439 |
| has_dereference_test.test | RUN | 0.276656 | 0.990948 | 1.819478 | 0.001758 | 0.001559 | 0.001554 |
| has_complement_test.test | RUN | 0.264748 | 1.290738 | 2.055472 | 0.001548 | 0.001701 | 0.001381 |
| has_bit_xor_test.test | RUN | 0.277754 | 1.023802 | 1.937588 | 0.001554 | 0.001501 | 0.001518 |
| has_bit_xor_assign_test.test | RUN | 0.273358 | 1.019821 | 2.054287 | 0.001536 | 0.001582 | 0.001546 |
| has_bit_or_test.test | RUN | 0.270610 | 1.025091 | 1.921509 | 0.001671 | 0.001533 | 0.001415 |
| has_bit_or_assign_test.test | RUN | 0.268477 | 1.050325 | 2.084864 | 0.001513 | 0.001681 | 0.001469 |
| has_bit_and_test.test | RUN | 0.269169 | 1.016769 | 1.946373 | 0.001653 | 0.001735 | 0.001532 |
| has_bit_and_assign_test.test | RUN | 0.283876 | 1.026887 | 2.045332 | 0.001528 | 0.001693 | 0.001551 |
| has_binary_classes9_test.test | RUN | 0.305020 | 1.233589 | 2.191428 | 0.001684 | 0.001619 | 0.001498 |
| has_binary_classes8_test.test | RUN | 0.307687 | 1.246137 | 2.169002 | 0.001503 | 0.001611 | 0.001449 |
| has_binary_classes7_test.test | RUN | 0.297371 | 1.207996 | 2.253141 | 0.001545 | 0.001522 | 0.001600 |
| has_binary_classes6_test.test | RUN | 0.291145 | 1.189862 | 2.263119 | 0.001507 | 0.001610 | 0.001656 |
| has_binary_classes5_test.test | RUN | 0.296391 | 1.201504 | 2.190222 | 0.001569 | 0.001574 | 0.001510 |
| has_binary_classes4_test.test | RUN | 0.288735 | 1.232353 | 2.177768 | 0.001543 | 0.001533 | 0.001503 |
| has_binary_classes3_test.test | RUN | 0.295284 | 1.215057 | 2.273543 | 0.001425 | 0.001626 | 0.001639 |
| has_binary_classes2_test.test | RUN | 0.297242 | 1.252185 | 2.252921 | 0.001686 | 0.001597 | 0.001504 |
| has_binary_classes1_test.test | RUN | 0.298178 | 1.221475 | 2.175822 | 0.001703 | 0.001545 | 0.001545 |
| has_binary_classes0_test.test | RUN | 0.302503 | 1.248031 | 2.125710 | 0.001449 | 0.001581 | 0.001500 |
| function_traits_test.test | RUN | 0.131402 | 0.322836 | 0.457154 | 0.001380 | 0.001639 | 0.001475 |
| floating_point_promotion_test.test | RUN | 0.126589 | 0.321902 | 0.429917 | 0.001574 | 0.001777 | 0.001485 |
| extent_test.test | RUN | 0.130603 | 0.328111 | 0.455460 | 0.001681 | 0.001548 | 0.001470 |
| enable_if_test.test | RUN | 0.122318 | 0.278712 | 0.360365 | 0.001481 | 0.001426 | 0.001469 |
| disjunction_test.test | RUN | 0.125898 | 0.291358 | 0.378697 | 0.001269 | 0.001594 | 0.001602 |
| detected_test.test | RUN | 0.118549 | 0.271966 | 0.337647 | 0.001606 | 0.001630 | 0.001525 |
| detected_or_test.test | RUN | 0.122152 | 0.291321 | 0.382316 | 0.001400 | 0.001635 | 0.001526 |
| decay_test.test | RUN | 0.341299 | 1.130557 | 2.208153 | 0.001434 | 0.001623 | 0.001447 |
| cxx14_aliases_test.test | RUN | 0.189775 | 0.424828 | 0.572427 | 0.001518 | 0.001172 | 0.001558 |
| copy_reference_test.test | RUN | 0.120793 | 0.292780 | 0.385386 | 0.001480 | 0.001349 | 0.001521 |
| copy_cv_test.test | RUN | 0.127473 | 0.308847 | 0.409782 | 0.001485 | 0.001631 | 0.001422 |
| copy_cv_ref_test.test | RUN | 0.182275 | 0.501927 | 0.933881 | 0.001665 | 0.001650 | 0.001423 |
| conjunction_test.test | RUN | 0.124895 | 0.292137 | 0.378972 | 0.001460 | 0.001552 | 0.001564 |
| conditional_test.test | RUN | 0.122163 | 0.286884 | 0.369078 | 0.001491 | 0.001296 | 0.001340 |
| common_type_test.test | RUN | 0.174307 | 0.445030 | 0.708857 | 0.001608 | 0.001530 | 0.001444 |
| common_type_sfinae_test.test | RUN | 0.118353 | 0.280242 | 0.356618 | 0.001733 | 0.001541 | 0.001398 |
| common_type_sfinae2_test.test | RUN | 0.123541 | 0.287070 | 0.383486 | 0.001512 | 0.001539 | 0.001472 |
| common_type_6_test.test | RUN | 0.126409 | 0.293467 | 0.392476 | 0.001462 | 0.001385 | 0.001421 |
| common_type_5_test.test | RUN | 0.130340 | 0.292609 | 0.377394 | 0.001659 | 0.001601 | 0.001350 |
| common_type_4_test.test | RUN | 0.134065 | 0.323442 | 0.469641 | 0.001732 | 0.001550 | 0.001545 |
| common_type_3_test.test | RUN | 0.116526 | 0.270796 | 0.352949 | 0.001487 | 0.001440 | 0.001495 |
| common_type_2_test.test | RUN | 0.160690 | 0.439659 | 0.711191 | 0.001432 | 0.001654 | 0.001444 |
| alignment_of_test.test | RUN | 0.131657 | 0.348296 | 0.468725 | 0.001655 | 0.001547 | 0.001507 |
| alignment_of_a2_test.test | RUN | 0.130273 | 0.353673 | 0.454603 | 0.001469 | 0.001522 | 0.001595 |
| aligned_storage_test.test | RUN | 0.134010 | 0.341689 | 0.428336 | 0.001708 | 0.001514 | 0.001496 |
| aligned_storage_empy_test.test | RUN | 0.151848 | 0.381819 | 0.576464 | 0.001712 | 0.001529 | 0.001541 |
| aligned_storage_a2_test.test | RUN | 0.137392 | 0.333778 | 0.434857 | 0.001799 | 0.001729 | 0.001578 |
| add_volatile_test.test | RUN | 0.322228 | 1.010672 | 2.078783 | 0.001622 | 0.001520 | 0.001490 |
| add_rvalue_reference_test.test | RUN | 0.362833 | 1.148365 | 2.362666 | 0.001458 | 0.001371 | 0.001556 |
| add_reference_test.test | RUN | 0.348961 | 1.108865 | 2.358522 | 0.001548 | 0.001542 | 0.001508 |
| add_pointer_test.test | RUN | 0.218191 | 0.632340 | 1.221425 | 0.001531 | 0.001372 | 0.001633 |
| add_lvalue_reference_test.test | RUN | 0.339479 | 1.111477 | 2.386504 | 0.001570 | 0.001443 | 0.001556 |
| add_cv_test.test | RUN | 0.324529 | 1.031018 | 2.268120 | 0.001520 | 0.001246 | 0.001622 |
| add_const_test.test | RUN | 0.326031 | 1.041036 | 2.196197 | 0.001537 | 0.001507 | 0.001469 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.112492 | 0.271684 | 0.350850 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.117079 | 0.277509 | 0.365602 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.112024 | 0.251021 | 0.341327 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.114390 | 0.263808 | 0.334886 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.119247 | 0.264660 | 0.338107 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.119420 | 0.263107 | 0.333484 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.119472 | 0.268434 | 0.321854 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.114875 | 0.260454 | 0.338780 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.114872 | 0.259395 | 0.334980 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.114031 | 0.262941 | 0.331356 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.111537 | 0.260784 | 0.335596 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.114404 | 0.264642 | 0.338823 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.115676 | 0.268566 | 0.335351 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.113672 | 0.266994 | 0.337843 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.112494 | 0.270344 | 0.331752 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.112462 | 0.263702 | 0.330518 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.111530 | 0.264971 | 0.336439 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.112440 | 0.268961 | 0.338129 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.112185 | 0.267191 | 0.329401 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.112857 | 0.269106 | 0.329588 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.111845 | 0.265266 | 0.336377 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.114467 | 0.263013 | 0.325887 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.182400 | 0.559889 | 0.946752 | 0.001532 | 0.001607 | 0.001452 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.173220 | 0.562603 | 0.917457 | 0.001402 | 0.001373 | 0.001512 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.178007 | 0.570388 | 0.954365 | 0.001676 | 0.001492 | 0.001445 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.176693 | 0.560165 | 0.929176 | 0.001102 | 0.001358 | 0.001106 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.130698 | 0.410766 | 0.577641 | 0.001230 | 0.001095 | 0.001046 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.996×, 0.995× | 1.006× |
| clang | 1.030× | 1.030×, 1.031× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001159s | 0.001132s | 0.001176s | byte equality observed |
| add_cv_test.test | 10 | 0.001167s | 0.001153s | 0.001144s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001154s | 0.001143s | 0.001140s | byte equality observed |
| add_pointer_test.test | 10 | 0.001142s | 0.001116s | 0.001143s | byte equality observed |
| add_reference_test.test | 10 | 0.001146s | 0.001126s | 0.001146s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001152s | 0.001148s | 0.001141s | byte equality observed |
| add_volatile_test.test | 10 | 0.001130s | 0.001143s | 0.001140s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001224s | 0.001201s | 0.001216s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001133s | 0.001138s | 0.001156s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001227s | 0.001220s | 0.001257s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001134s | 0.001134s | 0.001150s | byte equality observed |
| alignment_of_test.test | 10 | 0.001138s | 0.001126s | 0.001151s | byte equality observed |
| common_type_2_test.test | 10 | 0.001145s | 0.001110s | 0.001145s | byte equality observed |
| common_type_3_test.test | 10 | 0.001123s | 0.001137s | 0.001141s | byte equality observed |
| common_type_4_test.test | 10 | 0.001135s | 0.001137s | 0.001132s | byte equality observed |
| common_type_5_test.test | 10 | 0.001129s | 0.001134s | 0.001137s | byte equality observed |
| common_type_6_test.test | 10 | 0.001115s | 0.001126s | 0.001146s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001137s | 0.001144s | 0.001147s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001135s | 0.001119s | 0.001141s | byte equality observed |
| common_type_test.test | 10 | 0.001153s | 0.001137s | 0.001144s | byte equality observed |
| conditional_test.test | 9 | 0.001128s | 0.001114s | 0.001169s | byte equality observed |
| conjunction_test.test | 10 | 0.001107s | 0.001117s | 0.001150s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001141s | 0.001144s | 0.001130s | byte equality observed |
| copy_cv_test.test | 10 | 0.001106s | 0.001114s | 0.001137s | byte equality observed |
| copy_reference_test.test | 10 | 0.001118s | 0.001098s | 0.001138s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001123s | 0.001130s | 0.001129s | byte equality observed |
| decay_test.test | 10 | 0.001148s | 0.001128s | 0.001140s | byte equality observed |
| detected_or_test.test | 10 | 0.001130s | 0.001141s | 0.001133s | byte equality observed |
| detected_test.test | 10 | 0.001119s | 0.001122s | 0.001156s | byte equality observed |
| disjunction_test.test | 10 | 0.001135s | 0.001126s | 0.001150s | byte equality observed |
| enable_if_test.test | 10 | 0.001128s | 0.001132s | 0.001158s | byte equality observed |
| extent_test.test | 10 | 0.001120s | 0.001115s | 0.001132s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001115s | 0.001123s | 0.001146s | byte equality observed |
| function_traits_test.test | 10 | 0.001130s | 0.001141s | 0.001132s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001118s | 0.001126s | 0.001133s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001126s | 0.001115s | 0.001133s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001144s | 0.001147s | 0.001144s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001140s | 0.001135s | 0.001169s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001126s | 0.001117s | 0.001129s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001129s | 0.001164s | 0.001118s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001127s | 0.001124s | 0.001139s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001146s | 0.001143s | 0.001138s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001115s | 0.001135s | 0.001127s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001137s | 0.001142s | 0.001137s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001128s | 0.001124s | 0.001157s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001143s | 0.001108s | 0.001145s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001121s | 0.001121s | 0.001141s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001121s | 0.001136s | 0.001132s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001129s | 0.001121s | 0.001150s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001131s | 0.001126s | 0.001131s | byte equality observed |
| has_complement_test.test | 10 | 0.001146s | 0.001119s | 0.001147s | byte equality observed |
| has_dereference_test.test | 10 | 0.001151s | 0.001121s | 0.001144s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001127s | 0.001113s | 0.001143s | byte equality observed |
| has_divides_test.test | 10 | 0.001128s | 0.001138s | 0.001134s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001127s | 0.001144s | 0.001133s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001137s | 0.001140s | 0.001141s | byte equality observed |
| has_greater_test.test | 10 | 0.001143s | 0.001137s | 0.001142s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001129s | 0.001136s | 0.001154s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001144s | 0.001120s | 0.001137s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001144s | 0.001118s | 0.001121s | byte equality observed |
| has_less_test.test | 10 | 0.001143s | 0.001115s | 0.001128s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001132s | 0.001137s | 0.001136s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001141s | 0.001117s | 0.001114s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001120s | 0.001132s | 0.001122s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001138s | 0.001118s | 0.001105s | byte equality observed |
| has_minus_test.test | 10 | 0.001154s | 0.001123s | 0.001125s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001137s | 0.001122s | 0.001140s | byte equality observed |
| has_modulus_test.test | 10 | 0.001140s | 0.001135s | 0.001125s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001126s | 0.001138s | 0.001139s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001131s | 0.001133s | 0.001146s | byte equality observed |
| has_negate_test.test | 10 | 0.001136s | 0.001141s | 0.001138s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001132s | 0.001104s | 0.001147s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001137s | 0.001150s | 0.001115s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001148s | 0.001132s | 0.001107s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001129s | 0.001142s | 0.001115s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001130s | 0.001126s | 0.001115s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001130s | 0.001135s | 0.001131s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001131s | 0.001115s | 0.001160s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001107s | 0.001141s | 0.001143s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001113s | 0.001113s | 0.001114s | byte equality observed |
| has_plus_assign_test.test | 9 | 0.001128s | 0.001135s | 0.001122s | byte equality observed |
| has_plus_test.test | 10 | 0.001136s | 0.001137s | 0.001119s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001141s | 0.001139s | 0.001131s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001127s | 0.001129s | 0.001143s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001133s | 0.001124s | 0.001151s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001133s | 0.001139s | 0.001139s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001122s | 0.001115s | 0.001149s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001131s | 0.001129s | 0.001157s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001136s | 0.001130s | 0.001126s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001132s | 0.001147s | 0.001141s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001136s | 0.001131s | 0.001130s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001128s | 0.001105s | 0.001143s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001121s | 0.001158s | 0.001143s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001134s | 0.001137s | 0.001129s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001141s | 0.001127s | 0.001137s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001128s | 0.001136s | 0.001142s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001189s | 0.001184s | 0.001196s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001175s | 0.001179s | 0.001224s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001194s | 0.001192s | 0.001226s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001150s | 0.001142s | 0.001158s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001133s | 0.001126s | 0.001134s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001133s | 0.001102s | 0.001142s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001130s | 0.001121s | 0.001138s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001137s | 0.001144s | 0.001163s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001127s | 0.001133s | 0.001139s | byte equality observed |
| integral_constant_test.test | 10 | 0.000517s | 0.000515s | 0.001170s | byte equality observed |
| is_abstract_test.test | 10 | 0.001118s | 0.001135s | 0.001135s | byte equality observed |
| is_arithmetic_test.test | 9 | 0.001138s | 0.001128s | 0.001138s | byte equality observed |
| is_array_test.test | 10 | 0.001118s | 0.001125s | 0.001162s | byte equality observed |
| is_assignable_test.test | 10 | 0.001136s | 0.001125s | 0.001130s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001123s | 0.001131s | 0.001138s | byte equality observed |
| is_base_of_test.test | 10 | 0.001106s | 0.001135s | 0.001144s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001125s | 0.001154s | 0.001152s | byte equality observed |
| is_class_test.test | 10 | 0.001138s | 0.001120s | 0.001144s | byte equality observed |
| is_complete_test.test | 10 | 0.001113s | 0.001117s | 0.001136s | byte equality observed |
| is_complex_test.test | 10 | 0.001127s | 0.001126s | 0.001151s | byte equality observed |
| is_compound_test.test | 10 | 0.001130s | 0.001117s | 0.001137s | byte equality observed |
| is_const_test.test | 10 | 0.001124s | 0.001134s | 0.001140s | byte equality observed |
| is_constructible_test.test | 10 | 0.001131s | 0.001132s | 0.001126s | byte equality observed |
| is_convertible_test.test | 10 | 0.001129s | 0.001115s | 0.001142s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001140s | 0.001130s | 0.001125s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001137s | 0.001105s | 0.001133s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001158s | 0.001139s | 0.001141s | byte equality observed |
| is_destructible_test.test | 10 | 0.001153s | 0.001155s | 0.001153s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001128s | 0.001141s | 0.001143s | byte equality observed |
| is_detected_test.test | 10 | 0.001112s | 0.001123s | 0.001124s | byte equality observed |
| is_empty_test.test | 10 | 0.001134s | 0.001146s | 0.001147s | byte equality observed |
| is_enum_test.test | 10 | 0.001141s | 0.001141s | 0.001126s | byte equality observed |
| is_final_test.test | 10 | 0.001138s | 0.001132s | 0.001150s | byte equality observed |
| is_float_test.test | 10 | 0.001132s | 0.001118s | 0.001125s | byte equality observed |
| is_floating_point_test.test | 9 | 0.001137s | 0.001110s | 0.001141s | byte equality observed |
| is_function_test.test | 10 | 0.001132s | 0.001116s | 0.001136s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001119s | 0.001130s | 0.001130s | byte equality observed |
| is_integral_test.test | 10 | 0.001137s | 0.001122s | 0.001132s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001132s | 0.001121s | 0.001120s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001132s | 0.001090s | 0.001128s | byte equality observed |
| is_member_func_test.test | 10 | 0.001131s | 0.001119s | 0.001127s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001125s | 0.001126s | 0.001112s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001109s | 0.001135s | 0.001145s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001116s | 0.001128s | 0.001117s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001135s | 0.001125s | 0.001140s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001117s | 0.001136s | 0.001133s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001141s | 0.001130s | 0.001138s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001134s | 0.001146s | 0.001145s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001143s | 0.001111s | 0.001143s | byte equality observed |
| is_object_test.test | 10 | 0.001124s | 0.001113s | 0.001152s | byte equality observed |
| is_pod_test.test | 10 | 0.001118s | 0.001103s | 0.001125s | byte equality observed |
| is_pointer_test.test | 10 | 0.001127s | 0.001124s | 0.001165s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001134s | 0.001124s | 0.001130s | byte equality observed |
| is_reference_test.test | 10 | 0.001127s | 0.001123s | 0.001152s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001118s | 0.001114s | 0.001145s | byte equality observed |
| is_same_test.test | 10 | 0.001133s | 0.001107s | 0.001133s | byte equality observed |
| is_scalar_test.test | 10 | 0.001143s | 0.001138s | 0.001144s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001159s | 0.001120s | 0.001138s | byte equality observed |
| is_signed_test.test | 10 | 0.001140s | 0.001151s | 0.001112s | byte equality observed |
| is_stateless_test.test | 10 | 0.001142s | 0.001131s | 0.001143s | byte equality observed |
| is_swappable_test.test | 10 | 0.001133s | 0.001136s | 0.001174s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001166s | 0.001179s | 0.001168s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001145s | 0.001124s | 0.001144s | byte equality observed |
| is_union_test.test | 10 | 0.001149s | 0.001158s | 0.001138s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001168s | 0.001123s | 0.001151s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001138s | 0.001151s | 0.001157s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001157s | 0.001150s | 0.001135s | byte equality observed |
| is_void_test.test | 10 | 0.001143s | 0.001147s | 0.001151s | byte equality observed |
| is_volatile_test.test | 10 | 0.001116s | 0.001154s | 0.001120s | byte equality observed |
| make_signed_test.test | 10 | 0.001137s | 0.001150s | 0.001133s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001147s | 0.001143s | 0.001110s | byte equality observed |
| make_void_test.test | 10 | 0.001130s | 0.001161s | 0.001127s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000515s | 0.000515s | 0.001143s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000506s | 0.000513s | 0.001128s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000512s | 0.000512s | 0.001132s | byte equality observed |
| negation_test.test | 10 | 0.001144s | 0.001145s | 0.001133s | byte equality observed |
| promote_basic_test.test | 10 | 0.000515s | 0.000517s | 0.001134s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000512s | 0.000517s | 0.001126s | byte equality observed |
| promote_enum_test.test | 10 | 0.000509s | 0.000517s | 0.001120s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000506s | 0.000508s | 0.001112s | byte equality observed |
| rank_test.test | 10 | 0.001135s | 0.001130s | 0.001133s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001132s | 0.001142s | 0.001129s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001139s | 0.001138s | 0.001132s | byte equality observed |
| remove_const_test.test | 10 | 0.001156s | 0.001130s | 0.001126s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001128s | 0.001131s | 0.001129s | byte equality observed |
| remove_cv_test.test | 10 | 0.001122s | 0.001133s | 0.001142s | byte equality observed |
| remove_extent_test.test | 10 | 0.001147s | 0.001117s | 0.001130s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001133s | 0.001103s | 0.001118s | byte equality observed |
| remove_reference_test.test | 10 | 0.001134s | 0.001132s | 0.001139s | byte equality observed |
| remove_volatile_test.test | 9 | 0.001142s | 0.001129s | 0.001127s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001145s | 0.001136s | 0.001137s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001132s | 0.001148s | 0.001126s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001125s | 0.001132s | 0.001121s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001117s | 0.001117s | 0.001103s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001132s | 0.001124s | 0.001137s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001125s | 0.001102s | 0.001154s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001141s | 0.001115s | 0.001116s | byte equality observed |
| type_identity_test.test | 10 | 0.001169s | 0.001115s | 0.001137s | byte equality observed |
| type_traits_test.test | 10 | 0.000520s | 0.000514s | 0.001137s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001241s | 0.001259s | 0.001222s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
