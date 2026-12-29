# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.100597 | 0.273869 | 0.399353 | 0.001336 | 0.001232 | 0.001191 |
| type_traits_test.test | RUN | 0.129148 | 0.277962 | 0.381358 | 0.000404 | 0.000414 | 0.001114 |
| type_identity_test.test | RUN | 0.286192 | 0.945575 | 2.074114 | 0.000949 | 0.001233 | 0.001348 |
| tricky_rvalue_test.test | RUN | 0.088566 | 0.217533 | 0.302134 | 0.001246 | 0.001451 | 0.001170 |
| tricky_partial_spec_test.test | RUN | 0.108743 | 0.307048 | 0.483989 | 0.001206 | 0.001408 | 0.001329 |
| tricky_is_enum_test.test | RUN | 0.088070 | 0.206861 | 0.285923 | 0.001325 | 0.001177 | 0.001415 |
| tricky_incomplete_type_test.test | RUN | 0.136585 | 0.320994 | 0.481514 | 0.001000 | 0.001286 | 0.001294 |
| tricky_function_type_test.test | RUN | 0.114471 | 0.331905 | 0.542099 | 0.001161 | 0.001072 | 0.001312 |
| tricky_add_pointer_test.test | RUN | 0.184525 | 0.578249 | 1.169604 | 0.001300 | 0.001213 | 0.001382 |
| tricky_abstract_type_test.test | RUN | 0.090358 | 0.211225 | 0.301059 | 0.001114 | 0.001149 | 0.001273 |
| remove_volatile_test.test | RUN | 0.247299 | 0.822880 | 1.858447 | 0.001153 | 0.001224 | 0.001196 |
| remove_reference_test.test | RUN | 0.252980 | 0.868989 | 1.929964 | 0.001342 | 0.001473 | 0.001288 |
| remove_pointer_test.test | RUN | 0.268407 | 0.879465 | 2.050877 | 0.001223 | 0.001152 | 0.001321 |
| remove_extent_test.test | RUN | 0.262941 | 0.870857 | 1.914237 | 0.001334 | 0.001274 | 0.001391 |
| remove_cv_test.test | RUN | 0.254324 | 0.869807 | 1.979192 | 0.001194 | 0.001206 | 0.001286 |
| remove_cv_ref_test.test | RUN | 0.597846 | 2.144417 | 4.683688 | 0.001456 | 0.001111 | 0.001254 |
| remove_const_test.test | RUN | 0.254196 | 0.816339 | 1.868660 | 0.001251 | 0.001251 | 0.001358 |
| remove_bounds_test.test | RUN | 0.268135 | 0.859397 | 1.996176 | 0.001206 | 0.001280 | 0.001290 |
| remove_all_extents_test.test | RUN | 0.263506 | 0.866463 | 1.876525 | 0.001153 | 0.001246 | 0.001163 |
| rank_test.test | RUN | 0.088066 | 0.219027 | 0.319564 | 0.001096 | 0.001122 | 0.001138 |
| promote_mpl_test.test | RUN | 0.076850 | 0.191958 | 0.227959 | 0.000469 | 0.000463 | 0.001248 |
| promote_enum_test.test | RUN | 0.016899 | 0.045205 | 0.055993 | 0.000483 | 0.000456 | 0.001210 |
| promote_enum_msvc_bug_test.test | RUN | 0.013670 | 0.037755 | 0.049387 | 0.000476 | 0.000498 | 0.001165 |
| promote_basic_test.test | RUN | 0.020234 | 0.054727 | 0.059342 | 0.000439 | 0.000463 | 0.001239 |
| negation_test.test | RUN | 0.084953 | 0.203971 | 0.291272 | 0.001247 | 0.001116 | 0.000967 |
| mpl_interop_test3.test | RUN | 0.067181 | 0.195806 | 0.213834 | 0.000481 | 0.000482 | 0.001248 |
| mpl_interop_test2.test | RUN | 0.024652 | 0.052685 | 0.058839 | 0.000463 | 0.000515 | 0.001199 |
| mpl_interop_test1.test | RUN | 0.012877 | 0.037268 | 0.036710 | 0.000418 | 0.000448 | 0.001342 |
| make_void_test.test | RUN | 0.091012 | 0.214756 | 0.313375 | 0.001428 | 0.001292 | 0.001234 |
| make_unsigned_test.test | RUN | 0.107449 | 0.285968 | 0.437015 | 0.001205 | 0.000910 | 0.001060 |
| make_signed_test.test | RUN | 0.105411 | 0.287408 | 0.435691 | 0.001073 | 0.001379 | 0.001160 |
| is_volatile_test.test | RUN | 0.093378 | 0.245801 | 0.359546 | 0.001288 | 0.001249 | 0.001194 |
| is_void_test.test | RUN | 0.091542 | 0.230059 | 0.325424 | 0.001397 | 0.001337 | 0.001088 |
| is_virtual_base_of_test.test | RUN | 0.106863 | 0.293427 | 0.465889 | 0.001128 | 0.001145 | 0.001333 |
| is_unsigned_test.test | RUN | 0.093359 | 0.233113 | 0.347525 | 0.001143 | 0.001053 | 0.001199 |
| is_unscoped_enum_test.test | RUN | 0.090107 | 0.210755 | 0.296225 | 0.001262 | 0.001156 | 0.001291 |
| is_union_test.test | RUN | 0.099475 | 0.269943 | 0.409894 | 0.001194 | 0.001212 | 0.001183 |
| is_unbounded_array_test.test | RUN | 0.094157 | 0.229501 | 0.337705 | 0.001151 | 0.001300 | 0.001297 |
| is_trivially_copyable_test.test | RUN | 0.150351 | 0.474283 | 0.805328 | 0.001154 | 0.001294 | 0.001188 |
| is_swappable_test.test | RUN | 0.123771 | 0.354413 | 0.597845 | 0.001193 | 0.001263 | 0.001307 |
| is_stateless_test.test | RUN | 0.133530 | 0.407495 | 0.679687 | 0.001215 | 0.001215 | 0.001208 |
| is_signed_test.test | RUN | 0.089358 | 0.236526 | 0.345083 | 0.001189 | 0.000954 | 0.001266 |
| is_scoped_enum_test.test | RUN | 0.090671 | 0.209740 | 0.271576 | 0.001268 | 0.001197 | 0.001379 |
| is_scalar_test.test | RUN | 0.119657 | 0.381598 | 0.604360 | 0.001124 | 0.001179 | 0.001364 |
| is_same_test.test | RUN | 0.090561 | 0.227477 | 0.322109 | 0.001234 | 0.001178 | 0.000955 |
| is_rvalue_reference_test.test | RUN | 0.095524 | 0.250304 | 0.375546 | 0.001172 | 0.001175 | 0.001146 |
| is_reference_test.test | RUN | 0.097868 | 0.249181 | 0.370802 | 0.001130 | 0.001090 | 0.001398 |
| is_polymorphic_test.test | RUN | 0.100499 | 0.264883 | 0.393759 | 0.001105 | 0.001228 | 0.001296 |
| is_pointer_test.test | RUN | 0.096746 | 0.262911 | 0.378449 | 0.001486 | 0.001316 | 0.001212 |
| is_pod_test.test | RUN | 0.129144 | 0.412952 | 0.703511 | 0.001152 | 0.001258 | 0.001354 |
| is_object_test.test | RUN | 0.087653 | 0.220918 | 0.313974 | 0.001099 | 0.001206 | 0.001179 |
| is_nothrow_swappable_test.test | RUN | 0.134398 | 0.395890 | 0.648094 | 0.001126 | 0.001299 | 0.001290 |
| is_nothrow_move_constructible_test.test | RUN | 0.124005 | 0.406400 | 0.685996 | 0.001410 | 0.001258 | 0.001384 |
| is_nothrow_move_assignable_test.test | RUN | 0.124314 | 0.405798 | 0.681779 | 0.001222 | 0.001129 | 0.001219 |
| is_noncopyable_test.test | RUN | 0.086914 | 0.224864 | 0.319715 | 0.001222 | 0.001153 | 0.001255 |
| is_member_pointer_test.test | RUN | 0.094381 | 0.227745 | 0.341689 | 0.001216 | 0.001454 | 0.001283 |
| is_member_obj_test.test | RUN | 0.094156 | 0.224719 | 0.336599 | 0.001178 | 0.001198 | 0.001319 |
| is_member_func_test.test | RUN | 0.093629 | 0.239553 | 0.357706 | 0.001348 | 0.000966 | 0.001176 |
| is_lvalue_reference_test.test | RUN | 0.096743 | 0.255273 | 0.387731 | 0.001015 | 0.001118 | 0.001310 |
| is_list_constructible_test.test | RUN | 0.116352 | 0.294504 | 0.418254 | 0.001183 | 0.001138 | 0.001220 |
| is_integral_test.test | RUN | 0.111212 | 0.347845 | 0.564032 | 0.001138 | 0.001268 | 0.001168 |
| is_fundamental_test.test | RUN | 0.111806 | 0.374049 | 0.592151 | 0.001185 | 0.001167 | 0.001174 |
| is_function_test.test | RUN | 0.090471 | 0.238033 | 0.343842 | 0.000894 | 0.001407 | 0.001254 |
| is_floating_point_test.test | RUN | 0.095495 | 0.256385 | 0.379282 | 0.001348 | 0.001116 | 0.001169 |
| is_float_test.test | RUN | 0.095275 | 0.256341 | 0.385702 | 0.001295 | 0.001250 | 0.001256 |
| is_final_test.test | RUN | 0.094499 | 0.262949 | 0.391928 | 0.001270 | 0.001148 | 0.001039 |
| is_enum_test.test | RUN | 0.088872 | 0.221140 | 0.306630 | 0.001271 | 0.001021 | 0.001220 |
| is_empty_test.test | RUN | 0.095441 | 0.238048 | 0.342589 | 0.001115 | 0.001368 | 0.001084 |
| is_detected_test.test | RUN | 0.083653 | 0.205498 | 0.278524 | 0.001054 | 0.001231 | 0.001247 |
| is_detected_exact_test.test | RUN | 0.084890 | 0.206334 | 0.273886 | 0.001046 | 0.001180 | 0.001125 |
| is_destructible_test.test | RUN | 0.120949 | 0.396702 | 0.651058 | 0.001332 | 0.001400 | 0.001220 |
| is_default_constr_test.test | RUN | 0.123724 | 0.415019 | 0.676864 | 0.001261 | 0.001472 | 0.001385 |
| is_copy_constructible_test.test | RUN | 0.128836 | 0.428374 | 0.722025 | 0.000877 | 0.001350 | 0.000892 |
| is_copy_assignable_test.test | RUN | 0.129060 | 0.419920 | 0.711652 | 0.001372 | 0.001142 | 0.001306 |
| is_convertible_test.test | RUN | 0.123825 | 0.385845 | 0.581834 | 0.001026 | 0.001211 | 0.001056 |
| is_constructible_test.test | RUN | 0.101174 | 0.277189 | 0.409791 | 0.001192 | 0.001123 | 0.001184 |
| is_const_test.test | RUN | 0.089907 | 0.244507 | 0.337649 | 0.001011 | 0.001017 | 0.001216 |
| is_compound_test.test | RUN | 0.085332 | 0.213840 | 0.282892 | 0.001086 | 0.001299 | 0.001383 |
| is_complex_test.test | RUN | 0.116186 | 0.280923 | 0.387922 | 0.001269 | 0.001256 | 0.001328 |
| is_complete_test.test | RUN | 0.105663 | 0.280593 | 0.439942 | 0.001209 | 0.001056 | 0.001360 |
| is_class_test.test | RUN | 0.093135 | 0.250948 | 0.362036 | 0.001286 | 0.001167 | 0.001314 |
| is_bounded_array_test.test | RUN | 0.083681 | 0.228308 | 0.309568 | 0.001287 | 0.001291 | 0.001396 |
| is_base_of_test.test | RUN | 0.093937 | 0.249791 | 0.373664 | 0.001195 | 0.001318 | 0.001510 |
| is_base_and_derived_test.test | RUN | 0.100188 | 0.245050 | 0.359433 | 0.001179 | 0.001235 | 0.001320 |
| is_assignable_test.test | RUN | 0.114596 | 0.355870 | 0.552738 | 0.001074 | 0.001301 | 0.001269 |
| is_array_test.test | RUN | 0.094309 | 0.241727 | 0.354152 | 0.001173 | 0.001145 | 0.001436 |
| is_arithmetic_test.test | RUN | 0.117495 | 0.345181 | 0.590377 | 0.001190 | 0.001205 | 0.001459 |
| is_abstract_test.test | RUN | 0.216827 | 0.961016 | 2.107419 | 0.001289 | 0.001181 | 0.001312 |
| integral_constant_test.test | RUN | 0.012338 | 0.034235 | 0.042560 | 0.000506 | 0.000502 | 0.001456 |
| has_virtual_destructor_test.test | RUN | 0.100946 | 0.272478 | 0.436123 | 0.001120 | 0.001204 | 0.001423 |
| has_unary_plus_test.test | RUN | 0.201150 | 0.958479 | 1.546249 | 0.001312 | 0.001196 | 0.001353 |
| has_unary_minus_test.test | RUN | 0.195515 | 0.992945 | 1.503430 | 0.001295 | 0.001205 | 0.001498 |
| has_trivial_move_constructor_test.test | RUN | 0.131327 | 0.426407 | 0.719814 | 0.001140 | 0.001518 | 0.001468 |
| has_trivial_move_assign_test.test | RUN | 0.131442 | 0.412807 | 0.703126 | 0.001270 | 0.001367 | 0.001216 |
| has_trivial_destructor_test.test | RUN | 0.128333 | 0.428116 | 0.704868 | 0.001129 | 0.001252 | 0.001347 |
| has_trivial_copy_test.test | RUN | 0.133524 | 0.444804 | 0.768353 | 0.001346 | 0.001324 | 0.001413 |
| has_trivial_constr_test.test | RUN | 0.135140 | 0.446424 | 0.761956 | 0.001158 | 0.001422 | 0.001308 |
| has_trivial_assign_test.test | RUN | 0.134085 | 0.432902 | 0.718874 | 0.001312 | 0.001281 | 0.001329 |
| has_right_shift_test.test | RUN | 0.204505 | 0.796720 | 1.645980 | 0.001228 | 0.001238 | 0.001342 |
| has_right_shift_assign_test.test | RUN | 0.194563 | 0.756671 | 1.490069 | 0.001218 | 0.001139 | 0.001336 |
| has_prefix_classes3_test.test | RUN | 0.138394 | 0.442892 | 0.793025 | 0.001255 | 0.001084 | 0.001394 |
| has_prefix_classes2_test.test | RUN | 0.144065 | 0.448201 | 0.784154 | 0.001160 | 0.001267 | 0.001322 |
| has_prefix_classes1_test.test | RUN | 0.143533 | 0.455800 | 0.740524 | 0.001287 | 0.001181 | 0.001254 |
| has_prefix_classes0_test.test | RUN | 0.145266 | 0.449575 | 0.761433 | 0.001434 | 0.001189 | 0.001248 |
| has_pre_increment_test.test | RUN | 0.197460 | 0.965795 | 1.497402 | 0.001203 | 0.001290 | 0.001332 |
| has_pre_decrement_test.test | RUN | 0.197836 | 0.967758 | 1.473574 | 0.001178 | 0.001145 | 0.001240 |
| has_postfix_classes3_test.test | RUN | 0.140262 | 0.446894 | 0.778413 | 0.001182 | 0.001021 | 0.001551 |
| has_postfix_classes2_test.test | RUN | 0.141120 | 0.445974 | 0.742022 | 0.001192 | 0.001163 | 0.001052 |
| has_postfix_classes1_test.test | RUN | 0.143906 | 0.460078 | 0.788701 | 0.001096 | 0.001294 | 0.001258 |
| has_postfix_classes0_test.test | RUN | 0.143013 | 0.453370 | 0.773961 | 0.001237 | 0.001032 | 0.001229 |
| has_post_increment_test.test | RUN | 0.195970 | 0.984283 | 1.575372 | 0.001224 | 0.001220 | 0.001375 |
| has_post_decrement_test.test | RUN | 0.196461 | 0.998253 | 1.567956 | 0.001189 | 0.001291 | 0.001226 |
| has_plus_test.test | RUN | 0.194238 | 0.754655 | 1.551474 | 0.001210 | 0.001264 | 0.001520 |
| has_plus_assign_test.test | RUN | 0.205930 | 0.763526 | 1.560591 | 0.001273 | 0.001162 | 0.001232 |
| has_operator_new_test.test | RUN | 0.138742 | 0.396506 | 0.686486 | 0.001362 | 0.001127 | 0.001486 |
| has_nothrow_destructor_test.test | RUN | 0.141489 | 0.441874 | 0.750250 | 0.001285 | 0.001181 | 0.001250 |
| has_nothrow_copy_test.test | RUN | 0.129427 | 0.417192 | 0.723718 | 0.001426 | 0.001204 | 0.001469 |
| has_nothrow_constr_test.test | RUN | 0.121736 | 0.407687 | 0.705795 | 0.001136 | 0.001246 | 0.001418 |
| has_nothrow_assign_test.test | RUN | 0.127500 | 0.409205 | 0.703842 | 0.001172 | 0.001298 | 0.001347 |
| has_not_equal_to_test.test | RUN | 0.198978 | 0.950760 | 1.565824 | 0.001285 | 0.001222 | 0.001373 |
| has_negate_test.test | RUN | 0.185693 | 0.728580 | 1.459861 | 0.001092 | 0.001143 | 0.001446 |
| has_multiplies_test.test | RUN | 0.192913 | 0.748323 | 1.557587 | 0.001202 | 0.001230 | 0.001508 |
| has_multiplies_assign_test.test | RUN | 0.198880 | 0.745941 | 1.560106 | 0.001559 | 0.001159 | 0.001119 |
| has_modulus_test.test | RUN | 0.193386 | 0.753059 | 1.534513 | 0.001240 | 0.001333 | 0.001419 |
| has_modulus_assign_test.test | RUN | 0.197575 | 0.758088 | 1.514994 | 0.001273 | 0.001388 | 0.001314 |
| has_minus_test.test | RUN | 0.188207 | 0.758776 | 1.604694 | 0.001111 | 0.001219 | 0.001433 |
| has_minus_assign_test.test | RUN | 0.206824 | 0.763633 | 1.613644 | 0.001308 | 0.001210 | 0.001272 |
| has_logical_or_test.test | RUN | 0.198934 | 0.766587 | 1.529220 | 0.001409 | 0.001252 | 0.001305 |
| has_logical_not_test.test | RUN | 0.189617 | 0.746016 | 1.466191 | 0.001220 | 0.001394 | 0.001407 |
| has_logical_and_test.test | RUN | 0.194799 | 0.751019 | 1.549702 | 0.001124 | 0.001192 | 0.001239 |
| has_less_test.test | RUN | 0.197109 | 0.972453 | 1.557949 | 0.001276 | 0.001281 | 0.001339 |
| has_less_equal_test.test | RUN | 0.195515 | 0.938705 | 1.526256 | 0.001181 | 0.001314 | 0.001368 |
| has_left_shift_test.test | RUN | 0.217627 | 0.952350 | 1.915517 | 0.001134 | 0.001362 | 0.001338 |
| has_left_shift_assign_test.test | RUN | 0.193185 | 0.746177 | 1.550731 | 0.001209 | 0.001459 | 0.001199 |
| has_greater_test.test | RUN | 0.195605 | 0.966167 | 1.571166 | 0.001257 | 0.001370 | 0.001259 |
| has_greater_equal_test.test | RUN | 0.197106 | 0.975218 | 1.508844 | 0.001183 | 0.001277 | 0.001326 |
| has_equal_to_test.test | RUN | 0.194504 | 0.983932 | 1.527612 | 0.001212 | 0.001115 | 0.001296 |
| has_divides_test.test | RUN | 0.193886 | 0.742088 | 1.534319 | 0.001143 | 0.001435 | 0.001152 |
| has_divides_assign_test.test | RUN | 0.193946 | 0.754130 | 1.534221 | 0.001153 | 0.001385 | 0.001302 |
| has_dereference_test.test | RUN | 0.186713 | 0.731392 | 1.440823 | 0.001207 | 0.001325 | 0.001427 |
| has_complement_test.test | RUN | 0.189768 | 0.965131 | 1.520100 | 0.001082 | 0.001397 | 0.001126 |
| has_bit_xor_test.test | RUN | 0.192662 | 0.757123 | 1.526782 | 0.001092 | 0.001324 | 0.001076 |
| has_bit_xor_assign_test.test | RUN | 0.190289 | 0.749566 | 1.492570 | 0.001318 | 0.001356 | 0.001079 |
| has_bit_or_test.test | RUN | 0.189010 | 0.744467 | 1.474851 | 0.001195 | 0.001362 | 0.001431 |
| has_bit_or_assign_test.test | RUN | 0.192156 | 0.749115 | 1.545951 | 0.001121 | 0.001379 | 0.001146 |
| has_bit_and_test.test | RUN | 0.192128 | 0.762008 | 1.538846 | 0.001187 | 0.001353 | 0.000960 |
| has_bit_and_assign_test.test | RUN | 0.192708 | 0.744367 | 1.519991 | 0.001485 | 0.001310 | 0.001163 |
| has_binary_classes9_test.test | RUN | 0.207878 | 0.899345 | 1.750629 | 0.001145 | 0.001304 | 0.001440 |
| has_binary_classes8_test.test | RUN | 0.207274 | 0.913669 | 1.678462 | 0.001211 | 0.001404 | 0.001392 |
| has_binary_classes7_test.test | RUN | 0.207118 | 0.912855 | 1.751930 | 0.001101 | 0.001303 | 0.001186 |
| has_binary_classes6_test.test | RUN | 0.208467 | 0.859399 | 1.739580 | 0.001462 | 0.001312 | 0.001198 |
| has_binary_classes5_test.test | RUN | 0.208311 | 0.871215 | 1.751822 | 0.001312 | 0.001430 | 0.001313 |
| has_binary_classes4_test.test | RUN | 0.207363 | 0.914416 | 1.744185 | 0.001252 | 0.001269 | 0.001329 |
| has_binary_classes3_test.test | RUN | 0.208320 | 0.918633 | 1.719486 | 0.001254 | 0.001318 | 0.001243 |
| has_binary_classes2_test.test | RUN | 0.213555 | 0.904166 | 1.730539 | 0.001297 | 0.001283 | 0.001149 |
| has_binary_classes1_test.test | RUN | 0.204449 | 0.901166 | 1.719137 | 0.001075 | 0.001217 | 0.001340 |
| has_binary_classes0_test.test | RUN | 0.211792 | 0.926758 | 1.672402 | 0.001060 | 0.001149 | 0.001240 |
| function_traits_test.test | RUN | 0.094649 | 0.244331 | 0.359903 | 0.001286 | 0.001354 | 0.001457 |
| floating_point_promotion_test.test | RUN | 0.087614 | 0.235296 | 0.337655 | 0.001219 | 0.001317 | 0.001348 |
| extent_test.test | RUN | 0.091091 | 0.242320 | 0.364233 | 0.001175 | 0.001418 | 0.001185 |
| enable_if_test.test | RUN | 0.081096 | 0.202813 | 0.273608 | 0.001062 | 0.001199 | 0.001314 |
| disjunction_test.test | RUN | 0.088626 | 0.208940 | 0.297603 | 0.001201 | 0.001315 | 0.001297 |
| detected_test.test | RUN | 0.085840 | 0.199339 | 0.273601 | 0.001059 | 0.001340 | 0.001494 |
| detected_or_test.test | RUN | 0.087311 | 0.215113 | 0.288967 | 0.001049 | 0.001155 | 0.001349 |
| decay_test.test | RUN | 0.244973 | 0.811520 | 1.676778 | 0.001222 | 0.001218 | 0.001256 |
| cxx14_aliases_test.test | RUN | 0.136745 | 0.308629 | 0.452376 | 0.001282 | 0.001231 | 0.001335 |
| copy_reference_test.test | RUN | 0.089596 | 0.212265 | 0.303458 | 0.001192 | 0.001178 | 0.001330 |
| copy_cv_test.test | RUN | 0.090958 | 0.219760 | 0.316440 | 0.001186 | 0.001146 | 0.001219 |
| copy_cv_ref_test.test | RUN | 0.128907 | 0.367310 | 0.680841 | 0.001134 | 0.001245 | 0.001230 |
| conjunction_test.test | RUN | 0.087273 | 0.208461 | 0.288017 | 0.001174 | 0.001254 | 0.001255 |
| conditional_test.test | RUN | 0.086950 | 0.213492 | 0.274939 | 0.001181 | 0.000990 | 0.001209 |
| common_type_test.test | RUN | 0.114342 | 0.318546 | 0.537831 | 0.001292 | 0.001235 | 0.001494 |
| common_type_sfinae_test.test | RUN | 0.086569 | 0.199476 | 0.277569 | 0.001230 | 0.001287 | 0.001402 |
| common_type_sfinae2_test.test | RUN | 0.086517 | 0.209145 | 0.289942 | 0.001142 | 0.001328 | 0.001313 |
| common_type_6_test.test | RUN | 0.091989 | 0.216669 | 0.297781 | 0.001154 | 0.001206 | 0.001307 |
| common_type_5_test.test | RUN | 0.089035 | 0.211038 | 0.300225 | 0.001065 | 0.001274 | 0.001219 |
| common_type_4_test.test | RUN | 0.095410 | 0.232075 | 0.342021 | 0.001137 | 0.001247 | 0.001136 |
| common_type_3_test.test | RUN | 0.082129 | 0.193920 | 0.266814 | 0.001217 | 0.001086 | 0.001333 |
| common_type_2_test.test | RUN | 0.116079 | 0.315568 | 0.549117 | 0.001120 | 0.001295 | 0.001377 |
| alignment_of_test.test | RUN | 0.096832 | 0.259673 | 0.357159 | 0.001235 | 0.001132 | 0.001367 |
| alignment_of_a2_test.test | RUN | 0.093598 | 0.257212 | 0.361405 | 0.001351 | 0.001090 | 0.001246 |
| aligned_storage_test.test | RUN | 0.094851 | 0.248189 | 0.328249 | 0.001155 | 0.001344 | 0.001364 |
| aligned_storage_empy_test.test | RUN | 0.108262 | 0.281362 | 0.443503 | 0.001142 | 0.001335 | 0.001307 |
| aligned_storage_a2_test.test | RUN | 0.095833 | 0.247442 | 0.335141 | 0.001326 | 0.001378 | 0.001289 |
| add_volatile_test.test | RUN | 0.223863 | 0.706556 | 1.564849 | 0.001309 | 0.001254 | 0.001392 |
| add_rvalue_reference_test.test | RUN | 0.251947 | 0.812330 | 1.727795 | 0.001164 | 0.001148 | 0.001330 |
| add_reference_test.test | RUN | 0.246094 | 0.790561 | 1.744195 | 0.001132 | 0.001334 | 0.001271 |
| add_pointer_test.test | RUN | 0.152704 | 0.449181 | 0.912381 | 0.001123 | 0.001060 | 0.001362 |
| add_lvalue_reference_test.test | RUN | 0.246814 | 0.788495 | 1.759844 | 0.000953 | 0.001366 | 0.001174 |
| add_cv_test.test | RUN | 0.235122 | 0.734882 | 1.614897 | 0.001318 | 0.001261 | 0.001086 |
| add_const_test.test | RUN | 0.232183 | 0.747113 | 1.632556 | 0.001009 | 0.001127 | 0.001397 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.076733 | 0.192038 | 0.269812 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.083632 | 0.199938 | 0.276975 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.077333 | 0.182527 | 0.267564 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.076484 | 0.190175 | 0.257837 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.079179 | 0.184877 | 0.256486 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.079862 | 0.193463 | 0.255428 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.080033 | 0.193304 | 0.254805 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.077862 | 0.184383 | 0.256774 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.078491 | 0.188835 | 0.260665 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.077442 | 0.185876 | 0.257778 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.079371 | 0.187194 | 0.254665 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.081789 | 0.189743 | 0.253396 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.079399 | 0.187656 | 0.261295 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.079278 | 0.192563 | 0.258221 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.081775 | 0.190344 | 0.254297 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.080868 | 0.188783 | 0.255277 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.079540 | 0.187345 | 0.258243 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.081444 | 0.194700 | 0.265819 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.079542 | 0.190950 | 0.255890 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.078905 | 0.188880 | 0.258254 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.079303 | 0.190693 | 0.259412 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.082133 | 0.191994 | 0.260994 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.125344 | 0.400976 | 0.717009 | 0.001225 | 0.001404 | 0.001221 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.120295 | 0.411670 | 0.699505 | 0.001252 | 0.001380 | 0.001305 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.124262 | 0.411691 | 0.698079 | 0.001187 | 0.000925 | 0.001270 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.125807 | 0.407369 | 0.687817 | 0.000796 | 0.000894 | 0.001398 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.080916 | 0.303115 | 0.417015 | 0.000916 | 0.000859 | 0.000939 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 1.007×, 0.976× | 0.995× |
| clang | 1.032× | 1.023×, 1.041× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000799s | 0.000803s | 0.000817s | byte equality observed |
| add_cv_test.test | 10 | 0.000812s | 0.000778s | 0.000790s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000820s | 0.000828s | 0.000814s | byte equality observed |
| add_pointer_test.test | 10 | 0.000807s | 0.000792s | 0.000826s | byte equality observed |
| add_reference_test.test | 10 | 0.000793s | 0.000802s | 0.000793s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000811s | 0.000773s | 0.000808s | byte equality observed |
| add_volatile_test.test | 10 | 0.000801s | 0.000804s | 0.000792s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000862s | 0.000827s | 0.000852s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000811s | 0.000804s | 0.000806s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000876s | 0.000867s | 0.000858s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000797s | 0.000789s | 0.000808s | byte equality observed |
| alignment_of_test.test | 10 | 0.000800s | 0.000804s | 0.000821s | byte equality observed |
| common_type_2_test.test | 10 | 0.000810s | 0.000773s | 0.000809s | byte equality observed |
| common_type_3_test.test | 10 | 0.000805s | 0.000800s | 0.000826s | byte equality observed |
| common_type_4_test.test | 10 | 0.000813s | 0.000780s | 0.000812s | byte equality observed |
| common_type_5_test.test | 10 | 0.000816s | 0.000787s | 0.000808s | byte equality observed |
| common_type_6_test.test | 10 | 0.000810s | 0.000834s | 0.000795s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000805s | 0.000784s | 0.000812s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000802s | 0.000809s | 0.000806s | byte equality observed |
| common_type_test.test | 10 | 0.000820s | 0.000786s | 0.000826s | byte equality observed |
| conditional_test.test | 10 | 0.000808s | 0.000819s | 0.000800s | byte equality observed |
| conjunction_test.test | 10 | 0.000807s | 0.000795s | 0.000809s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000791s | 0.000816s | 0.000809s | byte equality observed |
| copy_cv_test.test | 10 | 0.000809s | 0.000771s | 0.000819s | byte equality observed |
| copy_reference_test.test | 10 | 0.000803s | 0.000780s | 0.000810s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000817s | 0.000811s | 0.000795s | byte equality observed |
| decay_test.test | 10 | 0.000800s | 0.000813s | 0.000784s | byte equality observed |
| detected_or_test.test | 10 | 0.000800s | 0.000823s | 0.000804s | byte equality observed |
| detected_test.test | 10 | 0.000811s | 0.000788s | 0.000792s | byte equality observed |
| disjunction_test.test | 10 | 0.000811s | 0.000757s | 0.000811s | byte equality observed |
| enable_if_test.test | 10 | 0.000809s | 0.000806s | 0.000815s | byte equality observed |
| extent_test.test | 10 | 0.000816s | 0.000789s | 0.000787s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000788s | 0.000808s | 0.000799s | byte equality observed |
| function_traits_test.test | 10 | 0.000815s | 0.000804s | 0.000814s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000814s | 0.000775s | 0.000801s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000799s | 0.000794s | 0.000817s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000797s | 0.000787s | 0.000780s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000801s | 0.000794s | 0.000815s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000804s | 0.000828s | 0.000793s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000790s | 0.000798s | 0.000804s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000807s | 0.000810s | 0.000803s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000821s | 0.000776s | 0.000805s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000801s | 0.000797s | 0.000792s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000823s | 0.000812s | 0.000822s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000808s | 0.000797s | 0.000823s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000811s | 0.000783s | 0.000787s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000807s | 0.000800s | 0.000809s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000810s | 0.000766s | 0.000812s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000795s | 0.000792s | 0.000787s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000780s | 0.000791s | 0.000816s | byte equality observed |
| has_complement_test.test | 10 | 0.000819s | 0.000808s | 0.000841s | byte equality observed |
| has_dereference_test.test | 10 | 0.000813s | 0.000803s | 0.000806s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000802s | 0.000776s | 0.000815s | byte equality observed |
| has_divides_test.test | 10 | 0.000805s | 0.000781s | 0.000797s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000820s | 0.000800s | 0.000824s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000799s | 0.000804s | 0.000808s | byte equality observed |
| has_greater_test.test | 10 | 0.000797s | 0.000784s | 0.000805s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000798s | 0.000805s | 0.000796s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000807s | 0.000775s | 0.000813s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000812s | 0.000793s | 0.000813s | byte equality observed |
| has_less_test.test | 10 | 0.000815s | 0.000819s | 0.000821s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000810s | 0.000815s | 0.000816s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000817s | 0.000785s | 0.000806s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000807s | 0.000795s | 0.000813s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000812s | 0.000810s | 0.000804s | byte equality observed |
| has_minus_test.test | 10 | 0.000810s | 0.000796s | 0.000814s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000806s | 0.000833s | 0.000806s | byte equality observed |
| has_modulus_test.test | 10 | 0.000822s | 0.000805s | 0.000825s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000817s | 0.000795s | 0.000837s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000808s | 0.000779s | 0.000803s | byte equality observed |
| has_negate_test.test | 10 | 0.000822s | 0.000791s | 0.000826s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000795s | 0.000798s | 0.000828s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000816s | 0.000800s | 0.000828s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000791s | 0.000783s | 0.000853s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000825s | 0.000803s | 0.000823s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000794s | 0.000772s | 0.000824s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000803s | 0.000799s | 0.000806s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000792s | 0.000798s | 0.000807s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000803s | 0.000783s | 0.000832s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000800s | 0.000816s | 0.000795s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000798s | 0.000816s | 0.000823s | byte equality observed |
| has_plus_test.test | 10 | 0.000802s | 0.000796s | 0.000822s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000789s | 0.000783s | 0.000790s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000797s | 0.000782s | 0.000831s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000805s | 0.000798s | 0.000842s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000796s | 0.000801s | 0.000782s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000804s | 0.000771s | 0.000802s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000799s | 0.000775s | 0.000772s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000803s | 0.000826s | 0.000764s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000800s | 0.000800s | 0.000788s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000773s | 0.000789s | 0.000781s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000786s | 0.000791s | 0.000795s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000792s | 0.000807s | 0.000802s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000786s | 0.000798s | 0.000785s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000781s | 0.000795s | 0.000817s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000792s | 0.000761s | 0.000786s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000818s | 0.000813s | 0.000833s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000813s | 0.000800s | 0.000840s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000825s | 0.000809s | 0.000850s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000811s | 0.000787s | 0.000793s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000779s | 0.000782s | 0.000822s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000794s | 0.000796s | 0.000827s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000803s | 0.000798s | 0.000805s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000799s | 0.000772s | 0.000830s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000795s | 0.000789s | 0.000797s | byte equality observed |
| integral_constant_test.test | 10 | 0.000362s | 0.000369s | 0.000813s | byte equality observed |
| is_abstract_test.test | 10 | 0.000832s | 0.000804s | 0.000851s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000797s | 0.000782s | 0.000803s | byte equality observed |
| is_array_test.test | 10 | 0.000787s | 0.000817s | 0.000823s | byte equality observed |
| is_assignable_test.test | 10 | 0.000808s | 0.000782s | 0.000813s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000790s | 0.000808s | 0.000802s | byte equality observed |
| is_base_of_test.test | 10 | 0.000793s | 0.000794s | 0.000805s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000809s | 0.000787s | 0.000796s | byte equality observed |
| is_class_test.test | 10 | 0.000793s | 0.000785s | 0.000790s | byte equality observed |
| is_complete_test.test | 10 | 0.000809s | 0.000788s | 0.000824s | byte equality observed |
| is_complex_test.test | 10 | 0.000790s | 0.000791s | 0.000783s | byte equality observed |
| is_compound_test.test | 10 | 0.000791s | 0.000801s | 0.000800s | byte equality observed |
| is_const_test.test | 10 | 0.000783s | 0.000793s | 0.000785s | byte equality observed |
| is_constructible_test.test | 10 | 0.000793s | 0.000810s | 0.000820s | byte equality observed |
| is_convertible_test.test | 10 | 0.000765s | 0.000797s | 0.000805s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000780s | 0.000826s | 0.000808s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000776s | 0.000793s | 0.000795s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000788s | 0.000799s | 0.000821s | byte equality observed |
| is_destructible_test.test | 10 | 0.000782s | 0.000806s | 0.000826s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000795s | 0.000793s | 0.000810s | byte equality observed |
| is_detected_test.test | 10 | 0.000767s | 0.000791s | 0.000803s | byte equality observed |
| is_empty_test.test | 10 | 0.000786s | 0.000800s | 0.000807s | byte equality observed |
| is_enum_test.test | 10 | 0.000784s | 0.000781s | 0.000794s | byte equality observed |
| is_final_test.test | 10 | 0.000794s | 0.000775s | 0.000784s | byte equality observed |
| is_float_test.test | 10 | 0.000800s | 0.000790s | 0.000822s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000782s | 0.000786s | 0.000833s | byte equality observed |
| is_function_test.test | 10 | 0.000795s | 0.000770s | 0.000822s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000797s | 0.000798s | 0.000802s | byte equality observed |
| is_integral_test.test | 10 | 0.000801s | 0.000815s | 0.000832s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000796s | 0.000809s | 0.000799s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000798s | 0.000842s | 0.000798s | byte equality observed |
| is_member_func_test.test | 10 | 0.000788s | 0.000801s | 0.000792s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000799s | 0.000830s | 0.000794s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000779s | 0.000800s | 0.000821s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000776s | 0.000798s | 0.000816s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000796s | 0.000770s | 0.000825s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000798s | 0.000777s | 0.000788s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000802s | 0.000786s | 0.000822s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000779s | 0.000791s | 0.000820s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000790s | 0.000776s | 0.000816s | byte equality observed |
| is_object_test.test | 10 | 0.000802s | 0.000789s | 0.000803s | byte equality observed |
| is_pod_test.test | 10 | 0.000778s | 0.000810s | 0.000815s | byte equality observed |
| is_pointer_test.test | 10 | 0.000799s | 0.000784s | 0.000805s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000788s | 0.000812s | 0.000815s | byte equality observed |
| is_reference_test.test | 10 | 0.000764s | 0.000805s | 0.000798s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000778s | 0.000791s | 0.000816s | byte equality observed |
| is_same_test.test | 10 | 0.000794s | 0.000817s | 0.000818s | byte equality observed |
| is_scalar_test.test | 10 | 0.000786s | 0.000810s | 0.000804s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000777s | 0.000795s | 0.000793s | byte equality observed |
| is_signed_test.test | 10 | 0.000802s | 0.000779s | 0.000805s | byte equality observed |
| is_stateless_test.test | 10 | 0.000793s | 0.000795s | 0.000790s | byte equality observed |
| is_swappable_test.test | 10 | 0.000800s | 0.000798s | 0.000793s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000827s | 0.000796s | 0.000815s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000825s | 0.000789s | 0.000798s | byte equality observed |
| is_union_test.test | 10 | 0.000797s | 0.000774s | 0.000788s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000810s | 0.000780s | 0.000811s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000822s | 0.000771s | 0.000790s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000806s | 0.000759s | 0.000840s | byte equality observed |
| is_void_test.test | 10 | 0.000809s | 0.000796s | 0.000812s | byte equality observed |
| is_volatile_test.test | 10 | 0.000800s | 0.000789s | 0.000787s | byte equality observed |
| make_signed_test.test | 10 | 0.000805s | 0.000809s | 0.000773s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000834s | 0.000777s | 0.000827s | byte equality observed |
| make_void_test.test | 10 | 0.000797s | 0.000775s | 0.000788s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000382s | 0.000360s | 0.000783s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000365s | 0.000373s | 0.000803s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000373s | 0.000368s | 0.000808s | byte equality observed |
| negation_test.test | 10 | 0.000822s | 0.000776s | 0.000812s | byte equality observed |
| promote_basic_test.test | 10 | 0.000366s | 0.000352s | 0.000806s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000379s | 0.000363s | 0.000777s | byte equality observed |
| promote_enum_test.test | 10 | 0.000392s | 0.000365s | 0.000779s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000374s | 0.000354s | 0.000792s | byte equality observed |
| rank_test.test | 10 | 0.000831s | 0.000796s | 0.000815s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000835s | 0.000786s | 0.000798s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000840s | 0.000781s | 0.000804s | byte equality observed |
| remove_const_test.test | 10 | 0.000792s | 0.000796s | 0.000807s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000823s | 0.000788s | 0.000805s | byte equality observed |
| remove_cv_test.test | 10 | 0.000799s | 0.000795s | 0.000810s | byte equality observed |
| remove_extent_test.test | 10 | 0.000830s | 0.000798s | 0.000841s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000824s | 0.000792s | 0.000786s | byte equality observed |
| remove_reference_test.test | 10 | 0.000820s | 0.000801s | 0.000819s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000791s | 0.000781s | 0.000805s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000834s | 0.000795s | 0.000835s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000786s | 0.000788s | 0.000804s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000810s | 0.000787s | 0.000822s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000789s | 0.000796s | 0.000800s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000822s | 0.000769s | 0.000835s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000819s | 0.000808s | 0.000792s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000814s | 0.000807s | 0.000819s | byte equality observed |
| type_identity_test.test | 10 | 0.000817s | 0.000773s | 0.000824s | byte equality observed |
| type_traits_test.test | 10 | 0.000367s | 0.000364s | 0.000851s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000858s | 0.000848s | 0.000874s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
