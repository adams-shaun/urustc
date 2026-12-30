# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.098238 | 0.253166 | 0.343175 | 0.001550 | 0.001534 | 0.001648 |
| type_traits_test.test | RUN | 0.132757 | 0.266779 | 0.346420 | 0.000496 | 0.000585 | 0.001671 |
| type_identity_test.test | RUN | 0.253667 | 0.853382 | 1.755385 | 0.001541 | 0.001671 | 0.001668 |
| tricky_rvalue_test.test | RUN | 0.088481 | 0.203641 | 0.272698 | 0.001599 | 0.001398 | 0.001502 |
| tricky_partial_spec_test.test | RUN | 0.111644 | 0.289137 | 0.432911 | 0.001479 | 0.001486 | 0.001410 |
| tricky_is_enum_test.test | RUN | 0.085523 | 0.191966 | 0.262744 | 0.001508 | 0.001364 | 0.001461 |
| tricky_incomplete_type_test.test | RUN | 0.142592 | 0.294168 | 0.434610 | 0.001363 | 0.001456 | 0.001640 |
| tricky_function_type_test.test | RUN | 0.121123 | 0.323215 | 0.477884 | 0.001648 | 0.001517 | 0.001425 |
| tricky_add_pointer_test.test | RUN | 0.176884 | 0.526819 | 1.004711 | 0.001630 | 0.001726 | 0.001673 |
| tricky_abstract_type_test.test | RUN | 0.091827 | 0.199072 | 0.268109 | 0.001711 | 0.001718 | 0.001641 |
| remove_volatile_test.test | RUN | 0.232088 | 0.777361 | 1.553766 | 0.001726 | 0.001806 | 0.001564 |
| remove_reference_test.test | RUN | 0.237954 | 0.819165 | 1.649002 | 0.001452 | 0.001598 | 0.001488 |
| remove_pointer_test.test | RUN | 0.257897 | 0.851085 | 1.718152 | 0.001662 | 0.001483 | 0.001620 |
| remove_extent_test.test | RUN | 0.245793 | 0.812305 | 1.604011 | 0.001571 | 0.001787 | 0.001654 |
| remove_cv_test.test | RUN | 0.236809 | 0.821785 | 1.654041 | 0.001645 | 0.001736 | 0.001657 |
| remove_cv_ref_test.test | RUN | 0.495548 | 1.943824 | 3.948443 | 0.001678 | 0.001196 | 0.001560 |
| remove_const_test.test | RUN | 0.231736 | 0.765925 | 1.538211 | 0.001624 | 0.001762 | 0.001656 |
| remove_bounds_test.test | RUN | 0.244032 | 0.827359 | 1.667522 | 0.001648 | 0.001512 | 0.001604 |
| remove_all_extents_test.test | RUN | 0.241674 | 0.807626 | 1.507143 | 0.001490 | 0.001572 | 0.001264 |
| rank_test.test | RUN | 0.092867 | 0.212059 | 0.276344 | 0.001499 | 0.001662 | 0.001407 |
| promote_mpl_test.test | RUN | 0.075192 | 0.187450 | 0.204135 | 0.000601 | 0.000587 | 0.001730 |
| promote_enum_test.test | RUN | 0.020332 | 0.049678 | 0.054358 | 0.000636 | 0.000627 | 0.001612 |
| promote_enum_msvc_bug_test.test | RUN | 0.017441 | 0.045510 | 0.048461 | 0.000541 | 0.000665 | 0.001708 |
| promote_basic_test.test | RUN | 0.021134 | 0.057129 | 0.058942 | 0.000643 | 0.000669 | 0.001615 |
| negation_test.test | RUN | 0.088546 | 0.192850 | 0.262534 | 0.001334 | 0.001461 | 0.001294 |
| mpl_interop_test3.test | RUN | 0.067571 | 0.177631 | 0.176968 | 0.000511 | 0.000663 | 0.001639 |
| mpl_interop_test2.test | RUN | 0.026153 | 0.054133 | 0.055559 | 0.000599 | 0.000578 | 0.001728 |
| mpl_interop_test1.test | RUN | 0.014815 | 0.040098 | 0.042532 | 0.000756 | 0.000744 | 0.001560 |
| make_void_test.test | RUN | 0.092495 | 0.207772 | 0.275813 | 0.001577 | 0.001729 | 0.001672 |
| make_unsigned_test.test | RUN | 0.110124 | 0.267905 | 0.370041 | 0.001411 | 0.001548 | 0.001649 |
| make_signed_test.test | RUN | 0.109353 | 0.268034 | 0.364709 | 0.001464 | 0.001535 | 0.001532 |
| is_volatile_test.test | RUN | 0.099170 | 0.234413 | 0.309433 | 0.001519 | 0.001552 | 0.001568 |
| is_void_test.test | RUN | 0.096318 | 0.221615 | 0.284333 | 0.001622 | 0.001730 | 0.001552 |
| is_virtual_base_of_test.test | RUN | 0.111132 | 0.277255 | 0.400737 | 0.001499 | 0.001457 | 0.001171 |
| is_unsigned_test.test | RUN | 0.098056 | 0.222227 | 0.298078 | 0.001436 | 0.001421 | 0.001594 |
| is_unscoped_enum_test.test | RUN | 0.095004 | 0.207397 | 0.253766 | 0.001411 | 0.001600 | 0.001366 |
| is_union_test.test | RUN | 0.098106 | 0.248403 | 0.347455 | 0.001698 | 0.001491 | 0.001587 |
| is_unbounded_array_test.test | RUN | 0.091417 | 0.207919 | 0.298456 | 0.001410 | 0.001617 | 0.001686 |
| is_trivially_copyable_test.test | RUN | 0.147712 | 0.441816 | 0.688199 | 0.001554 | 0.001289 | 0.001330 |
| is_swappable_test.test | RUN | 0.122139 | 0.330066 | 0.535810 | 0.001274 | 0.001516 | 0.001574 |
| is_stateless_test.test | RUN | 0.131271 | 0.377857 | 0.594417 | 0.001459 | 0.001378 | 0.001464 |
| is_signed_test.test | RUN | 0.093147 | 0.228876 | 0.287212 | 0.001435 | 0.001653 | 0.001486 |
| is_scoped_enum_test.test | RUN | 0.093745 | 0.204384 | 0.255445 | 0.001638 | 0.001692 | 0.001615 |
| is_scalar_test.test | RUN | 0.122436 | 0.342013 | 0.530636 | 0.001410 | 0.001700 | 0.001310 |
| is_same_test.test | RUN | 0.091226 | 0.214824 | 0.272660 | 0.001539 | 0.001642 | 0.001400 |
| is_rvalue_reference_test.test | RUN | 0.090013 | 0.241168 | 0.328229 | 0.001292 | 0.001648 | 0.001420 |
| is_reference_test.test | RUN | 0.097685 | 0.239341 | 0.339128 | 0.001689 | 0.001711 | 0.001672 |
| is_polymorphic_test.test | RUN | 0.099478 | 0.240633 | 0.339507 | 0.001472 | 0.001521 | 0.001614 |
| is_pointer_test.test | RUN | 0.095866 | 0.245161 | 0.354249 | 0.001523 | 0.001482 | 0.001632 |
| is_pod_test.test | RUN | 0.125032 | 0.377615 | 0.615552 | 0.001506 | 0.001323 | 0.001655 |
| is_object_test.test | RUN | 0.090966 | 0.200745 | 0.249975 | 0.001564 | 0.001547 | 0.001578 |
| is_nothrow_swappable_test.test | RUN | 0.134233 | 0.362048 | 0.597082 | 0.001598 | 0.001402 | 0.001370 |
| is_nothrow_move_constructible_test.test | RUN | 0.124418 | 0.366228 | 0.594555 | 0.001732 | 0.001358 | 0.001305 |
| is_nothrow_move_assignable_test.test | RUN | 0.127719 | 0.359209 | 0.595218 | 0.001413 | 0.001603 | 0.001636 |
| is_noncopyable_test.test | RUN | 0.093179 | 0.202450 | 0.282643 | 0.001345 | 0.001425 | 0.001511 |
| is_member_pointer_test.test | RUN | 0.095739 | 0.206906 | 0.290389 | 0.001807 | 0.001493 | 0.001481 |
| is_member_obj_test.test | RUN | 0.091503 | 0.208484 | 0.275697 | 0.001602 | 0.001581 | 0.001375 |
| is_member_func_test.test | RUN | 0.095737 | 0.223554 | 0.308339 | 0.001456 | 0.001455 | 0.001298 |
| is_lvalue_reference_test.test | RUN | 0.095530 | 0.236762 | 0.341909 | 0.001375 | 0.001680 | 0.001624 |
| is_list_constructible_test.test | RUN | 0.111050 | 0.283167 | 0.382671 | 0.001710 | 0.001557 | 0.001652 |
| is_integral_test.test | RUN | 0.115249 | 0.324719 | 0.496652 | 0.001490 | 0.001519 | 0.001427 |
| is_fundamental_test.test | RUN | 0.115405 | 0.329642 | 0.491253 | 0.001404 | 0.001568 | 0.001346 |
| is_function_test.test | RUN | 0.092867 | 0.223496 | 0.303003 | 0.001486 | 0.001375 | 0.001397 |
| is_floating_point_test.test | RUN | 0.097934 | 0.237692 | 0.333441 | 0.001650 | 0.001608 | 0.001608 |
| is_float_test.test | RUN | 0.094848 | 0.236639 | 0.340782 | 0.001524 | 0.001524 | 0.001516 |
| is_final_test.test | RUN | 0.094226 | 0.242890 | 0.342332 | 0.001205 | 0.001310 | 0.001447 |
| is_enum_test.test | RUN | 0.087057 | 0.209032 | 0.280274 | 0.001097 | 0.001311 | 0.001282 |
| is_empty_test.test | RUN | 0.096843 | 0.225360 | 0.306100 | 0.001672 | 0.001587 | 0.001650 |
| is_detected_test.test | RUN | 0.088266 | 0.190822 | 0.256087 | 0.001426 | 0.001421 | 0.001532 |
| is_detected_exact_test.test | RUN | 0.084810 | 0.197915 | 0.257745 | 0.001662 | 0.001466 | 0.001443 |
| is_destructible_test.test | RUN | 0.122573 | 0.372880 | 0.566889 | 0.001346 | 0.001675 | 0.001602 |
| is_default_constr_test.test | RUN | 0.125779 | 0.370051 | 0.613179 | 0.001742 | 0.001630 | 0.001522 |
| is_copy_constructible_test.test | RUN | 0.130413 | 0.397709 | 0.622411 | 0.001676 | 0.001601 | 0.001485 |
| is_copy_assignable_test.test | RUN | 0.127834 | 0.390018 | 0.632427 | 0.001349 | 0.001448 | 0.001429 |
| is_convertible_test.test | RUN | 0.126264 | 0.345384 | 0.507596 | 0.001363 | 0.001702 | 0.001635 |
| is_constructible_test.test | RUN | 0.103243 | 0.255411 | 0.383483 | 0.001653 | 0.001601 | 0.001415 |
| is_const_test.test | RUN | 0.092029 | 0.224636 | 0.321109 | 0.001278 | 0.001404 | 0.001493 |
| is_compound_test.test | RUN | 0.087222 | 0.204466 | 0.254844 | 0.001585 | 0.001492 | 0.001602 |
| is_complex_test.test | RUN | 0.116333 | 0.268946 | 0.348669 | 0.001512 | 0.001685 | 0.001653 |
| is_complete_test.test | RUN | 0.103582 | 0.264319 | 0.411545 | 0.001718 | 0.001420 | 0.001064 |
| is_class_test.test | RUN | 0.096650 | 0.238275 | 0.328052 | 0.001490 | 0.001315 | 0.001642 |
| is_bounded_array_test.test | RUN | 0.088477 | 0.213240 | 0.299927 | 0.001449 | 0.001400 | 0.001091 |
| is_base_of_test.test | RUN | 0.097836 | 0.228181 | 0.331648 | 0.001602 | 0.001577 | 0.001644 |
| is_base_and_derived_test.test | RUN | 0.095207 | 0.225802 | 0.326173 | 0.001656 | 0.001436 | 0.001439 |
| is_assignable_test.test | RUN | 0.114496 | 0.322307 | 0.455960 | 0.001514 | 0.001536 | 0.001618 |
| is_array_test.test | RUN | 0.094802 | 0.221112 | 0.312516 | 0.001438 | 0.001364 | 0.001515 |
| is_arithmetic_test.test | RUN | 0.116988 | 0.316008 | 0.488668 | 0.001512 | 0.001649 | 0.002208 |
| is_abstract_test.test | RUN | 0.205215 | 0.871735 | 1.672864 | 0.001577 | 0.001440 | 0.001400 |
| integral_constant_test.test | RUN | 0.017563 | 0.035556 | 0.043926 | 0.000650 | 0.000770 | 0.001675 |
| has_virtual_destructor_test.test | RUN | 0.099641 | 0.251846 | 0.415364 | 0.001350 | 0.001800 | 0.001618 |
| has_unary_plus_test.test | RUN | 0.188231 | 0.988935 | 1.345693 | 0.001569 | 0.001464 | 0.001631 |
| has_unary_minus_test.test | RUN | 0.187633 | 0.921325 | 1.284748 | 0.001594 | 0.001410 | 0.001681 |
| has_trivial_move_constructor_test.test | RUN | 0.128708 | 0.383572 | 0.622671 | 0.001432 | 0.001422 | 0.001705 |
| has_trivial_move_assign_test.test | RUN | 0.124932 | 0.379773 | 0.597548 | 0.001400 | 0.001626 | 0.001679 |
| has_trivial_destructor_test.test | RUN | 0.126368 | 0.384741 | 0.633304 | 0.001685 | 0.001562 | 0.001611 |
| has_trivial_copy_test.test | RUN | 0.130924 | 0.388896 | 0.651507 | 0.001744 | 0.001552 | 0.001280 |
| has_trivial_constr_test.test | RUN | 0.129912 | 0.390408 | 0.632767 | 0.001468 | 0.001450 | 0.001776 |
| has_trivial_assign_test.test | RUN | 0.126039 | 0.382177 | 0.629171 | 0.001452 | 0.001822 | 0.001863 |
| has_right_shift_test.test | RUN | 0.198040 | 0.743077 | 1.372982 | 0.001554 | 0.001714 | 0.001453 |
| has_right_shift_assign_test.test | RUN | 0.184983 | 0.723506 | 1.298456 | 0.001408 | 0.001482 | 0.001447 |
| has_prefix_classes3_test.test | RUN | 0.136009 | 0.420019 | 0.643368 | 0.001474 | 0.001468 | 0.001633 |
| has_prefix_classes2_test.test | RUN | 0.135967 | 0.403151 | 0.629186 | 0.001463 | 0.001472 | 0.001440 |
| has_prefix_classes1_test.test | RUN | 0.139274 | 0.411595 | 0.633150 | 0.001574 | 0.001522 | 0.001552 |
| has_prefix_classes0_test.test | RUN | 0.136340 | 0.405754 | 0.633331 | 0.001363 | 0.001590 | 0.001500 |
| has_pre_increment_test.test | RUN | 0.180936 | 1.018331 | 1.266244 | 0.001460 | 0.001593 | 0.001357 |
| has_pre_decrement_test.test | RUN | 0.182325 | 0.966884 | 1.258616 | 0.001459 | 0.001520 | 0.001459 |
| has_postfix_classes3_test.test | RUN | 0.139631 | 0.416959 | 0.624430 | 0.001562 | 0.001574 | 0.001506 |
| has_postfix_classes2_test.test | RUN | 0.137620 | 0.396402 | 0.634610 | 0.001317 | 0.001299 | 0.001450 |
| has_postfix_classes1_test.test | RUN | 0.138699 | 0.402455 | 0.656737 | 0.001612 | 0.001533 | 0.001426 |
| has_postfix_classes0_test.test | RUN | 0.136570 | 0.403538 | 0.628051 | 0.001598 | 0.001473 | 0.001450 |
| has_post_increment_test.test | RUN | 0.185890 | 0.960370 | 1.245928 | 0.001532 | 0.001629 | 0.001393 |
| has_post_decrement_test.test | RUN | 0.184851 | 0.976390 | 1.243648 | 0.001403 | 0.001458 | 0.001265 |
| has_plus_test.test | RUN | 0.189337 | 0.685747 | 1.238048 | 0.001372 | 0.001407 | 0.001462 |
| has_plus_assign_test.test | RUN | 0.193014 | 0.699492 | 1.229541 | 0.001400 | 0.001355 | 0.001206 |
| has_operator_new_test.test | RUN | 0.126192 | 0.357047 | 0.583074 | 0.001452 | 0.001648 | 0.001280 |
| has_nothrow_destructor_test.test | RUN | 0.127816 | 0.385365 | 0.644028 | 0.001412 | 0.001658 | 0.001512 |
| has_nothrow_copy_test.test | RUN | 0.127738 | 0.376144 | 0.588262 | 0.001282 | 0.001520 | 0.001448 |
| has_nothrow_constr_test.test | RUN | 0.122092 | 0.366918 | 0.563108 | 0.001613 | 0.001344 | 0.001576 |
| has_nothrow_assign_test.test | RUN | 0.123777 | 0.365644 | 0.600605 | 0.001662 | 0.001509 | 0.001405 |
| has_not_equal_to_test.test | RUN | 0.186452 | 0.943778 | 1.266353 | 0.001648 | 0.001626 | 0.001592 |
| has_negate_test.test | RUN | 0.180660 | 0.652630 | 1.198614 | 0.001476 | 0.001370 | 0.001570 |
| has_multiplies_test.test | RUN | 0.184533 | 0.674175 | 1.207090 | 0.001414 | 0.001367 | 0.001615 |
| has_multiplies_assign_test.test | RUN | 0.187692 | 0.675784 | 1.201506 | 0.001478 | 0.001597 | 0.001451 |
| has_modulus_test.test | RUN | 0.183323 | 0.664097 | 1.222383 | 0.001626 | 0.001683 | 0.001587 |
| has_modulus_assign_test.test | RUN | 0.180240 | 0.695327 | 1.239615 | 0.001433 | 0.001380 | 0.001423 |
| has_minus_test.test | RUN | 0.191369 | 0.694162 | 1.252324 | 0.001473 | 0.001600 | 0.001439 |
| has_minus_assign_test.test | RUN | 0.193562 | 0.673450 | 1.232061 | 0.001596 | 0.001628 | 0.001383 |
| has_logical_or_test.test | RUN | 0.190794 | 0.695144 | 1.209724 | 0.001588 | 0.001551 | 0.001469 |
| has_logical_not_test.test | RUN | 0.183062 | 0.670052 | 1.190013 | 0.001330 | 0.001355 | 0.001515 |
| has_logical_and_test.test | RUN | 0.190474 | 0.699111 | 1.203507 | 0.001395 | 0.001630 | 0.001180 |
| has_less_test.test | RUN | 0.184927 | 0.918485 | 1.198231 | 0.001610 | 0.001624 | 0.001478 |
| has_less_equal_test.test | RUN | 0.184437 | 0.928301 | 1.212454 | 0.001647 | 0.001470 | 0.001462 |
| has_left_shift_test.test | RUN | 0.205177 | 0.880968 | 1.589388 | 0.001494 | 0.001313 | 0.001315 |
| has_left_shift_assign_test.test | RUN | 0.191207 | 0.654394 | 1.191299 | 0.001346 | 0.001397 | 0.001216 |
| has_greater_test.test | RUN | 0.187483 | 0.938400 | 1.237245 | 0.001528 | 0.001658 | 0.001210 |
| has_greater_equal_test.test | RUN | 0.188057 | 0.903620 | 1.205472 | 0.001635 | 0.001705 | 0.001454 |
| has_equal_to_test.test | RUN | 0.188715 | 0.914993 | 1.246604 | 0.001274 | 0.001494 | 0.001250 |
| has_divides_test.test | RUN | 0.184292 | 0.682151 | 1.237511 | 0.001488 | 0.001538 | 0.001078 |
| has_divides_assign_test.test | RUN | 0.192451 | 0.680871 | 1.203061 | 0.001704 | 0.001601 | 0.001323 |
| has_dereference_test.test | RUN | 0.189139 | 0.670921 | 1.175300 | 0.001608 | 0.001669 | 0.001452 |
| has_complement_test.test | RUN | 0.188502 | 0.954715 | 1.180870 | 0.001319 | 0.001648 | 0.001549 |
| has_bit_xor_test.test | RUN | 0.187972 | 0.689831 | 1.227795 | 0.001442 | 0.001583 | 0.001303 |
| has_bit_xor_assign_test.test | RUN | 0.187265 | 0.676476 | 1.229659 | 0.001654 | 0.001658 | 0.001124 |
| has_bit_or_test.test | RUN | 0.187369 | 0.678741 | 1.184506 | 0.001616 | 0.001698 | 0.001444 |
| has_bit_or_assign_test.test | RUN | 0.187495 | 0.685315 | 1.216520 | 0.001385 | 0.001598 | 0.001618 |
| has_bit_and_test.test | RUN | 0.182983 | 0.684051 | 1.230232 | 0.001224 | 0.001630 | 0.001326 |
| has_bit_and_assign_test.test | RUN | 0.186117 | 0.670254 | 1.210985 | 0.001413 | 0.001736 | 0.001206 |
| has_binary_classes9_test.test | RUN | 0.197220 | 0.832481 | 1.353845 | 0.001584 | 0.001653 | 0.001478 |
| has_binary_classes8_test.test | RUN | 0.196018 | 0.815526 | 1.316616 | 0.001319 | 0.001652 | 0.001382 |
| has_binary_classes7_test.test | RUN | 0.195802 | 0.870618 | 1.371210 | 0.001317 | 0.001718 | 0.001132 |
| has_binary_classes6_test.test | RUN | 0.200108 | 0.815214 | 1.372508 | 0.001656 | 0.001642 | 0.001079 |
| has_binary_classes5_test.test | RUN | 0.203409 | 0.793462 | 1.367998 | 0.001392 | 0.001691 | 0.001459 |
| has_binary_classes4_test.test | RUN | 0.201998 | 0.796369 | 1.328224 | 0.001315 | 0.001629 | 0.001430 |
| has_binary_classes3_test.test | RUN | 0.205472 | 0.798269 | 1.387099 | 0.001329 | 0.001664 | 0.001409 |
| has_binary_classes2_test.test | RUN | 0.204703 | 0.839493 | 1.397972 | 0.001472 | 0.001581 | 0.001209 |
| has_binary_classes1_test.test | RUN | 0.200105 | 0.796018 | 1.336974 | 0.001475 | 0.001306 | 0.001488 |
| has_binary_classes0_test.test | RUN | 0.201134 | 0.809676 | 1.356998 | 0.001378 | 0.001449 | 0.001290 |
| function_traits_test.test | RUN | 0.092711 | 0.222130 | 0.309309 | 0.001515 | 0.001464 | 0.001489 |
| floating_point_promotion_test.test | RUN | 0.086831 | 0.208906 | 0.291596 | 0.001448 | 0.001429 | 0.001382 |
| extent_test.test | RUN | 0.089391 | 0.216781 | 0.281841 | 0.001340 | 0.001559 | 0.001410 |
| enable_if_test.test | RUN | 0.085882 | 0.185986 | 0.245631 | 0.001428 | 0.001448 | 0.001433 |
| disjunction_test.test | RUN | 0.088080 | 0.192920 | 0.262079 | 0.001469 | 0.001504 | 0.001554 |
| detected_test.test | RUN | 0.087485 | 0.187052 | 0.239100 | 0.001580 | 0.001514 | 0.001125 |
| detected_or_test.test | RUN | 0.089057 | 0.191003 | 0.245270 | 0.001439 | 0.001750 | 0.001265 |
| decay_test.test | RUN | 0.226870 | 0.727343 | 1.420194 | 0.001468 | 0.001539 | 0.001250 |
| cxx14_aliases_test.test | RUN | 0.138221 | 0.284811 | 0.381244 | 0.001702 | 0.001624 | 0.001506 |
| copy_reference_test.test | RUN | 0.089320 | 0.203628 | 0.256757 | 0.001408 | 0.001486 | 0.001441 |
| copy_cv_test.test | RUN | 0.091399 | 0.204153 | 0.281178 | 0.001351 | 0.001615 | 0.001312 |
| copy_cv_ref_test.test | RUN | 0.128756 | 0.327915 | 0.585247 | 0.001402 | 0.001396 | 0.001542 |
| conjunction_test.test | RUN | 0.088579 | 0.195131 | 0.252567 | 0.001372 | 0.001446 | 0.001595 |
| conditional_test.test | RUN | 0.090228 | 0.193428 | 0.245859 | 0.001643 | 0.001289 | 0.001447 |
| common_type_test.test | RUN | 0.120753 | 0.286541 | 0.478770 | 0.001493 | 0.001352 | 0.001451 |
| common_type_sfinae_test.test | RUN | 0.086697 | 0.186765 | 0.229143 | 0.001468 | 0.001395 | 0.001258 |
| common_type_sfinae2_test.test | RUN | 0.090377 | 0.196278 | 0.239392 | 0.001402 | 0.001374 | 0.001414 |
| common_type_6_test.test | RUN | 0.093049 | 0.202175 | 0.270690 | 0.001474 | 0.001342 | 0.001401 |
| common_type_5_test.test | RUN | 0.090646 | 0.195834 | 0.259324 | 0.001406 | 0.001588 | 0.001350 |
| common_type_4_test.test | RUN | 0.095641 | 0.215338 | 0.304871 | 0.001418 | 0.001452 | 0.001310 |
| common_type_3_test.test | RUN | 0.081115 | 0.186157 | 0.239058 | 0.001324 | 0.001308 | 0.001239 |
| common_type_2_test.test | RUN | 0.114499 | 0.284207 | 0.462141 | 0.001478 | 0.001662 | 0.001038 |
| alignment_of_test.test | RUN | 0.093987 | 0.235609 | 0.315343 | 0.001383 | 0.001403 | 0.001196 |
| alignment_of_a2_test.test | RUN | 0.094348 | 0.231397 | 0.306644 | 0.001485 | 0.001516 | 0.001240 |
| aligned_storage_test.test | RUN | 0.096023 | 0.237545 | 0.288628 | 0.001472 | 0.001499 | 0.001394 |
| aligned_storage_empy_test.test | RUN | 0.109656 | 0.262678 | 0.385798 | 0.001380 | 0.001608 | 0.001234 |
| aligned_storage_a2_test.test | RUN | 0.092625 | 0.223326 | 0.292680 | 0.001662 | 0.001708 | 0.001549 |
| add_volatile_test.test | RUN | 0.201284 | 0.633232 | 1.271246 | 0.001581 | 0.001437 | 0.001260 |
| add_rvalue_reference_test.test | RUN | 0.229647 | 0.717830 | 1.508816 | 0.001278 | 0.001448 | 0.001518 |
| add_reference_test.test | RUN | 0.224487 | 0.694818 | 1.445527 | 0.001669 | 0.001521 | 0.001382 |
| add_pointer_test.test | RUN | 0.145066 | 0.395597 | 0.753505 | 0.001443 | 0.001223 | 0.001475 |
| add_lvalue_reference_test.test | RUN | 0.229070 | 0.706280 | 1.415525 | 0.001630 | 0.001460 | 0.001388 |
| add_cv_test.test | RUN | 0.215161 | 0.663794 | 1.359179 | 0.001455 | 0.001144 | 0.001557 |
| add_const_test.test | RUN | 0.215152 | 0.662417 | 1.363287 | 0.001388 | 0.001500 | 0.001505 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.084216 | 0.179989 | 0.224524 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.086923 | 0.182069 | 0.241483 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.080280 | 0.176622 | 0.216852 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.081138 | 0.168293 | 0.215137 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.080637 | 0.161325 | 0.229777 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.081560 | 0.163008 | 0.220981 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.080684 | 0.177335 | 0.223689 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.080238 | 0.176864 | 0.221956 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.080033 | 0.177656 | 0.220625 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.081626 | 0.176642 | 0.225610 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.079777 | 0.180443 | 0.225822 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.079075 | 0.179152 | 0.223967 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.079442 | 0.177832 | 0.224983 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.079852 | 0.171481 | 0.223223 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.079903 | 0.179768 | 0.227268 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.080613 | 0.172375 | 0.220928 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.079727 | 0.168261 | 0.225670 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.080195 | 0.165572 | 0.220977 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.082515 | 0.181206 | 0.225007 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.083575 | 0.170654 | 0.220929 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.083095 | 0.174615 | 0.222948 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.081987 | 0.170754 | 0.222028 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.124327 | 0.371065 | 0.609834 | 0.001486 | 0.001591 | 0.001350 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.117573 | 0.378383 | 0.592826 | 0.001293 | 0.001393 | 0.001378 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.120000 | 0.377278 | 0.599238 | 0.001412 | 0.001498 | 0.001218 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.121876 | 0.373146 | 0.603475 | 0.001125 | 0.001134 | 0.001099 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.079785 | 0.254752 | 0.354199 | 0.001176 | 0.001171 | 0.001075 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.972×, 0.997× | 0.994× |
| clang | 1.026× | 1.027×, 1.025× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000892s | 0.000849s | 0.000903s | byte equality observed |
| add_cv_test.test | 10 | 0.000886s | 0.000869s | 0.000908s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000895s | 0.000895s | 0.000903s | byte equality observed |
| add_pointer_test.test | 10 | 0.000885s | 0.000889s | 0.000887s | byte equality observed |
| add_reference_test.test | 10 | 0.000882s | 0.000880s | 0.000891s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000911s | 0.000876s | 0.000882s | byte equality observed |
| add_volatile_test.test | 10 | 0.000897s | 0.000871s | 0.000899s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000986s | 0.000983s | 0.000988s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000890s | 0.000854s | 0.000878s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000987s | 0.000965s | 0.000953s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000868s | 0.000863s | 0.000883s | byte equality observed |
| alignment_of_test.test | 10 | 0.000886s | 0.000878s | 0.000879s | byte equality observed |
| common_type_2_test.test | 10 | 0.000881s | 0.000877s | 0.000885s | byte equality observed |
| common_type_3_test.test | 10 | 0.000887s | 0.000878s | 0.000869s | byte equality observed |
| common_type_4_test.test | 10 | 0.000884s | 0.000880s | 0.000880s | byte equality observed |
| common_type_5_test.test | 10 | 0.000894s | 0.000885s | 0.000891s | byte equality observed |
| common_type_6_test.test | 10 | 0.000894s | 0.000873s | 0.000873s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000877s | 0.000880s | 0.000884s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000897s | 0.000902s | 0.000871s | byte equality observed |
| common_type_test.test | 10 | 0.000892s | 0.000893s | 0.000884s | byte equality observed |
| conditional_test.test | 10 | 0.000895s | 0.000869s | 0.000874s | byte equality observed |
| conjunction_test.test | 10 | 0.000891s | 0.000896s | 0.000881s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000894s | 0.000859s | 0.000891s | byte equality observed |
| copy_cv_test.test | 10 | 0.000893s | 0.000873s | 0.000874s | byte equality observed |
| copy_reference_test.test | 10 | 0.000880s | 0.000882s | 0.000899s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000890s | 0.000871s | 0.000876s | byte equality observed |
| decay_test.test | 10 | 0.000918s | 0.000881s | 0.000913s | byte equality observed |
| detected_or_test.test | 10 | 0.000891s | 0.000880s | 0.000881s | byte equality observed |
| detected_test.test | 10 | 0.000891s | 0.000873s | 0.000912s | byte equality observed |
| disjunction_test.test | 10 | 0.000893s | 0.000888s | 0.000883s | byte equality observed |
| enable_if_test.test | 10 | 0.000910s | 0.000903s | 0.000908s | byte equality observed |
| extent_test.test | 10 | 0.000876s | 0.000879s | 0.000897s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000903s | 0.000887s | 0.000898s | byte equality observed |
| function_traits_test.test | 10 | 0.000906s | 0.000879s | 0.000885s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000880s | 0.000884s | 0.000895s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000894s | 0.000884s | 0.000893s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000901s | 0.000883s | 0.000886s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000887s | 0.000880s | 0.000888s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000872s | 0.000869s | 0.000905s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000879s | 0.000880s | 0.000897s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000898s | 0.000857s | 0.000883s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000906s | 0.000881s | 0.000896s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000895s | 0.000883s | 0.000893s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000894s | 0.000857s | 0.000879s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000907s | 0.000894s | 0.000886s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000897s | 0.000855s | 0.000883s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000893s | 0.000861s | 0.000912s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000902s | 0.000864s | 0.000883s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000900s | 0.000871s | 0.000896s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000890s | 0.000869s | 0.000873s | byte equality observed |
| has_complement_test.test | 10 | 0.000902s | 0.000883s | 0.000899s | byte equality observed |
| has_dereference_test.test | 10 | 0.000878s | 0.000872s | 0.000890s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000891s | 0.000870s | 0.000881s | byte equality observed |
| has_divides_test.test | 10 | 0.000882s | 0.000865s | 0.000877s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000891s | 0.000860s | 0.000877s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000898s | 0.000863s | 0.000878s | byte equality observed |
| has_greater_test.test | 10 | 0.000900s | 0.000885s | 0.000914s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000883s | 0.000873s | 0.000884s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000904s | 0.000884s | 0.000891s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000879s | 0.000875s | 0.000887s | byte equality observed |
| has_less_test.test | 10 | 0.000903s | 0.000883s | 0.000887s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000888s | 0.000873s | 0.000899s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000888s | 0.000882s | 0.000892s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000911s | 0.000901s | 0.000889s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000884s | 0.000876s | 0.000892s | byte equality observed |
| has_minus_test.test | 10 | 0.000883s | 0.000864s | 0.000902s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000901s | 0.000915s | 0.000887s | byte equality observed |
| has_modulus_test.test | 10 | 0.000882s | 0.000871s | 0.000899s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000892s | 0.000882s | 0.000887s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000903s | 0.000868s | 0.000909s | byte equality observed |
| has_negate_test.test | 10 | 0.000888s | 0.000871s | 0.000869s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000905s | 0.000870s | 0.000899s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000881s | 0.000889s | 0.000891s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000884s | 0.000881s | 0.000897s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000886s | 0.000880s | 0.000908s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000888s | 0.000869s | 0.000877s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000900s | 0.000877s | 0.000907s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000885s | 0.000883s | 0.000878s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000878s | 0.000874s | 0.000895s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000893s | 0.000873s | 0.000885s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000879s | 0.000860s | 0.000889s | byte equality observed |
| has_plus_test.test | 10 | 0.000879s | 0.000872s | 0.000890s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000886s | 0.000888s | 0.000891s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000888s | 0.000861s | 0.000898s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000880s | 0.000875s | 0.000870s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000887s | 0.000894s | 0.000873s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000905s | 0.000869s | 0.000920s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000874s | 0.000882s | 0.000887s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000891s | 0.000892s | 0.000904s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000904s | 0.000870s | 0.000909s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000898s | 0.000879s | 0.000903s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000893s | 0.000872s | 0.000884s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000890s | 0.000877s | 0.000899s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000879s | 0.000879s | 0.000871s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000892s | 0.000882s | 0.000892s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000893s | 0.000866s | 0.000890s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000960s | 0.000938s | 0.000937s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000937s | 0.000909s | 0.000958s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000949s | 0.000969s | 0.000966s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000884s | 0.000877s | 0.000881s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000900s | 0.000870s | 0.000870s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000884s | 0.000886s | 0.000862s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000903s | 0.000863s | 0.000877s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000889s | 0.000896s | 0.000869s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000888s | 0.000881s | 0.000881s | byte equality observed |
| integral_constant_test.test | 10 | 0.000435s | 0.000430s | 0.000888s | byte equality observed |
| is_abstract_test.test | 10 | 0.000873s | 0.000866s | 0.000882s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000896s | 0.000866s | 0.000846s | byte equality observed |
| is_array_test.test | 10 | 0.000881s | 0.000877s | 0.000892s | byte equality observed |
| is_assignable_test.test | 10 | 0.000884s | 0.000870s | 0.000894s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000880s | 0.000886s | 0.000889s | byte equality observed |
| is_base_of_test.test | 10 | 0.000904s | 0.000879s | 0.000900s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000891s | 0.000868s | 0.000880s | byte equality observed |
| is_class_test.test | 10 | 0.000894s | 0.000880s | 0.000885s | byte equality observed |
| is_complete_test.test | 10 | 0.000886s | 0.000866s | 0.000881s | byte equality observed |
| is_complex_test.test | 10 | 0.000894s | 0.000883s | 0.000912s | byte equality observed |
| is_compound_test.test | 10 | 0.000872s | 0.000876s | 0.000891s | byte equality observed |
| is_const_test.test | 10 | 0.000887s | 0.000887s | 0.000882s | byte equality observed |
| is_constructible_test.test | 10 | 0.000883s | 0.000878s | 0.000889s | byte equality observed |
| is_convertible_test.test | 10 | 0.000896s | 0.000895s | 0.000893s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000893s | 0.000879s | 0.000889s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000896s | 0.000874s | 0.000910s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000905s | 0.000880s | 0.000883s | byte equality observed |
| is_destructible_test.test | 10 | 0.000883s | 0.000875s | 0.000887s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000886s | 0.000871s | 0.000892s | byte equality observed |
| is_detected_test.test | 10 | 0.000878s | 0.000860s | 0.000886s | byte equality observed |
| is_empty_test.test | 10 | 0.000900s | 0.000883s | 0.000903s | byte equality observed |
| is_enum_test.test | 10 | 0.000883s | 0.000886s | 0.000869s | byte equality observed |
| is_final_test.test | 10 | 0.000887s | 0.000904s | 0.000894s | byte equality observed |
| is_float_test.test | 10 | 0.000884s | 0.000918s | 0.000909s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000883s | 0.000916s | 0.000891s | byte equality observed |
| is_function_test.test | 10 | 0.000890s | 0.000864s | 0.000910s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000891s | 0.000856s | 0.000885s | byte equality observed |
| is_integral_test.test | 10 | 0.000887s | 0.000873s | 0.000895s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000878s | 0.000880s | 0.000907s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000916s | 0.000878s | 0.000887s | byte equality observed |
| is_member_func_test.test | 10 | 0.000884s | 0.000871s | 0.000895s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000883s | 0.000881s | 0.000889s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000902s | 0.000893s | 0.000903s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000881s | 0.000868s | 0.000896s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000891s | 0.000853s | 0.000902s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000894s | 0.000873s | 0.000896s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000888s | 0.000863s | 0.000918s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000878s | 0.000886s | 0.000904s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000879s | 0.000891s | 0.000887s | byte equality observed |
| is_object_test.test | 10 | 0.000892s | 0.000868s | 0.000886s | byte equality observed |
| is_pod_test.test | 10 | 0.000878s | 0.000886s | 0.000880s | byte equality observed |
| is_pointer_test.test | 10 | 0.000888s | 0.000871s | 0.000889s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000882s | 0.000882s | 0.000881s | byte equality observed |
| is_reference_test.test | 10 | 0.000909s | 0.000890s | 0.000874s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000880s | 0.000878s | 0.000895s | byte equality observed |
| is_same_test.test | 10 | 0.000899s | 0.000888s | 0.000913s | byte equality observed |
| is_scalar_test.test | 10 | 0.000884s | 0.000893s | 0.000895s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000904s | 0.000893s | 0.000912s | byte equality observed |
| is_signed_test.test | 10 | 0.000891s | 0.000898s | 0.000885s | byte equality observed |
| is_stateless_test.test | 10 | 0.000892s | 0.000874s | 0.000897s | byte equality observed |
| is_swappable_test.test | 10 | 0.000889s | 0.000891s | 0.000890s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000912s | 0.000913s | 0.000916s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000884s | 0.000862s | 0.000890s | byte equality observed |
| is_union_test.test | 10 | 0.000885s | 0.000903s | 0.000884s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000890s | 0.000891s | 0.000896s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000901s | 0.000885s | 0.000880s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000876s | 0.000878s | 0.000898s | byte equality observed |
| is_void_test.test | 10 | 0.000884s | 0.000892s | 0.000894s | byte equality observed |
| is_volatile_test.test | 10 | 0.000888s | 0.000881s | 0.000899s | byte equality observed |
| make_signed_test.test | 10 | 0.000873s | 0.000879s | 0.000899s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000894s | 0.000883s | 0.000894s | byte equality observed |
| make_void_test.test | 10 | 0.000892s | 0.000896s | 0.000879s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000442s | 0.000430s | 0.000891s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000436s | 0.000427s | 0.000887s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000432s | 0.000428s | 0.000880s | byte equality observed |
| negation_test.test | 10 | 0.000927s | 0.000911s | 0.000882s | byte equality observed |
| promote_basic_test.test | 10 | 0.000433s | 0.000427s | 0.000889s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000442s | 0.000438s | 0.000892s | byte equality observed |
| promote_enum_test.test | 10 | 0.000431s | 0.000433s | 0.000881s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000445s | 0.000428s | 0.000921s | byte equality observed |
| rank_test.test | 10 | 0.000903s | 0.000879s | 0.000923s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000910s | 0.000876s | 0.000905s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000912s | 0.000878s | 0.000895s | byte equality observed |
| remove_const_test.test | 10 | 0.000885s | 0.000859s | 0.000913s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000909s | 0.000893s | 0.000888s | byte equality observed |
| remove_cv_test.test | 10 | 0.000892s | 0.000871s | 0.000909s | byte equality observed |
| remove_extent_test.test | 10 | 0.000898s | 0.000897s | 0.000895s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000910s | 0.000864s | 0.000906s | byte equality observed |
| remove_reference_test.test | 10 | 0.000887s | 0.000886s | 0.000880s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000905s | 0.000870s | 0.000909s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000896s | 0.000878s | 0.000884s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000891s | 0.000855s | 0.000900s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000889s | 0.000866s | 0.000888s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000900s | 0.000852s | 0.000906s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000888s | 0.000865s | 0.000913s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000883s | 0.000866s | 0.000883s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000893s | 0.000870s | 0.000877s | byte equality observed |
| type_identity_test.test | 10 | 0.000902s | 0.000876s | 0.000882s | byte equality observed |
| type_traits_test.test | 10 | 0.000433s | 0.000423s | 0.000892s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001007s | 0.000988s | 0.001003s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
