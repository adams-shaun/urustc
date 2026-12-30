# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.099642 | 0.278416 | 0.365483 | 0.001283 | 0.001246 | 0.001222 |
| type_traits_test.test | RUN | 0.130978 | 0.285378 | 0.370136 | 0.000424 | 0.000540 | 0.001012 |
| type_identity_test.test | RUN | 0.271802 | 0.965601 | 1.947427 | 0.001290 | 0.001243 | 0.001092 |
| tricky_rvalue_test.test | RUN | 0.088508 | 0.224660 | 0.291008 | 0.001109 | 0.001416 | 0.001015 |
| tricky_partial_spec_test.test | RUN | 0.109078 | 0.311429 | 0.452091 | 0.001109 | 0.001172 | 0.001047 |
| tricky_is_enum_test.test | RUN | 0.086525 | 0.211807 | 0.265544 | 0.001379 | 0.001367 | 0.000924 |
| tricky_incomplete_type_test.test | RUN | 0.137154 | 0.324302 | 0.443143 | 0.001158 | 0.001182 | 0.001043 |
| tricky_function_type_test.test | RUN | 0.115001 | 0.345492 | 0.511528 | 0.001362 | 0.001210 | 0.001039 |
| tricky_add_pointer_test.test | RUN | 0.178109 | 0.572386 | 1.095979 | 0.001097 | 0.001373 | 0.001012 |
| tricky_abstract_type_test.test | RUN | 0.089008 | 0.209460 | 0.277322 | 0.001059 | 0.001378 | 0.001148 |
| remove_volatile_test.test | RUN | 0.239843 | 0.832765 | 1.754889 | 0.001189 | 0.001399 | 0.001173 |
| remove_reference_test.test | RUN | 0.247227 | 0.883479 | 1.829537 | 0.001336 | 0.001432 | 0.001295 |
| remove_pointer_test.test | RUN | 0.268086 | 0.923386 | 1.922544 | 0.001214 | 0.001330 | 0.001166 |
| remove_extent_test.test | RUN | 0.252705 | 0.892918 | 1.836001 | 0.001216 | 0.001407 | 0.001241 |
| remove_cv_test.test | RUN | 0.251007 | 0.892763 | 1.857706 | 0.001224 | 0.001388 | 0.001098 |
| remove_cv_ref_test.test | RUN | 0.547774 | 2.195913 | 4.470699 | 0.001256 | 0.001270 | 0.000972 |
| remove_const_test.test | RUN | 0.247266 | 0.826123 | 1.742407 | 0.001220 | 0.001319 | 0.000977 |
| remove_bounds_test.test | RUN | 0.255470 | 0.893042 | 1.806875 | 0.001324 | 0.001305 | 0.001023 |
| remove_all_extents_test.test | RUN | 0.257420 | 0.885920 | 1.820188 | 0.001097 | 0.001240 | 0.001105 |
| rank_test.test | RUN | 0.090850 | 0.223939 | 0.270206 | 0.001353 | 0.001219 | 0.000973 |
| promote_mpl_test.test | RUN | 0.076305 | 0.198581 | 0.200701 | 0.000508 | 0.000572 | 0.001018 |
| promote_enum_test.test | RUN | 0.017145 | 0.048173 | 0.045159 | 0.000483 | 0.000556 | 0.001005 |
| promote_enum_msvc_bug_test.test | RUN | 0.015120 | 0.040592 | 0.037865 | 0.000489 | 0.000491 | 0.001046 |
| promote_basic_test.test | RUN | 0.019124 | 0.054879 | 0.045386 | 0.000463 | 0.000558 | 0.000940 |
| negation_test.test | RUN | 0.084434 | 0.215504 | 0.244914 | 0.001125 | 0.001189 | 0.000965 |
| mpl_interop_test3.test | RUN | 0.069852 | 0.184423 | 0.191228 | 0.000408 | 0.000495 | 0.000795 |
| mpl_interop_test2.test | RUN | 0.024697 | 0.052875 | 0.049773 | 0.000445 | 0.000527 | 0.001045 |
| mpl_interop_test1.test | RUN | 0.013668 | 0.036713 | 0.036327 | 0.000508 | 0.000501 | 0.001010 |
| make_void_test.test | RUN | 0.090038 | 0.219558 | 0.289386 | 0.001326 | 0.001251 | 0.000997 |
| make_unsigned_test.test | RUN | 0.104585 | 0.287810 | 0.391390 | 0.001240 | 0.001262 | 0.001002 |
| make_signed_test.test | RUN | 0.105389 | 0.288838 | 0.410306 | 0.001161 | 0.001165 | 0.000974 |
| is_volatile_test.test | RUN | 0.093164 | 0.248496 | 0.332067 | 0.001164 | 0.001223 | 0.001039 |
| is_void_test.test | RUN | 0.091315 | 0.232555 | 0.304310 | 0.001277 | 0.001438 | 0.001002 |
| is_virtual_base_of_test.test | RUN | 0.106108 | 0.296292 | 0.415055 | 0.001191 | 0.001274 | 0.001002 |
| is_unsigned_test.test | RUN | 0.092716 | 0.239647 | 0.310037 | 0.001098 | 0.001224 | 0.001025 |
| is_unscoped_enum_test.test | RUN | 0.089779 | 0.219339 | 0.261547 | 0.001064 | 0.001106 | 0.001012 |
| is_union_test.test | RUN | 0.098421 | 0.274475 | 0.376069 | 0.001262 | 0.001217 | 0.001090 |
| is_unbounded_array_test.test | RUN | 0.090101 | 0.234960 | 0.294547 | 0.001293 | 0.001466 | 0.001001 |
| is_trivially_copyable_test.test | RUN | 0.150287 | 0.485916 | 0.756017 | 0.001084 | 0.001309 | 0.001110 |
| is_swappable_test.test | RUN | 0.122675 | 0.359984 | 0.560821 | 0.001201 | 0.001281 | 0.001077 |
| is_stateless_test.test | RUN | 0.133933 | 0.415287 | 0.638501 | 0.001212 | 0.001252 | 0.001086 |
| is_signed_test.test | RUN | 0.091867 | 0.241452 | 0.314396 | 0.001372 | 0.001431 | 0.001071 |
| is_scoped_enum_test.test | RUN | 0.089678 | 0.215895 | 0.274720 | 0.001173 | 0.001320 | 0.001048 |
| is_scalar_test.test | RUN | 0.122036 | 0.374435 | 0.575228 | 0.001170 | 0.001183 | 0.000941 |
| is_same_test.test | RUN | 0.091649 | 0.232043 | 0.294129 | 0.001300 | 0.001175 | 0.000981 |
| is_rvalue_reference_test.test | RUN | 0.093860 | 0.254300 | 0.347614 | 0.001244 | 0.001435 | 0.001029 |
| is_reference_test.test | RUN | 0.094233 | 0.259207 | 0.358092 | 0.001080 | 0.001192 | 0.001037 |
| is_polymorphic_test.test | RUN | 0.097071 | 0.268962 | 0.381985 | 0.001185 | 0.001291 | 0.000993 |
| is_pointer_test.test | RUN | 0.097374 | 0.270950 | 0.366956 | 0.001176 | 0.001233 | 0.001009 |
| is_pod_test.test | RUN | 0.127268 | 0.434880 | 0.656943 | 0.000966 | 0.001493 | 0.001029 |
| is_object_test.test | RUN | 0.087029 | 0.222117 | 0.279255 | 0.001129 | 0.001409 | 0.001057 |
| is_nothrow_swappable_test.test | RUN | 0.131338 | 0.395757 | 0.614242 | 0.001223 | 0.001371 | 0.001020 |
| is_nothrow_move_constructible_test.test | RUN | 0.118558 | 0.417931 | 0.625110 | 0.001349 | 0.001204 | 0.001077 |
| is_nothrow_move_assignable_test.test | RUN | 0.126384 | 0.421818 | 0.643781 | 0.000832 | 0.001157 | 0.001001 |
| is_noncopyable_test.test | RUN | 0.090339 | 0.221423 | 0.287636 | 0.001163 | 0.001177 | 0.001002 |
| is_member_pointer_test.test | RUN | 0.091861 | 0.230833 | 0.298477 | 0.001073 | 0.001074 | 0.000952 |
| is_member_obj_test.test | RUN | 0.088739 | 0.234566 | 0.306063 | 0.001180 | 0.001470 | 0.001053 |
| is_member_func_test.test | RUN | 0.093475 | 0.245770 | 0.326230 | 0.001228 | 0.001313 | 0.001015 |
| is_lvalue_reference_test.test | RUN | 0.094827 | 0.256833 | 0.360977 | 0.001065 | 0.001275 | 0.001071 |
| is_list_constructible_test.test | RUN | 0.111696 | 0.304094 | 0.395519 | 0.001159 | 0.001093 | 0.000983 |
| is_integral_test.test | RUN | 0.114138 | 0.359866 | 0.548103 | 0.000864 | 0.001349 | 0.000949 |
| is_fundamental_test.test | RUN | 0.113586 | 0.361913 | 0.560727 | 0.001240 | 0.001077 | 0.000963 |
| is_function_test.test | RUN | 0.091989 | 0.246631 | 0.316726 | 0.001178 | 0.001165 | 0.001120 |
| is_floating_point_test.test | RUN | 0.097863 | 0.261523 | 0.354332 | 0.001354 | 0.001171 | 0.000974 |
| is_float_test.test | RUN | 0.096110 | 0.258416 | 0.362975 | 0.001354 | 0.001177 | 0.001003 |
| is_final_test.test | RUN | 0.095360 | 0.264142 | 0.371313 | 0.001173 | 0.000885 | 0.001104 |
| is_enum_test.test | RUN | 0.088618 | 0.223024 | 0.292874 | 0.001183 | 0.001200 | 0.001061 |
| is_empty_test.test | RUN | 0.093758 | 0.245740 | 0.325055 | 0.001170 | 0.001199 | 0.000949 |
| is_detected_test.test | RUN | 0.085521 | 0.211049 | 0.263267 | 0.001234 | 0.001307 | 0.001063 |
| is_detected_exact_test.test | RUN | 0.085290 | 0.209599 | 0.261579 | 0.001199 | 0.001159 | 0.001087 |
| is_destructible_test.test | RUN | 0.126687 | 0.406800 | 0.618336 | 0.001154 | 0.001306 | 0.001052 |
| is_default_constr_test.test | RUN | 0.128394 | 0.422342 | 0.630672 | 0.001167 | 0.001444 | 0.001077 |
| is_copy_constructible_test.test | RUN | 0.133883 | 0.449231 | 0.684575 | 0.001241 | 0.001227 | 0.001045 |
| is_copy_assignable_test.test | RUN | 0.125988 | 0.430980 | 0.677757 | 0.001378 | 0.001345 | 0.001145 |
| is_convertible_test.test | RUN | 0.124107 | 0.388915 | 0.552298 | 0.001251 | 0.001344 | 0.000974 |
| is_constructible_test.test | RUN | 0.103144 | 0.284009 | 0.393237 | 0.001084 | 0.001416 | 0.000944 |
| is_const_test.test | RUN | 0.093577 | 0.242909 | 0.324192 | 0.001144 | 0.000943 | 0.001026 |
| is_compound_test.test | RUN | 0.088046 | 0.214387 | 0.262063 | 0.001190 | 0.001070 | 0.001144 |
| is_complex_test.test | RUN | 0.118807 | 0.280454 | 0.372007 | 0.001229 | 0.001367 | 0.000975 |
| is_complete_test.test | RUN | 0.104570 | 0.289698 | 0.411511 | 0.001230 | 0.001156 | 0.000999 |
| is_class_test.test | RUN | 0.096917 | 0.248422 | 0.355898 | 0.001270 | 0.001033 | 0.001028 |
| is_bounded_array_test.test | RUN | 0.092024 | 0.224376 | 0.306926 | 0.001184 | 0.001249 | 0.000923 |
| is_base_of_test.test | RUN | 0.099140 | 0.253548 | 0.347537 | 0.001239 | 0.001408 | 0.000904 |
| is_base_and_derived_test.test | RUN | 0.096773 | 0.249920 | 0.329958 | 0.001247 | 0.001227 | 0.001001 |
| is_assignable_test.test | RUN | 0.117088 | 0.354171 | 0.521489 | 0.001145 | 0.001187 | 0.001087 |
| is_array_test.test | RUN | 0.093312 | 0.245055 | 0.331343 | 0.001170 | 0.001103 | 0.001039 |
| is_arithmetic_test.test | RUN | 0.117623 | 0.357749 | 0.554254 | 0.001165 | 0.001357 | 0.001040 |
| is_abstract_test.test | RUN | 0.213376 | 0.974293 | 1.976819 | 0.001169 | 0.001152 | 0.001082 |
| integral_constant_test.test | RUN | 0.013865 | 0.039566 | 0.038415 | 0.000465 | 0.000604 | 0.000999 |
| has_virtual_destructor_test.test | RUN | 0.100281 | 0.282215 | 0.401529 | 0.001140 | 0.001369 | 0.001060 |
| has_unary_plus_test.test | RUN | 0.197350 | 1.027243 | 1.419048 | 0.001444 | 0.001465 | 0.001097 |
| has_unary_minus_test.test | RUN | 0.193830 | 1.037789 | 1.400650 | 0.001039 | 0.001300 | 0.001062 |
| has_trivial_move_constructor_test.test | RUN | 0.130355 | 0.419629 | 0.670786 | 0.001159 | 0.001229 | 0.001087 |
| has_trivial_move_assign_test.test | RUN | 0.131692 | 0.424524 | 0.645982 | 0.001215 | 0.001483 | 0.001067 |
| has_trivial_destructor_test.test | RUN | 0.123468 | 0.429461 | 0.675553 | 0.001082 | 0.001247 | 0.001003 |
| has_trivial_copy_test.test | RUN | 0.132538 | 0.452404 | 0.670915 | 0.001316 | 0.001401 | 0.001125 |
| has_trivial_constr_test.test | RUN | 0.133864 | 0.453531 | 0.684573 | 0.001122 | 0.001624 | 0.001057 |
| has_trivial_assign_test.test | RUN | 0.135275 | 0.451681 | 0.668238 | 0.001254 | 0.001400 | 0.001120 |
| has_right_shift_test.test | RUN | 0.202276 | 0.801922 | 1.548800 | 0.001173 | 0.001363 | 0.001007 |
| has_right_shift_assign_test.test | RUN | 0.194838 | 0.784742 | 1.439129 | 0.001220 | 0.000871 | 0.000927 |
| has_prefix_classes3_test.test | RUN | 0.140352 | 0.459183 | 0.701944 | 0.001373 | 0.001440 | 0.001007 |
| has_prefix_classes2_test.test | RUN | 0.140679 | 0.442532 | 0.693659 | 0.001256 | 0.001322 | 0.001133 |
| has_prefix_classes1_test.test | RUN | 0.142627 | 0.458021 | 0.700057 | 0.001204 | 0.001240 | 0.001045 |
| has_prefix_classes0_test.test | RUN | 0.141300 | 0.455807 | 0.703855 | 0.001276 | 0.001295 | 0.001041 |
| has_pre_increment_test.test | RUN | 0.194760 | 1.037541 | 1.445663 | 0.001175 | 0.001091 | 0.000982 |
| has_pre_decrement_test.test | RUN | 0.194717 | 1.034412 | 1.451021 | 0.001107 | 0.001194 | 0.000948 |
| has_postfix_classes3_test.test | RUN | 0.140382 | 0.454857 | 0.701392 | 0.001307 | 0.001300 | 0.001045 |
| has_postfix_classes2_test.test | RUN | 0.139686 | 0.452095 | 0.696508 | 0.001251 | 0.001113 | 0.001052 |
| has_postfix_classes1_test.test | RUN | 0.139607 | 0.457895 | 0.706008 | 0.001173 | 0.001196 | 0.001051 |
| has_postfix_classes0_test.test | RUN | 0.140214 | 0.453461 | 0.706220 | 0.001114 | 0.001192 | 0.001046 |
| has_post_increment_test.test | RUN | 0.191004 | 1.023813 | 1.457311 | 0.001210 | 0.001526 | 0.001187 |
| has_post_decrement_test.test | RUN | 0.190823 | 1.048706 | 1.458447 | 0.001096 | 0.001282 | 0.001006 |
| has_plus_test.test | RUN | 0.195333 | 0.796440 | 1.430659 | 0.001345 | 0.001390 | 0.001181 |
| has_plus_assign_test.test | RUN | 0.202366 | 0.792931 | 1.422173 | 0.001138 | 0.001302 | 0.001268 |
| has_operator_new_test.test | RUN | 0.131202 | 0.408131 | 0.655980 | 0.001405 | 0.001391 | 0.001205 |
| has_nothrow_destructor_test.test | RUN | 0.128546 | 0.449927 | 0.723478 | 0.001077 | 0.001322 | 0.001217 |
| has_nothrow_copy_test.test | RUN | 0.126993 | 0.426511 | 0.644146 | 0.001251 | 0.001514 | 0.001194 |
| has_nothrow_constr_test.test | RUN | 0.125005 | 0.409345 | 0.648851 | 0.001266 | 0.001257 | 0.001242 |
| has_nothrow_assign_test.test | RUN | 0.126797 | 0.418859 | 0.673516 | 0.001246 | 0.001306 | 0.001231 |
| has_not_equal_to_test.test | RUN | 0.196933 | 0.967299 | 1.471441 | 0.001325 | 0.001285 | 0.001192 |
| has_negate_test.test | RUN | 0.187620 | 0.739118 | 1.396015 | 0.001193 | 0.001059 | 0.001286 |
| has_multiplies_test.test | RUN | 0.193722 | 0.773372 | 1.432365 | 0.001231 | 0.001150 | 0.001289 |
| has_multiplies_assign_test.test | RUN | 0.194406 | 0.752311 | 1.405737 | 0.001222 | 0.001463 | 0.001232 |
| has_modulus_test.test | RUN | 0.193776 | 0.766700 | 1.416214 | 0.001302 | 0.001157 | 0.001378 |
| has_modulus_assign_test.test | RUN | 0.194089 | 0.777938 | 1.433763 | 0.001136 | 0.001171 | 0.001205 |
| has_minus_test.test | RUN | 0.200440 | 0.773922 | 1.436236 | 0.001202 | 0.001126 | 0.001033 |
| has_minus_assign_test.test | RUN | 0.203977 | 0.759388 | 1.441205 | 0.001086 | 0.001343 | 0.001050 |
| has_logical_or_test.test | RUN | 0.194628 | 0.780771 | 1.413227 | 0.001268 | 0.001295 | 0.001044 |
| has_logical_not_test.test | RUN | 0.193399 | 0.746822 | 1.361501 | 0.001226 | 0.001105 | 0.001131 |
| has_logical_and_test.test | RUN | 0.197568 | 0.769936 | 1.401853 | 0.001320 | 0.001167 | 0.001075 |
| has_less_test.test | RUN | 0.197555 | 0.974792 | 1.426303 | 0.001243 | 0.001251 | 0.001055 |
| has_less_equal_test.test | RUN | 0.195098 | 1.000511 | 1.413141 | 0.001234 | 0.001058 | 0.001159 |
| has_left_shift_test.test | RUN | 0.215169 | 0.979512 | 1.798557 | 0.001251 | 0.001169 | 0.001225 |
| has_left_shift_assign_test.test | RUN | 0.193570 | 0.777850 | 1.388017 | 0.001231 | 0.001307 | 0.001012 |
| has_greater_test.test | RUN | 0.197766 | 0.973120 | 1.409394 | 0.001083 | 0.001348 | 0.000965 |
| has_greater_equal_test.test | RUN | 0.199112 | 0.964434 | 1.442383 | 0.001516 | 0.001066 | 0.001033 |
| has_equal_to_test.test | RUN | 0.197343 | 0.971596 | 1.399991 | 0.001233 | 0.001380 | 0.001117 |
| has_divides_test.test | RUN | 0.196272 | 0.777154 | 1.457994 | 0.001214 | 0.001325 | 0.001026 |
| has_divides_assign_test.test | RUN | 0.201441 | 0.757751 | 1.446497 | 0.001317 | 0.001362 | 0.000910 |
| has_dereference_test.test | RUN | 0.193263 | 0.734230 | 1.357624 | 0.000897 | 0.001310 | 0.001071 |
| has_complement_test.test | RUN | 0.197364 | 0.990682 | 1.389315 | 0.001216 | 0.001231 | 0.001113 |
| has_bit_xor_test.test | RUN | 0.199411 | 0.765351 | 1.448801 | 0.001092 | 0.001061 | 0.001049 |
| has_bit_xor_assign_test.test | RUN | 0.191635 | 0.765731 | 1.443849 | 0.001158 | 0.001508 | 0.001063 |
| has_bit_or_test.test | RUN | 0.189202 | 0.746336 | 1.400606 | 0.001131 | 0.001447 | 0.001099 |
| has_bit_or_assign_test.test | RUN | 0.195867 | 0.775156 | 1.390577 | 0.001233 | 0.001312 | 0.001138 |
| has_bit_and_test.test | RUN | 0.193330 | 0.772980 | 1.445234 | 0.001130 | 0.001293 | 0.001092 |
| has_bit_and_assign_test.test | RUN | 0.195430 | 0.773736 | 1.436214 | 0.001278 | 0.001601 | 0.001062 |
| has_binary_classes9_test.test | RUN | 0.208939 | 0.907515 | 1.606285 | 0.001054 | 0.001442 | 0.001192 |
| has_binary_classes8_test.test | RUN | 0.209902 | 0.920543 | 1.607209 | 0.001174 | 0.001096 | 0.001099 |
| has_binary_classes7_test.test | RUN | 0.210592 | 0.906295 | 1.657947 | 0.001071 | 0.001287 | 0.000970 |
| has_binary_classes6_test.test | RUN | 0.206477 | 0.877593 | 1.659731 | 0.001265 | 0.001394 | 0.000970 |
| has_binary_classes5_test.test | RUN | 0.207814 | 0.882943 | 1.620777 | 0.001087 | 0.001410 | 0.001126 |
| has_binary_classes4_test.test | RUN | 0.209062 | 0.918639 | 1.597703 | 0.001119 | 0.001159 | 0.001140 |
| has_binary_classes3_test.test | RUN | 0.209994 | 0.919838 | 1.646857 | 0.001154 | 0.001182 | 0.001182 |
| has_binary_classes2_test.test | RUN | 0.214766 | 0.927116 | 1.629302 | 0.001206 | 0.001285 | 0.001103 |
| has_binary_classes1_test.test | RUN | 0.211064 | 0.894820 | 1.609532 | 0.001191 | 0.001293 | 0.001048 |
| has_binary_classes0_test.test | RUN | 0.212704 | 0.937474 | 1.587475 | 0.001201 | 0.001363 | 0.001078 |
| function_traits_test.test | RUN | 0.094589 | 0.242477 | 0.334578 | 0.001352 | 0.001374 | 0.001148 |
| floating_point_promotion_test.test | RUN | 0.092039 | 0.237479 | 0.310487 | 0.001089 | 0.001433 | 0.001060 |
| extent_test.test | RUN | 0.092725 | 0.240181 | 0.328290 | 0.001240 | 0.001370 | 0.000973 |
| enable_if_test.test | RUN | 0.086223 | 0.200643 | 0.259567 | 0.001130 | 0.001266 | 0.001129 |
| disjunction_test.test | RUN | 0.091454 | 0.208488 | 0.266436 | 0.001119 | 0.001173 | 0.001113 |
| detected_test.test | RUN | 0.089243 | 0.191740 | 0.255616 | 0.001241 | 0.001357 | 0.000958 |
| detected_or_test.test | RUN | 0.087758 | 0.201631 | 0.277673 | 0.001221 | 0.001381 | 0.001048 |
| decay_test.test | RUN | 0.238701 | 0.814574 | 1.549709 | 0.001467 | 0.001154 | 0.001065 |
| cxx14_aliases_test.test | RUN | 0.140997 | 0.314385 | 0.422734 | 0.001315 | 0.001116 | 0.000957 |
| copy_reference_test.test | RUN | 0.091901 | 0.209405 | 0.274813 | 0.001274 | 0.001338 | 0.001030 |
| copy_cv_test.test | RUN | 0.090981 | 0.219946 | 0.299588 | 0.001180 | 0.001357 | 0.001074 |
| copy_cv_ref_test.test | RUN | 0.131486 | 0.366595 | 0.650530 | 0.001156 | 0.001590 | 0.001027 |
| conjunction_test.test | RUN | 0.087281 | 0.209541 | 0.278040 | 0.001203 | 0.001335 | 0.001073 |
| conditional_test.test | RUN | 0.088310 | 0.209223 | 0.268191 | 0.001365 | 0.001267 | 0.001106 |
| common_type_test.test | RUN | 0.120914 | 0.321338 | 0.526991 | 0.001155 | 0.001127 | 0.001075 |
| common_type_sfinae_test.test | RUN | 0.087863 | 0.203420 | 0.258467 | 0.001186 | 0.001142 | 0.001060 |
| common_type_sfinae2_test.test | RUN | 0.089179 | 0.211137 | 0.276939 | 0.001162 | 0.001141 | 0.001158 |
| common_type_6_test.test | RUN | 0.092926 | 0.217078 | 0.288696 | 0.001514 | 0.001372 | 0.001089 |
| common_type_5_test.test | RUN | 0.093124 | 0.214968 | 0.280828 | 0.001187 | 0.001188 | 0.001128 |
| common_type_4_test.test | RUN | 0.098700 | 0.235530 | 0.333032 | 0.001195 | 0.001111 | 0.001012 |
| common_type_3_test.test | RUN | 0.085777 | 0.200205 | 0.256114 | 0.001211 | 0.001157 | 0.000983 |
| common_type_2_test.test | RUN | 0.121639 | 0.316904 | 0.506393 | 0.001374 | 0.001481 | 0.001021 |
| alignment_of_test.test | RUN | 0.096540 | 0.260487 | 0.335629 | 0.001132 | 0.001148 | 0.000933 |
| alignment_of_a2_test.test | RUN | 0.095800 | 0.253272 | 0.331595 | 0.001273 | 0.001302 | 0.001018 |
| aligned_storage_test.test | RUN | 0.097114 | 0.256786 | 0.309025 | 0.001356 | 0.001214 | 0.001019 |
| aligned_storage_empy_test.test | RUN | 0.113781 | 0.283144 | 0.419641 | 0.001183 | 0.001471 | 0.001052 |
| aligned_storage_a2_test.test | RUN | 0.097829 | 0.254680 | 0.307600 | 0.001226 | 0.001534 | 0.001102 |
| add_volatile_test.test | RUN | 0.218118 | 0.712882 | 1.444206 | 0.001072 | 0.001293 | 0.001073 |
| add_rvalue_reference_test.test | RUN | 0.248009 | 0.818591 | 1.657889 | 0.001408 | 0.001300 | 0.001003 |
| add_reference_test.test | RUN | 0.238938 | 0.800289 | 1.633653 | 0.001223 | 0.001304 | 0.001047 |
| add_pointer_test.test | RUN | 0.151427 | 0.458324 | 0.863968 | 0.001460 | 0.001330 | 0.001083 |
| add_lvalue_reference_test.test | RUN | 0.237296 | 0.792277 | 1.735424 | 0.001122 | 0.001359 | 0.001090 |
| add_cv_test.test | RUN | 0.224794 | 0.733839 | 1.648272 | 0.001096 | 0.000828 | 0.001115 |
| add_const_test.test | RUN | 0.226170 | 0.729726 | 1.512081 | 0.001245 | 0.001136 | 0.001035 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.083365 | 0.195250 | 0.247715 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.084222 | 0.196367 | 0.256739 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.081759 | 0.193635 | 0.247426 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.082643 | 0.193855 | 0.246031 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.082314 | 0.192254 | 0.251491 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.082637 | 0.193490 | 0.240998 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.080280 | 0.196252 | 0.242525 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.081461 | 0.191793 | 0.239509 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.082374 | 0.190703 | 0.243776 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.081021 | 0.193668 | 0.244474 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.080968 | 0.193741 | 0.243290 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.082470 | 0.192414 | 0.241403 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.082753 | 0.193089 | 0.245663 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.080969 | 0.189591 | 0.242779 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.080639 | 0.192005 | 0.240083 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.081756 | 0.190363 | 0.239521 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.081286 | 0.194953 | 0.242665 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.081584 | 0.191206 | 0.245487 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.080703 | 0.194450 | 0.242685 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.081397 | 0.193076 | 0.236852 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.082105 | 0.192149 | 0.248368 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.083122 | 0.190731 | 0.245733 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.131199 | 0.419317 | 0.657999 | 0.001198 | 0.001472 | 0.001057 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.125449 | 0.417370 | 0.658539 | 0.001246 | 0.001354 | 0.001084 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.127178 | 0.408242 | 0.647788 | 0.000792 | 0.001132 | 0.000748 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.128581 | 0.404209 | 0.598793 | 0.000860 | 0.001272 | 0.001016 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.081665 | 0.292740 | 0.416461 | 0.000875 | 0.000959 | 0.000806 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.002×, 1.000× | 1.002× |
| clang | 1.028× | 1.028×, 1.029× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000747s | 0.000764s | 0.000757s | byte equality observed |
| add_cv_test.test | 10 | 0.000761s | 0.000771s | 0.000746s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000744s | 0.000733s | 0.000785s | byte equality observed |
| add_pointer_test.test | 10 | 0.000758s | 0.000746s | 0.000742s | byte equality observed |
| add_reference_test.test | 10 | 0.000761s | 0.000763s | 0.000746s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000768s | 0.000762s | 0.000733s | byte equality observed |
| add_volatile_test.test | 10 | 0.000747s | 0.000750s | 0.000757s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000813s | 0.000819s | 0.000805s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000755s | 0.000758s | 0.000751s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000811s | 0.000787s | 0.000844s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000756s | 0.000755s | 0.000771s | byte equality observed |
| alignment_of_test.test | 10 | 0.000731s | 0.000753s | 0.000766s | byte equality observed |
| common_type_2_test.test | 10 | 0.000765s | 0.000751s | 0.000771s | byte equality observed |
| common_type_3_test.test | 10 | 0.000750s | 0.000780s | 0.000770s | byte equality observed |
| common_type_4_test.test | 10 | 0.000744s | 0.000775s | 0.000768s | byte equality observed |
| common_type_5_test.test | 10 | 0.000751s | 0.000764s | 0.000780s | byte equality observed |
| common_type_6_test.test | 10 | 0.000752s | 0.000746s | 0.000752s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000745s | 0.000753s | 0.000748s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000762s | 0.000782s | 0.000770s | byte equality observed |
| common_type_test.test | 10 | 0.000774s | 0.000758s | 0.000791s | byte equality observed |
| conditional_test.test | 10 | 0.000765s | 0.000752s | 0.000762s | byte equality observed |
| conjunction_test.test | 10 | 0.000768s | 0.000755s | 0.000777s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000769s | 0.000742s | 0.000769s | byte equality observed |
| copy_cv_test.test | 10 | 0.000758s | 0.000769s | 0.000758s | byte equality observed |
| copy_reference_test.test | 10 | 0.000770s | 0.000753s | 0.000765s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000773s | 0.000748s | 0.000749s | byte equality observed |
| decay_test.test | 10 | 0.000753s | 0.000773s | 0.000767s | byte equality observed |
| detected_or_test.test | 10 | 0.000757s | 0.000759s | 0.000778s | byte equality observed |
| detected_test.test | 10 | 0.000749s | 0.000770s | 0.000796s | byte equality observed |
| disjunction_test.test | 10 | 0.000749s | 0.000771s | 0.000775s | byte equality observed |
| enable_if_test.test | 10 | 0.000767s | 0.000731s | 0.000751s | byte equality observed |
| extent_test.test | 10 | 0.000772s | 0.000742s | 0.000767s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000762s | 0.000771s | 0.000764s | byte equality observed |
| function_traits_test.test | 10 | 0.000758s | 0.000783s | 0.000761s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000770s | 0.000773s | 0.000761s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000786s | 0.000767s | 0.000765s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000793s | 0.000756s | 0.000738s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000780s | 0.000753s | 0.000786s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000773s | 0.000764s | 0.000766s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000782s | 0.000761s | 0.000795s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000769s | 0.000752s | 0.000759s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000774s | 0.000750s | 0.000768s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000772s | 0.000764s | 0.000762s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000763s | 0.000771s | 0.000782s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000756s | 0.000765s | 0.000772s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000755s | 0.000771s | 0.000798s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000784s | 0.000767s | 0.000774s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000759s | 0.000750s | 0.000777s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000761s | 0.000778s | 0.000786s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000761s | 0.000757s | 0.000776s | byte equality observed |
| has_complement_test.test | 10 | 0.000754s | 0.000772s | 0.000769s | byte equality observed |
| has_dereference_test.test | 10 | 0.000754s | 0.000770s | 0.000768s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000786s | 0.000770s | 0.000757s | byte equality observed |
| has_divides_test.test | 10 | 0.000779s | 0.000775s | 0.000783s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000758s | 0.000773s | 0.000746s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000755s | 0.000751s | 0.000762s | byte equality observed |
| has_greater_test.test | 10 | 0.000754s | 0.000766s | 0.000750s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000773s | 0.000772s | 0.000761s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000765s | 0.000769s | 0.000763s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000770s | 0.000758s | 0.000757s | byte equality observed |
| has_less_test.test | 10 | 0.000758s | 0.000760s | 0.000781s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000765s | 0.000750s | 0.000779s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000769s | 0.000756s | 0.000763s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000758s | 0.000759s | 0.000794s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000731s | 0.000754s | 0.000754s | byte equality observed |
| has_minus_test.test | 10 | 0.000757s | 0.000760s | 0.000778s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000759s | 0.000767s | 0.000782s | byte equality observed |
| has_modulus_test.test | 10 | 0.000745s | 0.000781s | 0.000771s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000756s | 0.000779s | 0.000767s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000768s | 0.000783s | 0.000793s | byte equality observed |
| has_negate_test.test | 10 | 0.000762s | 0.000783s | 0.000779s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000770s | 0.000779s | 0.000787s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000760s | 0.000757s | 0.000781s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000785s | 0.000769s | 0.000782s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000752s | 0.000753s | 0.000763s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000762s | 0.000755s | 0.000798s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000761s | 0.000771s | 0.000803s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000778s | 0.000789s | 0.000770s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000761s | 0.000764s | 0.000770s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000766s | 0.000751s | 0.000769s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000753s | 0.000772s | 0.000761s | byte equality observed |
| has_plus_test.test | 10 | 0.000771s | 0.000776s | 0.000755s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000754s | 0.000796s | 0.000771s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000769s | 0.000779s | 0.000761s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000776s | 0.000777s | 0.000753s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000754s | 0.000753s | 0.000792s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000752s | 0.000759s | 0.000774s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000765s | 0.000759s | 0.000746s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000774s | 0.000762s | 0.000757s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000763s | 0.000757s | 0.000753s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000770s | 0.000771s | 0.000751s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000773s | 0.000756s | 0.000749s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000769s | 0.000753s | 0.000783s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000775s | 0.000750s | 0.000810s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000768s | 0.000758s | 0.000796s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000760s | 0.000783s | 0.000798s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000790s | 0.000800s | 0.000785s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000797s | 0.000787s | 0.000842s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000787s | 0.000787s | 0.000810s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000765s | 0.000752s | 0.000750s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000773s | 0.000742s | 0.000735s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000774s | 0.000748s | 0.000753s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000757s | 0.000803s | 0.000767s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000755s | 0.000736s | 0.000761s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000738s | 0.000751s | 0.000752s | byte equality observed |
| integral_constant_test.test | 10 | 0.000362s | 0.000363s | 0.000763s | byte equality observed |
| is_abstract_test.test | 10 | 0.000762s | 0.000744s | 0.000753s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000774s | 0.000759s | 0.000759s | byte equality observed |
| is_array_test.test | 10 | 0.000756s | 0.000765s | 0.000785s | byte equality observed |
| is_assignable_test.test | 10 | 0.000744s | 0.000755s | 0.000753s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000773s | 0.000777s | 0.000749s | byte equality observed |
| is_base_of_test.test | 10 | 0.000749s | 0.000787s | 0.000752s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000759s | 0.000759s | 0.000760s | byte equality observed |
| is_class_test.test | 10 | 0.000749s | 0.000780s | 0.000765s | byte equality observed |
| is_complete_test.test | 10 | 0.000762s | 0.000766s | 0.000759s | byte equality observed |
| is_complex_test.test | 10 | 0.000752s | 0.000785s | 0.000787s | byte equality observed |
| is_compound_test.test | 10 | 0.000772s | 0.000753s | 0.000736s | byte equality observed |
| is_const_test.test | 10 | 0.000736s | 0.000736s | 0.000773s | byte equality observed |
| is_constructible_test.test | 10 | 0.000760s | 0.000759s | 0.000759s | byte equality observed |
| is_convertible_test.test | 10 | 0.000763s | 0.000770s | 0.000753s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000745s | 0.000746s | 0.000771s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000781s | 0.000746s | 0.000746s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000746s | 0.000787s | 0.000783s | byte equality observed |
| is_destructible_test.test | 10 | 0.000755s | 0.000765s | 0.000777s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000736s | 0.000768s | 0.000782s | byte equality observed |
| is_detected_test.test | 10 | 0.000757s | 0.000752s | 0.000760s | byte equality observed |
| is_empty_test.test | 10 | 0.000772s | 0.000781s | 0.000753s | byte equality observed |
| is_enum_test.test | 10 | 0.000773s | 0.000762s | 0.000792s | byte equality observed |
| is_final_test.test | 10 | 0.000753s | 0.000788s | 0.000760s | byte equality observed |
| is_float_test.test | 10 | 0.000765s | 0.000752s | 0.000768s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000773s | 0.000722s | 0.000739s | byte equality observed |
| is_function_test.test | 10 | 0.000776s | 0.000748s | 0.000760s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000767s | 0.000758s | 0.000743s | byte equality observed |
| is_integral_test.test | 10 | 0.000753s | 0.000782s | 0.000761s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000752s | 0.000764s | 0.000779s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000768s | 0.000756s | 0.000755s | byte equality observed |
| is_member_func_test.test | 10 | 0.000754s | 0.000762s | 0.000767s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000771s | 0.000764s | 0.000752s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000748s | 0.000745s | 0.000755s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000762s | 0.000747s | 0.000760s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000754s | 0.000761s | 0.000775s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000760s | 0.000755s | 0.000760s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000782s | 0.000760s | 0.000747s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000791s | 0.000758s | 0.000770s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000771s | 0.000756s | 0.000778s | byte equality observed |
| is_object_test.test | 10 | 0.000775s | 0.000780s | 0.000752s | byte equality observed |
| is_pod_test.test | 10 | 0.000758s | 0.000766s | 0.000776s | byte equality observed |
| is_pointer_test.test | 10 | 0.000763s | 0.000801s | 0.000781s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000770s | 0.000777s | 0.000781s | byte equality observed |
| is_reference_test.test | 10 | 0.000779s | 0.000762s | 0.000784s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000773s | 0.000746s | 0.000766s | byte equality observed |
| is_same_test.test | 10 | 0.000770s | 0.000769s | 0.000745s | byte equality observed |
| is_scalar_test.test | 10 | 0.000763s | 0.000752s | 0.000757s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000767s | 0.000746s | 0.000769s | byte equality observed |
| is_signed_test.test | 10 | 0.000758s | 0.000738s | 0.000768s | byte equality observed |
| is_stateless_test.test | 10 | 0.000758s | 0.000741s | 0.000769s | byte equality observed |
| is_swappable_test.test | 10 | 0.000781s | 0.000755s | 0.000774s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000779s | 0.000776s | 0.000795s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000763s | 0.000749s | 0.000763s | byte equality observed |
| is_union_test.test | 10 | 0.000739s | 0.000762s | 0.000765s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000737s | 0.000770s | 0.000771s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000748s | 0.000749s | 0.000776s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000767s | 0.000749s | 0.000756s | byte equality observed |
| is_void_test.test | 10 | 0.000756s | 0.000759s | 0.000752s | byte equality observed |
| is_volatile_test.test | 10 | 0.000773s | 0.000763s | 0.000758s | byte equality observed |
| make_signed_test.test | 10 | 0.000760s | 0.000754s | 0.000756s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000769s | 0.000754s | 0.000763s | byte equality observed |
| make_void_test.test | 10 | 0.000759s | 0.000763s | 0.000781s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000366s | 0.000351s | 0.000792s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000363s | 0.000371s | 0.000741s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000354s | 0.000351s | 0.000742s | byte equality observed |
| negation_test.test | 10 | 0.000747s | 0.000749s | 0.000769s | byte equality observed |
| promote_basic_test.test | 10 | 0.000365s | 0.000357s | 0.000738s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000364s | 0.000368s | 0.000739s | byte equality observed |
| promote_enum_test.test | 10 | 0.000368s | 0.000364s | 0.000767s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000355s | 0.000356s | 0.000745s | byte equality observed |
| rank_test.test | 10 | 0.000752s | 0.000779s | 0.000778s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000776s | 0.000781s | 0.000778s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000757s | 0.000755s | 0.000777s | byte equality observed |
| remove_const_test.test | 10 | 0.000769s | 0.000769s | 0.000772s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000754s | 0.000738s | 0.000790s | byte equality observed |
| remove_cv_test.test | 10 | 0.000754s | 0.000766s | 0.000775s | byte equality observed |
| remove_extent_test.test | 10 | 0.000750s | 0.000748s | 0.000778s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000740s | 0.000743s | 0.000806s | byte equality observed |
| remove_reference_test.test | 10 | 0.000751s | 0.000750s | 0.000780s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000774s | 0.000737s | 0.000773s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000757s | 0.000762s | 0.000758s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000762s | 0.000762s | 0.000762s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000765s | 0.000770s | 0.000796s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000764s | 0.000779s | 0.000769s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000751s | 0.000752s | 0.000751s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000771s | 0.000794s | 0.000779s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000769s | 0.000775s | 0.000766s | byte equality observed |
| type_identity_test.test | 10 | 0.000769s | 0.000757s | 0.000760s | byte equality observed |
| type_traits_test.test | 10 | 0.000355s | 0.000358s | 0.000780s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000807s | 0.000808s | 0.000835s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
