# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.095856 | 0.252631 | 0.315176 | 0.001521 | 0.001431 | 0.001433 |
| type_traits_test.test | RUN | 0.128439 | 0.265861 | 0.318957 | 0.000596 | 0.000539 | 0.001137 |
| type_identity_test.test | RUN | 0.247579 | 0.855300 | 1.656739 | 0.001584 | 0.001730 | 0.001436 |
| tricky_rvalue_test.test | RUN | 0.086067 | 0.205851 | 0.253574 | 0.001202 | 0.001447 | 0.001566 |
| tricky_partial_spec_test.test | RUN | 0.103718 | 0.289796 | 0.406646 | 0.001480 | 0.001447 | 0.001361 |
| tricky_is_enum_test.test | RUN | 0.083729 | 0.191172 | 0.244414 | 0.001440 | 0.001403 | 0.001446 |
| tricky_incomplete_type_test.test | RUN | 0.132557 | 0.293730 | 0.381797 | 0.001283 | 0.001405 | 0.001341 |
| tricky_function_type_test.test | RUN | 0.110393 | 0.312058 | 0.445701 | 0.001707 | 0.001402 | 0.001257 |
| tricky_add_pointer_test.test | RUN | 0.196909 | 0.508085 | 0.953795 | 0.001482 | 0.001724 | 0.001401 |
| tricky_abstract_type_test.test | RUN | 0.090102 | 0.200993 | 0.246644 | 0.001654 | 0.001614 | 0.001381 |
| remove_volatile_test.test | RUN | 0.262749 | 0.751384 | 1.489709 | 0.001686 | 0.001840 | 0.001340 |
| remove_reference_test.test | RUN | 0.232277 | 0.795359 | 1.514545 | 0.001612 | 0.001616 | 0.001327 |
| remove_pointer_test.test | RUN | 0.245024 | 0.810488 | 1.581381 | 0.001508 | 0.001373 | 0.001430 |
| remove_extent_test.test | RUN | 0.234824 | 0.801590 | 1.514801 | 0.001287 | 0.001724 | 0.001348 |
| remove_cv_test.test | RUN | 0.236367 | 0.791412 | 1.508934 | 0.001537 | 0.002516 | 0.001451 |
| remove_cv_ref_test.test | RUN | 0.500551 | 1.949584 | 3.887181 | 0.001490 | 0.001453 | 0.001152 |
| remove_const_test.test | RUN | 0.234587 | 0.780902 | 1.489936 | 0.001596 | 0.001652 | 0.001408 |
| remove_bounds_test.test | RUN | 0.242499 | 0.812069 | 1.571800 | 0.001360 | 0.001539 | 0.001184 |
| remove_all_extents_test.test | RUN | 0.245811 | 0.800104 | 1.597108 | 0.001469 | 0.001314 | 0.001494 |
| rank_test.test | RUN | 0.087954 | 0.197853 | 0.244299 | 0.001437 | 0.001688 | 0.001331 |
| promote_mpl_test.test | RUN | 0.070767 | 0.181043 | 0.178664 | 0.000644 | 0.000575 | 0.001211 |
| promote_enum_test.test | RUN | 0.018266 | 0.048321 | 0.047667 | 0.000638 | 0.000701 | 0.001418 |
| promote_enum_msvc_bug_test.test | RUN | 0.017298 | 0.042055 | 0.042457 | 0.000518 | 0.000617 | 0.001438 |
| promote_basic_test.test | RUN | 0.020566 | 0.054034 | 0.050063 | 0.000650 | 0.000648 | 0.001226 |
| negation_test.test | RUN | 0.084561 | 0.194453 | 0.219985 | 0.001439 | 0.001689 | 0.001406 |
| mpl_interop_test3.test | RUN | 0.066044 | 0.171249 | 0.176917 | 0.000532 | 0.000626 | 0.001196 |
| mpl_interop_test2.test | RUN | 0.026584 | 0.050952 | 0.052950 | 0.000563 | 0.000525 | 0.001294 |
| mpl_interop_test1.test | RUN | 0.014880 | 0.040114 | 0.036414 | 0.000710 | 0.000862 | 0.001423 |
| make_void_test.test | RUN | 0.087094 | 0.204900 | 0.266396 | 0.001626 | 0.001452 | 0.001417 |
| make_unsigned_test.test | RUN | 0.097945 | 0.266249 | 0.361199 | 0.001524 | 0.002842 | 0.001130 |
| make_signed_test.test | RUN | 0.102031 | 0.266971 | 0.339217 | 0.001486 | 0.001384 | 0.001250 |
| is_volatile_test.test | RUN | 0.091077 | 0.231168 | 0.296216 | 0.001652 | 0.001739 | 0.001466 |
| is_void_test.test | RUN | 0.093372 | 0.245035 | 0.263501 | 0.001620 | 0.001496 | 0.001250 |
| is_virtual_base_of_test.test | RUN | 0.103741 | 0.273423 | 0.384717 | 0.001542 | 0.001370 | 0.001376 |
| is_unsigned_test.test | RUN | 0.095091 | 0.227504 | 0.287754 | 0.001330 | 0.001583 | 0.001329 |
| is_unscoped_enum_test.test | RUN | 0.091999 | 0.199220 | 0.237104 | 0.001604 | 0.001512 | 0.001380 |
| is_union_test.test | RUN | 0.095644 | 0.249167 | 0.349660 | 0.001403 | 0.001490 | 0.001308 |
| is_unbounded_array_test.test | RUN | 0.090470 | 0.218857 | 0.262442 | 0.001252 | 0.001566 | 0.001457 |
| is_trivially_copyable_test.test | RUN | 0.144733 | 0.435514 | 0.673969 | 0.001633 | 0.001734 | 0.001354 |
| is_swappable_test.test | RUN | 0.112648 | 0.333647 | 0.499705 | 0.001459 | 0.001676 | 0.001466 |
| is_stateless_test.test | RUN | 0.128022 | 0.385241 | 0.549419 | 0.001410 | 0.001516 | 0.001460 |
| is_signed_test.test | RUN | 0.091935 | 0.215523 | 0.283651 | 0.001376 | 0.001546 | 0.001310 |
| is_scoped_enum_test.test | RUN | 0.088645 | 0.195850 | 0.247268 | 0.001511 | 0.001837 | 0.001304 |
| is_scalar_test.test | RUN | 0.117176 | 0.351065 | 0.537499 | 0.001334 | 0.001845 | 0.001543 |
| is_same_test.test | RUN | 0.087329 | 0.212701 | 0.251714 | 0.001542 | 0.001562 | 0.001330 |
| is_rvalue_reference_test.test | RUN | 0.092339 | 0.241042 | 0.318028 | 0.001191 | 0.001614 | 0.001463 |
| is_reference_test.test | RUN | 0.105135 | 0.250686 | 0.316955 | 0.001843 | 0.001616 | 0.001344 |
| is_polymorphic_test.test | RUN | 0.101310 | 0.251730 | 0.350932 | 0.001435 | 0.001707 | 0.001429 |
| is_pointer_test.test | RUN | 0.100697 | 0.248048 | 0.341004 | 0.001563 | 0.001396 | 0.001408 |
| is_pod_test.test | RUN | 0.125013 | 0.394109 | 0.591031 | 0.001503 | 0.001627 | 0.001495 |
| is_object_test.test | RUN | 0.086679 | 0.206737 | 0.252616 | 0.001340 | 0.001540 | 0.001480 |
| is_nothrow_swappable_test.test | RUN | 0.126387 | 0.373030 | 0.560156 | 0.001556 | 0.001826 | 0.001437 |
| is_nothrow_move_constructible_test.test | RUN | 0.121213 | 0.378991 | 0.574722 | 0.001605 | 0.001714 | 0.001279 |
| is_nothrow_move_assignable_test.test | RUN | 0.123104 | 0.390697 | 0.560347 | 0.001258 | 0.001653 | 0.001335 |
| is_noncopyable_test.test | RUN | 0.090340 | 0.221500 | 0.269027 | 0.001391 | 0.001742 | 0.001290 |
| is_member_pointer_test.test | RUN | 0.089027 | 0.218557 | 0.263345 | 0.001557 | 0.001706 | 0.001444 |
| is_member_obj_test.test | RUN | 0.091348 | 0.217021 | 0.279479 | 0.001431 | 0.001505 | 0.001253 |
| is_member_func_test.test | RUN | 0.092016 | 0.227828 | 0.296989 | 0.001291 | 0.001449 | 0.001233 |
| is_lvalue_reference_test.test | RUN | 0.091391 | 0.239703 | 0.328422 | 0.001406 | 0.001658 | 0.001421 |
| is_list_constructible_test.test | RUN | 0.110339 | 0.287617 | 0.347927 | 0.001374 | 0.001647 | 0.001426 |
| is_integral_test.test | RUN | 0.105096 | 0.362175 | 0.504564 | 0.001562 | 0.001627 | 0.001455 |
| is_fundamental_test.test | RUN | 0.108175 | 0.365867 | 0.515620 | 0.001356 | 0.001900 | 0.001275 |
| is_function_test.test | RUN | 0.088897 | 0.250086 | 0.287390 | 0.001307 | 0.001510 | 0.001285 |
| is_floating_point_test.test | RUN | 0.093366 | 0.243975 | 0.311830 | 0.001375 | 0.001520 | 0.001283 |
| is_float_test.test | RUN | 0.091658 | 0.246084 | 0.323786 | 0.001582 | 0.001675 | 0.001428 |
| is_final_test.test | RUN | 0.092476 | 0.242886 | 0.324933 | 0.001212 | 0.001373 | 0.001021 |
| is_enum_test.test | RUN | 0.083554 | 0.211292 | 0.256930 | 0.001347 | 0.001507 | 0.001424 |
| is_empty_test.test | RUN | 0.090879 | 0.226639 | 0.281829 | 0.001548 | 0.001382 | 0.001326 |
| is_detected_test.test | RUN | 0.084598 | 0.197526 | 0.242670 | 0.001497 | 0.001706 | 0.001496 |
| is_detected_exact_test.test | RUN | 0.081889 | 0.197382 | 0.238584 | 0.001301 | 0.001447 | 0.001283 |
| is_destructible_test.test | RUN | 0.118773 | 0.379109 | 0.527418 | 0.001386 | 0.001690 | 0.001343 |
| is_default_constr_test.test | RUN | 0.119857 | 0.389820 | 0.552213 | 0.001561 | 0.001346 | 0.001230 |
| is_copy_constructible_test.test | RUN | 0.124145 | 0.402840 | 0.569482 | 0.001560 | 0.001652 | 0.001389 |
| is_copy_assignable_test.test | RUN | 0.123206 | 0.391562 | 0.577677 | 0.001385 | 0.001412 | 0.001347 |
| is_convertible_test.test | RUN | 0.118659 | 0.346154 | 0.487390 | 0.001400 | 0.001724 | 0.001473 |
| is_constructible_test.test | RUN | 0.100136 | 0.260093 | 0.322915 | 0.001428 | 0.001718 | 0.001315 |
| is_const_test.test | RUN | 0.094258 | 0.226378 | 0.290313 | 0.001543 | 0.001299 | 0.001307 |
| is_compound_test.test | RUN | 0.087519 | 0.197070 | 0.246665 | 0.001376 | 0.001452 | 0.001281 |
| is_complex_test.test | RUN | 0.113004 | 0.267996 | 0.324146 | 0.001516 | 0.001722 | 0.001413 |
| is_complete_test.test | RUN | 0.099475 | 0.264624 | 0.358822 | 0.001689 | 0.001526 | 0.001488 |
| is_class_test.test | RUN | 0.089484 | 0.232003 | 0.307966 | 0.001561 | 0.001404 | 0.001212 |
| is_bounded_array_test.test | RUN | 0.088762 | 0.216380 | 0.272308 | 0.001426 | 0.001329 | 0.001418 |
| is_base_of_test.test | RUN | 0.094653 | 0.235310 | 0.313599 | 0.001636 | 0.001710 | 0.001494 |
| is_base_and_derived_test.test | RUN | 0.093977 | 0.228932 | 0.308801 | 0.001368 | 0.001505 | 0.001344 |
| is_assignable_test.test | RUN | 0.111481 | 0.320961 | 0.452985 | 0.001469 | 0.001518 | 0.001344 |
| is_array_test.test | RUN | 0.089151 | 0.225344 | 0.287777 | 0.001373 | 0.001363 | 0.001479 |
| is_arithmetic_test.test | RUN | 0.107557 | 0.329909 | 0.466410 | 0.001488 | 0.001723 | 0.001356 |
| is_abstract_test.test | RUN | 0.196204 | 0.949784 | 1.533170 | 0.001875 | 0.001503 | 0.001279 |
| integral_constant_test.test | RUN | 0.014292 | 0.037987 | 0.035193 | 0.000596 | 0.000668 | 0.001141 |
| has_virtual_destructor_test.test | RUN | 0.098464 | 0.257038 | 0.356014 | 0.001458 | 0.001839 | 0.001384 |
| has_unary_plus_test.test | RUN | 0.185531 | 0.934469 | 1.172120 | 0.001384 | 0.001752 | 0.001543 |
| has_unary_minus_test.test | RUN | 0.188033 | 0.983087 | 1.168332 | 0.001498 | 0.001706 | 0.001438 |
| has_trivial_move_constructor_test.test | RUN | 0.126114 | 0.391239 | 0.574877 | 0.001480 | 0.001360 | 0.001444 |
| has_trivial_move_assign_test.test | RUN | 0.121089 | 0.370300 | 0.590161 | 0.001326 | 0.001331 | 0.001374 |
| has_trivial_destructor_test.test | RUN | 0.124107 | 0.385594 | 0.608088 | 0.001553 | 0.001432 | 0.001502 |
| has_trivial_copy_test.test | RUN | 0.135127 | 0.407323 | 0.621716 | 0.001603 | 0.001681 | 0.001593 |
| has_trivial_constr_test.test | RUN | 0.139777 | 0.407667 | 0.603656 | 0.001465 | 0.001720 | 0.001465 |
| has_trivial_assign_test.test | RUN | 0.138306 | 0.398990 | 0.615260 | 0.001657 | 0.001876 | 0.001556 |
| has_right_shift_test.test | RUN | 0.206538 | 0.762863 | 1.285355 | 0.001683 | 0.001660 | 0.001226 |
| has_right_shift_assign_test.test | RUN | 0.185741 | 0.698479 | 1.196260 | 0.001368 | 0.001660 | 0.001392 |
| has_prefix_classes3_test.test | RUN | 0.141366 | 0.423277 | 0.623372 | 0.001387 | 0.001460 | 0.001401 |
| has_prefix_classes2_test.test | RUN | 0.140670 | 0.412746 | 0.610720 | 0.001282 | 0.001541 | 0.001243 |
| has_prefix_classes1_test.test | RUN | 0.135167 | 0.422878 | 0.612990 | 0.001636 | 0.001333 | 0.001507 |
| has_prefix_classes0_test.test | RUN | 0.135652 | 0.435803 | 0.614305 | 0.001420 | 0.001511 | 0.001383 |
| has_pre_increment_test.test | RUN | 0.180872 | 1.019141 | 1.180146 | 0.001354 | 0.001601 | 0.001453 |
| has_pre_decrement_test.test | RUN | 0.184655 | 1.011877 | 1.183088 | 0.001501 | 0.001493 | 0.001277 |
| has_postfix_classes3_test.test | RUN | 0.139023 | 0.405126 | 0.619381 | 0.001502 | 0.001668 | 0.001522 |
| has_postfix_classes2_test.test | RUN | 0.138404 | 0.400785 | 0.596639 | 0.001446 | 0.001408 | 0.001453 |
| has_postfix_classes1_test.test | RUN | 0.139100 | 0.426397 | 0.619597 | 0.001274 | 0.001666 | 0.001391 |
| has_postfix_classes0_test.test | RUN | 0.137348 | 0.415408 | 0.611207 | 0.001382 | 0.001485 | 0.001387 |
| has_post_increment_test.test | RUN | 0.186582 | 0.987457 | 1.208768 | 0.001514 | 0.001656 | 0.001382 |
| has_post_decrement_test.test | RUN | 0.182949 | 1.006038 | 1.184591 | 0.001436 | 0.001641 | 0.001430 |
| has_plus_test.test | RUN | 0.185354 | 0.720611 | 1.193528 | 0.001375 | 0.001806 | 0.001440 |
| has_plus_assign_test.test | RUN | 0.189084 | 0.735098 | 1.177748 | 0.001401 | 0.001450 | 0.001376 |
| has_operator_new_test.test | RUN | 0.120876 | 0.369902 | 0.550592 | 0.001448 | 0.001617 | 0.001418 |
| has_nothrow_destructor_test.test | RUN | 0.125028 | 0.418576 | 0.613146 | 0.001382 | 0.001430 | 0.001602 |
| has_nothrow_copy_test.test | RUN | 0.120268 | 0.387178 | 0.594658 | 0.001303 | 0.001448 | 0.001490 |
| has_nothrow_constr_test.test | RUN | 0.120965 | 0.374305 | 0.570412 | 0.001318 | 0.001496 | 0.001405 |
| has_nothrow_assign_test.test | RUN | 0.120267 | 0.368453 | 0.566042 | 0.001201 | 0.001719 | 0.001372 |
| has_not_equal_to_test.test | RUN | 0.178873 | 0.943875 | 1.209615 | 0.001336 | 0.001618 | 0.001552 |
| has_negate_test.test | RUN | 0.170745 | 0.688367 | 1.187271 | 0.001351 | 0.001625 | 0.001553 |
| has_multiplies_test.test | RUN | 0.179439 | 0.723072 | 1.194012 | 0.001391 | 0.001358 | 0.001212 |
| has_multiplies_assign_test.test | RUN | 0.178317 | 0.704669 | 1.175688 | 0.001492 | 0.001669 | 0.001256 |
| has_modulus_test.test | RUN | 0.180661 | 0.787173 | 1.202576 | 0.001407 | 0.001448 | 0.001365 |
| has_modulus_assign_test.test | RUN | 0.179809 | 0.794497 | 1.181153 | 0.001326 | 0.001701 | 0.001644 |
| has_minus_test.test | RUN | 0.185086 | 0.787306 | 1.224951 | 0.001428 | 0.001380 | 0.001448 |
| has_minus_assign_test.test | RUN | 0.191548 | 0.748854 | 1.257343 | 0.001391 | 0.001726 | 0.001434 |
| has_logical_or_test.test | RUN | 0.184990 | 0.772348 | 1.183218 | 0.001307 | 0.001910 | 0.001448 |
| has_logical_not_test.test | RUN | 0.180236 | 0.761852 | 1.153151 | 0.001276 | 0.001641 | 0.001547 |
| has_logical_and_test.test | RUN | 0.181536 | 0.859158 | 1.251642 | 0.001461 | 0.001680 | 0.001462 |
| has_less_test.test | RUN | 0.181093 | 1.046219 | 1.231647 | 0.001562 | 0.001642 | 0.001246 |
| has_less_equal_test.test | RUN | 0.183006 | 1.080550 | 1.230079 | 0.001374 | 0.001543 | 0.001459 |
| has_left_shift_test.test | RUN | 0.200858 | 0.991253 | 1.506365 | 0.001386 | 0.001815 | 0.001283 |
| has_left_shift_assign_test.test | RUN | 0.183552 | 0.814467 | 1.227269 | 0.001393 | 0.001604 | 0.001427 |
| has_greater_test.test | RUN | 0.178488 | 1.048440 | 1.231442 | 0.001284 | 0.001766 | 0.001321 |
| has_greater_equal_test.test | RUN | 0.178459 | 1.096150 | 1.162637 | 0.001412 | 0.001762 | 0.001524 |
| has_equal_to_test.test | RUN | 0.179074 | 1.025246 | 1.233740 | 0.001307 | 0.001321 | 0.001243 |
| has_divides_test.test | RUN | 0.178942 | 0.782883 | 1.183647 | 0.001372 | 0.001738 | 0.001378 |
| has_divides_assign_test.test | RUN | 0.180706 | 0.770241 | 1.232705 | 0.001351 | 0.001785 | 0.001445 |
| has_dereference_test.test | RUN | 0.176974 | 0.750805 | 1.136561 | 0.001420 | 0.001671 | 0.001443 |
| has_complement_test.test | RUN | 0.175948 | 1.016124 | 1.257194 | 0.001427 | 0.001534 | 0.001558 |
| has_bit_xor_test.test | RUN | 0.181107 | 0.700167 | 1.257149 | 0.001366 | 0.001634 | 0.001123 |
| has_bit_xor_assign_test.test | RUN | 0.178531 | 0.716674 | 1.218721 | 0.001357 | 0.001370 | 0.001390 |
| has_bit_or_test.test | RUN | 0.176712 | 0.760326 | 1.187931 | 0.001413 | 0.001934 | 0.001442 |
| has_bit_or_assign_test.test | RUN | 0.176638 | 0.771830 | 1.240094 | 0.001379 | 0.001829 | 0.001267 |
| has_bit_and_test.test | RUN | 0.180211 | 0.791551 | 1.236478 | 0.001384 | 0.001560 | 0.001189 |
| has_bit_and_assign_test.test | RUN | 0.180795 | 0.780351 | 1.176897 | 0.001583 | 0.001340 | 0.001303 |
| has_binary_classes9_test.test | RUN | 0.193937 | 0.853900 | 1.355104 | 0.001555 | 0.001790 | 0.001440 |
| has_binary_classes8_test.test | RUN | 0.199155 | 0.857158 | 1.374227 | 0.001504 | 0.001722 | 0.001260 |
| has_binary_classes7_test.test | RUN | 0.203205 | 0.847615 | 1.349982 | 0.001382 | 0.001387 | 0.001078 |
| has_binary_classes6_test.test | RUN | 0.208556 | 0.836865 | 1.347072 | 0.001698 | 0.001505 | 0.001309 |
| has_binary_classes5_test.test | RUN | 0.201662 | 0.857254 | 1.330211 | 0.001436 | 0.001875 | 0.001534 |
| has_binary_classes4_test.test | RUN | 0.207830 | 0.880547 | 1.310336 | 0.001375 | 0.001772 | 0.001482 |
| has_binary_classes3_test.test | RUN | 0.206486 | 0.912760 | 1.395314 | 0.001514 | 0.001678 | 0.001229 |
| has_binary_classes2_test.test | RUN | 0.209238 | 0.909725 | 1.365971 | 0.001378 | 0.001692 | 0.001340 |
| has_binary_classes1_test.test | RUN | 0.203109 | 0.976498 | 1.344282 | 0.001408 | 0.001736 | 0.001534 |
| has_binary_classes0_test.test | RUN | 0.212806 | 0.976695 | 1.553833 | 0.001440 | 0.001730 | 0.001342 |
| function_traits_test.test | RUN | 0.099007 | 0.231066 | 0.307339 | 0.001576 | 0.001526 | 0.001395 |
| floating_point_promotion_test.test | RUN | 0.094402 | 0.226207 | 0.290802 | 0.001698 | 0.001488 | 0.001254 |
| extent_test.test | RUN | 0.095042 | 0.243847 | 0.306968 | 0.001409 | 0.001457 | 0.001838 |
| enable_if_test.test | RUN | 0.089468 | 0.201275 | 0.243951 | 0.001418 | 0.001550 | 0.001653 |
| disjunction_test.test | RUN | 0.095539 | 0.217693 | 0.326053 | 0.001430 | 0.001623 | 0.003135 |
| detected_test.test | RUN | 0.089511 | 0.202363 | 0.412508 | 0.001472 | 0.001950 | 0.001391 |
| detected_or_test.test | RUN | 0.090502 | 0.209398 | 0.438390 | 0.001383 | 0.001671 | 0.002626 |
| decay_test.test | RUN | 0.222197 | 0.778154 | 1.554652 | 0.001294 | 0.001782 | 0.001422 |
| cxx14_aliases_test.test | RUN | 0.139781 | 0.306552 | 0.392088 | 0.001491 | 0.001746 | 0.001254 |
| copy_reference_test.test | RUN | 0.083773 | 0.212331 | 0.272940 | 0.001556 | 0.001679 | 0.001678 |
| copy_cv_test.test | RUN | 0.084031 | 0.219797 | 0.300634 | 0.001179 | 0.001742 | 0.001312 |
| copy_cv_ref_test.test | RUN | 0.117425 | 0.358195 | 0.597386 | 0.001413 | 0.001810 | 0.001288 |
| conjunction_test.test | RUN | 0.080047 | 0.215189 | 0.251650 | 0.001558 | 0.001737 | 0.001417 |
| conditional_test.test | RUN | 0.084625 | 0.212476 | 0.248144 | 0.001522 | 0.001804 | 0.001217 |
| common_type_test.test | RUN | 0.111209 | 0.317331 | 0.488959 | 0.001444 | 0.001756 | 0.001372 |
| common_type_sfinae_test.test | RUN | 0.080425 | 0.199846 | 0.247874 | 0.001546 | 0.001816 | 0.001536 |
| common_type_sfinae2_test.test | RUN | 0.084482 | 0.214395 | 0.261062 | 0.001341 | 0.001830 | 0.001262 |
| common_type_6_test.test | RUN | 0.085941 | 0.222833 | 0.263519 | 0.001398 | 0.001416 | 0.001231 |
| common_type_5_test.test | RUN | 0.088522 | 0.222412 | 0.258120 | 0.001276 | 0.001714 | 0.001458 |
| common_type_4_test.test | RUN | 0.091094 | 0.223066 | 0.313027 | 0.001440 | 0.001617 | 0.001216 |
| common_type_3_test.test | RUN | 0.079329 | 0.197908 | 0.239394 | 0.001422 | 0.001915 | 0.001204 |
| common_type_2_test.test | RUN | 0.110469 | 0.307454 | 0.453688 | 0.001675 | 0.001695 | 0.001322 |
| alignment_of_test.test | RUN | 0.087959 | 0.259468 | 0.310878 | 0.001522 | 0.001503 | 0.001537 |
| alignment_of_a2_test.test | RUN | 0.093135 | 0.246694 | 0.322076 | 0.001574 | 0.001433 | 0.001266 |
| aligned_storage_test.test | RUN | 0.093626 | 0.254700 | 0.295795 | 0.001502 | 0.001682 | 0.001458 |
| aligned_storage_empy_test.test | RUN | 0.102473 | 0.279592 | 0.372160 | 0.001521 | 0.001662 | 0.001245 |
| aligned_storage_a2_test.test | RUN | 0.090122 | 0.245297 | 0.297893 | 0.001827 | 0.001871 | 0.001468 |
| add_volatile_test.test | RUN | 0.205218 | 0.675465 | 1.298127 | 0.001466 | 0.001433 | 0.001424 |
| add_rvalue_reference_test.test | RUN | 0.226156 | 0.771676 | 1.473576 | 0.001375 | 0.001373 | 0.001515 |
| add_reference_test.test | RUN | 0.219096 | 0.749230 | 1.454143 | 0.001540 | 0.001708 | 0.002376 |
| add_pointer_test.test | RUN | 0.145170 | 0.427248 | 0.754952 | 0.001440 | 0.001640 | 0.001380 |
| add_lvalue_reference_test.test | RUN | 0.217692 | 0.757679 | 1.492805 | 0.001484 | 0.001622 | 0.001340 |
| add_cv_test.test | RUN | 0.202433 | 0.707513 | 1.421361 | 0.001278 | 0.001457 | 0.001416 |
| add_const_test.test | RUN | 0.204154 | 0.717654 | 1.394022 | 0.001382 | 0.001802 | 0.001300 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.079761 | 0.198187 | 0.227275 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.081213 | 0.201309 | 0.249252 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.079416 | 0.195433 | 0.220368 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.080928 | 0.197174 | 0.225519 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.084799 | 0.188932 | 0.232839 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.084392 | 0.197330 | 0.219495 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.081450 | 0.195915 | 0.229684 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.079395 | 0.189487 | 0.226700 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.078390 | 0.196040 | 0.230342 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.082444 | 0.198629 | 0.228204 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.077051 | 0.191045 | 0.224032 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.078087 | 0.197001 | 0.230490 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.075932 | 0.194188 | 0.227616 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.076003 | 0.200466 | 0.232920 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.075697 | 0.191930 | 0.223823 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.075917 | 0.198067 | 0.224904 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.075511 | 0.191863 | 0.227587 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.075846 | 0.201476 | 0.256239 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.075811 | 0.193203 | 0.258883 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.075949 | 0.193581 | 0.253881 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.076907 | 0.188125 | 0.243701 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.076458 | 0.190141 | 0.231662 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.121663 | 0.391551 | 0.606192 | 0.001452 | 0.001682 | 0.001700 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.118333 | 0.404463 | 0.619644 | 0.001636 | 0.001369 | 0.001318 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.123656 | 0.399766 | 0.604077 | 0.001254 | 0.001498 | 0.001346 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.125272 | 0.395509 | 0.593990 | 0.001201 | 0.001360 | 0.001151 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.078620 | 0.263895 | 0.360213 | 0.001193 | 0.001330 | 0.001079 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.015×† | 1.046×, 0.985× | 0.996× |
| clang | 1.041× | 1.027×, 1.055× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000866s | 0.000866s | 0.000863s | byte equality observed |
| add_cv_test.test | 10 | 0.000874s | 0.000864s | 0.000881s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000881s | 0.000902s | 0.000874s | byte equality observed |
| add_pointer_test.test | 10 | 0.000880s | 0.000899s | 0.000880s | byte equality observed |
| add_reference_test.test | 10 | 0.000890s | 0.000895s | 0.000862s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000891s | 0.000892s | 0.000899s | byte equality observed |
| add_volatile_test.test | 10 | 0.000864s | 0.000888s | 0.000864s | byte equality observed |
| aligned_storage_a2_test.test | 9 | 0.000954s | 0.000982s | 0.000974s | byte equality observed |
| aligned_storage_empy_test.test | 7 | 0.000874s | 0.000902s | 0.000867s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000950s | 0.000973s | 0.000971s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000860s | 0.000888s | 0.000873s | byte equality observed |
| alignment_of_test.test | 10 | 0.000876s | 0.000897s | 0.000873s | byte equality observed |
| common_type_2_test.test | 10 | 0.000891s | 0.000882s | 0.000879s | byte equality observed |
| common_type_3_test.test | 10 | 0.000867s | 0.000893s | 0.000868s | byte equality observed |
| common_type_4_test.test | 10 | 0.000855s | 0.000872s | 0.000882s | byte equality observed |
| common_type_5_test.test | 10 | 0.000868s | 0.000885s | 0.000877s | byte equality observed |
| common_type_6_test.test | 10 | 0.000874s | 0.000874s | 0.000874s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000868s | 0.000870s | 0.000877s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000874s | 0.000890s | 0.000856s | byte equality observed |
| common_type_test.test | 10 | 0.000878s | 0.000882s | 0.000864s | byte equality observed |
| conditional_test.test | 10 | 0.000868s | 0.000877s | 0.000892s | byte equality observed |
| conjunction_test.test | 10 | 0.000878s | 0.000865s | 0.000861s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000862s | 0.000895s | 0.000863s | byte equality observed |
| copy_cv_test.test | 10 | 0.000845s | 0.000862s | 0.000880s | byte equality observed |
| copy_reference_test.test | 10 | 0.000872s | 0.000886s | 0.000863s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000865s | 0.000895s | 0.000883s | byte equality observed |
| decay_test.test | 10 | 0.000887s | 0.000862s | 0.000876s | byte equality observed |
| detected_or_test.test | 10 | 0.000882s | 0.000859s | 0.000856s | byte equality observed |
| detected_test.test | 10 | 0.000871s | 0.000863s | 0.000888s | byte equality observed |
| disjunction_test.test | 10 | 0.000871s | 0.000884s | 0.000846s | byte equality observed |
| enable_if_test.test | 10 | 0.000848s | 0.000876s | 0.000883s | byte equality observed |
| extent_test.test | 10 | 0.000871s | 0.000870s | 0.000863s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000865s | 0.000885s | 0.000860s | byte equality observed |
| function_traits_test.test | 10 | 0.000877s | 0.000868s | 0.000872s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000873s | 0.000902s | 0.000869s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000895s | 0.000866s | 0.000872s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000887s | 0.000909s | 0.000859s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000869s | 0.000874s | 0.000881s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000871s | 0.000877s | 0.000883s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000874s | 0.000874s | 0.000874s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000876s | 0.000869s | 0.000898s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000873s | 0.000870s | 0.000891s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000874s | 0.000878s | 0.000882s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000856s | 0.000897s | 0.000907s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000877s | 0.000880s | 0.000870s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000861s | 0.000884s | 0.000879s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000878s | 0.000859s | 0.000885s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000871s | 0.000865s | 0.000890s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000876s | 0.000865s | 0.000873s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000867s | 0.000876s | 0.000894s | byte equality observed |
| has_complement_test.test | 10 | 0.000861s | 0.000880s | 0.000887s | byte equality observed |
| has_dereference_test.test | 10 | 0.000871s | 0.000859s | 0.000889s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000887s | 0.000889s | 0.000866s | byte equality observed |
| has_divides_test.test | 10 | 0.000861s | 0.000863s | 0.000896s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000874s | 0.000872s | 0.000883s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000872s | 0.000881s | 0.000869s | byte equality observed |
| has_greater_test.test | 10 | 0.000867s | 0.000885s | 0.000857s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000866s | 0.000884s | 0.000858s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000873s | 0.000874s | 0.000888s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000867s | 0.000864s | 0.000868s | byte equality observed |
| has_less_test.test | 10 | 0.000869s | 0.000888s | 0.000885s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000868s | 0.000892s | 0.000857s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000876s | 0.000871s | 0.000884s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000871s | 0.000864s | 0.000866s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000861s | 0.000894s | 0.000889s | byte equality observed |
| has_minus_test.test | 10 | 0.000892s | 0.000876s | 0.000863s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000883s | 0.000878s | 0.000880s | byte equality observed |
| has_modulus_test.test | 10 | 0.000867s | 0.000882s | 0.000881s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000883s | 0.000874s | 0.000864s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000879s | 0.000873s | 0.000879s | byte equality observed |
| has_negate_test.test | 10 | 0.000858s | 0.000857s | 0.000878s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000868s | 0.000880s | 0.000895s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000867s | 0.000874s | 0.000886s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000857s | 0.000875s | 0.000860s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000886s | 0.000915s | 0.000884s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000881s | 0.000878s | 0.000877s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000874s | 0.000888s | 0.000906s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000870s | 0.000887s | 0.000889s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000874s | 0.000872s | 0.000880s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000860s | 0.000887s | 0.000863s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000870s | 0.000906s | 0.000889s | byte equality observed |
| has_plus_test.test | 10 | 0.000869s | 0.000887s | 0.000883s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000869s | 0.000882s | 0.000869s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000875s | 0.000876s | 0.000874s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000865s | 0.000892s | 0.000877s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000881s | 0.000887s | 0.000856s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000859s | 0.000893s | 0.000874s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000867s | 0.000887s | 0.000852s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000862s | 0.000884s | 0.000879s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000858s | 0.000925s | 0.000889s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000874s | 0.000912s | 0.000877s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000861s | 0.000905s | 0.000860s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000885s | 0.000934s | 0.000875s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000866s | 0.000897s | 0.000849s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000863s | 0.000907s | 0.000888s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000861s | 0.000900s | 0.000868s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000915s | 0.000929s | 0.000944s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000896s | 0.000922s | 0.000917s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000914s | 0.000948s | 0.000972s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000854s | 0.000925s | 0.000858s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000866s | 0.000920s | 0.000877s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000855s | 0.000883s | 0.000869s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000858s | 0.000885s | 0.000866s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000860s | 0.000898s | 0.000872s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000876s | 0.000888s | 0.000888s | byte equality observed |
| integral_constant_test.test | 10 | 0.000420s | 0.000442s | 0.000874s | byte equality observed |
| is_abstract_test.test | 10 | 0.000880s | 0.000879s | 0.000885s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000863s | 0.000883s | 0.000862s | byte equality observed |
| is_array_test.test | 10 | 0.000844s | 0.000883s | 0.000871s | byte equality observed |
| is_assignable_test.test | 10 | 0.000872s | 0.000884s | 0.000881s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000865s | 0.000876s | 0.000876s | byte equality observed |
| is_base_of_test.test | 10 | 0.000863s | 0.000887s | 0.000886s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000884s | 0.000868s | 0.000877s | byte equality observed |
| is_class_test.test | 10 | 0.000858s | 0.000896s | 0.000887s | byte equality observed |
| is_complete_test.test | 10 | 0.000875s | 0.000903s | 0.000880s | byte equality observed |
| is_complex_test.test | 10 | 0.000850s | 0.000888s | 0.000887s | byte equality observed |
| is_compound_test.test | 10 | 0.000853s | 0.000884s | 0.000885s | byte equality observed |
| is_const_test.test | 10 | 0.000878s | 0.000885s | 0.000872s | byte equality observed |
| is_constructible_test.test | 10 | 0.000862s | 0.000891s | 0.000890s | byte equality observed |
| is_convertible_test.test | 10 | 0.000859s | 0.000878s | 0.000878s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000888s | 0.000897s | 0.000881s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000866s | 0.000900s | 0.000870s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000887s | 0.000882s | 0.000871s | byte equality observed |
| is_destructible_test.test | 10 | 0.000881s | 0.000886s | 0.000861s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000870s | 0.000908s | 0.000885s | byte equality observed |
| is_detected_test.test | 10 | 0.000872s | 0.000871s | 0.000876s | byte equality observed |
| is_empty_test.test | 10 | 0.000859s | 0.000913s | 0.000881s | byte equality observed |
| is_enum_test.test | 10 | 0.000872s | 0.000906s | 0.000899s | byte equality observed |
| is_final_test.test | 10 | 0.000865s | 0.000930s | 0.000887s | byte equality observed |
| is_float_test.test | 10 | 0.000871s | 0.000903s | 0.000889s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000858s | 0.000910s | 0.000889s | byte equality observed |
| is_function_test.test | 10 | 0.000864s | 0.000879s | 0.000886s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000880s | 0.000905s | 0.000872s | byte equality observed |
| is_integral_test.test | 10 | 0.000874s | 0.000930s | 0.000893s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000870s | 0.000888s | 0.000877s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000870s | 0.000913s | 0.000890s | byte equality observed |
| is_member_func_test.test | 10 | 0.000889s | 0.000894s | 0.000878s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000871s | 0.000897s | 0.000888s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000865s | 0.000875s | 0.000893s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000875s | 0.000906s | 0.000897s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000873s | 0.000894s | 0.000907s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000875s | 0.000909s | 0.000878s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000883s | 0.000894s | 0.000906s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000873s | 0.000891s | 0.000896s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000873s | 0.000874s | 0.000898s | byte equality observed |
| is_object_test.test | 10 | 0.000856s | 0.000907s | 0.000882s | byte equality observed |
| is_pod_test.test | 10 | 0.000869s | 0.000869s | 0.000875s | byte equality observed |
| is_pointer_test.test | 10 | 0.000873s | 0.000910s | 0.000876s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000875s | 0.000883s | 0.000874s | byte equality observed |
| is_reference_test.test | 10 | 0.000874s | 0.000898s | 0.000879s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000871s | 0.000908s | 0.000869s | byte equality observed |
| is_same_test.test | 10 | 0.000879s | 0.000885s | 0.000884s | byte equality observed |
| is_scalar_test.test | 10 | 0.000865s | 0.000889s | 0.000879s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000882s | 0.000902s | 0.000873s | byte equality observed |
| is_signed_test.test | 10 | 0.000858s | 0.000905s | 0.000877s | byte equality observed |
| is_stateless_test.test | 10 | 0.000885s | 0.000891s | 0.000871s | byte equality observed |
| is_swappable_test.test | 10 | 0.000877s | 0.000902s | 0.000881s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000900s | 0.000921s | 0.000913s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000880s | 0.000902s | 0.000885s | byte equality observed |
| is_union_test.test | 10 | 0.000875s | 0.000893s | 0.000870s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000859s | 0.000893s | 0.000862s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000876s | 0.000891s | 0.000875s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000850s | 0.000889s | 0.000897s | byte equality observed |
| is_void_test.test | 10 | 0.000868s | 0.000892s | 0.000892s | byte equality observed |
| is_volatile_test.test | 10 | 0.000894s | 0.000915s | 0.000880s | byte equality observed |
| make_signed_test.test | 10 | 0.000869s | 0.000898s | 0.000892s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000898s | 0.000906s | 0.000867s | byte equality observed |
| make_void_test.test | 10 | 0.000901s | 0.000878s | 0.000878s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000427s | 0.000438s | 0.000873s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000447s | 0.000431s | 0.000849s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000431s | 0.000425s | 0.000866s | byte equality observed |
| negation_test.test | 10 | 0.000906s | 0.000912s | 0.000896s | byte equality observed |
| promote_basic_test.test | 10 | 0.000428s | 0.000426s | 0.000865s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000423s | 0.000433s | 0.000898s | byte equality observed |
| promote_enum_test.test | 10 | 0.000428s | 0.000441s | 0.000872s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000415s | 0.000439s | 0.000863s | byte equality observed |
| rank_test.test | 10 | 0.000869s | 0.000925s | 0.000900s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000872s | 0.000901s | 0.000907s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000868s | 0.000904s | 0.000896s | byte equality observed |
| remove_const_test.test | 10 | 0.000883s | 0.000886s | 0.000866s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000877s | 0.000886s | 0.000864s | byte equality observed |
| remove_cv_test.test | 10 | 0.000875s | 0.000898s | 0.000873s | byte equality observed |
| remove_extent_test.test | 10 | 0.000855s | 0.000891s | 0.000868s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000871s | 0.000877s | 0.000930s | byte equality observed |
| remove_reference_test.test | 10 | 0.000856s | 0.000897s | 0.000930s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000861s | 0.000900s | 0.000936s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000849s | 0.000879s | 0.000951s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000870s | 0.000906s | 0.000936s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000862s | 0.000886s | 0.000911s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000862s | 0.000889s | 0.000877s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000872s | 0.000895s | 0.000889s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000860s | 0.000887s | 0.000868s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000878s | 0.000881s | 0.000897s | byte equality observed |
| type_identity_test.test | 10 | 0.000874s | 0.000922s | 0.000885s | byte equality observed |
| type_traits_test.test | 10 | 0.000422s | 0.000442s | 0.000889s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000973s | 0.001012s | 0.000965s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
