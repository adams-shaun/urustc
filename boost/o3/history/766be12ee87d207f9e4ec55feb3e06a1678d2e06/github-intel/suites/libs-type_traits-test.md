# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.142659 | 0.388601 | 0.541837 | 0.001742 | 0.001639 | 0.001576 |
| type_traits_test.test | RUN | 0.187151 | 0.396661 | 0.509744 | 0.000674 | 0.000657 | 0.001448 |
| type_identity_test.test | RUN | 0.394426 | 1.362522 | 2.833119 | 0.001514 | 0.001750 | 0.001591 |
| tricky_rvalue_test.test | RUN | 0.126283 | 0.310860 | 0.408755 | 0.001576 | 0.001768 | 0.001464 |
| tricky_partial_spec_test.test | RUN | 0.157003 | 0.441802 | 0.657519 | 0.001640 | 0.001500 | 0.001480 |
| tricky_is_enum_test.test | RUN | 0.121829 | 0.295606 | 0.378728 | 0.001585 | 0.001645 | 0.001543 |
| tricky_incomplete_type_test.test | RUN | 0.196231 | 0.454130 | 0.639453 | 0.001496 | 0.001530 | 0.001531 |
| tricky_function_type_test.test | RUN | 0.167154 | 0.478541 | 0.754478 | 0.001594 | 0.001578 | 0.001578 |
| tricky_add_pointer_test.test | RUN | 0.253664 | 0.816855 | 1.622735 | 0.001674 | 0.001732 | 0.001676 |
| tricky_abstract_type_test.test | RUN | 0.126800 | 0.291004 | 0.391384 | 0.001513 | 0.001715 | 0.001650 |
| remove_volatile_test.test | RUN | 0.348930 | 1.192561 | 2.511474 | 0.001599 | 0.001833 | 0.001597 |
| remove_reference_test.test | RUN | 0.368042 | 1.270733 | 2.657037 | 0.001604 | 0.001689 | 0.001702 |
| remove_pointer_test.test | RUN | 0.379702 | 1.307657 | 2.807443 | 0.001624 | 0.001531 | 0.001599 |
| remove_extent_test.test | RUN | 0.368718 | 1.255022 | 2.647834 | 0.001536 | 0.001697 | 0.001662 |
| remove_cv_test.test | RUN | 0.359278 | 1.264422 | 2.656173 | 0.001596 | 0.001708 | 0.001610 |
| remove_cv_ref_test.test | RUN | 0.784654 | 3.026958 | 6.391515 | 0.001488 | 0.001564 | 0.001778 |
| remove_const_test.test | RUN | 0.351371 | 1.193458 | 2.532551 | 0.001526 | 0.001761 | 0.001584 |
| remove_bounds_test.test | RUN | 0.370505 | 1.259172 | 2.722289 | 0.001676 | 0.001392 | 0.001624 |
| remove_all_extents_test.test | RUN | 0.367485 | 1.258152 | 2.542457 | 0.001542 | 0.001500 | 0.001576 |
| rank_test.test | RUN | 0.122469 | 0.304197 | 0.419502 | 0.001439 | 0.001678 | 0.001604 |
| promote_mpl_test.test | RUN | 0.107300 | 0.278654 | 0.309401 | 0.000550 | 0.000781 | 0.001600 |
| promote_enum_test.test | RUN | 0.023895 | 0.065433 | 0.071966 | 0.000688 | 0.000746 | 0.001408 |
| promote_enum_msvc_bug_test.test | RUN | 0.021131 | 0.054660 | 0.059880 | 0.000648 | 0.000668 | 0.001511 |
| promote_basic_test.test | RUN | 0.026139 | 0.071152 | 0.073327 | 0.000679 | 0.000554 | 0.001428 |
| negation_test.test | RUN | 0.120500 | 0.279918 | 0.364438 | 0.001474 | 0.001714 | 0.001455 |
| mpl_interop_test3.test | RUN | 0.097583 | 0.269521 | 0.284740 | 0.000571 | 0.000633 | 0.001527 |
| mpl_interop_test2.test | RUN | 0.034683 | 0.075467 | 0.072134 | 0.000634 | 0.000681 | 0.001505 |
| mpl_interop_test1.test | RUN | 0.018381 | 0.051177 | 0.054351 | 0.000617 | 0.000647 | 0.001488 |
| make_void_test.test | RUN | 0.127616 | 0.304753 | 0.407842 | 0.001733 | 0.001655 | 0.001634 |
| make_unsigned_test.test | RUN | 0.152115 | 0.410784 | 0.587110 | 0.001351 | 0.001479 | 0.001614 |
| make_signed_test.test | RUN | 0.149052 | 0.410782 | 0.567520 | 0.001503 | 0.001507 | 0.001543 |
| is_volatile_test.test | RUN | 0.131525 | 0.339966 | 0.469879 | 0.001411 | 0.001512 | 0.001607 |
| is_void_test.test | RUN | 0.132208 | 0.314517 | 0.417017 | 0.001695 | 0.001678 | 0.001522 |
| is_virtual_base_of_test.test | RUN | 0.154458 | 0.406983 | 0.616653 | 0.001444 | 0.001535 | 0.001666 |
| is_unsigned_test.test | RUN | 0.130926 | 0.334053 | 0.470715 | 0.001471 | 0.001625 | 0.001692 |
| is_unscoped_enum_test.test | RUN | 0.125313 | 0.298199 | 0.370884 | 0.001570 | 0.001353 | 0.001468 |
| is_union_test.test | RUN | 0.139279 | 0.377912 | 0.543009 | 0.001468 | 0.001616 | 0.001544 |
| is_unbounded_array_test.test | RUN | 0.127300 | 0.327016 | 0.437971 | 0.001540 | 0.001752 | 0.001344 |
| is_trivially_copyable_test.test | RUN | 0.206953 | 0.664007 | 1.101529 | 0.001450 | 0.001744 | 0.001692 |
| is_swappable_test.test | RUN | 0.172487 | 0.501131 | 0.832644 | 0.001610 | 0.001583 | 0.001490 |
| is_stateless_test.test | RUN | 0.190850 | 0.580227 | 0.914322 | 0.001616 | 0.001511 | 0.001569 |
| is_signed_test.test | RUN | 0.130876 | 0.331380 | 0.457173 | 0.001421 | 0.001558 | 0.001508 |
| is_scoped_enum_test.test | RUN | 0.115434 | 0.303543 | 0.378221 | 0.001386 | 0.001580 | 0.001516 |
| is_scalar_test.test | RUN | 0.171064 | 0.523945 | 0.814434 | 0.001635 | 0.001467 | 0.001634 |
| is_same_test.test | RUN | 0.126797 | 0.311939 | 0.413843 | 0.001524 | 0.001484 | 0.001648 |
| is_rvalue_reference_test.test | RUN | 0.135176 | 0.350969 | 0.488845 | 0.001525 | 0.001755 | 0.001642 |
| is_reference_test.test | RUN | 0.134746 | 0.358037 | 0.502790 | 0.001438 | 0.001608 | 0.001656 |
| is_polymorphic_test.test | RUN | 0.138776 | 0.376664 | 0.556029 | 0.001597 | 0.001478 | 0.001668 |
| is_pointer_test.test | RUN | 0.138731 | 0.368991 | 0.518052 | 0.001477 | 0.001479 | 0.001565 |
| is_pod_test.test | RUN | 0.182537 | 0.585946 | 0.963263 | 0.001488 | 0.001735 | 0.001553 |
| is_object_test.test | RUN | 0.126659 | 0.313385 | 0.412419 | 0.001374 | 0.001739 | 0.001540 |
| is_nothrow_swappable_test.test | RUN | 0.184727 | 0.548811 | 0.888456 | 0.001640 | 0.001506 | 0.001599 |
| is_nothrow_move_constructible_test.test | RUN | 0.182183 | 0.582610 | 0.899483 | 0.001478 | 0.001435 | 0.001462 |
| is_nothrow_move_assignable_test.test | RUN | 0.180350 | 0.585079 | 0.905918 | 0.001662 | 0.001608 | 0.001372 |
| is_noncopyable_test.test | RUN | 0.126933 | 0.313732 | 0.411118 | 0.001548 | 0.001613 | 0.001507 |
| is_member_pointer_test.test | RUN | 0.129095 | 0.316504 | 0.409505 | 0.001568 | 0.001377 | 0.001634 |
| is_member_obj_test.test | RUN | 0.129694 | 0.321209 | 0.432191 | 0.001328 | 0.001507 | 0.001549 |
| is_member_func_test.test | RUN | 0.131657 | 0.343353 | 0.461968 | 0.001569 | 0.001555 | 0.001497 |
| is_lvalue_reference_test.test | RUN | 0.136375 | 0.348915 | 0.502520 | 0.001596 | 0.001674 | 0.001510 |
| is_list_constructible_test.test | RUN | 0.158219 | 0.423082 | 0.554032 | 0.001568 | 0.001705 | 0.001569 |
| is_integral_test.test | RUN | 0.162513 | 0.496987 | 0.792506 | 0.001516 | 0.001467 | 0.001482 |
| is_fundamental_test.test | RUN | 0.165922 | 0.407131 | 0.807176 | 0.001450 | 0.001588 | 0.001508 |
| is_function_test.test | RUN | 0.132378 | 0.320652 | 0.434675 | 0.001354 | 0.001574 | 0.001631 |
| is_floating_point_test.test | RUN | 0.138129 | 0.359575 | 0.488676 | 0.001520 | 0.001427 | 0.001487 |
| is_float_test.test | RUN | 0.134332 | 0.356367 | 0.498300 | 0.001372 | 0.001539 | 0.001580 |
| is_final_test.test | RUN | 0.135490 | 0.365926 | 0.530740 | 0.001314 | 0.001449 | 0.001438 |
| is_enum_test.test | RUN | 0.125123 | 0.301871 | 0.393533 | 0.001562 | 0.001864 | 0.001463 |
| is_empty_test.test | RUN | 0.134535 | 0.341632 | 0.456743 | 0.001580 | 0.001477 | 0.001642 |
| is_detected_test.test | RUN | 0.121181 | 0.283591 | 0.368268 | 0.001633 | 0.001646 | 0.001630 |
| is_detected_exact_test.test | RUN | 0.120069 | 0.280740 | 0.366660 | 0.001559 | 0.001252 | 0.001646 |
| is_destructible_test.test | RUN | 0.174126 | 0.562881 | 0.947010 | 0.001410 | 0.001694 | 0.001396 |
| is_default_constr_test.test | RUN | 0.181465 | 0.579378 | 0.955318 | 0.001636 | 0.001547 | 0.001419 |
| is_copy_constructible_test.test | RUN | 0.187694 | 0.603423 | 1.019339 | 0.001460 | 0.001355 | 0.001644 |
| is_copy_assignable_test.test | RUN | 0.189133 | 0.594076 | 1.003950 | 0.001608 | 0.001602 | 0.001664 |
| is_convertible_test.test | RUN | 0.178689 | 0.539870 | 0.795990 | 0.001512 | 0.001741 | 0.001662 |
| is_constructible_test.test | RUN | 0.145701 | 0.391002 | 0.557617 | 0.001611 | 0.001414 | 0.001600 |
| is_const_test.test | RUN | 0.132204 | 0.345987 | 0.488777 | 0.001532 | 0.001532 | 0.001538 |
| is_compound_test.test | RUN | 0.123401 | 0.294069 | 0.393967 | 0.001608 | 0.001706 | 0.001568 |
| is_complex_test.test | RUN | 0.163921 | 0.385470 | 0.522531 | 0.001648 | 0.001756 | 0.001620 |
| is_complete_test.test | RUN | 0.147618 | 0.403203 | 0.603998 | 0.001536 | 0.001373 | 0.001596 |
| is_class_test.test | RUN | 0.134315 | 0.353749 | 0.505055 | 0.001477 | 0.001558 | 0.001574 |
| is_bounded_array_test.test | RUN | 0.128019 | 0.323783 | 0.415744 | 0.001714 | 0.001596 | 0.001417 |
| is_base_of_test.test | RUN | 0.133740 | 0.349592 | 0.490058 | 0.001588 | 0.001678 | 0.001624 |
| is_base_and_derived_test.test | RUN | 0.134082 | 0.345202 | 0.486898 | 0.001548 | 0.001576 | 0.001474 |
| is_assignable_test.test | RUN | 0.162055 | 0.490001 | 0.749634 | 0.001504 | 0.001646 | 0.001666 |
| is_array_test.test | RUN | 0.131563 | 0.338517 | 0.467662 | 0.001536 | 0.001491 | 0.001468 |
| is_arithmetic_test.test | RUN | 0.163775 | 0.501942 | 0.774943 | 0.001618 | 0.001678 | 0.001635 |
| is_abstract_test.test | RUN | 0.302773 | 1.307801 | 2.735161 | 0.001458 | 0.001647 | 0.001652 |
| integral_constant_test.test | RUN | 0.018342 | 0.054482 | 0.054058 | 0.000754 | 0.000696 | 0.001516 |
| has_virtual_destructor_test.test | RUN | 0.141818 | 0.394338 | 0.546626 | 0.001654 | 0.001698 | 0.001612 |
| has_unary_plus_test.test | RUN | 0.277964 | 1.364297 | 2.076727 | 0.001624 | 0.001744 | 0.001776 |
| has_unary_minus_test.test | RUN | 0.281292 | 1.338998 | 1.995812 | 0.001417 | 0.001606 | 0.001615 |
| has_trivial_move_constructor_test.test | RUN | 0.183577 | 0.566210 | 0.987068 | 0.001434 | 0.001470 | 0.001613 |
| has_trivial_move_assign_test.test | RUN | 0.185390 | 0.562649 | 0.906962 | 0.001613 | 0.001723 | 0.001684 |
| has_trivial_destructor_test.test | RUN | 0.183399 | 0.586842 | 0.917611 | 0.001624 | 0.001658 | 0.001649 |
| has_trivial_copy_test.test | RUN | 0.190161 | 0.620161 | 1.008565 | 0.001496 | 0.001760 | 0.001578 |
| has_trivial_constr_test.test | RUN | 0.191282 | 0.618194 | 1.020389 | 0.001470 | 0.001646 | 0.001749 |
| has_trivial_assign_test.test | RUN | 0.189031 | 0.610117 | 0.991253 | 0.001634 | 0.001859 | 0.001668 |
| has_right_shift_test.test | RUN | 0.289762 | 1.121536 | 2.176054 | 0.001538 | 0.001452 | 0.001582 |
| has_right_shift_assign_test.test | RUN | 0.278052 | 1.063265 | 2.054970 | 0.001562 | 0.001663 | 0.001610 |
| has_prefix_classes3_test.test | RUN | 0.198976 | 0.634334 | 1.078382 | 0.001512 | 0.001687 | 0.001660 |
| has_prefix_classes2_test.test | RUN | 0.197412 | 0.627253 | 1.042332 | 0.001506 | 0.001397 | 0.001513 |
| has_prefix_classes1_test.test | RUN | 0.200864 | 0.632481 | 0.970670 | 0.001472 | 0.001557 | 0.001587 |
| has_prefix_classes0_test.test | RUN | 0.197563 | 0.621135 | 1.038485 | 0.001427 | 0.001647 | 0.001649 |
| has_pre_increment_test.test | RUN | 0.279809 | 1.351629 | 2.006845 | 0.001712 | 0.001591 | 0.001627 |
| has_pre_decrement_test.test | RUN | 0.276235 | 1.351746 | 1.992622 | 0.001626 | 0.001643 | 0.001627 |
| has_postfix_classes3_test.test | RUN | 0.195886 | 0.624763 | 1.070634 | 0.001778 | 0.001440 | 0.001550 |
| has_postfix_classes2_test.test | RUN | 0.198711 | 0.614932 | 0.986716 | 0.001416 | 0.001517 | 0.001502 |
| has_postfix_classes1_test.test | RUN | 0.207022 | 0.625820 | 1.009187 | 0.001661 | 0.001447 | 0.001649 |
| has_postfix_classes0_test.test | RUN | 0.202151 | 0.631340 | 1.058655 | 0.001470 | 0.001478 | 0.001626 |
| has_post_increment_test.test | RUN | 0.279233 | 1.344525 | 2.014625 | 0.001706 | 0.001552 | 0.001480 |
| has_post_decrement_test.test | RUN | 0.278361 | 1.338769 | 2.050176 | 0.001420 | 0.001668 | 0.001597 |
| has_plus_test.test | RUN | 0.280337 | 1.047073 | 2.021170 | 0.001595 | 0.001433 | 0.001671 |
| has_plus_assign_test.test | RUN | 0.288808 | 1.043780 | 1.956702 | 0.001605 | 0.001326 | 0.001629 |
| has_operator_new_test.test | RUN | 0.184474 | 0.558846 | 0.927392 | 0.001710 | 0.001753 | 0.001467 |
| has_nothrow_destructor_test.test | RUN | 0.193315 | 0.608513 | 0.999614 | 0.001504 | 0.001508 | 0.001620 |
| has_nothrow_copy_test.test | RUN | 0.186454 | 0.580785 | 0.961145 | 0.001587 | 0.001415 | 0.001659 |
| has_nothrow_constr_test.test | RUN | 0.180013 | 0.569550 | 0.956568 | 0.001569 | 0.001570 | 0.001535 |
| has_nothrow_assign_test.test | RUN | 0.181690 | 0.576849 | 0.921711 | 0.001574 | 0.002308 | 0.001509 |
| has_not_equal_to_test.test | RUN | 0.285196 | 1.332664 | 2.075204 | 0.001492 | 0.001728 | 0.001615 |
| has_negate_test.test | RUN | 0.268081 | 1.024331 | 2.004351 | 0.001626 | 0.001652 | 0.001689 |
| has_multiplies_test.test | RUN | 0.275237 | 1.064418 | 2.038400 | 0.001550 | 0.001504 | 0.001450 |
| has_multiplies_assign_test.test | RUN | 0.281137 | 1.045431 | 1.974220 | 0.001618 | 0.001696 | 0.001615 |
| has_modulus_test.test | RUN | 0.267270 | 1.066049 | 1.984918 | 0.001586 | 0.001470 | 0.001630 |
| has_modulus_assign_test.test | RUN | 0.278895 | 1.079422 | 2.076801 | 0.001511 | 0.001538 | 0.001890 |
| has_minus_test.test | RUN | 0.290163 | 1.064628 | 2.063711 | 0.001606 | 0.001443 | 0.001446 |
| has_minus_assign_test.test | RUN | 0.284018 | 1.015850 | 2.009855 | 0.001576 | 0.001746 | 0.001579 |
| has_logical_or_test.test | RUN | 0.277159 | 1.085207 | 1.990286 | 0.001623 | 0.001513 | 0.001602 |
| has_logical_not_test.test | RUN | 0.273926 | 1.054490 | 2.062979 | 0.001675 | 0.001543 | 0.001700 |
| has_logical_and_test.test | RUN | 0.280615 | 1.071346 | 2.098765 | 0.001516 | 0.001398 | 0.001474 |
| has_less_test.test | RUN | 0.284571 | 1.334763 | 2.014595 | 0.001545 | 0.001747 | 0.001594 |
| has_less_equal_test.test | RUN | 0.284528 | 1.342687 | 2.004812 | 0.001638 | 0.001698 | 0.001638 |
| has_left_shift_test.test | RUN | 0.312735 | 1.392566 | 2.603254 | 0.001798 | 0.001573 | 0.001599 |
| has_left_shift_assign_test.test | RUN | 0.275220 | 1.061515 | 1.974946 | 0.001510 | 0.001585 | 0.001677 |
| has_greater_test.test | RUN | 0.274959 | 1.319799 | 2.100774 | 0.001764 | 0.001708 | 0.001211 |
| has_greater_equal_test.test | RUN | 0.283281 | 1.352494 | 2.002397 | 0.001533 | 0.001858 | 0.001561 |
| has_equal_to_test.test | RUN | 0.283475 | 1.312985 | 2.000738 | 0.001493 | 0.001752 | 0.001619 |
| has_divides_test.test | RUN | 0.267952 | 1.064014 | 2.068079 | 0.001459 | 0.001632 | 0.001580 |
| has_divides_assign_test.test | RUN | 0.287187 | 1.045912 | 2.054722 | 0.001454 | 0.001685 | 0.001618 |
| has_dereference_test.test | RUN | 0.270328 | 1.051590 | 1.865056 | 0.001494 | 0.001686 | 0.001729 |
| has_complement_test.test | RUN | 0.281285 | 1.337063 | 1.963779 | 0.001490 | 0.001673 | 0.001693 |
| has_bit_xor_test.test | RUN | 0.278380 | 1.051913 | 2.136945 | 0.001424 | 0.001636 | 0.001544 |
| has_bit_xor_assign_test.test | RUN | 0.281081 | 1.054127 | 2.104661 | 0.001167 | 0.001738 | 0.001601 |
| has_bit_or_test.test | RUN | 0.279934 | 1.067010 | 1.956622 | 0.001520 | 0.001682 | 0.001687 |
| has_bit_or_assign_test.test | RUN | 0.280678 | 1.073633 | 1.972249 | 0.001662 | 0.001653 | 0.001668 |
| has_bit_and_test.test | RUN | 0.277992 | 1.074521 | 2.085646 | 0.001482 | 0.001688 | 0.001711 |
| has_bit_and_assign_test.test | RUN | 0.280196 | 1.054913 | 2.078206 | 0.001728 | 0.001693 | 0.001283 |
| has_binary_classes9_test.test | RUN | 0.305607 | 1.273535 | 2.245434 | 0.001658 | 0.001709 | 0.001582 |
| has_binary_classes8_test.test | RUN | 0.304549 | 1.281668 | 2.350907 | 0.001632 | 0.001750 | 0.001661 |
| has_binary_classes7_test.test | RUN | 0.305009 | 1.244740 | 2.314510 | 0.001526 | 0.001648 | 0.001285 |
| has_binary_classes6_test.test | RUN | 0.289293 | 1.222288 | 2.216446 | 0.001727 | 0.001756 | 0.001531 |
| has_binary_classes5_test.test | RUN | 0.302614 | 1.232792 | 2.264502 | 0.001671 | 0.001762 | 0.001625 |
| has_binary_classes4_test.test | RUN | 0.300050 | 1.264873 | 2.251705 | 0.001626 | 0.001773 | 0.001653 |
| has_binary_classes3_test.test | RUN | 0.302462 | 1.273231 | 2.338852 | 0.001462 | 0.001612 | 0.001569 |
| has_binary_classes2_test.test | RUN | 0.301651 | 1.276124 | 2.352948 | 0.001531 | 0.001757 | 0.001418 |
| has_binary_classes1_test.test | RUN | 0.302302 | 1.266757 | 2.144991 | 0.001428 | 0.001631 | 0.001304 |
| has_binary_classes0_test.test | RUN | 0.304969 | 1.272115 | 2.263526 | 0.001704 | 0.001501 | 0.001535 |
| function_traits_test.test | RUN | 0.138191 | 0.349355 | 0.437646 | 0.001592 | 0.001653 | 0.001397 |
| floating_point_promotion_test.test | RUN | 0.130388 | 0.330953 | 0.461584 | 0.001500 | 0.001724 | 0.001397 |
| extent_test.test | RUN | 0.132870 | 0.333759 | 0.485313 | 0.001554 | 0.001582 | 0.001436 |
| enable_if_test.test | RUN | 0.121598 | 0.290732 | 0.362201 | 0.001505 | 0.001776 | 0.001737 |
| disjunction_test.test | RUN | 0.124545 | 0.298017 | 0.386170 | 0.001636 | 0.001624 | 0.001432 |
| detected_test.test | RUN | 0.121974 | 0.286934 | 0.336088 | 0.001606 | 0.001469 | 0.001513 |
| detected_or_test.test | RUN | 0.125653 | 0.299923 | 0.397530 | 0.001698 | 0.001729 | 0.001404 |
| decay_test.test | RUN | 0.343240 | 1.177230 | 2.217354 | 0.001376 | 0.001773 | 0.001478 |
| cxx14_aliases_test.test | RUN | 0.197398 | 0.431933 | 0.598655 | 0.001463 | 0.001563 | 0.001520 |
| copy_reference_test.test | RUN | 0.125007 | 0.303067 | 0.390352 | 0.001450 | 0.001780 | 0.001634 |
| copy_cv_test.test | RUN | 0.130238 | 0.320120 | 0.441737 | 0.001626 | 0.001718 | 0.001327 |
| copy_cv_ref_test.test | RUN | 0.188389 | 0.526178 | 0.905086 | 0.001572 | 0.001474 | 0.001464 |
| conjunction_test.test | RUN | 0.121898 | 0.298108 | 0.400918 | 0.001622 | 0.001523 | 0.001579 |
| conditional_test.test | RUN | 0.121851 | 0.304442 | 0.393097 | 0.001655 | 0.001705 | 0.001458 |
| common_type_test.test | RUN | 0.168521 | 0.451322 | 0.746808 | 0.001471 | 0.001246 | 0.001412 |
| common_type_sfinae_test.test | RUN | 0.117243 | 0.281918 | 0.348479 | 0.001633 | 0.001404 | 0.001621 |
| common_type_sfinae2_test.test | RUN | 0.121129 | 0.297005 | 0.378828 | 0.001631 | 0.001516 | 0.001469 |
| common_type_6_test.test | RUN | 0.131369 | 0.303796 | 0.408919 | 0.001497 | 0.001472 | 0.001428 |
| common_type_5_test.test | RUN | 0.131572 | 0.301035 | 0.396741 | 0.001608 | 0.001520 | 0.001642 |
| common_type_4_test.test | RUN | 0.135726 | 0.333845 | 0.467238 | 0.001363 | 0.001502 | 0.001531 |
| common_type_3_test.test | RUN | 0.123490 | 0.279672 | 0.355106 | 0.001644 | 0.001438 | 0.001562 |
| common_type_2_test.test | RUN | 0.165942 | 0.443349 | 0.720210 | 0.001627 | 0.001718 | 0.001503 |
| alignment_of_test.test | RUN | 0.136082 | 0.356710 | 0.468053 | 0.001694 | 0.001585 | 0.001552 |
| alignment_of_a2_test.test | RUN | 0.135801 | 0.362761 | 0.468447 | 0.001576 | 0.001590 | 0.001605 |
| aligned_storage_test.test | RUN | 0.140280 | 0.352334 | 0.445267 | 0.001662 | 0.001555 | 0.001775 |
| aligned_storage_empy_test.test | RUN | 0.152315 | 0.393349 | 0.579306 | 0.001557 | 0.001702 | 0.001598 |
| aligned_storage_a2_test.test | RUN | 0.135613 | 0.348175 | 0.427432 | 0.001714 | 0.001840 | 0.001761 |
| add_volatile_test.test | RUN | 0.315779 | 1.037397 | 2.082157 | 0.001654 | 0.001539 | 0.001601 |
| add_rvalue_reference_test.test | RUN | 0.362460 | 1.163463 | 2.431564 | 0.001473 | 0.001462 | 0.001650 |
| add_reference_test.test | RUN | 0.352309 | 1.143054 | 2.371143 | 0.001487 | 0.001685 | 0.001603 |
| add_pointer_test.test | RUN | 0.215707 | 0.666976 | 1.270847 | 0.001625 | 0.001609 | 0.001654 |
| add_lvalue_reference_test.test | RUN | 0.347686 | 1.152611 | 2.426706 | 0.001256 | 0.001648 | 0.001433 |
| add_cv_test.test | RUN | 0.333134 | 1.085352 | 2.269685 | 0.001557 | 0.001436 | 0.001469 |
| add_const_test.test | RUN | 0.330500 | 1.078433 | 2.194597 | 0.001636 | 0.001545 | 0.001546 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.117156 | 0.281450 | 0.353978 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.121322 | 0.288047 | 0.369000 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.115922 | 0.252753 | 0.345636 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.119045 | 0.272706 | 0.356287 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.119391 | 0.272897 | 0.346454 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.116495 | 0.268203 | 0.341504 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.118175 | 0.269959 | 0.331716 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.117326 | 0.270616 | 0.340917 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.117968 | 0.270335 | 0.342595 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.115480 | 0.269713 | 0.342129 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.117107 | 0.269300 | 0.341833 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.117501 | 0.273912 | 0.340533 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.116787 | 0.271544 | 0.345759 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.116083 | 0.270220 | 0.341696 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.114627 | 0.266508 | 0.342928 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.116595 | 0.270379 | 0.340781 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.115874 | 0.269388 | 0.346066 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.115809 | 0.261903 | 0.351315 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.113519 | 0.261826 | 0.342827 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.115925 | 0.270142 | 0.344023 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.120542 | 0.261905 | 0.350361 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.118124 | 0.260762 | 0.343873 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.187348 | 0.572271 | 0.958635 | 0.001649 | 0.001722 | 0.001622 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.180861 | 0.573617 | 0.968725 | 0.001424 | 0.001568 | 0.001417 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.185408 | 0.572867 | 0.965998 | 0.001764 | 0.001512 | 0.001150 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.182935 | 0.568517 | 0.910489 | 0.001235 | 0.001147 | 0.001514 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.107928 | 0.439233 | 0.620233 | 0.001199 | 0.001184 | 0.001156 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.004×, 0.993× | 1.000× |
| clang | 1.025× | 1.026×, 1.024× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001199s | 0.001197s | 0.001162s | byte equality observed |
| add_cv_test.test | 10 | 0.001196s | 0.001190s | 0.001170s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001184s | 0.001183s | 0.001173s | byte equality observed |
| add_pointer_test.test | 10 | 0.001180s | 0.001172s | 0.001165s | byte equality observed |
| add_reference_test.test | 10 | 0.001184s | 0.001164s | 0.001152s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001161s | 0.001163s | 0.001161s | byte equality observed |
| add_volatile_test.test | 10 | 0.001155s | 0.001137s | 0.001183s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001238s | 0.001265s | 0.001234s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001173s | 0.001168s | 0.001168s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001249s | 0.001263s | 0.001263s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001171s | 0.001180s | 0.001157s | byte equality observed |
| alignment_of_test.test | 10 | 0.001185s | 0.001193s | 0.001160s | byte equality observed |
| common_type_2_test.test | 10 | 0.001163s | 0.001170s | 0.001154s | byte equality observed |
| common_type_3_test.test | 10 | 0.001152s | 0.001165s | 0.001150s | byte equality observed |
| common_type_4_test.test | 10 | 0.001151s | 0.001123s | 0.001179s | byte equality observed |
| common_type_5_test.test | 10 | 0.001160s | 0.001173s | 0.001154s | byte equality observed |
| common_type_6_test.test | 10 | 0.001163s | 0.001162s | 0.001161s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001167s | 0.001156s | 0.001149s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001152s | 0.001140s | 0.001154s | byte equality observed |
| common_type_test.test | 10 | 0.001162s | 0.001163s | 0.001138s | byte equality observed |
| conditional_test.test | 10 | 0.001149s | 0.001138s | 0.001149s | byte equality observed |
| conjunction_test.test | 10 | 0.001159s | 0.001147s | 0.001132s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001157s | 0.001181s | 0.001147s | byte equality observed |
| copy_cv_test.test | 10 | 0.001144s | 0.001145s | 0.001162s | byte equality observed |
| copy_reference_test.test | 10 | 0.001148s | 0.001164s | 0.001164s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001158s | 0.001165s | 0.001141s | byte equality observed |
| decay_test.test | 10 | 0.001169s | 0.001160s | 0.001160s | byte equality observed |
| detected_or_test.test | 10 | 0.001156s | 0.001153s | 0.001165s | byte equality observed |
| detected_test.test | 10 | 0.001147s | 0.001163s | 0.001167s | byte equality observed |
| disjunction_test.test | 10 | 0.001152s | 0.001135s | 0.001161s | byte equality observed |
| enable_if_test.test | 10 | 0.001151s | 0.001169s | 0.001155s | byte equality observed |
| extent_test.test | 10 | 0.001159s | 0.001135s | 0.001152s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001141s | 0.001163s | 0.001144s | byte equality observed |
| function_traits_test.test | 10 | 0.001151s | 0.001159s | 0.001165s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001158s | 0.001139s | 0.001143s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001154s | 0.001151s | 0.001157s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001157s | 0.001169s | 0.001167s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001151s | 0.001152s | 0.001144s | byte equality observed |
| has_binary_classes4_test.test | 9 | 0.001157s | 0.001138s | 0.001145s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001162s | 0.001155s | 0.001152s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001154s | 0.001134s | 0.001169s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001144s | 0.001137s | 0.001169s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001163s | 0.001137s | 0.001133s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001148s | 0.001152s | 0.001165s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001157s | 0.001124s | 0.001142s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001144s | 0.001163s | 0.001132s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001154s | 0.001146s | 0.001164s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001161s | 0.001140s | 0.001146s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001145s | 0.001156s | 0.001143s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001152s | 0.001147s | 0.001164s | byte equality observed |
| has_complement_test.test | 10 | 0.001150s | 0.001149s | 0.001134s | byte equality observed |
| has_dereference_test.test | 10 | 0.001139s | 0.001141s | 0.001161s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001166s | 0.001144s | 0.001156s | byte equality observed |
| has_divides_test.test | 10 | 0.001162s | 0.001132s | 0.001163s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001151s | 0.001147s | 0.001171s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001142s | 0.001157s | 0.001140s | byte equality observed |
| has_greater_test.test | 10 | 0.001158s | 0.001147s | 0.001136s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001154s | 0.001138s | 0.001133s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001148s | 0.001154s | 0.001161s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001159s | 0.001147s | 0.001148s | byte equality observed |
| has_less_test.test | 10 | 0.001154s | 0.001157s | 0.001152s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001161s | 0.001157s | 0.001169s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001160s | 0.001179s | 0.001172s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001139s | 0.001139s | 0.001135s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001163s | 0.001165s | 0.001172s | byte equality observed |
| has_minus_test.test | 10 | 0.001146s | 0.001141s | 0.001132s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001155s | 0.001149s | 0.001165s | byte equality observed |
| has_modulus_test.test | 10 | 0.001143s | 0.001164s | 0.001155s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001155s | 0.001151s | 0.001142s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001143s | 0.001166s | 0.001154s | byte equality observed |
| has_negate_test.test | 10 | 0.001145s | 0.001144s | 0.001164s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001147s | 0.001142s | 0.001160s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001155s | 0.001158s | 0.001148s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001165s | 0.001166s | 0.001175s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001142s | 0.001146s | 0.001126s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001135s | 0.001150s | 0.001150s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001155s | 0.001164s | 0.001154s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001140s | 0.001146s | 0.001144s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001169s | 0.001166s | 0.001163s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001151s | 0.001147s | 0.001146s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001150s | 0.001157s | 0.001165s | byte equality observed |
| has_plus_test.test | 10 | 0.001161s | 0.001145s | 0.001136s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001147s | 0.001143s | 0.001153s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001142s | 0.001159s | 0.001155s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001161s | 0.001135s | 0.001152s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001148s | 0.001155s | 0.001158s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001167s | 0.001167s | 0.001140s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001143s | 0.001149s | 0.001157s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001146s | 0.001156s | 0.001155s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001144s | 0.001125s | 0.001148s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001156s | 0.001156s | 0.001158s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001154s | 0.001158s | 0.001172s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001158s | 0.001167s | 0.001149s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001147s | 0.001180s | 0.001156s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001165s | 0.001148s | 0.001160s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001145s | 0.001163s | 0.001138s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001224s | 0.001190s | 0.001215s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001201s | 0.001195s | 0.001198s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001200s | 0.001220s | 0.001237s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001164s | 0.001136s | 0.001154s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001147s | 0.001159s | 0.001140s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001154s | 0.001145s | 0.001162s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001174s | 0.001144s | 0.001147s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001159s | 0.001148s | 0.001165s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001148s | 0.001129s | 0.001153s | byte equality observed |
| integral_constant_test.test | 10 | 0.000529s | 0.000520s | 0.001161s | byte equality observed |
| is_abstract_test.test | 10 | 0.001168s | 0.001157s | 0.001152s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001149s | 0.001130s | 0.001148s | byte equality observed |
| is_array_test.test | 10 | 0.001149s | 0.001151s | 0.001134s | byte equality observed |
| is_assignable_test.test | 10 | 0.001148s | 0.001126s | 0.001148s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001146s | 0.001158s | 0.001171s | byte equality observed |
| is_base_of_test.test | 10 | 0.001151s | 0.001158s | 0.001122s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001154s | 0.001154s | 0.001147s | byte equality observed |
| is_class_test.test | 10 | 0.001154s | 0.001151s | 0.001159s | byte equality observed |
| is_complete_test.test | 10 | 0.001147s | 0.001161s | 0.001163s | byte equality observed |
| is_complex_test.test | 10 | 0.001145s | 0.001184s | 0.001144s | byte equality observed |
| is_compound_test.test | 10 | 0.001155s | 0.001148s | 0.001164s | byte equality observed |
| is_const_test.test | 10 | 0.001161s | 0.001163s | 0.001162s | byte equality observed |
| is_constructible_test.test | 10 | 0.001161s | 0.001174s | 0.001151s | byte equality observed |
| is_convertible_test.test | 10 | 0.001155s | 0.001144s | 0.001147s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001146s | 0.001151s | 0.001170s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001147s | 0.001159s | 0.001141s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001150s | 0.001154s | 0.001149s | byte equality observed |
| is_destructible_test.test | 10 | 0.001155s | 0.001147s | 0.001154s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001156s | 0.001142s | 0.001141s | byte equality observed |
| is_detected_test.test | 10 | 0.001144s | 0.001141s | 0.001153s | byte equality observed |
| is_empty_test.test | 10 | 0.001148s | 0.001165s | 0.001150s | byte equality observed |
| is_enum_test.test | 10 | 0.001145s | 0.001144s | 0.001123s | byte equality observed |
| is_final_test.test | 10 | 0.001158s | 0.001154s | 0.001152s | byte equality observed |
| is_float_test.test | 10 | 0.001149s | 0.001129s | 0.001147s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001139s | 0.001157s | 0.001162s | byte equality observed |
| is_function_test.test | 10 | 0.001149s | 0.001148s | 0.001148s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001158s | 0.001158s | 0.001169s | byte equality observed |
| is_integral_test.test | 10 | 0.001155s | 0.001154s | 0.001164s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001145s | 0.001178s | 0.001143s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001164s | 0.001161s | 0.001137s | byte equality observed |
| is_member_func_test.test | 10 | 0.001145s | 0.001153s | 0.001167s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001141s | 0.001136s | 0.001157s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001153s | 0.001141s | 0.001159s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001149s | 0.001148s | 0.001144s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001156s | 0.001171s | 0.001162s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001159s | 0.001146s | 0.001162s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001156s | 0.001149s | 0.001139s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001140s | 0.001153s | 0.001165s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001160s | 0.001160s | 0.001146s | byte equality observed |
| is_object_test.test | 10 | 0.001161s | 0.001153s | 0.001166s | byte equality observed |
| is_pod_test.test | 10 | 0.001153s | 0.001145s | 0.001161s | byte equality observed |
| is_pointer_test.test | 10 | 0.001158s | 0.001151s | 0.001151s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001162s | 0.001167s | 0.001154s | byte equality observed |
| is_reference_test.test | 10 | 0.001164s | 0.001150s | 0.001150s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001135s | 0.001146s | 0.001135s | byte equality observed |
| is_same_test.test | 10 | 0.001146s | 0.001178s | 0.001155s | byte equality observed |
| is_scalar_test.test | 10 | 0.001151s | 0.001141s | 0.001154s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001136s | 0.001158s | 0.001146s | byte equality observed |
| is_signed_test.test | 10 | 0.001147s | 0.001145s | 0.001124s | byte equality observed |
| is_stateless_test.test | 10 | 0.001156s | 0.001152s | 0.001139s | byte equality observed |
| is_swappable_test.test | 10 | 0.001166s | 0.001178s | 0.001166s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001192s | 0.001205s | 0.001181s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001192s | 0.001199s | 0.001154s | byte equality observed |
| is_union_test.test | 10 | 0.001155s | 0.001156s | 0.001156s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001141s | 0.001168s | 0.001153s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001145s | 0.001165s | 0.001184s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001155s | 0.001140s | 0.001157s | byte equality observed |
| is_void_test.test | 10 | 0.001157s | 0.001148s | 0.001158s | byte equality observed |
| is_volatile_test.test | 10 | 0.001156s | 0.001165s | 0.001157s | byte equality observed |
| make_signed_test.test | 10 | 0.001151s | 0.001158s | 0.001146s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001164s | 0.001150s | 0.001134s | byte equality observed |
| make_void_test.test | 10 | 0.001156s | 0.001159s | 0.001160s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000526s | 0.000518s | 0.001159s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000519s | 0.000508s | 0.001147s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000515s | 0.000528s | 0.001157s | byte equality observed |
| negation_test.test | 10 | 0.001153s | 0.001166s | 0.001152s | byte equality observed |
| promote_basic_test.test | 10 | 0.000516s | 0.000524s | 0.001140s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000523s | 0.000521s | 0.001161s | byte equality observed |
| promote_enum_test.test | 10 | 0.000517s | 0.000520s | 0.001168s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000519s | 0.000522s | 0.001145s | byte equality observed |
| rank_test.test | 10 | 0.001154s | 0.001149s | 0.001179s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001162s | 0.001151s | 0.001162s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001171s | 0.001156s | 0.001159s | byte equality observed |
| remove_const_test.test | 10 | 0.001164s | 0.001144s | 0.001173s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001154s | 0.001128s | 0.001152s | byte equality observed |
| remove_cv_test.test | 10 | 0.001156s | 0.001172s | 0.001151s | byte equality observed |
| remove_extent_test.test | 10 | 0.001172s | 0.001180s | 0.001151s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001159s | 0.001130s | 0.001144s | byte equality observed |
| remove_reference_test.test | 10 | 0.001147s | 0.001164s | 0.001156s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001155s | 0.001162s | 0.001162s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001145s | 0.001166s | 0.001146s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001169s | 0.001137s | 0.001143s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001147s | 0.001155s | 0.001142s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001158s | 0.001173s | 0.001145s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001170s | 0.001152s | 0.001155s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001154s | 0.001156s | 0.001166s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001171s | 0.001142s | 0.001136s | byte equality observed |
| type_identity_test.test | 10 | 0.001162s | 0.001161s | 0.001156s | byte equality observed |
| type_traits_test.test | 10 | 0.000526s | 0.000523s | 0.001175s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001268s | 0.001286s | 0.001262s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
