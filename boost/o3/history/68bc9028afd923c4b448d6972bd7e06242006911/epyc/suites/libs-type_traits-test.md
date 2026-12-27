# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.092522 | 0.243153 | 0.323711 | 0.001632 | 0.001517 | 0.001449 |
| type_traits_test.test | RUN | 0.128679 | 0.255605 | 0.305799 | 0.000596 | 0.000519 | 0.001290 |
| type_identity_test.test | RUN | 0.252624 | 0.816477 | 1.639468 | 0.001571 | 0.001620 | 0.001320 |
| tricky_rvalue_test.test | RUN | 0.085702 | 0.195789 | 0.251403 | 0.001575 | 0.001522 | 0.001244 |
| tricky_partial_spec_test.test | RUN | 0.107380 | 0.270915 | 0.386983 | 0.001553 | 0.001510 | 0.001383 |
| tricky_is_enum_test.test | RUN | 0.083837 | 0.179237 | 0.229208 | 0.001591 | 0.001448 | 0.001258 |
| tricky_incomplete_type_test.test | RUN | 0.138596 | 0.274121 | 0.382430 | 0.001558 | 0.001403 | 0.001404 |
| tricky_function_type_test.test | RUN | 0.110713 | 0.298817 | 0.432670 | 0.001658 | 0.001385 | 0.001370 |
| tricky_add_pointer_test.test | RUN | 0.162127 | 0.501673 | 0.949660 | 0.001598 | 0.001686 | 0.001243 |
| tricky_abstract_type_test.test | RUN | 0.089396 | 0.192060 | 0.236106 | 0.001705 | 0.001640 | 0.001081 |
| remove_volatile_test.test | RUN | 0.227909 | 0.740247 | 1.444736 | 0.001582 | 0.001690 | 0.001319 |
| remove_reference_test.test | RUN | 0.240031 | 0.792840 | 1.548392 | 0.001660 | 0.001728 | 0.001332 |
| remove_pointer_test.test | RUN | 0.247265 | 0.805604 | 1.600671 | 0.001643 | 0.001497 | 0.001324 |
| remove_extent_test.test | RUN | 0.234991 | 0.773965 | 1.552639 | 0.001343 | 0.001712 | 0.001319 |
| remove_cv_test.test | RUN | 0.230944 | 0.791150 | 1.484800 | 0.001641 | 0.001612 | 0.001342 |
| remove_cv_ref_test.test | RUN | 0.501407 | 1.809727 | 3.675571 | 0.001415 | 0.001274 | 0.001327 |
| remove_const_test.test | RUN | 0.219954 | 0.727200 | 1.421252 | 0.001600 | 0.001660 | 0.001387 |
| remove_bounds_test.test | RUN | 0.241212 | 0.778351 | 1.474772 | 0.001370 | 0.001538 | 0.001352 |
| remove_all_extents_test.test | RUN | 0.235201 | 0.736776 | 1.438701 | 0.001156 | 0.001380 | 0.001096 |
| rank_test.test | RUN | 0.090010 | 0.194060 | 0.253430 | 0.001408 | 0.001394 | 0.001451 |
| promote_mpl_test.test | RUN | 0.068751 | 0.170721 | 0.188428 | 0.000524 | 0.000639 | 0.001330 |
| promote_enum_test.test | RUN | 0.016981 | 0.042428 | 0.049750 | 0.000539 | 0.000574 | 0.001410 |
| promote_enum_msvc_bug_test.test | RUN | 0.016006 | 0.038736 | 0.042184 | 0.000569 | 0.000583 | 0.000950 |
| promote_basic_test.test | RUN | 0.019451 | 0.050746 | 0.047960 | 0.000709 | 0.000691 | 0.001284 |
| negation_test.test | RUN | 0.085867 | 0.171989 | 0.218636 | 0.001348 | 0.001444 | 0.001306 |
| mpl_interop_test3.test | RUN | 0.064196 | 0.161320 | 0.170534 | 0.000570 | 0.000544 | 0.001211 |
| mpl_interop_test2.test | RUN | 0.025090 | 0.047442 | 0.048136 | 0.000728 | 0.000472 | 0.001257 |
| mpl_interop_test1.test | RUN | 0.014138 | 0.036232 | 0.035233 | 0.000686 | 0.000729 | 0.001414 |
| make_void_test.test | RUN | 0.088588 | 0.185984 | 0.244825 | 0.001775 | 0.001278 | 0.001421 |
| make_unsigned_test.test | RUN | 0.104092 | 0.241514 | 0.336404 | 0.001448 | 0.001540 | 0.001478 |
| make_signed_test.test | RUN | 0.106189 | 0.241862 | 0.344461 | 0.001274 | 0.001284 | 0.001374 |
| is_volatile_test.test | RUN | 0.090325 | 0.212276 | 0.291807 | 0.001345 | 0.001378 | 0.001384 |
| is_void_test.test | RUN | 0.086521 | 0.211673 | 0.254313 | 0.001532 | 0.001415 | 0.001412 |
| is_virtual_base_of_test.test | RUN | 0.098837 | 0.251692 | 0.379559 | 0.001310 | 0.001294 | 0.001318 |
| is_unsigned_test.test | RUN | 0.089776 | 0.205258 | 0.278930 | 0.001123 | 0.001357 | 0.001477 |
| is_unscoped_enum_test.test | RUN | 0.086180 | 0.192123 | 0.235065 | 0.001312 | 0.001400 | 0.001269 |
| is_union_test.test | RUN | 0.095241 | 0.233072 | 0.333595 | 0.001361 | 0.001426 | 0.001291 |
| is_unbounded_array_test.test | RUN | 0.088529 | 0.203118 | 0.267764 | 0.001722 | 0.001266 | 0.001300 |
| is_trivially_copyable_test.test | RUN | 0.138548 | 0.409131 | 0.654678 | 0.001474 | 0.001460 | 0.001364 |
| is_swappable_test.test | RUN | 0.114986 | 0.318252 | 0.499633 | 0.001330 | 0.001517 | 0.001362 |
| is_stateless_test.test | RUN | 0.164129 | 0.346062 | 0.544156 | 0.001443 | 0.001411 | 0.001404 |
| is_signed_test.test | RUN | 0.095476 | 0.201641 | 0.277970 | 0.001428 | 0.001347 | 0.001270 |
| is_scoped_enum_test.test | RUN | 0.087822 | 0.188960 | 0.246002 | 0.001404 | 0.001616 | 0.001183 |
| is_scalar_test.test | RUN | 0.113849 | 0.329106 | 0.495773 | 0.001378 | 0.001653 | 0.001433 |
| is_same_test.test | RUN | 0.090922 | 0.207425 | 0.254756 | 0.001550 | 0.001402 | 0.001273 |
| is_rvalue_reference_test.test | RUN | 0.092759 | 0.259335 | 0.307366 | 0.001562 | 0.001349 | 0.001143 |
| is_reference_test.test | RUN | 0.095074 | 0.261403 | 0.312890 | 0.001368 | 0.001510 | 0.003609 |
| is_polymorphic_test.test | RUN | 0.096177 | 0.225666 | 0.331718 | 0.001404 | 0.001704 | 0.001586 |
| is_pointer_test.test | RUN | 0.099705 | 0.223028 | 0.392013 | 0.001536 | 0.001445 | 0.001301 |
| is_pod_test.test | RUN | 0.122505 | 0.358558 | 0.626209 | 0.001349 | 0.001477 | 0.001466 |
| is_object_test.test | RUN | 0.089922 | 0.202353 | 0.261362 | 0.001365 | 0.001559 | 0.001140 |
| is_nothrow_swappable_test.test | RUN | 0.122996 | 0.334009 | 0.554316 | 0.001452 | 0.001442 | 0.001531 |
| is_nothrow_move_constructible_test.test | RUN | 0.124033 | 0.340917 | 0.551173 | 0.001488 | 0.001594 | 0.001454 |
| is_nothrow_move_assignable_test.test | RUN | 0.124533 | 0.345189 | 0.542946 | 0.001308 | 0.001391 | 0.001488 |
| is_noncopyable_test.test | RUN | 0.092191 | 0.193396 | 0.266653 | 0.001229 | 0.001446 | 0.001434 |
| is_member_pointer_test.test | RUN | 0.093909 | 0.205669 | 0.256475 | 0.001295 | 0.001424 | 0.001534 |
| is_member_obj_test.test | RUN | 0.091125 | 0.204363 | 0.270498 | 0.001411 | 0.001417 | 0.004162 |
| is_member_func_test.test | RUN | 0.093278 | 0.218005 | 0.275031 | 0.001275 | 0.001463 | 0.001613 |
| is_lvalue_reference_test.test | RUN | 0.097740 | 0.231276 | 0.364602 | 0.001294 | 0.001471 | 0.001607 |
| is_list_constructible_test.test | RUN | 0.113187 | 0.264229 | 0.389169 | 0.001322 | 0.001476 | 0.001618 |
| is_integral_test.test | RUN | 0.106959 | 0.312341 | 0.483203 | 0.001179 | 0.001430 | 0.001299 |
| is_fundamental_test.test | RUN | 0.110502 | 0.326058 | 0.489253 | 0.001311 | 0.001317 | 0.001544 |
| is_function_test.test | RUN | 0.088213 | 0.220988 | 0.297230 | 0.001502 | 0.001347 | 0.001350 |
| is_floating_point_test.test | RUN | 0.094845 | 0.233939 | 0.314363 | 0.001316 | 0.001356 | 0.001564 |
| is_float_test.test | RUN | 0.093038 | 0.230291 | 0.317561 | 0.001537 | 0.001528 | 0.001585 |
| is_final_test.test | RUN | 0.093956 | 0.232745 | 0.344661 | 0.001389 | 0.001269 | 0.001197 |
| is_enum_test.test | RUN | 0.086144 | 0.199155 | 0.276697 | 0.001194 | 0.001489 | 0.001277 |
| is_empty_test.test | RUN | 0.094026 | 0.218182 | 0.296417 | 0.001404 | 0.001530 | 0.001648 |
| is_detected_test.test | RUN | 0.087329 | 0.189669 | 0.236399 | 0.001244 | 0.001515 | 0.001388 |
| is_detected_exact_test.test | RUN | 0.085598 | 0.188508 | 0.233360 | 0.001597 | 0.001423 | 0.001233 |
| is_destructible_test.test | RUN | 0.123582 | 0.354018 | 0.573812 | 0.001654 | 0.001626 | 0.001492 |
| is_default_constr_test.test | RUN | 0.123035 | 0.356681 | 0.566128 | 0.001472 | 0.001534 | 0.001546 |
| is_copy_constructible_test.test | RUN | 0.125961 | 0.384470 | 0.616044 | 0.001470 | 0.001604 | 0.001434 |
| is_copy_assignable_test.test | RUN | 0.126329 | 0.371711 | 0.609583 | 0.001389 | 0.001467 | 0.001303 |
| is_convertible_test.test | RUN | 0.123330 | 0.327152 | 0.472172 | 0.001382 | 0.001603 | 0.001363 |
| is_constructible_test.test | RUN | 0.102337 | 0.246677 | 0.341682 | 0.001292 | 0.001232 | 0.001494 |
| is_const_test.test | RUN | 0.091408 | 0.220149 | 0.277713 | 0.001548 | 0.001283 | 0.001292 |
| is_compound_test.test | RUN | 0.086183 | 0.189338 | 0.227855 | 0.001631 | 0.001395 | 0.001535 |
| is_complex_test.test | RUN | 0.116219 | 0.247535 | 0.305094 | 0.001424 | 0.001645 | 0.001521 |
| is_complete_test.test | RUN | 0.100776 | 0.254880 | 0.356034 | 0.001518 | 0.001582 | 0.001190 |
| is_class_test.test | RUN | 0.095112 | 0.228240 | 0.293499 | 0.001595 | 0.001265 | 0.001128 |
| is_bounded_array_test.test | RUN | 0.089167 | 0.203437 | 0.257337 | 0.001758 | 0.001375 | 0.001494 |
| is_base_of_test.test | RUN | 0.094735 | 0.222872 | 0.299975 | 0.001336 | 0.001620 | 0.001686 |
| is_base_and_derived_test.test | RUN | 0.094280 | 0.213917 | 0.320064 | 0.001367 | 0.001372 | 0.001307 |
| is_assignable_test.test | RUN | 0.111867 | 0.295362 | 0.467682 | 0.001416 | 0.001499 | 0.001435 |
| is_array_test.test | RUN | 0.091568 | 0.211352 | 0.310457 | 0.001597 | 0.001453 | 0.001508 |
| is_arithmetic_test.test | RUN | 0.110237 | 0.300468 | 0.443443 | 0.001298 | 0.001533 | 0.001409 |
| is_abstract_test.test | RUN | 0.195682 | 0.831284 | 1.532635 | 0.001595 | 0.001538 | 0.001391 |
| integral_constant_test.test | RUN | 0.015518 | 0.035731 | 0.039130 | 0.000523 | 0.000611 | 0.001291 |
| has_virtual_destructor_test.test | RUN | 0.097563 | 0.231777 | 0.352643 | 0.001354 | 0.001610 | 0.001526 |
| has_unary_plus_test.test | RUN | 0.181483 | 0.878338 | 1.191450 | 0.001604 | 0.001450 | 0.001558 |
| has_unary_minus_test.test | RUN | 0.178744 | 0.865240 | 1.201988 | 0.001351 | 0.001396 | 0.001543 |
| has_trivial_move_constructor_test.test | RUN | 0.126213 | 0.354889 | 0.574798 | 0.001233 | 0.001336 | 0.001506 |
| has_trivial_move_assign_test.test | RUN | 0.130696 | 0.339840 | 0.596360 | 0.001330 | 0.001477 | 0.001605 |
| has_trivial_destructor_test.test | RUN | 0.123779 | 0.345251 | 0.585848 | 0.001490 | 0.001642 | 0.001473 |
| has_trivial_copy_test.test | RUN | 0.127006 | 0.365977 | 0.595978 | 0.001572 | 0.001608 | 0.001266 |
| has_trivial_constr_test.test | RUN | 0.128600 | 0.371521 | 0.599537 | 0.001414 | 0.001550 | 0.001660 |
| has_trivial_assign_test.test | RUN | 0.129092 | 0.371215 | 0.575956 | 0.001750 | 0.001649 | 0.001691 |
| has_right_shift_test.test | RUN | 0.190639 | 0.706124 | 1.296609 | 0.001615 | 0.001300 | 0.001035 |
| has_right_shift_assign_test.test | RUN | 0.182184 | 0.659154 | 1.227148 | 0.001344 | 0.001424 | 0.001323 |
| has_prefix_classes3_test.test | RUN | 0.137173 | 0.391877 | 0.601843 | 0.001299 | 0.001515 | 0.001592 |
| has_prefix_classes2_test.test | RUN | 0.138736 | 0.393340 | 0.596593 | 0.001572 | 0.001455 | 0.001358 |
| has_prefix_classes1_test.test | RUN | 0.135519 | 0.395275 | 0.584408 | 0.001578 | 0.001543 | 0.001510 |
| has_prefix_classes0_test.test | RUN | 0.137558 | 0.391834 | 0.649921 | 0.001535 | 0.001437 | 0.001502 |
| has_pre_increment_test.test | RUN | 0.181758 | 0.926621 | 1.171240 | 0.001514 | 0.001365 | 0.001281 |
| has_pre_decrement_test.test | RUN | 0.182047 | 0.923251 | 1.188437 | 0.001671 | 0.001214 | 0.001455 |
| has_postfix_classes3_test.test | RUN | 0.136232 | 0.385470 | 0.631821 | 0.001676 | 0.001421 | 0.001339 |
| has_postfix_classes2_test.test | RUN | 0.138179 | 0.379645 | 0.591015 | 0.001460 | 0.001623 | 0.001583 |
| has_postfix_classes1_test.test | RUN | 0.141391 | 0.390540 | 0.643864 | 0.001435 | 0.001572 | 0.001456 |
| has_postfix_classes0_test.test | RUN | 0.137313 | 0.386181 | 0.616271 | 0.001571 | 0.001305 | 0.001399 |
| has_post_increment_test.test | RUN | 0.183795 | 0.995623 | 1.149309 | 0.001655 | 0.001269 | 0.001366 |
| has_post_decrement_test.test | RUN | 0.181755 | 0.990412 | 1.145396 | 0.001479 | 0.001551 | 0.001363 |
| has_plus_test.test | RUN | 0.186538 | 0.711304 | 1.131628 | 0.001628 | 0.001618 | 0.001279 |
| has_plus_assign_test.test | RUN | 0.195710 | 0.714988 | 1.158886 | 0.001692 | 0.001419 | 0.001220 |
| has_operator_new_test.test | RUN | 0.125654 | 0.353683 | 0.536856 | 0.001680 | 0.001661 | 0.001173 |
| has_nothrow_destructor_test.test | RUN | 0.128937 | 0.387800 | 0.578596 | 0.001514 | 0.001406 | 0.001450 |
| has_nothrow_copy_test.test | RUN | 0.124142 | 0.366748 | 0.537634 | 0.001726 | 0.001456 | 0.001450 |
| has_nothrow_constr_test.test | RUN | 0.121346 | 0.365784 | 0.566533 | 0.001626 | 0.001296 | 0.001183 |
| has_nothrow_assign_test.test | RUN | 0.129151 | 0.358038 | 0.548287 | 0.001666 | 0.001636 | 0.001374 |
| has_not_equal_to_test.test | RUN | 0.191235 | 0.884082 | 1.135443 | 0.001717 | 0.001534 | 0.001558 |
| has_negate_test.test | RUN | 0.169018 | 0.644771 | 1.139316 | 0.001441 | 0.001458 | 0.001202 |
| has_multiplies_test.test | RUN | 0.185016 | 0.659181 | 1.151840 | 0.001718 | 0.001216 | 0.001120 |
| has_multiplies_assign_test.test | RUN | 0.183845 | 0.659472 | 1.112283 | 0.001640 | 0.001584 | 0.001254 |
| has_modulus_test.test | RUN | 0.185924 | 0.701293 | 1.152746 | 0.002044 | 0.001308 | 0.001414 |
| has_modulus_assign_test.test | RUN | 0.183915 | 0.681741 | 1.157237 | 0.001488 | 0.001551 | 0.001090 |
| has_minus_test.test | RUN | 0.190496 | 0.693196 | 1.188057 | 0.001775 | 0.001466 | 0.001415 |
| has_minus_assign_test.test | RUN | 0.185761 | 0.693909 | 1.161995 | 0.001534 | 0.001655 | 0.001205 |
| has_logical_or_test.test | RUN | 0.181937 | 0.687101 | 1.125125 | 0.001442 | 0.001406 | 0.001432 |
| has_logical_not_test.test | RUN | 0.183305 | 0.671304 | 1.117008 | 0.001463 | 0.001435 | 0.001496 |
| has_logical_and_test.test | RUN | 0.183470 | 0.664562 | 1.198728 | 0.001709 | 0.001433 | 0.001294 |
| has_less_test.test | RUN | 0.185364 | 0.912736 | 1.174601 | 0.001752 | 0.001732 | 0.001483 |
| has_less_equal_test.test | RUN | 0.190867 | 0.912541 | 1.128533 | 0.001518 | 0.001546 | 0.001450 |
| has_left_shift_test.test | RUN | 0.203481 | 0.870306 | 1.515385 | 0.001622 | 0.001542 | 0.001503 |
| has_left_shift_assign_test.test | RUN | 0.185632 | 0.702119 | 1.124063 | 0.001604 | 0.001436 | 0.001350 |
| has_greater_test.test | RUN | 0.184916 | 0.959676 | 1.197941 | 0.001716 | 0.001611 | 0.001474 |
| has_greater_equal_test.test | RUN | 0.184834 | 0.924347 | 1.131614 | 0.001695 | 0.001458 | 0.001336 |
| has_equal_to_test.test | RUN | 0.184590 | 0.914449 | 1.162756 | 0.001640 | 0.001624 | 0.001318 |
| has_divides_test.test | RUN | 0.181545 | 0.706714 | 1.111268 | 0.001556 | 0.001575 | 0.001157 |
| has_divides_assign_test.test | RUN | 0.186877 | 0.682817 | 1.171638 | 0.001682 | 0.001660 | 0.001326 |
| has_dereference_test.test | RUN | 0.185293 | 0.688319 | 1.080672 | 0.001570 | 0.001674 | 0.001428 |
| has_complement_test.test | RUN | 0.192259 | 0.896276 | 1.145057 | 0.001626 | 0.001379 | 0.001554 |
| has_bit_xor_test.test | RUN | 0.197026 | 0.696231 | 1.173556 | 0.001418 | 0.001481 | 0.001306 |
| has_bit_xor_assign_test.test | RUN | 0.182367 | 0.681172 | 1.149161 | 0.001536 | 0.001506 | 0.001608 |
| has_bit_or_test.test | RUN | 0.185022 | 0.660179 | 1.129258 | 0.001448 | 0.001694 | 0.001420 |
| has_bit_or_assign_test.test | RUN | 0.185853 | 0.705513 | 1.129608 | 0.001737 | 0.001632 | 0.001380 |
| has_bit_and_test.test | RUN | 0.184556 | 0.683534 | 1.164275 | 0.001461 | 0.001463 | 0.001463 |
| has_bit_and_assign_test.test | RUN | 0.198473 | 0.710261 | 1.140414 | 0.001606 | 0.001702 | 0.001469 |
| has_binary_classes9_test.test | RUN | 0.204053 | 0.789662 | 1.247968 | 0.001494 | 0.001665 | 0.001343 |
| has_binary_classes8_test.test | RUN | 0.197599 | 0.812393 | 1.326455 | 0.001606 | 0.001402 | 0.001122 |
| has_binary_classes7_test.test | RUN | 0.191580 | 0.799213 | 1.273444 | 0.001362 | 0.001321 | 0.001421 |
| has_binary_classes6_test.test | RUN | 0.192378 | 0.774056 | 1.297894 | 0.001480 | 0.001575 | 0.001364 |
| has_binary_classes5_test.test | RUN | 0.198194 | 0.750286 | 1.295824 | 0.001366 | 0.001695 | 0.001329 |
| has_binary_classes4_test.test | RUN | 0.193893 | 0.803458 | 1.297267 | 0.001568 | 0.001510 | 0.001177 |
| has_binary_classes3_test.test | RUN | 0.195798 | 0.795620 | 1.254029 | 0.001405 | 0.001189 | 0.001354 |
| has_binary_classes2_test.test | RUN | 0.199256 | 0.833513 | 1.273530 | 0.001437 | 0.001466 | 0.001562 |
| has_binary_classes1_test.test | RUN | 0.200679 | 0.779070 | 1.266791 | 0.001544 | 0.001660 | 0.001530 |
| has_binary_classes0_test.test | RUN | 0.196856 | 0.817841 | 1.280386 | 0.001328 | 0.001526 | 0.001219 |
| function_traits_test.test | RUN | 0.097891 | 0.213578 | 0.287898 | 0.001603 | 0.001653 | 0.001465 |
| floating_point_promotion_test.test | RUN | 0.092759 | 0.207366 | 0.282295 | 0.001662 | 0.001640 | 0.001549 |
| extent_test.test | RUN | 0.094594 | 0.212310 | 0.283446 | 0.001441 | 0.001508 | 0.001072 |
| enable_if_test.test | RUN | 0.085982 | 0.188443 | 0.219209 | 0.001713 | 0.001294 | 0.001459 |
| disjunction_test.test | RUN | 0.093677 | 0.192281 | 0.250392 | 0.001396 | 0.001533 | 0.001481 |
| detected_test.test | RUN | 0.091937 | 0.186157 | 0.216325 | 0.001684 | 0.001372 | 0.001224 |
| detected_or_test.test | RUN | 0.131829 | 0.195480 | 0.234100 | 0.001528 | 0.001713 | 0.001307 |
| decay_test.test | RUN | 0.269493 | 0.744715 | 1.303587 | 0.001431 | 0.001600 | 0.001215 |
| cxx14_aliases_test.test | RUN | 0.150863 | 0.307459 | 0.364661 | 0.001441 | 0.001393 | 0.001112 |
| copy_reference_test.test | RUN | 0.093946 | 0.195407 | 0.237659 | 0.001472 | 0.001677 | 0.001622 |
| copy_cv_test.test | RUN | 0.095860 | 0.202458 | 0.261686 | 0.001626 | 0.001630 | 0.001266 |
| copy_cv_ref_test.test | RUN | 0.128668 | 0.328411 | 0.548262 | 0.001490 | 0.001453 | 0.001203 |
| conjunction_test.test | RUN | 0.089549 | 0.197483 | 0.224415 | 0.001674 | 0.001530 | 0.001062 |
| conditional_test.test | RUN | 0.088483 | 0.194014 | 0.219074 | 0.001399 | 0.001334 | 0.001076 |
| common_type_test.test | RUN | 0.120911 | 0.285279 | 0.442766 | 0.001493 | 0.001406 | 0.001235 |
| common_type_sfinae_test.test | RUN | 0.086846 | 0.182859 | 0.222484 | 0.001588 | 0.001373 | 0.001425 |
| common_type_sfinae2_test.test | RUN | 0.087271 | 0.195937 | 0.243686 | 0.001213 | 0.001434 | 0.001336 |
| common_type_6_test.test | RUN | 0.089232 | 0.198451 | 0.239444 | 0.001377 | 0.001329 | 0.001379 |
| common_type_5_test.test | RUN | 0.093714 | 0.191465 | 0.235447 | 0.001489 | 0.001505 | 0.001084 |
| common_type_4_test.test | RUN | 0.094492 | 0.210726 | 0.285171 | 0.001554 | 0.001382 | 0.001318 |
| common_type_3_test.test | RUN | 0.085034 | 0.184777 | 0.216877 | 0.001598 | 0.001374 | 0.001169 |
| common_type_2_test.test | RUN | 0.113420 | 0.278993 | 0.434275 | 0.001307 | 0.001682 | 0.001322 |
| alignment_of_test.test | RUN | 0.094725 | 0.227787 | 0.306988 | 0.001601 | 0.001562 | 0.001323 |
| alignment_of_a2_test.test | RUN | 0.094178 | 0.225889 | 0.297789 | 0.001391 | 0.001408 | 0.001372 |
| aligned_storage_test.test | RUN | 0.094888 | 0.225808 | 0.279239 | 0.001570 | 0.001530 | 0.001104 |
| aligned_storage_empy_test.test | RUN | 0.114322 | 0.247341 | 0.358703 | 0.001457 | 0.001684 | 0.001133 |
| aligned_storage_a2_test.test | RUN | 0.094805 | 0.217009 | 0.279733 | 0.001695 | 0.001796 | 0.001439 |
| add_volatile_test.test | RUN | 0.201157 | 0.621131 | 1.222175 | 0.001500 | 0.001523 | 0.001409 |
| add_rvalue_reference_test.test | RUN | 0.223920 | 0.702877 | 1.373276 | 0.001393 | 0.001330 | 0.001378 |
| add_reference_test.test | RUN | 0.222729 | 0.687382 | 1.323033 | 0.001475 | 0.001610 | 0.001362 |
| add_pointer_test.test | RUN | 0.146108 | 0.397327 | 0.695739 | 0.001406 | 0.001340 | 0.001241 |
| add_lvalue_reference_test.test | RUN | 0.223970 | 0.694976 | 1.373045 | 0.001468 | 0.001539 | 0.001427 |
| add_cv_test.test | RUN | 0.211931 | 0.642610 | 1.281010 | 0.001335 | 0.001619 | 0.001177 |
| add_const_test.test | RUN | 0.208932 | 0.657005 | 1.267637 | 0.001479 | 0.001346 | 0.001207 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.081732 | 0.177605 | 0.207301 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.085942 | 0.180273 | 0.226192 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.079565 | 0.173589 | 0.210690 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.080503 | 0.179054 | 0.203069 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.082096 | 0.175567 | 0.212487 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.081555 | 0.178826 | 0.208743 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.081081 | 0.178588 | 0.203529 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.081026 | 0.171154 | 0.208905 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.081671 | 0.171445 | 0.202527 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.084210 | 0.178476 | 0.212049 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.082227 | 0.172373 | 0.212876 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.083017 | 0.173681 | 0.210618 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.082345 | 0.174148 | 0.201356 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.083421 | 0.174617 | 0.207885 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.077914 | 0.174342 | 0.207261 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.078836 | 0.171979 | 0.200684 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.081600 | 0.169249 | 0.197477 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.082729 | 0.173575 | 0.210466 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.080551 | 0.176174 | 0.207168 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.081803 | 0.167600 | 0.206238 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.081510 | 0.168163 | 0.207409 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.083396 | 0.169425 | 0.209807 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.125359 | 0.349456 | 0.568294 | 0.001371 | 0.001651 | 0.001448 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.120817 | 0.370751 | 0.557579 | 0.001500 | 0.001438 | 0.001289 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.125487 | 0.361681 | 0.561747 | 0.001114 | 0.001616 | 0.001010 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.126358 | 0.368954 | 0.531266 | 0.001282 | 0.001212 | 0.001078 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.083776 | 0.275310 | 0.379102 | 0.001210 | 0.001193 | 0.001028 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 1.000×, 0.994× | 0.996× |
| clang | 1.018× | 1.020×, 1.016× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000832s | 0.000832s | 0.000809s | byte equality observed |
| add_cv_test.test | 10 | 0.000838s | 0.000831s | 0.000807s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000821s | 0.000819s | 0.000837s | byte equality observed |
| add_pointer_test.test | 10 | 0.000819s | 0.000829s | 0.000806s | byte equality observed |
| add_reference_test.test | 10 | 0.000841s | 0.000832s | 0.000811s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000832s | 0.000815s | 0.000803s | byte equality observed |
| add_volatile_test.test | 10 | 0.000836s | 0.000833s | 0.000830s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000902s | 0.000920s | 0.000893s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000834s | 0.000833s | 0.000807s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000905s | 0.000917s | 0.000893s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000825s | 0.000807s | 0.000813s | byte equality observed |
| alignment_of_test.test | 10 | 0.000821s | 0.000833s | 0.000803s | byte equality observed |
| common_type_2_test.test | 10 | 0.000816s | 0.000813s | 0.000818s | byte equality observed |
| common_type_3_test.test | 10 | 0.000819s | 0.000827s | 0.000826s | byte equality observed |
| common_type_4_test.test | 10 | 0.000839s | 0.000829s | 0.000802s | byte equality observed |
| common_type_5_test.test | 10 | 0.000817s | 0.000829s | 0.000820s | byte equality observed |
| common_type_6_test.test | 10 | 0.000823s | 0.000824s | 0.000835s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000806s | 0.000828s | 0.000815s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000822s | 0.000827s | 0.000848s | byte equality observed |
| common_type_test.test | 10 | 0.000810s | 0.000832s | 0.000821s | byte equality observed |
| conditional_test.test | 10 | 0.000833s | 0.000838s | 0.000818s | byte equality observed |
| conjunction_test.test | 10 | 0.000820s | 0.000841s | 0.000807s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000813s | 0.000833s | 0.000823s | byte equality observed |
| copy_cv_test.test | 10 | 0.000829s | 0.000841s | 0.000806s | byte equality observed |
| copy_reference_test.test | 10 | 0.000820s | 0.000813s | 0.000847s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000812s | 0.000823s | 0.000831s | byte equality observed |
| decay_test.test | 10 | 0.000837s | 0.000825s | 0.000828s | byte equality observed |
| detected_or_test.test | 10 | 0.000812s | 0.000837s | 0.000824s | byte equality observed |
| detected_test.test | 10 | 0.000826s | 0.000813s | 0.000804s | byte equality observed |
| disjunction_test.test | 10 | 0.000828s | 0.000829s | 0.000821s | byte equality observed |
| enable_if_test.test | 10 | 0.000827s | 0.000837s | 0.000817s | byte equality observed |
| extent_test.test | 10 | 0.000820s | 0.000824s | 0.000821s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000818s | 0.000840s | 0.000807s | byte equality observed |
| function_traits_test.test | 10 | 0.000819s | 0.000847s | 0.000822s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000831s | 0.000840s | 0.000810s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000827s | 0.000846s | 0.000817s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000830s | 0.000830s | 0.000807s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000844s | 0.000830s | 0.000813s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000821s | 0.000860s | 0.000815s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000817s | 0.000820s | 0.000831s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000806s | 0.000857s | 0.000812s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000816s | 0.000824s | 0.000815s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000828s | 0.000840s | 0.000819s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000812s | 0.000825s | 0.000830s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000833s | 0.000830s | 0.000826s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000818s | 0.000820s | 0.000817s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000826s | 0.000853s | 0.000817s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000817s | 0.000811s | 0.000831s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000826s | 0.000844s | 0.000825s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000824s | 0.000847s | 0.000831s | byte equality observed |
| has_complement_test.test | 10 | 0.000829s | 0.000821s | 0.000812s | byte equality observed |
| has_dereference_test.test | 10 | 0.000806s | 0.000831s | 0.000838s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000829s | 0.000820s | 0.000829s | byte equality observed |
| has_divides_test.test | 10 | 0.000832s | 0.000820s | 0.000804s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000816s | 0.000828s | 0.000825s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000836s | 0.000832s | 0.000827s | byte equality observed |
| has_greater_test.test | 10 | 0.000829s | 0.000813s | 0.000832s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000826s | 0.000822s | 0.000808s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000825s | 0.000830s | 0.000831s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000828s | 0.000825s | 0.000823s | byte equality observed |
| has_less_test.test | 10 | 0.000823s | 0.000793s | 0.000808s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000827s | 0.000812s | 0.000804s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000829s | 0.000833s | 0.000814s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000830s | 0.000823s | 0.000821s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000822s | 0.000812s | 0.000804s | byte equality observed |
| has_minus_test.test | 10 | 0.000817s | 0.000809s | 0.000808s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000829s | 0.000810s | 0.000831s | byte equality observed |
| has_modulus_test.test | 10 | 0.000809s | 0.000817s | 0.000818s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000828s | 0.000821s | 0.000818s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000820s | 0.000818s | 0.000807s | byte equality observed |
| has_negate_test.test | 10 | 0.000830s | 0.000812s | 0.000833s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000818s | 0.000822s | 0.000809s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000811s | 0.000814s | 0.000827s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000817s | 0.000808s | 0.000820s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000823s | 0.000802s | 0.000837s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000815s | 0.000823s | 0.000830s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000831s | 0.000804s | 0.000818s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000826s | 0.000828s | 0.000802s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000806s | 0.000805s | 0.000821s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000822s | 0.000828s | 0.000811s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000819s | 0.000787s | 0.000817s | byte equality observed |
| has_plus_test.test | 10 | 0.000816s | 0.000826s | 0.000807s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000819s | 0.000808s | 0.000819s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000819s | 0.000813s | 0.000837s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000842s | 0.000825s | 0.000819s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000829s | 0.000815s | 0.000802s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000813s | 0.000829s | 0.000834s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000839s | 0.000807s | 0.000814s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000844s | 0.000823s | 0.000815s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000814s | 0.000816s | 0.000829s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000828s | 0.000816s | 0.000790s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000821s | 0.000822s | 0.000801s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000830s | 0.000822s | 0.000826s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000820s | 0.000799s | 0.000811s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000835s | 0.000814s | 0.000828s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000817s | 0.000806s | 0.000811s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000861s | 0.000862s | 0.000865s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000860s | 0.000840s | 0.000890s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000880s | 0.000854s | 0.000890s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000814s | 0.000796s | 0.000832s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000832s | 0.000804s | 0.000837s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000828s | 0.000808s | 0.000824s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000807s | 0.000821s | 0.000803s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000830s | 0.000815s | 0.000800s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000837s | 0.000827s | 0.000830s | byte equality observed |
| integral_constant_test.test | 10 | 0.000406s | 0.000397s | 0.000811s | byte equality observed |
| is_abstract_test.test | 10 | 0.000817s | 0.000813s | 0.000810s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000820s | 0.000833s | 0.000813s | byte equality observed |
| is_array_test.test | 10 | 0.000822s | 0.000801s | 0.000832s | byte equality observed |
| is_assignable_test.test | 10 | 0.000836s | 0.000831s | 0.000827s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000795s | 0.000813s | 0.000807s | byte equality observed |
| is_base_of_test.test | 10 | 0.000826s | 0.000825s | 0.000825s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000826s | 0.000814s | 0.000822s | byte equality observed |
| is_class_test.test | 10 | 0.000813s | 0.000810s | 0.000805s | byte equality observed |
| is_complete_test.test | 10 | 0.000818s | 0.000824s | 0.000832s | byte equality observed |
| is_complex_test.test | 10 | 0.000819s | 0.000795s | 0.000804s | byte equality observed |
| is_compound_test.test | 10 | 0.000827s | 0.000810s | 0.000825s | byte equality observed |
| is_const_test.test | 10 | 0.000821s | 0.000829s | 0.000823s | byte equality observed |
| is_constructible_test.test | 10 | 0.000803s | 0.000791s | 0.000816s | byte equality observed |
| is_convertible_test.test | 10 | 0.000831s | 0.000834s | 0.000831s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000820s | 0.000819s | 0.000831s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000838s | 0.000824s | 0.000802s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000817s | 0.000825s | 0.000823s | byte equality observed |
| is_destructible_test.test | 10 | 0.000830s | 0.000807s | 0.000833s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000822s | 0.000818s | 0.000836s | byte equality observed |
| is_detected_test.test | 10 | 0.000826s | 0.000800s | 0.000827s | byte equality observed |
| is_empty_test.test | 10 | 0.000807s | 0.000810s | 0.000826s | byte equality observed |
| is_enum_test.test | 10 | 0.000809s | 0.000808s | 0.000832s | byte equality observed |
| is_final_test.test | 10 | 0.000813s | 0.000807s | 0.000817s | byte equality observed |
| is_float_test.test | 10 | 0.000811s | 0.000814s | 0.000820s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000805s | 0.000808s | 0.000835s | byte equality observed |
| is_function_test.test | 10 | 0.000806s | 0.000811s | 0.000826s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000811s | 0.000808s | 0.000824s | byte equality observed |
| is_integral_test.test | 10 | 0.000803s | 0.000809s | 0.000807s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000805s | 0.000818s | 0.000819s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000827s | 0.000807s | 0.000822s | byte equality observed |
| is_member_func_test.test | 10 | 0.000805s | 0.000808s | 0.000831s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000838s | 0.000809s | 0.000830s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000821s | 0.000826s | 0.000821s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000827s | 0.000841s | 0.000843s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000804s | 0.000814s | 0.000858s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000811s | 0.000821s | 0.000851s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000806s | 0.000816s | 0.000840s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000809s | 0.000829s | 0.000813s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000816s | 0.000824s | 0.000822s | byte equality observed |
| is_object_test.test | 10 | 0.000828s | 0.000830s | 0.000830s | byte equality observed |
| is_pod_test.test | 10 | 0.000816s | 0.000814s | 0.000834s | byte equality observed |
| is_pointer_test.test | 10 | 0.000810s | 0.000836s | 0.000819s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000812s | 0.000810s | 0.000834s | byte equality observed |
| is_reference_test.test | 10 | 0.000816s | 0.000821s | 0.000834s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000818s | 0.000813s | 0.000830s | byte equality observed |
| is_same_test.test | 10 | 0.000820s | 0.000805s | 0.000833s | byte equality observed |
| is_scalar_test.test | 10 | 0.000822s | 0.000836s | 0.000819s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000810s | 0.000794s | 0.000821s | byte equality observed |
| is_signed_test.test | 10 | 0.000815s | 0.000824s | 0.000809s | byte equality observed |
| is_stateless_test.test | 10 | 0.000817s | 0.000810s | 0.000832s | byte equality observed |
| is_swappable_test.test | 10 | 0.000818s | 0.000815s | 0.000805s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000836s | 0.000844s | 0.000871s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000790s | 0.000822s | 0.000827s | byte equality observed |
| is_union_test.test | 10 | 0.000820s | 0.000817s | 0.000826s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000808s | 0.000818s | 0.000834s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000826s | 0.000826s | 0.000829s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000810s | 0.000801s | 0.000821s | byte equality observed |
| is_void_test.test | 10 | 0.000806s | 0.000808s | 0.000831s | byte equality observed |
| is_volatile_test.test | 10 | 0.000822s | 0.000829s | 0.000835s | byte equality observed |
| make_signed_test.test | 10 | 0.000825s | 0.000812s | 0.000822s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000813s | 0.000828s | 0.000814s | byte equality observed |
| make_void_test.test | 10 | 0.000842s | 0.000817s | 0.000811s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000405s | 0.000395s | 0.000819s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000411s | 0.000406s | 0.000807s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000404s | 0.000398s | 0.000835s | byte equality observed |
| negation_test.test | 10 | 0.000833s | 0.000833s | 0.000811s | byte equality observed |
| promote_basic_test.test | 10 | 0.000402s | 0.000391s | 0.000826s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000406s | 0.000394s | 0.000818s | byte equality observed |
| promote_enum_test.test | 10 | 0.000396s | 0.000407s | 0.000817s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000397s | 0.000395s | 0.000829s | byte equality observed |
| rank_test.test | 10 | 0.000816s | 0.000836s | 0.000848s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000830s | 0.000798s | 0.000825s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000815s | 0.000826s | 0.000834s | byte equality observed |
| remove_const_test.test | 10 | 0.000807s | 0.000811s | 0.000823s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000825s | 0.000818s | 0.000823s | byte equality observed |
| remove_cv_test.test | 10 | 0.000814s | 0.000824s | 0.000818s | byte equality observed |
| remove_extent_test.test | 10 | 0.000817s | 0.000808s | 0.000841s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000805s | 0.000831s | 0.000839s | byte equality observed |
| remove_reference_test.test | 10 | 0.000819s | 0.000798s | 0.000838s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000821s | 0.000817s | 0.000808s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000823s | 0.000810s | 0.000826s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000830s | 0.000817s | 0.000826s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000823s | 0.000832s | 0.000829s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000815s | 0.000811s | 0.000829s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000821s | 0.000820s | 0.000811s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000825s | 0.000799s | 0.000824s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000814s | 0.000796s | 0.000831s | byte equality observed |
| type_identity_test.test | 10 | 0.000827s | 0.000826s | 0.000792s | byte equality observed |
| type_traits_test.test | 10 | 0.000401s | 0.000396s | 0.000828s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000935s | 0.000903s | 0.000912s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
