# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.175483 | 0.450565 | 0.751971 | 0.001974 | 0.001906 | 0.001942 |
| type_traits_test.test | RUN | 0.238017 | 0.470682 | 0.803863 | 0.000677 | 0.000852 | 0.001839 |
| type_identity_test.test | RUN | 0.519888 | 1.737670 | 4.501540 | 0.001923 | 0.001851 | 0.002068 |
| tricky_rvalue_test.test | RUN | 0.159042 | 0.360876 | 0.603341 | 0.001639 | 0.001445 | 0.001876 |
| tricky_partial_spec_test.test | RUN | 0.196452 | 0.525299 | 1.017397 | 0.001612 | 0.001926 | 0.001850 |
| tricky_is_enum_test.test | RUN | 0.147368 | 0.330502 | 0.541704 | 0.001792 | 0.002070 | 0.001971 |
| tricky_incomplete_type_test.test | RUN | 0.250891 | 0.525634 | 0.935480 | 0.001824 | 0.001668 | 0.001964 |
| tricky_function_type_test.test | RUN | 0.201914 | 0.577024 | 1.078342 | 0.001736 | 0.001476 | 0.001586 |
| tricky_add_pointer_test.test | RUN | 0.326894 | 1.026001 | 2.482576 | 0.001975 | 0.001895 | 0.002093 |
| tricky_abstract_type_test.test | RUN | 0.157089 | 0.361573 | 0.568913 | 0.001649 | 0.001914 | 0.001672 |
| remove_volatile_test.test | RUN | 0.462533 | 1.497489 | 3.955437 | 0.002061 | 0.001952 | 0.002024 |
| remove_reference_test.test | RUN | 0.489953 | 1.446680 | 4.144017 | 0.001988 | 0.001760 | 0.001948 |
| remove_pointer_test.test | RUN | 0.499196 | 1.512778 | 4.314467 | 0.001889 | 0.001683 | 0.001983 |
| remove_extent_test.test | RUN | 0.490176 | 1.585654 | 4.207293 | 0.002042 | 0.002020 | 0.002052 |
| remove_cv_test.test | RUN | 0.466751 | 1.580613 | 4.158486 | 0.001970 | 0.002144 | 0.002014 |
| remove_cv_ref_test.test | RUN | 1.057144 | 3.642865 | 10.050714 | 0.001752 | 0.001784 | 0.001913 |
| remove_const_test.test | RUN | 0.463714 | 1.424223 | 3.976048 | 0.002003 | 0.002073 | 0.002040 |
| remove_bounds_test.test | RUN | 0.490238 | 1.590547 | 4.191302 | 0.002032 | 0.002042 | 0.001978 |
| remove_all_extents_test.test | RUN | 0.496390 | 1.530567 | 4.023436 | 0.001980 | 0.001836 | 0.001593 |
| rank_test.test | RUN | 0.161613 | 0.365880 | 0.620124 | 0.001665 | 0.001790 | 0.001954 |
| promote_mpl_test.test | RUN | 0.123573 | 0.323697 | 0.413730 | 0.000779 | 0.000696 | 0.002024 |
| promote_enum_test.test | RUN | 0.028888 | 0.083118 | 0.103560 | 0.000776 | 0.000951 | 0.002051 |
| promote_enum_msvc_bug_test.test | RUN | 0.028513 | 0.068358 | 0.078715 | 0.000769 | 0.000732 | 0.001934 |
| promote_basic_test.test | RUN | 0.034047 | 0.091690 | 0.110406 | 0.000689 | 0.000882 | 0.001973 |
| negation_test.test | RUN | 0.150667 | 0.329796 | 0.552269 | 0.001682 | 0.001843 | 0.001919 |
| mpl_interop_test3.test | RUN | 0.122150 | 0.316915 | 0.386324 | 0.000742 | 0.000718 | 0.001666 |
| mpl_interop_test2.test | RUN | 0.045061 | 0.084669 | 0.089985 | 0.000729 | 0.000703 | 0.001939 |
| mpl_interop_test1.test | RUN | 0.022367 | 0.062690 | 0.072605 | 0.000692 | 0.000736 | 0.001946 |
| make_void_test.test | RUN | 0.160360 | 0.363251 | 0.584612 | 0.001828 | 0.001922 | 0.001975 |
| make_unsigned_test.test | RUN | 0.192422 | 0.479291 | 0.890228 | 0.001727 | 0.001758 | 0.001626 |
| make_signed_test.test | RUN | 0.188830 | 0.484697 | 0.859561 | 0.001498 | 0.001678 | 0.001973 |
| is_volatile_test.test | RUN | 0.166572 | 0.411417 | 0.686197 | 0.001927 | 0.002048 | 0.001806 |
| is_void_test.test | RUN | 0.161507 | 0.383520 | 0.601048 | 0.001818 | 0.001805 | 0.001812 |
| is_virtual_base_of_test.test | RUN | 0.184738 | 0.496394 | 0.904689 | 0.001393 | 0.001773 | 0.001728 |
| is_unsigned_test.test | RUN | 0.162428 | 0.396331 | 0.637426 | 0.001616 | 0.001885 | 0.001721 |
| is_unscoped_enum_test.test | RUN | 0.156187 | 0.369541 | 0.576925 | 0.001674 | 0.002032 | 0.001614 |
| is_union_test.test | RUN | 0.176887 | 0.444504 | 0.820071 | 0.002006 | 0.001931 | 0.002052 |
| is_unbounded_array_test.test | RUN | 0.157846 | 0.381682 | 0.638777 | 0.001952 | 0.002032 | 0.002012 |
| is_trivially_copyable_test.test | RUN | 0.262606 | 0.822072 | 1.674753 | 0.001798 | 0.001743 | 0.001905 |
| is_swappable_test.test | RUN | 0.215848 | 0.607321 | 1.221872 | 0.001865 | 0.001509 | 0.001988 |
| is_stateless_test.test | RUN | 0.251534 | 0.698578 | 1.400988 | 0.001867 | 0.001963 | 0.001996 |
| is_signed_test.test | RUN | 0.174289 | 0.383125 | 0.683960 | 0.001593 | 0.001842 | 0.001744 |
| is_scoped_enum_test.test | RUN | 0.155844 | 0.358449 | 0.538185 | 0.001688 | 0.001898 | 0.001903 |
| is_scalar_test.test | RUN | 0.215485 | 0.643628 | 1.249573 | 0.001836 | 0.001848 | 0.001636 |
| is_same_test.test | RUN | 0.161280 | 0.385159 | 0.613624 | 0.001825 | 0.002190 | 0.002043 |
| is_rvalue_reference_test.test | RUN | 0.169332 | 0.416793 | 0.759675 | 0.001810 | 0.001682 | 0.001490 |
| is_reference_test.test | RUN | 0.170700 | 0.422328 | 0.736304 | 0.001732 | 0.001881 | 0.001945 |
| is_polymorphic_test.test | RUN | 0.173658 | 0.453562 | 0.796843 | 0.001900 | 0.001683 | 0.001932 |
| is_pointer_test.test | RUN | 0.170754 | 0.447513 | 0.754978 | 0.001808 | 0.001738 | 0.001852 |
| is_pod_test.test | RUN | 0.232686 | 0.720575 | 1.450527 | 0.001530 | 0.001850 | 0.002040 |
| is_object_test.test | RUN | 0.162817 | 0.384248 | 0.596173 | 0.001879 | 0.001680 | 0.002011 |
| is_nothrow_swappable_test.test | RUN | 0.225998 | 0.648732 | 1.352974 | 0.001856 | 0.001793 | 0.001984 |
| is_nothrow_move_constructible_test.test | RUN | 0.230167 | 0.677934 | 1.370343 | 0.001661 | 0.001996 | 0.001851 |
| is_nothrow_move_assignable_test.test | RUN | 0.233502 | 0.700231 | 1.380946 | 0.001756 | 0.001844 | 0.001860 |
| is_noncopyable_test.test | RUN | 0.156468 | 0.382674 | 0.621799 | 0.001968 | 0.001722 | 0.001972 |
| is_member_pointer_test.test | RUN | 0.157354 | 0.376644 | 0.574965 | 0.001722 | 0.001965 | 0.002041 |
| is_member_obj_test.test | RUN | 0.162541 | 0.388135 | 0.641463 | 0.001710 | 0.001959 | 0.001926 |
| is_member_func_test.test | RUN | 0.164634 | 0.405032 | 0.670615 | 0.001808 | 0.001740 | 0.001899 |
| is_lvalue_reference_test.test | RUN | 0.171517 | 0.437206 | 0.731114 | 0.001900 | 0.001865 | 0.001978 |
| is_list_constructible_test.test | RUN | 0.193947 | 0.504587 | 0.834070 | 0.001757 | 0.001791 | 0.002018 |
| is_integral_test.test | RUN | 0.205344 | 0.609366 | 1.130012 | 0.001742 | 0.001843 | 0.002122 |
| is_fundamental_test.test | RUN | 0.208955 | 0.618670 | 1.237536 | 0.001663 | 0.001655 | 0.001656 |
| is_function_test.test | RUN | 0.157515 | 0.408529 | 0.688419 | 0.001627 | 0.001889 | 0.001629 |
| is_floating_point_test.test | RUN | 0.168693 | 0.422400 | 0.777771 | 0.001842 | 0.001899 | 0.001784 |
| is_float_test.test | RUN | 0.171198 | 0.434150 | 0.774449 | 0.001877 | 0.001720 | 0.001591 |
| is_final_test.test | RUN | 0.172247 | 0.449972 | 0.785765 | 0.001710 | 0.001919 | 0.002036 |
| is_enum_test.test | RUN | 0.156785 | 0.357835 | 0.599947 | 0.001585 | 0.001747 | 0.001579 |
| is_empty_test.test | RUN | 0.169769 | 0.399230 | 0.673272 | 0.001888 | 0.002123 | 0.001967 |
| is_detected_test.test | RUN | 0.149655 | 0.335458 | 0.510374 | 0.001827 | 0.001714 | 0.001965 |
| is_detected_exact_test.test | RUN | 0.153301 | 0.341107 | 0.542441 | 0.001585 | 0.001703 | 0.001938 |
| is_destructible_test.test | RUN | 0.224539 | 0.705274 | 1.391375 | 0.002046 | 0.002070 | 0.001980 |
| is_default_constr_test.test | RUN | 0.225712 | 0.708118 | 1.397462 | 0.001806 | 0.002050 | 0.001941 |
| is_copy_constructible_test.test | RUN | 0.240413 | 0.736588 | 1.523686 | 0.001792 | 0.001944 | 0.001936 |
| is_copy_assignable_test.test | RUN | 0.244104 | 0.716387 | 1.457731 | 0.001818 | 0.001915 | 0.001990 |
| is_convertible_test.test | RUN | 0.230830 | 0.645924 | 1.217278 | 0.001759 | 0.001955 | 0.001701 |
| is_constructible_test.test | RUN | 0.184900 | 0.470980 | 0.845433 | 0.001700 | 0.001861 | 0.001996 |
| is_const_test.test | RUN | 0.166611 | 0.390868 | 0.687919 | 0.001772 | 0.001641 | 0.002025 |
| is_compound_test.test | RUN | 0.153989 | 0.362708 | 0.537917 | 0.001801 | 0.001648 | 0.001911 |
| is_complex_test.test | RUN | 0.209339 | 0.459903 | 0.772564 | 0.001770 | 0.001669 | 0.001732 |
| is_complete_test.test | RUN | 0.183332 | 0.457618 | 0.899945 | 0.001863 | 0.001708 | 0.001626 |
| is_class_test.test | RUN | 0.168956 | 0.408685 | 0.764845 | 0.001890 | 0.001900 | 0.001444 |
| is_bounded_array_test.test | RUN | 0.159143 | 0.382959 | 0.616927 | 0.001770 | 0.001606 | 0.001979 |
| is_base_of_test.test | RUN | 0.171759 | 0.416814 | 0.732183 | 0.001775 | 0.001934 | 0.001824 |
| is_base_and_derived_test.test | RUN | 0.167396 | 0.402818 | 0.702375 | 0.001828 | 0.001736 | 0.002012 |
| is_assignable_test.test | RUN | 0.208720 | 0.583564 | 1.132590 | 0.001597 | 0.001784 | 0.001927 |
| is_array_test.test | RUN | 0.165854 | 0.404631 | 0.707908 | 0.001842 | 0.001700 | 0.001924 |
| is_arithmetic_test.test | RUN | 0.208257 | 0.604653 | 1.143645 | 0.001854 | 0.002060 | 0.002020 |
| is_abstract_test.test | RUN | 0.392807 | 1.663848 | 3.792870 | 0.001723 | 0.001874 | 0.001986 |
| integral_constant_test.test | RUN | 0.024226 | 0.065957 | 0.070830 | 0.000761 | 0.000953 | 0.001764 |
| has_virtual_destructor_test.test | RUN | 0.175370 | 0.486537 | 0.883422 | 0.001934 | 0.002058 | 0.002002 |
| has_unary_plus_test.test | RUN | 0.357031 | 1.854097 | 2.940394 | 0.001754 | 0.002068 | 0.002044 |
| has_unary_minus_test.test | RUN | 0.356130 | 1.821663 | 2.924503 | 0.001928 | 0.001919 | 0.001940 |
| has_trivial_move_constructor_test.test | RUN | 0.235470 | 0.712977 | 1.449620 | 0.001823 | 0.001744 | 0.002059 |
| has_trivial_move_assign_test.test | RUN | 0.239771 | 0.654372 | 1.370496 | 0.002002 | 0.001691 | 0.001952 |
| has_trivial_destructor_test.test | RUN | 0.241937 | 0.649703 | 1.321994 | 0.001714 | 0.001542 | 0.001985 |
| has_trivial_copy_test.test | RUN | 0.250769 | 0.758052 | 1.497652 | 0.001906 | 0.002008 | 0.002136 |
| has_trivial_constr_test.test | RUN | 0.248534 | 0.751244 | 1.584701 | 0.001803 | 0.001935 | 0.002061 |
| has_trivial_assign_test.test | RUN | 0.231415 | 0.749522 | 1.475806 | 0.001884 | 0.002264 | 0.002102 |
| has_right_shift_test.test | RUN | 0.377347 | 1.396093 | 3.176068 | 0.001852 | 0.001830 | 0.001995 |
| has_right_shift_assign_test.test | RUN | 0.367075 | 1.306457 | 3.030693 | 0.001786 | 0.001956 | 0.002000 |
| has_prefix_classes3_test.test | RUN | 0.253832 | 0.757899 | 1.498411 | 0.001664 | 0.001916 | 0.002126 |
| has_prefix_classes2_test.test | RUN | 0.262253 | 0.737930 | 1.550125 | 0.001785 | 0.001805 | 0.001662 |
| has_prefix_classes1_test.test | RUN | 0.258043 | 0.757983 | 1.510191 | 0.001928 | 0.002070 | 0.001975 |
| has_prefix_classes0_test.test | RUN | 0.258329 | 0.751951 | 1.555350 | 0.001853 | 0.002087 | 0.001934 |
| has_pre_increment_test.test | RUN | 0.353933 | 1.821537 | 2.991730 | 0.001768 | 0.001942 | 0.001828 |
| has_pre_decrement_test.test | RUN | 0.355272 | 1.798834 | 3.009123 | 0.001828 | 0.002120 | 0.002048 |
| has_postfix_classes3_test.test | RUN | 0.247693 | 0.786854 | 1.516757 | 0.002011 | 0.002025 | 0.001870 |
| has_postfix_classes2_test.test | RUN | 0.257766 | 0.759068 | 1.495578 | 0.001736 | 0.001798 | 0.001917 |
| has_postfix_classes1_test.test | RUN | 0.251206 | 0.752143 | 1.485989 | 0.001735 | 0.001978 | 0.002068 |
| has_postfix_classes0_test.test | RUN | 0.250620 | 0.753247 | 1.544468 | 0.001759 | 0.001939 | 0.001980 |
| has_post_increment_test.test | RUN | 0.355058 | 1.847924 | 3.020938 | 0.001942 | 0.001898 | 0.001977 |
| has_post_decrement_test.test | RUN | 0.362834 | 1.794086 | 3.025689 | 0.001816 | 0.001595 | 0.002166 |
| has_plus_test.test | RUN | 0.362374 | 1.339413 | 2.991655 | 0.001974 | 0.001895 | 0.002016 |
| has_plus_assign_test.test | RUN | 0.361551 | 1.311812 | 3.038463 | 0.001796 | 0.002106 | 0.001733 |
| has_operator_new_test.test | RUN | 0.228765 | 0.691460 | 1.355865 | 0.001744 | 0.002008 | 0.001641 |
| has_nothrow_destructor_test.test | RUN | 0.247086 | 0.745069 | 1.496732 | 0.001718 | 0.001825 | 0.001964 |
| has_nothrow_copy_test.test | RUN | 0.239445 | 0.693865 | 1.448805 | 0.001838 | 0.001934 | 0.002024 |
| has_nothrow_constr_test.test | RUN | 0.221923 | 0.691039 | 1.425589 | 0.001831 | 0.002045 | 0.002015 |
| has_nothrow_assign_test.test | RUN | 0.225367 | 0.699975 | 1.414700 | 0.001992 | 0.002092 | 0.001798 |
| has_not_equal_to_test.test | RUN | 0.367795 | 1.742598 | 3.032064 | 0.001826 | 0.001816 | 0.001984 |
| has_negate_test.test | RUN | 0.345850 | 1.220570 | 2.919002 | 0.002018 | 0.001944 | 0.001868 |
| has_multiplies_test.test | RUN | 0.360042 | 1.281482 | 2.957426 | 0.001606 | 0.001784 | 0.001868 |
| has_multiplies_assign_test.test | RUN | 0.364754 | 1.351004 | 2.964932 | 0.002000 | 0.002081 | 0.001838 |
| has_modulus_test.test | RUN | 0.368942 | 1.353305 | 2.979170 | 0.001805 | 0.002030 | 0.001981 |
| has_modulus_assign_test.test | RUN | 0.351494 | 1.338872 | 2.887295 | 0.001718 | 0.001817 | 0.001982 |
| has_minus_test.test | RUN | 0.371087 | 1.291445 | 3.050440 | 0.001616 | 0.001594 | 0.001651 |
| has_minus_assign_test.test | RUN | 0.356659 | 1.376117 | 3.053104 | 0.001954 | 0.002061 | 0.001792 |
| has_logical_or_test.test | RUN | 0.366117 | 1.344778 | 2.996309 | 0.001789 | 0.002008 | 0.001968 |
| has_logical_not_test.test | RUN | 0.341829 | 1.253476 | 2.848441 | 0.001844 | 0.001929 | 0.001988 |
| has_logical_and_test.test | RUN | 0.365783 | 1.273368 | 3.015532 | 0.001806 | 0.002094 | 0.001520 |
| has_less_test.test | RUN | 0.342072 | 1.845283 | 3.017404 | 0.002059 | 0.002048 | 0.001622 |
| has_less_equal_test.test | RUN | 0.367809 | 1.831065 | 2.968696 | 0.001894 | 0.001916 | 0.002026 |
| has_left_shift_test.test | RUN | 0.402412 | 1.640513 | 3.681752 | 0.001686 | 0.001861 | 0.001724 |
| has_left_shift_assign_test.test | RUN | 0.354699 | 1.321959 | 2.979220 | 0.001954 | 0.002128 | 0.001578 |
| has_greater_test.test | RUN | 0.352066 | 1.848965 | 2.978639 | 0.002085 | 0.001785 | 0.001809 |
| has_greater_equal_test.test | RUN | 0.361751 | 1.828121 | 2.999269 | 0.001945 | 0.001937 | 0.001977 |
| has_equal_to_test.test | RUN | 0.358487 | 1.777408 | 2.913178 | 0.002088 | 0.001885 | 0.001853 |
| has_divides_test.test | RUN | 0.354035 | 1.316435 | 3.043937 | 0.001927 | 0.001795 | 0.002016 |
| has_divides_assign_test.test | RUN | 0.350250 | 1.259980 | 2.978427 | 0.002092 | 0.001678 | 0.001627 |
| has_dereference_test.test | RUN | 0.358926 | 1.218556 | 2.893861 | 0.001836 | 0.001840 | 0.002120 |
| has_complement_test.test | RUN | 0.366794 | 1.826976 | 2.963142 | 0.002013 | 0.002112 | 0.001724 |
| has_bit_xor_test.test | RUN | 0.348891 | 1.282612 | 2.978007 | 0.001794 | 0.001781 | 0.001849 |
| has_bit_xor_assign_test.test | RUN | 0.351368 | 1.316729 | 2.924812 | 0.002028 | 0.001765 | 0.001808 |
| has_bit_or_test.test | RUN | 0.367536 | 1.306906 | 2.985619 | 0.001762 | 0.001813 | 0.002037 |
| has_bit_or_assign_test.test | RUN | 0.350390 | 1.277753 | 2.971517 | 0.001830 | 0.001994 | 0.001732 |
| has_bit_and_test.test | RUN | 0.366761 | 1.265732 | 3.006575 | 0.001661 | 0.002122 | 0.001904 |
| has_bit_and_assign_test.test | RUN | 0.356130 | 1.369724 | 2.984138 | 0.001980 | 0.002111 | 0.001925 |
| has_binary_classes9_test.test | RUN | 0.390056 | 1.554172 | 3.258846 | 0.001883 | 0.002044 | 0.001971 |
| has_binary_classes8_test.test | RUN | 0.385258 | 1.525646 | 3.277132 | 0.001697 | 0.002062 | 0.001606 |
| has_binary_classes7_test.test | RUN | 0.388337 | 1.579646 | 3.267944 | 0.001727 | 0.002224 | 0.001484 |
| has_binary_classes6_test.test | RUN | 0.386391 | 1.539598 | 3.246410 | 0.001928 | 0.001802 | 0.001822 |
| has_binary_classes5_test.test | RUN | 0.388522 | 1.509187 | 3.268064 | 0.002018 | 0.002023 | 0.001971 |
| has_binary_classes4_test.test | RUN | 0.383361 | 1.533296 | 3.263787 | 0.001878 | 0.001879 | 0.001921 |
| has_binary_classes3_test.test | RUN | 0.389532 | 1.489846 | 3.275405 | 0.001799 | 0.002404 | 0.001860 |
| has_binary_classes2_test.test | RUN | 0.383234 | 1.574334 | 3.273649 | 0.001978 | 0.001921 | 0.001806 |
| has_binary_classes1_test.test | RUN | 0.384288 | 1.525966 | 3.171494 | 0.001722 | 0.002119 | 0.001980 |
| has_binary_classes0_test.test | RUN | 0.379712 | 1.511875 | 3.235446 | 0.001830 | 0.001830 | 0.001964 |
| function_traits_test.test | RUN | 0.175083 | 0.395590 | 0.728296 | 0.001994 | 0.001774 | 0.001780 |
| floating_point_promotion_test.test | RUN | 0.157951 | 0.379904 | 0.671500 | 0.001966 | 0.001686 | 0.001852 |
| extent_test.test | RUN | 0.166374 | 0.384468 | 0.716866 | 0.001776 | 0.001761 | 0.001864 |
| enable_if_test.test | RUN | 0.151143 | 0.338833 | 0.539868 | 0.001782 | 0.001795 | 0.001793 |
| disjunction_test.test | RUN | 0.157152 | 0.343782 | 0.532534 | 0.002018 | 0.001578 | 0.001951 |
| detected_test.test | RUN | 0.148149 | 0.328657 | 0.546785 | 0.001699 | 0.002112 | 0.001942 |
| detected_or_test.test | RUN | 0.156054 | 0.347808 | 0.539172 | 0.001848 | 0.001943 | 0.001885 |
| decay_test.test | RUN | 0.453504 | 1.474632 | 3.453496 | 0.001840 | 0.001857 | 0.001720 |
| cxx14_aliases_test.test | RUN | 0.265074 | 0.503293 | 0.899237 | 0.001816 | 0.001837 | 0.001928 |
| copy_reference_test.test | RUN | 0.153991 | 0.355111 | 0.589833 | 0.001958 | 0.001842 | 0.001557 |
| copy_cv_test.test | RUN | 0.163807 | 0.366604 | 0.655141 | 0.001854 | 0.001952 | 0.001941 |
| copy_cv_ref_test.test | RUN | 0.242048 | 0.651650 | 1.393078 | 0.001802 | 0.002086 | 0.001972 |
| conjunction_test.test | RUN | 0.160231 | 0.352242 | 0.589221 | 0.001702 | 0.001670 | 0.001915 |
| conditional_test.test | RUN | 0.152251 | 0.356562 | 0.577896 | 0.001807 | 0.001653 | 0.001972 |
| common_type_test.test | RUN | 0.207086 | 0.565665 | 1.146270 | 0.002094 | 0.001862 | 0.001412 |
| common_type_sfinae_test.test | RUN | 0.148605 | 0.325002 | 0.551060 | 0.001808 | 0.001801 | 0.001922 |
| common_type_sfinae2_test.test | RUN | 0.157725 | 0.367958 | 0.588760 | 0.001774 | 0.002091 | 0.001618 |
| common_type_6_test.test | RUN | 0.166216 | 0.367739 | 0.575277 | 0.001932 | 0.001842 | 0.002036 |
| common_type_5_test.test | RUN | 0.163348 | 0.354064 | 0.570957 | 0.001996 | 0.001762 | 0.001685 |
| common_type_4_test.test | RUN | 0.173929 | 0.396245 | 0.700889 | 0.001905 | 0.002037 | 0.001940 |
| common_type_3_test.test | RUN | 0.146063 | 0.341772 | 0.544415 | 0.001624 | 0.001830 | 0.001567 |
| common_type_2_test.test | RUN | 0.219849 | 0.539956 | 1.100501 | 0.002106 | 0.002304 | 0.001616 |
| alignment_of_test.test | RUN | 0.173203 | 0.428517 | 0.723476 | 0.001762 | 0.001820 | 0.001665 |
| alignment_of_a2_test.test | RUN | 0.160030 | 0.418502 | 0.730033 | 0.001622 | 0.001570 | 0.001628 |
| aligned_storage_test.test | RUN | 0.170836 | 0.413964 | 0.674460 | 0.002252 | 0.002086 | 0.001956 |
| aligned_storage_empy_test.test | RUN | 0.187126 | 0.485934 | 0.843656 | 0.002008 | 0.002178 | 0.001738 |
| aligned_storage_a2_test.test | RUN | 0.166850 | 0.414928 | 0.657780 | 0.002276 | 0.002187 | 0.001764 |
| add_volatile_test.test | RUN | 0.423096 | 1.258352 | 3.339100 | 0.001806 | 0.001772 | 0.002027 |
| add_rvalue_reference_test.test | RUN | 0.469099 | 1.455847 | 3.711554 | 0.001822 | 0.001807 | 0.001948 |
| add_reference_test.test | RUN | 0.453497 | 1.395057 | 3.731733 | 0.001992 | 0.002098 | 0.001987 |
| add_pointer_test.test | RUN | 0.285766 | 0.787887 | 1.925179 | 0.001884 | 0.001867 | 0.002003 |
| add_lvalue_reference_test.test | RUN | 0.443851 | 1.473567 | 3.743876 | 0.001772 | 0.001774 | 0.002058 |
| add_cv_test.test | RUN | 0.424817 | 1.300802 | 3.518009 | 0.001770 | 0.002138 | 0.001956 |
| add_const_test.test | RUN | 0.440505 | 1.311226 | 3.518993 | 0.001931 | 0.001905 | 0.001832 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.153208 | 0.328678 | 0.532685 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.157954 | 0.338286 | 0.544089 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.145283 | 0.313339 | 0.523221 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.148021 | 0.312546 | 0.476838 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.148870 | 0.315721 | 0.498310 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.147643 | 0.327682 | 0.495228 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.149127 | 0.315074 | 0.481336 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.148842 | 0.311288 | 0.501765 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.145925 | 0.312139 | 0.505780 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.148807 | 0.320898 | 0.512586 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.144572 | 0.311684 | 0.496038 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.146426 | 0.316999 | 0.503862 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.148897 | 0.327627 | 0.507879 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.145151 | 0.312654 | 0.509141 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.145005 | 0.308220 | 0.501803 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.139976 | 0.314955 | 0.504264 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.139387 | 0.315988 | 0.492895 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.146381 | 0.326654 | 0.514475 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.143789 | 0.313366 | 0.510730 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.146442 | 0.311987 | 0.501744 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.145746 | 0.315971 | 0.510866 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.144530 | 0.320847 | 0.510613 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.233347 | 0.713595 | 1.423497 | 0.002022 | 0.001999 | 0.001899 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.226063 | 0.694549 | 1.399630 | 0.001655 | 0.001838 | 0.002012 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.232162 | 0.685095 | 1.442630 | 0.001702 | 0.001247 | 0.001419 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.230283 | 0.676870 | 1.396456 | 0.001456 | 0.001474 | 0.001387 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.131243 | 0.503820 | 0.843968 | 0.001373 | 0.001615 | 0.001266 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.004×, 0.999× | 0.990× |
| clang | 1.020× | 1.020×, 1.021× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001436s | 0.001426s | 0.001414s | byte equality observed |
| add_cv_test.test | 10 | 0.001423s | 0.001413s | 0.001433s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001434s | 0.001452s | 0.001424s | byte equality observed |
| add_pointer_test.test | 10 | 0.001425s | 0.001435s | 0.001436s | byte equality observed |
| add_reference_test.test | 10 | 0.001413s | 0.001429s | 0.001397s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001416s | 0.001425s | 0.001397s | byte equality observed |
| add_volatile_test.test | 10 | 0.001422s | 0.001422s | 0.001451s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001535s | 0.001547s | 0.001572s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001449s | 0.001404s | 0.001425s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001583s | 0.001589s | 0.001549s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001406s | 0.001390s | 0.001437s | byte equality observed |
| alignment_of_test.test | 10 | 0.001421s | 0.001412s | 0.001404s | byte equality observed |
| common_type_2_test.test | 10 | 0.001416s | 0.001403s | 0.001419s | byte equality observed |
| common_type_3_test.test | 10 | 0.001419s | 0.001414s | 0.001386s | byte equality observed |
| common_type_4_test.test | 10 | 0.001426s | 0.001393s | 0.001405s | byte equality observed |
| common_type_5_test.test | 10 | 0.001418s | 0.001388s | 0.001393s | byte equality observed |
| common_type_6_test.test | 10 | 0.001399s | 0.001408s | 0.001423s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001391s | 0.001413s | 0.001393s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001411s | 0.001402s | 0.001391s | byte equality observed |
| common_type_test.test | 10 | 0.001411s | 0.001433s | 0.001416s | byte equality observed |
| conditional_test.test | 10 | 0.001406s | 0.001404s | 0.001404s | byte equality observed |
| conjunction_test.test | 10 | 0.001418s | 0.001422s | 0.001419s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001417s | 0.001384s | 0.001425s | byte equality observed |
| copy_cv_test.test | 9 | 0.001398s | 0.001405s | 0.001374s | byte equality observed |
| copy_reference_test.test | 10 | 0.001409s | 0.001426s | 0.001403s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001425s | 0.001421s | 0.001392s | byte equality observed |
| decay_test.test | 10 | 0.001428s | 0.001422s | 0.001392s | byte equality observed |
| detected_or_test.test | 10 | 0.001410s | 0.001426s | 0.001397s | byte equality observed |
| detected_test.test | 10 | 0.001412s | 0.001407s | 0.001432s | byte equality observed |
| disjunction_test.test | 10 | 0.001394s | 0.001445s | 0.001415s | byte equality observed |
| enable_if_test.test | 10 | 0.001403s | 0.001427s | 0.001402s | byte equality observed |
| extent_test.test | 10 | 0.001403s | 0.001398s | 0.001417s | byte equality observed |
| floating_point_promotion_test.test | 9 | 0.001423s | 0.001412s | 0.001385s | byte equality observed |
| function_traits_test.test | 10 | 0.001405s | 0.001409s | 0.001412s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001412s | 0.001409s | 0.001392s | byte equality observed |
| has_binary_classes1_test.test | 9 | 0.001428s | 0.001408s | 0.001404s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001406s | 0.001435s | 0.001398s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001424s | 0.001383s | 0.001391s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001416s | 0.001399s | 0.001405s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001381s | 0.001399s | 0.001392s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001423s | 0.001421s | 0.001422s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001403s | 0.001379s | 0.001396s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001416s | 0.001401s | 0.001445s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001413s | 0.001420s | 0.001430s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001412s | 0.001433s | 0.001418s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001398s | 0.001413s | 0.001414s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001440s | 0.001417s | 0.001395s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001420s | 0.001427s | 0.001386s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001430s | 0.001415s | 0.001425s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001405s | 0.001435s | 0.001391s | byte equality observed |
| has_complement_test.test | 10 | 0.001421s | 0.001387s | 0.001415s | byte equality observed |
| has_dereference_test.test | 10 | 0.001435s | 0.001396s | 0.001387s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001422s | 0.001382s | 0.001409s | byte equality observed |
| has_divides_test.test | 10 | 0.001414s | 0.001407s | 0.001458s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001418s | 0.001422s | 0.001414s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001385s | 0.001399s | 0.001395s | byte equality observed |
| has_greater_test.test | 10 | 0.001413s | 0.001408s | 0.001392s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001414s | 0.001420s | 0.001416s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001416s | 0.001413s | 0.001407s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001426s | 0.001395s | 0.001394s | byte equality observed |
| has_less_test.test | 10 | 0.001412s | 0.001420s | 0.001404s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001415s | 0.001404s | 0.001413s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001393s | 0.001402s | 0.001366s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001409s | 0.001412s | 0.001407s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001392s | 0.001389s | 0.001371s | byte equality observed |
| has_minus_test.test | 10 | 0.001431s | 0.001411s | 0.001403s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001413s | 0.001406s | 0.001411s | byte equality observed |
| has_modulus_test.test | 10 | 0.001393s | 0.001389s | 0.001429s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001413s | 0.001421s | 0.001393s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001399s | 0.001399s | 0.001414s | byte equality observed |
| has_negate_test.test | 9 | 0.001420s | 0.001392s | 0.001381s | byte equality observed |
| has_not_equal_to_test.test | 8 | 0.001400s | 0.001409s | 0.001386s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001419s | 0.001403s | 0.001417s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001422s | 0.001407s | 0.001382s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001403s | 0.001401s | 0.001404s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001404s | 0.001413s | 0.001382s | byte equality observed |
| has_nothrow_copy_test.test | 9 | 0.001412s | 0.001385s | 0.001412s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001412s | 0.001377s | 0.001401s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001385s | 0.001420s | 0.001396s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001409s | 0.001395s | 0.001403s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001407s | 0.001398s | 0.001419s | byte equality observed |
| has_plus_test.test | 10 | 0.001402s | 0.001440s | 0.001433s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001396s | 0.001394s | 0.001433s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001403s | 0.001419s | 0.001403s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001416s | 0.001396s | 0.001409s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001409s | 0.001385s | 0.001419s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001416s | 0.001423s | 0.001405s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001409s | 0.001438s | 0.001410s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001400s | 0.001417s | 0.001430s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001438s | 0.001413s | 0.001398s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001410s | 0.001413s | 0.001411s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001388s | 0.001421s | 0.001428s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001413s | 0.001396s | 0.001427s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001400s | 0.001430s | 0.001391s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001419s | 0.001400s | 0.001393s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001410s | 0.001377s | 0.001419s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001494s | 0.001492s | 0.001509s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001468s | 0.001467s | 0.001501s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001489s | 0.001494s | 0.001576s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001429s | 0.001416s | 0.001404s | byte equality observed |
| has_trivial_move_assign_test.test | 8 | 0.001411s | 0.001407s | 0.001417s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001439s | 0.001388s | 0.001437s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001399s | 0.001443s | 0.001380s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001412s | 0.001437s | 0.001418s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001408s | 0.001444s | 0.001420s | byte equality observed |
| integral_constant_test.test | 10 | 0.000645s | 0.000657s | 0.001422s | byte equality observed |
| is_abstract_test.test | 10 | 0.001414s | 0.001427s | 0.001396s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001445s | 0.001393s | 0.001398s | byte equality observed |
| is_array_test.test | 10 | 0.001419s | 0.001416s | 0.001395s | byte equality observed |
| is_assignable_test.test | 10 | 0.001414s | 0.001351s | 0.001410s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001404s | 0.001397s | 0.001368s | byte equality observed |
| is_base_of_test.test | 10 | 0.001414s | 0.001402s | 0.001405s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001400s | 0.001411s | 0.001380s | byte equality observed |
| is_class_test.test | 10 | 0.001388s | 0.001386s | 0.001406s | byte equality observed |
| is_complete_test.test | 10 | 0.001412s | 0.001399s | 0.001420s | byte equality observed |
| is_complex_test.test | 10 | 0.001428s | 0.001424s | 0.001402s | byte equality observed |
| is_compound_test.test | 10 | 0.001419s | 0.001424s | 0.001422s | byte equality observed |
| is_const_test.test | 10 | 0.001415s | 0.001406s | 0.001429s | byte equality observed |
| is_constructible_test.test | 10 | 0.001421s | 0.001412s | 0.001388s | byte equality observed |
| is_convertible_test.test | 10 | 0.001398s | 0.001415s | 0.001395s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001409s | 0.001409s | 0.001410s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001423s | 0.001396s | 0.001395s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001395s | 0.001405s | 0.001390s | byte equality observed |
| is_destructible_test.test | 10 | 0.001427s | 0.001396s | 0.001381s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001405s | 0.001387s | 0.001424s | byte equality observed |
| is_detected_test.test | 10 | 0.001413s | 0.001403s | 0.001422s | byte equality observed |
| is_empty_test.test | 10 | 0.001411s | 0.001429s | 0.001387s | byte equality observed |
| is_enum_test.test | 10 | 0.001403s | 0.001397s | 0.001419s | byte equality observed |
| is_final_test.test | 10 | 0.001410s | 0.001425s | 0.001409s | byte equality observed |
| is_float_test.test | 10 | 0.001415s | 0.001419s | 0.001363s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001411s | 0.001395s | 0.001426s | byte equality observed |
| is_function_test.test | 10 | 0.001409s | 0.001390s | 0.001408s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001406s | 0.001395s | 0.001392s | byte equality observed |
| is_integral_test.test | 10 | 0.001417s | 0.001427s | 0.001389s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001418s | 0.001414s | 0.001396s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001394s | 0.001394s | 0.001386s | byte equality observed |
| is_member_func_test.test | 10 | 0.001411s | 0.001403s | 0.001406s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001374s | 0.001385s | 0.001415s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001407s | 0.001384s | 0.001412s | byte equality observed |
| is_noncopyable_test.test | 8 | 0.001400s | 0.001393s | 0.001431s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001399s | 0.001413s | 0.001409s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001413s | 0.001408s | 0.001447s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001408s | 0.001405s | 0.001384s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001406s | 0.001429s | 0.001405s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001423s | 0.001414s | 0.001387s | byte equality observed |
| is_object_test.test | 10 | 0.001427s | 0.001423s | 0.001391s | byte equality observed |
| is_pod_test.test | 10 | 0.001415s | 0.001420s | 0.001408s | byte equality observed |
| is_pointer_test.test | 10 | 0.001411s | 0.001407s | 0.001406s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001416s | 0.001422s | 0.001455s | byte equality observed |
| is_reference_test.test | 10 | 0.001414s | 0.001402s | 0.001423s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001412s | 0.001433s | 0.001408s | byte equality observed |
| is_same_test.test | 10 | 0.001424s | 0.001368s | 0.001387s | byte equality observed |
| is_scalar_test.test | 10 | 0.001402s | 0.001417s | 0.001404s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001393s | 0.001407s | 0.001429s | byte equality observed |
| is_signed_test.test | 10 | 0.001399s | 0.001391s | 0.001391s | byte equality observed |
| is_stateless_test.test | 10 | 0.001388s | 0.001413s | 0.001410s | byte equality observed |
| is_swappable_test.test | 10 | 0.001403s | 0.001426s | 0.001433s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001441s | 0.001474s | 0.001449s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001395s | 0.001414s | 0.001405s | byte equality observed |
| is_union_test.test | 10 | 0.001411s | 0.001408s | 0.001401s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001411s | 0.001416s | 0.001404s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001419s | 0.001401s | 0.001386s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001436s | 0.001416s | 0.001394s | byte equality observed |
| is_void_test.test | 10 | 0.001434s | 0.001407s | 0.001409s | byte equality observed |
| is_volatile_test.test | 10 | 0.001401s | 0.001396s | 0.001453s | byte equality observed |
| make_signed_test.test | 10 | 0.001397s | 0.001415s | 0.001429s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001429s | 0.001420s | 0.001431s | byte equality observed |
| make_void_test.test | 10 | 0.001423s | 0.001417s | 0.001396s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000647s | 0.000656s | 0.001392s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000660s | 0.000658s | 0.001412s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000661s | 0.000666s | 0.001403s | byte equality observed |
| negation_test.test | 10 | 0.001472s | 0.001462s | 0.001391s | byte equality observed |
| promote_basic_test.test | 10 | 0.000653s | 0.000670s | 0.001382s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000662s | 0.000657s | 0.001403s | byte equality observed |
| promote_enum_test.test | 10 | 0.000649s | 0.000662s | 0.001414s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000662s | 0.000656s | 0.001382s | byte equality observed |
| rank_test.test | 9 | 0.001438s | 0.001415s | 0.001406s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001437s | 0.001419s | 0.001403s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001413s | 0.001427s | 0.001440s | byte equality observed |
| remove_const_test.test | 10 | 0.001398s | 0.001389s | 0.001403s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001412s | 0.001434s | 0.001412s | byte equality observed |
| remove_cv_test.test | 10 | 0.001399s | 0.001403s | 0.001414s | byte equality observed |
| remove_extent_test.test | 10 | 0.001425s | 0.001405s | 0.001395s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001431s | 0.001375s | 0.001423s | byte equality observed |
| remove_reference_test.test | 10 | 0.001427s | 0.001395s | 0.001405s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001411s | 0.001410s | 0.001398s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001392s | 0.001375s | 0.001427s | byte equality observed |
| tricky_add_pointer_test.test | 9 | 0.001399s | 0.001378s | 0.001382s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001415s | 0.001427s | 0.001444s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001413s | 0.001410s | 0.001418s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001419s | 0.001399s | 0.001386s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001418s | 0.001424s | 0.001446s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001441s | 0.001430s | 0.001449s | byte equality observed |
| type_identity_test.test | 10 | 0.001438s | 0.001424s | 0.001443s | byte equality observed |
| type_traits_test.test | 10 | 0.000649s | 0.000632s | 0.001415s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001558s | 0.001574s | 0.001565s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
