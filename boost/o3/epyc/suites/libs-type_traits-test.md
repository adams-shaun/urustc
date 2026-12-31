# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.166835 | 0.425171 | 0.766415 | 0.001974 | 0.002118 | 0.001785 |
| type_traits_test.test | RUN | 0.216988 | 0.459205 | 0.772839 | 0.000683 | 0.000667 | 0.002040 |
| type_identity_test.test | RUN | 0.473449 | 1.716921 | 4.430870 | 0.001785 | 0.001816 | 0.001956 |
| tricky_rvalue_test.test | RUN | 0.149330 | 0.340311 | 0.593802 | 0.001751 | 0.001801 | 0.001691 |
| tricky_partial_spec_test.test | RUN | 0.186605 | 0.524127 | 0.942490 | 0.001711 | 0.001868 | 0.002116 |
| tricky_is_enum_test.test | RUN | 0.141137 | 0.340540 | 0.541971 | 0.001733 | 0.001988 | 0.001957 |
| tricky_incomplete_type_test.test | RUN | 0.235832 | 0.538615 | 0.961966 | 0.001834 | 0.001968 | 0.001958 |
| tricky_function_type_test.test | RUN | 0.198927 | 0.558387 | 1.054319 | 0.001862 | 0.001628 | 0.001852 |
| tricky_add_pointer_test.test | RUN | 0.311598 | 1.025369 | 2.497752 | 0.001973 | 0.001968 | 0.001911 |
| tricky_abstract_type_test.test | RUN | 0.149475 | 0.332223 | 0.568099 | 0.001824 | 0.001908 | 0.002030 |
| remove_volatile_test.test | RUN | 0.413870 | 1.408931 | 3.803571 | 0.001944 | 0.001960 | 0.001939 |
| remove_reference_test.test | RUN | 0.442484 | 1.529614 | 4.056286 | 0.001756 | 0.001829 | 0.001889 |
| remove_pointer_test.test | RUN | 0.464666 | 1.546391 | 4.232866 | 0.001771 | 0.001808 | 0.001752 |
| remove_extent_test.test | RUN | 0.449548 | 1.506489 | 4.079487 | 0.001782 | 0.002008 | 0.001642 |
| remove_cv_test.test | RUN | 0.450930 | 1.502393 | 4.005304 | 0.001871 | 0.001842 | 0.001965 |
| remove_cv_ref_test.test | RUN | 0.958283 | 3.626844 | 10.048216 | 0.001741 | 0.001648 | 0.001772 |
| remove_const_test.test | RUN | 0.434738 | 1.406452 | 3.776566 | 0.001837 | 0.001955 | 0.001934 |
| remove_bounds_test.test | RUN | 0.451359 | 1.481653 | 4.061144 | 0.001955 | 0.002067 | 0.001894 |
| remove_all_extents_test.test | RUN | 0.451606 | 1.552172 | 4.070273 | 0.001971 | 0.001728 | 0.001874 |
| rank_test.test | RUN | 0.152991 | 0.359982 | 0.527384 | 0.001704 | 0.001809 | 0.001862 |
| promote_mpl_test.test | RUN | 0.121421 | 0.321457 | 0.369767 | 0.000781 | 0.000740 | 0.001608 |
| promote_enum_test.test | RUN | 0.029053 | 0.081581 | 0.080833 | 0.000678 | 0.000926 | 0.001916 |
| promote_enum_msvc_bug_test.test | RUN | 0.027326 | 0.062037 | 0.069486 | 0.000739 | 0.000927 | 0.001634 |
| promote_basic_test.test | RUN | 0.032352 | 0.089368 | 0.084500 | 0.000746 | 0.000707 | 0.001948 |
| negation_test.test | RUN | 0.144540 | 0.335109 | 0.492160 | 0.001718 | 0.001742 | 0.001732 |
| mpl_interop_test3.test | RUN | 0.112533 | 0.296671 | 0.365775 | 0.000666 | 0.000700 | 0.001587 |
| mpl_interop_test2.test | RUN | 0.043307 | 0.081572 | 0.089041 | 0.000764 | 0.000745 | 0.001721 |
| mpl_interop_test1.test | RUN | 0.021446 | 0.060154 | 0.061180 | 0.000691 | 0.000689 | 0.001409 |
| make_void_test.test | RUN | 0.150990 | 0.344857 | 0.619589 | 0.001796 | 0.001976 | 0.001869 |
| make_unsigned_test.test | RUN | 0.174457 | 0.484042 | 0.832241 | 0.001487 | 0.001879 | 0.001977 |
| make_signed_test.test | RUN | 0.170873 | 0.481026 | 0.840131 | 0.001502 | 0.001790 | 0.001938 |
| is_volatile_test.test | RUN | 0.160390 | 0.398177 | 0.675990 | 0.001771 | 0.001795 | 0.001849 |
| is_void_test.test | RUN | 0.152812 | 0.371106 | 0.654005 | 0.001758 | 0.002054 | 0.001658 |
| is_virtual_base_of_test.test | RUN | 0.175450 | 0.486025 | 0.885439 | 0.001483 | 0.001728 | 0.001930 |
| is_unsigned_test.test | RUN | 0.157500 | 0.380130 | 0.642842 | 0.001587 | 0.001598 | 0.001946 |
| is_unscoped_enum_test.test | RUN | 0.147968 | 0.351479 | 0.559046 | 0.001784 | 0.001666 | 0.001880 |
| is_union_test.test | RUN | 0.166510 | 0.440485 | 0.795606 | 0.001813 | 0.001974 | 0.001966 |
| is_unbounded_array_test.test | RUN | 0.153319 | 0.371461 | 0.557966 | 0.001724 | 0.002032 | 0.001540 |
| is_trivially_copyable_test.test | RUN | 0.252408 | 0.773567 | 1.624832 | 0.001736 | 0.002238 | 0.001794 |
| is_swappable_test.test | RUN | 0.203958 | 0.586462 | 1.154111 | 0.001706 | 0.001929 | 0.001740 |
| is_stateless_test.test | RUN | 0.232678 | 0.680687 | 1.378048 | 0.001506 | 0.001836 | 0.001741 |
| is_signed_test.test | RUN | 0.155626 | 0.374797 | 0.679329 | 0.001702 | 0.002008 | 0.001643 |
| is_scoped_enum_test.test | RUN | 0.149164 | 0.348646 | 0.552521 | 0.001738 | 0.002038 | 0.001847 |
| is_scalar_test.test | RUN | 0.207628 | 0.606504 | 1.267624 | 0.001866 | 0.001646 | 0.001588 |
| is_same_test.test | RUN | 0.152011 | 0.367359 | 0.580342 | 0.001787 | 0.001896 | 0.001868 |
| is_rvalue_reference_test.test | RUN | 0.161769 | 0.432825 | 0.737353 | 0.001747 | 0.001733 | 0.001443 |
| is_reference_test.test | RUN | 0.162825 | 0.422861 | 0.718163 | 0.001704 | 0.001994 | 0.001644 |
| is_polymorphic_test.test | RUN | 0.172306 | 0.441876 | 0.814344 | 0.001923 | 0.001781 | 0.001802 |
| is_pointer_test.test | RUN | 0.163782 | 0.418500 | 0.753508 | 0.001742 | 0.001901 | 0.001810 |
| is_pod_test.test | RUN | 0.216707 | 0.705326 | 1.392679 | 0.001689 | 0.002028 | 0.001881 |
| is_object_test.test | RUN | 0.148117 | 0.348561 | 0.595284 | 0.001754 | 0.002007 | 0.001771 |
| is_nothrow_swappable_test.test | RUN | 0.218224 | 0.652078 | 1.307570 | 0.001875 | 0.001722 | 0.001719 |
| is_nothrow_move_constructible_test.test | RUN | 0.220764 | 0.667328 | 1.347136 | 0.001605 | 0.001816 | 0.001623 |
| is_nothrow_move_assignable_test.test | RUN | 0.218943 | 0.673028 | 1.335306 | 0.001768 | 0.001714 | 0.001457 |
| is_noncopyable_test.test | RUN | 0.156932 | 0.354339 | 0.617239 | 0.001521 | 0.001786 | 0.001734 |
| is_member_pointer_test.test | RUN | 0.153953 | 0.365002 | 0.596589 | 0.001757 | 0.001853 | 0.001895 |
| is_member_obj_test.test | RUN | 0.151215 | 0.364559 | 0.628405 | 0.001823 | 0.001575 | 0.001501 |
| is_member_func_test.test | RUN | 0.150125 | 0.396848 | 0.679634 | 0.001750 | 0.001908 | 0.001852 |
| is_lvalue_reference_test.test | RUN | 0.152620 | 0.426145 | 0.710826 | 0.001531 | 0.001829 | 0.001685 |
| is_list_constructible_test.test | RUN | 0.183419 | 0.476907 | 0.824058 | 0.001886 | 0.001748 | 0.001949 |
| is_integral_test.test | RUN | 0.196735 | 0.574697 | 1.126009 | 0.001760 | 0.001465 | 0.001782 |
| is_fundamental_test.test | RUN | 0.201910 | 0.607306 | 1.198488 | 0.001717 | 0.001676 | 0.001798 |
| is_function_test.test | RUN | 0.155446 | 0.399141 | 0.676507 | 0.001599 | 0.001755 | 0.001903 |
| is_floating_point_test.test | RUN | 0.160956 | 0.427223 | 0.743669 | 0.001880 | 0.001715 | 0.001762 |
| is_float_test.test | RUN | 0.163171 | 0.432740 | 0.673066 | 0.001622 | 0.001811 | 0.001968 |
| is_final_test.test | RUN | 0.165080 | 0.429991 | 0.734295 | 0.001792 | 0.001852 | 0.001884 |
| is_enum_test.test | RUN | 0.150451 | 0.360290 | 0.599172 | 0.001620 | 0.001878 | 0.001898 |
| is_empty_test.test | RUN | 0.159626 | 0.388156 | 0.649734 | 0.001906 | 0.001940 | 0.001834 |
| is_detected_test.test | RUN | 0.144398 | 0.327484 | 0.480825 | 0.001762 | 0.001524 | 0.001855 |
| is_detected_exact_test.test | RUN | 0.143182 | 0.335824 | 0.499010 | 0.001765 | 0.002038 | 0.001890 |
| is_destructible_test.test | RUN | 0.213324 | 0.666453 | 1.334162 | 0.001820 | 0.002032 | 0.001751 |
| is_default_constr_test.test | RUN | 0.217470 | 0.678249 | 1.368494 | 0.002000 | 0.001929 | 0.001567 |
| is_copy_constructible_test.test | RUN | 0.226583 | 0.710994 | 1.451680 | 0.001513 | 0.001950 | 0.001639 |
| is_copy_assignable_test.test | RUN | 0.227724 | 0.713564 | 1.475001 | 0.001809 | 0.001821 | 0.001934 |
| is_convertible_test.test | RUN | 0.223355 | 0.643591 | 1.203421 | 0.001904 | 0.001976 | 0.001580 |
| is_constructible_test.test | RUN | 0.171225 | 0.464614 | 0.827308 | 0.001862 | 0.001772 | 0.001530 |
| is_const_test.test | RUN | 0.154870 | 0.380581 | 0.686400 | 0.001656 | 0.001610 | 0.001850 |
| is_compound_test.test | RUN | 0.145958 | 0.342591 | 0.523702 | 0.001859 | 0.001974 | 0.001950 |
| is_complex_test.test | RUN | 0.196869 | 0.450300 | 0.807499 | 0.001796 | 0.001836 | 0.001460 |
| is_complete_test.test | RUN | 0.173229 | 0.456335 | 0.849509 | 0.001650 | 0.001587 | 0.001561 |
| is_class_test.test | RUN | 0.159639 | 0.410561 | 0.762040 | 0.001487 | 0.001886 | 0.001571 |
| is_bounded_array_test.test | RUN | 0.149790 | 0.368090 | 0.637371 | 0.001908 | 0.002030 | 0.001558 |
| is_base_of_test.test | RUN | 0.163152 | 0.408183 | 0.734580 | 0.001786 | 0.001944 | 0.001748 |
| is_base_and_derived_test.test | RUN | 0.163581 | 0.398586 | 0.707180 | 0.001627 | 0.001672 | 0.001645 |
| is_assignable_test.test | RUN | 0.192405 | 0.572739 | 1.105765 | 0.001682 | 0.001674 | 0.001908 |
| is_array_test.test | RUN | 0.154483 | 0.397822 | 0.688657 | 0.001622 | 0.002010 | 0.001545 |
| is_arithmetic_test.test | RUN | 0.198588 | 0.600012 | 1.141505 | 0.001818 | 0.001851 | 0.001952 |
| is_abstract_test.test | RUN | 0.372336 | 1.633858 | 3.775134 | 0.001909 | 0.001738 | 0.001889 |
| integral_constant_test.test | RUN | 0.024183 | 0.061149 | 0.071083 | 0.000754 | 0.000929 | 0.001726 |
| has_virtual_destructor_test.test | RUN | 0.169841 | 0.456614 | 0.865187 | 0.001827 | 0.002019 | 0.001899 |
| has_unary_plus_test.test | RUN | 0.338419 | 1.825622 | 2.883705 | 0.001778 | 0.001864 | 0.001936 |
| has_unary_minus_test.test | RUN | 0.344489 | 1.801940 | 2.813165 | 0.001754 | 0.001851 | 0.001873 |
| has_trivial_move_constructor_test.test | RUN | 0.231603 | 0.687142 | 1.400724 | 0.001647 | 0.001830 | 0.001733 |
| has_trivial_move_assign_test.test | RUN | 0.216350 | 0.624137 | 1.391021 | 0.001824 | 0.002044 | 0.001905 |
| has_trivial_destructor_test.test | RUN | 0.222225 | 0.645318 | 1.376239 | 0.001750 | 0.001708 | 0.001976 |
| has_trivial_copy_test.test | RUN | 0.230693 | 0.738693 | 1.450026 | 0.001956 | 0.002148 | 0.002198 |
| has_trivial_constr_test.test | RUN | 0.231763 | 0.720129 | 1.472619 | 0.001686 | 0.001965 | 0.002073 |
| has_trivial_assign_test.test | RUN | 0.231438 | 0.717831 | 1.440806 | 0.001898 | 0.001822 | 0.002126 |
| has_right_shift_test.test | RUN | 0.355265 | 1.378055 | 3.126541 | 0.001650 | 0.002044 | 0.001792 |
| has_right_shift_assign_test.test | RUN | 0.340234 | 1.285920 | 2.881775 | 0.001596 | 0.002000 | 0.001900 |
| has_prefix_classes3_test.test | RUN | 0.245978 | 0.739433 | 1.483013 | 0.001901 | 0.001915 | 0.001938 |
| has_prefix_classes2_test.test | RUN | 0.244665 | 0.738087 | 1.475666 | 0.001800 | 0.001729 | 0.001962 |
| has_prefix_classes1_test.test | RUN | 0.246219 | 0.773543 | 1.439875 | 0.001782 | 0.002172 | 0.001954 |
| has_prefix_classes0_test.test | RUN | 0.242985 | 0.754560 | 1.399827 | 0.001687 | 0.002069 | 0.001833 |
| has_pre_increment_test.test | RUN | 0.335128 | 1.856662 | 2.843297 | 0.001767 | 0.001952 | 0.002060 |
| has_pre_decrement_test.test | RUN | 0.339242 | 1.850896 | 2.889711 | 0.001797 | 0.002023 | 0.001953 |
| has_postfix_classes3_test.test | RUN | 0.241585 | 0.742170 | 1.467217 | 0.001662 | 0.001796 | 0.001762 |
| has_postfix_classes2_test.test | RUN | 0.244843 | 0.763179 | 1.527711 | 0.001691 | 0.001778 | 0.001776 |
| has_postfix_classes1_test.test | RUN | 0.249759 | 0.753976 | 1.467713 | 0.001934 | 0.002054 | 0.001894 |
| has_postfix_classes0_test.test | RUN | 0.240896 | 0.741718 | 1.537527 | 0.001572 | 0.002048 | 0.001895 |
| has_post_increment_test.test | RUN | 0.335362 | 1.860496 | 2.968494 | 0.001806 | 0.001869 | 0.001932 |
| has_post_decrement_test.test | RUN | 0.333629 | 1.860497 | 2.963261 | 0.001786 | 0.001705 | 0.001879 |
| has_plus_test.test | RUN | 0.338166 | 1.249514 | 2.926296 | 0.001867 | 0.001667 | 0.001934 |
| has_plus_assign_test.test | RUN | 0.346188 | 1.259895 | 2.982921 | 0.001584 | 0.001806 | 0.001816 |
| has_operator_new_test.test | RUN | 0.224628 | 0.659407 | 1.341318 | 0.001794 | 0.001496 | 0.001818 |
| has_nothrow_destructor_test.test | RUN | 0.233983 | 0.720089 | 1.467474 | 0.001672 | 0.001784 | 0.001968 |
| has_nothrow_copy_test.test | RUN | 0.219005 | 0.671975 | 1.423459 | 0.001822 | 0.002029 | 0.001886 |
| has_nothrow_constr_test.test | RUN | 0.218059 | 0.656714 | 1.350558 | 0.001654 | 0.001693 | 0.001706 |
| has_nothrow_assign_test.test | RUN | 0.218781 | 0.670757 | 1.361972 | 0.001783 | 0.002010 | 0.002054 |
| has_not_equal_to_test.test | RUN | 0.339594 | 1.784775 | 3.000923 | 0.001720 | 0.002090 | 0.001930 |
| has_negate_test.test | RUN | 0.333001 | 1.286256 | 2.903520 | 0.001800 | 0.001882 | 0.002076 |
| has_multiplies_test.test | RUN | 0.337190 | 1.241352 | 2.861387 | 0.001617 | 0.001759 | 0.001628 |
| has_multiplies_assign_test.test | RUN | 0.344628 | 1.288956 | 2.903986 | 0.001821 | 0.001998 | 0.001958 |
| has_modulus_test.test | RUN | 0.340181 | 1.296974 | 2.925860 | 0.001668 | 0.001900 | 0.001930 |
| has_modulus_assign_test.test | RUN | 0.341768 | 1.320070 | 2.966956 | 0.001892 | 0.001874 | 0.001904 |
| has_minus_test.test | RUN | 0.339350 | 1.281035 | 2.947121 | 0.001728 | 0.002004 | 0.002006 |
| has_minus_assign_test.test | RUN | 0.348086 | 1.294296 | 2.971962 | 0.001812 | 0.002011 | 0.001760 |
| has_logical_or_test.test | RUN | 0.347182 | 1.247574 | 2.921150 | 0.001894 | 0.001810 | 0.001962 |
| has_logical_not_test.test | RUN | 0.338050 | 1.208733 | 2.828682 | 0.001532 | 0.001843 | 0.001930 |
| has_logical_and_test.test | RUN | 0.337401 | 1.296987 | 2.897285 | 0.001431 | 0.002041 | 0.001988 |
| has_less_test.test | RUN | 0.345234 | 1.792438 | 2.918324 | 0.001826 | 0.001937 | 0.001974 |
| has_less_equal_test.test | RUN | 0.345047 | 1.777115 | 2.961242 | 0.001946 | 0.001800 | 0.002008 |
| has_left_shift_test.test | RUN | 0.372592 | 1.558149 | 3.639026 | 0.001709 | 0.001555 | 0.002044 |
| has_left_shift_assign_test.test | RUN | 0.336993 | 1.215577 | 2.907505 | 0.001755 | 0.001882 | 0.001720 |
| has_greater_test.test | RUN | 0.343580 | 1.816031 | 2.876214 | 0.001758 | 0.001768 | 0.001842 |
| has_greater_equal_test.test | RUN | 0.344881 | 1.770210 | 3.016380 | 0.001848 | 0.001924 | 0.001929 |
| has_equal_to_test.test | RUN | 0.339135 | 1.723634 | 2.953081 | 0.001872 | 0.001832 | 0.001664 |
| has_divides_test.test | RUN | 0.338414 | 1.259117 | 2.940048 | 0.001728 | 0.001726 | 0.001972 |
| has_divides_assign_test.test | RUN | 0.348377 | 1.277037 | 2.853270 | 0.002074 | 0.001861 | 0.001985 |
| has_dereference_test.test | RUN | 0.339963 | 1.254910 | 2.779339 | 0.001825 | 0.001950 | 0.001887 |
| has_complement_test.test | RUN | 0.334374 | 1.803908 | 2.917368 | 0.001732 | 0.001939 | 0.001852 |
| has_bit_xor_test.test | RUN | 0.346536 | 1.271986 | 2.936966 | 0.001718 | 0.002015 | 0.001784 |
| has_bit_xor_assign_test.test | RUN | 0.346973 | 1.305624 | 2.891702 | 0.001840 | 0.002012 | 0.001910 |
| has_bit_or_test.test | RUN | 0.347726 | 1.199082 | 2.891381 | 0.001918 | 0.001754 | 0.001884 |
| has_bit_or_assign_test.test | RUN | 0.338055 | 1.274091 | 2.942151 | 0.001740 | 0.001982 | 0.001886 |
| has_bit_and_test.test | RUN | 0.331754 | 1.294873 | 2.935824 | 0.001827 | 0.001965 | 0.002038 |
| has_bit_and_assign_test.test | RUN | 0.340616 | 1.297588 | 2.911441 | 0.001972 | 0.001972 | 0.002008 |
| has_binary_classes9_test.test | RUN | 0.375193 | 1.485249 | 3.228719 | 0.001868 | 0.002112 | 0.001924 |
| has_binary_classes8_test.test | RUN | 0.376949 | 1.540259 | 3.215322 | 0.001796 | 0.001998 | 0.001793 |
| has_binary_classes7_test.test | RUN | 0.364306 | 1.510357 | 3.184273 | 0.001674 | 0.001986 | 0.001918 |
| has_binary_classes6_test.test | RUN | 0.364617 | 1.421429 | 3.159942 | 0.001818 | 0.001874 | 0.001898 |
| has_binary_classes5_test.test | RUN | 0.366787 | 1.454244 | 3.179340 | 0.001826 | 0.002049 | 0.001930 |
| has_binary_classes4_test.test | RUN | 0.371148 | 1.522226 | 3.162726 | 0.001843 | 0.001957 | 0.001752 |
| has_binary_classes3_test.test | RUN | 0.377534 | 1.487958 | 3.187423 | 0.001741 | 0.002011 | 0.001797 |
| has_binary_classes2_test.test | RUN | 0.381573 | 1.516921 | 3.123270 | 0.001710 | 0.001977 | 0.002010 |
| has_binary_classes1_test.test | RUN | 0.373173 | 1.474570 | 3.186973 | 0.001823 | 0.001918 | 0.001964 |
| has_binary_classes0_test.test | RUN | 0.376995 | 1.502048 | 3.185517 | 0.001916 | 0.001707 | 0.001897 |
| function_traits_test.test | RUN | 0.163164 | 0.386853 | 0.708750 | 0.001676 | 0.001893 | 0.001877 |
| floating_point_promotion_test.test | RUN | 0.155133 | 0.373578 | 0.653019 | 0.001720 | 0.002034 | 0.001782 |
| extent_test.test | RUN | 0.160369 | 0.384308 | 0.659626 | 0.001633 | 0.001694 | 0.001556 |
| enable_if_test.test | RUN | 0.145147 | 0.324511 | 0.534899 | 0.001824 | 0.001982 | 0.001414 |
| disjunction_test.test | RUN | 0.143386 | 0.340281 | 0.555705 | 0.001850 | 0.001979 | 0.001633 |
| detected_test.test | RUN | 0.140430 | 0.320971 | 0.497806 | 0.001933 | 0.001908 | 0.001721 |
| detected_or_test.test | RUN | 0.151617 | 0.347458 | 0.536842 | 0.001776 | 0.001931 | 0.002020 |
| decay_test.test | RUN | 0.424066 | 1.424157 | 3.499595 | 0.001776 | 0.001886 | 0.001641 |
| cxx14_aliases_test.test | RUN | 0.233477 | 0.504554 | 0.885072 | 0.001707 | 0.001853 | 0.001728 |
| copy_reference_test.test | RUN | 0.157800 | 0.346745 | 0.552488 | 0.001712 | 0.002048 | 0.001667 |
| copy_cv_test.test | RUN | 0.150205 | 0.363508 | 0.625768 | 0.001652 | 0.001848 | 0.001828 |
| copy_cv_ref_test.test | RUN | 0.224399 | 0.634044 | 1.447032 | 0.001744 | 0.001954 | 0.001851 |
| conjunction_test.test | RUN | 0.147135 | 0.354546 | 0.557240 | 0.001784 | 0.001501 | 0.001488 |
| conditional_test.test | RUN | 0.143951 | 0.325548 | 0.536108 | 0.001739 | 0.001774 | 0.001791 |
| common_type_test.test | RUN | 0.203714 | 0.536266 | 1.100868 | 0.001882 | 0.001765 | 0.001953 |
| common_type_sfinae_test.test | RUN | 0.143464 | 0.319703 | 0.537585 | 0.001756 | 0.001791 | 0.001842 |
| common_type_sfinae2_test.test | RUN | 0.145115 | 0.344232 | 0.566496 | 0.001748 | 0.001398 | 0.001688 |
| common_type_6_test.test | RUN | 0.153441 | 0.353497 | 0.561456 | 0.001705 | 0.002014 | 0.001795 |
| common_type_5_test.test | RUN | 0.149367 | 0.343553 | 0.560539 | 0.001891 | 0.001932 | 0.002003 |
| common_type_4_test.test | RUN | 0.164423 | 0.369510 | 0.655649 | 0.001907 | 0.001794 | 0.001582 |
| common_type_3_test.test | RUN | 0.143491 | 0.303001 | 0.521924 | 0.001655 | 0.001624 | 0.001674 |
| common_type_2_test.test | RUN | 0.202466 | 0.528200 | 1.129592 | 0.001644 | 0.002013 | 0.001822 |
| alignment_of_test.test | RUN | 0.154622 | 0.403538 | 0.717293 | 0.001724 | 0.001823 | 0.001548 |
| alignment_of_a2_test.test | RUN | 0.159984 | 0.403851 | 0.699352 | 0.001852 | 0.001726 | 0.001719 |
| aligned_storage_test.test | RUN | 0.164303 | 0.393835 | 0.644583 | 0.001850 | 0.001814 | 0.001603 |
| aligned_storage_empy_test.test | RUN | 0.188140 | 0.463804 | 0.835088 | 0.001825 | 0.001933 | 0.001979 |
| aligned_storage_a2_test.test | RUN | 0.155937 | 0.382975 | 0.648673 | 0.001748 | 0.001972 | 0.001742 |
| add_volatile_test.test | RUN | 0.386941 | 1.221734 | 3.277505 | 0.001806 | 0.001962 | 0.001909 |
| add_rvalue_reference_test.test | RUN | 0.431079 | 1.386703 | 3.752480 | 0.001703 | 0.001840 | 0.001906 |
| add_reference_test.test | RUN | 0.421009 | 1.398347 | 3.587229 | 0.001640 | 0.002001 | 0.001960 |
| add_pointer_test.test | RUN | 0.265048 | 0.769086 | 1.845287 | 0.001696 | 0.001889 | 0.001852 |
| add_lvalue_reference_test.test | RUN | 0.405155 | 1.436676 | 3.770650 | 0.001650 | 0.002052 | 0.001919 |
| add_cv_test.test | RUN | 0.387710 | 1.267727 | 3.401251 | 0.001640 | 0.001666 | 0.001840 |
| add_const_test.test | RUN | 0.402751 | 1.283672 | 3.452649 | 0.001773 | 0.001720 | 0.001931 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.139906 | 0.316970 | 0.515340 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.146360 | 0.322235 | 0.536151 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.135234 | 0.307569 | 0.517732 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.135059 | 0.306676 | 0.476577 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.137301 | 0.301585 | 0.474921 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.136157 | 0.313461 | 0.507543 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.137337 | 0.314725 | 0.494793 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.135147 | 0.308903 | 0.481526 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.135678 | 0.307254 | 0.494272 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.137963 | 0.318470 | 0.501469 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.135701 | 0.310100 | 0.487681 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.137661 | 0.310403 | 0.485413 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.138608 | 0.308640 | 0.485486 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.138934 | 0.316428 | 0.502012 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.137283 | 0.310093 | 0.486805 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.136662 | 0.307732 | 0.508920 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.137532 | 0.312642 | 0.505748 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.139707 | 0.319044 | 0.515313 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.139245 | 0.312656 | 0.509508 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.139759 | 0.306478 | 0.509451 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.139980 | 0.307959 | 0.509879 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.139039 | 0.316579 | 0.507592 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.226510 | 0.704274 | 1.435174 | 0.001792 | 0.001738 | 0.001962 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.217949 | 0.688963 | 1.398322 | 0.001629 | 0.001709 | 0.001801 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.220363 | 0.682022 | 1.406850 | 0.001250 | 0.001870 | 0.001472 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.217952 | 0.681024 | 1.374323 | 0.001371 | 0.001428 | 0.001384 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.123625 | 0.439954 | 0.857905 | 0.001310 | 0.001354 | 0.001363 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.001×, 1.000× | 1.006× |
| clang | 1.022× | 1.024×, 1.020× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001415s | 0.001406s | 0.001398s | byte equality observed |
| add_cv_test.test | 8 | 0.001403s | 0.001401s | 0.001382s | byte equality observed |
| add_lvalue_reference_test.test | 9 | 0.001400s | 0.001415s | 0.001395s | byte equality observed |
| add_pointer_test.test | 9 | 0.001368s | 0.001363s | 0.001414s | byte equality observed |
| add_reference_test.test | 10 | 0.001417s | 0.001356s | 0.001402s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001409s | 0.001417s | 0.001396s | byte equality observed |
| add_volatile_test.test | 10 | 0.001409s | 0.001362s | 0.001391s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001554s | 0.001535s | 0.001548s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001405s | 0.001433s | 0.001398s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001542s | 0.001545s | 0.001547s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001406s | 0.001376s | 0.001414s | byte equality observed |
| alignment_of_test.test | 10 | 0.001410s | 0.001395s | 0.001397s | byte equality observed |
| common_type_2_test.test | 9 | 0.001370s | 0.001380s | 0.001381s | byte equality observed |
| common_type_3_test.test | 9 | 0.001408s | 0.001420s | 0.001411s | byte equality observed |
| common_type_4_test.test | 9 | 0.001403s | 0.001404s | 0.001385s | byte equality observed |
| common_type_5_test.test | 9 | 0.001394s | 0.001419s | 0.001395s | byte equality observed |
| common_type_6_test.test | 10 | 0.001385s | 0.001424s | 0.001386s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001413s | 0.001365s | 0.001393s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001381s | 0.001401s | 0.001408s | byte equality observed |
| common_type_test.test | 10 | 0.001403s | 0.001399s | 0.001439s | byte equality observed |
| conditional_test.test | 10 | 0.001390s | 0.001353s | 0.001373s | byte equality observed |
| conjunction_test.test | 10 | 0.001386s | 0.001385s | 0.001369s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001410s | 0.001395s | 0.001396s | byte equality observed |
| copy_cv_test.test | 10 | 0.001399s | 0.001406s | 0.001390s | byte equality observed |
| copy_reference_test.test | 10 | 0.001388s | 0.001378s | 0.001400s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001400s | 0.001425s | 0.001410s | byte equality observed |
| decay_test.test | 10 | 0.001398s | 0.001430s | 0.001420s | byte equality observed |
| detected_or_test.test | 10 | 0.001396s | 0.001410s | 0.001390s | byte equality observed |
| detected_test.test | 10 | 0.001378s | 0.001419s | 0.001400s | byte equality observed |
| disjunction_test.test | 10 | 0.001407s | 0.001380s | 0.001375s | byte equality observed |
| enable_if_test.test | 10 | 0.001391s | 0.001395s | 0.001379s | byte equality observed |
| extent_test.test | 10 | 0.001362s | 0.001375s | 0.001427s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001396s | 0.001387s | 0.001363s | byte equality observed |
| function_traits_test.test | 10 | 0.001408s | 0.001384s | 0.001381s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001394s | 0.001377s | 0.001405s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001390s | 0.001390s | 0.001378s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001386s | 0.001367s | 0.001379s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001392s | 0.001431s | 0.001355s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001409s | 0.001415s | 0.001398s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001391s | 0.001369s | 0.001408s | byte equality observed |
| has_binary_classes6_test.test | 9 | 0.001391s | 0.001396s | 0.001376s | byte equality observed |
| has_binary_classes7_test.test | 9 | 0.001383s | 0.001388s | 0.001404s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001398s | 0.001411s | 0.001388s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001394s | 0.001386s | 0.001372s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001375s | 0.001380s | 0.001415s | byte equality observed |
| has_bit_and_test.test | 7 | 0.001373s | 0.001373s | 0.001412s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001402s | 0.001381s | 0.001385s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001382s | 0.001386s | 0.001383s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001400s | 0.001409s | 0.001391s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001383s | 0.001381s | 0.001371s | byte equality observed |
| has_complement_test.test | 10 | 0.001398s | 0.001402s | 0.001384s | byte equality observed |
| has_dereference_test.test | 10 | 0.001392s | 0.001383s | 0.001403s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001396s | 0.001384s | 0.001351s | byte equality observed |
| has_divides_test.test | 10 | 0.001395s | 0.001397s | 0.001401s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001412s | 0.001382s | 0.001407s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001372s | 0.001391s | 0.001376s | byte equality observed |
| has_greater_test.test | 10 | 0.001401s | 0.001409s | 0.001382s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001390s | 0.001364s | 0.001387s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001402s | 0.001419s | 0.001381s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001381s | 0.001368s | 0.001393s | byte equality observed |
| has_less_test.test | 10 | 0.001370s | 0.001384s | 0.001421s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001371s | 0.001410s | 0.001421s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001382s | 0.001395s | 0.001389s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001388s | 0.001362s | 0.001389s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001396s | 0.001375s | 0.001398s | byte equality observed |
| has_minus_test.test | 10 | 0.001383s | 0.001404s | 0.001405s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001391s | 0.001391s | 0.001403s | byte equality observed |
| has_modulus_test.test | 10 | 0.001398s | 0.001399s | 0.001380s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001384s | 0.001404s | 0.001366s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001409s | 0.001374s | 0.001384s | byte equality observed |
| has_negate_test.test | 10 | 0.001384s | 0.001391s | 0.001381s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001395s | 0.001383s | 0.001387s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001384s | 0.001403s | 0.001365s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001398s | 0.001391s | 0.001357s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001387s | 0.001413s | 0.001378s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001414s | 0.001409s | 0.001375s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001395s | 0.001387s | 0.001389s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001381s | 0.001429s | 0.001416s | byte equality observed |
| has_nothrow_destructor_test.test | 9 | 0.001400s | 0.001348s | 0.001373s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001399s | 0.001368s | 0.001373s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001391s | 0.001392s | 0.001351s | byte equality observed |
| has_plus_test.test | 10 | 0.001388s | 0.001363s | 0.001409s | byte equality observed |
| has_post_decrement_test.test | 9 | 0.001374s | 0.001397s | 0.001371s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001396s | 0.001411s | 0.001411s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001402s | 0.001404s | 0.001415s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001388s | 0.001376s | 0.001374s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001390s | 0.001408s | 0.001425s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001381s | 0.001365s | 0.001398s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001390s | 0.001373s | 0.001403s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001381s | 0.001396s | 0.001399s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001400s | 0.001395s | 0.001387s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001375s | 0.001380s | 0.001422s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001398s | 0.001383s | 0.001380s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001379s | 0.001389s | 0.001389s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001393s | 0.001407s | 0.001398s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001404s | 0.001400s | 0.001410s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001470s | 0.001504s | 0.001479s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001476s | 0.001477s | 0.001501s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001497s | 0.001498s | 0.001521s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001394s | 0.001366s | 0.001388s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001388s | 0.001375s | 0.001399s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001386s | 0.001394s | 0.001419s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001403s | 0.001389s | 0.001362s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001415s | 0.001431s | 0.001398s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001398s | 0.001402s | 0.001416s | byte equality observed |
| integral_constant_test.test | 10 | 0.000641s | 0.000643s | 0.001379s | byte equality observed |
| is_abstract_test.test | 10 | 0.001398s | 0.001396s | 0.001413s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001392s | 0.001362s | 0.001389s | byte equality observed |
| is_array_test.test | 10 | 0.001381s | 0.001378s | 0.001386s | byte equality observed |
| is_assignable_test.test | 10 | 0.001384s | 0.001388s | 0.001403s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001389s | 0.001360s | 0.001379s | byte equality observed |
| is_base_of_test.test | 10 | 0.001388s | 0.001363s | 0.001379s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001399s | 0.001413s | 0.001392s | byte equality observed |
| is_class_test.test | 10 | 0.001374s | 0.001385s | 0.001399s | byte equality observed |
| is_complete_test.test | 10 | 0.001355s | 0.001379s | 0.001397s | byte equality observed |
| is_complex_test.test | 10 | 0.001394s | 0.001362s | 0.001388s | byte equality observed |
| is_compound_test.test | 10 | 0.001390s | 0.001384s | 0.001373s | byte equality observed |
| is_const_test.test | 10 | 0.001381s | 0.001409s | 0.001371s | byte equality observed |
| is_constructible_test.test | 10 | 0.001389s | 0.001369s | 0.001370s | byte equality observed |
| is_convertible_test.test | 10 | 0.001386s | 0.001356s | 0.001416s | byte equality observed |
| is_copy_assignable_test.test | 9 | 0.001381s | 0.001347s | 0.001386s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001375s | 0.001388s | 0.001379s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001396s | 0.001401s | 0.001404s | byte equality observed |
| is_destructible_test.test | 10 | 0.001396s | 0.001390s | 0.001379s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001380s | 0.001372s | 0.001404s | byte equality observed |
| is_detected_test.test | 9 | 0.001381s | 0.001385s | 0.001397s | byte equality observed |
| is_empty_test.test | 10 | 0.001381s | 0.001420s | 0.001412s | byte equality observed |
| is_enum_test.test | 10 | 0.001386s | 0.001405s | 0.001396s | byte equality observed |
| is_final_test.test | 10 | 0.001395s | 0.001403s | 0.001391s | byte equality observed |
| is_float_test.test | 9 | 0.001403s | 0.001397s | 0.001392s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001393s | 0.001362s | 0.001367s | byte equality observed |
| is_function_test.test | 10 | 0.001382s | 0.001406s | 0.001416s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001351s | 0.001406s | 0.001388s | byte equality observed |
| is_integral_test.test | 10 | 0.001390s | 0.001355s | 0.001407s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001411s | 0.001386s | 0.001393s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001399s | 0.001394s | 0.001386s | byte equality observed |
| is_member_func_test.test | 10 | 0.001385s | 0.001387s | 0.001408s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001379s | 0.001381s | 0.001388s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001396s | 0.001370s | 0.001375s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001403s | 0.001417s | 0.001373s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001422s | 0.001391s | 0.001377s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001403s | 0.001398s | 0.001372s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001381s | 0.001374s | 0.001371s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001413s | 0.001389s | 0.001422s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001383s | 0.001383s | 0.001381s | byte equality observed |
| is_object_test.test | 10 | 0.001385s | 0.001391s | 0.001398s | byte equality observed |
| is_pod_test.test | 10 | 0.001380s | 0.001371s | 0.001349s | byte equality observed |
| is_pointer_test.test | 10 | 0.001390s | 0.001396s | 0.001388s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001397s | 0.001370s | 0.001384s | byte equality observed |
| is_reference_test.test | 10 | 0.001397s | 0.001427s | 0.001397s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001387s | 0.001397s | 0.001372s | byte equality observed |
| is_same_test.test | 10 | 0.001376s | 0.001398s | 0.001363s | byte equality observed |
| is_scalar_test.test | 10 | 0.001387s | 0.001375s | 0.001376s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001391s | 0.001392s | 0.001397s | byte equality observed |
| is_signed_test.test | 10 | 0.001385s | 0.001394s | 0.001377s | byte equality observed |
| is_stateless_test.test | 10 | 0.001382s | 0.001404s | 0.001384s | byte equality observed |
| is_swappable_test.test | 10 | 0.001397s | 0.001375s | 0.001413s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001424s | 0.001430s | 0.001424s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001399s | 0.001398s | 0.001405s | byte equality observed |
| is_union_test.test | 10 | 0.001408s | 0.001374s | 0.001396s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001381s | 0.001424s | 0.001422s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001387s | 0.001401s | 0.001390s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001385s | 0.001385s | 0.001409s | byte equality observed |
| is_void_test.test | 10 | 0.001402s | 0.001364s | 0.001380s | byte equality observed |
| is_volatile_test.test | 10 | 0.001389s | 0.001403s | 0.001403s | byte equality observed |
| make_signed_test.test | 9 | 0.001378s | 0.001398s | 0.001393s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001400s | 0.001398s | 0.001418s | byte equality observed |
| make_void_test.test | 10 | 0.001425s | 0.001398s | 0.001412s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000644s | 0.000641s | 0.001379s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000655s | 0.000647s | 0.001365s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000649s | 0.000644s | 0.001368s | byte equality observed |
| negation_test.test | 10 | 0.001445s | 0.001443s | 0.001396s | byte equality observed |
| promote_basic_test.test | 10 | 0.000652s | 0.000651s | 0.001390s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000656s | 0.000646s | 0.001397s | byte equality observed |
| promote_enum_test.test | 10 | 0.000640s | 0.000646s | 0.001379s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000634s | 0.000654s | 0.001387s | byte equality observed |
| rank_test.test | 10 | 0.001406s | 0.001408s | 0.001393s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001416s | 0.001381s | 0.001384s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001433s | 0.001411s | 0.001392s | byte equality observed |
| remove_const_test.test | 10 | 0.001385s | 0.001435s | 0.001391s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001431s | 0.001395s | 0.001410s | byte equality observed |
| remove_cv_test.test | 10 | 0.001382s | 0.001377s | 0.001398s | byte equality observed |
| remove_extent_test.test | 10 | 0.001388s | 0.001393s | 0.001397s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001402s | 0.001330s | 0.001398s | byte equality observed |
| remove_reference_test.test | 10 | 0.001408s | 0.001385s | 0.001397s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001389s | 0.001361s | 0.001394s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001352s | 0.001408s | 0.001405s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001413s | 0.001390s | 0.001359s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001405s | 0.001387s | 0.001383s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001366s | 0.001373s | 0.001379s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001377s | 0.001402s | 0.001405s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001385s | 0.001379s | 0.001395s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001399s | 0.001418s | 0.001414s | byte equality observed |
| type_identity_test.test | 10 | 0.001427s | 0.001395s | 0.001392s | byte equality observed |
| type_traits_test.test | 10 | 0.000637s | 0.000636s | 0.001393s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001578s | 0.001545s | 0.001533s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
