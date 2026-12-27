# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.104877 | 0.290701 | 0.389815 | 0.001277 | 0.001281 | 0.001134 |
| type_traits_test.test | RUN | 0.141859 | 0.299259 | 0.364489 | 0.000428 | 0.000509 | 0.001203 |
| type_identity_test.test | RUN | 0.301753 | 1.014527 | 1.984871 | 0.001271 | 0.001527 | 0.001185 |
| tricky_rvalue_test.test | RUN | 0.094430 | 0.235240 | 0.295156 | 0.001286 | 0.001399 | 0.001085 |
| tricky_partial_spec_test.test | RUN | 0.118748 | 0.327105 | 0.468262 | 0.001190 | 0.001371 | 0.001169 |
| tricky_is_enum_test.test | RUN | 0.090150 | 0.223983 | 0.267279 | 0.001244 | 0.001428 | 0.001163 |
| tricky_incomplete_type_test.test | RUN | 0.146169 | 0.345616 | 0.463977 | 0.001149 | 0.001321 | 0.001216 |
| tricky_function_type_test.test | RUN | 0.121504 | 0.359920 | 0.544408 | 0.001360 | 0.001166 | 0.001300 |
| tricky_add_pointer_test.test | RUN | 0.188971 | 0.608874 | 1.147649 | 0.001205 | 0.001457 | 0.001167 |
| tricky_abstract_type_test.test | RUN | 0.093909 | 0.219125 | 0.292710 | 0.001912 | 0.001427 | 0.001252 |
| remove_volatile_test.test | RUN | 0.256691 | 0.888483 | 1.755320 | 0.001354 | 0.001338 | 0.001141 |
| remove_reference_test.test | RUN | 0.270341 | 0.934081 | 1.847327 | 0.001272 | 0.001307 | 0.001117 |
| remove_pointer_test.test | RUN | 0.284620 | 0.979265 | 1.934140 | 0.001328 | 0.001415 | 0.001068 |
| remove_extent_test.test | RUN | 0.279675 | 0.940862 | 1.817537 | 0.001217 | 0.001293 | 0.001211 |
| remove_cv_test.test | RUN | 0.269787 | 0.932656 | 1.805789 | 0.001269 | 0.001396 | 0.001232 |
| remove_cv_ref_test.test | RUN | 0.618459 | 2.288772 | 4.406751 | 0.001167 | 0.001304 | 0.001223 |
| remove_const_test.test | RUN | 0.265103 | 0.882516 | 1.703068 | 0.001377 | 0.001361 | 0.001109 |
| remove_bounds_test.test | RUN | 0.275161 | 0.925038 | 1.850727 | 0.001346 | 0.001437 | 0.001096 |
| remove_all_extents_test.test | RUN | 0.277740 | 0.910679 | 1.741112 | 0.001209 | 0.001432 | 0.001247 |
| rank_test.test | RUN | 0.096310 | 0.225510 | 0.295864 | 0.001282 | 0.001348 | 0.001256 |
| promote_mpl_test.test | RUN | 0.080540 | 0.206692 | 0.213966 | 0.000467 | 0.000521 | 0.001071 |
| promote_enum_test.test | RUN | 0.018119 | 0.048807 | 0.054965 | 0.000461 | 0.000503 | 0.001198 |
| promote_enum_msvc_bug_test.test | RUN | 0.015262 | 0.042673 | 0.047355 | 0.000500 | 0.000556 | 0.001051 |
| promote_basic_test.test | RUN | 0.018781 | 0.056103 | 0.053314 | 0.000453 | 0.000535 | 0.001067 |
| negation_test.test | RUN | 0.090568 | 0.218638 | 0.270917 | 0.001211 | 0.001312 | 0.001114 |
| mpl_interop_test3.test | RUN | 0.067495 | 0.215427 | 0.205556 | 0.000426 | 0.000519 | 0.001317 |
| mpl_interop_test2.test | RUN | 0.024869 | 0.062461 | 0.057674 | 0.000434 | 0.000465 | 0.001177 |
| mpl_interop_test1.test | RUN | 0.013802 | 0.042970 | 0.041644 | 0.000490 | 0.000578 | 0.001111 |
| make_void_test.test | RUN | 0.093339 | 0.227293 | 0.307941 | 0.001449 | 0.001416 | 0.001197 |
| make_unsigned_test.test | RUN | 0.110667 | 0.297034 | 0.415194 | 0.001310 | 0.001508 | 0.001027 |
| make_signed_test.test | RUN | 0.108710 | 0.302289 | 0.411226 | 0.001282 | 0.001252 | 0.001064 |
| is_volatile_test.test | RUN | 0.099700 | 0.256825 | 0.332704 | 0.001102 | 0.001134 | 0.001292 |
| is_void_test.test | RUN | 0.091897 | 0.244453 | 0.315630 | 0.001336 | 0.001349 | 0.001175 |
| is_virtual_base_of_test.test | RUN | 0.113002 | 0.300166 | 0.438337 | 0.001198 | 0.001151 | 0.001126 |
| is_unsigned_test.test | RUN | 0.098486 | 0.243003 | 0.314460 | 0.001143 | 0.001253 | 0.001071 |
| is_unscoped_enum_test.test | RUN | 0.091633 | 0.219417 | 0.277102 | 0.001179 | 0.001123 | 0.001015 |
| is_union_test.test | RUN | 0.102574 | 0.286223 | 0.383150 | 0.001390 | 0.001325 | 0.001185 |
| is_unbounded_array_test.test | RUN | 0.093633 | 0.244796 | 0.304636 | 0.001558 | 0.001286 | 0.001100 |
| is_trivially_copyable_test.test | RUN | 0.150773 | 0.501206 | 0.766216 | 0.001208 | 0.001607 | 0.001105 |
| is_swappable_test.test | RUN | 0.123184 | 0.386799 | 0.572761 | 0.001158 | 0.001464 | 0.001272 |
| is_stateless_test.test | RUN | 0.148343 | 0.437075 | 0.647870 | 0.001386 | 0.001509 | 0.000991 |
| is_signed_test.test | RUN | 0.102468 | 0.253877 | 0.321435 | 0.001136 | 0.001297 | 0.001132 |
| is_scoped_enum_test.test | RUN | 0.097251 | 0.231985 | 0.268293 | 0.001058 | 0.001261 | 0.000958 |
| is_scalar_test.test | RUN | 0.128400 | 0.403007 | 0.573694 | 0.001208 | 0.001282 | 0.001088 |
| is_same_test.test | RUN | 0.096210 | 0.243630 | 0.302262 | 0.001311 | 0.001176 | 0.001052 |
| is_rvalue_reference_test.test | RUN | 0.099042 | 0.270701 | 0.353909 | 0.001052 | 0.001344 | 0.001058 |
| is_reference_test.test | RUN | 0.100967 | 0.274009 | 0.360113 | 0.001359 | 0.001286 | 0.001018 |
| is_polymorphic_test.test | RUN | 0.106343 | 0.282038 | 0.369329 | 0.001220 | 0.001142 | 0.001071 |
| is_pointer_test.test | RUN | 0.102686 | 0.276153 | 0.372211 | 0.001207 | 0.001145 | 0.001377 |
| is_pod_test.test | RUN | 0.134091 | 0.449530 | 0.684979 | 0.001181 | 0.001468 | 0.001117 |
| is_object_test.test | RUN | 0.092303 | 0.237704 | 0.278763 | 0.001201 | 0.001335 | 0.001067 |
| is_nothrow_swappable_test.test | RUN | 0.139921 | 0.421599 | 0.633036 | 0.001300 | 0.001399 | 0.001166 |
| is_nothrow_move_constructible_test.test | RUN | 0.133553 | 0.427014 | 0.668714 | 0.001064 | 0.001302 | 0.001185 |
| is_nothrow_move_assignable_test.test | RUN | 0.133565 | 0.432646 | 0.664815 | 0.001087 | 0.001180 | 0.001094 |
| is_noncopyable_test.test | RUN | 0.093081 | 0.240400 | 0.294034 | 0.001210 | 0.001326 | 0.001003 |
| is_member_pointer_test.test | RUN | 0.098473 | 0.236892 | 0.301351 | 0.001166 | 0.001494 | 0.001111 |
| is_member_obj_test.test | RUN | 0.094564 | 0.237629 | 0.320083 | 0.001274 | 0.001248 | 0.001125 |
| is_member_func_test.test | RUN | 0.097264 | 0.248832 | 0.338909 | 0.001080 | 0.001258 | 0.001044 |
| is_lvalue_reference_test.test | RUN | 0.099424 | 0.263832 | 0.361454 | 0.001106 | 0.001244 | 0.001148 |
| is_list_constructible_test.test | RUN | 0.118616 | 0.313112 | 0.399452 | 0.001280 | 0.001276 | 0.001224 |
| is_integral_test.test | RUN | 0.116552 | 0.375065 | 0.568689 | 0.001136 | 0.000939 | 0.001286 |
| is_fundamental_test.test | RUN | 0.119559 | 0.386389 | 0.579813 | 0.001062 | 0.001159 | 0.001199 |
| is_function_test.test | RUN | 0.094462 | 0.252802 | 0.320852 | 0.001252 | 0.000915 | 0.001116 |
| is_floating_point_test.test | RUN | 0.103653 | 0.189680 | 0.360221 | 0.001331 | 0.001112 | 0.001067 |
| is_float_test.test | RUN | 0.101466 | 0.223423 | 0.358302 | 0.001174 | 0.001218 | 0.001194 |
| is_final_test.test | RUN | 0.099358 | 0.222809 | 0.384226 | 0.001178 | 0.000943 | 0.001026 |
| is_enum_test.test | RUN | 0.093414 | 0.221449 | 0.302281 | 0.001025 | 0.001177 | 0.001099 |
| is_empty_test.test | RUN | 0.105825 | 0.250656 | 0.324515 | 0.001205 | 0.001122 | 0.000971 |
| is_detected_test.test | RUN | 0.090711 | 0.209332 | 0.271049 | 0.001351 | 0.001326 | 0.001142 |
| is_detected_exact_test.test | RUN | 0.086114 | 0.217334 | 0.270952 | 0.001092 | 0.001141 | 0.001128 |
| is_destructible_test.test | RUN | 0.126138 | 0.429973 | 0.635104 | 0.001225 | 0.001024 | 0.001087 |
| is_default_constr_test.test | RUN | 0.134150 | 0.444917 | 0.652179 | 0.001364 | 0.001297 | 0.001072 |
| is_copy_constructible_test.test | RUN | 0.141722 | 0.467139 | 0.687858 | 0.001302 | 0.001235 | 0.001160 |
| is_copy_assignable_test.test | RUN | 0.140019 | 0.455089 | 0.678447 | 0.001137 | 0.001198 | 0.000961 |
| is_convertible_test.test | RUN | 0.132296 | 0.412931 | 0.561832 | 0.001044 | 0.001395 | 0.001012 |
| is_constructible_test.test | RUN | 0.111997 | 0.295308 | 0.397021 | 0.001174 | 0.001290 | 0.001141 |
| is_const_test.test | RUN | 0.096926 | 0.261087 | 0.332618 | 0.001117 | 0.001271 | 0.001061 |
| is_compound_test.test | RUN | 0.090229 | 0.228460 | 0.274194 | 0.001343 | 0.001176 | 0.001129 |
| is_complex_test.test | RUN | 0.121244 | 0.293771 | 0.375352 | 0.001240 | 0.001221 | 0.001248 |
| is_complete_test.test | RUN | 0.107864 | 0.303290 | 0.429323 | 0.001274 | 0.001148 | 0.001222 |
| is_class_test.test | RUN | 0.100135 | 0.268509 | 0.356422 | 0.001193 | 0.001293 | 0.000958 |
| is_bounded_array_test.test | RUN | 0.092190 | 0.246846 | 0.298670 | 0.001259 | 0.001256 | 0.000987 |
| is_base_of_test.test | RUN | 0.098757 | 0.268945 | 0.353445 | 0.001104 | 0.001254 | 0.001174 |
| is_base_and_derived_test.test | RUN | 0.098730 | 0.260007 | 0.342195 | 0.001169 | 0.001388 | 0.001185 |
| is_assignable_test.test | RUN | 0.120755 | 0.375809 | 0.539078 | 0.001193 | 0.001284 | 0.001093 |
| is_array_test.test | RUN | 0.098951 | 0.258819 | 0.330307 | 0.001151 | 0.001453 | 0.001036 |
| is_arithmetic_test.test | RUN | 0.119470 | 0.373583 | 0.536074 | 0.001310 | 0.001508 | 0.001191 |
| is_abstract_test.test | RUN | 0.224224 | 1.007893 | 1.993108 | 0.001263 | 0.001250 | 0.001069 |
| integral_constant_test.test | RUN | 0.013253 | 0.039370 | 0.038961 | 0.000509 | 0.000636 | 0.001037 |
| has_virtual_destructor_test.test | RUN | 0.105311 | 0.293817 | 0.415995 | 0.001239 | 0.001185 | 0.001087 |
| has_unary_plus_test.test | RUN | 0.206440 | 1.008282 | 1.456017 | 0.001318 | 0.001517 | 0.001407 |
| has_unary_minus_test.test | RUN | 0.207237 | 1.018547 | 1.436653 | 0.001158 | 0.001246 | 0.001128 |
| has_trivial_move_constructor_test.test | RUN | 0.138069 | 0.441781 | 0.683758 | 0.001079 | 0.001353 | 0.001293 |
| has_trivial_move_assign_test.test | RUN | 0.137413 | 0.426714 | 0.668710 | 0.001244 | 0.001365 | 0.001304 |
| has_trivial_destructor_test.test | RUN | 0.134443 | 0.437022 | 0.675370 | 0.001354 | 0.001282 | 0.001185 |
| has_trivial_copy_test.test | RUN | 0.139840 | 0.453403 | 0.705652 | 0.001338 | 0.001571 | 0.001245 |
| has_trivial_constr_test.test | RUN | 0.120888 | 0.465828 | 0.706151 | 0.001365 | 0.001315 | 0.000955 |
| has_trivial_assign_test.test | RUN | 0.141165 | 0.456073 | 0.699546 | 0.001263 | 0.001235 | 0.001237 |
| has_right_shift_test.test | RUN | 0.213624 | 0.659807 | 1.581847 | 0.001188 | 0.001315 | 0.001194 |
| has_right_shift_assign_test.test | RUN | 0.204711 | 0.809366 | 1.462684 | 0.001168 | 0.001347 | 0.001153 |
| has_prefix_classes3_test.test | RUN | 0.146227 | 0.475771 | 0.761812 | 0.001386 | 0.001504 | 0.001224 |
| has_prefix_classes2_test.test | RUN | 0.151083 | 0.474838 | 0.757522 | 0.001142 | 0.001263 | 0.001240 |
| has_prefix_classes1_test.test | RUN | 0.146116 | 0.475966 | 0.711746 | 0.001368 | 0.001219 | 0.001336 |
| has_prefix_classes0_test.test | RUN | 0.147279 | 0.467297 | 0.741219 | 0.001327 | 0.001457 | 0.001186 |
| has_pre_increment_test.test | RUN | 0.204737 | 1.074266 | 1.447201 | 0.001246 | 0.001276 | 0.001188 |
| has_pre_decrement_test.test | RUN | 0.204726 | 1.028126 | 1.440681 | 0.001170 | 0.001273 | 0.001134 |
| has_postfix_classes3_test.test | RUN | 0.150342 | 0.466686 | 0.756285 | 0.001138 | 0.001450 | 0.001150 |
| has_postfix_classes2_test.test | RUN | 0.148453 | 0.465574 | 0.711197 | 0.001258 | 0.001283 | 0.001202 |
| has_postfix_classes1_test.test | RUN | 0.152944 | 0.473883 | 0.734310 | 0.001224 | 0.001472 | 0.001159 |
| has_postfix_classes0_test.test | RUN | 0.148732 | 0.470187 | 0.741165 | 0.001283 | 0.001480 | 0.001231 |
| has_post_increment_test.test | RUN | 0.200298 | 1.043764 | 1.441441 | 0.001200 | 0.001322 | 0.001063 |
| has_post_decrement_test.test | RUN | 0.199938 | 1.034893 | 1.450941 | 0.001379 | 0.001535 | 0.000951 |
| has_plus_test.test | RUN | 0.203872 | 0.803420 | 1.413684 | 0.001296 | 0.001514 | 0.001208 |
| has_plus_assign_test.test | RUN | 0.203233 | 0.805657 | 1.457262 | 0.001174 | 0.001489 | 0.001171 |
| has_operator_new_test.test | RUN | 0.137114 | 0.421575 | 0.635231 | 0.001205 | 0.001394 | 0.001079 |
| has_nothrow_destructor_test.test | RUN | 0.139053 | 0.466474 | 0.682898 | 0.001118 | 0.001290 | 0.001041 |
| has_nothrow_copy_test.test | RUN | 0.135502 | 0.431365 | 0.691338 | 0.001124 | 0.001435 | 0.001131 |
| has_nothrow_constr_test.test | RUN | 0.130321 | 0.423721 | 0.690151 | 0.001105 | 0.001283 | 0.000856 |
| has_nothrow_assign_test.test | RUN | 0.135114 | 0.435383 | 0.659465 | 0.001260 | 0.001369 | 0.001182 |
| has_not_equal_to_test.test | RUN | 0.206983 | 1.022707 | 1.524410 | 0.001165 | 0.001323 | 0.001355 |
| has_negate_test.test | RUN | 0.201566 | 0.771154 | 1.419335 | 0.001200 | 0.001368 | 0.001318 |
| has_multiplies_test.test | RUN | 0.203403 | 0.791456 | 1.486977 | 0.001046 | 0.001231 | 0.001305 |
| has_multiplies_assign_test.test | RUN | 0.205929 | 0.788341 | 1.473637 | 0.001358 | 0.001357 | 0.001292 |
| has_modulus_test.test | RUN | 0.203095 | 0.772898 | 1.460548 | 0.001183 | 0.001391 | 0.001373 |
| has_modulus_assign_test.test | RUN | 0.204066 | 0.777176 | 1.515605 | 0.001223 | 0.001459 | 0.001325 |
| has_minus_test.test | RUN | 0.208044 | 0.804301 | 1.464077 | 0.001230 | 0.001448 | 0.001178 |
| has_minus_assign_test.test | RUN | 0.211017 | 0.777477 | 1.510244 | 0.001309 | 0.001430 | 0.001147 |
| has_logical_or_test.test | RUN | 0.199467 | 0.800258 | 1.480359 | 0.001304 | 0.001482 | 0.001075 |
| has_logical_not_test.test | RUN | 0.201582 | 0.784598 | 1.467680 | 0.001288 | 0.001333 | 0.001200 |
| has_logical_and_test.test | RUN | 0.202490 | 0.816708 | 1.458045 | 0.001007 | 0.001273 | 0.001195 |
| has_less_test.test | RUN | 0.202305 | 1.023902 | 1.484005 | 0.001452 | 0.001446 | 0.001124 |
| has_less_equal_test.test | RUN | 0.205260 | 1.030013 | 1.475317 | 0.001235 | 0.001352 | 0.001150 |
| has_left_shift_test.test | RUN | 0.243950 | 1.018448 | 1.902996 | 0.001201 | 0.001472 | 0.001070 |
| has_left_shift_assign_test.test | RUN | 0.215701 | 0.798280 | 1.470529 | 0.001322 | 0.001411 | 0.001227 |
| has_greater_test.test | RUN | 0.212241 | 1.009741 | 1.538588 | 0.001472 | 0.001576 | 0.001036 |
| has_greater_equal_test.test | RUN | 0.215304 | 1.043842 | 1.445952 | 0.001156 | 0.001296 | 0.001339 |
| has_equal_to_test.test | RUN | 0.208644 | 1.036491 | 1.528495 | 0.001391 | 0.001219 | 0.001138 |
| has_divides_test.test | RUN | 0.201267 | 0.794917 | 1.464034 | 0.001114 | 0.001272 | 0.001122 |
| has_divides_assign_test.test | RUN | 0.209455 | 0.668615 | 1.502380 | 0.001209 | 0.001363 | 0.001278 |
| has_dereference_test.test | RUN | 0.205183 | 0.749527 | 1.374867 | 0.001166 | 0.001478 | 0.001104 |
| has_complement_test.test | RUN | 0.204291 | 1.034556 | 1.500936 | 0.001291 | 0.001469 | 0.001082 |
| has_bit_xor_test.test | RUN | 0.200951 | 0.813719 | 1.487632 | 0.001291 | 0.001492 | 0.001036 |
| has_bit_xor_assign_test.test | RUN | 0.207057 | 0.820116 | 1.439818 | 0.001293 | 0.001312 | 0.001014 |
| has_bit_or_test.test | RUN | 0.204323 | 0.801380 | 1.456929 | 0.001179 | 0.001452 | 0.001282 |
| has_bit_or_assign_test.test | RUN | 0.204725 | 0.803653 | 1.526130 | 0.001310 | 0.001496 | 0.001106 |
| has_bit_and_test.test | RUN | 0.204986 | 0.784423 | 1.482317 | 0.001101 | 0.001359 | 0.001187 |
| has_bit_and_assign_test.test | RUN | 0.208504 | 0.800155 | 1.508107 | 0.001319 | 0.001289 | 0.000823 |
| has_binary_classes9_test.test | RUN | 0.222946 | 0.929122 | 1.684065 | 0.001275 | 0.001386 | 0.001131 |
| has_binary_classes8_test.test | RUN | 0.222512 | 0.935123 | 1.623738 | 0.001189 | 0.001355 | 0.001182 |
| has_binary_classes7_test.test | RUN | 0.220002 | 0.910955 | 1.716200 | 0.001257 | 0.001288 | 0.001154 |
| has_binary_classes6_test.test | RUN | 0.219399 | 0.891781 | 1.704401 | 0.001401 | 0.001228 | 0.001046 |
| has_binary_classes5_test.test | RUN | 0.219645 | 0.913013 | 1.650109 | 0.001469 | 0.001372 | 0.001194 |
| has_binary_classes4_test.test | RUN | 0.228250 | 0.959048 | 1.629726 | 0.001164 | 0.001318 | 0.001269 |
| has_binary_classes3_test.test | RUN | 0.223172 | 0.950500 | 1.699905 | 0.001238 | 0.001386 | 0.001248 |
| has_binary_classes2_test.test | RUN | 0.225714 | 0.960462 | 1.691240 | 0.001398 | 0.001259 | 0.001119 |
| has_binary_classes1_test.test | RUN | 0.218009 | 0.936931 | 1.603489 | 0.001210 | 0.001512 | 0.001128 |
| has_binary_classes0_test.test | RUN | 0.226111 | 0.969784 | 1.643721 | 0.001227 | 0.001356 | 0.001196 |
| function_traits_test.test | RUN | 0.100631 | 0.246216 | 0.328351 | 0.001226 | 0.001368 | 0.001252 |
| floating_point_promotion_test.test | RUN | 0.097411 | 0.243500 | 0.327502 | 0.001390 | 0.001199 | 0.001113 |
| extent_test.test | RUN | 0.094881 | 0.248228 | 0.338068 | 0.001199 | 0.001273 | 0.001111 |
| enable_if_test.test | RUN | 0.084217 | 0.213077 | 0.270826 | 0.001047 | 0.001582 | 0.001105 |
| disjunction_test.test | RUN | 0.094467 | 0.223312 | 0.278108 | 0.001249 | 0.001393 | 0.001147 |
| detected_test.test | RUN | 0.090694 | 0.207923 | 0.254746 | 0.001369 | 0.001426 | 0.001207 |
| detected_or_test.test | RUN | 0.093842 | 0.215945 | 0.279249 | 0.001266 | 0.001314 | 0.001048 |
| decay_test.test | RUN | 0.256100 | 0.851985 | 1.588458 | 0.001206 | 0.001312 | 0.001007 |
| cxx14_aliases_test.test | RUN | 0.147924 | 0.313595 | 0.432099 | 0.001211 | 0.001288 | 0.001150 |
| copy_reference_test.test | RUN | 0.097678 | 0.223495 | 0.282203 | 0.001222 | 0.001352 | 0.001160 |
| copy_cv_test.test | RUN | 0.100930 | 0.241567 | 0.299528 | 0.001186 | 0.001336 | 0.001080 |
| copy_cv_ref_test.test | RUN | 0.137069 | 0.391480 | 0.685643 | 0.001252 | 0.001258 | 0.001277 |
| conjunction_test.test | RUN | 0.091029 | 0.225648 | 0.286740 | 0.001246 | 0.001290 | 0.001252 |
| conditional_test.test | RUN | 0.089877 | 0.220486 | 0.268447 | 0.001295 | 0.001279 | 0.001203 |
| common_type_test.test | RUN | 0.125096 | 0.336058 | 0.524099 | 0.001178 | 0.001183 | 0.001101 |
| common_type_sfinae_test.test | RUN | 0.092284 | 0.208743 | 0.265994 | 0.001218 | 0.001461 | 0.001104 |
| common_type_sfinae2_test.test | RUN | 0.094130 | 0.221289 | 0.285594 | 0.001258 | 0.001389 | 0.001129 |
| common_type_6_test.test | RUN | 0.099472 | 0.229732 | 0.293947 | 0.001448 | 0.001414 | 0.001001 |
| common_type_5_test.test | RUN | 0.100820 | 0.216682 | 0.283162 | 0.001198 | 0.001340 | 0.001033 |
| common_type_4_test.test | RUN | 0.103931 | 0.234535 | 0.324803 | 0.001267 | 0.001135 | 0.001066 |
| common_type_3_test.test | RUN | 0.093127 | 0.204099 | 0.251515 | 0.001226 | 0.001287 | 0.000846 |
| common_type_2_test.test | RUN | 0.123416 | 0.327195 | 0.526266 | 0.001369 | 0.001270 | 0.001193 |
| alignment_of_test.test | RUN | 0.102795 | 0.268398 | 0.348645 | 0.001214 | 0.001470 | 0.001120 |
| alignment_of_a2_test.test | RUN | 0.100836 | 0.260699 | 0.338503 | 0.001252 | 0.001183 | 0.001069 |
| aligned_storage_test.test | RUN | 0.103327 | 0.259771 | 0.316383 | 0.001340 | 0.001297 | 0.001190 |
| aligned_storage_empy_test.test | RUN | 0.120249 | 0.302829 | 0.419236 | 0.001275 | 0.001640 | 0.001121 |
| aligned_storage_a2_test.test | RUN | 0.103866 | 0.279669 | 0.315612 | 0.001366 | 0.001416 | 0.001295 |
| add_volatile_test.test | RUN | 0.234570 | 0.752678 | 1.500258 | 0.001411 | 0.001301 | 0.001288 |
| add_rvalue_reference_test.test | RUN | 0.263686 | 0.852923 | 1.706673 | 0.001397 | 0.001360 | 0.001341 |
| add_reference_test.test | RUN | 0.252615 | 0.816086 | 1.663706 | 0.001167 | 0.001320 | 0.001097 |
| add_pointer_test.test | RUN | 0.158035 | 0.465600 | 0.871430 | 0.001090 | 0.001266 | 0.000987 |
| add_lvalue_reference_test.test | RUN | 0.254641 | 0.801940 | 1.648571 | 0.001472 | 0.001263 | 0.001199 |
| add_cv_test.test | RUN | 0.246498 | 0.763769 | 1.588051 | 0.001258 | 0.001170 | 0.001172 |
| add_const_test.test | RUN | 0.244534 | 0.740481 | 1.582550 | 0.001171 | 0.001014 | 0.001170 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.086661 | 0.206602 | 0.253629 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.092424 | 0.204925 | 0.272103 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.084044 | 0.196373 | 0.249485 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.084876 | 0.193359 | 0.248343 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.087369 | 0.196067 | 0.251415 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.085704 | 0.197615 | 0.251560 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.085460 | 0.200405 | 0.249195 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.083670 | 0.193109 | 0.252258 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.086114 | 0.193079 | 0.249665 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.085776 | 0.200168 | 0.252332 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.088823 | 0.200788 | 0.246654 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.088542 | 0.200396 | 0.255063 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.086638 | 0.201573 | 0.251525 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.086484 | 0.202643 | 0.256245 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.086860 | 0.197589 | 0.250260 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.087796 | 0.194298 | 0.253091 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.088218 | 0.201310 | 0.251195 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.087086 | 0.198271 | 0.256067 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.088029 | 0.197962 | 0.249764 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.088084 | 0.201406 | 0.244977 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.087320 | 0.198694 | 0.248943 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.085852 | 0.199419 | 0.248496 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.135850 | 0.426109 | 0.693453 | 0.001133 | 0.000946 | 0.001195 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.130264 | 0.426561 | 0.685006 | 0.001361 | 0.001253 | 0.001133 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.134108 | 0.440288 | 0.677498 | 0.001201 | 0.001141 | 0.001336 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.133885 | 0.425462 | 0.675004 | 0.000823 | 0.000875 | 0.000998 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.084504 | 0.286595 | 0.434629 | 0.000953 | 0.001002 | 0.001003 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.019× | 1.037×, 1.001× | 1.030× |
| clang | 1.046× | 1.042×, 1.049× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000799s | 0.000774s | 0.000790s | byte equality observed |
| add_cv_test.test | 10 | 0.000801s | 0.000784s | 0.000797s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000792s | 0.000789s | 0.000820s | byte equality observed |
| add_pointer_test.test | 10 | 0.000793s | 0.000793s | 0.000827s | byte equality observed |
| add_reference_test.test | 10 | 0.000806s | 0.000760s | 0.000796s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000803s | 0.000797s | 0.000809s | byte equality observed |
| add_volatile_test.test | 10 | 0.000791s | 0.000787s | 0.000788s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000863s | 0.000828s | 0.000849s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000801s | 0.000793s | 0.000783s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000857s | 0.000843s | 0.000871s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000794s | 0.000761s | 0.000788s | byte equality observed |
| alignment_of_test.test | 10 | 0.000810s | 0.000766s | 0.000804s | byte equality observed |
| common_type_2_test.test | 10 | 0.000792s | 0.000783s | 0.000836s | byte equality observed |
| common_type_3_test.test | 10 | 0.000808s | 0.000781s | 0.000818s | byte equality observed |
| common_type_4_test.test | 10 | 0.000783s | 0.000795s | 0.000799s | byte equality observed |
| common_type_5_test.test | 10 | 0.000792s | 0.000780s | 0.000797s | byte equality observed |
| common_type_6_test.test | 10 | 0.000824s | 0.000801s | 0.000789s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000810s | 0.000782s | 0.000798s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000797s | 0.000788s | 0.000780s | byte equality observed |
| common_type_test.test | 10 | 0.000790s | 0.000783s | 0.000797s | byte equality observed |
| conditional_test.test | 10 | 0.000804s | 0.000778s | 0.000802s | byte equality observed |
| conjunction_test.test | 10 | 0.000778s | 0.000812s | 0.000798s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000793s | 0.000807s | 0.000796s | byte equality observed |
| copy_cv_test.test | 10 | 0.000781s | 0.000824s | 0.000800s | byte equality observed |
| copy_reference_test.test | 10 | 0.000783s | 0.000788s | 0.000782s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000777s | 0.000825s | 0.000810s | byte equality observed |
| decay_test.test | 10 | 0.000784s | 0.000792s | 0.000789s | byte equality observed |
| detected_or_test.test | 10 | 0.000790s | 0.000771s | 0.000801s | byte equality observed |
| detected_test.test | 10 | 0.000795s | 0.000800s | 0.000786s | byte equality observed |
| disjunction_test.test | 10 | 0.000799s | 0.000832s | 0.000787s | byte equality observed |
| enable_if_test.test | 10 | 0.000784s | 0.000792s | 0.000752s | byte equality observed |
| extent_test.test | 10 | 0.000779s | 0.000799s | 0.000760s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000779s | 0.000796s | 0.000801s | byte equality observed |
| function_traits_test.test | 10 | 0.000790s | 0.000797s | 0.000776s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000786s | 0.000783s | 0.000773s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000765s | 0.000809s | 0.000783s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000781s | 0.000799s | 0.000788s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000784s | 0.000803s | 0.000765s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000785s | 0.000800s | 0.000780s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000774s | 0.000811s | 0.000781s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000791s | 0.000785s | 0.000789s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000807s | 0.000808s | 0.000774s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000777s | 0.000824s | 0.000808s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000790s | 0.000809s | 0.000786s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000785s | 0.000811s | 0.000805s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000781s | 0.000777s | 0.000783s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000778s | 0.000819s | 0.000790s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000773s | 0.000810s | 0.000776s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000773s | 0.000811s | 0.000780s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000790s | 0.000803s | 0.000807s | byte equality observed |
| has_complement_test.test | 10 | 0.000781s | 0.000783s | 0.000798s | byte equality observed |
| has_dereference_test.test | 10 | 0.000772s | 0.000820s | 0.000790s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000793s | 0.000791s | 0.000775s | byte equality observed |
| has_divides_test.test | 10 | 0.000795s | 0.000797s | 0.000789s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000785s | 0.000784s | 0.000796s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000801s | 0.000811s | 0.000772s | byte equality observed |
| has_greater_test.test | 10 | 0.000801s | 0.000810s | 0.000804s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000775s | 0.000798s | 0.000790s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000790s | 0.000820s | 0.000788s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000781s | 0.000822s | 0.000773s | byte equality observed |
| has_less_test.test | 10 | 0.000793s | 0.000784s | 0.000800s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000784s | 0.000808s | 0.000801s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000771s | 0.000793s | 0.000788s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000796s | 0.000782s | 0.000775s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000775s | 0.000799s | 0.000772s | byte equality observed |
| has_minus_test.test | 10 | 0.000775s | 0.000778s | 0.000765s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000779s | 0.000802s | 0.000802s | byte equality observed |
| has_modulus_test.test | 10 | 0.000775s | 0.000803s | 0.000784s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000775s | 0.000805s | 0.000768s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000787s | 0.000785s | 0.000774s | byte equality observed |
| has_negate_test.test | 10 | 0.000779s | 0.000795s | 0.000786s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000797s | 0.000767s | 0.000786s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000787s | 0.000815s | 0.000771s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000783s | 0.000785s | 0.000774s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000790s | 0.000798s | 0.000797s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000773s | 0.000784s | 0.000776s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000792s | 0.000790s | 0.000803s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000801s | 0.000794s | 0.000761s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000793s | 0.000793s | 0.000771s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000781s | 0.000761s | 0.000778s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000770s | 0.000794s | 0.000795s | byte equality observed |
| has_plus_test.test | 10 | 0.000759s | 0.000782s | 0.000796s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000761s | 0.000794s | 0.000801s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000774s | 0.000787s | 0.000763s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000770s | 0.000784s | 0.000787s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000784s | 0.000790s | 0.000817s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000786s | 0.000800s | 0.000786s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000769s | 0.000778s | 0.000814s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000794s | 0.000779s | 0.000766s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000768s | 0.000782s | 0.000786s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000761s | 0.000784s | 0.000788s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000767s | 0.000775s | 0.000776s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000777s | 0.000800s | 0.000778s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000778s | 0.000789s | 0.000767s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000778s | 0.000794s | 0.000775s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000793s | 0.000784s | 0.000784s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000807s | 0.000834s | 0.000811s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000811s | 0.000832s | 0.000807s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000820s | 0.000840s | 0.000844s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000763s | 0.000788s | 0.000799s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000809s | 0.000803s | 0.000776s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000771s | 0.000801s | 0.000818s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000784s | 0.000832s | 0.000822s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000775s | 0.000793s | 0.000823s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000795s | 0.000806s | 0.000773s | byte equality observed |
| integral_constant_test.test | 10 | 0.000363s | 0.000368s | 0.000782s | byte equality observed |
| is_abstract_test.test | 10 | 0.000774s | 0.000788s | 0.000799s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000808s | 0.000773s | 0.000816s | byte equality observed |
| is_array_test.test | 10 | 0.000783s | 0.000796s | 0.000792s | byte equality observed |
| is_assignable_test.test | 10 | 0.000795s | 0.000820s | 0.000793s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000781s | 0.000813s | 0.000792s | byte equality observed |
| is_base_of_test.test | 10 | 0.000789s | 0.000768s | 0.000786s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000767s | 0.000789s | 0.000812s | byte equality observed |
| is_class_test.test | 10 | 0.000776s | 0.000799s | 0.000780s | byte equality observed |
| is_complete_test.test | 10 | 0.000777s | 0.000811s | 0.000806s | byte equality observed |
| is_complex_test.test | 10 | 0.000767s | 0.000843s | 0.000798s | byte equality observed |
| is_compound_test.test | 10 | 0.000801s | 0.000830s | 0.000791s | byte equality observed |
| is_const_test.test | 10 | 0.000789s | 0.000804s | 0.000793s | byte equality observed |
| is_constructible_test.test | 10 | 0.000791s | 0.000797s | 0.000801s | byte equality observed |
| is_convertible_test.test | 10 | 0.000781s | 0.000798s | 0.000796s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000785s | 0.000791s | 0.000792s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000776s | 0.000814s | 0.000827s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000780s | 0.000813s | 0.000811s | byte equality observed |
| is_destructible_test.test | 10 | 0.000793s | 0.000797s | 0.000804s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000789s | 0.000808s | 0.000804s | byte equality observed |
| is_detected_test.test | 10 | 0.000788s | 0.000828s | 0.000778s | byte equality observed |
| is_empty_test.test | 10 | 0.000767s | 0.000817s | 0.000803s | byte equality observed |
| is_enum_test.test | 10 | 0.000759s | 0.000796s | 0.000821s | byte equality observed |
| is_final_test.test | 10 | 0.000769s | 0.000820s | 0.000793s | byte equality observed |
| is_float_test.test | 10 | 0.000801s | 0.000826s | 0.000783s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000799s | 0.000801s | 0.000802s | byte equality observed |
| is_function_test.test | 10 | 0.000762s | 0.000806s | 0.000803s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000775s | 0.000806s | 0.000804s | byte equality observed |
| is_integral_test.test | 10 | 0.000782s | 0.000790s | 0.000776s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000780s | 0.000786s | 0.000827s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000782s | 0.000809s | 0.000799s | byte equality observed |
| is_member_func_test.test | 10 | 0.000784s | 0.000796s | 0.000793s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000797s | 0.000790s | 0.000804s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000798s | 0.000790s | 0.000817s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000800s | 0.000789s | 0.000783s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000806s | 0.000796s | 0.000822s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000810s | 0.000794s | 0.000841s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000801s | 0.000810s | 0.000870s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000797s | 0.000807s | 0.000871s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000813s | 0.000781s | 0.000876s | byte equality observed |
| is_object_test.test | 10 | 0.000780s | 0.000786s | 0.000876s | byte equality observed |
| is_pod_test.test | 10 | 0.000795s | 0.000802s | 0.000883s | byte equality observed |
| is_pointer_test.test | 10 | 0.000796s | 0.000800s | 0.000895s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000800s | 0.000830s | 0.000866s | byte equality observed |
| is_reference_test.test | 10 | 0.000800s | 0.000807s | 0.000864s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000808s | 0.000832s | 0.000883s | byte equality observed |
| is_same_test.test | 10 | 0.000803s | 0.000828s | 0.000870s | byte equality observed |
| is_scalar_test.test | 10 | 0.000782s | 0.000818s | 0.000879s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000793s | 0.000852s | 0.000864s | byte equality observed |
| is_signed_test.test | 10 | 0.000794s | 0.000817s | 0.000875s | byte equality observed |
| is_stateless_test.test | 10 | 0.000775s | 0.000839s | 0.000869s | byte equality observed |
| is_swappable_test.test | 10 | 0.000795s | 0.000813s | 0.000884s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000807s | 0.000849s | 0.000888s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000784s | 0.000827s | 0.000866s | byte equality observed |
| is_union_test.test | 10 | 0.000778s | 0.000852s | 0.000889s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000780s | 0.000863s | 0.000869s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000816s | 0.000826s | 0.000892s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000806s | 0.000831s | 0.000866s | byte equality observed |
| is_void_test.test | 10 | 0.000818s | 0.000831s | 0.000876s | byte equality observed |
| is_volatile_test.test | 10 | 0.000844s | 0.000846s | 0.000886s | byte equality observed |
| make_signed_test.test | 10 | 0.000823s | 0.000835s | 0.000866s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000808s | 0.000822s | 0.000853s | byte equality observed |
| make_void_test.test | 10 | 0.000807s | 0.000822s | 0.000874s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000383s | 0.000387s | 0.000883s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000378s | 0.000389s | 0.000888s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000376s | 0.000374s | 0.000901s | byte equality observed |
| negation_test.test | 10 | 0.000839s | 0.000839s | 0.000885s | byte equality observed |
| promote_basic_test.test | 10 | 0.000379s | 0.000385s | 0.000876s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000382s | 0.000379s | 0.000874s | byte equality observed |
| promote_enum_test.test | 10 | 0.000375s | 0.000377s | 0.000867s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000372s | 0.000391s | 0.000876s | byte equality observed |
| rank_test.test | 10 | 0.000819s | 0.000837s | 0.000875s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000842s | 0.000865s | 0.000882s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000827s | 0.000849s | 0.000888s | byte equality observed |
| remove_const_test.test | 10 | 0.000827s | 0.000855s | 0.000898s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000805s | 0.000826s | 0.000896s | byte equality observed |
| remove_cv_test.test | 10 | 0.000809s | 0.000843s | 0.000908s | byte equality observed |
| remove_extent_test.test | 10 | 0.000793s | 0.000820s | 0.000896s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000823s | 0.000876s | 0.000869s | byte equality observed |
| remove_reference_test.test | 10 | 0.000824s | 0.000826s | 0.000892s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000805s | 0.000843s | 0.000877s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000805s | 0.000829s | 0.000904s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000835s | 0.000821s | 0.000894s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000792s | 0.000825s | 0.000883s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000821s | 0.000828s | 0.000847s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000836s | 0.000812s | 0.000864s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000799s | 0.000814s | 0.000845s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000810s | 0.000836s | 0.000868s | byte equality observed |
| type_identity_test.test | 10 | 0.000824s | 0.000820s | 0.000849s | byte equality observed |
| type_traits_test.test | 10 | 0.000381s | 0.000384s | 0.000880s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000882s | 0.000865s | 0.000925s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
