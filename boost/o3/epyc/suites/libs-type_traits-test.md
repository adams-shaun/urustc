# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.177870 | 0.418934 | 0.722792 | 0.002068 | 0.002096 | 0.002030 |
| type_traits_test.test | RUN | 0.230828 | 0.461224 | 0.777159 | 0.000704 | 0.000750 | 0.001708 |
| type_identity_test.test | RUN | 0.511110 | 1.738301 | 4.367099 | 0.001842 | 0.001907 | 0.001710 |
| tricky_rvalue_test.test | RUN | 0.157227 | 0.338381 | 0.579165 | 0.001888 | 0.001808 | 0.002030 |
| tricky_partial_spec_test.test | RUN | 0.194868 | 0.516942 | 0.992020 | 0.001770 | 0.001394 | 0.001830 |
| tricky_is_enum_test.test | RUN | 0.151237 | 0.344158 | 0.550409 | 0.001870 | 0.002025 | 0.002020 |
| tricky_incomplete_type_test.test | RUN | 0.241512 | 0.526324 | 0.949769 | 0.002028 | 0.001805 | 0.001694 |
| tricky_function_type_test.test | RUN | 0.207987 | 0.565372 | 1.048827 | 0.001914 | 0.001676 | 0.001644 |
| tricky_add_pointer_test.test | RUN | 0.335377 | 1.013747 | 2.384414 | 0.001982 | 0.002012 | 0.001869 |
| tricky_abstract_type_test.test | RUN | 0.164782 | 0.354038 | 0.571439 | 0.001916 | 0.001916 | 0.001808 |
| remove_volatile_test.test | RUN | 0.464840 | 1.394249 | 3.898417 | 0.001978 | 0.001900 | 0.001976 |
| remove_reference_test.test | RUN | 0.466767 | 1.473144 | 4.100830 | 0.002128 | 0.001744 | 0.001981 |
| remove_pointer_test.test | RUN | 0.498027 | 1.587070 | 4.229547 | 0.001776 | 0.001897 | 0.002146 |
| remove_extent_test.test | RUN | 0.473123 | 1.555889 | 4.072141 | 0.001992 | 0.001964 | 0.001794 |
| remove_cv_test.test | RUN | 0.452835 | 1.554863 | 3.987362 | 0.001981 | 0.001926 | 0.001972 |
| remove_cv_ref_test.test | RUN | 1.047559 | 3.536196 | 9.850221 | 0.001660 | 0.001672 | 0.002026 |
| remove_const_test.test | RUN | 0.457841 | 1.401744 | 3.879881 | 0.001993 | 0.001920 | 0.001991 |
| remove_bounds_test.test | RUN | 0.479405 | 1.552212 | 4.104831 | 0.001910 | 0.001580 | 0.001939 |
| remove_all_extents_test.test | RUN | 0.478428 | 1.468102 | 3.955161 | 0.001794 | 0.002012 | 0.001750 |
| rank_test.test | RUN | 0.155144 | 0.349093 | 0.592819 | 0.001716 | 0.001911 | 0.001602 |
| promote_mpl_test.test | RUN | 0.126812 | 0.311236 | 0.405679 | 0.000756 | 0.000766 | 0.001970 |
| promote_enum_test.test | RUN | 0.029743 | 0.073851 | 0.101929 | 0.000823 | 0.000733 | 0.001927 |
| promote_enum_msvc_bug_test.test | RUN | 0.026278 | 0.064462 | 0.079762 | 0.000722 | 0.000821 | 0.001926 |
| promote_basic_test.test | RUN | 0.035122 | 0.092023 | 0.107587 | 0.000816 | 0.000923 | 0.001897 |
| negation_test.test | RUN | 0.150230 | 0.337319 | 0.539629 | 0.001902 | 0.001898 | 0.001927 |
| mpl_interop_test3.test | RUN | 0.120856 | 0.287382 | 0.381856 | 0.000699 | 0.000692 | 0.001896 |
| mpl_interop_test2.test | RUN | 0.043545 | 0.082543 | 0.098015 | 0.000688 | 0.000778 | 0.001891 |
| mpl_interop_test1.test | RUN | 0.024392 | 0.061691 | 0.064160 | 0.000721 | 0.000791 | 0.001769 |
| make_void_test.test | RUN | 0.160692 | 0.352799 | 0.599622 | 0.001773 | 0.002028 | 0.001856 |
| make_unsigned_test.test | RUN | 0.188238 | 0.484115 | 0.867313 | 0.001692 | 0.001807 | 0.001719 |
| make_signed_test.test | RUN | 0.186740 | 0.477296 | 0.823908 | 0.001759 | 0.001828 | 0.001964 |
| is_volatile_test.test | RUN | 0.170100 | 0.409446 | 0.678410 | 0.001669 | 0.001841 | 0.001748 |
| is_void_test.test | RUN | 0.159483 | 0.368862 | 0.600215 | 0.001881 | 0.002022 | 0.002038 |
| is_virtual_base_of_test.test | RUN | 0.185328 | 0.479801 | 0.891360 | 0.001478 | 0.001738 | 0.002038 |
| is_unsigned_test.test | RUN | 0.165176 | 0.383560 | 0.641616 | 0.001601 | 0.001944 | 0.001626 |
| is_unscoped_enum_test.test | RUN | 0.157142 | 0.362176 | 0.504227 | 0.001570 | 0.001710 | 0.001624 |
| is_union_test.test | RUN | 0.174992 | 0.438425 | 0.825608 | 0.001721 | 0.001938 | 0.001701 |
| is_unbounded_array_test.test | RUN | 0.156244 | 0.373686 | 0.636226 | 0.001724 | 0.002130 | 0.001606 |
| is_trivially_copyable_test.test | RUN | 0.253424 | 0.811036 | 1.603021 | 0.001692 | 0.002024 | 0.001885 |
| is_swappable_test.test | RUN | 0.220952 | 0.596210 | 1.218580 | 0.001772 | 0.002071 | 0.001781 |
| is_stateless_test.test | RUN | 0.244483 | 0.701324 | 1.358548 | 0.001657 | 0.001832 | 0.001927 |
| is_signed_test.test | RUN | 0.163795 | 0.389785 | 0.680665 | 0.001825 | 0.002058 | 0.001565 |
| is_scoped_enum_test.test | RUN | 0.160117 | 0.344169 | 0.561669 | 0.001670 | 0.001938 | 0.001915 |
| is_scalar_test.test | RUN | 0.208208 | 0.633804 | 1.245693 | 0.001818 | 0.001876 | 0.001758 |
| is_same_test.test | RUN | 0.160127 | 0.376189 | 0.582530 | 0.001902 | 0.001821 | 0.002040 |
| is_rvalue_reference_test.test | RUN | 0.167600 | 0.425911 | 0.741137 | 0.001764 | 0.001909 | 0.002110 |
| is_reference_test.test | RUN | 0.167133 | 0.419981 | 0.720105 | 0.001658 | 0.002085 | 0.001963 |
| is_polymorphic_test.test | RUN | 0.175860 | 0.438110 | 0.813130 | 0.001738 | 0.002040 | 0.001959 |
| is_pointer_test.test | RUN | 0.168021 | 0.436495 | 0.757577 | 0.001739 | 0.001785 | 0.001732 |
| is_pod_test.test | RUN | 0.220397 | 0.730783 | 1.429500 | 0.001800 | 0.002013 | 0.001949 |
| is_object_test.test | RUN | 0.157973 | 0.352081 | 0.586046 | 0.001703 | 0.001854 | 0.001552 |
| is_nothrow_swappable_test.test | RUN | 0.224346 | 0.658212 | 1.289066 | 0.001916 | 0.001860 | 0.001926 |
| is_nothrow_move_constructible_test.test | RUN | 0.211763 | 0.693270 | 1.387011 | 0.001685 | 0.001822 | 0.001598 |
| is_nothrow_move_assignable_test.test | RUN | 0.225790 | 0.705070 | 1.397953 | 0.001729 | 0.001641 | 0.001631 |
| is_noncopyable_test.test | RUN | 0.160975 | 0.358065 | 0.556514 | 0.001671 | 0.001936 | 0.001782 |
| is_member_pointer_test.test | RUN | 0.159154 | 0.376222 | 0.611020 | 0.001767 | 0.001898 | 0.002010 |
| is_member_obj_test.test | RUN | 0.161165 | 0.383991 | 0.630919 | 0.001667 | 0.001626 | 0.001851 |
| is_member_func_test.test | RUN | 0.165280 | 0.391967 | 0.687665 | 0.001678 | 0.001858 | 0.001678 |
| is_lvalue_reference_test.test | RUN | 0.170610 | 0.423375 | 0.717307 | 0.001770 | 0.001691 | 0.001852 |
| is_list_constructible_test.test | RUN | 0.187518 | 0.495848 | 0.841353 | 0.002008 | 0.001859 | 0.001974 |
| is_integral_test.test | RUN | 0.200022 | 0.618456 | 1.129827 | 0.001794 | 0.001682 | 0.001988 |
| is_fundamental_test.test | RUN | 0.211023 | 0.623207 | 1.168195 | 0.001822 | 0.001814 | 0.002032 |
| is_function_test.test | RUN | 0.167189 | 0.396914 | 0.679551 | 0.001664 | 0.001736 | 0.001914 |
| is_floating_point_test.test | RUN | 0.160806 | 0.434512 | 0.736720 | 0.001842 | 0.001834 | 0.002078 |
| is_float_test.test | RUN | 0.165905 | 0.433945 | 0.718273 | 0.001728 | 0.001799 | 0.002069 |
| is_final_test.test | RUN | 0.168026 | 0.441950 | 0.749883 | 0.001271 | 0.001662 | 0.001828 |
| is_enum_test.test | RUN | 0.153915 | 0.373159 | 0.573708 | 0.001702 | 0.001686 | 0.001649 |
| is_empty_test.test | RUN | 0.167907 | 0.405578 | 0.675369 | 0.001838 | 0.001767 | 0.001897 |
| is_detected_test.test | RUN | 0.150453 | 0.349231 | 0.483144 | 0.001681 | 0.002039 | 0.001878 |
| is_detected_exact_test.test | RUN | 0.150077 | 0.339522 | 0.556524 | 0.001853 | 0.001757 | 0.001948 |
| is_destructible_test.test | RUN | 0.225739 | 0.685475 | 1.342369 | 0.001836 | 0.002130 | 0.001955 |
| is_default_constr_test.test | RUN | 0.231054 | 0.717560 | 1.380918 | 0.001876 | 0.001934 | 0.001956 |
| is_copy_constructible_test.test | RUN | 0.234115 | 0.742008 | 1.508131 | 0.001767 | 0.001596 | 0.001813 |
| is_copy_assignable_test.test | RUN | 0.241330 | 0.722578 | 1.405762 | 0.001686 | 0.001732 | 0.002032 |
| is_convertible_test.test | RUN | 0.231692 | 0.644182 | 1.184590 | 0.001681 | 0.001944 | 0.001623 |
| is_constructible_test.test | RUN | 0.175929 | 0.448441 | 0.862733 | 0.001695 | 0.001775 | 0.001602 |
| is_const_test.test | RUN | 0.162408 | 0.399167 | 0.669875 | 0.001818 | 0.001735 | 0.001742 |
| is_compound_test.test | RUN | 0.151924 | 0.356149 | 0.561095 | 0.001651 | 0.001848 | 0.001623 |
| is_complex_test.test | RUN | 0.202882 | 0.457404 | 0.802820 | 0.001818 | 0.002045 | 0.001639 |
| is_complete_test.test | RUN | 0.176528 | 0.479392 | 0.903574 | 0.001655 | 0.001732 | 0.001614 |
| is_class_test.test | RUN | 0.165930 | 0.418891 | 0.723359 | 0.001883 | 0.001789 | 0.001394 |
| is_bounded_array_test.test | RUN | 0.156586 | 0.376140 | 0.642448 | 0.001663 | 0.002000 | 0.001815 |
| is_base_of_test.test | RUN | 0.168354 | 0.415044 | 0.729886 | 0.001908 | 0.002056 | 0.002168 |
| is_base_and_derived_test.test | RUN | 0.165616 | 0.414642 | 0.714846 | 0.001556 | 0.001794 | 0.001971 |
| is_assignable_test.test | RUN | 0.201281 | 0.592286 | 1.061814 | 0.001722 | 0.001900 | 0.002040 |
| is_array_test.test | RUN | 0.161939 | 0.414318 | 0.682191 | 0.001752 | 0.001806 | 0.001682 |
| is_arithmetic_test.test | RUN | 0.203944 | 0.603903 | 1.149726 | 0.001933 | 0.002081 | 0.001806 |
| is_abstract_test.test | RUN | 0.396282 | 1.623567 | 3.693891 | 0.001934 | 0.001651 | 0.001970 |
| integral_constant_test.test | RUN | 0.024570 | 0.065756 | 0.069441 | 0.000805 | 0.000886 | 0.001287 |
| has_virtual_destructor_test.test | RUN | 0.172911 | 0.470320 | 0.829312 | 0.001906 | 0.002053 | 0.001790 |
| has_unary_plus_test.test | RUN | 0.360605 | 1.847460 | 2.905946 | 0.001805 | 0.001896 | 0.001856 |
| has_unary_minus_test.test | RUN | 0.352215 | 1.794161 | 2.963590 | 0.001655 | 0.001873 | 0.001825 |
| has_trivial_move_constructor_test.test | RUN | 0.237441 | 0.683582 | 1.397998 | 0.001950 | 0.001795 | 0.002144 |
| has_trivial_move_assign_test.test | RUN | 0.235511 | 0.676360 | 1.354339 | 0.001755 | 0.001664 | 0.001913 |
| has_trivial_destructor_test.test | RUN | 0.225853 | 0.682904 | 1.373640 | 0.001736 | 0.001627 | 0.002037 |
| has_trivial_copy_test.test | RUN | 0.241651 | 0.753137 | 1.532959 | 0.002059 | 0.001888 | 0.002151 |
| has_trivial_constr_test.test | RUN | 0.240026 | 0.745275 | 1.415692 | 0.001672 | 0.002116 | 0.002176 |
| has_trivial_assign_test.test | RUN | 0.227541 | 0.723214 | 1.457496 | 0.001822 | 0.001974 | 0.002089 |
| has_right_shift_test.test | RUN | 0.370607 | 1.352565 | 3.125800 | 0.001786 | 0.002016 | 0.002002 |
| has_right_shift_assign_test.test | RUN | 0.361111 | 1.285100 | 2.806382 | 0.001672 | 0.002020 | 0.001945 |
| has_prefix_classes3_test.test | RUN | 0.253151 | 0.726381 | 1.566361 | 0.001859 | 0.001879 | 0.002005 |
| has_prefix_classes2_test.test | RUN | 0.251529 | 0.747032 | 1.517926 | 0.001690 | 0.001852 | 0.001865 |
| has_prefix_classes1_test.test | RUN | 0.251647 | 0.767889 | 1.476643 | 0.002142 | 0.001938 | 0.001888 |
| has_prefix_classes0_test.test | RUN | 0.250644 | 0.759835 | 1.471168 | 0.001714 | 0.001954 | 0.002021 |
| has_pre_increment_test.test | RUN | 0.349673 | 1.803690 | 2.949509 | 0.001761 | 0.002054 | 0.001868 |
| has_pre_decrement_test.test | RUN | 0.348049 | 1.769074 | 2.895670 | 0.001686 | 0.002034 | 0.001998 |
| has_postfix_classes3_test.test | RUN | 0.239746 | 0.770478 | 1.546426 | 0.001772 | 0.001870 | 0.001813 |
| has_postfix_classes2_test.test | RUN | 0.249999 | 0.749547 | 1.498434 | 0.001707 | 0.001968 | 0.001484 |
| has_postfix_classes1_test.test | RUN | 0.252601 | 0.774696 | 1.506795 | 0.001862 | 0.001960 | 0.001945 |
| has_postfix_classes0_test.test | RUN | 0.255302 | 0.765894 | 1.540334 | 0.001771 | 0.001976 | 0.001869 |
| has_post_increment_test.test | RUN | 0.350292 | 1.855449 | 2.909104 | 0.001852 | 0.001826 | 0.001974 |
| has_post_decrement_test.test | RUN | 0.361674 | 1.850754 | 2.984534 | 0.001651 | 0.002032 | 0.002024 |
| has_plus_test.test | RUN | 0.356252 | 1.204016 | 2.923284 | 0.001900 | 0.001808 | 0.001623 |
| has_plus_assign_test.test | RUN | 0.357710 | 1.281053 | 2.906844 | 0.001723 | 0.002089 | 0.001810 |
| has_operator_new_test.test | RUN | 0.237026 | 0.669666 | 1.359366 | 0.001859 | 0.002010 | 0.001905 |
| has_nothrow_destructor_test.test | RUN | 0.241254 | 0.740418 | 1.418097 | 0.001679 | 0.001461 | 0.001944 |
| has_nothrow_copy_test.test | RUN | 0.234940 | 0.699454 | 1.419235 | 0.002002 | 0.001835 | 0.001668 |
| has_nothrow_constr_test.test | RUN | 0.229628 | 0.686365 | 1.396021 | 0.001773 | 0.002049 | 0.001882 |
| has_nothrow_assign_test.test | RUN | 0.224403 | 0.681252 | 1.383933 | 0.002000 | 0.002032 | 0.001726 |
| has_not_equal_to_test.test | RUN | 0.362383 | 1.741972 | 3.003292 | 0.001848 | 0.001964 | 0.002046 |
| has_negate_test.test | RUN | 0.337603 | 1.203869 | 2.839149 | 0.002069 | 0.001695 | 0.001792 |
| has_multiplies_test.test | RUN | 0.353589 | 1.319166 | 2.930604 | 0.001866 | 0.001802 | 0.001638 |
| has_multiplies_assign_test.test | RUN | 0.354088 | 1.287924 | 2.894041 | 0.002026 | 0.001992 | 0.001995 |
| has_modulus_test.test | RUN | 0.354863 | 1.272824 | 2.910498 | 0.001751 | 0.001996 | 0.001890 |
| has_modulus_assign_test.test | RUN | 0.360892 | 1.245523 | 2.952140 | 0.001970 | 0.001869 | 0.001764 |
| has_minus_test.test | RUN | 0.351235 | 1.348649 | 2.973887 | 0.001853 | 0.002001 | 0.001646 |
| has_minus_assign_test.test | RUN | 0.361368 | 1.297772 | 2.954266 | 0.001934 | 0.002124 | 0.001851 |
| has_logical_or_test.test | RUN | 0.358617 | 1.288957 | 2.967066 | 0.001848 | 0.001996 | 0.001973 |
| has_logical_not_test.test | RUN | 0.350218 | 1.294662 | 2.869041 | 0.001804 | 0.002041 | 0.001731 |
| has_logical_and_test.test | RUN | 0.348832 | 1.287318 | 2.897517 | 0.001673 | 0.001919 | 0.001872 |
| has_less_test.test | RUN | 0.367148 | 1.779983 | 2.989867 | 0.001888 | 0.002025 | 0.001986 |
| has_less_equal_test.test | RUN | 0.350990 | 1.792204 | 2.915842 | 0.001877 | 0.001946 | 0.001998 |
| has_left_shift_test.test | RUN | 0.389119 | 1.694379 | 3.576739 | 0.001771 | 0.002026 | 0.001907 |
| has_left_shift_assign_test.test | RUN | 0.351851 | 1.172986 | 2.910705 | 0.001770 | 0.001860 | 0.001791 |
| has_greater_test.test | RUN | 0.362992 | 1.798532 | 2.928337 | 0.001866 | 0.001770 | 0.001982 |
| has_greater_equal_test.test | RUN | 0.355971 | 1.753969 | 2.913704 | 0.001831 | 0.001764 | 0.001966 |
| has_equal_to_test.test | RUN | 0.349296 | 1.760102 | 2.927830 | 0.001900 | 0.001906 | 0.001809 |
| has_divides_test.test | RUN | 0.349848 | 1.196254 | 2.915522 | 0.001588 | 0.001626 | 0.001857 |
| has_divides_assign_test.test | RUN | 0.366449 | 1.280932 | 2.879568 | 0.002030 | 0.002014 | 0.001875 |
| has_dereference_test.test | RUN | 0.345336 | 1.244702 | 2.840335 | 0.001796 | 0.002011 | 0.002059 |
| has_complement_test.test | RUN | 0.344690 | 1.807429 | 2.894749 | 0.001982 | 0.002154 | 0.001772 |
| has_bit_xor_test.test | RUN | 0.345567 | 1.256665 | 2.889299 | 0.001720 | 0.002014 | 0.002050 |
| has_bit_xor_assign_test.test | RUN | 0.350477 | 1.218882 | 2.931812 | 0.001907 | 0.002098 | 0.001998 |
| has_bit_or_test.test | RUN | 0.358279 | 1.306461 | 2.883131 | 0.002020 | 0.002006 | 0.001940 |
| has_bit_or_assign_test.test | RUN | 0.357180 | 1.305330 | 2.933665 | 0.002029 | 0.002039 | 0.001978 |
| has_bit_and_test.test | RUN | 0.342445 | 1.270520 | 2.911457 | 0.001892 | 0.001893 | 0.001863 |
| has_bit_and_assign_test.test | RUN | 0.363438 | 1.294367 | 2.871515 | 0.001877 | 0.001884 | 0.001824 |
| has_binary_classes9_test.test | RUN | 0.385427 | 1.484764 | 3.260468 | 0.001866 | 0.002126 | 0.001927 |
| has_binary_classes8_test.test | RUN | 0.381035 | 1.520386 | 3.110534 | 0.001677 | 0.001970 | 0.001908 |
| has_binary_classes7_test.test | RUN | 0.371771 | 1.470262 | 3.222878 | 0.001909 | 0.002124 | 0.001807 |
| has_binary_classes6_test.test | RUN | 0.377226 | 1.494026 | 3.214750 | 0.001978 | 0.002051 | 0.001855 |
| has_binary_classes5_test.test | RUN | 0.387891 | 1.485255 | 3.203568 | 0.001912 | 0.001860 | 0.001958 |
| has_binary_classes4_test.test | RUN | 0.389195 | 1.482582 | 3.288943 | 0.001632 | 0.002003 | 0.001935 |
| has_binary_classes3_test.test | RUN | 0.375829 | 1.544682 | 3.160914 | 0.001862 | 0.001966 | 0.002024 |
| has_binary_classes2_test.test | RUN | 0.385496 | 1.542757 | 3.146105 | 0.001598 | 0.001854 | 0.001991 |
| has_binary_classes1_test.test | RUN | 0.378548 | 1.496121 | 3.161064 | 0.002003 | 0.001738 | 0.001601 |
| has_binary_classes0_test.test | RUN | 0.378392 | 1.480618 | 3.138719 | 0.001729 | 0.001955 | 0.001816 |
| function_traits_test.test | RUN | 0.166418 | 0.397433 | 0.707584 | 0.001826 | 0.002016 | 0.001907 |
| floating_point_promotion_test.test | RUN | 0.160388 | 0.380927 | 0.662763 | 0.001676 | 0.001819 | 0.001947 |
| extent_test.test | RUN | 0.159231 | 0.399380 | 0.716856 | 0.001642 | 0.001785 | 0.001896 |
| enable_if_test.test | RUN | 0.150972 | 0.324011 | 0.449562 | 0.002016 | 0.001924 | 0.002004 |
| disjunction_test.test | RUN | 0.149232 | 0.342617 | 0.558182 | 0.001814 | 0.001936 | 0.001899 |
| detected_test.test | RUN | 0.144256 | 0.323537 | 0.513385 | 0.001983 | 0.001876 | 0.001661 |
| detected_or_test.test | RUN | 0.157664 | 0.350734 | 0.527972 | 0.001805 | 0.001848 | 0.001644 |
| decay_test.test | RUN | 0.423111 | 1.448223 | 3.500339 | 0.001890 | 0.001720 | 0.001649 |
| cxx14_aliases_test.test | RUN | 0.231557 | 0.524340 | 0.891800 | 0.001876 | 0.001792 | 0.001840 |
| copy_reference_test.test | RUN | 0.152989 | 0.340826 | 0.585103 | 0.001744 | 0.001661 | 0.001629 |
| copy_cv_test.test | RUN | 0.155719 | 0.364284 | 0.647279 | 0.001656 | 0.001659 | 0.001485 |
| copy_cv_ref_test.test | RUN | 0.234275 | 0.641308 | 1.454686 | 0.001860 | 0.001725 | 0.002056 |
| conjunction_test.test | RUN | 0.156751 | 0.345737 | 0.569917 | 0.001639 | 0.001686 | 0.001551 |
| conditional_test.test | RUN | 0.151155 | 0.341795 | 0.544144 | 0.001639 | 0.001674 | 0.001778 |
| common_type_test.test | RUN | 0.212258 | 0.538165 | 1.124724 | 0.001672 | 0.001611 | 0.002058 |
| common_type_sfinae_test.test | RUN | 0.152366 | 0.328573 | 0.519565 | 0.002032 | 0.001916 | 0.001775 |
| common_type_sfinae2_test.test | RUN | 0.156883 | 0.341855 | 0.548751 | 0.001806 | 0.001736 | 0.001664 |
| common_type_6_test.test | RUN | 0.159647 | 0.352113 | 0.607887 | 0.001768 | 0.001869 | 0.001991 |
| common_type_5_test.test | RUN | 0.163312 | 0.348269 | 0.554681 | 0.001807 | 0.001878 | 0.002020 |
| common_type_4_test.test | RUN | 0.171946 | 0.383978 | 0.681644 | 0.001866 | 0.001778 | 0.001840 |
| common_type_3_test.test | RUN | 0.148715 | 0.329828 | 0.513659 | 0.001644 | 0.001377 | 0.001850 |
| common_type_2_test.test | RUN | 0.206372 | 0.532050 | 1.099765 | 0.001982 | 0.001988 | 0.001802 |
| alignment_of_test.test | RUN | 0.159339 | 0.414147 | 0.691819 | 0.001666 | 0.001802 | 0.001732 |
| alignment_of_a2_test.test | RUN | 0.167513 | 0.417610 | 0.702708 | 0.001833 | 0.001705 | 0.002012 |
| aligned_storage_test.test | RUN | 0.169654 | 0.406965 | 0.637680 | 0.001834 | 0.001838 | 0.002275 |
| aligned_storage_empy_test.test | RUN | 0.187389 | 0.461789 | 0.828594 | 0.001798 | 0.001978 | 0.002013 |
| aligned_storage_a2_test.test | RUN | 0.162783 | 0.396005 | 0.606688 | 0.001960 | 0.002182 | 0.002095 |
| add_volatile_test.test | RUN | 0.412989 | 1.244793 | 3.247728 | 0.001754 | 0.001943 | 0.001935 |
| add_rvalue_reference_test.test | RUN | 0.456914 | 1.424789 | 3.758240 | 0.001690 | 0.001877 | 0.001932 |
| add_reference_test.test | RUN | 0.445204 | 1.381675 | 3.721048 | 0.002026 | 0.001954 | 0.002012 |
| add_pointer_test.test | RUN | 0.275131 | 0.766439 | 1.886432 | 0.001701 | 0.001796 | 0.001954 |
| add_lvalue_reference_test.test | RUN | 0.433919 | 1.363994 | 3.613760 | 0.001818 | 0.001752 | 0.001988 |
| add_cv_test.test | RUN | 0.421201 | 1.358086 | 3.489112 | 0.001562 | 0.001836 | 0.001828 |
| add_const_test.test | RUN | 0.410898 | 1.286680 | 3.526033 | 0.001518 | 0.001312 | 0.001721 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.150328 | 0.322657 | 0.523899 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.145185 | 0.331025 | 0.530202 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.143974 | 0.303601 | 0.507542 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.143502 | 0.309941 | 0.517483 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.144679 | 0.316957 | 0.471858 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.143442 | 0.312385 | 0.505790 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.146402 | 0.312635 | 0.497549 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.141711 | 0.307104 | 0.512308 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.141603 | 0.310630 | 0.489465 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.143585 | 0.315655 | 0.500498 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.142504 | 0.316605 | 0.513341 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.145273 | 0.309634 | 0.491153 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.143356 | 0.314833 | 0.496640 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.141504 | 0.323470 | 0.515378 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.140976 | 0.317731 | 0.511494 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.141128 | 0.307514 | 0.495721 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.142734 | 0.311639 | 0.482977 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.143259 | 0.323573 | 0.519074 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.143071 | 0.315572 | 0.517225 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.143072 | 0.306243 | 0.502102 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.143367 | 0.310332 | 0.497870 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.144437 | 0.320569 | 0.516040 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.235668 | 0.714398 | 1.457009 | 0.001712 | 0.002054 | 0.001972 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.222778 | 0.695226 | 1.413197 | 0.001988 | 0.001747 | 0.001934 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.229236 | 0.681977 | 1.377786 | 0.001604 | 0.001914 | 0.001494 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.225811 | 0.675235 | 1.385258 | 0.001418 | 0.001451 | 0.001384 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.128412 | 0.490682 | 0.845093 | 0.001455 | 0.001290 | 0.001476 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.002×, 1.004× | 1.007× |
| clang | 1.030× | 1.026×, 1.033× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001379s | 0.001403s | 0.001407s | byte equality observed |
| add_cv_test.test | 10 | 0.001392s | 0.001417s | 0.001354s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001411s | 0.001384s | 0.001418s | byte equality observed |
| add_pointer_test.test | 10 | 0.001399s | 0.001390s | 0.001395s | byte equality observed |
| add_reference_test.test | 10 | 0.001405s | 0.001406s | 0.001370s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001383s | 0.001396s | 0.001390s | byte equality observed |
| add_volatile_test.test | 10 | 0.001393s | 0.001402s | 0.001400s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001514s | 0.001546s | 0.001520s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001410s | 0.001417s | 0.001407s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001512s | 0.001525s | 0.001563s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001386s | 0.001402s | 0.001393s | byte equality observed |
| alignment_of_test.test | 10 | 0.001377s | 0.001392s | 0.001403s | byte equality observed |
| common_type_2_test.test | 10 | 0.001376s | 0.001394s | 0.001358s | byte equality observed |
| common_type_3_test.test | 10 | 0.001380s | 0.001372s | 0.001404s | byte equality observed |
| common_type_4_test.test | 10 | 0.001369s | 0.001374s | 0.001410s | byte equality observed |
| common_type_5_test.test | 10 | 0.001384s | 0.001397s | 0.001360s | byte equality observed |
| common_type_6_test.test | 10 | 0.001391s | 0.001377s | 0.001392s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001382s | 0.001388s | 0.001380s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001396s | 0.001421s | 0.001384s | byte equality observed |
| common_type_test.test | 10 | 0.001349s | 0.001412s | 0.001417s | byte equality observed |
| conditional_test.test | 10 | 0.001393s | 0.001378s | 0.001392s | byte equality observed |
| conjunction_test.test | 10 | 0.001365s | 0.001375s | 0.001407s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001365s | 0.001408s | 0.001410s | byte equality observed |
| copy_cv_test.test | 10 | 0.001387s | 0.001387s | 0.001383s | byte equality observed |
| copy_reference_test.test | 10 | 0.001377s | 0.001399s | 0.001383s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001357s | 0.001375s | 0.001392s | byte equality observed |
| decay_test.test | 10 | 0.001416s | 0.001430s | 0.001375s | byte equality observed |
| detected_or_test.test | 10 | 0.001371s | 0.001387s | 0.001398s | byte equality observed |
| detected_test.test | 10 | 0.001387s | 0.001391s | 0.001360s | byte equality observed |
| disjunction_test.test | 10 | 0.001366s | 0.001410s | 0.001418s | byte equality observed |
| enable_if_test.test | 10 | 0.001404s | 0.001414s | 0.001394s | byte equality observed |
| extent_test.test | 10 | 0.001406s | 0.001382s | 0.001378s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001377s | 0.001364s | 0.001377s | byte equality observed |
| function_traits_test.test | 10 | 0.001400s | 0.001381s | 0.001395s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001378s | 0.001405s | 0.001408s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001389s | 0.001366s | 0.001374s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001379s | 0.001398s | 0.001382s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001360s | 0.001358s | 0.001377s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001386s | 0.001377s | 0.001409s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001384s | 0.001370s | 0.001413s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001366s | 0.001400s | 0.001381s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001385s | 0.001372s | 0.001401s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001388s | 0.001391s | 0.001386s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001381s | 0.001413s | 0.001396s | byte equality observed |
| has_bit_and_assign_test.test | 9 | 0.001390s | 0.001371s | 0.001374s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001386s | 0.001404s | 0.001402s | byte equality observed |
| has_bit_or_assign_test.test | 9 | 0.001377s | 0.001388s | 0.001373s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001386s | 0.001414s | 0.001423s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001372s | 0.001400s | 0.001408s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001378s | 0.001376s | 0.001402s | byte equality observed |
| has_complement_test.test | 10 | 0.001382s | 0.001382s | 0.001377s | byte equality observed |
| has_dereference_test.test | 10 | 0.001371s | 0.001349s | 0.001345s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001373s | 0.001380s | 0.001374s | byte equality observed |
| has_divides_test.test | 10 | 0.001356s | 0.001381s | 0.001411s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001386s | 0.001380s | 0.001411s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001359s | 0.001374s | 0.001405s | byte equality observed |
| has_greater_test.test | 10 | 0.001375s | 0.001413s | 0.001410s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001382s | 0.001346s | 0.001362s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001383s | 0.001391s | 0.001387s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001375s | 0.001384s | 0.001409s | byte equality observed |
| has_less_test.test | 10 | 0.001381s | 0.001415s | 0.001352s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001380s | 0.001395s | 0.001374s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001400s | 0.001401s | 0.001399s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001372s | 0.001371s | 0.001420s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001381s | 0.001394s | 0.001400s | byte equality observed |
| has_minus_test.test | 10 | 0.001374s | 0.001403s | 0.001363s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001359s | 0.001389s | 0.001417s | byte equality observed |
| has_modulus_test.test | 10 | 0.001378s | 0.001393s | 0.001393s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001395s | 0.001368s | 0.001407s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001393s | 0.001397s | 0.001384s | byte equality observed |
| has_negate_test.test | 10 | 0.001363s | 0.001409s | 0.001379s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001388s | 0.001386s | 0.001389s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001381s | 0.001417s | 0.001373s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001371s | 0.001406s | 0.001373s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001368s | 0.001402s | 0.001366s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001399s | 0.001419s | 0.001364s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001361s | 0.001362s | 0.001402s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001391s | 0.001413s | 0.001377s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001381s | 0.001413s | 0.001419s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001387s | 0.001392s | 0.001381s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001370s | 0.001388s | 0.001406s | byte equality observed |
| has_plus_test.test | 10 | 0.001382s | 0.001371s | 0.001391s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001380s | 0.001411s | 0.001365s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001365s | 0.001413s | 0.001371s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001376s | 0.001388s | 0.001396s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001385s | 0.001416s | 0.001369s | byte equality observed |
| has_postfix_classes2_test.test | 9 | 0.001378s | 0.001385s | 0.001336s | byte equality observed |
| has_postfix_classes3_test.test | 9 | 0.001382s | 0.001391s | 0.001391s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001381s | 0.001409s | 0.001388s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001389s | 0.001381s | 0.001414s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001372s | 0.001407s | 0.001408s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001384s | 0.001412s | 0.001413s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001365s | 0.001385s | 0.001383s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001396s | 0.001385s | 0.001385s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001368s | 0.001386s | 0.001402s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001372s | 0.001372s | 0.001394s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001457s | 0.001478s | 0.001451s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001460s | 0.001479s | 0.001499s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001469s | 0.001493s | 0.001544s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001424s | 0.001408s | 0.001403s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001373s | 0.001409s | 0.001391s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001380s | 0.001386s | 0.001399s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001396s | 0.001387s | 0.001415s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001393s | 0.001408s | 0.001403s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001388s | 0.001373s | 0.001382s | byte equality observed |
| integral_constant_test.test | 10 | 0.000636s | 0.000641s | 0.001367s | byte equality observed |
| is_abstract_test.test | 10 | 0.001428s | 0.001385s | 0.001363s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001404s | 0.001393s | 0.001412s | byte equality observed |
| is_array_test.test | 10 | 0.001403s | 0.001382s | 0.001413s | byte equality observed |
| is_assignable_test.test | 10 | 0.001394s | 0.001383s | 0.001419s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001394s | 0.001358s | 0.001365s | byte equality observed |
| is_base_of_test.test | 10 | 0.001382s | 0.001395s | 0.001366s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001390s | 0.001384s | 0.001401s | byte equality observed |
| is_class_test.test | 10 | 0.001403s | 0.001402s | 0.001410s | byte equality observed |
| is_complete_test.test | 10 | 0.001369s | 0.001410s | 0.001372s | byte equality observed |
| is_complex_test.test | 10 | 0.001379s | 0.001398s | 0.001388s | byte equality observed |
| is_compound_test.test | 10 | 0.001376s | 0.001355s | 0.001375s | byte equality observed |
| is_const_test.test | 10 | 0.001400s | 0.001375s | 0.001364s | byte equality observed |
| is_constructible_test.test | 10 | 0.001392s | 0.001375s | 0.001392s | byte equality observed |
| is_convertible_test.test | 10 | 0.001388s | 0.001361s | 0.001425s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001390s | 0.001417s | 0.001411s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001357s | 0.001389s | 0.001374s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001403s | 0.001383s | 0.001373s | byte equality observed |
| is_destructible_test.test | 10 | 0.001386s | 0.001397s | 0.001380s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001387s | 0.001405s | 0.001386s | byte equality observed |
| is_detected_test.test | 10 | 0.001404s | 0.001392s | 0.001378s | byte equality observed |
| is_empty_test.test | 10 | 0.001381s | 0.001406s | 0.001380s | byte equality observed |
| is_enum_test.test | 10 | 0.001395s | 0.001366s | 0.001381s | byte equality observed |
| is_final_test.test | 10 | 0.001398s | 0.001396s | 0.001380s | byte equality observed |
| is_float_test.test | 10 | 0.001372s | 0.001410s | 0.001386s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001386s | 0.001385s | 0.001382s | byte equality observed |
| is_function_test.test | 10 | 0.001382s | 0.001382s | 0.001375s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001379s | 0.001412s | 0.001393s | byte equality observed |
| is_integral_test.test | 10 | 0.001386s | 0.001372s | 0.001408s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001382s | 0.001384s | 0.001374s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001401s | 0.001359s | 0.001375s | byte equality observed |
| is_member_func_test.test | 10 | 0.001391s | 0.001373s | 0.001405s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001403s | 0.001398s | 0.001390s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001373s | 0.001396s | 0.001394s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001380s | 0.001379s | 0.001400s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001375s | 0.001369s | 0.001390s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001386s | 0.001377s | 0.001396s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001385s | 0.001391s | 0.001375s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001356s | 0.001399s | 0.001404s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001413s | 0.001382s | 0.001408s | byte equality observed |
| is_object_test.test | 10 | 0.001385s | 0.001406s | 0.001383s | byte equality observed |
| is_pod_test.test | 10 | 0.001402s | 0.001389s | 0.001415s | byte equality observed |
| is_pointer_test.test | 10 | 0.001352s | 0.001397s | 0.001374s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001400s | 0.001362s | 0.001408s | byte equality observed |
| is_reference_test.test | 10 | 0.001382s | 0.001386s | 0.001380s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001393s | 0.001351s | 0.001369s | byte equality observed |
| is_same_test.test | 10 | 0.001376s | 0.001407s | 0.001386s | byte equality observed |
| is_scalar_test.test | 10 | 0.001395s | 0.001395s | 0.001407s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001401s | 0.001401s | 0.001390s | byte equality observed |
| is_signed_test.test | 10 | 0.001393s | 0.001407s | 0.001391s | byte equality observed |
| is_stateless_test.test | 10 | 0.001399s | 0.001364s | 0.001373s | byte equality observed |
| is_swappable_test.test | 10 | 0.001380s | 0.001393s | 0.001408s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001445s | 0.001427s | 0.001442s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001378s | 0.001404s | 0.001420s | byte equality observed |
| is_union_test.test | 10 | 0.001406s | 0.001408s | 0.001424s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001392s | 0.001400s | 0.001368s | byte equality observed |
| is_unsigned_test.test | 8 | 0.001380s | 0.001365s | 0.001418s | byte equality observed |
| is_virtual_base_of_test.test | 9 | 0.001396s | 0.001401s | 0.001408s | byte equality observed |
| is_void_test.test | 10 | 0.001379s | 0.001398s | 0.001404s | byte equality observed |
| is_volatile_test.test | 10 | 0.001390s | 0.001391s | 0.001429s | byte equality observed |
| make_signed_test.test | 10 | 0.001398s | 0.001413s | 0.001402s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001405s | 0.001404s | 0.001396s | byte equality observed |
| make_void_test.test | 10 | 0.001422s | 0.001399s | 0.001396s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000651s | 0.000645s | 0.001414s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000645s | 0.000644s | 0.001400s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000645s | 0.000655s | 0.001392s | byte equality observed |
| negation_test.test | 10 | 0.001441s | 0.001426s | 0.001389s | byte equality observed |
| promote_basic_test.test | 10 | 0.000641s | 0.000656s | 0.001379s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000655s | 0.000642s | 0.001378s | byte equality observed |
| promote_enum_test.test | 10 | 0.000650s | 0.000664s | 0.001383s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000642s | 0.000644s | 0.001410s | byte equality observed |
| rank_test.test | 10 | 0.001413s | 0.001406s | 0.001425s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001424s | 0.001402s | 0.001366s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001404s | 0.001397s | 0.001394s | byte equality observed |
| remove_const_test.test | 10 | 0.001403s | 0.001396s | 0.001394s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001396s | 0.001363s | 0.001415s | byte equality observed |
| remove_cv_test.test | 10 | 0.001393s | 0.001380s | 0.001382s | byte equality observed |
| remove_extent_test.test | 10 | 0.001411s | 0.001346s | 0.001405s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001386s | 0.001393s | 0.001358s | byte equality observed |
| remove_reference_test.test | 10 | 0.001370s | 0.001401s | 0.001424s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001366s | 0.001396s | 0.001381s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001401s | 0.001390s | 0.001415s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001385s | 0.001394s | 0.001366s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001379s | 0.001376s | 0.001366s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001360s | 0.001397s | 0.001406s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001389s | 0.001386s | 0.001396s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001397s | 0.001401s | 0.001393s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001388s | 0.001402s | 0.001390s | byte equality observed |
| type_identity_test.test | 10 | 0.001410s | 0.001368s | 0.001394s | byte equality observed |
| type_traits_test.test | 10 | 0.000646s | 0.000631s | 0.001407s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001551s | 0.001532s | 0.001585s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
