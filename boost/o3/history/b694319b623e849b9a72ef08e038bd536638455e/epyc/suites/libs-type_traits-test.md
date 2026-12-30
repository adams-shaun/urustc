# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.170450 | 0.432379 | 0.614177 | 0.002502 | 0.002074 | 0.002574 |
| type_traits_test.test | RUN | 0.230235 | 0.445568 | 0.617094 | 0.000781 | 0.000788 | 0.001505 |
| type_identity_test.test | RUN | 0.451966 | 1.481489 | 3.419302 | 0.002153 | 0.002547 | 0.002088 |
| tricky_rvalue_test.test | RUN | 0.153596 | 0.338993 | 0.474747 | 0.002472 | 0.002315 | 0.002035 |
| tricky_partial_spec_test.test | RUN | 0.179975 | 0.493442 | 0.809629 | 0.002298 | 0.002318 | 0.002124 |
| tricky_is_enum_test.test | RUN | 0.147717 | 0.331309 | 0.446627 | 0.002082 | 0.002314 | 0.002249 |
| tricky_incomplete_type_test.test | RUN | 0.238619 | 0.505488 | 0.751318 | 0.002168 | 0.002196 | 0.002058 |
| tricky_function_type_test.test | RUN | 0.194371 | 0.507609 | 0.868521 | 0.002198 | 0.002460 | 0.001962 |
| tricky_add_pointer_test.test | RUN | 0.308476 | 0.894655 | 1.883208 | 0.002253 | 0.002486 | 0.002248 |
| tricky_abstract_type_test.test | RUN | 0.147565 | 0.351299 | 0.455337 | 0.002256 | 0.002232 | 0.001716 |
| remove_volatile_test.test | RUN | 0.401051 | 1.292346 | 3.099132 | 0.002253 | 0.002503 | 0.002080 |
| remove_reference_test.test | RUN | 0.411466 | 1.370939 | 3.201018 | 0.002246 | 0.002284 | 0.002256 |
| remove_pointer_test.test | RUN | 0.407875 | 1.414267 | 3.379681 | 0.002237 | 0.002690 | 0.002134 |
| remove_extent_test.test | RUN | 0.427302 | 1.337099 | 3.169511 | 0.002170 | 0.002416 | 0.002002 |
| remove_cv_test.test | RUN | 0.421845 | 1.377040 | 3.303504 | 0.002501 | 0.002427 | 0.002478 |
| remove_cv_ref_test.test | RUN | 0.853654 | 3.241656 | 7.870471 | 0.001844 | 0.001551 | 0.002198 |
| remove_const_test.test | RUN | 0.407055 | 1.277590 | 3.123030 | 0.002332 | 0.002336 | 0.002244 |
| remove_bounds_test.test | RUN | 0.422938 | 1.304493 | 3.323449 | 0.002547 | 0.002580 | 0.002127 |
| remove_all_extents_test.test | RUN | 0.430202 | 1.366710 | 3.155524 | 0.002365 | 0.001992 | 0.001732 |
| rank_test.test | RUN | 0.159924 | 0.350080 | 0.467389 | 0.002062 | 0.002368 | 0.002209 |
| promote_mpl_test.test | RUN | 0.118134 | 0.292238 | 0.339006 | 0.000765 | 0.000955 | 0.002056 |
| promote_enum_test.test | RUN | 0.026807 | 0.072021 | 0.091720 | 0.000865 | 0.000960 | 0.001820 |
| promote_enum_msvc_bug_test.test | RUN | 0.027158 | 0.065085 | 0.076062 | 0.000798 | 0.001033 | 0.002135 |
| promote_basic_test.test | RUN | 0.030602 | 0.083555 | 0.091277 | 0.001058 | 0.000797 | 0.002009 |
| negation_test.test | RUN | 0.147567 | 0.304417 | 0.451380 | 0.002118 | 0.001709 | 0.001664 |
| mpl_interop_test3.test | RUN | 0.111370 | 0.266048 | 0.318556 | 0.000896 | 0.000874 | 0.001538 |
| mpl_interop_test2.test | RUN | 0.042081 | 0.086379 | 0.089461 | 0.000844 | 0.000812 | 0.001782 |
| mpl_interop_test1.test | RUN | 0.022546 | 0.060027 | 0.060525 | 0.000831 | 0.000957 | 0.002038 |
| make_void_test.test | RUN | 0.154318 | 0.329352 | 0.469233 | 0.002185 | 0.002556 | 0.002095 |
| make_unsigned_test.test | RUN | 0.183014 | 0.418523 | 0.618218 | 0.001907 | 0.002260 | 0.002314 |
| make_signed_test.test | RUN | 0.183805 | 0.417440 | 0.674947 | 0.001788 | 0.001627 | 0.001579 |
| is_volatile_test.test | RUN | 0.159773 | 0.371190 | 0.541540 | 0.001670 | 0.002312 | 0.002020 |
| is_void_test.test | RUN | 0.155688 | 0.344875 | 0.499301 | 0.002235 | 0.001930 | 0.002427 |
| is_virtual_base_of_test.test | RUN | 0.181726 | 0.427316 | 0.710307 | 0.002055 | 0.002104 | 0.001582 |
| is_unsigned_test.test | RUN | 0.165502 | 0.341710 | 0.463459 | 0.001624 | 0.001786 | 0.001938 |
| is_unscoped_enum_test.test | RUN | 0.158112 | 0.287258 | 0.443518 | 0.002063 | 0.001892 | 0.002299 |
| is_union_test.test | RUN | 0.169296 | 0.407457 | 0.578285 | 0.002330 | 0.002039 | 0.001936 |
| is_unbounded_array_test.test | RUN | 0.155715 | 0.337599 | 0.511608 | 0.001850 | 0.002252 | 0.002252 |
| is_trivially_copyable_test.test | RUN | 0.247888 | 0.733080 | 1.332548 | 0.002030 | 0.002733 | 0.002166 |
| is_swappable_test.test | RUN | 0.203132 | 0.543464 | 0.878509 | 0.002074 | 0.002306 | 0.001840 |
| is_stateless_test.test | RUN | 0.244357 | 0.609965 | 1.091275 | 0.001885 | 0.002342 | 0.002362 |
| is_signed_test.test | RUN | 0.164857 | 0.342451 | 0.492663 | 0.002138 | 0.002037 | 0.002044 |
| is_scoped_enum_test.test | RUN | 0.166001 | 0.320740 | 0.429726 | 0.001766 | 0.001629 | 0.002192 |
| is_scalar_test.test | RUN | 0.204107 | 0.584901 | 0.951539 | 0.001974 | 0.002017 | 0.001504 |
| is_same_test.test | RUN | 0.153165 | 0.357150 | 0.432275 | 0.002157 | 0.002128 | 0.002334 |
| is_rvalue_reference_test.test | RUN | 0.162303 | 0.366483 | 0.594138 | 0.002101 | 0.002426 | 0.001869 |
| is_reference_test.test | RUN | 0.163884 | 0.383529 | 0.590048 | 0.001910 | 0.001758 | 0.002443 |
| is_polymorphic_test.test | RUN | 0.169758 | 0.406329 | 0.611088 | 0.002050 | 0.002154 | 0.002110 |
| is_pointer_test.test | RUN | 0.169862 | 0.392573 | 0.629977 | 0.002164 | 0.002326 | 0.001729 |
| is_pod_test.test | RUN | 0.218365 | 0.661787 | 1.149794 | 0.001904 | 0.002534 | 0.002386 |
| is_object_test.test | RUN | 0.156651 | 0.334900 | 0.494339 | 0.002154 | 0.002540 | 0.002040 |
| is_nothrow_swappable_test.test | RUN | 0.225150 | 0.618362 | 1.038119 | 0.002166 | 0.002202 | 0.002074 |
| is_nothrow_move_constructible_test.test | RUN | 0.223753 | 0.655547 | 1.136486 | 0.002446 | 0.001894 | 0.002253 |
| is_nothrow_move_assignable_test.test | RUN | 0.227916 | 0.623142 | 1.147033 | 0.002054 | 0.002250 | 0.001968 |
| is_noncopyable_test.test | RUN | 0.162520 | 0.331928 | 0.437511 | 0.002563 | 0.002144 | 0.002122 |
| is_member_pointer_test.test | RUN | 0.173847 | 0.345261 | 0.487959 | 0.001974 | 0.002354 | 0.002304 |
| is_member_obj_test.test | RUN | 0.159461 | 0.356557 | 0.479890 | 0.002196 | 0.001795 | 0.002155 |
| is_member_func_test.test | RUN | 0.162412 | 0.374574 | 0.562067 | 0.002206 | 0.002282 | 0.002060 |
| is_lvalue_reference_test.test | RUN | 0.166882 | 0.397647 | 0.614938 | 0.002017 | 0.002022 | 0.001858 |
| is_list_constructible_test.test | RUN | 0.191544 | 0.454440 | 0.592298 | 0.002179 | 0.001988 | 0.002152 |
| is_integral_test.test | RUN | 0.196204 | 0.556361 | 0.890893 | 0.002130 | 0.001780 | 0.002020 |
| is_fundamental_test.test | RUN | 0.201963 | 0.572394 | 0.935154 | 0.002028 | 0.002234 | 0.001966 |
| is_function_test.test | RUN | 0.163476 | 0.365965 | 0.541361 | 0.002116 | 0.001605 | 0.001411 |
| is_floating_point_test.test | RUN | 0.168293 | 0.404643 | 0.638849 | 0.002098 | 0.001833 | 0.001946 |
| is_float_test.test | RUN | 0.165268 | 0.397397 | 0.640638 | 0.002366 | 0.002116 | 0.002102 |
| is_final_test.test | RUN | 0.164800 | 0.393969 | 0.646239 | 0.002140 | 0.002231 | 0.001602 |
| is_enum_test.test | RUN | 0.151808 | 0.342954 | 0.499528 | 0.001914 | 0.001984 | 0.002129 |
| is_empty_test.test | RUN | 0.165095 | 0.364257 | 0.564423 | 0.002542 | 0.002380 | 0.002178 |
| is_detected_test.test | RUN | 0.149302 | 0.316923 | 0.451484 | 0.001868 | 0.002158 | 0.001988 |
| is_detected_exact_test.test | RUN | 0.154068 | 0.316822 | 0.439954 | 0.002228 | 0.001664 | 0.001996 |
| is_destructible_test.test | RUN | 0.215615 | 0.615316 | 1.074116 | 0.002262 | 0.002664 | 0.002096 |
| is_default_constr_test.test | RUN | 0.215293 | 0.664155 | 1.108393 | 0.002238 | 0.002380 | 0.002300 |
| is_copy_constructible_test.test | RUN | 0.232070 | 0.682367 | 1.139599 | 0.002381 | 0.002182 | 0.002112 |
| is_copy_assignable_test.test | RUN | 0.235656 | 0.664629 | 1.172124 | 0.002214 | 0.002036 | 0.002248 |
| is_convertible_test.test | RUN | 0.225478 | 0.580946 | 0.944732 | 0.001976 | 0.002551 | 0.002210 |
| is_constructible_test.test | RUN | 0.182184 | 0.433107 | 0.644306 | 0.002136 | 0.002193 | 0.002242 |
| is_const_test.test | RUN | 0.165002 | 0.356522 | 0.490588 | 0.002245 | 0.001874 | 0.001788 |
| is_compound_test.test | RUN | 0.153983 | 0.327125 | 0.428474 | 0.001602 | 0.002065 | 0.002190 |
| is_complex_test.test | RUN | 0.203083 | 0.424164 | 0.626961 | 0.002394 | 0.002481 | 0.001848 |
| is_complete_test.test | RUN | 0.181485 | 0.434417 | 0.666522 | 0.002086 | 0.001853 | 0.002076 |
| is_class_test.test | RUN | 0.169058 | 0.379258 | 0.560524 | 0.001533 | 0.001990 | 0.001654 |
| is_bounded_array_test.test | RUN | 0.162831 | 0.344373 | 0.497187 | 0.002307 | 0.002246 | 0.002041 |
| is_base_of_test.test | RUN | 0.166003 | 0.365792 | 0.553170 | 0.002241 | 0.002453 | 0.001991 |
| is_base_and_derived_test.test | RUN | 0.164132 | 0.366770 | 0.548562 | 0.001982 | 0.001990 | 0.001912 |
| is_assignable_test.test | RUN | 0.198930 | 0.521678 | 0.872808 | 0.001861 | 0.002270 | 0.002514 |
| is_array_test.test | RUN | 0.160038 | 0.357829 | 0.523086 | 0.001780 | 0.002198 | 0.002204 |
| is_arithmetic_test.test | RUN | 0.205810 | 0.524400 | 0.919558 | 0.002146 | 0.002336 | 0.002308 |
| is_abstract_test.test | RUN | 0.352447 | 1.558894 | 3.108978 | 0.002460 | 0.002020 | 0.002108 |
| integral_constant_test.test | RUN | 0.024543 | 0.054888 | 0.070566 | 0.001072 | 0.000979 | 0.002172 |
| has_virtual_destructor_test.test | RUN | 0.176885 | 0.449331 | 0.650798 | 0.002236 | 0.002604 | 0.002222 |
| has_unary_plus_test.test | RUN | 0.337321 | 1.605732 | 2.422265 | 0.002099 | 0.002204 | 0.002374 |
| has_unary_minus_test.test | RUN | 0.322227 | 1.583146 | 2.303774 | 0.002527 | 0.002200 | 0.002402 |
| has_trivial_move_constructor_test.test | RUN | 0.228825 | 0.647440 | 1.179772 | 0.002053 | 0.002036 | 0.002440 |
| has_trivial_move_assign_test.test | RUN | 0.221991 | 0.625557 | 1.154719 | 0.002470 | 0.001980 | 0.002412 |
| has_trivial_destructor_test.test | RUN | 0.212202 | 0.625020 | 1.151247 | 0.002917 | 0.002294 | 0.002100 |
| has_trivial_copy_test.test | RUN | 0.234295 | 0.651708 | 1.221558 | 0.002352 | 0.002739 | 0.002254 |
| has_trivial_constr_test.test | RUN | 0.239647 | 0.702131 | 1.209018 | 0.002590 | 0.002178 | 0.002456 |
| has_trivial_assign_test.test | RUN | 0.224809 | 0.676413 | 1.167722 | 0.002581 | 0.002674 | 0.002598 |
| has_right_shift_test.test | RUN | 0.372089 | 1.305045 | 2.587457 | 0.002302 | 0.002015 | 0.002352 |
| has_right_shift_assign_test.test | RUN | 0.352680 | 1.219140 | 2.371954 | 0.002126 | 0.002124 | 0.001934 |
| has_prefix_classes3_test.test | RUN | 0.255335 | 0.729708 | 1.297186 | 0.001934 | 0.002464 | 0.002457 |
| has_prefix_classes2_test.test | RUN | 0.247528 | 0.692637 | 1.272652 | 0.002436 | 0.002146 | 0.002710 |
| has_prefix_classes1_test.test | RUN | 0.247320 | 0.726720 | 1.178629 | 0.002461 | 0.002332 | 0.002365 |
| has_prefix_classes0_test.test | RUN | 0.245933 | 0.726917 | 1.278676 | 0.002184 | 0.002128 | 0.002609 |
| has_pre_increment_test.test | RUN | 0.338689 | 1.628183 | 2.454258 | 0.002394 | 0.002250 | 0.001708 |
| has_pre_decrement_test.test | RUN | 0.341333 | 1.640482 | 2.331287 | 0.002726 | 0.001884 | 0.002294 |
| has_postfix_classes3_test.test | RUN | 0.239427 | 0.711298 | 1.310581 | 0.002202 | 0.002197 | 0.002376 |
| has_postfix_classes2_test.test | RUN | 0.244766 | 0.701368 | 1.173940 | 0.002151 | 0.002136 | 0.002246 |
| has_postfix_classes1_test.test | RUN | 0.244709 | 0.694324 | 1.195652 | 0.002399 | 0.002298 | 0.002349 |
| has_postfix_classes0_test.test | RUN | 0.237415 | 0.681774 | 1.166343 | 0.002348 | 0.002110 | 0.002374 |
| has_post_increment_test.test | RUN | 0.335957 | 1.724085 | 2.350973 | 0.002291 | 0.001956 | 0.002619 |
| has_post_decrement_test.test | RUN | 0.332974 | 1.687207 | 2.348955 | 0.002331 | 0.001958 | 0.002278 |
| has_plus_test.test | RUN | 0.341966 | 1.246839 | 2.368994 | 0.002290 | 0.002077 | 0.002139 |
| has_plus_assign_test.test | RUN | 0.345231 | 1.243710 | 2.384417 | 0.002248 | 0.001938 | 0.001968 |
| has_operator_new_test.test | RUN | 0.233313 | 0.646862 | 1.082899 | 0.002040 | 0.002309 | 0.002206 |
| has_nothrow_destructor_test.test | RUN | 0.235445 | 0.710995 | 1.190541 | 0.002022 | 0.002353 | 0.002240 |
| has_nothrow_copy_test.test | RUN | 0.225439 | 0.685990 | 1.093811 | 0.002341 | 0.002321 | 0.002078 |
| has_nothrow_constr_test.test | RUN | 0.218116 | 0.664657 | 1.051838 | 0.002360 | 0.002050 | 0.002334 |
| has_nothrow_assign_test.test | RUN | 0.205623 | 0.704666 | 1.039508 | 0.002700 | 0.002468 | 0.002004 |
| has_not_equal_to_test.test | RUN | 0.331961 | 1.629327 | 2.362426 | 0.002362 | 0.002282 | 0.002128 |
| has_negate_test.test | RUN | 0.320271 | 1.227013 | 2.269181 | 0.002452 | 0.002313 | 0.002176 |
| has_multiplies_test.test | RUN | 0.334943 | 1.254563 | 2.314514 | 0.002368 | 0.001882 | 0.001973 |
| has_multiplies_assign_test.test | RUN | 0.329245 | 1.257373 | 2.290885 | 0.001953 | 0.002390 | 0.002040 |
| has_modulus_test.test | RUN | 0.325875 | 1.235384 | 2.328234 | 0.002272 | 0.002524 | 0.002130 |
| has_modulus_assign_test.test | RUN | 0.335931 | 1.265024 | 2.366659 | 0.002230 | 0.002233 | 0.002089 |
| has_minus_test.test | RUN | 0.346775 | 1.250483 | 2.306111 | 0.002406 | 0.002441 | 0.002373 |
| has_minus_assign_test.test | RUN | 0.344677 | 1.198990 | 2.352339 | 0.002440 | 0.002346 | 0.001817 |
| has_logical_or_test.test | RUN | 0.340787 | 1.284550 | 2.328119 | 0.002236 | 0.002374 | 0.002337 |
| has_logical_not_test.test | RUN | 0.321375 | 1.234301 | 2.286018 | 0.002331 | 0.002316 | 0.001872 |
| has_logical_and_test.test | RUN | 0.314259 | 1.277380 | 2.244515 | 0.002566 | 0.002372 | 0.002167 |
| has_less_test.test | RUN | 0.327025 | 1.629531 | 2.453628 | 0.002329 | 0.002378 | 0.002154 |
| has_less_equal_test.test | RUN | 0.337191 | 1.603139 | 2.315847 | 0.002128 | 0.002158 | 0.002038 |
| has_left_shift_test.test | RUN | 0.358535 | 1.484272 | 2.865788 | 0.002330 | 0.001960 | 0.001541 |
| has_left_shift_assign_test.test | RUN | 0.322259 | 1.249319 | 2.315663 | 0.001924 | 0.002214 | 0.001850 |
| has_greater_test.test | RUN | 0.324662 | 1.657179 | 2.262175 | 0.002319 | 0.002448 | 0.001594 |
| has_greater_equal_test.test | RUN | 0.336488 | 1.755484 | 2.354384 | 0.002428 | 0.002182 | 0.002235 |
| has_equal_to_test.test | RUN | 0.340419 | 1.747662 | 2.286749 | 0.002487 | 0.001838 | 0.002441 |
| has_divides_test.test | RUN | 0.343208 | 1.259809 | 2.383970 | 0.002196 | 0.002457 | 0.002150 |
| has_divides_assign_test.test | RUN | 0.320706 | 1.310602 | 2.384604 | 0.002650 | 0.002156 | 0.002131 |
| has_dereference_test.test | RUN | 0.330073 | 1.246002 | 2.158377 | 0.002228 | 0.002394 | 0.002370 |
| has_complement_test.test | RUN | 0.322656 | 1.598846 | 2.312314 | 0.002120 | 0.002398 | 0.002006 |
| has_bit_xor_test.test | RUN | 0.320570 | 1.245576 | 2.285255 | 0.002316 | 0.002234 | 0.001784 |
| has_bit_xor_assign_test.test | RUN | 0.332413 | 1.242315 | 2.333975 | 0.002388 | 0.002330 | 0.001659 |
| has_bit_or_test.test | RUN | 0.328947 | 1.188343 | 2.333438 | 0.002410 | 0.002373 | 0.002069 |
| has_bit_or_assign_test.test | RUN | 0.326333 | 1.257755 | 2.292295 | 0.002413 | 0.002124 | 0.002044 |
| has_bit_and_test.test | RUN | 0.324439 | 1.242078 | 2.349005 | 0.002281 | 0.002388 | 0.002430 |
| has_bit_and_assign_test.test | RUN | 0.332523 | 1.231924 | 2.376156 | 0.002286 | 0.002540 | 0.001899 |
| has_binary_classes9_test.test | RUN | 0.370530 | 1.372688 | 2.477455 | 0.002218 | 0.002386 | 0.002264 |
| has_binary_classes8_test.test | RUN | 0.353977 | 1.495240 | 2.566806 | 0.002502 | 0.002195 | 0.001684 |
| has_binary_classes7_test.test | RUN | 0.357692 | 1.471267 | 2.553477 | 0.001942 | 0.002274 | 0.001673 |
| has_binary_classes6_test.test | RUN | 0.343622 | 1.444491 | 2.515739 | 0.002389 | 0.002620 | 0.002026 |
| has_binary_classes5_test.test | RUN | 0.371527 | 1.392605 | 2.547155 | 0.002396 | 0.002418 | 0.001748 |
| has_binary_classes4_test.test | RUN | 0.356770 | 1.463022 | 2.575382 | 0.002136 | 0.002386 | 0.002103 |
| has_binary_classes3_test.test | RUN | 0.363860 | 1.436205 | 2.519525 | 0.001924 | 0.002401 | 0.002116 |
| has_binary_classes2_test.test | RUN | 0.362518 | 1.482980 | 2.551831 | 0.002546 | 0.002502 | 0.001653 |
| has_binary_classes1_test.test | RUN | 0.364423 | 1.393199 | 2.601860 | 0.002362 | 0.001901 | 0.001647 |
| has_binary_classes0_test.test | RUN | 0.366795 | 1.487437 | 2.581116 | 0.001717 | 0.002088 | 0.002089 |
| function_traits_test.test | RUN | 0.163313 | 0.342558 | 0.556227 | 0.002447 | 0.002379 | 0.001792 |
| floating_point_promotion_test.test | RUN | 0.160860 | 0.361807 | 0.517235 | 0.002422 | 0.002476 | 0.002006 |
| extent_test.test | RUN | 0.161278 | 0.369684 | 0.549053 | 0.002475 | 0.002392 | 0.002125 |
| enable_if_test.test | RUN | 0.154378 | 0.319272 | 0.436112 | 0.002084 | 0.001977 | 0.002415 |
| disjunction_test.test | RUN | 0.146293 | 0.332243 | 0.459861 | 0.002367 | 0.002478 | 0.002032 |
| detected_test.test | RUN | 0.146015 | 0.308731 | 0.438310 | 0.002086 | 0.002344 | 0.001938 |
| detected_or_test.test | RUN | 0.156634 | 0.325503 | 0.464121 | 0.002488 | 0.001800 | 0.001938 |
| decay_test.test | RUN | 0.403580 | 1.243509 | 2.726387 | 0.002460 | 0.002341 | 0.001597 |
| cxx14_aliases_test.test | RUN | 0.259929 | 0.499535 | 0.684567 | 0.001964 | 0.002278 | 0.001984 |
| copy_reference_test.test | RUN | 0.152378 | 0.327857 | 0.460264 | 0.002308 | 0.002344 | 0.002112 |
| copy_cv_test.test | RUN | 0.151670 | 0.351601 | 0.496965 | 0.002535 | 0.002179 | 0.001822 |
| copy_cv_ref_test.test | RUN | 0.227361 | 0.583520 | 1.150366 | 0.002086 | 0.002390 | 0.001863 |
| conjunction_test.test | RUN | 0.157329 | 0.341469 | 0.450934 | 0.002233 | 0.002035 | 0.001850 |
| conditional_test.test | RUN | 0.153900 | 0.308529 | 0.432467 | 0.002052 | 0.001934 | 0.001696 |
| common_type_test.test | RUN | 0.214276 | 0.502482 | 0.836784 | 0.002334 | 0.002075 | 0.001967 |
| common_type_sfinae_test.test | RUN | 0.146015 | 0.310818 | 0.429662 | 0.002104 | 0.002065 | 0.001990 |
| common_type_sfinae2_test.test | RUN | 0.154901 | 0.311704 | 0.439674 | 0.001610 | 0.001736 | 0.001582 |
| common_type_6_test.test | RUN | 0.156066 | 0.325244 | 0.430887 | 0.002241 | 0.002170 | 0.001732 |
| common_type_5_test.test | RUN | 0.157734 | 0.318368 | 0.457250 | 0.002523 | 0.002185 | 0.002148 |
| common_type_4_test.test | RUN | 0.176878 | 0.345199 | 0.519369 | 0.002436 | 0.001926 | 0.001757 |
| common_type_3_test.test | RUN | 0.153265 | 0.296025 | 0.393882 | 0.002000 | 0.002020 | 0.002326 |
| common_type_2_test.test | RUN | 0.212190 | 0.485212 | 0.851692 | 0.002056 | 0.002452 | 0.002069 |
| alignment_of_test.test | RUN | 0.167279 | 0.399152 | 0.545427 | 0.002720 | 0.002263 | 0.001910 |
| alignment_of_a2_test.test | RUN | 0.169622 | 0.381670 | 0.536768 | 0.002162 | 0.002298 | 0.002046 |
| aligned_storage_test.test | RUN | 0.169813 | 0.392041 | 0.465659 | 0.002546 | 0.001998 | 0.002306 |
| aligned_storage_empy_test.test | RUN | 0.193546 | 0.436995 | 0.658723 | 0.002467 | 0.002522 | 0.002144 |
| aligned_storage_a2_test.test | RUN | 0.167986 | 0.374796 | 0.494776 | 0.002566 | 0.002572 | 0.001695 |
| add_volatile_test.test | RUN | 0.366064 | 1.107068 | 2.669132 | 0.002282 | 0.002148 | 0.002354 |
| add_rvalue_reference_test.test | RUN | 0.407867 | 1.237861 | 3.050651 | 0.002117 | 0.002259 | 0.002227 |
| add_reference_test.test | RUN | 0.388843 | 1.234115 | 3.053665 | 0.002048 | 0.002369 | 0.002294 |
| add_pointer_test.test | RUN | 0.254712 | 0.696425 | 1.557601 | 0.002222 | 0.001866 | 0.002195 |
| add_lvalue_reference_test.test | RUN | 0.402918 | 1.224625 | 3.104751 | 0.002370 | 0.002118 | 0.001888 |
| add_cv_test.test | RUN | 0.386649 | 1.143949 | 2.842040 | 0.002238 | 0.002458 | 0.001937 |
| add_const_test.test | RUN | 0.385737 | 1.180197 | 2.952648 | 0.002132 | 0.002104 | 0.001845 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.154274 | 0.309875 | 0.438049 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.147307 | 0.309086 | 0.445134 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.144848 | 0.309661 | 0.433295 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.147592 | 0.301251 | 0.426919 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.150049 | 0.299913 | 0.410597 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.149320 | 0.292499 | 0.417740 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.152139 | 0.298168 | 0.383770 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.147204 | 0.296185 | 0.389972 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.142891 | 0.297944 | 0.402578 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.140407 | 0.307435 | 0.407356 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.143433 | 0.307073 | 0.395048 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.145477 | 0.299420 | 0.414438 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.142188 | 0.298465 | 0.426342 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.138211 | 0.298689 | 0.428586 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.142851 | 0.295680 | 0.397781 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.149335 | 0.297331 | 0.403135 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.146298 | 0.290891 | 0.412949 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.146745 | 0.301701 | 0.424373 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.152798 | 0.307696 | 0.414752 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.149554 | 0.298418 | 0.418018 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.142298 | 0.294730 | 0.417931 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.141183 | 0.298819 | 0.416994 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.227800 | 0.663840 | 1.167597 | 0.002330 | 0.002548 | 0.002230 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.218560 | 0.668026 | 1.122655 | 0.002057 | 0.002358 | 0.002161 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.224190 | 0.668905 | 1.171050 | 0.002120 | 0.001683 | 0.002279 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.220583 | 0.642827 | 1.159929 | 0.002070 | 0.001724 | 0.001670 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.174701 | 0.463806 | 0.662443 | 0.001988 | 0.001654 | 0.001662 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 1.002×, 0.976× | 1.003× |
| clang | 1.028× | 1.044×, 1.013× | 0.981× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001306s | 0.001300s | 0.001277s | byte equality observed |
| add_cv_test.test | 10 | 0.001271s | 0.001275s | 0.001266s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001307s | 0.001295s | 0.001284s | byte equality observed |
| add_pointer_test.test | 10 | 0.001283s | 0.001264s | 0.001266s | byte equality observed |
| add_reference_test.test | 10 | 0.001290s | 0.001309s | 0.001280s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001290s | 0.001278s | 0.001300s | byte equality observed |
| add_volatile_test.test | 10 | 0.001282s | 0.001273s | 0.001301s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001419s | 0.001419s | 0.001490s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001285s | 0.001288s | 0.001317s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001453s | 0.001365s | 0.001461s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001285s | 0.001257s | 0.001350s | byte equality observed |
| alignment_of_test.test | 10 | 0.001288s | 0.001276s | 0.001335s | byte equality observed |
| common_type_2_test.test | 10 | 0.001268s | 0.001269s | 0.001346s | byte equality observed |
| common_type_3_test.test | 10 | 0.001273s | 0.001230s | 0.001332s | byte equality observed |
| common_type_4_test.test | 10 | 0.001243s | 0.001261s | 0.001352s | byte equality observed |
| common_type_5_test.test | 10 | 0.001257s | 0.001271s | 0.001316s | byte equality observed |
| common_type_6_test.test | 10 | 0.001240s | 0.001238s | 0.001367s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001234s | 0.001273s | 0.001389s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001243s | 0.001246s | 0.001376s | byte equality observed |
| common_type_test.test | 10 | 0.001290s | 0.001217s | 0.001377s | byte equality observed |
| conditional_test.test | 10 | 0.001279s | 0.001240s | 0.001365s | byte equality observed |
| conjunction_test.test | 10 | 0.001279s | 0.001272s | 0.001393s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001291s | 0.001233s | 0.001415s | byte equality observed |
| copy_cv_test.test | 10 | 0.001270s | 0.001229s | 0.001390s | byte equality observed |
| copy_reference_test.test | 10 | 0.001288s | 0.001252s | 0.001371s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001291s | 0.001273s | 0.001377s | byte equality observed |
| decay_test.test | 10 | 0.001317s | 0.001274s | 0.001370s | byte equality observed |
| detected_or_test.test | 10 | 0.001288s | 0.001276s | 0.001396s | byte equality observed |
| detected_test.test | 10 | 0.001305s | 0.001289s | 0.001375s | byte equality observed |
| disjunction_test.test | 10 | 0.001258s | 0.001266s | 0.001351s | byte equality observed |
| enable_if_test.test | 10 | 0.001301s | 0.001280s | 0.001313s | byte equality observed |
| extent_test.test | 10 | 0.001275s | 0.001276s | 0.001319s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001262s | 0.001249s | 0.001340s | byte equality observed |
| function_traits_test.test | 9 | 0.001275s | 0.001310s | 0.001319s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001279s | 0.001308s | 0.001325s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001285s | 0.001273s | 0.001312s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001295s | 0.001266s | 0.001302s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001261s | 0.001270s | 0.001290s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001264s | 0.001265s | 0.001296s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001292s | 0.001272s | 0.001293s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001276s | 0.001255s | 0.001305s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001284s | 0.001287s | 0.001313s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001275s | 0.001286s | 0.001296s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001258s | 0.001289s | 0.001284s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001262s | 0.001277s | 0.001268s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001264s | 0.001268s | 0.001258s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001265s | 0.001272s | 0.001275s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001277s | 0.001281s | 0.001253s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001287s | 0.001303s | 0.001262s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001247s | 0.001283s | 0.001239s | byte equality observed |
| has_complement_test.test | 10 | 0.001257s | 0.001279s | 0.001246s | byte equality observed |
| has_dereference_test.test | 10 | 0.001260s | 0.001286s | 0.001256s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001266s | 0.001309s | 0.001271s | byte equality observed |
| has_divides_test.test | 10 | 0.001261s | 0.001287s | 0.001240s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001264s | 0.001303s | 0.001293s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001267s | 0.001323s | 0.001282s | byte equality observed |
| has_greater_test.test | 10 | 0.001263s | 0.001336s | 0.001283s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001259s | 0.001330s | 0.001254s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001253s | 0.001279s | 0.001260s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001292s | 0.001292s | 0.001258s | byte equality observed |
| has_less_test.test | 10 | 0.001289s | 0.001320s | 0.001251s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001275s | 0.001303s | 0.001247s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001292s | 0.001312s | 0.001276s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001309s | 0.001296s | 0.001244s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001298s | 0.001328s | 0.001290s | byte equality observed |
| has_minus_test.test | 10 | 0.001281s | 0.001344s | 0.001290s | byte equality observed |
| has_modulus_assign_test.test | 9 | 0.001283s | 0.001298s | 0.001283s | byte equality observed |
| has_modulus_test.test | 10 | 0.001292s | 0.001356s | 0.001280s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001282s | 0.001319s | 0.001280s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001293s | 0.001320s | 0.001274s | byte equality observed |
| has_negate_test.test | 10 | 0.001304s | 0.001304s | 0.001277s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001292s | 0.001336s | 0.001281s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001284s | 0.001313s | 0.001262s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001284s | 0.001322s | 0.001278s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001308s | 0.001325s | 0.001285s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001272s | 0.001328s | 0.001290s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001316s | 0.001346s | 0.001283s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001299s | 0.001330s | 0.001278s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001289s | 0.001352s | 0.001283s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001291s | 0.001339s | 0.001295s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001290s | 0.001331s | 0.001296s | byte equality observed |
| has_plus_test.test | 10 | 0.001288s | 0.001331s | 0.001292s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001298s | 0.001326s | 0.001302s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001299s | 0.001353s | 0.001309s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001302s | 0.001336s | 0.001288s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001319s | 0.001335s | 0.001318s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001297s | 0.001321s | 0.001288s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001284s | 0.001330s | 0.001275s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001296s | 0.001315s | 0.001294s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001306s | 0.001308s | 0.001309s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001281s | 0.001325s | 0.001263s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001272s | 0.001304s | 0.001303s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001302s | 0.001303s | 0.001278s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001308s | 0.001298s | 0.001268s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001313s | 0.001326s | 0.001287s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001349s | 0.001310s | 0.001273s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001444s | 0.001378s | 0.001355s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001420s | 0.001391s | 0.001362s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001409s | 0.001410s | 0.001437s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001359s | 0.001309s | 0.001289s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001341s | 0.001337s | 0.001273s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001361s | 0.001314s | 0.001295s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001347s | 0.001310s | 0.001254s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001373s | 0.001315s | 0.001272s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001362s | 0.001328s | 0.001272s | byte equality observed |
| integral_constant_test.test | 10 | 0.000618s | 0.000597s | 0.001290s | byte equality observed |
| is_abstract_test.test | 10 | 0.001371s | 0.001299s | 0.001281s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001355s | 0.001267s | 0.001310s | byte equality observed |
| is_array_test.test | 10 | 0.001329s | 0.001285s | 0.001289s | byte equality observed |
| is_assignable_test.test | 10 | 0.001314s | 0.001284s | 0.001286s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001322s | 0.001265s | 0.001303s | byte equality observed |
| is_base_of_test.test | 10 | 0.001333s | 0.001273s | 0.001319s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001330s | 0.001265s | 0.001304s | byte equality observed |
| is_class_test.test | 10 | 0.001346s | 0.001258s | 0.001299s | byte equality observed |
| is_complete_test.test | 10 | 0.001345s | 0.001263s | 0.001290s | byte equality observed |
| is_complex_test.test | 10 | 0.001345s | 0.001275s | 0.001267s | byte equality observed |
| is_compound_test.test | 10 | 0.001355s | 0.001279s | 0.001284s | byte equality observed |
| is_const_test.test | 10 | 0.001332s | 0.001248s | 0.001271s | byte equality observed |
| is_constructible_test.test | 10 | 0.001325s | 0.001281s | 0.001278s | byte equality observed |
| is_convertible_test.test | 10 | 0.001328s | 0.001260s | 0.001276s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001308s | 0.001273s | 0.001255s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001309s | 0.001271s | 0.001260s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001316s | 0.001243s | 0.001277s | byte equality observed |
| is_destructible_test.test | 10 | 0.001317s | 0.001271s | 0.001271s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001301s | 0.001270s | 0.001277s | byte equality observed |
| is_detected_test.test | 10 | 0.001275s | 0.001223s | 0.001276s | byte equality observed |
| is_empty_test.test | 10 | 0.001292s | 0.001265s | 0.001274s | byte equality observed |
| is_enum_test.test | 10 | 0.001287s | 0.001243s | 0.001292s | byte equality observed |
| is_final_test.test | 10 | 0.001268s | 0.001254s | 0.001250s | byte equality observed |
| is_float_test.test | 10 | 0.001287s | 0.001263s | 0.001284s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001287s | 0.001259s | 0.001272s | byte equality observed |
| is_function_test.test | 10 | 0.001267s | 0.001217s | 0.001263s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001281s | 0.001251s | 0.001267s | byte equality observed |
| is_integral_test.test | 10 | 0.001288s | 0.001257s | 0.001267s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001297s | 0.001272s | 0.001263s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001300s | 0.001260s | 0.001269s | byte equality observed |
| is_member_func_test.test | 10 | 0.001301s | 0.001267s | 0.001263s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001292s | 0.001292s | 0.001275s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001281s | 0.001245s | 0.001251s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001270s | 0.001266s | 0.001258s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001265s | 0.001248s | 0.001268s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001277s | 0.001270s | 0.001235s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001280s | 0.001253s | 0.001267s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001287s | 0.001245s | 0.001240s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001296s | 0.001254s | 0.001257s | byte equality observed |
| is_object_test.test | 10 | 0.001274s | 0.001271s | 0.001239s | byte equality observed |
| is_pod_test.test | 10 | 0.001284s | 0.001245s | 0.001270s | byte equality observed |
| is_pointer_test.test | 10 | 0.001292s | 0.001235s | 0.001321s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001275s | 0.001262s | 0.001335s | byte equality observed |
| is_reference_test.test | 10 | 0.001271s | 0.001260s | 0.001325s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001284s | 0.001268s | 0.001399s | byte equality observed |
| is_same_test.test | 10 | 0.001292s | 0.001268s | 0.001378s | byte equality observed |
| is_scalar_test.test | 10 | 0.001292s | 0.001291s | 0.001365s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001281s | 0.001310s | 0.001389s | byte equality observed |
| is_signed_test.test | 10 | 0.001302s | 0.001268s | 0.001386s | byte equality observed |
| is_stateless_test.test | 10 | 0.001299s | 0.001273s | 0.001400s | byte equality observed |
| is_swappable_test.test | 10 | 0.001280s | 0.001268s | 0.001393s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001327s | 0.001335s | 0.001429s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001307s | 0.001281s | 0.001363s | byte equality observed |
| is_union_test.test | 9 | 0.001307s | 0.001283s | 0.001371s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001282s | 0.001279s | 0.001374s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001276s | 0.001251s | 0.001359s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001267s | 0.001275s | 0.001368s | byte equality observed |
| is_void_test.test | 10 | 0.001279s | 0.001263s | 0.001386s | byte equality observed |
| is_volatile_test.test | 10 | 0.001292s | 0.001261s | 0.001431s | byte equality observed |
| make_signed_test.test | 10 | 0.001304s | 0.001303s | 0.001402s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001281s | 0.001256s | 0.001419s | byte equality observed |
| make_void_test.test | 10 | 0.001316s | 0.001279s | 0.001427s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000593s | 0.000586s | 0.001374s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000600s | 0.000585s | 0.001396s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000585s | 0.000574s | 0.001369s | byte equality observed |
| negation_test.test | 10 | 0.001316s | 0.001318s | 0.001352s | byte equality observed |
| promote_basic_test.test | 10 | 0.000585s | 0.000593s | 0.001315s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000599s | 0.000594s | 0.001275s | byte equality observed |
| promote_enum_test.test | 10 | 0.000596s | 0.000607s | 0.001274s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000593s | 0.000610s | 0.001290s | byte equality observed |
| rank_test.test | 10 | 0.001260s | 0.001319s | 0.001293s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001288s | 0.001294s | 0.001266s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001246s | 0.001320s | 0.001292s | byte equality observed |
| remove_const_test.test | 10 | 0.001264s | 0.001295s | 0.001273s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001284s | 0.001299s | 0.001283s | byte equality observed |
| remove_cv_test.test | 10 | 0.001257s | 0.001314s | 0.001291s | byte equality observed |
| remove_extent_test.test | 10 | 0.001293s | 0.001311s | 0.001276s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001276s | 0.001281s | 0.001268s | byte equality observed |
| remove_reference_test.test | 10 | 0.001262s | 0.001311s | 0.001251s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001277s | 0.001282s | 0.001258s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001258s | 0.001323s | 0.001295s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001266s | 0.001338s | 0.001274s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001278s | 0.001333s | 0.001261s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001291s | 0.001308s | 0.001291s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001271s | 0.001334s | 0.001274s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001271s | 0.001332s | 0.001275s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001289s | 0.001329s | 0.001272s | byte equality observed |
| type_identity_test.test | 10 | 0.001324s | 0.001337s | 0.001271s | byte equality observed |
| type_traits_test.test | 10 | 0.000582s | 0.000618s | 0.001261s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001439s | 0.001505s | 0.001434s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
