# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.104133 | 0.251390 | 0.345067 | 0.001546 | 0.001444 | 0.001297 |
| type_traits_test.test | RUN | 0.136913 | 0.265169 | 0.336234 | 0.000635 | 0.000575 | 0.001176 |
| type_identity_test.test | RUN | 0.272630 | 0.849022 | 1.744284 | 0.001505 | 0.001629 | 0.001580 |
| tricky_rvalue_test.test | RUN | 0.094391 | 0.201871 | 0.265051 | 0.001664 | 0.001428 | 0.001536 |
| tricky_partial_spec_test.test | RUN | 0.106714 | 0.291276 | 0.423692 | 0.001585 | 0.001506 | 0.001588 |
| tricky_is_enum_test.test | RUN | 0.091660 | 0.197017 | 0.258426 | 0.001675 | 0.001622 | 0.001454 |
| tricky_incomplete_type_test.test | RUN | 0.149959 | 0.300139 | 0.415560 | 0.001719 | 0.001267 | 0.001403 |
| tricky_function_type_test.test | RUN | 0.123782 | 0.299159 | 0.473253 | 0.001803 | 0.001289 | 0.001104 |
| tricky_add_pointer_test.test | RUN | 0.172593 | 0.501680 | 0.998195 | 0.001773 | 0.001577 | 0.001564 |
| tricky_abstract_type_test.test | RUN | 0.095664 | 0.193173 | 0.271119 | 0.001747 | 0.001554 | 0.001724 |
| remove_volatile_test.test | RUN | 0.232069 | 0.738189 | 1.536234 | 0.001861 | 0.001651 | 0.001776 |
| remove_reference_test.test | RUN | 0.246206 | 0.776001 | 1.623582 | 0.001856 | 0.001653 | 0.001716 |
| remove_pointer_test.test | RUN | 0.255906 | 0.848320 | 1.687046 | 0.002066 | 0.001440 | 0.001554 |
| remove_extent_test.test | RUN | 0.254191 | 0.814252 | 1.628465 | 0.004205 | 0.001564 | 0.001652 |
| remove_cv_test.test | RUN | 0.276640 | 0.798536 | 1.653371 | 0.002071 | 0.001591 | 0.001675 |
| remove_cv_ref_test.test | RUN | 0.599626 | 1.798166 | 3.928330 | 0.001562 | 0.001278 | 0.001658 |
| remove_const_test.test | RUN | 0.257331 | 0.695940 | 1.572425 | 0.001912 | 0.001605 | 0.001342 |
| remove_bounds_test.test | RUN | 0.255817 | 0.765151 | 1.660743 | 0.001732 | 0.001471 | 0.001721 |
| remove_all_extents_test.test | RUN | 0.259688 | 0.741515 | 1.573952 | 0.001511 | 0.001297 | 0.001575 |
| rank_test.test | RUN | 0.100636 | 0.193821 | 0.279817 | 0.001543 | 0.001224 | 0.001722 |
| promote_mpl_test.test | RUN | 0.074245 | 0.171853 | 0.205647 | 0.000638 | 0.000492 | 0.001420 |
| promote_enum_test.test | RUN | 0.019920 | 0.046480 | 0.054807 | 0.000578 | 0.000627 | 0.001656 |
| promote_enum_msvc_bug_test.test | RUN | 0.018532 | 0.040276 | 0.046646 | 0.000597 | 0.000630 | 0.001465 |
| promote_basic_test.test | RUN | 0.021898 | 0.052527 | 0.054550 | 0.000637 | 0.000546 | 0.001630 |
| negation_test.test | RUN | 0.095944 | 0.187259 | 0.249501 | 0.001637 | 0.001329 | 0.001642 |
| mpl_interop_test3.test | RUN | 0.069415 | 0.164283 | 0.187061 | 0.000779 | 0.000569 | 0.001571 |
| mpl_interop_test2.test | RUN | 0.027114 | 0.050991 | 0.058392 | 0.000823 | 0.000565 | 0.001501 |
| mpl_interop_test1.test | RUN | 0.015047 | 0.037381 | 0.043072 | 0.000795 | 0.000735 | 0.001365 |
| make_void_test.test | RUN | 0.094017 | 0.195714 | 0.296944 | 0.001610 | 0.001386 | 0.001376 |
| make_unsigned_test.test | RUN | 0.110153 | 0.249288 | 0.400838 | 0.001535 | 0.001413 | 0.001612 |
| make_signed_test.test | RUN | 0.110461 | 0.253771 | 0.399735 | 0.001617 | 0.001389 | 0.001438 |
| is_volatile_test.test | RUN | 0.094858 | 0.221328 | 0.303728 | 0.001441 | 0.001298 | 0.001289 |
| is_void_test.test | RUN | 0.096028 | 0.208540 | 0.275770 | 0.001563 | 0.001443 | 0.001322 |
| is_virtual_base_of_test.test | RUN | 0.114331 | 0.259693 | 0.409184 | 0.001474 | 0.001532 | 0.001349 |
| is_unsigned_test.test | RUN | 0.096350 | 0.209187 | 0.312158 | 0.001590 | 0.001299 | 0.001562 |
| is_unscoped_enum_test.test | RUN | 0.093463 | 0.197371 | 0.261227 | 0.001428 | 0.001362 | 0.001527 |
| is_union_test.test | RUN | 0.104544 | 0.232984 | 0.367228 | 0.001386 | 0.001436 | 0.001661 |
| is_unbounded_array_test.test | RUN | 0.097786 | 0.204762 | 0.279301 | 0.001476 | 0.001496 | 0.001785 |
| is_trivially_copyable_test.test | RUN | 0.151727 | 0.403121 | 0.739581 | 0.001670 | 0.001597 | 0.001611 |
| is_swappable_test.test | RUN | 0.119384 | 0.306015 | 0.575766 | 0.001634 | 0.001602 | 0.001554 |
| is_stateless_test.test | RUN | 0.135036 | 0.350756 | 0.621500 | 0.001725 | 0.001468 | 0.001486 |
| is_signed_test.test | RUN | 0.096967 | 0.206747 | 0.323619 | 0.001777 | 0.001444 | 0.001620 |
| is_scoped_enum_test.test | RUN | 0.096159 | 0.188837 | 0.269604 | 0.001631 | 0.001544 | 0.001608 |
| is_scalar_test.test | RUN | 0.119104 | 0.330500 | 0.531746 | 0.001585 | 0.001666 | 0.001399 |
| is_same_test.test | RUN | 0.091949 | 0.211528 | 0.280001 | 0.001690 | 0.001231 | 0.001547 |
| is_rvalue_reference_test.test | RUN | 0.097359 | 0.224306 | 0.336878 | 0.001615 | 0.001554 | 0.001693 |
| is_reference_test.test | RUN | 0.103013 | 0.229728 | 0.323690 | 0.001723 | 0.001581 | 0.001916 |
| is_polymorphic_test.test | RUN | 0.106412 | 0.238076 | 0.408464 | 0.001658 | 0.001378 | 0.001272 |
| is_pointer_test.test | RUN | 0.113837 | 0.233525 | 0.391960 | 0.001670 | 0.001423 | 0.001701 |
| is_pod_test.test | RUN | 0.144828 | 0.405738 | 0.667597 | 0.001500 | 0.001628 | 0.001692 |
| is_object_test.test | RUN | 0.098259 | 0.233183 | 0.294318 | 0.001672 | 0.001478 | 0.001553 |
| is_nothrow_swappable_test.test | RUN | 0.135940 | 0.339782 | 0.622509 | 0.001497 | 0.001654 | 0.001626 |
| is_nothrow_move_constructible_test.test | RUN | 0.134027 | 0.358876 | 0.612312 | 0.001648 | 0.001382 | 0.001565 |
| is_nothrow_move_assignable_test.test | RUN | 0.131956 | 0.360121 | 0.588264 | 0.001644 | 0.001313 | 0.001710 |
| is_noncopyable_test.test | RUN | 0.096152 | 0.197188 | 0.293365 | 0.001649 | 0.001580 | 0.001479 |
| is_member_pointer_test.test | RUN | 0.098165 | 0.205851 | 0.295804 | 0.001422 | 0.001480 | 0.001428 |
| is_member_obj_test.test | RUN | 0.100120 | 0.204085 | 0.293159 | 0.001475 | 0.001305 | 0.001564 |
| is_member_func_test.test | RUN | 0.101077 | 0.215555 | 0.305538 | 0.001476 | 0.001472 | 0.001464 |
| is_lvalue_reference_test.test | RUN | 0.105391 | 0.226368 | 0.343645 | 0.001488 | 0.001299 | 0.001722 |
| is_list_constructible_test.test | RUN | 0.121077 | 0.258826 | 0.399161 | 0.001368 | 0.001359 | 0.001642 |
| is_integral_test.test | RUN | 0.115393 | 0.300909 | 0.505849 | 0.001501 | 0.001483 | 0.001745 |
| is_fundamental_test.test | RUN | 0.113326 | 0.317691 | 0.533853 | 0.001478 | 0.001359 | 0.001234 |
| is_function_test.test | RUN | 0.096232 | 0.216811 | 0.310138 | 0.001436 | 0.001439 | 0.001157 |
| is_floating_point_test.test | RUN | 0.101511 | 0.226028 | 0.336811 | 0.001543 | 0.001526 | 0.001663 |
| is_float_test.test | RUN | 0.102204 | 0.228087 | 0.361524 | 0.001550 | 0.001450 | 0.001242 |
| is_final_test.test | RUN | 0.100893 | 0.229513 | 0.368387 | 0.001525 | 0.001565 | 0.001213 |
| is_enum_test.test | RUN | 0.097044 | 0.196503 | 0.263448 | 0.001448 | 0.001297 | 0.001669 |
| is_empty_test.test | RUN | 0.106693 | 0.220242 | 0.320981 | 0.001709 | 0.001376 | 0.001702 |
| is_detected_test.test | RUN | 0.091550 | 0.195428 | 0.244476 | 0.001601 | 0.001634 | 0.001679 |
| is_detected_exact_test.test | RUN | 0.091941 | 0.190551 | 0.264049 | 0.001558 | 0.001311 | 0.001427 |
| is_destructible_test.test | RUN | 0.172069 | 0.349059 | 0.587898 | 0.001747 | 0.001614 | 0.001834 |
| is_default_constr_test.test | RUN | 0.170919 | 0.350804 | 0.624776 | 0.001784 | 0.001326 | 0.001760 |
| is_copy_constructible_test.test | RUN | 0.138338 | 0.378397 | 0.682142 | 0.001495 | 0.001542 | 0.001667 |
| is_copy_assignable_test.test | RUN | 0.139167 | 0.369187 | 0.675315 | 0.001576 | 0.001306 | 0.001596 |
| is_convertible_test.test | RUN | 0.134033 | 0.321577 | 0.549854 | 0.001652 | 0.001585 | 0.001635 |
| is_constructible_test.test | RUN | 0.108389 | 0.245636 | 0.384833 | 0.001558 | 0.001568 | 0.001720 |
| is_const_test.test | RUN | 0.100619 | 0.210150 | 0.292538 | 0.001796 | 0.001244 | 0.001495 |
| is_compound_test.test | RUN | 0.094339 | 0.188516 | 0.265947 | 0.001591 | 0.001255 | 0.001561 |
| is_complex_test.test | RUN | 0.126415 | 0.253627 | 0.359095 | 0.001657 | 0.001706 | 0.001664 |
| is_complete_test.test | RUN | 0.106786 | 0.256152 | 0.391832 | 0.001568 | 0.001840 | 0.001489 |
| is_class_test.test | RUN | 0.105269 | 0.221750 | 0.354520 | 0.001480 | 0.001576 | 0.001523 |
| is_bounded_array_test.test | RUN | 0.102702 | 0.201598 | 0.297705 | 0.001452 | 0.001447 | 0.001652 |
| is_base_of_test.test | RUN | 0.107310 | 0.236040 | 0.332431 | 0.001572 | 0.001690 | 0.001598 |
| is_base_and_derived_test.test | RUN | 0.102461 | 0.221430 | 0.327004 | 0.001644 | 0.001435 | 0.001605 |
| is_assignable_test.test | RUN | 0.123526 | 0.312532 | 0.488530 | 0.001546 | 0.001551 | 0.001706 |
| is_array_test.test | RUN | 0.100599 | 0.213037 | 0.316009 | 0.001754 | 0.001148 | 0.001694 |
| is_arithmetic_test.test | RUN | 0.122559 | 0.317141 | 0.495739 | 0.001642 | 0.001544 | 0.001802 |
| is_abstract_test.test | RUN | 0.206077 | 0.901296 | 1.665696 | 0.001259 | 0.001417 | 0.001599 |
| integral_constant_test.test | RUN | 0.015399 | 0.037344 | 0.047762 | 0.000501 | 0.000584 | 0.001392 |
| has_virtual_destructor_test.test | RUN | 0.106336 | 0.244923 | 0.420487 | 0.001774 | 0.001681 | 0.001868 |
| has_unary_plus_test.test | RUN | 0.198099 | 0.935229 | 1.351532 | 0.001556 | 0.001578 | 0.001411 |
| has_unary_minus_test.test | RUN | 0.186717 | 0.905913 | 1.325202 | 0.001498 | 0.001576 | 0.001693 |
| has_trivial_move_constructor_test.test | RUN | 0.136492 | 0.381474 | 0.643415 | 0.001524 | 0.001263 | 0.001617 |
| has_trivial_move_assign_test.test | RUN | 0.143287 | 0.371649 | 0.668291 | 0.001946 | 0.001656 | 0.001638 |
| has_trivial_destructor_test.test | RUN | 0.135354 | 0.372241 | 0.650048 | 0.001558 | 0.001468 | 0.001606 |
| has_trivial_copy_test.test | RUN | 0.139743 | 0.398115 | 0.690868 | 0.001700 | 0.001742 | 0.001709 |
| has_trivial_constr_test.test | RUN | 0.140788 | 0.405372 | 0.675895 | 0.001520 | 0.001626 | 0.001831 |
| has_trivial_assign_test.test | RUN | 0.138502 | 0.382390 | 0.660054 | 0.001862 | 0.001710 | 0.001991 |
| has_right_shift_test.test | RUN | 0.200831 | 0.754264 | 1.387313 | 0.001404 | 0.001531 | 0.001295 |
| has_right_shift_assign_test.test | RUN | 0.190782 | 0.703250 | 1.297073 | 0.001386 | 0.001693 | 0.001379 |
| has_prefix_classes3_test.test | RUN | 0.141246 | 0.414939 | 0.736543 | 0.001449 | 0.001356 | 0.001621 |
| has_prefix_classes2_test.test | RUN | 0.142723 | 0.399378 | 0.639917 | 0.001658 | 0.001388 | 0.001356 |
| has_prefix_classes1_test.test | RUN | 0.145363 | 0.393226 | 0.670508 | 0.001718 | 0.001316 | 0.001659 |
| has_prefix_classes0_test.test | RUN | 0.139881 | 0.393385 | 0.650198 | 0.001343 | 0.001252 | 0.001676 |
| has_pre_increment_test.test | RUN | 0.189755 | 0.992545 | 1.327754 | 0.001709 | 0.001228 | 0.001638 |
| has_pre_decrement_test.test | RUN | 0.190909 | 0.996037 | 1.318525 | 0.001820 | 0.001504 | 0.001500 |
| has_postfix_classes3_test.test | RUN | 0.137157 | 0.394883 | 0.691764 | 0.001657 | 0.001355 | 0.001774 |
| has_postfix_classes2_test.test | RUN | 0.141507 | 0.392844 | 0.668498 | 0.001699 | 0.001414 | 0.001694 |
| has_postfix_classes1_test.test | RUN | 0.144642 | 0.450711 | 0.688640 | 0.001529 | 0.001672 | 0.001505 |
| has_postfix_classes0_test.test | RUN | 0.145747 | 0.447770 | 0.717626 | 0.001818 | 0.001406 | 0.001722 |
| has_post_increment_test.test | RUN | 0.195598 | 0.972210 | 1.289751 | 0.001924 | 0.001437 | 0.001880 |
| has_post_decrement_test.test | RUN | 0.196650 | 0.979851 | 1.287578 | 0.001874 | 0.001358 | 0.001978 |
| has_plus_test.test | RUN | 0.202043 | 0.712048 | 1.272402 | 0.001672 | 0.001420 | 0.001718 |
| has_plus_assign_test.test | RUN | 0.211862 | 0.724302 | 1.309778 | 0.001712 | 0.001407 | 0.001835 |
| has_operator_new_test.test | RUN | 0.134851 | 0.358032 | 0.630588 | 0.001726 | 0.001379 | 0.001369 |
| has_nothrow_destructor_test.test | RUN | 0.137870 | 0.394887 | 0.641328 | 0.001659 | 0.001351 | 0.001586 |
| has_nothrow_copy_test.test | RUN | 0.133274 | 0.367667 | 0.679321 | 0.001549 | 0.001552 | 0.001650 |
| has_nothrow_constr_test.test | RUN | 0.130625 | 0.364088 | 0.637013 | 0.001518 | 0.001424 | 0.001382 |
| has_nothrow_assign_test.test | RUN | 0.122570 | 0.372414 | 0.605186 | 0.001765 | 0.001636 | 0.001545 |
| has_not_equal_to_test.test | RUN | 0.182571 | 0.966644 | 1.322417 | 0.001441 | 0.001691 | 0.001760 |
| has_negate_test.test | RUN | 0.178145 | 0.692029 | 1.189895 | 0.001654 | 0.001297 | 0.001698 |
| has_multiplies_test.test | RUN | 0.178798 | 0.703115 | 1.284376 | 0.001423 | 0.001338 | 0.001708 |
| has_multiplies_assign_test.test | RUN | 0.193125 | 0.704494 | 1.281243 | 0.001677 | 0.001780 | 0.001552 |
| has_modulus_test.test | RUN | 0.188236 | 0.741682 | 1.266857 | 0.001620 | 0.001519 | 0.001804 |
| has_modulus_assign_test.test | RUN | 0.189808 | 0.738630 | 1.269162 | 0.001610 | 0.001287 | 0.001712 |
| has_minus_test.test | RUN | 0.194114 | 0.768989 | 1.353938 | 0.001509 | 0.001673 | 0.001617 |
| has_minus_assign_test.test | RUN | 0.195935 | 0.694029 | 1.351414 | 0.001626 | 0.001690 | 0.001475 |
| has_logical_or_test.test | RUN | 0.192410 | 0.686801 | 1.311073 | 0.001428 | 0.001290 | 0.001725 |
| has_logical_not_test.test | RUN | 0.192295 | 0.665666 | 1.260871 | 0.001768 | 0.001410 | 0.001712 |
| has_logical_and_test.test | RUN | 0.189149 | 0.708992 | 1.362796 | 0.001410 | 0.001528 | 0.001685 |
| has_less_test.test | RUN | 0.190417 | 0.888288 | 1.353138 | 0.001522 | 0.001691 | 0.001580 |
| has_less_equal_test.test | RUN | 0.187394 | 0.912926 | 1.281346 | 0.001473 | 0.001266 | 0.001742 |
| has_left_shift_test.test | RUN | 0.215238 | 0.883242 | 1.629925 | 0.001623 | 0.001616 | 0.001576 |
| has_left_shift_assign_test.test | RUN | 0.192333 | 0.687863 | 1.307412 | 0.001435 | 0.001492 | 0.001444 |
| has_greater_test.test | RUN | 0.188080 | 0.928078 | 1.338126 | 0.001472 | 0.001664 | 0.001463 |
| has_greater_equal_test.test | RUN | 0.191205 | 0.952916 | 1.307644 | 0.001392 | 0.001424 | 0.001700 |
| has_equal_to_test.test | RUN | 0.187336 | 0.941669 | 1.272946 | 0.001633 | 0.001577 | 0.001638 |
| has_divides_test.test | RUN | 0.183625 | 0.687392 | 1.314830 | 0.001423 | 0.001677 | 0.001715 |
| has_divides_assign_test.test | RUN | 0.186430 | 0.704428 | 1.308019 | 0.001493 | 0.001677 | 0.001658 |
| has_dereference_test.test | RUN | 0.180526 | 0.707246 | 1.200102 | 0.001446 | 0.001554 | 0.001713 |
| has_complement_test.test | RUN | 0.180910 | 0.952706 | 1.236932 | 0.001499 | 0.001645 | 0.001729 |
| has_bit_xor_test.test | RUN | 0.183710 | 0.702908 | 1.306330 | 0.001419 | 0.001591 | 0.001666 |
| has_bit_xor_assign_test.test | RUN | 0.192044 | 0.668259 | 1.317303 | 0.001355 | 0.001586 | 0.001280 |
| has_bit_or_test.test | RUN | 0.189801 | 0.686901 | 1.266127 | 0.001492 | 0.001686 | 0.001714 |
| has_bit_or_assign_test.test | RUN | 0.187868 | 0.715850 | 1.246810 | 0.001679 | 0.001659 | 0.001693 |
| has_bit_and_test.test | RUN | 0.181517 | 0.683313 | 1.296020 | 0.001468 | 0.001551 | 0.001240 |
| has_bit_and_assign_test.test | RUN | 0.186816 | 0.676112 | 1.294085 | 0.001412 | 0.001532 | 0.001516 |
| has_binary_classes9_test.test | RUN | 0.204477 | 0.801628 | 1.429294 | 0.001653 | 0.001679 | 0.001830 |
| has_binary_classes8_test.test | RUN | 0.201864 | 0.897334 | 1.410763 | 0.001592 | 0.001570 | 0.001780 |
| has_binary_classes7_test.test | RUN | 0.203959 | 0.848286 | 1.505396 | 0.001524 | 0.001646 | 0.001530 |
| has_binary_classes6_test.test | RUN | 0.202861 | 0.813696 | 1.495916 | 0.001593 | 0.001699 | 0.001554 |
| has_binary_classes5_test.test | RUN | 0.202063 | 0.846104 | 1.419445 | 0.001893 | 0.001557 | 0.001721 |
| has_binary_classes4_test.test | RUN | 0.200162 | 0.844421 | 1.428656 | 0.001750 | 0.001559 | 0.001744 |
| has_binary_classes3_test.test | RUN | 0.197747 | 0.836896 | 1.470747 | 0.001625 | 0.001678 | 0.001621 |
| has_binary_classes2_test.test | RUN | 0.205333 | 0.836502 | 1.466908 | 0.001461 | 0.001635 | 0.001481 |
| has_binary_classes1_test.test | RUN | 0.200927 | 0.803751 | 1.403725 | 0.001412 | 0.001504 | 0.001372 |
| has_binary_classes0_test.test | RUN | 0.206126 | 0.832063 | 1.393786 | 0.001696 | 0.001384 | 0.001800 |
| function_traits_test.test | RUN | 0.100051 | 0.217290 | 0.299079 | 0.001492 | 0.001689 | 0.001391 |
| floating_point_promotion_test.test | RUN | 0.094162 | 0.207738 | 0.310364 | 0.001724 | 0.001676 | 0.001383 |
| extent_test.test | RUN | 0.097863 | 0.218128 | 0.320084 | 0.001527 | 0.001477 | 0.001359 |
| enable_if_test.test | RUN | 0.090743 | 0.188179 | 0.249042 | 0.001457 | 0.001364 | 0.001731 |
| disjunction_test.test | RUN | 0.096673 | 0.197332 | 0.269680 | 0.001885 | 0.001663 | 0.001466 |
| detected_test.test | RUN | 0.097105 | 0.188720 | 0.273525 | 0.001726 | 0.001454 | 0.001582 |
| detected_or_test.test | RUN | 0.098678 | 0.206272 | 0.319364 | 0.001494 | 0.001657 | 0.001722 |
| decay_test.test | RUN | 0.243303 | 0.719855 | 1.473696 | 0.001788 | 0.001682 | 0.001485 |
| cxx14_aliases_test.test | RUN | 0.151967 | 0.291217 | 0.394525 | 0.001772 | 0.001488 | 0.001709 |
| copy_reference_test.test | RUN | 0.095009 | 0.196979 | 0.275784 | 0.001798 | 0.001513 | 0.001652 |
| copy_cv_test.test | RUN | 0.097059 | 0.197012 | 0.277654 | 0.001599 | 0.001529 | 0.001604 |
| copy_cv_ref_test.test | RUN | 0.129939 | 0.325631 | 0.617188 | 0.001560 | 0.001348 | 0.001301 |
| conjunction_test.test | RUN | 0.093423 | 0.192532 | 0.273533 | 0.001684 | 0.001455 | 0.001687 |
| conditional_test.test | RUN | 0.094236 | 0.195631 | 0.258370 | 0.001802 | 0.001448 | 0.001280 |
| common_type_test.test | RUN | 0.123318 | 0.284691 | 0.518452 | 0.001394 | 0.001454 | 0.001716 |
| common_type_sfinae_test.test | RUN | 0.092746 | 0.180450 | 0.256566 | 0.001766 | 0.001297 | 0.001503 |
| common_type_sfinae2_test.test | RUN | 0.099188 | 0.199348 | 0.276422 | 0.001504 | 0.001362 | 0.001528 |
| common_type_6_test.test | RUN | 0.099299 | 0.205023 | 0.261475 | 0.001780 | 0.001528 | 0.001357 |
| common_type_5_test.test | RUN | 0.100082 | 0.198647 | 0.291837 | 0.001386 | 0.001527 | 0.001628 |
| common_type_4_test.test | RUN | 0.102565 | 0.212693 | 0.315686 | 0.001721 | 0.001320 | 0.001742 |
| common_type_3_test.test | RUN | 0.092089 | 0.183493 | 0.244932 | 0.001395 | 0.001412 | 0.001542 |
| common_type_2_test.test | RUN | 0.125009 | 0.285319 | 0.466841 | 0.001763 | 0.001663 | 0.001730 |
| alignment_of_test.test | RUN | 0.105158 | 0.232303 | 0.309222 | 0.001562 | 0.001529 | 0.001666 |
| alignment_of_a2_test.test | RUN | 0.102192 | 0.229438 | 0.346469 | 0.001696 | 0.001192 | 0.001389 |
| aligned_storage_test.test | RUN | 0.104438 | 0.224585 | 0.320060 | 0.001681 | 0.001437 | 0.001378 |
| aligned_storage_empy_test.test | RUN | 0.123502 | 0.255047 | 0.406882 | 0.001748 | 0.001809 | 0.001500 |
| aligned_storage_a2_test.test | RUN | 0.111602 | 0.229627 | 0.338629 | 0.001788 | 0.001757 | 0.001768 |
| add_volatile_test.test | RUN | 0.217642 | 0.687452 | 1.414430 | 0.001778 | 0.001407 | 0.001657 |
| add_rvalue_reference_test.test | RUN | 0.245438 | 0.757763 | 1.591843 | 0.001546 | 0.001434 | 0.001703 |
| add_reference_test.test | RUN | 0.232417 | 0.745798 | 1.510907 | 0.001539 | 0.001656 | 0.001724 |
| add_pointer_test.test | RUN | 0.155523 | 0.407161 | 0.812921 | 0.001476 | 0.001434 | 0.001685 |
| add_lvalue_reference_test.test | RUN | 0.237786 | 0.701926 | 1.497889 | 0.001679 | 0.001601 | 0.001622 |
| add_cv_test.test | RUN | 0.224463 | 0.674077 | 1.432134 | 0.001376 | 0.001357 | 0.003544 |
| add_const_test.test | RUN | 0.228717 | 0.672042 | 1.440760 | 0.001588 | 0.001385 | 0.001692 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.088784 | 0.183387 | 0.251124 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.088875 | 0.171562 | 0.262053 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.087804 | 0.171621 | 0.248912 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.084697 | 0.175177 | 0.277152 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.087700 | 0.175267 | 0.251002 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.090663 | 0.170454 | 0.220222 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.089987 | 0.175744 | 0.241152 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.087283 | 0.173246 | 0.237736 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.087783 | 0.175740 | 0.238825 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.088574 | 0.176788 | 0.246447 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.087144 | 0.178697 | 0.273811 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.085796 | 0.177579 | 0.272665 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.086576 | 0.178492 | 0.274594 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.084191 | 0.176556 | 0.266177 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.085297 | 0.179353 | 0.243281 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.083725 | 0.176523 | 0.245422 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.088269 | 0.177179 | 0.237461 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.087620 | 0.176572 | 0.248777 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.080573 | 0.178109 | 0.238998 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.084583 | 0.174730 | 0.244515 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.086914 | 0.178994 | 0.242513 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.088465 | 0.178101 | 0.248485 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.132311 | 0.366309 | 0.675542 | 0.001810 | 0.001315 | 0.001664 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.126797 | 0.376112 | 0.655071 | 0.001513 | 0.001417 | 0.001269 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.137422 | 0.375589 | 0.650339 | 0.001597 | 0.001627 | 0.001599 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.137423 | 0.365576 | 0.659489 | 0.001466 | 0.001265 | 0.001294 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.097242 | 0.303193 | 0.372851 | 0.001306 | 0.001147 | 0.001265 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988×† | 0.988×, 0.989× | 1.050× |
| clang | 1.033× | 1.026×, 1.041× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000861s | 0.000838s | 0.000872s | byte equality observed |
| add_cv_test.test | 10 | 0.000882s | 0.000839s | 0.000866s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000857s | 0.000820s | 0.000878s | byte equality observed |
| add_pointer_test.test | 10 | 0.000867s | 0.000832s | 0.000873s | byte equality observed |
| add_reference_test.test | 10 | 0.000861s | 0.000856s | 0.000853s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000864s | 0.000842s | 0.000853s | byte equality observed |
| add_volatile_test.test | 10 | 0.000868s | 0.000855s | 0.000849s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000944s | 0.000947s | 0.000955s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000860s | 0.000840s | 0.000857s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000942s | 0.000917s | 0.000942s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000852s | 0.000849s | 0.000855s | byte equality observed |
| alignment_of_test.test | 10 | 0.000842s | 0.000844s | 0.000848s | byte equality observed |
| common_type_2_test.test | 10 | 0.000876s | 0.000835s | 0.000857s | byte equality observed |
| common_type_3_test.test | 10 | 0.000861s | 0.000853s | 0.000854s | byte equality observed |
| common_type_4_test.test | 10 | 0.000865s | 0.000863s | 0.000859s | byte equality observed |
| common_type_5_test.test | 10 | 0.000863s | 0.000852s | 0.000882s | byte equality observed |
| common_type_6_test.test | 10 | 0.000858s | 0.000864s | 0.000871s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000851s | 0.000842s | 0.000857s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000849s | 0.000869s | 0.000859s | byte equality observed |
| common_type_test.test | 10 | 0.000857s | 0.000843s | 0.000854s | byte equality observed |
| conditional_test.test | 10 | 0.000846s | 0.000862s | 0.000867s | byte equality observed |
| conjunction_test.test | 10 | 0.000857s | 0.000840s | 0.000848s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000854s | 0.000842s | 0.000848s | byte equality observed |
| copy_cv_test.test | 10 | 0.000850s | 0.000826s | 0.000846s | byte equality observed |
| copy_reference_test.test | 10 | 0.000858s | 0.000858s | 0.000854s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000859s | 0.000820s | 0.000850s | byte equality observed |
| decay_test.test | 10 | 0.000860s | 0.000857s | 0.000847s | byte equality observed |
| detected_or_test.test | 10 | 0.000850s | 0.000849s | 0.000830s | byte equality observed |
| detected_test.test | 10 | 0.000857s | 0.000826s | 0.000852s | byte equality observed |
| disjunction_test.test | 10 | 0.000842s | 0.000840s | 0.000843s | byte equality observed |
| enable_if_test.test | 10 | 0.000849s | 0.000849s | 0.000861s | byte equality observed |
| extent_test.test | 10 | 0.000836s | 0.000826s | 0.000858s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000853s | 0.000860s | 0.000864s | byte equality observed |
| function_traits_test.test | 10 | 0.000839s | 0.000837s | 0.000863s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000862s | 0.000836s | 0.000852s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000841s | 0.000826s | 0.000853s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000866s | 0.000845s | 0.000866s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000875s | 0.000854s | 0.000846s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000853s | 0.000831s | 0.000857s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000842s | 0.000841s | 0.000847s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000847s | 0.000840s | 0.000859s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000847s | 0.000827s | 0.000853s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000865s | 0.000855s | 0.000846s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000852s | 0.000833s | 0.000857s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000848s | 0.000846s | 0.000849s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000864s | 0.000830s | 0.000843s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000855s | 0.000848s | 0.000866s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000846s | 0.000838s | 0.000829s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000842s | 0.000828s | 0.000855s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000843s | 0.000835s | 0.000858s | byte equality observed |
| has_complement_test.test | 10 | 0.000846s | 0.000829s | 0.000842s | byte equality observed |
| has_dereference_test.test | 10 | 0.000828s | 0.000841s | 0.000843s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000841s | 0.000834s | 0.000858s | byte equality observed |
| has_divides_test.test | 10 | 0.000859s | 0.000838s | 0.000843s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000857s | 0.000838s | 0.000841s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000837s | 0.000827s | 0.000851s | byte equality observed |
| has_greater_test.test | 10 | 0.000825s | 0.000844s | 0.000845s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000847s | 0.000826s | 0.000846s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000842s | 0.000849s | 0.000867s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000844s | 0.000848s | 0.000871s | byte equality observed |
| has_less_test.test | 10 | 0.000848s | 0.000829s | 0.000848s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000849s | 0.000842s | 0.000845s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000873s | 0.000827s | 0.000864s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000869s | 0.000835s | 0.000827s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000851s | 0.000835s | 0.000866s | byte equality observed |
| has_minus_test.test | 10 | 0.000854s | 0.000835s | 0.000845s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000845s | 0.000844s | 0.000858s | byte equality observed |
| has_modulus_test.test | 10 | 0.000851s | 0.000850s | 0.000867s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000870s | 0.000840s | 0.000868s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000856s | 0.000851s | 0.000852s | byte equality observed |
| has_negate_test.test | 10 | 0.000843s | 0.000842s | 0.000849s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000844s | 0.000829s | 0.000847s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000852s | 0.000829s | 0.000862s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000834s | 0.000839s | 0.000838s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000851s | 0.000838s | 0.000871s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000847s | 0.000818s | 0.000851s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000849s | 0.000849s | 0.000847s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000848s | 0.000864s | 0.000861s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000864s | 0.000831s | 0.000873s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000851s | 0.000834s | 0.000849s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000860s | 0.000839s | 0.000846s | byte equality observed |
| has_plus_test.test | 10 | 0.000840s | 0.000821s | 0.000862s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000858s | 0.000838s | 0.000851s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000841s | 0.000851s | 0.000861s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000852s | 0.000845s | 0.000816s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000845s | 0.000837s | 0.000853s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000850s | 0.000838s | 0.000839s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000855s | 0.000831s | 0.000833s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000832s | 0.000833s | 0.000848s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000856s | 0.000840s | 0.000843s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000881s | 0.000863s | 0.000852s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000849s | 0.000849s | 0.000847s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000863s | 0.000838s | 0.000842s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000831s | 0.000826s | 0.000867s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000867s | 0.000846s | 0.000862s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000846s | 0.000821s | 0.000864s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000906s | 0.000888s | 0.000921s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000886s | 0.000871s | 0.000928s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000902s | 0.000884s | 0.000971s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000850s | 0.000831s | 0.000851s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000858s | 0.000847s | 0.000894s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000848s | 0.000824s | 0.000877s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000857s | 0.000822s | 0.000856s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000863s | 0.000840s | 0.000849s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000852s | 0.000831s | 0.000844s | byte equality observed |
| integral_constant_test.test | 10 | 0.000415s | 0.000401s | 0.000843s | byte equality observed |
| is_abstract_test.test | 10 | 0.000852s | 0.000831s | 0.000868s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000853s | 0.000836s | 0.000848s | byte equality observed |
| is_array_test.test | 10 | 0.000843s | 0.000828s | 0.000853s | byte equality observed |
| is_assignable_test.test | 10 | 0.000853s | 0.000856s | 0.000856s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000862s | 0.000846s | 0.000884s | byte equality observed |
| is_base_of_test.test | 10 | 0.000869s | 0.000826s | 0.000847s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000836s | 0.000831s | 0.000863s | byte equality observed |
| is_class_test.test | 10 | 0.000842s | 0.000830s | 0.000856s | byte equality observed |
| is_complete_test.test | 10 | 0.000832s | 0.000824s | 0.000878s | byte equality observed |
| is_complex_test.test | 10 | 0.000860s | 0.000844s | 0.000855s | byte equality observed |
| is_compound_test.test | 10 | 0.000853s | 0.000824s | 0.000859s | byte equality observed |
| is_const_test.test | 10 | 0.000843s | 0.000836s | 0.000881s | byte equality observed |
| is_constructible_test.test | 10 | 0.000844s | 0.000836s | 0.000865s | byte equality observed |
| is_convertible_test.test | 10 | 0.000864s | 0.000841s | 0.000858s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000839s | 0.000821s | 0.000865s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000844s | 0.000841s | 0.000861s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000843s | 0.000842s | 0.000879s | byte equality observed |
| is_destructible_test.test | 10 | 0.000859s | 0.000832s | 0.000862s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000849s | 0.000836s | 0.000867s | byte equality observed |
| is_detected_test.test | 10 | 0.000852s | 0.000855s | 0.000884s | byte equality observed |
| is_empty_test.test | 10 | 0.000824s | 0.000844s | 0.000868s | byte equality observed |
| is_enum_test.test | 10 | 0.000835s | 0.000837s | 0.000877s | byte equality observed |
| is_final_test.test | 10 | 0.000844s | 0.000850s | 0.000860s | byte equality observed |
| is_float_test.test | 10 | 0.000849s | 0.000846s | 0.000870s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000845s | 0.000837s | 0.000879s | byte equality observed |
| is_function_test.test | 10 | 0.000843s | 0.000827s | 0.000858s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000859s | 0.000833s | 0.000870s | byte equality observed |
| is_integral_test.test | 10 | 0.000850s | 0.000835s | 0.000879s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000857s | 0.000849s | 0.000872s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000842s | 0.000838s | 0.000853s | byte equality observed |
| is_member_func_test.test | 10 | 0.000836s | 0.000835s | 0.000879s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000855s | 0.000829s | 0.000887s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000837s | 0.000819s | 0.000867s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000856s | 0.000854s | 0.000850s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000844s | 0.000820s | 0.000859s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000851s | 0.000854s | 0.000853s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000852s | 0.000834s | 0.000873s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000834s | 0.000851s | 0.000868s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000849s | 0.000863s | 0.000863s | byte equality observed |
| is_object_test.test | 10 | 0.000840s | 0.000844s | 0.000841s | byte equality observed |
| is_pod_test.test | 10 | 0.000849s | 0.000853s | 0.000860s | byte equality observed |
| is_pointer_test.test | 10 | 0.000860s | 0.000828s | 0.000868s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000846s | 0.000834s | 0.000848s | byte equality observed |
| is_reference_test.test | 10 | 0.000853s | 0.000833s | 0.000868s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000854s | 0.000825s | 0.000859s | byte equality observed |
| is_same_test.test | 10 | 0.000864s | 0.000852s | 0.000866s | byte equality observed |
| is_scalar_test.test | 10 | 0.000846s | 0.000837s | 0.000875s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000836s | 0.000851s | 0.000855s | byte equality observed |
| is_signed_test.test | 10 | 0.000843s | 0.000842s | 0.000876s | byte equality observed |
| is_stateless_test.test | 10 | 0.000844s | 0.000850s | 0.000869s | byte equality observed |
| is_swappable_test.test | 10 | 0.000836s | 0.000839s | 0.000875s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000878s | 0.000866s | 0.000883s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000850s | 0.000833s | 0.000859s | byte equality observed |
| is_union_test.test | 10 | 0.000842s | 0.000827s | 0.000867s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000839s | 0.000839s | 0.000849s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000833s | 0.000815s | 0.000879s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000846s | 0.000851s | 0.000858s | byte equality observed |
| is_void_test.test | 10 | 0.000845s | 0.000837s | 0.000870s | byte equality observed |
| is_volatile_test.test | 10 | 0.000861s | 0.000858s | 0.000880s | byte equality observed |
| make_signed_test.test | 10 | 0.000851s | 0.000849s | 0.000864s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000858s | 0.000852s | 0.000860s | byte equality observed |
| make_void_test.test | 10 | 0.000845s | 0.000851s | 0.000879s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000417s | 0.000423s | 0.000853s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000417s | 0.000432s | 0.000851s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000415s | 0.000424s | 0.000869s | byte equality observed |
| negation_test.test | 10 | 0.000885s | 0.000877s | 0.000856s | byte equality observed |
| promote_basic_test.test | 10 | 0.000403s | 0.000428s | 0.000868s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000417s | 0.000416s | 0.000857s | byte equality observed |
| promote_enum_test.test | 10 | 0.000413s | 0.000423s | 0.000866s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000417s | 0.000402s | 0.000864s | byte equality observed |
| rank_test.test | 10 | 0.000858s | 0.000870s | 0.000855s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000837s | 0.000845s | 0.000847s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000852s | 0.000862s | 0.000858s | byte equality observed |
| remove_const_test.test | 10 | 0.000832s | 0.000843s | 0.000871s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000859s | 0.000852s | 0.000852s | byte equality observed |
| remove_cv_test.test | 10 | 0.000846s | 0.000863s | 0.000866s | byte equality observed |
| remove_extent_test.test | 10 | 0.000842s | 0.000845s | 0.000858s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000853s | 0.000841s | 0.000866s | byte equality observed |
| remove_reference_test.test | 10 | 0.000843s | 0.000853s | 0.000857s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000842s | 0.000836s | 0.000839s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000850s | 0.000844s | 0.000853s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000843s | 0.000837s | 0.000851s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000836s | 0.000840s | 0.000866s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000835s | 0.000832s | 0.000849s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000832s | 0.000850s | 0.000884s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000839s | 0.000826s | 0.000871s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000829s | 0.000829s | 0.000863s | byte equality observed |
| type_identity_test.test | 10 | 0.000847s | 0.000846s | 0.000849s | byte equality observed |
| type_traits_test.test | 10 | 0.000407s | 0.000409s | 0.000850s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000938s | 0.000943s | 0.000962s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
