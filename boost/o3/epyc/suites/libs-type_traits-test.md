# libs/type_traits/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| type_with_alignment_test.test | RUN | 0.173523 | 0.449330 | 0.782479 | 0.002028 | 0.001866 | 0.002256 |
| type_traits_test.test | RUN | 0.230762 | 0.459709 | 0.803281 | 0.000708 | 0.000757 | 0.001849 |
| type_identity_test.test | RUN | 0.522243 | 1.752297 | 4.526399 | 0.001806 | 0.001942 | 0.002046 |
| tricky_rvalue_test.test | RUN | 0.156307 | 0.358096 | 0.604498 | 0.001903 | 0.001548 | 0.001930 |
| tricky_partial_spec_test.test | RUN | 0.190506 | 0.523545 | 0.995014 | 0.001731 | 0.001938 | 0.001903 |
| tricky_is_enum_test.test | RUN | 0.147613 | 0.339602 | 0.549485 | 0.001719 | 0.002056 | 0.002048 |
| tricky_incomplete_type_test.test | RUN | 0.239660 | 0.529551 | 0.969639 | 0.001838 | 0.001772 | 0.002088 |
| tricky_function_type_test.test | RUN | 0.200623 | 0.566277 | 1.129632 | 0.001988 | 0.001713 | 0.002092 |
| tricky_add_pointer_test.test | RUN | 0.321697 | 1.022995 | 2.493563 | 0.002026 | 0.002107 | 0.001981 |
| tricky_abstract_type_test.test | RUN | 0.159201 | 0.358750 | 0.590354 | 0.001839 | 0.001842 | 0.002114 |
| remove_volatile_test.test | RUN | 0.454545 | 1.414019 | 3.950911 | 0.001954 | 0.001885 | 0.002074 |
| remove_reference_test.test | RUN | 0.480288 | 1.552978 | 4.135424 | 0.001935 | 0.001873 | 0.002106 |
| remove_pointer_test.test | RUN | 0.501863 | 1.554909 | 4.278172 | 0.002048 | 0.002015 | 0.002035 |
| remove_extent_test.test | RUN | 0.482063 | 1.571217 | 4.124444 | 0.001720 | 0.002082 | 0.001827 |
| remove_cv_test.test | RUN | 0.464038 | 1.514468 | 4.185900 | 0.002048 | 0.001718 | 0.002114 |
| remove_cv_ref_test.test | RUN | 1.055910 | 3.684221 | 10.196147 | 0.001814 | 0.001826 | 0.002124 |
| remove_const_test.test | RUN | 0.460510 | 1.417357 | 3.976367 | 0.001891 | 0.001874 | 0.002082 |
| remove_bounds_test.test | RUN | 0.483225 | 1.510083 | 4.194138 | 0.002026 | 0.001932 | 0.002014 |
| remove_all_extents_test.test | RUN | 0.480472 | 1.581398 | 4.125624 | 0.001884 | 0.001842 | 0.001923 |
| rank_test.test | RUN | 0.156445 | 0.361478 | 0.579010 | 0.001806 | 0.002097 | 0.002031 |
| promote_mpl_test.test | RUN | 0.122441 | 0.320867 | 0.413114 | 0.000692 | 0.000921 | 0.001984 |
| promote_enum_test.test | RUN | 0.030705 | 0.081152 | 0.105344 | 0.000810 | 0.000898 | 0.002207 |
| promote_enum_msvc_bug_test.test | RUN | 0.027241 | 0.068910 | 0.084024 | 0.000718 | 0.000911 | 0.002000 |
| promote_basic_test.test | RUN | 0.034829 | 0.091628 | 0.098850 | 0.000706 | 0.000902 | 0.002042 |
| negation_test.test | RUN | 0.149814 | 0.337783 | 0.496543 | 0.001828 | 0.001914 | 0.001717 |
| mpl_interop_test3.test | RUN | 0.118977 | 0.300145 | 0.349605 | 0.000752 | 0.000739 | 0.001866 |
| mpl_interop_test2.test | RUN | 0.042056 | 0.083703 | 0.088010 | 0.000720 | 0.000680 | 0.001838 |
| mpl_interop_test1.test | RUN | 0.023053 | 0.062794 | 0.060341 | 0.000706 | 0.000704 | 0.002172 |
| make_void_test.test | RUN | 0.159612 | 0.361006 | 0.622722 | 0.001910 | 0.002035 | 0.001866 |
| make_unsigned_test.test | RUN | 0.186428 | 0.482974 | 0.849052 | 0.001832 | 0.002114 | 0.001710 |
| make_signed_test.test | RUN | 0.187848 | 0.476797 | 0.889803 | 0.001768 | 0.001690 | 0.002170 |
| is_volatile_test.test | RUN | 0.161849 | 0.405336 | 0.677000 | 0.001555 | 0.001753 | 0.002380 |
| is_void_test.test | RUN | 0.159991 | 0.373735 | 0.651586 | 0.001868 | 0.002044 | 0.002160 |
| is_virtual_base_of_test.test | RUN | 0.186920 | 0.507058 | 0.901405 | 0.001654 | 0.002037 | 0.002076 |
| is_unsigned_test.test | RUN | 0.164270 | 0.383584 | 0.641134 | 0.001735 | 0.001745 | 0.002034 |
| is_unscoped_enum_test.test | RUN | 0.155243 | 0.362457 | 0.561490 | 0.001473 | 0.001658 | 0.001887 |
| is_union_test.test | RUN | 0.171050 | 0.448492 | 0.777555 | 0.001818 | 0.002112 | 0.001946 |
| is_unbounded_array_test.test | RUN | 0.161796 | 0.369817 | 0.624549 | 0.001788 | 0.002146 | 0.002057 |
| is_trivially_copyable_test.test | RUN | 0.267290 | 0.782392 | 1.637408 | 0.001858 | 0.001857 | 0.001826 |
| is_swappable_test.test | RUN | 0.220405 | 0.592089 | 1.209577 | 0.001940 | 0.001928 | 0.002132 |
| is_stateless_test.test | RUN | 0.242399 | 0.679375 | 1.382396 | 0.001804 | 0.001702 | 0.001703 |
| is_signed_test.test | RUN | 0.162981 | 0.383862 | 0.710440 | 0.001842 | 0.001804 | 0.001978 |
| is_scoped_enum_test.test | RUN | 0.161218 | 0.357562 | 0.543621 | 0.001980 | 0.002074 | 0.002072 |
| is_scalar_test.test | RUN | 0.221044 | 0.648806 | 1.209827 | 0.001902 | 0.001690 | 0.001981 |
| is_same_test.test | RUN | 0.158509 | 0.366826 | 0.637100 | 0.001830 | 0.002006 | 0.002086 |
| is_rvalue_reference_test.test | RUN | 0.166503 | 0.429575 | 0.738716 | 0.001694 | 0.001725 | 0.002083 |
| is_reference_test.test | RUN | 0.169005 | 0.425717 | 0.748640 | 0.001926 | 0.001937 | 0.002040 |
| is_polymorphic_test.test | RUN | 0.168136 | 0.445860 | 0.794535 | 0.001795 | 0.001963 | 0.002025 |
| is_pointer_test.test | RUN | 0.172267 | 0.435857 | 0.776906 | 0.002100 | 0.001644 | 0.002172 |
| is_pod_test.test | RUN | 0.226892 | 0.700175 | 1.450269 | 0.001895 | 0.002104 | 0.002142 |
| is_object_test.test | RUN | 0.156604 | 0.370216 | 0.577199 | 0.001798 | 0.001720 | 0.002123 |
| is_nothrow_swappable_test.test | RUN | 0.229153 | 0.657757 | 1.410159 | 0.002014 | 0.002116 | 0.001853 |
| is_nothrow_move_constructible_test.test | RUN | 0.232653 | 0.699811 | 1.373526 | 0.001787 | 0.001831 | 0.001819 |
| is_nothrow_move_assignable_test.test | RUN | 0.232460 | 0.700719 | 1.414053 | 0.001720 | 0.001863 | 0.002031 |
| is_noncopyable_test.test | RUN | 0.159636 | 0.363575 | 0.610885 | 0.001822 | 0.001541 | 0.002104 |
| is_member_pointer_test.test | RUN | 0.155106 | 0.377251 | 0.609751 | 0.001946 | 0.002054 | 0.001885 |
| is_member_obj_test.test | RUN | 0.161344 | 0.377870 | 0.624241 | 0.002073 | 0.001684 | 0.002164 |
| is_member_func_test.test | RUN | 0.163410 | 0.405644 | 0.682353 | 0.001751 | 0.001874 | 0.001904 |
| is_lvalue_reference_test.test | RUN | 0.171720 | 0.434470 | 0.728225 | 0.001962 | 0.002102 | 0.002194 |
| is_list_constructible_test.test | RUN | 0.201311 | 0.496255 | 0.867278 | 0.002016 | 0.001920 | 0.001992 |
| is_integral_test.test | RUN | 0.205750 | 0.594337 | 1.219160 | 0.001764 | 0.001797 | 0.001743 |
| is_fundamental_test.test | RUN | 0.206420 | 0.620963 | 1.209190 | 0.001926 | 0.001618 | 0.001618 |
| is_function_test.test | RUN | 0.172361 | 0.407768 | 0.659156 | 0.001778 | 0.001850 | 0.002127 |
| is_floating_point_test.test | RUN | 0.165431 | 0.430754 | 0.760507 | 0.001951 | 0.001971 | 0.002070 |
| is_float_test.test | RUN | 0.171910 | 0.428295 | 0.761061 | 0.001752 | 0.001783 | 0.001936 |
| is_final_test.test | RUN | 0.170100 | 0.437334 | 0.786087 | 0.001813 | 0.001718 | 0.001809 |
| is_enum_test.test | RUN | 0.159125 | 0.362783 | 0.604373 | 0.001706 | 0.001597 | 0.001849 |
| is_empty_test.test | RUN | 0.160726 | 0.404552 | 0.681631 | 0.001855 | 0.001855 | 0.002038 |
| is_detected_test.test | RUN | 0.147310 | 0.340193 | 0.538591 | 0.001852 | 0.002014 | 0.002092 |
| is_detected_exact_test.test | RUN | 0.150516 | 0.347902 | 0.541193 | 0.001898 | 0.001745 | 0.002019 |
| is_destructible_test.test | RUN | 0.224352 | 0.689227 | 1.392811 | 0.001808 | 0.002096 | 0.001991 |
| is_default_constr_test.test | RUN | 0.216912 | 0.697846 | 1.379907 | 0.001826 | 0.001560 | 0.002080 |
| is_copy_constructible_test.test | RUN | 0.244472 | 0.735878 | 1.488354 | 0.001872 | 0.001827 | 0.001957 |
| is_copy_assignable_test.test | RUN | 0.238428 | 0.725120 | 1.498826 | 0.001806 | 0.001700 | 0.002009 |
| is_convertible_test.test | RUN | 0.223132 | 0.650654 | 1.249004 | 0.001677 | 0.002074 | 0.001687 |
| is_constructible_test.test | RUN | 0.181121 | 0.468367 | 0.816441 | 0.001804 | 0.001884 | 0.001375 |
| is_const_test.test | RUN | 0.163421 | 0.391978 | 0.694558 | 0.001576 | 0.001860 | 0.001627 |
| is_compound_test.test | RUN | 0.152319 | 0.355801 | 0.555605 | 0.001953 | 0.001637 | 0.001634 |
| is_complex_test.test | RUN | 0.206256 | 0.455805 | 0.794929 | 0.001794 | 0.002049 | 0.001964 |
| is_complete_test.test | RUN | 0.183410 | 0.471270 | 0.871704 | 0.001822 | 0.001668 | 0.001754 |
| is_class_test.test | RUN | 0.165064 | 0.418211 | 0.746999 | 0.001684 | 0.001854 | 0.001671 |
| is_bounded_array_test.test | RUN | 0.159411 | 0.372775 | 0.662112 | 0.001775 | 0.001719 | 0.001801 |
| is_base_of_test.test | RUN | 0.168729 | 0.412116 | 0.753250 | 0.001835 | 0.001966 | 0.002095 |
| is_base_and_derived_test.test | RUN | 0.159080 | 0.396741 | 0.732386 | 0.001826 | 0.001857 | 0.002004 |
| is_assignable_test.test | RUN | 0.207410 | 0.576693 | 1.133074 | 0.001719 | 0.001784 | 0.001718 |
| is_array_test.test | RUN | 0.160272 | 0.400630 | 0.717825 | 0.002076 | 0.001746 | 0.001556 |
| is_arithmetic_test.test | RUN | 0.209527 | 0.615897 | 1.248431 | 0.002106 | 0.002076 | 0.002208 |
| is_abstract_test.test | RUN | 0.386033 | 1.648451 | 3.841382 | 0.001874 | 0.001750 | 0.002093 |
| integral_constant_test.test | RUN | 0.022273 | 0.060625 | 0.072483 | 0.000882 | 0.000837 | 0.001846 |
| has_virtual_destructor_test.test | RUN | 0.184111 | 0.469624 | 0.879258 | 0.002126 | 0.002065 | 0.001965 |
| has_unary_plus_test.test | RUN | 0.363065 | 1.851871 | 2.951174 | 0.001866 | 0.001760 | 0.001911 |
| has_unary_minus_test.test | RUN | 0.352743 | 1.835485 | 3.017910 | 0.001824 | 0.001943 | 0.001805 |
| has_trivial_move_constructor_test.test | RUN | 0.238445 | 0.713293 | 1.460907 | 0.001821 | 0.001695 | 0.002046 |
| has_trivial_move_assign_test.test | RUN | 0.226616 | 0.651533 | 1.356742 | 0.001974 | 0.001791 | 0.002109 |
| has_trivial_destructor_test.test | RUN | 0.233172 | 0.632260 | 1.427856 | 0.001978 | 0.001600 | 0.001989 |
| has_trivial_copy_test.test | RUN | 0.244697 | 0.745334 | 1.530065 | 0.001948 | 0.002028 | 0.002200 |
| has_trivial_constr_test.test | RUN | 0.240763 | 0.748237 | 1.461295 | 0.001772 | 0.002118 | 0.002284 |
| has_trivial_assign_test.test | RUN | 0.229479 | 0.738684 | 1.534784 | 0.001967 | 0.002020 | 0.002160 |
| has_right_shift_test.test | RUN | 0.377118 | 1.360104 | 3.213316 | 0.001940 | 0.002163 | 0.001893 |
| has_right_shift_assign_test.test | RUN | 0.360925 | 1.291583 | 2.927444 | 0.002016 | 0.001864 | 0.002140 |
| has_prefix_classes3_test.test | RUN | 0.254948 | 0.751507 | 1.559094 | 0.001874 | 0.001852 | 0.002095 |
| has_prefix_classes2_test.test | RUN | 0.258587 | 0.748883 | 1.555976 | 0.001861 | 0.001904 | 0.002064 |
| has_prefix_classes1_test.test | RUN | 0.257056 | 0.757872 | 1.571547 | 0.001700 | 0.002144 | 0.001727 |
| has_prefix_classes0_test.test | RUN | 0.254003 | 0.783428 | 1.542803 | 0.001749 | 0.002066 | 0.002022 |
| has_pre_increment_test.test | RUN | 0.352548 | 1.869453 | 3.040272 | 0.001821 | 0.001776 | 0.001559 |
| has_pre_decrement_test.test | RUN | 0.349433 | 1.859279 | 3.018617 | 0.001752 | 0.001930 | 0.001672 |
| has_postfix_classes3_test.test | RUN | 0.248022 | 0.767373 | 1.561606 | 0.001769 | 0.001814 | 0.001871 |
| has_postfix_classes2_test.test | RUN | 0.245470 | 0.719990 | 1.537755 | 0.001922 | 0.001740 | 0.001718 |
| has_postfix_classes1_test.test | RUN | 0.249173 | 0.726801 | 1.563714 | 0.001834 | 0.002110 | 0.001531 |
| has_postfix_classes0_test.test | RUN | 0.246456 | 0.769286 | 1.525957 | 0.001768 | 0.002073 | 0.001658 |
| has_post_increment_test.test | RUN | 0.354719 | 1.874489 | 3.018742 | 0.002023 | 0.001884 | 0.001775 |
| has_post_decrement_test.test | RUN | 0.358395 | 1.860317 | 2.966383 | 0.002142 | 0.001927 | 0.001738 |
| has_plus_test.test | RUN | 0.356029 | 1.252742 | 3.031380 | 0.001992 | 0.002036 | 0.001800 |
| has_plus_assign_test.test | RUN | 0.363954 | 1.246569 | 3.054039 | 0.001791 | 0.001688 | 0.001488 |
| has_operator_new_test.test | RUN | 0.228867 | 0.692447 | 1.408875 | 0.001901 | 0.002014 | 0.001715 |
| has_nothrow_destructor_test.test | RUN | 0.241234 | 0.766431 | 1.535960 | 0.001762 | 0.001716 | 0.001958 |
| has_nothrow_copy_test.test | RUN | 0.230951 | 0.713737 | 1.428169 | 0.001862 | 0.001844 | 0.001584 |
| has_nothrow_constr_test.test | RUN | 0.222946 | 0.708686 | 1.392450 | 0.001857 | 0.001830 | 0.001639 |
| has_nothrow_assign_test.test | RUN | 0.232019 | 0.713410 | 1.415628 | 0.001942 | 0.002046 | 0.001932 |
| has_not_equal_to_test.test | RUN | 0.360845 | 1.796787 | 3.055353 | 0.001912 | 0.002150 | 0.002130 |
| has_negate_test.test | RUN | 0.347033 | 1.317585 | 2.868298 | 0.001909 | 0.001831 | 0.001457 |
| has_multiplies_test.test | RUN | 0.359850 | 1.282268 | 2.973591 | 0.001907 | 0.001692 | 0.001602 |
| has_multiplies_assign_test.test | RUN | 0.354559 | 1.294550 | 2.957038 | 0.001850 | 0.002096 | 0.001944 |
| has_modulus_test.test | RUN | 0.348725 | 1.246061 | 2.946523 | 0.002022 | 0.001822 | 0.001963 |
| has_modulus_assign_test.test | RUN | 0.363308 | 1.224719 | 3.006851 | 0.001740 | 0.002039 | 0.001906 |
| has_minus_test.test | RUN | 0.357730 | 1.319034 | 3.020939 | 0.001722 | 0.002152 | 0.001644 |
| has_minus_assign_test.test | RUN | 0.366103 | 1.335280 | 2.997161 | 0.001996 | 0.002016 | 0.001646 |
| has_logical_or_test.test | RUN | 0.356299 | 1.319555 | 3.007945 | 0.001914 | 0.001785 | 0.001897 |
| has_logical_not_test.test | RUN | 0.351114 | 1.289958 | 2.909981 | 0.001847 | 0.001778 | 0.001855 |
| has_logical_and_test.test | RUN | 0.358868 | 1.289228 | 2.988018 | 0.001632 | 0.002078 | 0.001803 |
| has_less_test.test | RUN | 0.363416 | 1.815208 | 2.986849 | 0.001864 | 0.002148 | 0.001832 |
| has_less_equal_test.test | RUN | 0.360432 | 1.861610 | 3.006679 | 0.001868 | 0.001930 | 0.002102 |
| has_left_shift_test.test | RUN | 0.394128 | 1.612868 | 3.681646 | 0.002000 | 0.002076 | 0.002104 |
| has_left_shift_assign_test.test | RUN | 0.355433 | 1.328920 | 2.938930 | 0.001733 | 0.001817 | 0.001736 |
| has_greater_test.test | RUN | 0.353083 | 1.848682 | 2.943361 | 0.002021 | 0.001840 | 0.001919 |
| has_greater_equal_test.test | RUN | 0.367563 | 1.771815 | 3.010923 | 0.001858 | 0.001909 | 0.001910 |
| has_equal_to_test.test | RUN | 0.344668 | 1.799659 | 3.000819 | 0.001848 | 0.002092 | 0.001651 |
| has_divides_test.test | RUN | 0.363067 | 1.270069 | 3.001394 | 0.001658 | 0.001784 | 0.002116 |
| has_divides_assign_test.test | RUN | 0.352234 | 1.289556 | 3.019602 | 0.001852 | 0.001865 | 0.002146 |
| has_dereference_test.test | RUN | 0.341500 | 1.301206 | 2.908190 | 0.002123 | 0.001876 | 0.001940 |
| has_complement_test.test | RUN | 0.344936 | 1.846751 | 2.942272 | 0.001805 | 0.001866 | 0.002028 |
| has_bit_xor_test.test | RUN | 0.345881 | 1.282848 | 2.974890 | 0.001749 | 0.002231 | 0.002078 |
| has_bit_xor_assign_test.test | RUN | 0.349932 | 1.240064 | 3.015615 | 0.001962 | 0.002116 | 0.002174 |
| has_bit_or_test.test | RUN | 0.358811 | 1.330201 | 2.944622 | 0.002045 | 0.002040 | 0.002147 |
| has_bit_or_assign_test.test | RUN | 0.344774 | 1.275874 | 3.034805 | 0.001880 | 0.002134 | 0.002063 |
| has_bit_and_test.test | RUN | 0.356220 | 1.295256 | 3.003144 | 0.001693 | 0.001880 | 0.002020 |
| has_bit_and_assign_test.test | RUN | 0.350352 | 1.290060 | 2.996606 | 0.002054 | 0.002182 | 0.002094 |
| has_binary_classes9_test.test | RUN | 0.387981 | 1.500331 | 3.329978 | 0.002016 | 0.002058 | 0.002058 |
| has_binary_classes8_test.test | RUN | 0.377186 | 1.497483 | 3.282136 | 0.001771 | 0.002004 | 0.001725 |
| has_binary_classes7_test.test | RUN | 0.385661 | 1.530888 | 3.241896 | 0.001726 | 0.002008 | 0.002022 |
| has_binary_classes6_test.test | RUN | 0.374166 | 1.492362 | 3.290256 | 0.001919 | 0.002048 | 0.002014 |
| has_binary_classes5_test.test | RUN | 0.380259 | 1.452524 | 3.280632 | 0.001897 | 0.001962 | 0.001995 |
| has_binary_classes4_test.test | RUN | 0.370827 | 1.525895 | 3.281802 | 0.001861 | 0.002012 | 0.001839 |
| has_binary_classes3_test.test | RUN | 0.382685 | 1.488608 | 3.257144 | 0.001657 | 0.002107 | 0.002038 |
| has_binary_classes2_test.test | RUN | 0.389783 | 1.546734 | 3.299572 | 0.001896 | 0.001930 | 0.001949 |
| has_binary_classes1_test.test | RUN | 0.375359 | 1.479822 | 3.293763 | 0.001934 | 0.001878 | 0.001957 |
| has_binary_classes0_test.test | RUN | 0.378772 | 1.550938 | 3.196033 | 0.001751 | 0.001686 | 0.001670 |
| function_traits_test.test | RUN | 0.172598 | 0.417703 | 0.732358 | 0.001742 | 0.001578 | 0.001916 |
| floating_point_promotion_test.test | RUN | 0.153737 | 0.386943 | 0.679499 | 0.001892 | 0.001857 | 0.001862 |
| extent_test.test | RUN | 0.158980 | 0.404680 | 0.722986 | 0.001914 | 0.001969 | 0.002061 |
| enable_if_test.test | RUN | 0.151757 | 0.347447 | 0.494402 | 0.002002 | 0.001894 | 0.002000 |
| disjunction_test.test | RUN | 0.157992 | 0.344894 | 0.533314 | 0.001713 | 0.002146 | 0.001972 |
| detected_test.test | RUN | 0.145038 | 0.325801 | 0.508515 | 0.001833 | 0.002058 | 0.001596 |
| detected_or_test.test | RUN | 0.158442 | 0.345573 | 0.555005 | 0.001902 | 0.001735 | 0.001962 |
| decay_test.test | RUN | 0.451936 | 1.479421 | 3.562416 | 0.002006 | 0.001874 | 0.001469 |
| cxx14_aliases_test.test | RUN | 0.249161 | 0.510112 | 0.881269 | 0.001823 | 0.002113 | 0.001832 |
| copy_reference_test.test | RUN | 0.155233 | 0.353240 | 0.594286 | 0.001736 | 0.001824 | 0.001726 |
| copy_cv_test.test | RUN | 0.165735 | 0.368187 | 0.663676 | 0.001772 | 0.001745 | 0.002120 |
| copy_cv_ref_test.test | RUN | 0.236372 | 0.642541 | 1.410661 | 0.001797 | 0.002022 | 0.001977 |
| conjunction_test.test | RUN | 0.155401 | 0.358100 | 0.589612 | 0.001644 | 0.001751 | 0.001933 |
| conditional_test.test | RUN | 0.147817 | 0.341824 | 0.578965 | 0.001719 | 0.002031 | 0.002009 |
| common_type_test.test | RUN | 0.210911 | 0.548238 | 1.106833 | 0.001830 | 0.001932 | 0.001956 |
| common_type_sfinae_test.test | RUN | 0.152943 | 0.343127 | 0.542307 | 0.001790 | 0.001797 | 0.001934 |
| common_type_sfinae2_test.test | RUN | 0.158392 | 0.338596 | 0.600339 | 0.001862 | 0.001890 | 0.001660 |
| common_type_6_test.test | RUN | 0.158384 | 0.359693 | 0.572839 | 0.001782 | 0.002068 | 0.002027 |
| common_type_5_test.test | RUN | 0.157703 | 0.347490 | 0.574506 | 0.001951 | 0.002106 | 0.002038 |
| common_type_4_test.test | RUN | 0.174432 | 0.385382 | 0.715153 | 0.001876 | 0.001853 | 0.001766 |
| common_type_3_test.test | RUN | 0.153791 | 0.336806 | 0.540858 | 0.001824 | 0.001825 | 0.001658 |
| common_type_2_test.test | RUN | 0.211046 | 0.542095 | 1.084257 | 0.001808 | 0.002230 | 0.001647 |
| alignment_of_test.test | RUN | 0.166316 | 0.426305 | 0.734271 | 0.001821 | 0.001887 | 0.001774 |
| alignment_of_a2_test.test | RUN | 0.165968 | 0.416086 | 0.721599 | 0.001990 | 0.001685 | 0.002004 |
| aligned_storage_test.test | RUN | 0.166660 | 0.419639 | 0.662029 | 0.001768 | 0.001974 | 0.002066 |
| aligned_storage_empy_test.test | RUN | 0.186075 | 0.468386 | 0.870854 | 0.001843 | 0.001948 | 0.001972 |
| aligned_storage_a2_test.test | RUN | 0.159843 | 0.398613 | 0.624476 | 0.001751 | 0.002320 | 0.002264 |
| add_volatile_test.test | RUN | 0.404530 | 1.266281 | 3.276263 | 0.001851 | 0.001858 | 0.002060 |
| add_rvalue_reference_test.test | RUN | 0.456627 | 1.412402 | 3.897421 | 0.001711 | 0.001719 | 0.001921 |
| add_reference_test.test | RUN | 0.437709 | 1.415832 | 3.791410 | 0.001894 | 0.002080 | 0.001918 |
| add_pointer_test.test | RUN | 0.273036 | 0.775022 | 1.930282 | 0.001702 | 0.002001 | 0.001887 |
| add_lvalue_reference_test.test | RUN | 0.455795 | 1.453827 | 3.740633 | 0.001820 | 0.001771 | 0.001632 |
| add_cv_test.test | RUN | 0.424052 | 1.288768 | 3.464072 | 0.001736 | 0.001719 | 0.001565 |
| add_const_test.test | RUN | 0.424327 | 1.287560 | 3.519083 | 0.001721 | 0.001905 | 0.001766 |
| is_virtual_base_of_fail.test | COMPILE_FAIL | 0.149280 | 0.322605 | 0.517282 | — | — | — |
| is_stateless_fail.test | COMPILE_FAIL | 0.145111 | 0.331401 | 0.556060 | — | — | — |
| is_polymorphic_fail.test | COMPILE_FAIL | 0.141342 | 0.309789 | 0.524127 | — | — | — |
| is_nothrow_move_constructible_fail.test | COMPILE_FAIL | 0.141915 | 0.317409 | 0.538708 | — | — | — |
| is_nothrow_move_assignable_fail.test | COMPILE_FAIL | 0.141971 | 0.312275 | 0.515313 | — | — | — |
| is_list_constructible_fail.test | COMPILE_FAIL | 0.142525 | 0.312208 | 0.512470 | — | — | — |
| is_empty_fail.test | COMPILE_FAIL | 0.142516 | 0.319330 | 0.517338 | — | — | — |
| is_destructible_fail.test | COMPILE_FAIL | 0.141113 | 0.310065 | 0.479735 | — | — | — |
| is_default_constructible_fail.test | COMPILE_FAIL | 0.142166 | 0.309034 | 0.507433 | — | — | — |
| is_copy_constructible_fail.test | COMPILE_FAIL | 0.143668 | 0.313802 | 0.498912 | — | — | — |
| is_copy_assignable_fail.test | COMPILE_FAIL | 0.143654 | 0.320718 | 0.499907 | — | — | — |
| is_convertible_fail.test | COMPILE_FAIL | 0.138322 | 0.312245 | 0.510725 | — | — | — |
| is_convertible2_fail.test | COMPILE_FAIL | 0.143711 | 0.312646 | 0.502725 | — | — | — |
| is_constructible_fail.test | COMPILE_FAIL | 0.142398 | 0.313586 | 0.496962 | — | — | — |
| is_base_of_fail.test | COMPILE_FAIL | 0.143129 | 0.317565 | 0.501259 | — | — | — |
| is_assignable_fail.test | COMPILE_FAIL | 0.142664 | 0.311096 | 0.498153 | — | — | — |
| has_nothrow_destruct_fail.test | COMPILE_FAIL | 0.144427 | 0.312826 | 0.507774 | — | — | — |
| has_nothrow_copy_fail.test | COMPILE_FAIL | 0.142624 | 0.317645 | 0.512100 | — | — | — |
| has_nothrow_cons_fail.test | COMPILE_FAIL | 0.145380 | 0.325681 | 0.508217 | — | — | — |
| has_nothrow_assign_fail.test | COMPILE_FAIL | 0.145419 | 0.319923 | 0.497245 | — | — | — |
| common_type_fail.test | COMPILE_FAIL | 0.144590 | 0.319356 | 0.518294 | — | — | — |
| common_type2_fail.test | COMPILE_FAIL | 0.144423 | 0.319312 | 0.503628 | — | — | — |
| has_nothrow_assign_test_no_intrinsics.test | RUN | 0.231757 | 0.708812 | 1.442340 | 0.001924 | 0.001876 | 0.002160 |
| has_nothrow_constr_test_no_intrinsics.test | RUN | 0.223129 | 0.671799 | 1.437030 | 0.001490 | 0.001784 | 0.001860 |
| has_nothrow_copy_test_no_intrinsics.test | RUN | 0.231786 | 0.679522 | 1.405806 | 0.001390 | 0.001804 | 0.001446 |
| is_nothrow_move_assignable_test_no_intrinsics.test | RUN | 0.232830 | 0.706367 | 1.407557 | 0.001327 | 0.001407 | 0.001416 |
| is_nothrow_move_constructible_test_no_intrinsics.test | RUN | 0.126856 | 0.429841 | 0.880657 | 0.001411 | 0.001495 | 0.001547 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.001×, 0.998× | 1.005× |
| clang | 1.033× | 1.033×, 1.033× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| add_const_test.test | 10 | 0.001445s | 0.001446s | 0.001431s | byte equality observed |
| add_cv_test.test | 10 | 0.001447s | 0.001459s | 0.001435s | byte equality observed |
| add_lvalue_reference_test.test | 10 | 0.001459s | 0.001428s | 0.001457s | byte equality observed |
| add_pointer_test.test | 10 | 0.001427s | 0.001391s | 0.001419s | byte equality observed |
| add_reference_test.test | 10 | 0.001434s | 0.001429s | 0.001425s | byte equality observed |
| add_rvalue_reference_test.test | 10 | 0.001417s | 0.001423s | 0.001448s | byte equality observed |
| add_volatile_test.test | 10 | 0.001437s | 0.001422s | 0.001444s | byte equality observed |
| aligned_storage_a2_test.test | 10 | 0.001560s | 0.001530s | 0.001620s | byte equality observed |
| aligned_storage_empy_test.test | 10 | 0.001421s | 0.001433s | 0.001421s | byte equality observed |
| aligned_storage_test.test | 10 | 0.001562s | 0.001580s | 0.001594s | byte equality observed |
| alignment_of_a2_test.test | 10 | 0.001420s | 0.001435s | 0.001422s | byte equality observed |
| alignment_of_test.test | 10 | 0.001422s | 0.001428s | 0.001448s | byte equality observed |
| common_type_2_test.test | 10 | 0.001426s | 0.001414s | 0.001447s | byte equality observed |
| common_type_3_test.test | 10 | 0.001413s | 0.001420s | 0.001426s | byte equality observed |
| common_type_4_test.test | 10 | 0.001420s | 0.001437s | 0.001459s | byte equality observed |
| common_type_5_test.test | 10 | 0.001415s | 0.001444s | 0.001421s | byte equality observed |
| common_type_6_test.test | 10 | 0.001417s | 0.001401s | 0.001432s | byte equality observed |
| common_type_sfinae2_test.test | 10 | 0.001437s | 0.001434s | 0.001433s | byte equality observed |
| common_type_sfinae_test.test | 10 | 0.001405s | 0.001413s | 0.001413s | byte equality observed |
| common_type_test.test | 10 | 0.001418s | 0.001392s | 0.001433s | byte equality observed |
| conditional_test.test | 10 | 0.001413s | 0.001413s | 0.001392s | byte equality observed |
| conjunction_test.test | 10 | 0.001424s | 0.001414s | 0.001416s | byte equality observed |
| copy_cv_ref_test.test | 10 | 0.001411s | 0.001386s | 0.001445s | byte equality observed |
| copy_cv_test.test | 10 | 0.001410s | 0.001421s | 0.001421s | byte equality observed |
| copy_reference_test.test | 9 | 0.001416s | 0.001406s | 0.001421s | byte equality observed |
| cxx14_aliases_test.test | 10 | 0.001432s | 0.001425s | 0.001435s | byte equality observed |
| decay_test.test | 10 | 0.001445s | 0.001406s | 0.001423s | byte equality observed |
| detected_or_test.test | 10 | 0.001430s | 0.001429s | 0.001453s | byte equality observed |
| detected_test.test | 10 | 0.001412s | 0.001402s | 0.001432s | byte equality observed |
| disjunction_test.test | 10 | 0.001432s | 0.001388s | 0.001424s | byte equality observed |
| enable_if_test.test | 10 | 0.001409s | 0.001419s | 0.001406s | byte equality observed |
| extent_test.test | 10 | 0.001405s | 0.001401s | 0.001414s | byte equality observed |
| floating_point_promotion_test.test | 10 | 0.001390s | 0.001380s | 0.001420s | byte equality observed |
| function_traits_test.test | 10 | 0.001405s | 0.001398s | 0.001444s | byte equality observed |
| has_binary_classes0_test.test | 10 | 0.001413s | 0.001395s | 0.001437s | byte equality observed |
| has_binary_classes1_test.test | 10 | 0.001394s | 0.001391s | 0.001454s | byte equality observed |
| has_binary_classes2_test.test | 10 | 0.001417s | 0.001392s | 0.001405s | byte equality observed |
| has_binary_classes3_test.test | 10 | 0.001431s | 0.001409s | 0.001438s | byte equality observed |
| has_binary_classes4_test.test | 10 | 0.001436s | 0.001380s | 0.001438s | byte equality observed |
| has_binary_classes5_test.test | 10 | 0.001434s | 0.001397s | 0.001458s | byte equality observed |
| has_binary_classes6_test.test | 10 | 0.001424s | 0.001424s | 0.001423s | byte equality observed |
| has_binary_classes7_test.test | 10 | 0.001412s | 0.001420s | 0.001415s | byte equality observed |
| has_binary_classes8_test.test | 10 | 0.001417s | 0.001439s | 0.001430s | byte equality observed |
| has_binary_classes9_test.test | 10 | 0.001434s | 0.001399s | 0.001420s | byte equality observed |
| has_bit_and_assign_test.test | 10 | 0.001409s | 0.001391s | 0.001429s | byte equality observed |
| has_bit_and_test.test | 10 | 0.001429s | 0.001436s | 0.001396s | byte equality observed |
| has_bit_or_assign_test.test | 10 | 0.001411s | 0.001386s | 0.001451s | byte equality observed |
| has_bit_or_test.test | 10 | 0.001426s | 0.001386s | 0.001471s | byte equality observed |
| has_bit_xor_assign_test.test | 10 | 0.001395s | 0.001409s | 0.001415s | byte equality observed |
| has_bit_xor_test.test | 10 | 0.001397s | 0.001383s | 0.001415s | byte equality observed |
| has_complement_test.test | 10 | 0.001406s | 0.001422s | 0.001415s | byte equality observed |
| has_dereference_test.test | 10 | 0.001419s | 0.001381s | 0.001416s | byte equality observed |
| has_divides_assign_test.test | 10 | 0.001415s | 0.001411s | 0.001430s | byte equality observed |
| has_divides_test.test | 10 | 0.001424s | 0.001410s | 0.001420s | byte equality observed |
| has_equal_to_test.test | 10 | 0.001412s | 0.001405s | 0.001418s | byte equality observed |
| has_greater_equal_test.test | 10 | 0.001405s | 0.001411s | 0.001439s | byte equality observed |
| has_greater_test.test | 10 | 0.001409s | 0.001395s | 0.001444s | byte equality observed |
| has_left_shift_assign_test.test | 10 | 0.001413s | 0.001394s | 0.001404s | byte equality observed |
| has_left_shift_test.test | 10 | 0.001419s | 0.001391s | 0.001417s | byte equality observed |
| has_less_equal_test.test | 10 | 0.001394s | 0.001395s | 0.001409s | byte equality observed |
| has_less_test.test | 10 | 0.001412s | 0.001416s | 0.001412s | byte equality observed |
| has_logical_and_test.test | 10 | 0.001406s | 0.001428s | 0.001443s | byte equality observed |
| has_logical_not_test.test | 10 | 0.001410s | 0.001447s | 0.001455s | byte equality observed |
| has_logical_or_test.test | 10 | 0.001401s | 0.001446s | 0.001429s | byte equality observed |
| has_minus_assign_test.test | 10 | 0.001409s | 0.001423s | 0.001427s | byte equality observed |
| has_minus_test.test | 10 | 0.001416s | 0.001388s | 0.001413s | byte equality observed |
| has_modulus_assign_test.test | 10 | 0.001410s | 0.001425s | 0.001412s | byte equality observed |
| has_modulus_test.test | 10 | 0.001436s | 0.001429s | 0.001404s | byte equality observed |
| has_multiplies_assign_test.test | 10 | 0.001423s | 0.001425s | 0.001419s | byte equality observed |
| has_multiplies_test.test | 10 | 0.001409s | 0.001420s | 0.001396s | byte equality observed |
| has_negate_test.test | 10 | 0.001408s | 0.001428s | 0.001419s | byte equality observed |
| has_not_equal_to_test.test | 10 | 0.001402s | 0.001448s | 0.001425s | byte equality observed |
| has_nothrow_assign_test.test | 10 | 0.001403s | 0.001411s | 0.001410s | byte equality observed |
| has_nothrow_assign_test_no_intrinsics.test | 10 | 0.001420s | 0.001415s | 0.001448s | byte equality observed |
| has_nothrow_constr_test.test | 10 | 0.001426s | 0.001413s | 0.001423s | byte equality observed |
| has_nothrow_constr_test_no_intrinsics.test | 10 | 0.001413s | 0.001411s | 0.001432s | byte equality observed |
| has_nothrow_copy_test.test | 10 | 0.001409s | 0.001390s | 0.001435s | byte equality observed |
| has_nothrow_copy_test_no_intrinsics.test | 10 | 0.001407s | 0.001430s | 0.001422s | byte equality observed |
| has_nothrow_destructor_test.test | 10 | 0.001424s | 0.001399s | 0.001418s | byte equality observed |
| has_operator_new_test.test | 10 | 0.001409s | 0.001387s | 0.001439s | byte equality observed |
| has_plus_assign_test.test | 10 | 0.001419s | 0.001438s | 0.001407s | byte equality observed |
| has_plus_test.test | 10 | 0.001428s | 0.001399s | 0.001395s | byte equality observed |
| has_post_decrement_test.test | 10 | 0.001431s | 0.001410s | 0.001423s | byte equality observed |
| has_post_increment_test.test | 10 | 0.001412s | 0.001414s | 0.001441s | byte equality observed |
| has_postfix_classes0_test.test | 10 | 0.001412s | 0.001426s | 0.001408s | byte equality observed |
| has_postfix_classes1_test.test | 10 | 0.001402s | 0.001400s | 0.001422s | byte equality observed |
| has_postfix_classes2_test.test | 10 | 0.001429s | 0.001390s | 0.001424s | byte equality observed |
| has_postfix_classes3_test.test | 10 | 0.001396s | 0.001404s | 0.001404s | byte equality observed |
| has_pre_decrement_test.test | 10 | 0.001437s | 0.001411s | 0.001400s | byte equality observed |
| has_pre_increment_test.test | 10 | 0.001396s | 0.001418s | 0.001436s | byte equality observed |
| has_prefix_classes0_test.test | 10 | 0.001420s | 0.001421s | 0.001442s | byte equality observed |
| has_prefix_classes1_test.test | 10 | 0.001403s | 0.001393s | 0.001447s | byte equality observed |
| has_prefix_classes2_test.test | 10 | 0.001411s | 0.001406s | 0.001427s | byte equality observed |
| has_prefix_classes3_test.test | 10 | 0.001431s | 0.001436s | 0.001391s | byte equality observed |
| has_right_shift_assign_test.test | 10 | 0.001425s | 0.001402s | 0.001415s | byte equality observed |
| has_right_shift_test.test | 10 | 0.001390s | 0.001424s | 0.001434s | byte equality observed |
| has_trivial_assign_test.test | 10 | 0.001477s | 0.001477s | 0.001521s | byte equality observed |
| has_trivial_constr_test.test | 10 | 0.001487s | 0.001458s | 0.001539s | native test oracle; output varies |
| has_trivial_copy_test.test | 10 | 0.001493s | 0.001521s | 0.001527s | native test oracle; output varies |
| has_trivial_destructor_test.test | 10 | 0.001424s | 0.001443s | 0.001431s | byte equality observed |
| has_trivial_move_assign_test.test | 10 | 0.001409s | 0.001436s | 0.001442s | byte equality observed |
| has_trivial_move_constructor_test.test | 10 | 0.001436s | 0.001399s | 0.001409s | byte equality observed |
| has_unary_minus_test.test | 10 | 0.001415s | 0.001412s | 0.001395s | byte equality observed |
| has_unary_plus_test.test | 10 | 0.001418s | 0.001388s | 0.001406s | byte equality observed |
| has_virtual_destructor_test.test | 10 | 0.001429s | 0.001396s | 0.001440s | byte equality observed |
| integral_constant_test.test | 10 | 0.000643s | 0.000642s | 0.001426s | byte equality observed |
| is_abstract_test.test | 10 | 0.001426s | 0.001408s | 0.001422s | byte equality observed |
| is_arithmetic_test.test | 10 | 0.001420s | 0.001424s | 0.001419s | byte equality observed |
| is_array_test.test | 9 | 0.001426s | 0.001422s | 0.001395s | byte equality observed |
| is_assignable_test.test | 10 | 0.001406s | 0.001416s | 0.001375s | byte equality observed |
| is_base_and_derived_test.test | 10 | 0.001405s | 0.001414s | 0.001419s | byte equality observed |
| is_base_of_test.test | 9 | 0.001421s | 0.001412s | 0.001419s | byte equality observed |
| is_bounded_array_test.test | 10 | 0.001392s | 0.001395s | 0.001416s | byte equality observed |
| is_class_test.test | 10 | 0.001406s | 0.001350s | 0.001446s | byte equality observed |
| is_complete_test.test | 9 | 0.001405s | 0.001378s | 0.001403s | byte equality observed |
| is_complex_test.test | 10 | 0.001390s | 0.001394s | 0.001439s | byte equality observed |
| is_compound_test.test | 10 | 0.001413s | 0.001401s | 0.001423s | byte equality observed |
| is_const_test.test | 10 | 0.001427s | 0.001397s | 0.001421s | byte equality observed |
| is_constructible_test.test | 10 | 0.001427s | 0.001407s | 0.001417s | byte equality observed |
| is_convertible_test.test | 10 | 0.001401s | 0.001422s | 0.001412s | byte equality observed |
| is_copy_assignable_test.test | 10 | 0.001415s | 0.001396s | 0.001426s | byte equality observed |
| is_copy_constructible_test.test | 10 | 0.001403s | 0.001429s | 0.001434s | byte equality observed |
| is_default_constr_test.test | 10 | 0.001409s | 0.001400s | 0.001404s | byte equality observed |
| is_destructible_test.test | 10 | 0.001427s | 0.001412s | 0.001414s | byte equality observed |
| is_detected_exact_test.test | 10 | 0.001417s | 0.001420s | 0.001428s | byte equality observed |
| is_detected_test.test | 10 | 0.001417s | 0.001426s | 0.001443s | byte equality observed |
| is_empty_test.test | 10 | 0.001401s | 0.001404s | 0.001425s | byte equality observed |
| is_enum_test.test | 10 | 0.001413s | 0.001419s | 0.001431s | byte equality observed |
| is_final_test.test | 10 | 0.001417s | 0.001393s | 0.001432s | byte equality observed |
| is_float_test.test | 10 | 0.001405s | 0.001396s | 0.001400s | byte equality observed |
| is_floating_point_test.test | 10 | 0.001402s | 0.001414s | 0.001468s | byte equality observed |
| is_function_test.test | 10 | 0.001371s | 0.001413s | 0.001421s | byte equality observed |
| is_fundamental_test.test | 10 | 0.001399s | 0.001420s | 0.001402s | byte equality observed |
| is_integral_test.test | 10 | 0.001394s | 0.001410s | 0.001416s | byte equality observed |
| is_list_constructible_test.test | 10 | 0.001383s | 0.001415s | 0.001403s | byte equality observed |
| is_lvalue_reference_test.test | 10 | 0.001414s | 0.001406s | 0.001414s | byte equality observed |
| is_member_func_test.test | 10 | 0.001393s | 0.001381s | 0.001450s | byte equality observed |
| is_member_obj_test.test | 10 | 0.001407s | 0.001384s | 0.001405s | byte equality observed |
| is_member_pointer_test.test | 10 | 0.001413s | 0.001412s | 0.001414s | byte equality observed |
| is_noncopyable_test.test | 10 | 0.001408s | 0.001412s | 0.001431s | byte equality observed |
| is_nothrow_move_assignable_test.test | 10 | 0.001372s | 0.001394s | 0.001409s | byte equality observed |
| is_nothrow_move_assignable_test_no_intrinsics.test | 10 | 0.001386s | 0.001419s | 0.001435s | byte equality observed |
| is_nothrow_move_constructible_test.test | 10 | 0.001420s | 0.001404s | 0.001441s | byte equality observed |
| is_nothrow_move_constructible_test_no_intrinsics.test | 10 | 0.001403s | 0.001395s | 0.001428s | byte equality observed |
| is_nothrow_swappable_test.test | 10 | 0.001407s | 0.001416s | 0.001426s | byte equality observed |
| is_object_test.test | 10 | 0.001401s | 0.001433s | 0.001419s | byte equality observed |
| is_pod_test.test | 10 | 0.001420s | 0.001427s | 0.001398s | byte equality observed |
| is_pointer_test.test | 10 | 0.001387s | 0.001371s | 0.001436s | byte equality observed |
| is_polymorphic_test.test | 10 | 0.001389s | 0.001444s | 0.001447s | byte equality observed |
| is_reference_test.test | 10 | 0.001394s | 0.001390s | 0.001417s | byte equality observed |
| is_rvalue_reference_test.test | 10 | 0.001402s | 0.001432s | 0.001448s | byte equality observed |
| is_same_test.test | 9 | 0.001389s | 0.001403s | 0.001431s | byte equality observed |
| is_scalar_test.test | 10 | 0.001421s | 0.001428s | 0.001463s | byte equality observed |
| is_scoped_enum_test.test | 10 | 0.001420s | 0.001404s | 0.001433s | byte equality observed |
| is_signed_test.test | 10 | 0.001386s | 0.001427s | 0.001427s | byte equality observed |
| is_stateless_test.test | 10 | 0.001423s | 0.001400s | 0.001431s | byte equality observed |
| is_swappable_test.test | 10 | 0.001394s | 0.001413s | 0.001408s | byte equality observed |
| is_trivially_copyable_test.test | 10 | 0.001439s | 0.001424s | 0.001471s | byte equality observed |
| is_unbounded_array_test.test | 10 | 0.001398s | 0.001393s | 0.001424s | byte equality observed |
| is_union_test.test | 10 | 0.001406s | 0.001386s | 0.001451s | byte equality observed |
| is_unscoped_enum_test.test | 10 | 0.001404s | 0.001419s | 0.001425s | byte equality observed |
| is_unsigned_test.test | 10 | 0.001397s | 0.001410s | 0.001440s | byte equality observed |
| is_virtual_base_of_test.test | 10 | 0.001431s | 0.001408s | 0.001426s | byte equality observed |
| is_void_test.test | 9 | 0.001384s | 0.001435s | 0.001406s | byte equality observed |
| is_volatile_test.test | 10 | 0.001433s | 0.001415s | 0.001441s | byte equality observed |
| make_signed_test.test | 10 | 0.001408s | 0.001403s | 0.001430s | byte equality observed |
| make_unsigned_test.test | 10 | 0.001437s | 0.001410s | 0.001437s | byte equality observed |
| make_void_test.test | 10 | 0.001427s | 0.001387s | 0.001438s | byte equality observed |
| mpl_interop_test1.test | 10 | 0.000659s | 0.000662s | 0.001407s | byte equality observed |
| mpl_interop_test2.test | 10 | 0.000655s | 0.000662s | 0.001470s | byte equality observed |
| mpl_interop_test3.test | 10 | 0.000659s | 0.000658s | 0.001434s | byte equality observed |
| negation_test.test | 10 | 0.001455s | 0.001461s | 0.001400s | byte equality observed |
| promote_basic_test.test | 10 | 0.000661s | 0.000663s | 0.001446s | byte equality observed |
| promote_enum_msvc_bug_test.test | 10 | 0.000663s | 0.000659s | 0.001457s | byte equality observed |
| promote_enum_test.test | 10 | 0.000649s | 0.000674s | 0.001405s | byte equality observed |
| promote_mpl_test.test | 10 | 0.000662s | 0.000656s | 0.001426s | byte equality observed |
| rank_test.test | 10 | 0.001437s | 0.001397s | 0.001403s | byte equality observed |
| remove_all_extents_test.test | 10 | 0.001415s | 0.001435s | 0.001392s | byte equality observed |
| remove_bounds_test.test | 10 | 0.001423s | 0.001425s | 0.001422s | byte equality observed |
| remove_const_test.test | 9 | 0.001423s | 0.001403s | 0.001501s | byte equality observed |
| remove_cv_ref_test.test | 10 | 0.001421s | 0.001363s | 0.001455s | byte equality observed |
| remove_cv_test.test | 10 | 0.001416s | 0.001382s | 0.001434s | byte equality observed |
| remove_extent_test.test | 10 | 0.001436s | 0.001421s | 0.001454s | byte equality observed |
| remove_pointer_test.test | 10 | 0.001394s | 0.001410s | 0.001473s | byte equality observed |
| remove_reference_test.test | 10 | 0.001435s | 0.001412s | 0.001427s | byte equality observed |
| remove_volatile_test.test | 10 | 0.001410s | 0.001376s | 0.001421s | byte equality observed |
| tricky_abstract_type_test.test | 10 | 0.001402s | 0.001370s | 0.001428s | byte equality observed |
| tricky_add_pointer_test.test | 10 | 0.001420s | 0.001416s | 0.001449s | byte equality observed |
| tricky_function_type_test.test | 10 | 0.001405s | 0.001417s | 0.001432s | byte equality observed |
| tricky_incomplete_type_test.test | 10 | 0.001406s | 0.001420s | 0.001425s | byte equality observed |
| tricky_is_enum_test.test | 10 | 0.001417s | 0.001422s | 0.001419s | byte equality observed |
| tricky_partial_spec_test.test | 10 | 0.001422s | 0.001429s | 0.001432s | byte equality observed |
| tricky_rvalue_test.test | 10 | 0.001397s | 0.001434s | 0.001397s | byte equality observed |
| type_identity_test.test | 10 | 0.001445s | 0.001434s | 0.001414s | byte equality observed |
| type_traits_test.test | 10 | 0.000644s | 0.000645s | 0.001440s | byte equality observed |
| type_with_alignment_test.test | 10 | 0.001582s | 0.001569s | 0.001567s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
