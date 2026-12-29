# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.099762 | 0.273357 | 0.392614 | 0.001160 | 0.001156 | 0.001068 |
| type_traits_test.test | RUN | 0.128321 | 0.274342 | 0.377324 | 0.000483 | 0.000452 | 0.001086 |
| type_identity_test.test | RUN | 0.286214 | 0.931712 | 2.007579 | 0.001274 | 0.001141 | 0.001221 |
| tricky_rvalue_test.test | RUN | 0.088042 | 0.215654 | 0.296543 | 0.001218 | 0.001344 | 0.001091 |
| tricky_partial_spec_test.test | RUN | 0.106968 | 0.304212 | 0.484068 | 0.001180 | 0.001195 | 0.001257 |
| tricky_is_enum_test.test | RUN | 0.083759 | 0.195210 | 0.276937 | 0.001200 | 0.000985 | 0.000890 |
| tricky_incomplete_type_test.test | RUN | 0.135453 | 0.308455 | 0.445731 | 0.001092 | 0.001165 | 0.001100 |
| tricky_function_type_test.test | RUN | 0.110330 | 0.320322 | 0.534520 | 0.001280 | 0.001296 | 0.001308 |
| tricky_add_pointer_test.test | RUN | 0.179768 | 0.558795 | 1.156405 | 0.001165 | 0.001214 | 0.001161 |
| tricky_abstract_type_test.test | RUN | 0.089586 | 0.207658 | 0.286951 | 0.001100 | 0.001081 | 0.001282 |
| remove_volatile_test.test | RUN | 0.249639 | 0.797371 | 1.749994 | 0.001042 | 0.001157 | 0.001284 |
| remove_reference_test.test | RUN | 0.259439 | 0.835574 | 1.873003 | 0.001136 | 0.001131 | 0.001239 |
| remove_pointer_test.test | RUN | 0.275205 | 0.887960 | 2.013269 | 0.001210 | 0.001116 | 0.001320 |
| remove_extent_test.test | RUN | 0.264056 | 0.863530 | 1.866274 | 0.001079 | 0.001265 | 0.001171 |
| remove_cv_test.test | RUN | 0.257143 | 0.843533 | 1.859507 | 0.001263 | 0.001171 | 0.001251 |
| remove_cv_ref_test.test | RUN | 0.599320 | 2.073840 | 4.525582 | 0.001311 | 0.001097 | 0.001127 |
| remove_const_test.test | RUN | 0.253955 | 0.805753 | 1.823685 | 0.001239 | 0.001283 | 0.001349 |
| remove_bounds_test.test | RUN | 0.266435 | 0.844182 | 1.867611 | 0.001145 | 0.001216 | 0.001204 |
| remove_all_extents_test.test | RUN | 0.260690 | 0.847899 | 1.769458 | 0.001114 | 0.001192 | 0.001092 |
| rank_test.test | RUN | 0.086894 | 0.207337 | 0.302338 | 0.001146 | 0.001154 | 0.001126 |
| promote_mpl_test.test | RUN | 0.074414 | 0.192252 | 0.214864 | 0.000495 | 0.000528 | 0.001267 |
| promote_enum_test.test | RUN | 0.016541 | 0.046029 | 0.054718 | 0.000453 | 0.000466 | 0.001307 |
| promote_enum_msvc_bug_test.test | RUN | 0.015204 | 0.035151 | 0.044427 | 0.000452 | 0.000411 | 0.001120 |
| promote_basic_test.test | RUN | 0.017463 | 0.052647 | 0.056196 | 0.000476 | 0.000492 | 0.001185 |
| negation_test.test | RUN | 0.081435 | 0.192383 | 0.269445 | 0.001249 | 0.001163 | 0.001011 |
| mpl_interop_test3.test | RUN | 0.068133 | 0.186232 | 0.194023 | 0.000497 | 0.000535 | 0.001062 |
| mpl_interop_test2.test | RUN | 0.023681 | 0.052871 | 0.055225 | 0.000493 | 0.000499 | 0.001214 |
| mpl_interop_test1.test | RUN | 0.012051 | 0.034682 | 0.040756 | 0.000433 | 0.000514 | 0.001148 |
| make_void_test.test | RUN | 0.086266 | 0.209108 | 0.304232 | 0.001350 | 0.001188 | 0.001341 |
| make_unsigned_test.test | RUN | 0.102607 | 0.275295 | 0.414975 | 0.001105 | 0.001058 | 0.001064 |
| make_signed_test.test | RUN | 0.104246 | 0.277906 | 0.405293 | 0.001013 | 0.001107 | 0.001073 |
| is_volatile_test.test | RUN | 0.090186 | 0.236611 | 0.338804 | 0.001066 | 0.001092 | 0.001216 |
| is_void_test.test | RUN | 0.086489 | 0.224154 | 0.324741 | 0.001410 | 0.001211 | 0.001176 |
| is_virtual_base_of_test.test | RUN | 0.101078 | 0.277445 | 0.437187 | 0.001188 | 0.000952 | 0.001119 |
| is_unsigned_test.test | RUN | 0.088949 | 0.225859 | 0.320879 | 0.000960 | 0.001168 | 0.001134 |
| is_unscoped_enum_test.test | RUN | 0.087090 | 0.208443 | 0.275034 | 0.001062 | 0.001065 | 0.001181 |
| is_union_test.test | RUN | 0.093169 | 0.259888 | 0.400047 | 0.001248 | 0.001175 | 0.001120 |
| is_unbounded_array_test.test | RUN | 0.087123 | 0.219800 | 0.307939 | 0.001299 | 0.001143 | 0.001162 |
| is_trivially_copyable_test.test | RUN | 0.146574 | 0.453757 | 0.782135 | 0.001131 | 0.001164 | 0.001079 |
| is_swappable_test.test | RUN | 0.112548 | 0.349892 | 0.581528 | 0.001132 | 0.001204 | 0.001113 |
| is_stateless_test.test | RUN | 0.134481 | 0.402964 | 0.650789 | 0.001248 | 0.001160 | 0.001280 |
| is_signed_test.test | RUN | 0.090274 | 0.224363 | 0.324913 | 0.001181 | 0.001208 | 0.001025 |
| is_scoped_enum_test.test | RUN | 0.087967 | 0.206203 | 0.272512 | 0.001320 | 0.001090 | 0.001218 |
| is_scalar_test.test | RUN | 0.118979 | 0.359800 | 0.583271 | 0.001129 | 0.001148 | 0.001234 |
| is_same_test.test | RUN | 0.089642 | 0.215646 | 0.310514 | 0.001227 | 0.000964 | 0.001198 |
| is_rvalue_reference_test.test | RUN | 0.093796 | 0.243467 | 0.363948 | 0.001085 | 0.001051 | 0.001270 |
| is_reference_test.test | RUN | 0.094857 | 0.242790 | 0.352484 | 0.001200 | 0.001016 | 0.001246 |
| is_polymorphic_test.test | RUN | 0.096929 | 0.256905 | 0.384562 | 0.001109 | 0.001130 | 0.001147 |
| is_pointer_test.test | RUN | 0.093666 | 0.253123 | 0.374100 | 0.001146 | 0.000999 | 0.001212 |
| is_pod_test.test | RUN | 0.125833 | 0.402539 | 0.704494 | 0.001105 | 0.001064 | 0.001286 |
| is_object_test.test | RUN | 0.087333 | 0.216047 | 0.288284 | 0.001236 | 0.000985 | 0.001304 |
| is_nothrow_swappable_test.test | RUN | 0.128294 | 0.379576 | 0.647707 | 0.001095 | 0.001102 | 0.001228 |
| is_nothrow_move_constructible_test.test | RUN | 0.121256 | 0.395439 | 0.672627 | 0.001219 | 0.001043 | 0.001261 |
| is_nothrow_move_assignable_test.test | RUN | 0.124135 | 0.393895 | 0.662001 | 0.001199 | 0.000999 | 0.001174 |
| is_noncopyable_test.test | RUN | 0.088095 | 0.218139 | 0.301647 | 0.001073 | 0.001201 | 0.001271 |
| is_member_pointer_test.test | RUN | 0.088644 | 0.220848 | 0.310629 | 0.001086 | 0.001244 | 0.001116 |
| is_member_obj_test.test | RUN | 0.087482 | 0.222960 | 0.316015 | 0.001167 | 0.001051 | 0.001214 |
| is_member_func_test.test | RUN | 0.091687 | 0.235151 | 0.342268 | 0.001115 | 0.001148 | 0.001155 |
| is_lvalue_reference_test.test | RUN | 0.090771 | 0.245191 | 0.352362 | 0.001103 | 0.001087 | 0.001134 |
| is_list_constructible_test.test | RUN | 0.111602 | 0.284730 | 0.399063 | 0.001096 | 0.001098 | 0.001122 |
| is_integral_test.test | RUN | 0.113851 | 0.340027 | 0.560619 | 0.001262 | 0.001152 | 0.001148 |
| is_fundamental_test.test | RUN | 0.115192 | 0.354260 | 0.572268 | 0.001280 | 0.001074 | 0.001027 |
| is_function_test.test | RUN | 0.090438 | 0.234772 | 0.328691 | 0.001184 | 0.001130 | 0.001247 |
| is_floating_point_test.test | RUN | 0.096881 | 0.246796 | 0.360748 | 0.001058 | 0.001205 | 0.001185 |
| is_float_test.test | RUN | 0.094763 | 0.244602 | 0.377934 | 0.001154 | 0.001050 | 0.001058 |
| is_final_test.test | RUN | 0.091543 | 0.259607 | 0.381298 | 0.001060 | 0.001054 | 0.001099 |
| is_enum_test.test | RUN | 0.088127 | 0.208825 | 0.295925 | 0.001031 | 0.001117 | 0.001087 |
| is_empty_test.test | RUN | 0.094622 | 0.229482 | 0.333813 | 0.001014 | 0.001164 | 0.001079 |
| is_detected_test.test | RUN | 0.082991 | 0.198571 | 0.273827 | 0.001197 | 0.001140 | 0.001203 |
| is_detected_exact_test.test | RUN | 0.083321 | 0.201262 | 0.273204 | 0.001210 | 0.001158 | 0.001146 |
| is_destructible_test.test | RUN | 0.119243 | 0.393803 | 0.644709 | 0.001065 | 0.001184 | 0.001157 |
| is_default_constr_test.test | RUN | 0.127841 | 0.397338 | 0.661625 | 0.001152 | 0.001202 | 0.001240 |
| is_copy_constructible_test.test | RUN | 0.125484 | 0.429768 | 0.708440 | 0.001161 | 0.001101 | 0.001229 |
| is_copy_assignable_test.test | RUN | 0.128622 | 0.411654 | 0.689398 | 0.001166 | 0.001073 | 0.001134 |
| is_convertible_test.test | RUN | 0.119927 | 0.377338 | 0.569894 | 0.001134 | 0.001110 | 0.001189 |
| is_constructible_test.test | RUN | 0.103265 | 0.268578 | 0.403221 | 0.001055 | 0.001070 | 0.001151 |
| is_const_test.test | RUN | 0.088860 | 0.238956 | 0.338014 | 0.001152 | 0.001109 | 0.001215 |
| is_compound_test.test | RUN | 0.083587 | 0.204606 | 0.272396 | 0.001296 | 0.001042 | 0.001292 |
| is_complex_test.test | RUN | 0.111861 | 0.264949 | 0.377685 | 0.001075 | 0.001181 | 0.001165 |
| is_complete_test.test | RUN | 0.097126 | 0.273050 | 0.438099 | 0.001037 | 0.001086 | 0.001029 |
| is_class_test.test | RUN | 0.092451 | 0.246846 | 0.366218 | 0.001312 | 0.001044 | 0.001187 |
| is_bounded_array_test.test | RUN | 0.087545 | 0.226359 | 0.298000 | 0.001211 | 0.000979 | 0.001086 |
| is_base_of_test.test | RUN | 0.091773 | 0.239853 | 0.355727 | 0.001027 | 0.001218 | 0.001173 |
| is_base_and_derived_test.test | RUN | 0.091729 | 0.232659 | 0.347952 | 0.001079 | 0.001216 | 0.001074 |
| is_assignable_test.test | RUN | 0.112995 | 0.340757 | 0.536052 | 0.001172 | 0.001161 | 0.001149 |
| is_array_test.test | RUN | 0.088722 | 0.233559 | 0.335138 | 0.001340 | 0.001143 | 0.001147 |
| is_arithmetic_test.test | RUN | 0.111802 | 0.341147 | 0.547347 | 0.001116 | 0.001166 | 0.001132 |
| is_abstract_test.test | RUN | 0.211979 | 0.879976 | 2.027262 | 0.001257 | 0.001305 | 0.001227 |
| integral_constant_test.test | RUN | 0.012611 | 0.036707 | 0.041584 | 0.000480 | 0.000501 | 0.001142 |
| has_virtual_destructor_test.test | RUN | 0.096595 | 0.275551 | 0.420381 | 0.001130 | 0.001103 | 0.001180 |
| has_unary_plus_test.test | RUN | 0.191832 | 0.987404 | 1.484703 | 0.001283 | 0.001111 | 0.001336 |
| has_unary_minus_test.test | RUN | 0.189276 | 0.966987 | 1.468533 | 0.001024 | 0.001113 | 0.001105 |
| has_trivial_move_constructor_test.test | RUN | 0.122068 | 0.407197 | 0.696073 | 0.001092 | 0.001218 | 0.001354 |
| has_trivial_move_assign_test.test | RUN | 0.123474 | 0.409454 | 0.660933 | 0.001100 | 0.001157 | 0.001272 |
| has_trivial_destructor_test.test | RUN | 0.127431 | 0.404713 | 0.693617 | 0.001252 | 0.001193 | 0.001360 |
| has_trivial_copy_test.test | RUN | 0.131016 | 0.430887 | 0.705677 | 0.001129 | 0.001316 | 0.001194 |
| has_trivial_constr_test.test | RUN | 0.131866 | 0.437138 | 0.703789 | 0.001145 | 0.001306 | 0.001163 |
| has_trivial_assign_test.test | RUN | 0.128938 | 0.426787 | 0.690716 | 0.001189 | 0.001175 | 0.001267 |
| has_right_shift_test.test | RUN | 0.202865 | 0.758471 | 1.574061 | 0.001121 | 0.001405 | 0.001223 |
| has_right_shift_assign_test.test | RUN | 0.192282 | 0.730291 | 1.478971 | 0.001054 | 0.001059 | 0.001176 |
| has_prefix_classes3_test.test | RUN | 0.136569 | 0.446010 | 0.724654 | 0.001335 | 0.001023 | 0.001200 |
| has_prefix_classes2_test.test | RUN | 0.135983 | 0.433115 | 0.726740 | 0.001104 | 0.001164 | 0.001136 |
| has_prefix_classes1_test.test | RUN | 0.135596 | 0.447435 | 0.706985 | 0.001316 | 0.001107 | 0.001195 |
| has_prefix_classes0_test.test | RUN | 0.137426 | 0.443750 | 0.712033 | 0.001129 | 0.001073 | 0.001130 |
| has_pre_increment_test.test | RUN | 0.191699 | 0.967190 | 1.464221 | 0.001218 | 0.001122 | 0.001074 |
| has_pre_decrement_test.test | RUN | 0.188402 | 0.970377 | 1.454243 | 0.001107 | 0.001093 | 0.001338 |
| has_postfix_classes3_test.test | RUN | 0.131206 | 0.445423 | 0.748938 | 0.001455 | 0.001427 | 0.001355 |
| has_postfix_classes2_test.test | RUN | 0.138212 | 0.436229 | 0.749521 | 0.001217 | 0.001210 | 0.001137 |
| has_postfix_classes1_test.test | RUN | 0.136989 | 0.441227 | 0.730812 | 0.001092 | 0.001262 | 0.001313 |
| has_postfix_classes0_test.test | RUN | 0.137897 | 0.439455 | 0.724389 | 0.001150 | 0.001224 | 0.001246 |
| has_post_increment_test.test | RUN | 0.193506 | 0.931292 | 1.490238 | 0.001185 | 0.001326 | 0.001341 |
| has_post_decrement_test.test | RUN | 0.187885 | 0.938879 | 1.493265 | 0.001313 | 0.001084 | 0.001182 |
| has_plus_test.test | RUN | 0.192993 | 0.731138 | 1.481599 | 0.001125 | 0.001342 | 0.001184 |
| has_plus_assign_test.test | RUN | 0.204861 | 0.750757 | 1.475991 | 0.001166 | 0.001163 | 0.001168 |
| has_operator_new_test.test | RUN | 0.130261 | 0.389565 | 0.663467 | 0.001222 | 0.001239 | 0.001265 |
| has_nothrow_destructor_test.test | RUN | 0.131340 | 0.426086 | 0.712515 | 0.001373 | 0.001105 | 0.001214 |
| has_nothrow_copy_test.test | RUN | 0.127466 | 0.408337 | 0.673389 | 0.001263 | 0.001336 | 0.001215 |
| has_nothrow_constr_test.test | RUN | 0.126483 | 0.403312 | 0.686484 | 0.001127 | 0.001155 | 0.001218 |
| has_nothrow_assign_test.test | RUN | 0.124004 | 0.399989 | 0.646496 | 0.001200 | 0.001185 | 0.001212 |
| has_not_equal_to_test.test | RUN | 0.196967 | 0.935098 | 1.493455 | 0.001226 | 0.001265 | 0.001316 |
| has_negate_test.test | RUN | 0.187309 | 0.705574 | 1.418238 | 0.001207 | 0.001084 | 0.001155 |
| has_multiplies_test.test | RUN | 0.191982 | 0.733611 | 1.456693 | 0.001111 | 0.001058 | 0.001164 |
| has_multiplies_assign_test.test | RUN | 0.195278 | 0.731905 | 1.441574 | 0.001180 | 0.001127 | 0.001228 |
| has_modulus_test.test | RUN | 0.189987 | 0.739822 | 1.440334 | 0.001193 | 0.001272 | 0.001182 |
| has_modulus_assign_test.test | RUN | 0.191634 | 0.730859 | 1.466635 | 0.001171 | 0.001112 | 0.001160 |
| has_minus_test.test | RUN | 0.196659 | 0.738593 | 1.457810 | 0.001099 | 0.001196 | 0.001137 |
| has_minus_assign_test.test | RUN | 0.193481 | 0.739416 | 1.476343 | 0.001125 | 0.001130 | 0.001091 |
| has_logical_or_test.test | RUN | 0.193111 | 0.748601 | 1.441477 | 0.001283 | 0.001269 | 0.001295 |
| has_logical_not_test.test | RUN | 0.182281 | 0.718861 | 1.424491 | 0.001223 | 0.001196 | 0.001261 |
| has_logical_and_test.test | RUN | 0.194551 | 0.736781 | 1.462764 | 0.001067 | 0.001042 | 0.001126 |
| has_less_test.test | RUN | 0.190780 | 0.925843 | 1.450257 | 0.001138 | 0.001162 | 0.001157 |
| has_less_equal_test.test | RUN | 0.196790 | 0.924009 | 1.453583 | 0.001238 | 0.001133 | 0.001177 |
| has_left_shift_test.test | RUN | 0.207327 | 0.924788 | 1.849166 | 0.001117 | 0.001065 | 0.001265 |
| has_left_shift_assign_test.test | RUN | 0.193782 | 0.730604 | 1.438121 | 0.001055 | 0.001167 | 0.001117 |
| has_greater_test.test | RUN | 0.196907 | 0.917234 | 1.473878 | 0.001216 | 0.001165 | 0.001119 |
| has_greater_equal_test.test | RUN | 0.199490 | 0.940926 | 1.453393 | 0.001310 | 0.001069 | 0.001254 |
| has_equal_to_test.test | RUN | 0.192985 | 0.919536 | 1.509069 | 0.001120 | 0.001163 | 0.001148 |
| has_divides_test.test | RUN | 0.194091 | 0.742332 | 1.437803 | 0.001107 | 0.000883 | 0.000958 |
| has_divides_assign_test.test | RUN | 0.192384 | 0.727383 | 1.490747 | 0.001191 | 0.001155 | 0.001024 |
| has_dereference_test.test | RUN | 0.187171 | 0.723685 | 1.381272 | 0.001369 | 0.001037 | 0.001145 |
| has_complement_test.test | RUN | 0.191147 | 0.951918 | 1.431069 | 0.001206 | 0.001166 | 0.001137 |
| has_bit_xor_test.test | RUN | 0.186947 | 0.735199 | 1.497513 | 0.001119 | 0.001255 | 0.001078 |
| has_bit_xor_assign_test.test | RUN | 0.197745 | 0.737384 | 1.483357 | 0.001194 | 0.001138 | 0.001016 |
| has_bit_or_test.test | RUN | 0.193150 | 0.729612 | 1.439717 | 0.001382 | 0.001285 | 0.001139 |
| has_bit_or_assign_test.test | RUN | 0.193214 | 0.733685 | 1.434281 | 0.001253 | 0.001099 | 0.001128 |
| has_bit_and_test.test | RUN | 0.194521 | 0.727382 | 1.502992 | 0.001145 | 0.001194 | 0.001132 |
| has_bit_and_assign_test.test | RUN | 0.193345 | 0.724306 | 1.489086 | 0.001241 | 0.001148 | 0.001057 |
| has_binary_classes9_test.test | RUN | 0.209380 | 0.882563 | 1.633465 | 0.001120 | 0.001326 | 0.001262 |
| has_binary_classes8_test.test | RUN | 0.210949 | 0.878076 | 1.636167 | 0.001135 | 0.001353 | 0.001093 |
| has_binary_classes7_test.test | RUN | 0.211602 | 0.879738 | 1.708362 | 0.001084 | 0.001147 | 0.001095 |
| has_binary_classes6_test.test | RUN | 0.209407 | 0.839909 | 1.700896 | 0.001147 | 0.001114 | 0.000988 |
| has_binary_classes5_test.test | RUN | 0.207987 | 0.867739 | 1.643538 | 0.001292 | 0.001152 | 0.001037 |
| has_binary_classes4_test.test | RUN | 0.208877 | 0.889691 | 1.644538 | 0.001167 | 0.001226 | 0.001242 |
| has_binary_classes3_test.test | RUN | 0.208679 | 0.873761 | 1.694002 | 0.001147 | 0.001115 | 0.000995 |
| has_binary_classes2_test.test | RUN | 0.208564 | 0.877059 | 1.693059 | 0.001211 | 0.001068 | 0.001062 |
| has_binary_classes1_test.test | RUN | 0.204751 | 0.871198 | 1.639905 | 0.001090 | 0.001245 | 0.001161 |
| has_binary_classes0_test.test | RUN | 0.204359 | 0.892862 | 1.648262 | 0.001150 | 0.001278 | 0.001068 |
| function_traits_test.test | RUN | 0.090609 | 0.228872 | 0.340762 | 0.001344 | 0.001065 | 0.001061 |
| floating_point_promotion_test.test | RUN | 0.085953 | 0.228659 | 0.322612 | 0.001182 | 0.001045 | 0.001234 |
| extent_test.test | RUN | 0.090390 | 0.233864 | 0.340908 | 0.001174 | 0.001374 | 0.000925 |
| enable_if_test.test | RUN | 0.083132 | 0.201342 | 0.266988 | 0.001083 | 0.001199 | 0.001246 |
| disjunction_test.test | RUN | 0.088038 | 0.205756 | 0.279938 | 0.001031 | 0.001130 | 0.001272 |
| detected_test.test | RUN | 0.079789 | 0.193113 | 0.264832 | 0.001155 | 0.001228 | 0.001263 |
| detected_or_test.test | RUN | 0.090122 | 0.210446 | 0.284903 | 0.001090 | 0.001144 | 0.001073 |
| decay_test.test | RUN | 0.244649 | 0.786181 | 1.594711 | 0.001108 | 0.001232 | 0.001126 |
| cxx14_aliases_test.test | RUN | 0.135233 | 0.306793 | 0.435199 | 0.001275 | 0.001211 | 0.001131 |
| copy_reference_test.test | RUN | 0.084516 | 0.200081 | 0.287991 | 0.000973 | 0.001263 | 0.001227 |
| copy_cv_test.test | RUN | 0.089118 | 0.214640 | 0.306598 | 0.001135 | 0.001097 | 0.001084 |
| copy_cv_ref_test.test | RUN | 0.127350 | 0.360967 | 0.646352 | 0.001249 | 0.001024 | 0.001147 |
| conjunction_test.test | RUN | 0.084992 | 0.209279 | 0.285827 | 0.001148 | 0.001378 | 0.001153 |
| conditional_test.test | RUN | 0.086622 | 0.200468 | 0.277650 | 0.000748 | 0.001155 | 0.001123 |
| common_type_test.test | RUN | 0.119628 | 0.313657 | 0.530140 | 0.001307 | 0.001299 | 0.001155 |
| common_type_sfinae_test.test | RUN | 0.086590 | 0.195154 | 0.256347 | 0.001248 | 0.001192 | 0.001144 |
| common_type_sfinae2_test.test | RUN | 0.087709 | 0.196674 | 0.284561 | 0.001126 | 0.001024 | 0.001126 |
| common_type_6_test.test | RUN | 0.089279 | 0.213954 | 0.288157 | 0.001079 | 0.001021 | 0.001201 |
| common_type_5_test.test | RUN | 0.092431 | 0.207379 | 0.288861 | 0.001071 | 0.001248 | 0.001089 |
| common_type_4_test.test | RUN | 0.097594 | 0.227558 | 0.343403 | 0.001117 | 0.001140 | 0.001124 |
| common_type_3_test.test | RUN | 0.085714 | 0.190387 | 0.259327 | 0.001255 | 0.001046 | 0.001279 |
| common_type_2_test.test | RUN | 0.115850 | 0.306741 | 0.529954 | 0.001158 | 0.001188 | 0.001082 |
| alignment_of_test.test | RUN | 0.094454 | 0.248264 | 0.345926 | 0.001137 | 0.001131 | 0.001258 |
| alignment_of_a2_test.test | RUN | 0.092736 | 0.247600 | 0.343265 | 0.001187 | 0.001118 | 0.001075 |
| aligned_storage_test.test | RUN | 0.095161 | 0.242463 | 0.307542 | 0.001158 | 0.001092 | 0.001261 |
| aligned_storage_empy_test.test | RUN | 0.106286 | 0.266092 | 0.425433 | 0.001148 | 0.001243 | 0.001252 |
| aligned_storage_a2_test.test | RUN | 0.095641 | 0.243103 | 0.320339 | 0.001219 | 0.001300 | 0.001149 |
| add_volatile_test.test | RUN | 0.221611 | 0.702058 | 1.465284 | 0.001368 | 0.001173 | 0.001082 |
| add_rvalue_reference_test.test | RUN | 0.237253 | 0.795095 | 1.725375 | 0.001066 | 0.001055 | 0.001235 |
| add_reference_test.test | RUN | 0.245221 | 0.767076 | 1.678479 | 0.001024 | 0.001220 | 0.001180 |
| add_pointer_test.test | RUN | 0.150256 | 0.447328 | 0.877808 | 0.001166 | 0.001097 | 0.001172 |
| add_lvalue_reference_test.test | RUN | 0.245761 | 0.774152 | 1.696469 | 0.001248 | 0.001165 | 0.001068 |
| add_cv_test.test | RUN | 0.233616 | 0.724639 | 1.545473 | 0.001114 | 0.001270 | 0.001152 |
| add_const_test.test | RUN | 0.234222 | 0.729442 | 1.571692 | 0.001158 | 0.001063 | 0.001198 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.078004 | 0.190914 | 0.259178 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.082074 | 0.188893 | 0.266576 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.076897 | 0.178905 | 0.251198 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.079224 | 0.183940 | 0.255385 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.080261 | 0.183796 | 0.252918 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.079258 | 0.189192 | 0.247855 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.080830 | 0.187197 | 0.247345 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.080439 | 0.185119 | 0.251597 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.079869 | 0.188060 | 0.249394 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.081004 | 0.187201 | 0.245123 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.080443 | 0.185342 | 0.248779 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.081290 | 0.181409 | 0.250996 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.082712 | 0.188676 | 0.245572 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.081428 | 0.192231 | 0.245997 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.080357 | 0.185026 | 0.247513 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.079627 | 0.185773 | 0.244507 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.081069 | 0.186438 | 0.253162 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.080626 | 0.184833 | 0.257719 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.081718 | 0.191858 | 0.249313 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.081100 | 0.186594 | 0.253175 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.081798 | 0.185738 | 0.247401 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.080976 | 0.184704 | 0.250548 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.130411 | 0.406813 | 0.686057 | 0.001298 | 0.001181 | 0.001334 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.124921 | 0.401974 | 0.675455 | 0.001292 | 0.001164 | 0.001118 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.125904 | 0.410456 | 0.682117 | 0.001269 | 0.000808 | 0.001009 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.129060 | 0.400944 | 0.664752 | 0.000833 | 0.000839 | 0.000933 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.082526 | 0.277679 | 0.405220 | 0.000834 | 0.000801 | 0.000858 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.994×, 0.997× | 1.005× |
| clang | 1.027× | 1.026×, 1.028× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.000783s | 0.000761s | 0.000775s | byte equality observed |
| add_cv_test.test | 10 | 0.000802s | 0.000765s | 0.000769s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.000779s | 0.000772s | 0.000758s | byte equality observed |
| add_pointer_test.test | 10 | 0.000790s | 0.000780s | 0.000785s | byte equality observed |
| add_reference_test.test | 10 | 0.000804s | 0.000799s | 0.000754s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.000797s | 0.000819s | 0.000780s | byte equality observed |
| add_volatile_test.test | 10 | 0.000793s | 0.000778s | 0.000787s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.000830s | 0.000823s | 0.000825s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.000783s | 0.000763s | 0.000796s | byte equality observed |
| aligned_storage_test.test | 10 | 0.000815s | 0.000830s | 0.000849s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.000770s | 0.000765s | 0.000798s | byte equality observed |
| alignment_of_test.test | 10 | 0.000773s | 0.000758s | 0.000777s | byte equality observed |
| common_type_2_test.test | 10 | 0.000791s | 0.000750s | 0.000783s | byte equality observed |
| common_type_3_test.test | 10 | 0.000780s | 0.000776s | 0.000825s | byte equality observed |
| common_type_4_test.test | 10 | 0.000792s | 0.000775s | 0.000802s | byte equality observed |
| common_type_5_test.test | 10 | 0.000787s | 0.000779s | 0.000801s | byte equality observed |
| common_type_6_test.test | 10 | 0.000771s | 0.000777s | 0.000791s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.000764s | 0.000773s | 0.000805s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.000792s | 0.000787s | 0.000788s | byte equality observed |
| common_type_test.test | 10 | 0.000782s | 0.000768s | 0.000784s | byte equality observed |
| conditional_test.test | 10 | 0.000795s | 0.000773s | 0.000779s | byte equality observed |
| conjunction_test.test | 10 | 0.000783s | 0.000777s | 0.000773s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.000772s | 0.000802s | 0.000788s | byte equality observed |
| copy_cv_test.test | 10 | 0.000787s | 0.000820s | 0.000768s | byte equality observed |
| copy_reference_test.test | 10 | 0.000773s | 0.000777s | 0.000782s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.000792s | 0.000763s | 0.000789s | byte equality observed |
| decay_test.test | 10 | 0.000793s | 0.000759s | 0.000758s | byte equality observed |
| detected_or_test.test | 10 | 0.000804s | 0.000781s | 0.000772s | byte equality observed |
| detected_test.test | 10 | 0.000786s | 0.000784s | 0.000783s | byte equality observed |
| disjunction_test.test | 10 | 0.000791s | 0.000767s | 0.000743s | byte equality observed |
| enable_if_test.test | 10 | 0.000765s | 0.000793s | 0.000769s | byte equality observed |
| extent_test.test | 10 | 0.000772s | 0.000812s | 0.000778s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.000770s | 0.000762s | 0.000778s | byte equality observed |
| function_traits_test.test | 10 | 0.000781s | 0.000801s | 0.000798s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.000795s | 0.000796s | 0.000811s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.000798s | 0.000783s | 0.000788s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.000778s | 0.000799s | 0.000801s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.000788s | 0.000810s | 0.000790s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.000786s | 0.000779s | 0.000784s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.000777s | 0.000788s | 0.000749s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.000783s | 0.000791s | 0.000768s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.000776s | 0.000775s | 0.000759s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.000780s | 0.000770s | 0.000766s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.000755s | 0.000793s | 0.000792s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.000771s | 0.000816s | 0.000784s | byte equality observed |
| has_bit_and_test.test | 10 | 0.000768s | 0.000790s | 0.000816s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.000784s | 0.000783s | 0.000792s | byte equality observed |
| has_bit_or_test.test | 10 | 0.000802s | 0.000759s | 0.000757s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.000765s | 0.000789s | 0.000800s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.000768s | 0.000791s | 0.000798s | byte equality observed |
| has_complement_test.test | 10 | 0.000769s | 0.000814s | 0.000785s | byte equality observed |
| has_dereference_test.test | 10 | 0.000779s | 0.000819s | 0.000809s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.000777s | 0.000817s | 0.000761s | byte equality observed |
| has_divides_test.test | 10 | 0.000774s | 0.000806s | 0.000774s | byte equality observed |
| has_equal_to_test.test | 10 | 0.000770s | 0.000760s | 0.000765s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.000767s | 0.000783s | 0.000783s | byte equality observed |
| has_greater_test.test | 10 | 0.000781s | 0.000770s | 0.000799s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.000791s | 0.000793s | 0.000790s | byte equality observed |
| has_left_shift_test.test | 10 | 0.000791s | 0.000774s | 0.000769s | byte equality observed |
| has_less_equal_test.test | 10 | 0.000765s | 0.000776s | 0.000773s | byte equality observed |
| has_less_test.test | 10 | 0.000768s | 0.000795s | 0.000747s | byte equality observed |
| has_logical_and_test.test | 10 | 0.000775s | 0.000771s | 0.000761s | byte equality observed |
| has_logical_not_test.test | 10 | 0.000793s | 0.000774s | 0.000779s | byte equality observed |
| has_logical_or_test.test | 10 | 0.000793s | 0.000777s | 0.000782s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.000793s | 0.000785s | 0.000777s | byte equality observed |
| has_minus_test.test | 10 | 0.000794s | 0.000790s | 0.000797s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.000802s | 0.000788s | 0.000785s | byte equality observed |
| has_modulus_test.test | 10 | 0.000777s | 0.000763s | 0.000799s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.000777s | 0.000783s | 0.000767s | byte equality observed |
| has_multiplies_test.test | 10 | 0.000792s | 0.000782s | 0.000757s | byte equality observed |
| has_negate_test.test | 10 | 0.000761s | 0.000793s | 0.000764s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.000758s | 0.000787s | 0.000771s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.000783s | 0.000773s | 0.000780s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.000786s | 0.000789s | 0.000795s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.000783s | 0.000783s | 0.000776s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.000766s | 0.000772s | 0.000781s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.000786s | 0.000788s | 0.000775s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.000796s | 0.000755s | 0.000775s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.000782s | 0.000770s | 0.000788s | byte equality observed |
| has_operator_new_test.test | 10 | 0.000764s | 0.000777s | 0.000788s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.000769s | 0.000785s | 0.000786s | byte equality observed |
| has_plus_test.test | 10 | 0.000754s | 0.000755s | 0.000775s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.000781s | 0.000750s | 0.000760s | byte equality observed |
| has_post_increment_test.test | 10 | 0.000798s | 0.000752s | 0.000763s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.000776s | 0.000773s | 0.000816s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.000770s | 0.000776s | 0.000808s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.000783s | 0.000760s | 0.000788s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.000795s | 0.000772s | 0.000784s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.000792s | 0.000773s | 0.000764s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.000803s | 0.000814s | 0.000785s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.000795s | 0.000760s | 0.000788s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.000789s | 0.000787s | 0.000796s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.000777s | 0.000766s | 0.000783s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.000757s | 0.000775s | 0.000794s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.000774s | 0.000767s | 0.000783s | byte equality observed |
| has_right_shift_test.test | 10 | 0.000793s | 0.000791s | 0.000810s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.000793s | 0.000820s | 0.000799s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.000842s | 0.000818s | 0.000803s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.000806s | 0.000805s | 0.000819s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.000782s | 0.000781s | 0.000762s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.000784s | 0.000783s | 0.000791s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.000790s | 0.000773s | 0.000782s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.000772s | 0.000805s | 0.000808s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.000773s | 0.000811s | 0.000791s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.000766s | 0.000788s | 0.000762s | byte equality observed |
| integral_constant_test.test | 10 | 0.000374s | 0.000371s | 0.000776s | byte equality observed |
| is_abstract_test.test | 10 | 0.000772s | 0.000789s | 0.000803s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.000746s | 0.000783s | 0.000801s | byte equality observed |
| is_array_test.test | 10 | 0.000781s | 0.000786s | 0.000792s | byte equality observed |
| is_assignable_test.test | 10 | 0.000807s | 0.000798s | 0.000786s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.000794s | 0.000790s | 0.000784s | byte equality observed |
| is_base_of_test.test | 10 | 0.000793s | 0.000777s | 0.000775s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.000795s | 0.000779s | 0.000784s | byte equality observed |
| is_class_test.test | 10 | 0.000815s | 0.000781s | 0.000790s | byte equality observed |
| is_complete_test.test | 10 | 0.000774s | 0.000771s | 0.000795s | byte equality observed |
| is_complex_test.test | 10 | 0.000791s | 0.000801s | 0.000810s | byte equality observed |
| is_compound_test.test | 10 | 0.000789s | 0.000776s | 0.000791s | byte equality observed |
| is_const_test.test | 10 | 0.000781s | 0.000793s | 0.000804s | byte equality observed |
| is_constructible_test.test | 10 | 0.000767s | 0.000774s | 0.000795s | byte equality observed |
| is_convertible_test.test | 10 | 0.000778s | 0.000747s | 0.000798s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.000787s | 0.000790s | 0.000767s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.000792s | 0.000784s | 0.000790s | byte equality observed |
| is_default_constr_test.test | 10 | 0.000787s | 0.000797s | 0.000745s | byte equality observed |
| is_destructible_test.test | 10 | 0.000784s | 0.000758s | 0.000775s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.000778s | 0.000764s | 0.000784s | byte equality observed |
| is_detected_test.test | 10 | 0.000770s | 0.000777s | 0.000778s | byte equality observed |
| is_empty_test.test | 10 | 0.000789s | 0.000811s | 0.000802s | byte equality observed |
| is_enum_test.test | 10 | 0.000774s | 0.000784s | 0.000785s | byte equality observed |
| is_final_test.test | 10 | 0.000769s | 0.000772s | 0.000774s | byte equality observed |
| is_float_test.test | 10 | 0.000788s | 0.000788s | 0.000792s | byte equality observed |
| is_floating_point_test.test | 10 | 0.000776s | 0.000776s | 0.000811s | byte equality observed |
| is_function_test.test | 10 | 0.000770s | 0.000770s | 0.000800s | byte equality observed |
| is_fundamental_test.test | 10 | 0.000791s | 0.000780s | 0.000805s | byte equality observed |
| is_integral_test.test | 10 | 0.000797s | 0.000773s | 0.000787s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.000780s | 0.000798s | 0.000789s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.000780s | 0.000743s | 0.000775s | byte equality observed |
| is_member_func_test.test | 10 | 0.000779s | 0.000798s | 0.000767s | byte equality observed |
| is_member_obj_test.test | 10 | 0.000792s | 0.000771s | 0.000767s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.000818s | 0.000775s | 0.000774s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.000803s | 0.000781s | 0.000792s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.000773s | 0.000780s | 0.000786s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.000776s | 0.000789s | 0.000770s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.000782s | 0.000780s | 0.000779s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.000773s | 0.000795s | 0.000778s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.000801s | 0.000760s | 0.000788s | byte equality observed |
| is_object_test.test | 10 | 0.000800s | 0.000789s | 0.000763s | byte equality observed |
| is_pod_test.test | 10 | 0.000789s | 0.000773s | 0.000783s | byte equality observed |
| is_pointer_test.test | 10 | 0.000800s | 0.000798s | 0.000775s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.000793s | 0.000788s | 0.000755s | byte equality observed |
| is_reference_test.test | 10 | 0.000775s | 0.000766s | 0.000780s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.000769s | 0.000760s | 0.000752s | byte equality observed |
| is_same_test.test | 10 | 0.000790s | 0.000768s | 0.000773s | byte equality observed |
| is_scalar_test.test | 10 | 0.000774s | 0.000772s | 0.000778s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.000762s | 0.000775s | 0.000766s | byte equality observed |
| is_signed_test.test | 10 | 0.000784s | 0.000780s | 0.000762s | byte equality observed |
| is_stateless_test.test | 10 | 0.000787s | 0.000746s | 0.000764s | byte equality observed |
| is_swappable_test.test | 10 | 0.000776s | 0.000800s | 0.000796s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.000797s | 0.000789s | 0.000810s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.000768s | 0.000751s | 0.000819s | byte equality observed |
| is_union_test.test | 10 | 0.000783s | 0.000786s | 0.000791s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.000771s | 0.000799s | 0.000749s | byte equality observed |
| is_unsigned_test.test | 10 | 0.000784s | 0.000763s | 0.000783s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.000778s | 0.000807s | 0.000764s | byte equality observed |
| is_void_test.test | 10 | 0.000788s | 0.000804s | 0.000789s | byte equality observed |
| is_volatile_test.test | 10 | 0.000787s | 0.000788s | 0.000810s | byte equality observed |
| make_signed_test.test | 10 | 0.000789s | 0.000795s | 0.000775s | byte equality observed |
| make_unsigned_test.test | 10 | 0.000774s | 0.000778s | 0.000765s | byte equality observed |
| make_void_test.test | 10 | 0.000767s | 0.000798s | 0.000758s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000369s | 0.000366s | 0.000773s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000367s | 0.000367s | 0.000782s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000355s | 0.000365s | 0.000794s | byte equality observed |
| negation_test.test | 10 | 0.000779s | 0.000783s | 0.000782s | byte equality observed |
| promote_basic_test.test | 10 | 0.000367s | 0.000362s | 0.000789s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000367s | 0.000375s | 0.000771s | byte equality observed |
| promote_enum_test.test | 10 | 0.000366s | 0.000367s | 0.000771s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000361s | 0.000363s | 0.000783s | byte equality observed |
| rank_test.test | 10 | 0.000777s | 0.000783s | 0.000762s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.000789s | 0.000758s | 0.000770s | byte equality observed |
| remove_bounds_test.test | 10 | 0.000786s | 0.000787s | 0.000786s | byte equality observed |
| remove_const_test.test | 10 | 0.000777s | 0.000772s | 0.000775s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.000767s | 0.000749s | 0.000781s | byte equality observed |
| remove_cv_test.test | 10 | 0.000774s | 0.000766s | 0.000772s | byte equality observed |
| remove_extent_test.test | 10 | 0.000786s | 0.000783s | 0.000795s | byte equality observed |
| remove_pointer_test.test | 10 | 0.000786s | 0.000761s | 0.000807s | byte equality observed |
| remove_reference_test.test | 10 | 0.000765s | 0.000761s | 0.000777s | byte equality observed |
| remove_volatile_test.test | 10 | 0.000774s | 0.000770s | 0.000760s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.000779s | 0.000764s | 0.000776s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.000772s | 0.000775s | 0.000820s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.000792s | 0.000775s | 0.000811s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.000770s | 0.000776s | 0.000794s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.000780s | 0.000749s | 0.000800s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.000792s | 0.000788s | 0.000789s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.000769s | 0.000793s | 0.000781s | byte equality observed |
| type_identity_test.test | 10 | 0.000777s | 0.000757s | 0.000770s | byte equality observed |
| type_traits_test.test | 10 | 0.000365s | 0.000366s | 0.000804s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.000824s | 0.000829s | 0.000812s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
