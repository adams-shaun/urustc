# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.150020 | 0.414932 | 0.577350 | 0.001439 | 0.001445 | 0.001500 |
| type_traits_test.test | RUN | 0.196603 | 0.419938 | 0.570729 | 0.000609 | 0.000589 | 0.001445 |
| type_identity_test.test | RUN | 0.435584 | 1.515053 | 3.360825 | 0.001554 | 0.001306 | 0.001350 |
| tricky_rvalue_test.test | RUN | 0.133824 | 0.325001 | 0.448124 | 0.001403 | 0.001503 | 0.001311 |
| tricky_partial_spec_test.test | RUN | 0.166146 | 0.464584 | 0.737424 | 0.001497 | 0.001409 | 0.001420 |
| tricky_is_enum_test.test | RUN | 0.127127 | 0.306728 | 0.402074 | 0.001508 | 0.001412 | 0.001415 |
| tricky_incomplete_type_test.test | RUN | 0.208546 | 0.474109 | 0.685299 | 0.001586 | 0.001397 | 0.001313 |
| tricky_function_type_test.test | RUN | 0.173939 | 0.503782 | 0.805624 | 0.001602 | 0.001454 | 0.001306 |
| tricky_add_pointer_test.test | RUN | 0.275304 | 0.902932 | 1.881376 | 0.001520 | 0.001502 | 0.001388 |
| tricky_abstract_type_test.test | RUN | 0.131489 | 0.301962 | 0.415298 | 0.001409 | 0.001383 | 0.001306 |
| remove_volatile_test.test | RUN | 0.383627 | 1.291277 | 2.863196 | 0.001529 | 0.001629 | 0.001414 |
| remove_reference_test.test | RUN | 0.401375 | 1.360751 | 3.039475 | 0.001584 | 0.001438 | 0.001398 |
| remove_pointer_test.test | RUN | 0.421116 | 1.453734 | 3.168265 | 0.001562 | 0.001485 | 0.001346 |
| remove_extent_test.test | RUN | 0.402611 | 1.383111 | 3.045182 | 0.001600 | 0.001458 | 0.001360 |
| remove_cv_test.test | RUN | 0.398766 | 1.363946 | 3.030600 | 0.001550 | 0.001438 | 0.001351 |
| remove_cv_ref_test.test | RUN | 0.867534 | 3.285122 | 7.513220 | 0.001416 | 0.001447 | 0.001364 |
| remove_const_test.test | RUN | 0.390412 | 1.311513 | 2.870626 | 0.001561 | 0.001580 | 0.001354 |
| remove_bounds_test.test | RUN | 0.414021 | 1.385143 | 3.019433 | 0.001500 | 0.001570 | 0.001360 |
| remove_all_extents_test.test | RUN | 0.401120 | 1.359043 | 3.057511 | 0.001546 | 0.001421 | 0.001251 |
| rank_test.test | RUN | 0.131628 | 0.315138 | 0.440006 | 0.001609 | 0.001328 | 0.001440 |
| promote_mpl_test.test | RUN | 0.112016 | 0.287033 | 0.320592 | 0.000574 | 0.000596 | 0.001382 |
| promote_enum_test.test | RUN | 0.024520 | 0.067759 | 0.074881 | 0.000620 | 0.000658 | 0.001355 |
| promote_enum_msvc_bug_test.test | RUN | 0.020706 | 0.056326 | 0.059761 | 0.000709 | 0.000607 | 0.001318 |
| promote_basic_test.test | RUN | 0.027148 | 0.079386 | 0.078564 | 0.000542 | 0.000627 | 0.001362 |
| negation_test.test | RUN | 0.124990 | 0.299030 | 0.399105 | 0.001413 | 0.001338 | 0.001319 |
| mpl_interop_test3.test | RUN | 0.104982 | 0.280249 | 0.297467 | 0.000586 | 0.000675 | 0.001366 |
| mpl_interop_test2.test | RUN | 0.036581 | 0.072305 | 0.072386 | 0.000610 | 0.000563 | 0.001313 |
| mpl_interop_test1.test | RUN | 0.019143 | 0.054663 | 0.054480 | 0.000597 | 0.000569 | 0.001348 |
| make_void_test.test | RUN | 0.133896 | 0.319754 | 0.456853 | 0.001596 | 0.001521 | 0.001397 |
| make_unsigned_test.test | RUN | 0.156789 | 0.427628 | 0.637157 | 0.001284 | 0.001458 | 0.001378 |
| make_signed_test.test | RUN | 0.158062 | 0.431116 | 0.644339 | 0.001463 | 0.001449 | 0.001347 |
| is_volatile_test.test | RUN | 0.138758 | 0.362801 | 0.522873 | 0.001538 | 0.001275 | 0.001284 |
| is_void_test.test | RUN | 0.134048 | 0.340709 | 0.480508 | 0.001592 | 0.001501 | 0.001389 |
| is_virtual_base_of_test.test | RUN | 0.159520 | 0.434171 | 0.681291 | 0.001347 | 0.001333 | 0.001355 |
| is_unsigned_test.test | RUN | 0.139029 | 0.351194 | 0.505072 | 0.001383 | 0.001542 | 0.001355 |
| is_unscoped_enum_test.test | RUN | 0.131844 | 0.307536 | 0.403210 | 0.001086 | 0.001450 | 0.001453 |
| is_union_test.test | RUN | 0.146322 | 0.400305 | 0.607638 | 0.001505 | 0.001471 | 0.001340 |
| is_unbounded_array_test.test | RUN | 0.134699 | 0.335228 | 0.474257 | 0.001575 | 0.001470 | 0.001342 |
| is_trivially_copyable_test.test | RUN | 0.225093 | 0.709215 | 1.246329 | 0.001459 | 0.001511 | 0.001447 |
| is_swappable_test.test | RUN | 0.179908 | 0.537880 | 0.915775 | 0.001380 | 0.001426 | 0.001439 |
| is_stateless_test.test | RUN | 0.204400 | 0.619029 | 1.063914 | 0.001600 | 0.001328 | 0.001345 |
| is_signed_test.test | RUN | 0.137522 | 0.359304 | 0.502638 | 0.001618 | 0.001533 | 0.001409 |
| is_scoped_enum_test.test | RUN | 0.132726 | 0.311269 | 0.411239 | 0.001429 | 0.001488 | 0.001338 |
| is_scalar_test.test | RUN | 0.179030 | 0.567558 | 0.963734 | 0.001494 | 0.001456 | 0.001431 |
| is_same_test.test | RUN | 0.134435 | 0.335719 | 0.463716 | 0.001554 | 0.001451 | 0.001386 |
| is_rvalue_reference_test.test | RUN | 0.142494 | 0.374074 | 0.564683 | 0.001393 | 0.001411 | 0.001320 |
| is_reference_test.test | RUN | 0.143581 | 0.379616 | 0.555023 | 0.001400 | 0.001502 | 0.001319 |
| is_polymorphic_test.test | RUN | 0.146359 | 0.394091 | 0.601454 | 0.001418 | 0.001438 | 0.001380 |
| is_pointer_test.test | RUN | 0.144060 | 0.394466 | 0.588549 | 0.001454 | 0.001319 | 0.001324 |
| is_pod_test.test | RUN | 0.193683 | 0.628862 | 1.107269 | 0.001411 | 0.001431 | 0.001379 |
| is_object_test.test | RUN | 0.131365 | 0.323082 | 0.428826 | 0.001403 | 0.001507 | 0.001340 |
| is_nothrow_swappable_test.test | RUN | 0.197491 | 0.584058 | 1.006607 | 0.001510 | 0.001534 | 0.001376 |
| is_nothrow_move_constructible_test.test | RUN | 0.192389 | 0.607155 | 1.038013 | 0.001516 | 0.001268 | 0.001414 |
| is_nothrow_move_assignable_test.test | RUN | 0.190865 | 0.608754 | 1.056658 | 0.001491 | 0.001424 | 0.001269 |
| is_noncopyable_test.test | RUN | 0.135408 | 0.332057 | 0.458812 | 0.001293 | 0.001424 | 0.001335 |
| is_member_pointer_test.test | RUN | 0.135605 | 0.338943 | 0.464253 | 0.001612 | 0.001528 | 0.001341 |
| is_member_obj_test.test | RUN | 0.137502 | 0.341672 | 0.473044 | 0.001498 | 0.001400 | 0.001494 |
| is_member_func_test.test | RUN | 0.140099 | 0.358319 | 0.523248 | 0.001162 | 0.001324 | 0.001359 |
| is_lvalue_reference_test.test | RUN | 0.142977 | 0.377952 | 0.569338 | 0.001337 | 0.001563 | 0.001358 |
| is_list_constructible_test.test | RUN | 0.165995 | 0.441889 | 0.619100 | 0.001517 | 0.001468 | 0.001370 |
| is_integral_test.test | RUN | 0.172385 | 0.528305 | 0.878218 | 0.001484 | 0.001621 | 0.001365 |
| is_fundamental_test.test | RUN | 0.175480 | 0.542948 | 0.922359 | 0.001455 | 0.001346 | 0.001401 |
| is_function_test.test | RUN | 0.137242 | 0.351958 | 0.501669 | 0.001311 | 0.001369 | 0.001355 |
| is_floating_point_test.test | RUN | 0.143608 | 0.382931 | 0.566712 | 0.001442 | 0.001450 | 0.001336 |
| is_float_test.test | RUN | 0.142987 | 0.385696 | 0.565885 | 0.001359 | 0.001359 | 0.001367 |
| is_final_test.test | RUN | 0.144006 | 0.392719 | 0.583038 | 0.001287 | 0.001366 | 0.001319 |
| is_enum_test.test | RUN | 0.133342 | 0.322491 | 0.443436 | 0.001458 | 0.001473 | 0.001339 |
| is_empty_test.test | RUN | 0.143209 | 0.352894 | 0.512109 | 0.001661 | 0.001567 | 0.001373 |
| is_detected_test.test | RUN | 0.127834 | 0.305486 | 0.402771 | 0.001680 | 0.001418 | 0.001382 |
| is_detected_exact_test.test | RUN | 0.126415 | 0.303057 | 0.403600 | 0.001331 | 0.001319 | 0.001430 |
| is_destructible_test.test | RUN | 0.188940 | 0.592012 | 1.025129 | 0.001302 | 0.001434 | 0.001323 |
| is_default_constr_test.test | RUN | 0.192820 | 0.619267 | 1.043900 | 0.001588 | 0.001446 | 0.001300 |
| is_copy_constructible_test.test | RUN | 0.201629 | 0.649793 | 1.129302 | 0.001522 | 0.001328 | 0.001367 |
| is_copy_assignable_test.test | RUN | 0.201544 | 0.640047 | 1.115070 | 0.001587 | 0.001426 | 0.001362 |
| is_convertible_test.test | RUN | 0.190855 | 0.572387 | 0.924513 | 0.001499 | 0.001467 | 0.001367 |
| is_constructible_test.test | RUN | 0.154144 | 0.418736 | 0.633745 | 0.001599 | 0.001394 | 0.001341 |
| is_const_test.test | RUN | 0.138542 | 0.364170 | 0.520671 | 0.001350 | 0.001292 | 0.001315 |
| is_compound_test.test | RUN | 0.129308 | 0.305339 | 0.405077 | 0.001345 | 0.001514 | 0.001356 |
| is_complex_test.test | RUN | 0.171986 | 0.411945 | 0.584831 | 0.001610 | 0.001519 | 0.001384 |
| is_complete_test.test | RUN | 0.154892 | 0.427157 | 0.668586 | 0.001406 | 0.001404 | 0.001235 |
| is_class_test.test | RUN | 0.140571 | 0.374454 | 0.555160 | 0.001660 | 0.001181 | 0.001412 |
| is_bounded_array_test.test | RUN | 0.133817 | 0.336283 | 0.476743 | 0.001498 | 0.001375 | 0.001112 |
| is_base_of_test.test | RUN | 0.143388 | 0.371931 | 0.544190 | 0.001544 | 0.001456 | 0.001250 |
| is_base_and_derived_test.test | RUN | 0.139697 | 0.365878 | 0.525929 | 0.001342 | 0.001333 | 0.001401 |
| is_assignable_test.test | RUN | 0.173712 | 0.518060 | 0.849964 | 0.001397 | 0.001514 | 0.001242 |
| is_array_test.test | RUN | 0.138685 | 0.356076 | 0.519434 | 0.001464 | 0.001301 | 0.001272 |
| is_arithmetic_test.test | RUN | 0.174257 | 0.542141 | 0.888331 | 0.001692 | 0.001518 | 0.001390 |
| is_abstract_test.test | RUN | 0.330707 | 1.425847 | 3.058513 | 0.001482 | 0.001548 | 0.001379 |
| integral_constant_test.test | RUN | 0.019391 | 0.052976 | 0.053588 | 0.000737 | 0.000637 | 0.001416 |
| has_virtual_destructor_test.test | RUN | 0.148764 | 0.414956 | 0.633320 | 0.001579 | 0.001453 | 0.001413 |
| has_unary_plus_test.test | RUN | 0.300346 | 1.522834 | 2.311095 | 0.001490 | 0.001554 | 0.001491 |
| has_unary_minus_test.test | RUN | 0.301056 | 1.552341 | 2.264692 | 0.001355 | 0.001380 | 0.001366 |
| has_trivial_move_constructor_test.test | RUN | 0.198002 | 0.633588 | 1.072133 | 0.001393 | 0.001357 | 0.001398 |
| has_trivial_move_assign_test.test | RUN | 0.195515 | 0.587465 | 1.044217 | 0.001596 | 0.001515 | 0.001412 |
| has_trivial_destructor_test.test | RUN | 0.193102 | 0.619337 | 1.082298 | 0.001464 | 0.001298 | 0.001404 |
| has_trivial_copy_test.test | RUN | 0.202251 | 0.666209 | 1.130761 | 0.001473 | 0.001542 | 0.001441 |
| has_trivial_constr_test.test | RUN | 0.204046 | 0.660686 | 1.144530 | 0.001550 | 0.001479 | 0.001520 |
| has_trivial_assign_test.test | RUN | 0.199440 | 0.662307 | 1.112901 | 0.001833 | 0.001607 | 0.001451 |
| has_right_shift_test.test | RUN | 0.318080 | 1.208546 | 2.446009 | 0.001436 | 0.001590 | 0.001328 |
| has_right_shift_assign_test.test | RUN | 0.303436 | 1.149331 | 2.320697 | 0.001531 | 0.001330 | 0.001412 |
| has_prefix_classes3_test.test | RUN | 0.216225 | 0.683279 | 1.155882 | 0.001554 | 0.001472 | 0.001415 |
| has_prefix_classes2_test.test | RUN | 0.214182 | 0.662378 | 1.145114 | 0.001442 | 0.001435 | 0.001377 |
| has_prefix_classes1_test.test | RUN | 0.217271 | 0.681443 | 1.174982 | 0.001476 | 0.001526 | 0.001460 |
| has_prefix_classes0_test.test | RUN | 0.214153 | 0.682327 | 1.148979 | 0.001388 | 0.001507 | 0.001352 |
| has_pre_increment_test.test | RUN | 0.300879 | 1.559324 | 2.295592 | 0.001555 | 0.001379 | 0.001362 |
| has_pre_decrement_test.test | RUN | 0.300667 | 1.534969 | 2.296167 | 0.001440 | 0.001361 | 0.001455 |
| has_postfix_classes3_test.test | RUN | 0.213577 | 0.683735 | 1.172125 | 0.001356 | 0.001506 | 0.001490 |
| has_postfix_classes2_test.test | RUN | 0.212730 | 0.654456 | 1.154022 | 0.001337 | 0.001332 | 0.001476 |
| has_postfix_classes1_test.test | RUN | 0.213675 | 0.689474 | 1.153277 | 0.001514 | 0.001485 | 0.001355 |
| has_postfix_classes0_test.test | RUN | 0.212615 | 0.687440 | 1.159629 | 0.001381 | 0.001369 | 0.001407 |
| has_post_increment_test.test | RUN | 0.295654 | 1.627536 | 2.319150 | 0.001394 | 0.001314 | 0.001371 |
| has_post_decrement_test.test | RUN | 0.303572 | 1.586197 | 2.349874 | 0.001352 | 0.001572 | 0.001354 |
| has_plus_test.test | RUN | 0.298590 | 1.162741 | 2.324454 | 0.001607 | 0.001568 | 0.001349 |
| has_plus_assign_test.test | RUN | 0.308958 | 1.165056 | 2.330461 | 0.001260 | 0.001480 | 0.001313 |
| has_operator_new_test.test | RUN | 0.196888 | 0.608358 | 1.020420 | 0.001422 | 0.001571 | 0.001242 |
| has_nothrow_destructor_test.test | RUN | 0.201549 | 0.657609 | 1.143096 | 0.001438 | 0.001360 | 0.001340 |
| has_nothrow_copy_test.test | RUN | 0.198587 | 0.627091 | 1.100273 | 0.001352 | 0.001475 | 0.001372 |
| has_nothrow_constr_test.test | RUN | 0.193797 | 0.613063 | 1.053386 | 0.001497 | 0.001551 | 0.001328 |
| has_nothrow_assign_test.test | RUN | 0.189029 | 0.621804 | 1.045603 | 0.001446 | 0.001509 | 0.001317 |
| has_not_equal_to_test.test | RUN | 0.304671 | 1.509477 | 2.346588 | 0.001473 | 0.001301 | 0.001363 |
| has_negate_test.test | RUN | 0.288416 | 1.124508 | 2.199070 | 0.001493 | 0.001586 | 0.001458 |
| has_multiplies_test.test | RUN | 0.303774 | 1.137156 | 2.319072 | 0.001366 | 0.001447 | 0.001198 |
| has_multiplies_assign_test.test | RUN | 0.306162 | 1.145750 | 2.317637 | 0.001433 | 0.001495 | 0.001373 |
| has_modulus_test.test | RUN | 0.305094 | 1.153624 | 2.298621 | 0.001449 | 0.001581 | 0.001362 |
| has_modulus_assign_test.test | RUN | 0.305850 | 1.174629 | 2.289534 | 0.001474 | 0.001617 | 0.001427 |
| has_minus_test.test | RUN | 0.311335 | 1.160919 | 2.304037 | 0.001344 | 0.001516 | 0.001366 |
| has_minus_assign_test.test | RUN | 0.313855 | 1.157548 | 2.321961 | 0.001474 | 0.001472 | 0.001223 |
| has_logical_or_test.test | RUN | 0.304277 | 1.153352 | 2.318417 | 0.001440 | 0.001427 | 0.001401 |
| has_logical_not_test.test | RUN | 0.294783 | 1.112748 | 2.233423 | 0.001349 | 0.001466 | 0.001327 |
| has_logical_and_test.test | RUN | 0.301412 | 1.176033 | 2.313933 | 0.001355 | 0.001500 | 0.001387 |
| has_less_test.test | RUN | 0.303368 | 1.519932 | 2.278254 | 0.001504 | 0.001532 | 0.001358 |
| has_less_equal_test.test | RUN | 0.303425 | 1.513099 | 2.337465 | 0.001468 | 0.001484 | 0.001388 |
| has_left_shift_test.test | RUN | 0.336241 | 1.503998 | 2.878031 | 0.001605 | 0.001406 | 0.001324 |
| has_left_shift_assign_test.test | RUN | 0.302877 | 1.142432 | 2.287609 | 0.001417 | 0.001407 | 0.001465 |
| has_greater_test.test | RUN | 0.300279 | 1.520077 | 2.305968 | 0.001499 | 0.001674 | 0.001324 |
| has_greater_equal_test.test | RUN | 0.302185 | 1.479262 | 2.329356 | 0.001533 | 0.001447 | 0.001382 |
| has_equal_to_test.test | RUN | 0.294521 | 1.510754 | 2.310587 | 0.001468 | 0.001453 | 0.001350 |
| has_divides_test.test | RUN | 0.299184 | 1.146161 | 2.276274 | 0.001430 | 0.001351 | 0.001343 |
| has_divides_assign_test.test | RUN | 0.303604 | 1.152717 | 2.283696 | 0.001575 | 0.001405 | 0.001434 |
| has_dereference_test.test | RUN | 0.296930 | 1.109423 | 2.218770 | 0.001574 | 0.001580 | 0.001455 |
| has_complement_test.test | RUN | 0.299436 | 1.521697 | 2.280807 | 0.001509 | 0.001628 | 0.001476 |
| has_bit_xor_test.test | RUN | 0.298778 | 1.164372 | 2.296483 | 0.001352 | 0.001670 | 0.001193 |
| has_bit_xor_assign_test.test | RUN | 0.296920 | 1.148913 | 2.290985 | 0.001466 | 0.001476 | 0.001364 |
| has_bit_or_test.test | RUN | 0.304082 | 1.157969 | 2.295581 | 0.001435 | 0.001479 | 0.001565 |
| has_bit_or_assign_test.test | RUN | 0.308455 | 1.143046 | 2.289672 | 0.001447 | 0.001468 | 0.001576 |
| has_bit_and_test.test | RUN | 0.304972 | 1.158130 | 2.294851 | 0.001418 | 0.001542 | 0.001364 |
| has_bit_and_assign_test.test | RUN | 0.295080 | 1.145244 | 2.292419 | 0.001756 | 0.001447 | 0.001335 |
| has_binary_classes9_test.test | RUN | 0.327531 | 1.359365 | 2.560651 | 0.001508 | 0.001464 | 0.001384 |
| has_binary_classes8_test.test | RUN | 0.328174 | 1.353545 | 2.577184 | 0.001515 | 0.001532 | 0.001373 |
| has_binary_classes7_test.test | RUN | 0.327462 | 1.348352 | 2.591997 | 0.001381 | 0.001526 | 0.001413 |
| has_binary_classes6_test.test | RUN | 0.322921 | 1.327083 | 2.574051 | 0.001566 | 0.001457 | 0.001321 |
| has_binary_classes5_test.test | RUN | 0.322757 | 1.324640 | 2.591448 | 0.001576 | 0.001576 | 0.001423 |
| has_binary_classes4_test.test | RUN | 0.327364 | 1.370777 | 2.578404 | 0.001514 | 0.001599 | 0.001521 |
| has_binary_classes3_test.test | RUN | 0.329463 | 1.371290 | 2.572095 | 0.001416 | 0.001515 | 0.001320 |
| has_binary_classes2_test.test | RUN | 0.330709 | 1.381253 | 2.575871 | 0.001580 | 0.001440 | 0.001379 |
| has_binary_classes1_test.test | RUN | 0.324335 | 1.331316 | 2.583475 | 0.001352 | 0.001395 | 0.001420 |
| has_binary_classes0_test.test | RUN | 0.326718 | 1.403643 | 2.600116 | 0.001460 | 0.001460 | 0.001335 |
| function_traits_test.test | RUN | 0.143482 | 0.366271 | 0.532274 | 0.001626 | 0.001475 | 0.001358 |
| floating_point_promotion_test.test | RUN | 0.137502 | 0.352178 | 0.487575 | 0.001421 | 0.001524 | 0.001322 |
| extent_test.test | RUN | 0.139760 | 0.349137 | 0.523337 | 0.001400 | 0.001504 | 0.001365 |
| enable_if_test.test | RUN | 0.125764 | 0.296576 | 0.397989 | 0.001345 | 0.001424 | 0.001414 |
| disjunction_test.test | RUN | 0.126393 | 0.314622 | 0.433052 | 0.001487 | 0.001481 | 0.001321 |
| detected_test.test | RUN | 0.129319 | 0.292587 | 0.375374 | 0.001440 | 0.001382 | 0.001287 |
| detected_or_test.test | RUN | 0.131638 | 0.314120 | 0.426224 | 0.001569 | 0.001466 | 0.001444 |
| decay_test.test | RUN | 0.379166 | 1.290157 | 2.670558 | 0.001349 | 0.001265 | 0.001276 |
| cxx14_aliases_test.test | RUN | 0.208811 | 0.455639 | 0.663756 | 0.001565 | 0.001369 | 0.001376 |
| copy_reference_test.test | RUN | 0.132390 | 0.312074 | 0.427723 | 0.001318 | 0.001469 | 0.001399 |
| copy_cv_test.test | RUN | 0.135305 | 0.332920 | 0.462203 | 0.001582 | 0.001472 | 0.001440 |
| copy_cv_ref_test.test | RUN | 0.200368 | 0.568193 | 1.065668 | 0.001344 | 0.001332 | 0.001350 |
| conjunction_test.test | RUN | 0.129116 | 0.309997 | 0.428717 | 0.001353 | 0.001492 | 0.001320 |
| conditional_test.test | RUN | 0.127651 | 0.305993 | 0.416198 | 0.001291 | 0.001485 | 0.001388 |
| common_type_test.test | RUN | 0.180179 | 0.490085 | 0.859620 | 0.001558 | 0.001332 | 0.001276 |
| common_type_sfinae_test.test | RUN | 0.127660 | 0.295856 | 0.380247 | 0.001503 | 0.001443 | 0.001347 |
| common_type_sfinae2_test.test | RUN | 0.130970 | 0.313278 | 0.418323 | 0.001334 | 0.001282 | 0.001350 |
| common_type_6_test.test | RUN | 0.136551 | 0.316869 | 0.439771 | 0.001459 | 0.001286 | 0.001382 |
| common_type_5_test.test | RUN | 0.134260 | 0.317153 | 0.450809 | 0.001542 | 0.001170 | 0.001193 |
| common_type_4_test.test | RUN | 0.143973 | 0.351696 | 0.535982 | 0.001425 | 0.001292 | 0.001432 |
| common_type_3_test.test | RUN | 0.126249 | 0.293906 | 0.378374 | 0.001521 | 0.001536 | 0.001508 |
| common_type_2_test.test | RUN | 0.177386 | 0.481971 | 0.841878 | 0.001536 | 0.001483 | 0.001262 |
| alignment_of_test.test | RUN | 0.141259 | 0.370096 | 0.527845 | 0.001417 | 0.001463 | 0.001282 |
| alignment_of_a2_test.test | RUN | 0.143210 | 0.380971 | 0.527952 | 0.001312 | 0.001313 | 0.001297 |
| aligned_storage_test.test | RUN | 0.143009 | 0.371563 | 0.487887 | 0.001443 | 0.001534 | 0.001316 |
| aligned_storage_empy_test.test | RUN | 0.165037 | 0.421655 | 0.652120 | 0.001595 | 0.001533 | 0.001401 |
| aligned_storage_a2_test.test | RUN | 0.141759 | 0.364210 | 0.475759 | 0.001581 | 0.001660 | 0.001522 |
| add_volatile_test.test | RUN | 0.348502 | 1.145360 | 2.429750 | 0.001693 | 0.001402 | 0.001426 |
| add_rvalue_reference_test.test | RUN | 0.388973 | 1.277491 | 2.835209 | 0.001539 | 0.001372 | 0.001414 |
| add_reference_test.test | RUN | 0.380745 | 1.243907 | 2.743456 | 0.001474 | 0.001481 | 0.001336 |
| add_pointer_test.test | RUN | 0.240346 | 0.700068 | 1.405029 | 0.001565 | 0.001385 | 0.001406 |
| add_lvalue_reference_test.test | RUN | 0.380261 | 1.256118 | 2.748825 | 0.001504 | 0.001476 | 0.001369 |
| add_cv_test.test | RUN | 0.361146 | 1.210622 | 2.617960 | 0.001411 | 0.001220 | 0.001316 |
| add_const_test.test | RUN | 0.358792 | 1.172127 | 2.609397 | 0.001387 | 0.001376 | 0.001373 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.120497 | 0.288102 | 0.378369 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.125734 | 0.295081 | 0.390344 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.117538 | 0.282036 | 0.378709 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.120940 | 0.283110 | 0.374645 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.121687 | 0.289575 | 0.381714 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.119179 | 0.282329 | 0.372187 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.122118 | 0.283769 | 0.378165 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.119546 | 0.284743 | 0.375840 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.119873 | 0.287801 | 0.377128 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.122974 | 0.280831 | 0.379405 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.118224 | 0.276709 | 0.376382 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.122026 | 0.282999 | 0.374912 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.122140 | 0.284157 | 0.380945 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.120230 | 0.283976 | 0.376671 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.117735 | 0.284602 | 0.378943 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.120760 | 0.279468 | 0.377202 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.120331 | 0.283098 | 0.380081 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.120081 | 0.283269 | 0.378504 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.119401 | 0.283121 | 0.377685 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.120596 | 0.282185 | 0.379084 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.121573 | 0.281893 | 0.377934 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.121204 | 0.283666 | 0.377719 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.197754 | 0.624694 | 1.095497 | 0.001460 | 0.001574 | 0.001440 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.192821 | 0.619006 | 1.068273 | 0.001715 | 0.001622 | 0.001360 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.193064 | 0.618001 | 1.068045 | 0.001494 | 0.001533 | 0.001145 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.194145 | 0.608609 | 1.055025 | 0.001124 | 0.000919 | 0.001329 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.130775 | 0.431335 | 0.713521 | 0.001044 | 0.000956 | 0.000936 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.999×, 0.999× | 1.003× |
| clang | 1.062× | 1.055×, 1.068× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000926s | 0.000913s | 0.000922s | byte equality observed |
| add_cv_test.test | 10 | 0.000922s | 0.000950s | 0.000913s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000924s | 0.000957s | 0.000968s | byte equality observed |
| add_pointer_test.test | 10 | 0.000909s | 0.000896s | 0.000949s | byte equality observed |
| add_reference_test.test | 10 | 0.000924s | 0.000925s | 0.000915s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000936s | 0.000906s | 0.000939s | byte equality observed |
| add_volatile_test.test | 10 | 0.000928s | 0.000961s | 0.000920s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000999s | 0.000992s | 0.000992s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000934s | 0.000945s | 0.000946s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000958s | 0.001006s | 0.000986s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000960s | 0.000918s | 0.000932s | byte equality observed |
| alignment_of_test.test | 10 | 0.000946s | 0.000924s | 0.000949s | byte equality observed |
| common_type_2_test.test | 10 | 0.000944s | 0.000915s | 0.000895s | byte equality observed |
| common_type_3_test.test | 10 | 0.000912s | 0.000938s | 0.000918s | byte equality observed |
| common_type_4_test.test | 10 | 0.000936s | 0.000938s | 0.000907s | byte equality observed |
| common_type_5_test.test | 10 | 0.000913s | 0.000899s | 0.000925s | byte equality observed |
| common_type_6_test.test | 10 | 0.000931s | 0.000933s | 0.000936s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000928s | 0.000926s | 0.000936s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000915s | 0.000909s | 0.000940s | byte equality observed |
| common_type_test.test | 10 | 0.000910s | 0.000924s | 0.000917s | byte equality observed |
| conditional_test.test | 10 | 0.000932s | 0.000935s | 0.000958s | byte equality observed |
| conjunction_test.test | 10 | 0.000948s | 0.000903s | 0.000914s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000934s | 0.000887s | 0.000900s | byte equality observed |
| copy_cv_test.test | 10 | 0.000891s | 0.000912s | 0.000930s | byte equality observed |
| copy_reference_test.test | 10 | 0.000925s | 0.000959s | 0.000950s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000938s | 0.000960s | 0.000935s | byte equality observed |
| decay_test.test | 10 | 0.000947s | 0.000937s | 0.000935s | byte equality observed |
| detected_or_test.test | 10 | 0.000915s | 0.000893s | 0.000946s | byte equality observed |
| detected_test.test | 10 | 0.000933s | 0.000929s | 0.000918s | byte equality observed |
| disjunction_test.test | 10 | 0.000929s | 0.000904s | 0.000925s | byte equality observed |
| enable_if_test.test | 10 | 0.000937s | 0.000933s | 0.000924s | byte equality observed |
| extent_test.test | 10 | 0.000926s | 0.000953s | 0.000928s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000904s | 0.000900s | 0.000924s | byte equality observed |
| function_traits_test.test | 10 | 0.000904s | 0.000930s | 0.000936s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000902s | 0.000907s | 0.000910s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000922s | 0.000900s | 0.000918s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000920s | 0.000956s | 0.000941s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000913s | 0.000921s | 0.000914s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000913s | 0.000926s | 0.000932s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000900s | 0.000918s | 0.000942s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000915s | 0.000928s | 0.000909s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000941s | 0.000946s | 0.000921s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000927s | 0.000892s | 0.000926s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000905s | 0.000947s | 0.000940s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000942s | 0.000895s | 0.000936s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000928s | 0.000905s | 0.000947s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000908s | 0.000921s | 0.000929s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000931s | 0.000937s | 0.000941s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000933s | 0.000938s | 0.000935s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000912s | 0.000898s | 0.000943s | byte equality observed |
| has_complement_test.test | 10 | 0.000930s | 0.000924s | 0.000921s | byte equality observed |
| has_dereference_test.test | 10 | 0.000917s | 0.000917s | 0.000935s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000948s | 0.000898s | 0.000913s | byte equality observed |
| has_divides_test.test | 10 | 0.000929s | 0.000934s | 0.000941s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000922s | 0.000942s | 0.000917s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000910s | 0.000923s | 0.000945s | byte equality observed |
| has_greater_test.test | 10 | 0.000968s | 0.000918s | 0.000918s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000906s | 0.000929s | 0.000938s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000928s | 0.000926s | 0.000943s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000933s | 0.000921s | 0.000900s | byte equality observed |
| has_less_test.test | 10 | 0.000918s | 0.000900s | 0.000951s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000900s | 0.000939s | 0.000927s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000914s | 0.000905s | 0.000912s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000924s | 0.000887s | 0.000903s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000889s | 0.000949s | 0.000945s | byte equality observed |
| has_minus_test.test | 10 | 0.000926s | 0.000894s | 0.000947s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000916s | 0.000916s | 0.000960s | byte equality observed |
| has_modulus_test.test | 10 | 0.000913s | 0.000922s | 0.000945s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000903s | 0.000939s | 0.000916s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000941s | 0.000942s | 0.000978s | byte equality observed |
| has_negate_test.test | 10 | 0.000918s | 0.000902s | 0.000942s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000932s | 0.000927s | 0.000925s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000925s | 0.000951s | 0.000966s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000900s | 0.000920s | 0.000929s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000930s | 0.000906s | 0.000931s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000900s | 0.000889s | 0.000960s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000913s | 0.000953s | 0.000959s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000901s | 0.000917s | 0.000917s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000901s | 0.000907s | 0.000922s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000938s | 0.000922s | 0.000943s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000893s | 0.000922s | 0.000931s | byte equality observed |
| has_plus_test.test | 10 | 0.000937s | 0.000920s | 0.000914s | byte equality observed |
| has_post_decrement_test.test | 9 | 0.000888s | 0.000899s | 0.000968s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000921s | 0.000951s | 0.000968s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000960s | 0.000916s | 0.000913s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000940s | 0.000904s | 0.000950s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000941s | 0.000951s | 0.000949s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000913s | 0.000906s | 0.000954s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000937s | 0.000917s | 0.000965s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000927s | 0.000902s | 0.000973s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000930s | 0.000905s | 0.000926s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000965s | 0.000946s | 0.000968s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000888s | 0.000916s | 0.000913s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000920s | 0.000939s | 0.000933s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000920s | 0.000918s | 0.000906s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000932s | 0.000908s | 0.000934s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000977s | 0.000947s | 0.000980s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000984s | 0.000947s | 0.000990s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000960s | 0.000954s | 0.000975s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000940s | 0.000931s | 0.000969s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000897s | 0.000931s | 0.000925s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000918s | 0.000903s | 0.000920s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000956s | 0.000920s | 0.000933s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000910s | 0.000903s | 0.000951s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000926s | 0.000928s | 0.000902s | byte equality observed |
| integral_constant_test.test | 10 | 0.000428s | 0.000420s | 0.000919s | byte equality observed |
| is_abstract_test.test | 10 | 0.000938s | 0.000896s | 0.000957s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000928s | 0.000941s | 0.000933s | byte equality observed |
| is_array_test.test | 10 | 0.000927s | 0.000902s | 0.000955s | byte equality observed |
| is_assignable_test.test | 10 | 0.000919s | 0.000936s | 0.000949s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000959s | 0.000902s | 0.000932s | byte equality observed |
| is_base_of_test.test | 10 | 0.000900s | 0.000942s | 0.000906s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000954s | 0.000889s | 0.000946s | byte equality observed |
| is_class_test.test | 10 | 0.000904s | 0.000894s | 0.000908s | byte equality observed |
| is_complete_test.test | 10 | 0.000932s | 0.000951s | 0.000922s | byte equality observed |
| is_complex_test.test | 10 | 0.000922s | 0.000924s | 0.000966s | byte equality observed |
| is_compound_test.test | 10 | 0.000913s | 0.000949s | 0.000928s | byte equality observed |
| is_const_test.test | 10 | 0.000913s | 0.000890s | 0.000938s | byte equality observed |
| is_constructible_test.test | 10 | 0.000934s | 0.000906s | 0.000914s | byte equality observed |
| is_convertible_test.test | 10 | 0.000896s | 0.000904s | 0.000938s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000937s | 0.000920s | 0.000963s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000931s | 0.000930s | 0.000934s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000945s | 0.000917s | 0.000975s | byte equality observed |
| is_destructible_test.test | 10 | 0.000911s | 0.000909s | 0.000915s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000906s | 0.000909s | 0.000952s | byte equality observed |
| is_detected_test.test | 10 | 0.000909s | 0.000902s | 0.000971s | byte equality observed |
| is_empty_test.test | 10 | 0.000926s | 0.000947s | 0.000911s | byte equality observed |
| is_enum_test.test | 10 | 0.000925s | 0.000902s | 0.000942s | byte equality observed |
| is_final_test.test | 10 | 0.000946s | 0.000932s | 0.000937s | byte equality observed |
| is_float_test.test | 10 | 0.000920s | 0.000946s | 0.000948s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000899s | 0.000906s | 0.000942s | byte equality observed |
| is_function_test.test | 10 | 0.000919s | 0.000919s | 0.000981s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000940s | 0.000908s | 0.000955s | byte equality observed |
| is_integral_test.test | 10 | 0.000900s | 0.000914s | 0.000956s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000945s | 0.000923s | 0.000981s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000889s | 0.000904s | 0.000946s | byte equality observed |
| is_member_func_test.test | 10 | 0.000920s | 0.000922s | 0.000962s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000913s | 0.000913s | 0.000965s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000937s | 0.000907s | 0.000931s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000928s | 0.000901s | 0.000941s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000932s | 0.000941s | 0.000896s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000923s | 0.000913s | 0.000943s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000933s | 0.000945s | 0.000904s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000912s | 0.000920s | 0.000958s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000935s | 0.000943s | 0.000940s | byte equality observed |
| is_object_test.test | 10 | 0.000919s | 0.000903s | 0.000980s | byte equality observed |
| is_pod_test.test | 10 | 0.000932s | 0.000935s | 0.000964s | byte equality observed |
| is_pointer_test.test | 10 | 0.000916s | 0.000913s | 0.000892s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000938s | 0.000914s | 0.000929s | byte equality observed |
| is_reference_test.test | 10 | 0.000915s | 0.000943s | 0.000927s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000935s | 0.000939s | 0.000959s | byte equality observed |
| is_same_test.test | 10 | 0.000900s | 0.000907s | 0.000965s | byte equality observed |
| is_scalar_test.test | 10 | 0.000896s | 0.000888s | 0.000911s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000974s | 0.000968s | 0.000944s | byte equality observed |
| is_signed_test.test | 10 | 0.000902s | 0.000928s | 0.000931s | byte equality observed |
| is_stateless_test.test | 10 | 0.000918s | 0.000929s | 0.000973s | byte equality observed |
| is_swappable_test.test | 10 | 0.000932s | 0.000891s | 0.000992s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000959s | 0.000936s | 0.001037s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000911s | 0.000906s | 0.001030s | byte equality observed |
| is_union_test.test | 10 | 0.000932s | 0.000910s | 0.001043s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000937s | 0.000916s | 0.001009s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000918s | 0.000919s | 0.001012s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000945s | 0.000951s | 0.001015s | byte equality observed |
| is_void_test.test | 10 | 0.000899s | 0.000916s | 0.001039s | byte equality observed |
| is_volatile_test.test | 10 | 0.000897s | 0.000917s | 0.001028s | byte equality observed |
| make_signed_test.test | 10 | 0.000920s | 0.000921s | 0.000999s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000905s | 0.000908s | 0.001047s | byte equality observed |
| make_void_test.test | 10 | 0.000934s | 0.000948s | 0.001007s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000425s | 0.000423s | 0.001035s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000441s | 0.000434s | 0.001045s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000429s | 0.000424s | 0.001086s | byte equality observed |
| negation_test.test | 10 | 0.000985s | 0.000943s | 0.001074s | byte equality observed |
| promote_basic_test.test | 10 | 0.000422s | 0.000402s | 0.001099s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000439s | 0.000431s | 0.001076s | byte equality observed |
| promote_enum_test.test | 10 | 0.000441s | 0.000428s | 0.001099s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000421s | 0.000423s | 0.001119s | byte equality observed |
| rank_test.test | 10 | 0.000931s | 0.000924s | 0.001107s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000950s | 0.000942s | 0.001119s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000984s | 0.000909s | 0.001099s | byte equality observed |
| remove_const_test.test | 10 | 0.000918s | 0.000946s | 0.001105s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000915s | 0.000915s | 0.001108s | byte equality observed |
| remove_cv_test.test | 10 | 0.000946s | 0.000898s | 0.001122s | byte equality observed |
| remove_extent_test.test | 10 | 0.000951s | 0.000905s | 0.001112s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000959s | 0.000953s | 0.001096s | byte equality observed |
| remove_reference_test.test | 10 | 0.000938s | 0.000928s | 0.001084s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000945s | 0.000945s | 0.001125s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000927s | 0.000920s | 0.001111s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000931s | 0.000905s | 0.001105s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000945s | 0.000912s | 0.001099s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000966s | 0.000897s | 0.001129s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000900s | 0.000924s | 0.001125s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000919s | 0.000921s | 0.001125s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000948s | 0.000905s | 0.001133s | byte equality observed |
| type_identity_test.test | 10 | 0.000945s | 0.000917s | 0.001084s | byte equality observed |
| type_traits_test.test | 10 | 0.000423s | 0.000419s | 0.001132s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000998s | 0.000987s | 0.001190s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
