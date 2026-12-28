# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.095404 | 0.273488 | 0.387049 | 0.000976 | 0.001288 | 0.001174 |
| type_traits_test.test | RUN | 0.123212 | 0.276192 | 0.375806 | 0.000486 | 0.000414 | 0.001171 |
| type_identity_test.test | RUN | 0.277982 | 0.918392 | 1.974904 | 0.001260 | 0.001116 | 0.001295 |
| tricky_rvalue_test.test | RUN | 0.084926 | 0.218338 | 0.297822 | 0.001189 | 0.001132 | 0.001098 |
| tricky_partial_spec_test.test | RUN | 0.100253 | 0.301931 | 0.471071 | 0.000937 | 0.001243 | 0.001260 |
| tricky_is_enum_test.test | RUN | 0.077547 | 0.204510 | 0.273944 | 0.001058 | 0.001209 | 0.001203 |
| tricky_incomplete_type_test.test | RUN | 0.127818 | 0.314807 | 0.436977 | 0.001036 | 0.001205 | 0.001225 |
| tricky_function_type_test.test | RUN | 0.105716 | 0.331742 | 0.505792 | 0.001181 | 0.001263 | 0.001257 |
| tricky_add_pointer_test.test | RUN | 0.174865 | 0.555631 | 1.130907 | 0.001236 | 0.001215 | 0.001222 |
| tricky_abstract_type_test.test | RUN | 0.081844 | 0.203600 | 0.279874 | 0.001088 | 0.001256 | 0.001325 |
| remove_volatile_test.test | RUN | 0.236812 | 0.804497 | 1.762764 | 0.001157 | 0.001170 | 0.001286 |
| remove_reference_test.test | RUN | 0.248922 | 0.850147 | 1.848003 | 0.001122 | 0.001164 | 0.001190 |
| remove_pointer_test.test | RUN | 0.264659 | 0.880731 | 1.962479 | 0.001242 | 0.001081 | 0.001242 |
| remove_extent_test.test | RUN | 0.256907 | 0.862279 | 1.864520 | 0.001150 | 0.001181 | 0.001176 |
| remove_cv_test.test | RUN | 0.248222 | 0.848974 | 1.870628 | 0.001131 | 0.001282 | 0.001399 |
| remove_cv_ref_test.test | RUN | 0.569057 | 2.100765 | 4.618242 | 0.001215 | 0.001106 | 0.001310 |
| remove_const_test.test | RUN | 0.242568 | 0.802883 | 1.843073 | 0.001278 | 0.001300 | 0.001298 |
| remove_bounds_test.test | RUN | 0.256973 | 0.849490 | 1.935646 | 0.001130 | 0.001188 | 0.001192 |
| remove_all_extents_test.test | RUN | 0.255594 | 0.855867 | 1.894286 | 0.001142 | 0.001236 | 0.001115 |
| rank_test.test | RUN | 0.082435 | 0.217536 | 0.288773 | 0.001009 | 0.001182 | 0.001146 |
| promote_mpl_test.test | RUN | 0.070829 | 0.190085 | 0.211932 | 0.000497 | 0.000515 | 0.001144 |
| promote_enum_test.test | RUN | 0.015251 | 0.045567 | 0.051465 | 0.000455 | 0.000468 | 0.001175 |
| promote_enum_msvc_bug_test.test | RUN | 0.013383 | 0.039873 | 0.045008 | 0.000482 | 0.000469 | 0.001272 |
| promote_basic_test.test | RUN | 0.017244 | 0.054620 | 0.053056 | 0.000455 | 0.000520 | 0.001144 |
| negation_test.test | RUN | 0.075000 | 0.197311 | 0.259667 | 0.001210 | 0.000972 | 0.000938 |
| mpl_interop_test3.test | RUN | 0.066176 | 0.196088 | 0.200268 | 0.000465 | 0.000420 | 0.001371 |
| mpl_interop_test2.test | RUN | 0.023797 | 0.051617 | 0.053961 | 0.000464 | 0.000487 | 0.001198 |
| mpl_interop_test1.test | RUN | 0.012166 | 0.036249 | 0.040854 | 0.000396 | 0.000482 | 0.001328 |
| make_void_test.test | RUN | 0.083672 | 0.211967 | 0.298744 | 0.001225 | 0.001212 | 0.001254 |
| make_unsigned_test.test | RUN | 0.098018 | 0.285261 | 0.410870 | 0.001112 | 0.001158 | 0.001322 |
| make_signed_test.test | RUN | 0.098179 | 0.281955 | 0.411580 | 0.001080 | 0.001168 | 0.001179 |
| is_volatile_test.test | RUN | 0.085727 | 0.243701 | 0.345046 | 0.001097 | 0.001238 | 0.001288 |
| is_void_test.test | RUN | 0.070064 | 0.220419 | 0.318325 | 0.001272 | 0.001322 | 0.001146 |
| is_virtual_base_of_test.test | RUN | 0.099525 | 0.288715 | 0.419710 | 0.000947 | 0.000964 | 0.001171 |
| is_unsigned_test.test | RUN | 0.085712 | 0.229780 | 0.328069 | 0.001130 | 0.001192 | 0.001165 |
| is_unscoped_enum_test.test | RUN | 0.080103 | 0.214030 | 0.277722 | 0.001101 | 0.001124 | 0.001240 |
| is_union_test.test | RUN | 0.091402 | 0.261369 | 0.396795 | 0.001274 | 0.001343 | 0.001155 |
| is_unbounded_array_test.test | RUN | 0.085235 | 0.225338 | 0.318245 | 0.001234 | 0.001242 | 0.001120 |
| is_trivially_copyable_test.test | RUN | 0.138350 | 0.483504 | 0.797437 | 0.001181 | 0.001280 | 0.001205 |
| is_swappable_test.test | RUN | 0.113329 | 0.358356 | 0.599392 | 0.001194 | 0.001323 | 0.001284 |
| is_stateless_test.test | RUN | 0.129812 | 0.411857 | 0.661331 | 0.001364 | 0.001282 | 0.001264 |
| is_signed_test.test | RUN | 0.087244 | 0.239091 | 0.330976 | 0.001250 | 0.001242 | 0.001165 |
| is_scoped_enum_test.test | RUN | 0.084189 | 0.214950 | 0.281011 | 0.001083 | 0.001320 | 0.001113 |
| is_scalar_test.test | RUN | 0.114348 | 0.373402 | 0.599576 | 0.001080 | 0.001079 | 0.001099 |
| is_same_test.test | RUN | 0.083690 | 0.218145 | 0.297251 | 0.001181 | 0.001263 | 0.001253 |
| is_rvalue_reference_test.test | RUN | 0.087213 | 0.238099 | 0.359782 | 0.001252 | 0.001002 | 0.001389 |
| is_reference_test.test | RUN | 0.088992 | 0.252067 | 0.363840 | 0.001073 | 0.001216 | 0.001157 |
| is_polymorphic_test.test | RUN | 0.093930 | 0.261065 | 0.383450 | 0.001027 | 0.001150 | 0.001023 |
| is_pointer_test.test | RUN | 0.091219 | 0.257730 | 0.382321 | 0.001230 | 0.001126 | 0.001376 |
| is_pod_test.test | RUN | 0.118321 | 0.408396 | 0.698101 | 0.001199 | 0.001145 | 0.001284 |
| is_object_test.test | RUN | 0.080401 | 0.217514 | 0.289162 | 0.001115 | 0.001249 | 0.001103 |
| is_nothrow_swappable_test.test | RUN | 0.123842 | 0.382499 | 0.647664 | 0.001037 | 0.001077 | 0.001287 |
| is_nothrow_move_constructible_test.test | RUN | 0.116171 | 0.394039 | 0.646762 | 0.001300 | 0.001138 | 0.001362 |
| is_nothrow_move_assignable_test.test | RUN | 0.119927 | 0.400265 | 0.664271 | 0.001027 | 0.001300 | 0.001166 |
| is_noncopyable_test.test | RUN | 0.084759 | 0.220296 | 0.310708 | 0.001091 | 0.001173 | 0.001025 |
| is_member_pointer_test.test | RUN | 0.085950 | 0.223814 | 0.292953 | 0.001012 | 0.001119 | 0.001116 |
| is_member_obj_test.test | RUN | 0.083913 | 0.222427 | 0.311407 | 0.001233 | 0.001058 | 0.001124 |
| is_member_func_test.test | RUN | 0.086420 | 0.236133 | 0.344266 | 0.001042 | 0.001118 | 0.001280 |
| is_lvalue_reference_test.test | RUN | 0.088993 | 0.251897 | 0.367025 | 0.001345 | 0.001322 | 0.001234 |
| is_list_constructible_test.test | RUN | 0.104218 | 0.296591 | 0.395773 | 0.001120 | 0.001283 | 0.001324 |
| is_integral_test.test | RUN | 0.105633 | 0.344168 | 0.547537 | 0.001260 | 0.001207 | 0.001199 |
| is_fundamental_test.test | RUN | 0.106061 | 0.359423 | 0.570764 | 0.001018 | 0.001207 | 0.001104 |
| is_function_test.test | RUN | 0.084379 | 0.235254 | 0.335348 | 0.001050 | 0.001176 | 0.001145 |
| is_floating_point_test.test | RUN | 0.089297 | 0.252903 | 0.359244 | 0.001037 | 0.001341 | 0.001246 |
| is_float_test.test | RUN | 0.085536 | 0.253502 | 0.368437 | 0.001222 | 0.001068 | 0.000982 |
| is_final_test.test | RUN | 0.087903 | 0.258956 | 0.387446 | 0.000990 | 0.001122 | 0.001351 |
| is_enum_test.test | RUN | 0.080907 | 0.218796 | 0.300287 | 0.001081 | 0.001088 | 0.001305 |
| is_empty_test.test | RUN | 0.085923 | 0.239109 | 0.328221 | 0.001020 | 0.001352 | 0.001116 |
| is_detected_test.test | RUN | 0.077924 | 0.204712 | 0.270812 | 0.001132 | 0.001269 | 0.001306 |
| is_detected_exact_test.test | RUN | 0.079820 | 0.205123 | 0.280307 | 0.001215 | 0.000872 | 0.001299 |
| is_destructible_test.test | RUN | 0.116150 | 0.395791 | 0.647736 | 0.001135 | 0.001256 | 0.001284 |
| is_default_constr_test.test | RUN | 0.121048 | 0.409678 | 0.643060 | 0.001155 | 0.001280 | 0.001151 |
| is_copy_constructible_test.test | RUN | 0.123689 | 0.428266 | 0.705983 | 0.001268 | 0.001234 | 0.001169 |
| is_copy_assignable_test.test | RUN | 0.125400 | 0.415403 | 0.699791 | 0.001230 | 0.001160 | 0.001256 |
| is_convertible_test.test | RUN | 0.121245 | 0.377859 | 0.565462 | 0.001155 | 0.001229 | 0.001347 |
| is_constructible_test.test | RUN | 0.094894 | 0.277012 | 0.405089 | 0.001078 | 0.001010 | 0.001216 |
| is_const_test.test | RUN | 0.087539 | 0.242127 | 0.337842 | 0.001212 | 0.001207 | 0.001267 |
| is_compound_test.test | RUN | 0.079737 | 0.212074 | 0.273298 | 0.001171 | 0.001254 | 0.001184 |
| is_complex_test.test | RUN | 0.109072 | 0.277448 | 0.379736 | 0.001034 | 0.001272 | 0.001367 |
| is_complete_test.test | RUN | 0.094915 | 0.282753 | 0.428240 | 0.001162 | 0.001033 | 0.001087 |
| is_class_test.test | RUN | 0.090102 | 0.247831 | 0.362777 | 0.001137 | 0.001186 | 0.001237 |
| is_bounded_array_test.test | RUN | 0.082919 | 0.225375 | 0.305699 | 0.001038 | 0.001261 | 0.001238 |
| is_base_of_test.test | RUN | 0.088250 | 0.249891 | 0.354161 | 0.001067 | 0.001183 | 0.001176 |
| is_base_and_derived_test.test | RUN | 0.084737 | 0.245074 | 0.345915 | 0.001070 | 0.001135 | 0.001368 |
| is_assignable_test.test | RUN | 0.105593 | 0.347247 | 0.520683 | 0.001261 | 0.001168 | 0.001312 |
| is_array_test.test | RUN | 0.083464 | 0.237687 | 0.334312 | 0.001042 | 0.001079 | 0.001215 |
| is_arithmetic_test.test | RUN | 0.105879 | 0.351577 | 0.576668 | 0.001061 | 0.001311 | 0.001272 |
| is_abstract_test.test | RUN | 0.209113 | 0.934158 | 2.036897 | 0.001296 | 0.001256 | 0.001339 |
| integral_constant_test.test | RUN | 0.012169 | 0.036188 | 0.039817 | 0.000479 | 0.000526 | 0.001195 |
| has_virtual_destructor_test.test | RUN | 0.091900 | 0.271686 | 0.408889 | 0.000839 | 0.001281 | 0.001271 |
| has_unary_plus_test.test | RUN | 0.183201 | 0.988660 | 1.462673 | 0.001249 | 0.001313 | 0.001372 |
| has_unary_minus_test.test | RUN | 0.185234 | 0.947099 | 1.469981 | 0.001072 | 0.001270 | 0.001353 |
| has_trivial_move_constructor_test.test | RUN | 0.123431 | 0.426406 | 0.698534 | 0.001214 | 0.001186 | 0.001418 |
| has_trivial_move_assign_test.test | RUN | 0.121038 | 0.406118 | 0.672779 | 0.001044 | 0.001357 | 0.001211 |
| has_trivial_destructor_test.test | RUN | 0.118274 | 0.403889 | 0.673488 | 0.001214 | 0.001154 | 0.001178 |
| has_trivial_copy_test.test | RUN | 0.126295 | 0.433019 | 0.720298 | 0.001206 | 0.001356 | 0.001286 |
| has_trivial_constr_test.test | RUN | 0.126087 | 0.435759 | 0.725909 | 0.001046 | 0.001384 | 0.001167 |
| has_trivial_assign_test.test | RUN | 0.126989 | 0.432108 | 0.708918 | 0.001075 | 0.001338 | 0.001276 |
| has_right_shift_test.test | RUN | 0.195162 | 0.798289 | 1.559962 | 0.001321 | 0.001147 | 0.001224 |
| has_right_shift_assign_test.test | RUN | 0.184935 | 0.751713 | 1.465763 | 0.001105 | 0.001301 | 0.001300 |
| has_prefix_classes3_test.test | RUN | 0.130602 | 0.449773 | 0.753065 | 0.001135 | 0.001300 | 0.001328 |
| has_prefix_classes2_test.test | RUN | 0.131628 | 0.445208 | 0.736595 | 0.001078 | 0.001246 | 0.001486 |
| has_prefix_classes1_test.test | RUN | 0.132377 | 0.452651 | 0.716118 | 0.001145 | 0.000920 | 0.001316 |
| has_prefix_classes0_test.test | RUN | 0.128986 | 0.444350 | 0.740958 | 0.001216 | 0.001170 | 0.001295 |
| has_pre_increment_test.test | RUN | 0.186204 | 0.978898 | 1.459920 | 0.001084 | 0.001151 | 0.001190 |
| has_pre_decrement_test.test | RUN | 0.185218 | 0.967022 | 1.448773 | 0.001015 | 0.001083 | 0.001399 |
| has_postfix_classes3_test.test | RUN | 0.133973 | 0.446689 | 0.760619 | 0.001092 | 0.001170 | 0.001300 |
| has_postfix_classes2_test.test | RUN | 0.127708 | 0.446198 | 0.728348 | 0.001217 | 0.001150 | 0.001273 |
| has_postfix_classes1_test.test | RUN | 0.136636 | 0.453905 | 0.746083 | 0.001112 | 0.001348 | 0.001452 |
| has_postfix_classes0_test.test | RUN | 0.134772 | 0.449628 | 0.753257 | 0.001105 | 0.001299 | 0.001227 |
| has_post_increment_test.test | RUN | 0.187522 | 0.959662 | 1.471483 | 0.001054 | 0.001171 | 0.001167 |
| has_post_decrement_test.test | RUN | 0.185679 | 0.970108 | 1.497522 | 0.001222 | 0.001206 | 0.001190 |
| has_plus_test.test | RUN | 0.189096 | 0.738034 | 1.465099 | 0.001135 | 0.001218 | 0.001206 |
| has_plus_assign_test.test | RUN | 0.196262 | 0.755536 | 1.446679 | 0.001072 | 0.001177 | 0.001077 |
| has_operator_new_test.test | RUN | 0.122502 | 0.390339 | 0.625754 | 0.001129 | 0.001343 | 0.001275 |
| has_nothrow_destructor_test.test | RUN | 0.125990 | 0.438565 | 0.697327 | 0.001046 | 0.001181 | 0.001244 |
| has_nothrow_copy_test.test | RUN | 0.121449 | 0.415968 | 0.701119 | 0.001162 | 0.001271 | 0.001202 |
| has_nothrow_constr_test.test | RUN | 0.119046 | 0.392433 | 0.669393 | 0.000919 | 0.001198 | 0.001264 |
| has_nothrow_assign_test.test | RUN | 0.119292 | 0.405804 | 0.673145 | 0.001131 | 0.001275 | 0.001118 |
| has_not_equal_to_test.test | RUN | 0.190100 | 0.969714 | 1.464584 | 0.001296 | 0.001405 | 0.001234 |
| has_negate_test.test | RUN | 0.178422 | 0.720607 | 1.425985 | 0.001096 | 0.001229 | 0.001420 |
| has_multiplies_test.test | RUN | 0.187132 | 0.759338 | 1.442727 | 0.001144 | 0.001145 | 0.001192 |
| has_multiplies_assign_test.test | RUN | 0.180102 | 0.750467 | 1.466780 | 0.001139 | 0.001286 | 0.001171 |
| has_modulus_test.test | RUN | 0.185318 | 0.744161 | 1.421137 | 0.000858 | 0.001142 | 0.001331 |
| has_modulus_assign_test.test | RUN | 0.185756 | 0.751957 | 1.491633 | 0.001198 | 0.001218 | 0.001273 |
| has_minus_test.test | RUN | 0.193139 | 0.762130 | 1.445980 | 0.001044 | 0.001302 | 0.001146 |
| has_minus_assign_test.test | RUN | 0.191882 | 0.755280 | 1.505864 | 0.001139 | 0.001299 | 0.001206 |
| has_logical_or_test.test | RUN | 0.185862 | 0.753417 | 1.452566 | 0.001053 | 0.001185 | 0.001401 |
| has_logical_not_test.test | RUN | 0.179277 | 0.738490 | 1.436399 | 0.001152 | 0.001383 | 0.001273 |
| has_logical_and_test.test | RUN | 0.190636 | 0.752599 | 1.465499 | 0.001050 | 0.001235 | 0.001102 |
| has_less_test.test | RUN | 0.183629 | 0.960316 | 1.452897 | 0.001141 | 0.001297 | 0.001146 |
| has_less_equal_test.test | RUN | 0.188624 | 0.965820 | 1.460281 | 0.001183 | 0.001263 | 0.001304 |
| has_left_shift_test.test | RUN | 0.204452 | 0.957222 | 1.830588 | 0.001095 | 0.001322 | 0.001164 |
| has_left_shift_assign_test.test | RUN | 0.187948 | 0.743054 | 1.459551 | 0.001035 | 0.001221 | 0.001286 |
| has_greater_test.test | RUN | 0.185087 | 0.958563 | 1.457554 | 0.001190 | 0.001242 | 0.001235 |
| has_greater_equal_test.test | RUN | 0.188954 | 0.991735 | 1.471354 | 0.001087 | 0.001159 | 0.001231 |
| has_equal_to_test.test | RUN | 0.182998 | 0.972317 | 1.487364 | 0.001133 | 0.001182 | 0.001416 |
| has_divides_test.test | RUN | 0.187636 | 0.744494 | 1.448435 | 0.001060 | 0.001282 | 0.001225 |
| has_divides_assign_test.test | RUN | 0.187309 | 0.755305 | 1.462470 | 0.001075 | 0.001381 | 0.001205 |
| has_dereference_test.test | RUN | 0.181258 | 0.730412 | 1.380748 | 0.001190 | 0.001365 | 0.001306 |
| has_complement_test.test | RUN | 0.182395 | 0.975856 | 1.422463 | 0.001137 | 0.001365 | 0.001240 |
| has_bit_xor_test.test | RUN | 0.184526 | 0.745830 | 1.471255 | 0.001065 | 0.001311 | 0.001145 |
| has_bit_xor_assign_test.test | RUN | 0.187505 | 0.749768 | 1.453794 | 0.001059 | 0.001297 | 0.001074 |
| has_bit_or_test.test | RUN | 0.187253 | 0.749340 | 1.437202 | 0.001140 | 0.001231 | 0.001180 |
| has_bit_or_assign_test.test | RUN | 0.185950 | 0.744849 | 1.435816 | 0.001152 | 0.001368 | 0.001249 |
| has_bit_and_test.test | RUN | 0.184004 | 0.749255 | 1.488466 | 0.001062 | 0.001303 | 0.001124 |
| has_bit_and_assign_test.test | RUN | 0.188385 | 0.766518 | 1.470176 | 0.001186 | 0.001292 | 0.001185 |
| has_binary_classes9_test.test | RUN | 0.207464 | 0.908970 | 1.635440 | 0.001219 | 0.001312 | 0.001200 |
| has_binary_classes8_test.test | RUN | 0.199658 | 0.891930 | 1.654957 | 0.001174 | 0.001307 | 0.001476 |
| has_binary_classes7_test.test | RUN | 0.200763 | 0.892845 | 1.650882 | 0.001127 | 0.001248 | 0.001200 |
| has_binary_classes6_test.test | RUN | 0.198425 | 0.867467 | 1.651010 | 0.001119 | 0.001380 | 0.001354 |
| has_binary_classes5_test.test | RUN | 0.199181 | 0.886350 | 1.658568 | 0.001253 | 0.001239 | 0.001138 |
| has_binary_classes4_test.test | RUN | 0.204555 | 0.886936 | 1.671516 | 0.001155 | 0.001222 | 0.001269 |
| has_binary_classes3_test.test | RUN | 0.201928 | 0.904018 | 1.668251 | 0.001150 | 0.001224 | 0.001133 |
| has_binary_classes2_test.test | RUN | 0.202308 | 0.913899 | 1.663357 | 0.001193 | 0.001208 | 0.001171 |
| has_binary_classes1_test.test | RUN | 0.196579 | 0.914378 | 1.637887 | 0.001012 | 0.001309 | 0.001347 |
| has_binary_classes0_test.test | RUN | 0.202651 | 0.923700 | 1.624747 | 0.001077 | 0.001198 | 0.001168 |
| function_traits_test.test | RUN | 0.090801 | 0.240325 | 0.342801 | 0.001117 | 0.001299 | 0.001263 |
| floating_point_promotion_test.test | RUN | 0.083532 | 0.237674 | 0.327654 | 0.001228 | 0.001256 | 0.001135 |
| extent_test.test | RUN | 0.086983 | 0.241960 | 0.347190 | 0.001114 | 0.001192 | 0.001080 |
| enable_if_test.test | RUN | 0.080161 | 0.198903 | 0.258170 | 0.001104 | 0.001163 | 0.001239 |
| disjunction_test.test | RUN | 0.081800 | 0.211110 | 0.281418 | 0.001148 | 0.001221 | 0.001240 |
| detected_test.test | RUN | 0.080553 | 0.195514 | 0.260682 | 0.001229 | 0.001159 | 0.001256 |
| detected_or_test.test | RUN | 0.078832 | 0.214052 | 0.278355 | 0.001064 | 0.001200 | 0.001294 |
| decay_test.test | RUN | 0.240465 | 0.807951 | 1.598134 | 0.001242 | 0.001248 | 0.001318 |
| cxx14_aliases_test.test | RUN | 0.132491 | 0.313620 | 0.450596 | 0.001250 | 0.001267 | 0.001069 |
| copy_reference_test.test | RUN | 0.081216 | 0.209544 | 0.281675 | 0.001036 | 0.001130 | 0.000820 |
| copy_cv_test.test | RUN | 0.084533 | 0.222622 | 0.304117 | 0.001107 | 0.001213 | 0.001223 |
| copy_cv_ref_test.test | RUN | 0.119829 | 0.373445 | 0.647025 | 0.001216 | 0.001158 | 0.001174 |
| conjunction_test.test | RUN | 0.080879 | 0.208456 | 0.287341 | 0.001133 | 0.001369 | 0.001093 |
| conditional_test.test | RUN | 0.078472 | 0.213095 | 0.279333 | 0.001039 | 0.001173 | 0.001174 |
| common_type_test.test | RUN | 0.111360 | 0.324078 | 0.520940 | 0.001023 | 0.001502 | 0.001160 |
| common_type_sfinae_test.test | RUN | 0.079101 | 0.198456 | 0.258449 | 0.001172 | 0.001308 | 0.001291 |
| common_type_sfinae2_test.test | RUN | 0.083987 | 0.213266 | 0.277197 | 0.001091 | 0.001063 | 0.001178 |
| common_type_6_test.test | RUN | 0.085652 | 0.216858 | 0.287330 | 0.001201 | 0.001180 | 0.001121 |
| common_type_5_test.test | RUN | 0.086404 | 0.214687 | 0.283652 | 0.001069 | 0.001343 | 0.001197 |
| common_type_4_test.test | RUN | 0.087974 | 0.236249 | 0.340776 | 0.001251 | 0.001134 | 0.001143 |
| common_type_3_test.test | RUN | 0.077955 | 0.198376 | 0.254235 | 0.001042 | 0.001236 | 0.001323 |
| common_type_2_test.test | RUN | 0.109973 | 0.324189 | 0.521353 | 0.001097 | 0.001251 | 0.001198 |
| alignment_of_test.test | RUN | 0.088510 | 0.257056 | 0.337181 | 0.001128 | 0.001376 | 0.001286 |
| alignment_of_a2_test.test | RUN | 0.085561 | 0.255929 | 0.345713 | 0.001147 | 0.001160 | 0.001462 |
| aligned_storage_test.test | RUN | 0.088531 | 0.253213 | 0.318796 | 0.001158 | 0.001211 | 0.001284 |
| aligned_storage_empy_test.test | RUN | 0.102047 | 0.286169 | 0.437492 | 0.001186 | 0.001256 | 0.001330 |
| aligned_storage_a2_test.test | RUN | 0.092490 | 0.246617 | 0.324687 | 0.001153 | 0.001342 | 0.001247 |
| add_volatile_test.test | RUN | 0.216559 | 0.719192 | 1.490709 | 0.001308 | 0.001324 | 0.001223 |
| add_rvalue_reference_test.test | RUN | 0.243136 | 0.814537 | 1.699366 | 0.001113 | 0.001139 | 0.001171 |
| add_reference_test.test | RUN | 0.237082 | 0.806433 | 1.685215 | 0.001113 | 0.001251 | 0.001205 |
| add_pointer_test.test | RUN | 0.143356 | 0.455042 | 0.898586 | 0.001125 | 0.001055 | 0.001342 |
| add_lvalue_reference_test.test | RUN | 0.239020 | 0.791082 | 1.649421 | 0.001209 | 0.001167 | 0.001264 |
| add_cv_test.test | RUN | 0.222734 | 0.754260 | 1.588611 | 0.001106 | 0.001253 | 0.001290 |
| add_const_test.test | RUN | 0.225884 | 0.751904 | 1.594319 | 0.000977 | 0.001052 | 0.001137 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.075865 | 0.197307 | 0.258069 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.077057 | 0.201675 | 0.263442 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.072978 | 0.189692 | 0.251231 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.075197 | 0.192296 | 0.246864 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.076180 | 0.191043 | 0.249091 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.073365 | 0.190618 | 0.241035 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.075436 | 0.188725 | 0.243843 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.074990 | 0.190746 | 0.246018 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.074612 | 0.183090 | 0.248593 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.074202 | 0.182860 | 0.246782 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.073834 | 0.188852 | 0.251919 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.077978 | 0.192555 | 0.243706 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.077870 | 0.195086 | 0.248869 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.077802 | 0.190716 | 0.246861 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.075393 | 0.190118 | 0.248205 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.076730 | 0.192009 | 0.243315 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.078246 | 0.190277 | 0.248847 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.076569 | 0.192464 | 0.254014 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.074819 | 0.195253 | 0.244931 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.075477 | 0.190370 | 0.247694 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.076563 | 0.188608 | 0.249966 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.077091 | 0.191448 | 0.251663 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.119989 | 0.406508 | 0.681996 | 0.001118 | 0.001496 | 0.001273 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.119362 | 0.418354 | 0.668000 | 0.001203 | 0.001395 | 0.001176 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.120652 | 0.421412 | 0.691657 | 0.000804 | 0.000864 | 0.000853 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.120152 | 0.397121 | 0.673814 | 0.001231 | 0.000884 | 0.000866 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.090991 | 0.313419 | 0.446415 | 0.000823 | 0.000892 | 0.000938 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.990×, 1.010× | 1.002× |
| clang | 1.034× | 1.035×, 1.033× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000794s | 0.000759s | 0.000776s | byte equality observed |
| add_cv_test.test | 10 | 0.000812s | 0.000776s | 0.000765s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000784s | 0.000768s | 0.000764s | byte equality observed |
| add_pointer_test.test | 10 | 0.000778s | 0.000761s | 0.000778s | byte equality observed |
| add_reference_test.test | 10 | 0.000774s | 0.000769s | 0.000763s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000766s | 0.000787s | 0.000763s | byte equality observed |
| add_volatile_test.test | 10 | 0.000766s | 0.000785s | 0.000784s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000825s | 0.000824s | 0.000815s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000775s | 0.000759s | 0.000789s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000830s | 0.000838s | 0.000819s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000791s | 0.000777s | 0.000772s | byte equality observed |
| alignment_of_test.test | 10 | 0.000767s | 0.000789s | 0.000752s | byte equality observed |
| common_type_2_test.test | 10 | 0.000775s | 0.000798s | 0.000753s | byte equality observed |
| common_type_3_test.test | 10 | 0.000750s | 0.000809s | 0.000764s | byte equality observed |
| common_type_4_test.test | 10 | 0.000766s | 0.000800s | 0.000758s | byte equality observed |
| common_type_5_test.test | 10 | 0.000762s | 0.000795s | 0.000759s | byte equality observed |
| common_type_6_test.test | 10 | 0.000764s | 0.000807s | 0.000765s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000786s | 0.000802s | 0.000765s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000786s | 0.000810s | 0.000783s | byte equality observed |
| common_type_test.test | 10 | 0.000764s | 0.000783s | 0.000777s | byte equality observed |
| conditional_test.test | 10 | 0.000762s | 0.000760s | 0.000765s | byte equality observed |
| conjunction_test.test | 10 | 0.000761s | 0.000769s | 0.000782s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000747s | 0.000780s | 0.000797s | byte equality observed |
| copy_cv_test.test | 10 | 0.000757s | 0.000783s | 0.000779s | byte equality observed |
| copy_reference_test.test | 10 | 0.000767s | 0.000787s | 0.000774s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000765s | 0.000758s | 0.000773s | byte equality observed |
| decay_test.test | 10 | 0.000780s | 0.000791s | 0.000788s | byte equality observed |
| detected_or_test.test | 10 | 0.000768s | 0.000785s | 0.000744s | byte equality observed |
| detected_test.test | 10 | 0.000777s | 0.000772s | 0.000779s | byte equality observed |
| disjunction_test.test | 10 | 0.000783s | 0.000787s | 0.000767s | byte equality observed |
| enable_if_test.test | 10 | 0.000757s | 0.000802s | 0.000747s | byte equality observed |
| extent_test.test | 10 | 0.000781s | 0.000815s | 0.000777s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000760s | 0.000787s | 0.000785s | byte equality observed |
| function_traits_test.test | 10 | 0.000763s | 0.000760s | 0.000786s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000752s | 0.000788s | 0.000764s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000771s | 0.000771s | 0.000781s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000793s | 0.000765s | 0.000769s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000757s | 0.000780s | 0.000781s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000769s | 0.000794s | 0.000779s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000761s | 0.000773s | 0.000756s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000767s | 0.000764s | 0.000788s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000773s | 0.000776s | 0.000813s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000779s | 0.000762s | 0.000782s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000771s | 0.000751s | 0.000775s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000767s | 0.000763s | 0.000762s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000762s | 0.000744s | 0.000765s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000776s | 0.000764s | 0.000788s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000768s | 0.000773s | 0.000815s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000768s | 0.000748s | 0.000787s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000777s | 0.000769s | 0.000779s | byte equality observed |
| has_complement_test.test | 10 | 0.000756s | 0.000756s | 0.000763s | byte equality observed |
| has_dereference_test.test | 10 | 0.000780s | 0.000784s | 0.000765s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000781s | 0.000797s | 0.000796s | byte equality observed |
| has_divides_test.test | 10 | 0.000775s | 0.000763s | 0.000809s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000766s | 0.000757s | 0.000800s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000782s | 0.000784s | 0.000806s | byte equality observed |
| has_greater_test.test | 10 | 0.000760s | 0.000781s | 0.000781s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000784s | 0.000790s | 0.000784s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000783s | 0.000775s | 0.000789s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000789s | 0.000773s | 0.000782s | byte equality observed |
| has_less_test.test | 10 | 0.000775s | 0.000782s | 0.000789s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000763s | 0.000768s | 0.000772s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000799s | 0.000817s | 0.000767s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000779s | 0.000800s | 0.000797s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000785s | 0.000784s | 0.000788s | byte equality observed |
| has_minus_test.test | 10 | 0.000782s | 0.000795s | 0.000777s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000784s | 0.000808s | 0.000782s | byte equality observed |
| has_modulus_test.test | 10 | 0.000762s | 0.000771s | 0.000781s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000773s | 0.000771s | 0.000791s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000762s | 0.000769s | 0.000786s | byte equality observed |
| has_negate_test.test | 10 | 0.000771s | 0.000780s | 0.000784s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000769s | 0.000791s | 0.000752s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000777s | 0.000796s | 0.000766s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000774s | 0.000791s | 0.000778s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000770s | 0.000775s | 0.000743s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000757s | 0.000768s | 0.000759s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000766s | 0.000772s | 0.000766s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000779s | 0.000780s | 0.000772s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000774s | 0.000755s | 0.000786s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000763s | 0.000791s | 0.000753s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000798s | 0.000773s | 0.000754s | byte equality observed |
| has_plus_test.test | 10 | 0.000782s | 0.000753s | 0.000759s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000770s | 0.000777s | 0.000779s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000757s | 0.000765s | 0.000782s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000763s | 0.000782s | 0.000784s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000753s | 0.000767s | 0.000787s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000759s | 0.000780s | 0.000773s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000756s | 0.000787s | 0.000781s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000750s | 0.000791s | 0.000770s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000757s | 0.000760s | 0.000786s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000765s | 0.000771s | 0.000757s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000774s | 0.000770s | 0.000778s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000764s | 0.000788s | 0.000773s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000762s | 0.000783s | 0.000769s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000780s | 0.000808s | 0.000759s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000750s | 0.000781s | 0.000767s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000787s | 0.000807s | 0.000839s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000808s | 0.000816s | 0.000803s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000804s | 0.000810s | 0.000833s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000789s | 0.000767s | 0.000777s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000781s | 0.000794s | 0.000740s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000765s | 0.000781s | 0.000759s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000778s | 0.000781s | 0.000754s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000785s | 0.000807s | 0.000771s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000785s | 0.000759s | 0.000773s | byte equality observed |
| integral_constant_test.test | 10 | 0.000360s | 0.000362s | 0.000754s | byte equality observed |
| is_abstract_test.test | 10 | 0.000775s | 0.000782s | 0.000764s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000763s | 0.000772s | 0.000744s | byte equality observed |
| is_array_test.test | 10 | 0.000780s | 0.000766s | 0.000761s | byte equality observed |
| is_assignable_test.test | 10 | 0.000799s | 0.000804s | 0.000775s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000796s | 0.000765s | 0.000770s | byte equality observed |
| is_base_of_test.test | 10 | 0.000792s | 0.000798s | 0.000785s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000767s | 0.000768s | 0.000807s | byte equality observed |
| is_class_test.test | 10 | 0.000768s | 0.000757s | 0.000783s | byte equality observed |
| is_complete_test.test | 10 | 0.000782s | 0.000783s | 0.000750s | byte equality observed |
| is_complex_test.test | 10 | 0.000783s | 0.000752s | 0.000741s | byte equality observed |
| is_compound_test.test | 10 | 0.000785s | 0.000787s | 0.000775s | byte equality observed |
| is_const_test.test | 10 | 0.000758s | 0.000772s | 0.000790s | byte equality observed |
| is_constructible_test.test | 10 | 0.000752s | 0.000778s | 0.000771s | byte equality observed |
| is_convertible_test.test | 10 | 0.000772s | 0.000766s | 0.000761s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000744s | 0.000775s | 0.000786s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000774s | 0.000766s | 0.000779s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000762s | 0.000788s | 0.000772s | byte equality observed |
| is_destructible_test.test | 10 | 0.000781s | 0.000801s | 0.000750s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000793s | 0.000772s | 0.000775s | byte equality observed |
| is_detected_test.test | 10 | 0.000782s | 0.000784s | 0.000758s | byte equality observed |
| is_empty_test.test | 10 | 0.000762s | 0.000762s | 0.000760s | byte equality observed |
| is_enum_test.test | 10 | 0.000756s | 0.000769s | 0.000764s | byte equality observed |
| is_final_test.test | 10 | 0.000762s | 0.000785s | 0.000745s | byte equality observed |
| is_float_test.test | 10 | 0.000772s | 0.000797s | 0.000762s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000747s | 0.000783s | 0.000765s | byte equality observed |
| is_function_test.test | 10 | 0.000757s | 0.000754s | 0.000792s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000760s | 0.000767s | 0.000805s | byte equality observed |
| is_integral_test.test | 10 | 0.000748s | 0.000755s | 0.000746s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000753s | 0.000768s | 0.000764s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000793s | 0.000757s | 0.000767s | byte equality observed |
| is_member_func_test.test | 10 | 0.000760s | 0.000742s | 0.000756s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000767s | 0.000743s | 0.000775s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000770s | 0.000760s | 0.000750s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000776s | 0.000776s | 0.000774s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000751s | 0.000773s | 0.000780s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000759s | 0.000764s | 0.000789s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000761s | 0.000764s | 0.000797s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000760s | 0.000759s | 0.000814s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000785s | 0.000759s | 0.000753s | byte equality observed |
| is_object_test.test | 10 | 0.000779s | 0.000761s | 0.000771s | byte equality observed |
| is_pod_test.test | 10 | 0.000784s | 0.000763s | 0.000771s | byte equality observed |
| is_pointer_test.test | 10 | 0.000747s | 0.000761s | 0.000786s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000753s | 0.000775s | 0.000732s | byte equality observed |
| is_reference_test.test | 10 | 0.000760s | 0.000755s | 0.000752s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000770s | 0.000777s | 0.000794s | byte equality observed |
| is_same_test.test | 10 | 0.000784s | 0.000773s | 0.000777s | byte equality observed |
| is_scalar_test.test | 10 | 0.000761s | 0.000751s | 0.000805s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000758s | 0.000784s | 0.000793s | byte equality observed |
| is_signed_test.test | 10 | 0.000770s | 0.000776s | 0.000784s | byte equality observed |
| is_stateless_test.test | 10 | 0.000771s | 0.000757s | 0.000783s | byte equality observed |
| is_swappable_test.test | 10 | 0.000774s | 0.000792s | 0.000770s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000782s | 0.000783s | 0.000796s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000772s | 0.000787s | 0.000785s | byte equality observed |
| is_union_test.test | 10 | 0.000782s | 0.000784s | 0.000760s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000762s | 0.000775s | 0.000759s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000757s | 0.000764s | 0.000763s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000795s | 0.000788s | 0.000769s | byte equality observed |
| is_void_test.test | 10 | 0.000789s | 0.000746s | 0.000795s | byte equality observed |
| is_volatile_test.test | 10 | 0.000767s | 0.000787s | 0.000773s | byte equality observed |
| make_signed_test.test | 10 | 0.000773s | 0.000761s | 0.000783s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000768s | 0.000781s | 0.000766s | byte equality observed |
| make_void_test.test | 10 | 0.000782s | 0.000774s | 0.000773s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000363s | 0.000369s | 0.000790s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000367s | 0.000365s | 0.000793s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000359s | 0.000357s | 0.000762s | byte equality observed |
| negation_test.test | 10 | 0.000767s | 0.000777s | 0.000780s | byte equality observed |
| promote_basic_test.test | 10 | 0.000361s | 0.000368s | 0.000754s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000368s | 0.000364s | 0.000728s | byte equality observed |
| promote_enum_test.test | 10 | 0.000362s | 0.000362s | 0.000776s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000359s | 0.000356s | 0.000773s | byte equality observed |
| rank_test.test | 10 | 0.000765s | 0.000771s | 0.000771s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000769s | 0.000779s | 0.000772s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000761s | 0.000732s | 0.000768s | byte equality observed |
| remove_const_test.test | 10 | 0.000772s | 0.000743s | 0.000783s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000760s | 0.000735s | 0.000767s | byte equality observed |
| remove_cv_test.test | 10 | 0.000759s | 0.000755s | 0.000788s | byte equality observed |
| remove_extent_test.test | 10 | 0.000756s | 0.000772s | 0.000782s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000764s | 0.000764s | 0.000793s | byte equality observed |
| remove_reference_test.test | 10 | 0.000777s | 0.000762s | 0.000801s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000767s | 0.000757s | 0.000784s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000761s | 0.000759s | 0.000784s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000769s | 0.000775s | 0.000792s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000770s | 0.000747s | 0.000768s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000783s | 0.000785s | 0.000781s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000766s | 0.000782s | 0.000777s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000752s | 0.000760s | 0.000782s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000755s | 0.000755s | 0.000786s | byte equality observed |
| type_identity_test.test | 10 | 0.000784s | 0.000766s | 0.000770s | byte equality observed |
| type_traits_test.test | 10 | 0.000362s | 0.000367s | 0.000758s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000806s | 0.000836s | 0.000832s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
