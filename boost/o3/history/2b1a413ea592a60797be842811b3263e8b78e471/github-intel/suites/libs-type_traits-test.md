# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.103455 | 0.280598 | 0.370920 | 0.001192 | 0.001252 | 0.001062 |
| type_traits_test.test | RUN | 0.133871 | 0.280107 | 0.369889 | 0.000533 | 0.000494 | 0.001040 |
| type_identity_test.test | RUN | 0.294004 | 0.954672 | 1.944824 | 0.001362 | 0.001233 | 0.001083 |
| tricky_rvalue_test.test | RUN | 0.091681 | 0.219024 | 0.293923 | 0.001404 | 0.001302 | 0.001050 |
| tricky_partial_spec_test.test | RUN | 0.118432 | 0.311824 | 0.460968 | 0.001440 | 0.001298 | 0.001166 |
| tricky_is_enum_test.test | RUN | 0.086968 | 0.202471 | 0.267459 | 0.001225 | 0.001193 | 0.001139 |
| tricky_incomplete_type_test.test | RUN | 0.143009 | 0.313522 | 0.443962 | 0.001273 | 0.001244 | 0.001070 |
| tricky_function_type_test.test | RUN | 0.118571 | 0.335778 | 0.513106 | 0.001261 | 0.001162 | 0.001081 |
| tricky_add_pointer_test.test | RUN | 0.185110 | 0.571716 | 1.120899 | 0.001458 | 0.001250 | 0.001123 |
| tricky_abstract_type_test.test | RUN | 0.093232 | 0.207833 | 0.280510 | 0.001347 | 0.001177 | 0.001126 |
| remove_volatile_test.test | RUN | 0.256400 | 0.816050 | 1.730711 | 0.001415 | 0.001279 | 0.001308 |
| remove_reference_test.test | RUN | 0.268555 | 0.872494 | 1.838976 | 0.001475 | 0.001275 | 0.001146 |
| remove_pointer_test.test | RUN | 0.285519 | 0.907188 | 1.902190 | 0.001410 | 0.001240 | 0.001123 |
| remove_extent_test.test | RUN | 0.272912 | 0.869689 | 1.844382 | 0.001488 | 0.001297 | 0.001144 |
| remove_cv_test.test | RUN | 0.267692 | 0.868437 | 1.829524 | 0.001382 | 0.001339 | 0.001170 |
| remove_cv_ref_test.test | RUN | 0.605461 | 2.162461 | 4.391436 | 0.001191 | 0.001145 | 0.001114 |
| remove_const_test.test | RUN | 0.256187 | 0.824153 | 1.747042 | 0.001387 | 0.001284 | 0.001154 |
| remove_bounds_test.test | RUN | 0.275124 | 0.875499 | 1.820382 | 0.001204 | 0.001244 | 0.001105 |
| remove_all_extents_test.test | RUN | 0.270620 | 0.873948 | 1.760968 | 0.001267 | 0.001195 | 0.001209 |
| rank_test.test | RUN | 0.094842 | 0.220203 | 0.289490 | 0.001277 | 0.001223 | 0.001161 |
| promote_mpl_test.test | RUN | 0.075935 | 0.194485 | 0.211893 | 0.000475 | 0.000557 | 0.001123 |
| promote_enum_test.test | RUN | 0.016592 | 0.046720 | 0.052546 | 0.000527 | 0.000513 | 0.001068 |
| promote_enum_msvc_bug_test.test | RUN | 0.015541 | 0.038566 | 0.044067 | 0.000432 | 0.000500 | 0.001111 |
| promote_basic_test.test | RUN | 0.019060 | 0.054516 | 0.051327 | 0.000494 | 0.000496 | 0.001064 |
| negation_test.test | RUN | 0.087313 | 0.211510 | 0.261113 | 0.001200 | 0.001262 | 0.001040 |
| mpl_interop_test3.test | RUN | 0.063520 | 0.182428 | 0.200702 | 0.000499 | 0.000471 | 0.001082 |
| mpl_interop_test2.test | RUN | 0.026653 | 0.051865 | 0.055919 | 0.000471 | 0.000516 | 0.001128 |
| mpl_interop_test1.test | RUN | 0.014283 | 0.037550 | 0.038818 | 0.000548 | 0.000511 | 0.001129 |
| make_void_test.test | RUN | 0.091597 | 0.216328 | 0.295873 | 0.001176 | 0.001290 | 0.001158 |
| make_unsigned_test.test | RUN | 0.109785 | 0.289079 | 0.413861 | 0.001271 | 0.001250 | 0.001103 |
| make_signed_test.test | RUN | 0.109375 | 0.288935 | 0.398302 | 0.001187 | 0.001130 | 0.001043 |
| is_volatile_test.test | RUN | 0.099778 | 0.242089 | 0.329091 | 0.001352 | 0.001151 | 0.001143 |
| is_void_test.test | RUN | 0.094582 | 0.230189 | 0.307974 | 0.001243 | 0.001410 | 0.001169 |
| is_virtual_base_of_test.test | RUN | 0.108659 | 0.291727 | 0.429665 | 0.001205 | 0.001347 | 0.001003 |
| is_unsigned_test.test | RUN | 0.096570 | 0.236166 | 0.325879 | 0.001156 | 0.001106 | 0.001112 |
| is_unscoped_enum_test.test | RUN | 0.092123 | 0.211140 | 0.270143 | 0.001214 | 0.001267 | 0.001082 |
| is_union_test.test | RUN | 0.101697 | 0.266519 | 0.383814 | 0.001298 | 0.001247 | 0.001203 |
| is_unbounded_array_test.test | RUN | 0.092679 | 0.230800 | 0.309629 | 0.001354 | 0.001263 | 0.001164 |
| is_trivially_copyable_test.test | RUN | 0.151472 | 0.479871 | 0.774105 | 0.001284 | 0.001225 | 0.001121 |
| is_swappable_test.test | RUN | 0.125484 | 0.355672 | 0.574105 | 0.001218 | 0.001153 | 0.001207 |
| is_stateless_test.test | RUN | 0.138138 | 0.409670 | 0.646178 | 0.001224 | 0.001268 | 0.001194 |
| is_signed_test.test | RUN | 0.096709 | 0.240462 | 0.328040 | 0.001218 | 0.001435 | 0.001146 |
| is_scoped_enum_test.test | RUN | 0.094345 | 0.214538 | 0.276729 | 0.001137 | 0.001307 | 0.001156 |
| is_scalar_test.test | RUN | 0.122097 | 0.375239 | 0.567779 | 0.001308 | 0.001288 | 0.001135 |
| is_same_test.test | RUN | 0.093670 | 0.223079 | 0.293026 | 0.001230 | 0.001060 | 0.001114 |
| is_rvalue_reference_test.test | RUN | 0.095806 | 0.252284 | 0.358914 | 0.001382 | 0.001179 | 0.001086 |
| is_reference_test.test | RUN | 0.098852 | 0.253084 | 0.355546 | 0.001186 | 0.001265 | 0.001169 |
| is_polymorphic_test.test | RUN | 0.101381 | 0.262453 | 0.377483 | 0.001328 | 0.001216 | 0.001221 |
| is_pointer_test.test | RUN | 0.100494 | 0.259114 | 0.366696 | 0.001408 | 0.001046 | 0.001132 |
| is_pod_test.test | RUN | 0.129562 | 0.417779 | 0.674857 | 0.001244 | 0.001273 | 0.001202 |
| is_object_test.test | RUN | 0.090109 | 0.223451 | 0.292121 | 0.001284 | 0.001291 | 0.001137 |
| is_nothrow_swappable_test.test | RUN | 0.134372 | 0.394852 | 0.625400 | 0.001500 | 0.001068 | 0.001124 |
| is_nothrow_move_constructible_test.test | RUN | 0.127921 | 0.405092 | 0.647876 | 0.001386 | 0.001230 | 0.000929 |
| is_nothrow_move_assignable_test.test | RUN | 0.130456 | 0.415298 | 0.640929 | 0.001208 | 0.001213 | 0.001056 |
| is_noncopyable_test.test | RUN | 0.092717 | 0.220737 | 0.291675 | 0.001283 | 0.001200 | 0.001233 |
| is_member_pointer_test.test | RUN | 0.099056 | 0.227918 | 0.294277 | 0.001409 | 0.001486 | 0.001152 |
| is_member_obj_test.test | RUN | 0.094541 | 0.226673 | 0.311285 | 0.001235 | 0.001201 | 0.001110 |
| is_member_func_test.test | RUN | 0.097776 | 0.239582 | 0.328272 | 0.001254 | 0.001229 | 0.001164 |
| is_lvalue_reference_test.test | RUN | 0.100948 | 0.257501 | 0.357786 | 0.001249 | 0.001376 | 0.001093 |
| is_list_constructible_test.test | RUN | 0.117025 | 0.297846 | 0.392760 | 0.001320 | 0.001239 | 0.001128 |
| is_integral_test.test | RUN | 0.117845 | 0.354374 | 0.540260 | 0.001399 | 0.001258 | 0.001014 |
| is_fundamental_test.test | RUN | 0.117324 | 0.366765 | 0.558218 | 0.001153 | 0.001128 | 0.001090 |
| is_function_test.test | RUN | 0.094320 | 0.238028 | 0.327470 | 0.001209 | 0.001226 | 0.001129 |
| is_floating_point_test.test | RUN | 0.102390 | 0.255350 | 0.358487 | 0.001438 | 0.001257 | 0.001066 |
| is_float_test.test | RUN | 0.099934 | 0.253483 | 0.365828 | 0.001458 | 0.001165 | 0.001124 |
| is_final_test.test | RUN | 0.099553 | 0.264251 | 0.375333 | 0.001317 | 0.001102 | 0.001134 |
| is_enum_test.test | RUN | 0.092269 | 0.221377 | 0.287330 | 0.001209 | 0.001217 | 0.001050 |
| is_empty_test.test | RUN | 0.101728 | 0.240598 | 0.327326 | 0.001310 | 0.001016 | 0.001043 |
| is_detected_test.test | RUN | 0.090259 | 0.209053 | 0.265936 | 0.001181 | 0.001209 | 0.001143 |
| is_detected_exact_test.test | RUN | 0.090103 | 0.206766 | 0.269990 | 0.001168 | 0.001285 | 0.001015 |
| is_destructible_test.test | RUN | 0.127391 | 0.396536 | 0.632048 | 0.001344 | 0.001313 | 0.001152 |
| is_default_constr_test.test | RUN | 0.132734 | 0.409523 | 0.640696 | 0.001422 | 0.001333 | 0.001085 |
| is_copy_constructible_test.test | RUN | 0.134715 | 0.431729 | 0.681152 | 0.001262 | 0.001056 | 0.001194 |
| is_copy_assignable_test.test | RUN | 0.136181 | 0.419455 | 0.686930 | 0.001119 | 0.001052 | 0.001038 |
| is_convertible_test.test | RUN | 0.129253 | 0.379918 | 0.550136 | 0.001179 | 0.001314 | 0.001080 |
| is_constructible_test.test | RUN | 0.108225 | 0.273565 | 0.398405 | 0.001298 | 0.001198 | 0.001005 |
| is_const_test.test | RUN | 0.098507 | 0.236731 | 0.321839 | 0.001093 | 0.001163 | 0.001033 |
| is_compound_test.test | RUN | 0.089557 | 0.212159 | 0.261695 | 0.001204 | 0.001230 | 0.000980 |
| is_complex_test.test | RUN | 0.121464 | 0.278092 | 0.378325 | 0.000989 | 0.001209 | 0.000967 |
| is_complete_test.test | RUN | 0.106662 | 0.284968 | 0.412819 | 0.001452 | 0.001028 | 0.001061 |
| is_class_test.test | RUN | 0.099354 | 0.250042 | 0.357780 | 0.001359 | 0.001111 | 0.001012 |
| is_bounded_array_test.test | RUN | 0.095861 | 0.225239 | 0.307728 | 0.001342 | 0.001300 | 0.001033 |
| is_base_of_test.test | RUN | 0.100696 | 0.246772 | 0.333104 | 0.001413 | 0.001234 | 0.001178 |
| is_base_and_derived_test.test | RUN | 0.100038 | 0.244549 | 0.341989 | 0.001376 | 0.001170 | 0.001088 |
| is_assignable_test.test | RUN | 0.117443 | 0.345025 | 0.537209 | 0.001335 | 0.001210 | 0.001159 |
| is_array_test.test | RUN | 0.094493 | 0.242384 | 0.322698 | 0.001105 | 0.001135 | 0.001109 |
| is_arithmetic_test.test | RUN | 0.118223 | 0.351538 | 0.533721 | 0.001251 | 0.001252 | 0.001143 |
| is_abstract_test.test | RUN | 0.222252 | 0.951464 | 2.044954 | 0.001235 | 0.001215 | 0.001073 |
| integral_constant_test.test | RUN | 0.013230 | 0.036741 | 0.039221 | 0.000410 | 0.000519 | 0.001163 |
| has_virtual_destructor_test.test | RUN | 0.104095 | 0.271229 | 0.389434 | 0.001304 | 0.001287 | 0.001127 |
| has_unary_plus_test.test | RUN | 0.202951 | 0.979820 | 1.506314 | 0.001228 | 0.001329 | 0.001327 |
| has_unary_minus_test.test | RUN | 0.197534 | 0.972584 | 1.420492 | 0.001370 | 0.001398 | 0.001135 |
| has_trivial_move_constructor_test.test | RUN | 0.135914 | 0.419756 | 0.681646 | 0.001176 | 0.001163 | 0.001156 |
| has_trivial_move_assign_test.test | RUN | 0.130987 | 0.401482 | 0.662497 | 0.001116 | 0.001273 | 0.001184 |
| has_trivial_destructor_test.test | RUN | 0.131416 | 0.413579 | 0.663248 | 0.001094 | 0.001199 | 0.001167 |
| has_trivial_copy_test.test | RUN | 0.137069 | 0.442258 | 0.712199 | 0.001242 | 0.001244 | 0.001208 |
| has_trivial_constr_test.test | RUN | 0.139768 | 0.440417 | 0.715615 | 0.001322 | 0.001406 | 0.001069 |
| has_trivial_assign_test.test | RUN | 0.133024 | 0.436530 | 0.694778 | 0.001194 | 0.001321 | 0.001180 |
| has_right_shift_test.test | RUN | 0.209620 | 0.803281 | 1.542191 | 0.001558 | 0.001368 | 0.001110 |
| has_right_shift_assign_test.test | RUN | 0.197916 | 0.763955 | 1.432046 | 0.001272 | 0.001374 | 0.001067 |
| has_prefix_classes3_test.test | RUN | 0.144187 | 0.447414 | 0.731602 | 0.001212 | 0.001366 | 0.001097 |
| has_prefix_classes2_test.test | RUN | 0.141595 | 0.451764 | 0.720706 | 0.001169 | 0.001128 | 0.001211 |
| has_prefix_classes1_test.test | RUN | 0.143366 | 0.460305 | 0.692041 | 0.001240 | 0.001238 | 0.001090 |
| has_prefix_classes0_test.test | RUN | 0.141411 | 0.455140 | 0.728727 | 0.001281 | 0.001340 | 0.001085 |
| has_pre_increment_test.test | RUN | 0.196847 | 0.978424 | 1.419643 | 0.001243 | 0.001122 | 0.001075 |
| has_pre_decrement_test.test | RUN | 0.201148 | 0.985821 | 1.410091 | 0.001269 | 0.001063 | 0.001257 |
| has_postfix_classes3_test.test | RUN | 0.143434 | 0.450674 | 0.744185 | 0.000915 | 0.001039 | 0.001073 |
| has_postfix_classes2_test.test | RUN | 0.142528 | 0.448059 | 0.701931 | 0.001118 | 0.001275 | 0.001039 |
| has_postfix_classes1_test.test | RUN | 0.146103 | 0.452100 | 0.711960 | 0.001335 | 0.001209 | 0.001171 |
| has_postfix_classes0_test.test | RUN | 0.145531 | 0.455984 | 0.745361 | 0.001294 | 0.001237 | 0.001232 |
| has_post_increment_test.test | RUN | 0.199066 | 0.970241 | 1.456330 | 0.001217 | 0.001172 | 0.001157 |
| has_post_decrement_test.test | RUN | 0.198386 | 0.974917 | 1.477628 | 0.001120 | 0.001298 | 0.001049 |
| has_plus_test.test | RUN | 0.202699 | 0.746077 | 1.428150 | 0.001229 | 0.001206 | 0.001068 |
| has_plus_assign_test.test | RUN | 0.208777 | 0.752195 | 1.433228 | 0.001256 | 0.001188 | 0.000991 |
| has_operator_new_test.test | RUN | 0.131087 | 0.394222 | 0.634209 | 0.001242 | 0.001387 | 0.001131 |
| has_nothrow_destructor_test.test | RUN | 0.134202 | 0.427496 | 0.675694 | 0.001288 | 0.001212 | 0.000965 |
| has_nothrow_copy_test.test | RUN | 0.131072 | 0.407168 | 0.669028 | 0.001290 | 0.001137 | 0.001142 |
| has_nothrow_constr_test.test | RUN | 0.127524 | 0.395051 | 0.637204 | 0.001185 | 0.001224 | 0.001113 |
| has_nothrow_assign_test.test | RUN | 0.126897 | 0.396965 | 0.654501 | 0.001290 | 0.001445 | 0.001124 |
| has_not_equal_to_test.test | RUN | 0.201411 | 0.974857 | 1.431735 | 0.001365 | 0.001377 | 0.001106 |
| has_negate_test.test | RUN | 0.194743 | 0.735461 | 1.394986 | 0.001198 | 0.001109 | 0.001070 |
| has_multiplies_test.test | RUN | 0.202978 | 0.761393 | 1.436563 | 0.001155 | 0.001212 | 0.001110 |
| has_multiplies_assign_test.test | RUN | 0.197154 | 0.757831 | 1.407712 | 0.001256 | 0.001241 | 0.000982 |
| has_modulus_test.test | RUN | 0.198790 | 0.758230 | 1.432599 | 0.001200 | 0.001440 | 0.001025 |
| has_modulus_assign_test.test | RUN | 0.198285 | 0.758448 | 1.415415 | 0.001275 | 0.001255 | 0.001204 |
| has_minus_test.test | RUN | 0.202269 | 0.760039 | 1.491626 | 0.001238 | 0.001166 | 0.001165 |
| has_minus_assign_test.test | RUN | 0.203155 | 0.752097 | 1.489217 | 0.001237 | 0.001270 | 0.000959 |
| has_logical_or_test.test | RUN | 0.200823 | 0.763560 | 1.429672 | 0.001362 | 0.001427 | 0.001054 |
| has_logical_not_test.test | RUN | 0.194958 | 0.743598 | 1.380821 | 0.001252 | 0.001070 | 0.001148 |
| has_logical_and_test.test | RUN | 0.201708 | 0.766231 | 1.487405 | 0.001288 | 0.001240 | 0.001160 |
| has_less_test.test | RUN | 0.198071 | 0.958745 | 1.491004 | 0.001272 | 0.001210 | 0.000822 |
| has_less_equal_test.test | RUN | 0.201509 | 0.967690 | 1.436660 | 0.001182 | 0.001138 | 0.001050 |
| has_left_shift_test.test | RUN | 0.223221 | 0.946586 | 1.791378 | 0.000917 | 0.001278 | 0.001060 |
| has_left_shift_assign_test.test | RUN | 0.202224 | 0.736560 | 1.471477 | 0.001314 | 0.001318 | 0.001037 |
| has_greater_test.test | RUN | 0.201225 | 0.961592 | 1.489585 | 0.001240 | 0.001401 | 0.001095 |
| has_greater_equal_test.test | RUN | 0.202633 | 0.960132 | 1.384685 | 0.001446 | 0.001289 | 0.001086 |
| has_equal_to_test.test | RUN | 0.203963 | 0.967361 | 1.470164 | 0.001300 | 0.001401 | 0.001128 |
| has_divides_test.test | RUN | 0.201090 | 0.758666 | 1.456201 | 0.001276 | 0.001234 | 0.001052 |
| has_divides_assign_test.test | RUN | 0.199447 | 0.746332 | 1.405953 | 0.001130 | 0.001262 | 0.001108 |
| has_dereference_test.test | RUN | 0.197312 | 0.751117 | 1.348953 | 0.001181 | 0.001460 | 0.001123 |
| has_complement_test.test | RUN | 0.193769 | 0.975002 | 1.451619 | 0.001263 | 0.001167 | 0.001137 |
| has_bit_xor_test.test | RUN | 0.195662 | 0.758023 | 1.413799 | 0.001095 | 0.001264 | 0.001132 |
| has_bit_xor_assign_test.test | RUN | 0.199199 | 0.760269 | 1.441647 | 0.001262 | 0.001353 | 0.001054 |
| has_bit_or_test.test | RUN | 0.197761 | 0.758701 | 1.396943 | 0.001220 | 0.001411 | 0.001070 |
| has_bit_or_assign_test.test | RUN | 0.199777 | 0.762399 | 1.451073 | 0.001200 | 0.001385 | 0.000967 |
| has_bit_and_test.test | RUN | 0.200298 | 0.749124 | 1.417351 | 0.001331 | 0.001202 | 0.001036 |
| has_bit_and_assign_test.test | RUN | 0.196205 | 0.766834 | 1.437921 | 0.001368 | 0.001330 | 0.001050 |
| has_binary_classes9_test.test | RUN | 0.214180 | 0.901036 | 1.619841 | 0.001244 | 0.001486 | 0.001066 |
| has_binary_classes8_test.test | RUN | 0.213654 | 0.906323 | 1.658059 | 0.001266 | 0.001155 | 0.001027 |
| has_binary_classes7_test.test | RUN | 0.216149 | 0.878371 | 1.619706 | 0.001236 | 0.001257 | 0.001144 |
| has_binary_classes6_test.test | RUN | 0.210280 | 0.869312 | 1.651653 | 0.001375 | 0.001252 | 0.001029 |
| has_binary_classes5_test.test | RUN | 0.210403 | 0.885484 | 1.609449 | 0.001182 | 0.001344 | 0.001073 |
| has_binary_classes4_test.test | RUN | 0.215626 | 0.889279 | 1.674044 | 0.001270 | 0.001021 | 0.000998 |
| has_binary_classes3_test.test | RUN | 0.217252 | 0.882475 | 1.667110 | 0.001290 | 0.001274 | 0.000969 |
| has_binary_classes2_test.test | RUN | 0.212823 | 0.922563 | 1.620887 | 0.001267 | 0.001364 | 0.001049 |
| has_binary_classes1_test.test | RUN | 0.208402 | 0.893016 | 1.623267 | 0.001256 | 0.001178 | 0.001067 |
| has_binary_classes0_test.test | RUN | 0.218945 | 0.922005 | 1.600006 | 0.001274 | 0.001216 | 0.001079 |
| function_traits_test.test | RUN | 0.103299 | 0.239677 | 0.338451 | 0.001240 | 0.001292 | 0.001048 |
| floating_point_promotion_test.test | RUN | 0.098055 | 0.235217 | 0.295916 | 0.001249 | 0.001305 | 0.001050 |
| extent_test.test | RUN | 0.095485 | 0.237504 | 0.342371 | 0.001216 | 0.001175 | 0.001073 |
| enable_if_test.test | RUN | 0.087712 | 0.204348 | 0.251467 | 0.001112 | 0.001165 | 0.001121 |
| disjunction_test.test | RUN | 0.091359 | 0.212727 | 0.270064 | 0.001225 | 0.001197 | 0.001044 |
| detected_test.test | RUN | 0.088771 | 0.200071 | 0.251732 | 0.001287 | 0.001137 | 0.001081 |
| detected_or_test.test | RUN | 0.093537 | 0.213233 | 0.269712 | 0.001355 | 0.001219 | 0.001039 |
| decay_test.test | RUN | 0.254739 | 0.822351 | 1.560715 | 0.001128 | 0.001338 | 0.001038 |
| cxx14_aliases_test.test | RUN | 0.144244 | 0.302758 | 0.444024 | 0.001402 | 0.001206 | 0.001150 |
| copy_reference_test.test | RUN | 0.090830 | 0.215003 | 0.260541 | 0.001174 | 0.001293 | 0.001143 |
| copy_cv_test.test | RUN | 0.095865 | 0.220106 | 0.289264 | 0.001403 | 0.001259 | 0.001162 |
| copy_cv_ref_test.test | RUN | 0.129510 | 0.372513 | 0.638824 | 0.001190 | 0.001180 | 0.001150 |
| conjunction_test.test | RUN | 0.087701 | 0.212374 | 0.285325 | 0.001241 | 0.001146 | 0.001092 |
| conditional_test.test | RUN | 0.088518 | 0.206967 | 0.276981 | 0.001178 | 0.001331 | 0.001023 |
| common_type_test.test | RUN | 0.125822 | 0.319651 | 0.521963 | 0.001218 | 0.001389 | 0.001052 |
| common_type_sfinae_test.test | RUN | 0.088211 | 0.199491 | 0.249798 | 0.001311 | 0.001261 | 0.001082 |
| common_type_sfinae2_test.test | RUN | 0.089726 | 0.210394 | 0.279239 | 0.001153 | 0.001151 | 0.001070 |
| common_type_6_test.test | RUN | 0.093954 | 0.218222 | 0.278058 | 0.001088 | 0.001123 | 0.001018 |
| common_type_5_test.test | RUN | 0.095329 | 0.206189 | 0.286436 | 0.001285 | 0.001252 | 0.001034 |
| common_type_4_test.test | RUN | 0.099377 | 0.237476 | 0.328811 | 0.001314 | 0.001175 | 0.001124 |
| common_type_3_test.test | RUN | 0.088660 | 0.199393 | 0.247608 | 0.001466 | 0.001141 | 0.001054 |
| common_type_2_test.test | RUN | 0.119568 | 0.323405 | 0.506411 | 0.001216 | 0.001299 | 0.001099 |
| alignment_of_test.test | RUN | 0.096921 | 0.253617 | 0.337669 | 0.001300 | 0.001310 | 0.001072 |
| alignment_of_a2_test.test | RUN | 0.098980 | 0.254926 | 0.334469 | 0.001287 | 0.001045 | 0.001018 |
| aligned_storage_test.test | RUN | 0.099156 | 0.250197 | 0.312891 | 0.001466 | 0.001080 | 0.001101 |
| aligned_storage_empy_test.test | RUN | 0.113446 | 0.284177 | 0.415113 | 0.001307 | 0.001170 | 0.001092 |
| aligned_storage_a2_test.test | RUN | 0.103654 | 0.250973 | 0.310676 | 0.001471 | 0.001349 | 0.001146 |
| add_volatile_test.test | RUN | 0.230417 | 0.716431 | 1.460840 | 0.001191 | 0.001112 | 0.001051 |
| add_rvalue_reference_test.test | RUN | 0.261262 | 0.793247 | 1.632128 | 0.001372 | 0.001152 | 0.001098 |
| add_reference_test.test | RUN | 0.253196 | 0.794486 | 1.697477 | 0.001248 | 0.001240 | 0.001093 |
| add_pointer_test.test | RUN | 0.159405 | 0.458443 | 0.868227 | 0.001236 | 0.001170 | 0.001072 |
| add_lvalue_reference_test.test | RUN | 0.254561 | 0.791557 | 1.635704 | 0.001112 | 0.001397 | 0.001048 |
| add_cv_test.test | RUN | 0.242103 | 0.758020 | 1.551133 | 0.001165 | 0.001192 | 0.001040 |
| add_const_test.test | RUN | 0.242490 | 0.753647 | 1.550717 | 0.001220 | 0.001268 | 0.001135 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.083813 | 0.196867 | 0.250347 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.086071 | 0.197630 | 0.262521 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.083073 | 0.189314 | 0.243889 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.084876 | 0.186248 | 0.241908 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.083701 | 0.191336 | 0.243069 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.083791 | 0.189606 | 0.235162 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.083389 | 0.194136 | 0.241847 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.084249 | 0.189772 | 0.242418 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.083387 | 0.190356 | 0.244463 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.083710 | 0.191048 | 0.238344 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.082994 | 0.190318 | 0.242119 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.084756 | 0.190666 | 0.240942 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.084298 | 0.192031 | 0.237331 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.084030 | 0.194993 | 0.240918 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.082672 | 0.192312 | 0.241984 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.083847 | 0.189774 | 0.240117 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.083772 | 0.191530 | 0.239896 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.084560 | 0.192311 | 0.243492 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.083287 | 0.192270 | 0.241936 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.084311 | 0.188713 | 0.240389 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.085143 | 0.192322 | 0.242467 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.084712 | 0.189176 | 0.240662 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.133617 | 0.405224 | 0.686422 | 0.001175 | 0.001301 | 0.001056 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.131668 | 0.408851 | 0.668913 | 0.001301 | 0.001095 | 0.000958 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.132635 | 0.418174 | 0.685835 | 0.001342 | 0.001180 | 0.000756 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.131636 | 0.412207 | 0.660288 | 0.000936 | 0.000871 | 0.000719 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.092829 | 0.302010 | 0.384555 | 0.000907 | 0.000923 | 0.000805 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.996×, 1.000× | 0.997× |
| clang | 1.024× | 1.028×, 1.020× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000768s | 0.000769s | 0.000760s | byte equality observed |
| add_cv_test.test | 10 | 0.000751s | 0.000793s | 0.000760s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000754s | 0.000785s | 0.000775s | byte equality observed |
| add_pointer_test.test | 10 | 0.000755s | 0.000766s | 0.000795s | byte equality observed |
| add_reference_test.test | 10 | 0.000785s | 0.000775s | 0.000779s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000787s | 0.000746s | 0.000749s | byte equality observed |
| add_volatile_test.test | 10 | 0.000782s | 0.000761s | 0.000763s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000802s | 0.000800s | 0.000809s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000764s | 0.000767s | 0.000791s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000787s | 0.000800s | 0.000797s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000759s | 0.000766s | 0.000762s | byte equality observed |
| alignment_of_test.test | 10 | 0.000750s | 0.000749s | 0.000766s | byte equality observed |
| common_type_2_test.test | 10 | 0.000787s | 0.000773s | 0.000763s | byte equality observed |
| common_type_3_test.test | 10 | 0.000765s | 0.000746s | 0.000774s | byte equality observed |
| common_type_4_test.test | 10 | 0.000769s | 0.000750s | 0.000786s | byte equality observed |
| common_type_5_test.test | 10 | 0.000780s | 0.000756s | 0.000762s | byte equality observed |
| common_type_6_test.test | 10 | 0.000764s | 0.000768s | 0.000779s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000767s | 0.000783s | 0.000763s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000778s | 0.000771s | 0.000762s | byte equality observed |
| common_type_test.test | 10 | 0.000751s | 0.000771s | 0.000755s | byte equality observed |
| conditional_test.test | 10 | 0.000769s | 0.000783s | 0.000755s | byte equality observed |
| conjunction_test.test | 10 | 0.000762s | 0.000759s | 0.000730s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000778s | 0.000774s | 0.000757s | byte equality observed |
| copy_cv_test.test | 10 | 0.000783s | 0.000750s | 0.000750s | byte equality observed |
| copy_reference_test.test | 10 | 0.000781s | 0.000767s | 0.000768s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000760s | 0.000767s | 0.000785s | byte equality observed |
| decay_test.test | 10 | 0.000773s | 0.000782s | 0.000787s | byte equality observed |
| detected_or_test.test | 10 | 0.000765s | 0.000782s | 0.000794s | byte equality observed |
| detected_test.test | 10 | 0.000766s | 0.000755s | 0.000787s | byte equality observed |
| disjunction_test.test | 10 | 0.000769s | 0.000768s | 0.000781s | byte equality observed |
| enable_if_test.test | 10 | 0.000759s | 0.000761s | 0.000790s | byte equality observed |
| extent_test.test | 10 | 0.000769s | 0.000760s | 0.000769s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000785s | 0.000755s | 0.000774s | byte equality observed |
| function_traits_test.test | 10 | 0.000794s | 0.000776s | 0.000756s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000779s | 0.000757s | 0.000783s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000766s | 0.000756s | 0.000784s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000796s | 0.000751s | 0.000794s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000786s | 0.000753s | 0.000780s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000769s | 0.000757s | 0.000789s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000770s | 0.000790s | 0.000779s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000739s | 0.000771s | 0.000752s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000768s | 0.000775s | 0.000778s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000776s | 0.000756s | 0.000789s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000759s | 0.000771s | 0.000752s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000757s | 0.000749s | 0.000793s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000738s | 0.000751s | 0.000792s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000753s | 0.000766s | 0.000759s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000771s | 0.000748s | 0.000771s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000765s | 0.000778s | 0.000747s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000772s | 0.000772s | 0.000754s | byte equality observed |
| has_complement_test.test | 10 | 0.000767s | 0.000784s | 0.000756s | byte equality observed |
| has_dereference_test.test | 10 | 0.000781s | 0.000768s | 0.000757s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000776s | 0.000783s | 0.000774s | byte equality observed |
| has_divides_test.test | 10 | 0.000784s | 0.000746s | 0.000763s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000756s | 0.000779s | 0.000782s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000765s | 0.000783s | 0.000758s | byte equality observed |
| has_greater_test.test | 10 | 0.000789s | 0.000752s | 0.000762s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000784s | 0.000782s | 0.000750s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000771s | 0.000763s | 0.000775s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000763s | 0.000778s | 0.000763s | byte equality observed |
| has_less_test.test | 10 | 0.000749s | 0.000775s | 0.000742s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000754s | 0.000761s | 0.000766s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000776s | 0.000769s | 0.000765s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000772s | 0.000797s | 0.000769s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000773s | 0.000770s | 0.000769s | byte equality observed |
| has_minus_test.test | 10 | 0.000779s | 0.000771s | 0.000758s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000773s | 0.000776s | 0.000758s | byte equality observed |
| has_modulus_test.test | 10 | 0.000763s | 0.000731s | 0.000752s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000777s | 0.000755s | 0.000765s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000775s | 0.000737s | 0.000767s | byte equality observed |
| has_negate_test.test | 10 | 0.000771s | 0.000767s | 0.000774s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000751s | 0.000750s | 0.000793s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000751s | 0.000737s | 0.000752s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000775s | 0.000754s | 0.000772s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000768s | 0.000770s | 0.000786s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000766s | 0.000769s | 0.000756s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000765s | 0.000752s | 0.000748s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000756s | 0.000742s | 0.000764s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000765s | 0.000746s | 0.000751s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000766s | 0.000723s | 0.000783s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000742s | 0.000744s | 0.000765s | byte equality observed |
| has_plus_test.test | 10 | 0.000757s | 0.000769s | 0.000740s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000771s | 0.000755s | 0.000773s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000773s | 0.000781s | 0.000770s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000780s | 0.000784s | 0.000793s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000742s | 0.000783s | 0.000784s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000751s | 0.000785s | 0.000783s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000762s | 0.000761s | 0.000789s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000778s | 0.000758s | 0.000774s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000771s | 0.000768s | 0.000782s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000775s | 0.000752s | 0.000778s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000753s | 0.000745s | 0.000770s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000775s | 0.000762s | 0.000756s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000765s | 0.000768s | 0.000765s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000773s | 0.000779s | 0.000743s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000787s | 0.000769s | 0.000760s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000793s | 0.000779s | 0.000789s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000833s | 0.000819s | 0.000802s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000805s | 0.000831s | 0.000810s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000770s | 0.000773s | 0.000770s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000777s | 0.000742s | 0.000773s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000772s | 0.000745s | 0.000785s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000757s | 0.000770s | 0.000782s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000764s | 0.000741s | 0.000780s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000776s | 0.000774s | 0.000781s | byte equality observed |
| integral_constant_test.test | 10 | 0.000371s | 0.000354s | 0.000783s | byte equality observed |
| is_abstract_test.test | 10 | 0.000763s | 0.000754s | 0.000786s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000763s | 0.000768s | 0.000813s | byte equality observed |
| is_array_test.test | 10 | 0.000747s | 0.000780s | 0.000794s | byte equality observed |
| is_assignable_test.test | 10 | 0.000765s | 0.000776s | 0.000757s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000758s | 0.000774s | 0.000783s | byte equality observed |
| is_base_of_test.test | 10 | 0.000775s | 0.000757s | 0.000741s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000764s | 0.000786s | 0.000759s | byte equality observed |
| is_class_test.test | 10 | 0.000767s | 0.000765s | 0.000775s | byte equality observed |
| is_complete_test.test | 10 | 0.000798s | 0.000751s | 0.000784s | byte equality observed |
| is_complex_test.test | 10 | 0.000760s | 0.000758s | 0.000753s | byte equality observed |
| is_compound_test.test | 10 | 0.000778s | 0.000743s | 0.000765s | byte equality observed |
| is_const_test.test | 10 | 0.000785s | 0.000750s | 0.000789s | byte equality observed |
| is_constructible_test.test | 10 | 0.000767s | 0.000777s | 0.000786s | byte equality observed |
| is_convertible_test.test | 10 | 0.000762s | 0.000781s | 0.000795s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000744s | 0.000778s | 0.000785s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000763s | 0.000782s | 0.000801s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000759s | 0.000794s | 0.000788s | byte equality observed |
| is_destructible_test.test | 10 | 0.000779s | 0.000784s | 0.000772s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000768s | 0.000753s | 0.000745s | byte equality observed |
| is_detected_test.test | 10 | 0.000738s | 0.000739s | 0.000775s | byte equality observed |
| is_empty_test.test | 10 | 0.000744s | 0.000763s | 0.000775s | byte equality observed |
| is_enum_test.test | 10 | 0.000746s | 0.000764s | 0.000765s | byte equality observed |
| is_final_test.test | 10 | 0.000748s | 0.000766s | 0.000776s | byte equality observed |
| is_float_test.test | 10 | 0.000746s | 0.000767s | 0.000769s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000767s | 0.000775s | 0.000754s | byte equality observed |
| is_function_test.test | 10 | 0.000769s | 0.000763s | 0.000758s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000790s | 0.000779s | 0.000752s | byte equality observed |
| is_integral_test.test | 10 | 0.000793s | 0.000766s | 0.000770s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000795s | 0.000781s | 0.000753s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000774s | 0.000772s | 0.000746s | byte equality observed |
| is_member_func_test.test | 10 | 0.000757s | 0.000766s | 0.000773s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000762s | 0.000734s | 0.000779s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000773s | 0.000760s | 0.000747s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000787s | 0.000761s | 0.000747s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000786s | 0.000768s | 0.000784s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000785s | 0.000756s | 0.000791s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000765s | 0.000781s | 0.000754s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000762s | 0.000773s | 0.000770s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000782s | 0.000771s | 0.000784s | byte equality observed |
| is_object_test.test | 10 | 0.000769s | 0.000786s | 0.000794s | byte equality observed |
| is_pod_test.test | 10 | 0.000766s | 0.000764s | 0.000794s | byte equality observed |
| is_pointer_test.test | 10 | 0.000745s | 0.000783s | 0.000777s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000754s | 0.000767s | 0.000776s | byte equality observed |
| is_reference_test.test | 10 | 0.000775s | 0.000758s | 0.000781s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000787s | 0.000761s | 0.000785s | byte equality observed |
| is_same_test.test | 10 | 0.000775s | 0.000762s | 0.000775s | byte equality observed |
| is_scalar_test.test | 10 | 0.000765s | 0.000759s | 0.000767s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000773s | 0.000787s | 0.000775s | byte equality observed |
| is_signed_test.test | 10 | 0.000789s | 0.000770s | 0.000740s | byte equality observed |
| is_stateless_test.test | 10 | 0.000759s | 0.000764s | 0.000781s | byte equality observed |
| is_swappable_test.test | 10 | 0.000778s | 0.000790s | 0.000759s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000779s | 0.000783s | 0.000786s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000762s | 0.000785s | 0.000758s | byte equality observed |
| is_union_test.test | 10 | 0.000756s | 0.000747s | 0.000758s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000749s | 0.000748s | 0.000748s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000759s | 0.000744s | 0.000750s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000773s | 0.000755s | 0.000777s | byte equality observed |
| is_void_test.test | 10 | 0.000766s | 0.000774s | 0.000777s | byte equality observed |
| is_volatile_test.test | 10 | 0.000767s | 0.000735s | 0.000789s | byte equality observed |
| make_signed_test.test | 10 | 0.000750s | 0.000750s | 0.000785s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000761s | 0.000756s | 0.000789s | byte equality observed |
| make_void_test.test | 10 | 0.000760s | 0.000743s | 0.000774s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000361s | 0.000360s | 0.000793s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000365s | 0.000372s | 0.000797s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000357s | 0.000363s | 0.000802s | byte equality observed |
| negation_test.test | 10 | 0.000761s | 0.000751s | 0.000781s | byte equality observed |
| promote_basic_test.test | 10 | 0.000360s | 0.000353s | 0.000787s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000364s | 0.000364s | 0.000790s | byte equality observed |
| promote_enum_test.test | 10 | 0.000360s | 0.000364s | 0.000782s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000355s | 0.000352s | 0.000747s | byte equality observed |
| rank_test.test | 10 | 0.000760s | 0.000750s | 0.000774s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000766s | 0.000745s | 0.000783s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000778s | 0.000783s | 0.000785s | byte equality observed |
| remove_const_test.test | 10 | 0.000784s | 0.000772s | 0.000741s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000784s | 0.000785s | 0.000776s | byte equality observed |
| remove_cv_test.test | 10 | 0.000782s | 0.000778s | 0.000747s | byte equality observed |
| remove_extent_test.test | 10 | 0.000776s | 0.000757s | 0.000757s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000764s | 0.000774s | 0.000756s | byte equality observed |
| remove_reference_test.test | 10 | 0.000790s | 0.000785s | 0.000766s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000771s | 0.000760s | 0.000779s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000766s | 0.000760s | 0.000778s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000756s | 0.000747s | 0.000772s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000773s | 0.000756s | 0.000779s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000767s | 0.000735s | 0.000763s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000778s | 0.000754s | 0.000770s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000764s | 0.000752s | 0.000770s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000761s | 0.000739s | 0.000764s | byte equality observed |
| type_identity_test.test | 10 | 0.000781s | 0.000771s | 0.000767s | byte equality observed |
| type_traits_test.test | 10 | 0.000358s | 0.000358s | 0.000787s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000801s | 0.000816s | 0.000843s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
