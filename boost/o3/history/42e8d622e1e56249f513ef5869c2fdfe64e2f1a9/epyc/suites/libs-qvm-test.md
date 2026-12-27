# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.338885 | 0.867729 | 1.220290 | 0.002409 | 0.002518 | 0.002673 |
| mat_traits_array_test.test | RUN | 0.271536 | 0.891266 | 0.927081 | 0.001526 | 0.001642 | 0.001840 |
| mat_traits_std_array_test.test | RUN | 0.272128 | 0.684800 | 1.002421 | 0.001800 | 0.001808 | 0.001636 |
| vec_traits_array_test.test | RUN | 0.235091 | 0.671294 | 0.802906 | 0.001714 | 0.002004 | 0.001683 |
| vec_traits_gnuc_test.test | RUN | 0.438942 | 0.863528 | 1.624108 | 0.001698 | 0.001813 | 0.002106 |
| vec_traits_std_array_test.test | RUN | 0.235799 | 0.537418 | 0.775193 | 0.001920 | 0.001896 | 0.002144 |
| quat_traits_array_test.test | RUN | 0.232790 | 0.701122 | 0.819973 | 0.001827 | 0.001924 | 0.001932 |
| quat_traits_std_array_test.test | RUN | 0.231415 | 0.541900 | 0.785474 | 0.001686 | 0.001764 | 0.002042 |
| access_m_test.test | RUN | 0.368899 | 1.318268 | 1.776731 | 0.002006 | 0.002099 | 0.001928 |
| access_m_fail1.test | COMPILE_FAIL | 0.037933 | 0.059191 | 0.127600 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.037151 | 0.062592 | 0.132290 | — | — | — |
| access_q_test.test | RUN | 0.309086 | 0.652643 | 1.030740 | 0.001951 | 0.001973 | 0.002080 |
| access_q_fail.test | COMPILE_FAIL | 0.028184 | 0.043663 | 0.098868 | — | — | — |
| access_v_test.test | RUN | 0.306944 | 0.689220 | 1.058179 | 0.001762 | 0.001978 | 0.001964 |
| access_v_fail1.test | COMPILE_FAIL | 0.024579 | 0.043952 | 0.089865 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.023603 | 0.043841 | 0.077794 | — | — | — |
| assign_test.test | RUN | 0.466069 | 1.096978 | 1.805660 | 0.001720 | 0.002054 | 0.002018 |
| to_string_test.test | RUN | 0.546972 | 1.737528 | 10.167511 | 0.001608 | 0.001858 | 0.001789 |
| cmp_vv_test.test | RUN | 0.383658 | 0.874660 | 1.264178 | 0.001792 | 0.002036 | 0.002066 |
| cross_test.test | RUN | 0.380355 | 0.835599 | 1.334845 | 0.001804 | 0.001895 | 0.002023 |
| div_eq_vs_test.test | RUN | 0.364161 | 0.726031 | 1.219392 | 0.001818 | 0.001626 | 0.002170 |
| div_vs_test.test | RUN | 0.378020 | 0.920560 | 1.256644 | 0.001865 | 0.001781 | 0.001850 |
| dot_vv_test.test | RUN | 0.359054 | 0.845930 | 1.228306 | 0.001872 | 0.001760 | 0.002114 |
| eq_vv_test.test | RUN | 0.394259 | 0.909926 | 1.354050 | 0.001556 | 0.001714 | 0.002111 |
| mag_v_test.test | RUN | 0.346303 | 0.772711 | 1.145643 | 0.002062 | 0.001864 | 0.001867 |
| mag_sqr_v_test.test | RUN | 0.351150 | 0.761422 | 1.207793 | 0.002134 | 0.001968 | 0.002080 |
| minus_v_test.test | RUN | 0.359812 | 0.880007 | 1.292729 | 0.001806 | 0.001863 | 0.001741 |
| minus_eq_vv_test.test | RUN | 0.359567 | 0.851136 | 1.185215 | 0.001714 | 0.002148 | 0.001842 |
| minus_vv_test.test | RUN | 0.380651 | 0.917001 | 1.340708 | 0.001883 | 0.001924 | 0.002083 |
| mul_eq_vs_test.test | RUN | 0.359833 | 0.732539 | 1.240488 | 0.001956 | 0.001858 | 0.002125 |
| mul_vs_test.test | RUN | 0.369278 | 0.916447 | 1.273272 | 0.001802 | 0.002048 | 0.001852 |
| mul_sv_test.test | RUN | 0.367542 | 0.940911 | 1.316559 | 0.001600 | 0.002070 | 0.002132 |
| mul_vm_test.test | RUN | 0.500633 | 1.642123 | 2.065600 | 0.001668 | 0.001898 | 0.002185 |
| normalize_v_test.test | RUN | 0.373239 | 1.119487 | 1.242941 | 0.001580 | 0.001812 | 0.001820 |
| plus_eq_vv_test.test | RUN | 0.340938 | 0.870224 | 1.306000 | 0.001852 | 0.001889 | 0.002026 |
| plus_vv_test.test | RUN | 0.350536 | 0.902997 | 1.248659 | 0.001556 | 0.002110 | 0.001908 |
| scalar_cast_v_test.test | RUN | 0.334826 | 0.693503 | 1.130328 | 0.001720 | 0.001937 | 0.001653 |
| vec_index_test.test | RUN | 0.300499 | 0.709019 | 1.011713 | 0.002042 | 0.001736 | 0.002088 |
| vec_register_test.test | RUN | 0.199182 | 0.615228 | 0.751553 | 0.001971 | 0.001673 | 0.001698 |
| cmp_mm_test.test | RUN | 0.580938 | 2.001234 | 2.606911 | 0.002148 | 0.001806 | 0.001936 |
| determinant_test.test | RUN | 0.413466 | 1.031393 | 1.501277 | 0.001966 | 0.001944 | 0.002019 |
| div_eq_ms_test.test | RUN | 0.418863 | 0.974719 | 1.635137 | 0.001851 | 0.001946 | 0.001844 |
| div_ms_test.test | RUN | 0.468869 | 1.506254 | 2.042611 | 0.001879 | 0.002065 | 0.002161 |
| eq_mm_test.test | RUN | 0.567013 | 1.856524 | 2.446052 | 0.002014 | 0.001851 | 0.001933 |
| minus_m_test.test | RUN | 0.486094 | 1.472944 | 1.840308 | 0.001768 | 0.002042 | 0.002114 |
| minus_eq_mm_test.test | RUN | 0.458156 | 1.359478 | 1.746661 | 0.001815 | 0.001851 | 0.002118 |
| minus_mm_test.test | RUN | 0.493020 | 1.766531 | 2.119000 | 0.001797 | 0.001978 | 0.002034 |
| mul_eq_mm_test.test | RUN | 0.426013 | 1.284902 | 1.588409 | 0.002052 | 0.001776 | 0.002089 |
| mul_eq_ms_test.test | RUN | 0.421506 | 0.958996 | 1.662402 | 0.001901 | 0.001807 | 0.002077 |
| mul_mm_test.test | RUN | 0.600678 | 2.876449 | 2.564048 | 0.001800 | 0.001893 | 0.002209 |
| mul_ms_test.test | RUN | 0.496785 | 1.491887 | 2.005818 | 0.001821 | 0.002076 | 0.001872 |
| mul_sm_test.test | RUN | 0.491772 | 1.485716 | 2.088973 | 0.001930 | 0.002036 | 0.002098 |
| mul_mv_test.test | RUN | 0.509449 | 1.630523 | 2.093579 | 0.001892 | 0.001974 | 0.002125 |
| inverse_m_test.test | RUN | 0.634758 | 2.886554 | 2.784395 | 0.002208 | 0.001966 | 0.002117 |
| plus_eq_mm_test.test | RUN | 0.450326 | 1.396655 | 1.779340 | 0.001897 | 0.001991 | 0.001924 |
| plus_mm_test.test | RUN | 0.496716 | 1.718313 | 2.099628 | 0.002100 | 0.001942 | 0.001931 |
| scalar_cast_m_test.test | RUN | 0.383969 | 0.802024 | 1.327114 | 0.001879 | 0.002014 | 0.001706 |
| mat_index_test.test | RUN | 0.317015 | 0.750278 | 1.071470 | 0.001925 | 0.002026 | 0.001852 |
| cmp_qq_test.test | RUN | 0.341673 | 0.723456 | 1.113561 | 0.001978 | 0.001834 | 0.002140 |
| conjugate_test.test | RUN | 0.339205 | 0.717499 | 1.120588 | 0.001990 | 0.002240 | 0.001954 |
| normalize_q_test.test | RUN | 0.347856 | 0.788185 | 1.169852 | 0.001885 | 0.001816 | 0.002130 |
| div_eq_qs_test.test | RUN | 0.347674 | 0.703528 | 1.148028 | 0.001803 | 0.001784 | 0.002068 |
| div_qs_test.test | RUN | 0.355113 | 0.744392 | 1.137923 | 0.001796 | 0.001822 | 0.002054 |
| dot_qq_test.test | RUN | 0.346288 | 0.702149 | 1.172438 | 0.001744 | 0.002032 | 0.001911 |
| eq_qq_test.test | RUN | 0.349074 | 0.738661 | 1.174234 | 0.001872 | 0.002078 | 0.002012 |
| inverse_q_test.test | RUN | 0.416221 | 0.973680 | 1.426159 | 0.001882 | 0.001886 | 0.002066 |
| mag_q_test.test | RUN | 0.352326 | 0.737776 | 1.193877 | 0.001854 | 0.001900 | 0.001848 |
| mag_sqr_q_test.test | RUN | 0.341398 | 0.727691 | 1.197920 | 0.001906 | 0.002139 | 0.001746 |
| minus_q_test.test | RUN | 0.345260 | 0.721839 | 1.142580 | 0.002031 | 0.001986 | 0.002138 |
| minus_eq_qq_test.test | RUN | 0.341271 | 0.733708 | 1.139883 | 0.001922 | 0.001969 | 0.002212 |
| minus_qq_test.test | RUN | 0.342617 | 0.734404 | 1.217905 | 0.001919 | 0.001722 | 0.001808 |
| mul_eq_qs_test.test | RUN | 0.341831 | 0.702014 | 1.196572 | 0.001980 | 0.002108 | 0.001714 |
| mul_qs_test.test | RUN | 0.354590 | 0.734695 | 1.176962 | 0.002084 | 0.002110 | 0.002173 |
| mul_qv_test.test | RUN | 0.428817 | 1.007620 | 1.608831 | 0.001780 | 0.001885 | 0.002121 |
| mul_qq_test.test | RUN | 0.421576 | 0.999560 | 1.450959 | 0.002068 | 0.001784 | 0.001948 |
| mul_eq_qq_test.test | RUN | 0.399811 | 1.036393 | 1.469360 | 0.001806 | 0.001680 | 0.001800 |
| plus_eq_qq_test.test | RUN | 0.346976 | 0.728197 | 1.215873 | 0.001859 | 0.001898 | 0.002235 |
| plus_qq_test.test | RUN | 0.335485 | 0.742750 | 1.132019 | 0.001883 | 0.001923 | 0.002073 |
| scalar_cast_q_test.test | RUN | 0.350962 | 0.700654 | 1.200160 | 0.001525 | 0.001618 | 0.001898 |
| slerp_test.test | RUN | 0.365597 | 1.384409 | 1.361683 | 0.024980 | 0.019966 | 0.021253 |
| convert_to_test.test | RUN | 0.518076 | 1.274588 | 2.145478 | 0.001982 | 0.001767 | 0.002202 |
| rot_mat_test.test | RUN | 0.744387 | 5.736870 | 6.177911 | 0.066193 | 0.052770 | 0.049035 |
| rot_quat_test.test | RUN | 0.410056 | 1.186582 | 1.491740 | 0.001981 | 0.002072 | 0.002102 |
| rotx_mat_test.test | RUN | 0.466276 | 1.529898 | 1.941276 | 0.001856 | 0.002112 | 0.002164 |
| rotx_quat_test.test | RUN | 0.436335 | 1.020063 | 1.398226 | 0.001878 | 0.001984 | 0.002105 |
| roty_mat_test.test | RUN | 0.459918 | 1.551517 | 1.907647 | 0.001790 | 0.002076 | 0.002089 |
| roty_quat_test.test | RUN | 0.411819 | 0.994081 | 1.424127 | 0.002020 | 0.001950 | 0.002047 |
| rotz_mat_test.test | RUN | 0.455979 | 1.742628 | 1.821256 | 0.001941 | 0.002014 | 0.002148 |
| rotz_quat_test.test | RUN | 0.421895 | 0.999679 | 1.447467 | 0.002048 | 0.002014 | 0.001818 |
| zero_vec_test.test | RUN | 0.354374 | 0.851448 | 1.270629 | 0.002118 | 0.001677 | 0.001919 |
| zero_mat_test.test | RUN | 0.447719 | 1.390712 | 1.649743 | 0.001606 | 0.001677 | 0.002192 |
| zero_quat_test.test | RUN | 0.349163 | 0.717465 | 1.205545 | 0.002026 | 0.001936 | 0.002008 |
| identity_mat_test.test | RUN | 0.426433 | 1.054329 | 1.496069 | 0.002010 | 0.002174 | 0.002150 |
| identity_quat_test.test | RUN | 0.334207 | 0.690679 | 1.170419 | 0.002036 | 0.002146 | 0.002142 |
| col_test.test | RUN | 0.658764 | 2.197097 | 3.289563 | 0.001999 | 0.001974 | 0.002142 |
| col_mat_test.test | RUN | 0.446304 | 0.990279 | 1.564751 | 0.002024 | 0.002114 | 0.002161 |
| neg_col_test.test | RUN | 0.509911 | 1.437258 | 1.993639 | 0.002030 | 0.002184 | 0.002094 |
| neg_row_test.test | RUN | 0.485565 | 1.447267 | 1.991371 | 0.002029 | 0.001998 | 0.002172 |
| del_col_test.test | RUN | 0.507814 | 1.555071 | 1.990142 | 0.002080 | 0.002020 | 0.002140 |
| del_row_test.test | RUN | 0.514639 | 1.533407 | 1.997958 | 0.002083 | 0.002018 | 0.002152 |
| del_row_col_test.test | RUN | 0.702125 | 2.928691 | 3.949263 | 0.001990 | 0.002130 | 0.001792 |
| swap_cols_test.test | RUN | 0.840906 | 3.888461 | 4.614892 | 0.001820 | 0.002073 | 0.002286 |
| swap_rows_test.test | RUN | 0.866314 | 4.136630 | 4.604456 | 0.002024 | 0.001789 | 0.001994 |
| diag_test.test | RUN | 0.438841 | 1.054868 | 1.732084 | 0.001994 | 0.002038 | 0.002163 |
| diag_mat_test.test | RUN | 0.458496 | 1.005917 | 1.516427 | 0.001868 | 0.001869 | 0.001842 |
| row_test.test | RUN | 0.663351 | 2.197952 | 3.116167 | 0.001744 | 0.001882 | 0.001962 |
| row_mat_test.test | RUN | 0.437515 | 0.973225 | 1.607753 | 0.002046 | 0.001844 | 0.002018 |
| transpose_test.test | RUN | 0.512190 | 1.478726 | 1.993036 | 0.001862 | 0.002062 | 0.001959 |
| translation_test.test | RUN | 0.401310 | 0.955403 | 1.575554 | 0.001765 | 0.001819 | 0.001924 |
| translation_mat_test.test | RUN | 0.429075 | 1.001899 | 1.627558 | 0.001783 | 0.001767 | 0.001843 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.151337 | 0.276071 | 0.454357 | — | — | — |
| swizzle2_test2.test | RUN | 0.182802 | 0.411168 | 0.634039 | 0.001627 | 0.001856 | 0.001779 |
| swizzle2_test3.test | RUN | 0.187461 | 0.410549 | 0.634238 | 0.001683 | 0.001645 | 0.001594 |
| swizzle2_test4.test | RUN | 0.187765 | 0.397150 | 0.639056 | 0.001580 | 0.002115 | 0.001674 |
| swizzle2_test.test | RUN | 0.580459 | 1.175184 | 2.119906 | 0.002000 | 0.002104 | 0.002032 |
| swizzle3_test2.test | RUN | 0.206658 | 0.439988 | 0.717261 | 0.001631 | 0.002157 | 0.001938 |
| swizzle3_test3.test | RUN | 0.208423 | 0.439587 | 0.701727 | 0.001790 | 0.001615 | 0.002037 |
| swizzle3_test4.test | RUN | 0.205316 | 0.459401 | 0.733836 | 0.001644 | 0.001924 | 0.002021 |
| swizzle3_test.test | RUN | 0.587593 | 1.197956 | 2.181451 | 0.001835 | 0.001762 | 0.002100 |
| swizzle4_test2.test | RUN | 0.347824 | 0.652241 | 1.260915 | 0.001927 | 0.002016 | 0.001768 |
| swizzle4_test3.test | RUN | 0.345997 | 0.644250 | 1.276911 | 0.001733 | 0.001859 | 0.001738 |
| swizzle4_test4.test | RUN | 0.359805 | 0.663862 | 1.208129 | 0.001834 | 0.002027 | 0.001950 |
| swizzle4_test.test | RUN | 0.594977 | 1.304987 | 2.231902 | 0.001962 | 0.002005 | 0.002111 |
| deduce_scalar_test.test | COMPILE | 0.030323 | 0.059715 | 0.109706 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.231978 | 0.476677 | 0.794095 | 0.001747 | 0.001718 | 0.001730 |
| deduce_scalar_mv_test.test | RUN | 0.267156 | 0.568506 | 0.926713 | 0.001796 | 0.001874 | 0.002170 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.024347 | 0.038415 | 0.067838 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.028346 | 0.055832 | 0.086630 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.026065 | 0.053009 | 0.085061 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.026073 | 0.051257 | 0.086132 | — | — | — |
| interop_test.test | RUN | 0.234167 | 0.709083 | 1.406776 | 0.000700 | 0.000961 | 0.001501 |
| transform_test.test | RUN | 0.519585 | 0.957356 | 1.899001 | 0.001553 | 0.001409 | 0.001585 |
| projection_test.test | RUN | 0.360519 | 0.790584 | 0.996536 | 0.001529 | 0.001390 | 0.001480 |
| scalar_traits_test.test | COMPILE | 0.027901 | 0.057003 | 0.093151 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.924× | 0.920×, 0.928× | 1.007× |
| clang | 0.949× | 0.948×, 0.949× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001186s | 0.001156s | 0.001163s | byte equality observed |
| access_q_test.test | 10 | 0.001228s | 0.001214s | 0.001158s | byte equality observed |
| access_v_test.test | 10 | 0.001205s | 0.001189s | 0.001170s | byte equality observed |
| assign_test.test | 10 | 0.001197s | 0.001191s | 0.001215s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001204s | 0.001239s | 0.001181s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001180s | 0.001233s | 0.001242s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001188s | 0.001238s | 0.001222s | byte equality observed |
| col_mat_test.test | 10 | 0.001207s | 0.001257s | 0.001186s | byte equality observed |
| col_test.test | 10 | 0.001207s | 0.001180s | 0.001232s | byte equality observed |
| conjugate_test.test | 10 | 0.001218s | 0.001151s | 0.001157s | byte equality observed |
| convert_to_test.test | 10 | 0.001202s | 0.001175s | 0.001146s | byte equality observed |
| cross_test.test | 10 | 0.001178s | 0.001196s | 0.001171s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001206s | 0.001196s | 0.001163s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001202s | 0.001188s | 0.001161s | byte equality observed |
| del_col_test.test | 10 | 0.001204s | 0.001206s | 0.001218s | byte equality observed |
| del_row_col_test.test | 10 | 0.001210s | 0.001187s | 0.001178s | byte equality observed |
| del_row_test.test | 10 | 0.001176s | 0.001202s | 0.001198s | byte equality observed |
| determinant_test.test | 10 | 0.001201s | 0.001264s | 0.001201s | byte equality observed |
| diag_mat_test.test | 10 | 0.001205s | 0.001201s | 0.001204s | byte equality observed |
| diag_test.test | 10 | 0.001206s | 0.001185s | 0.001166s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001179s | 0.001235s | 0.001239s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001234s | 0.001188s | 0.001244s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001169s | 0.001143s | 0.001235s | byte equality observed |
| div_ms_test.test | 10 | 0.001187s | 0.001205s | 0.001224s | byte equality observed |
| div_qs_test.test | 10 | 0.001218s | 0.001205s | 0.001279s | byte equality observed |
| div_vs_test.test | 10 | 0.001175s | 0.001172s | 0.001205s | byte equality observed |
| dot_qq_test.test | 10 | 0.001226s | 0.001217s | 0.001171s | byte equality observed |
| dot_vv_test.test | 10 | 0.001184s | 0.001195s | 0.001189s | byte equality observed |
| eq_mm_test.test | 10 | 0.001226s | 0.001223s | 0.001234s | byte equality observed |
| eq_qq_test.test | 10 | 0.001178s | 0.001241s | 0.001218s | byte equality observed |
| eq_vv_test.test | 10 | 0.001193s | 0.001220s | 0.001230s | byte equality observed |
| identity_mat_test.test | 10 | 0.001161s | 0.001208s | 0.001232s | byte equality observed |
| identity_quat_test.test | 10 | 0.001211s | 0.001188s | 0.001214s | byte equality observed |
| interop_test.test | 10 | 0.000570s | 0.000561s | 0.001156s | byte equality observed |
| inverse_m_test.test | 10 | 0.001250s | 0.001214s | 0.001248s | byte equality observed |
| inverse_q_test.test | 10 | 0.001238s | 0.001150s | 0.001185s | byte equality observed |
| mag_q_test.test | 10 | 0.001186s | 0.001183s | 0.001151s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001205s | 0.001191s | 0.001174s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001237s | 0.001186s | 0.001169s | byte equality observed |
| mag_v_test.test | 10 | 0.001172s | 0.001237s | 0.001223s | byte equality observed |
| mat_index_test.test | 10 | 0.001191s | 0.001172s | 0.001268s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001168s | 0.001175s | 0.001224s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001171s | 0.001184s | 0.001154s | byte equality observed |
| math_test.test | 9 | 0.001805s | 0.001739s | 0.001570s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001162s | 0.001170s | 0.001161s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001183s | 0.001221s | 0.001215s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001175s | 0.001208s | 0.001220s | byte equality observed |
| minus_m_test.test | 10 | 0.001199s | 0.001163s | 0.001218s | byte equality observed |
| minus_mm_test.test | 10 | 0.001201s | 0.001160s | 0.001258s | byte equality observed |
| minus_q_test.test | 10 | 0.001214s | 0.001199s | 0.001213s | byte equality observed |
| minus_qq_test.test | 10 | 0.001230s | 0.001174s | 0.001260s | byte equality observed |
| minus_v_test.test | 10 | 0.001195s | 0.001222s | 0.001202s | byte equality observed |
| minus_vv_test.test | 10 | 0.001179s | 0.001180s | 0.001271s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001205s | 0.001175s | 0.001228s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001196s | 0.001224s | 0.001187s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001184s | 0.001230s | 0.001215s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001215s | 0.001183s | 0.001239s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001189s | 0.001199s | 0.001199s | byte equality observed |
| mul_mm_test.test | 10 | 0.001232s | 0.001200s | 0.001200s | byte equality observed |
| mul_ms_test.test | 10 | 0.001214s | 0.001201s | 0.001198s | byte equality observed |
| mul_mv_test.test | 10 | 0.001223s | 0.001168s | 0.001210s | byte equality observed |
| mul_qq_test.test | 10 | 0.001203s | 0.001206s | 0.001206s | byte equality observed |
| mul_qs_test.test | 10 | 0.001192s | 0.001204s | 0.001235s | byte equality observed |
| mul_qv_test.test | 10 | 0.001202s | 0.001188s | 0.001213s | byte equality observed |
| mul_sm_test.test | 10 | 0.001223s | 0.001247s | 0.001213s | byte equality observed |
| mul_sv_test.test | 10 | 0.001203s | 0.001199s | 0.001168s | byte equality observed |
| mul_vm_test.test | 10 | 0.001172s | 0.001171s | 0.001218s | byte equality observed |
| mul_vs_test.test | 10 | 0.001178s | 0.001220s | 0.001192s | byte equality observed |
| neg_col_test.test | 10 | 0.001226s | 0.001192s | 0.001212s | byte equality observed |
| neg_row_test.test | 10 | 0.001175s | 0.001170s | 0.001212s | byte equality observed |
| normalize_q_test.test | 10 | 0.001218s | 0.001180s | 0.001216s | byte equality observed |
| normalize_v_test.test | 10 | 0.001194s | 0.001170s | 0.001195s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001207s | 0.001264s | 0.001231s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001200s | 0.001209s | 0.001187s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001170s | 0.001225s | 0.001175s | byte equality observed |
| plus_mm_test.test | 10 | 0.001208s | 0.001188s | 0.001155s | byte equality observed |
| plus_qq_test.test | 10 | 0.001184s | 0.001176s | 0.001242s | byte equality observed |
| plus_vv_test.test | 10 | 0.001207s | 0.001232s | 0.001218s | byte equality observed |
| projection_test.test | 10 | 0.001206s | 0.001192s | 0.001165s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001198s | 0.001157s | 0.001188s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001149s | 0.001161s | 0.001165s | byte equality observed |
| rot_mat_test.test | 1 | 0.046364s | 0.034117s | 0.034001s | byte equality observed |
| rot_quat_test.test | 10 | 0.001093s | 0.001092s | 0.001084s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001107s | 0.001124s | 0.001105s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001160s | 0.001214s | 0.001241s | byte equality observed |
| roty_mat_test.test | 10 | 0.001237s | 0.001242s | 0.001180s | byte equality observed |
| roty_quat_test.test | 10 | 0.001224s | 0.001223s | 0.001224s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001253s | 0.001190s | 0.001215s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001184s | 0.001158s | 0.001253s | byte equality observed |
| row_mat_test.test | 10 | 0.001181s | 0.001187s | 0.001220s | byte equality observed |
| row_test.test | 10 | 0.001207s | 0.001171s | 0.001205s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001209s | 0.001161s | 0.001187s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001189s | 0.001215s | 0.001196s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001141s | 0.001178s | 0.001183s | byte equality observed |
| slerp_test.test | 2 | 0.017208s | 0.013702s | 0.014333s | byte equality observed |
| swap_cols_test.test | 10 | 0.001098s | 0.001095s | 0.001088s | byte equality observed |
| swap_rows_test.test | 10 | 0.001092s | 0.001192s | 0.001146s | byte equality observed |
| swizzle2_test.test | 10 | 0.001198s | 0.001209s | 0.001210s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001215s | 0.001216s | 0.001243s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001175s | 0.001222s | 0.001200s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001208s | 0.001177s | 0.001233s | byte equality observed |
| swizzle3_test.test | 10 | 0.001190s | 0.001184s | 0.001216s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001177s | 0.001183s | 0.001268s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001183s | 0.001147s | 0.001248s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001200s | 0.001208s | 0.001343s | byte equality observed |
| swizzle4_test.test | 10 | 0.001220s | 0.001210s | 0.001334s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001178s | 0.001211s | 0.001297s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001186s | 0.001192s | 0.001335s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001162s | 0.001210s | 0.001331s | byte equality observed |
| to_string_test.test | 10 | 0.001232s | 0.001236s | 0.001357s | byte equality observed |
| transform_test.test | 10 | 0.001235s | 0.001206s | 0.001343s | byte equality observed |
| translation_mat_test.test | 10 | 0.001223s | 0.001190s | 0.001305s | byte equality observed |
| translation_test.test | 10 | 0.001196s | 0.001179s | 0.001378s | byte equality observed |
| transpose_test.test | 10 | 0.001216s | 0.001187s | 0.001407s | byte equality observed |
| vec_index_test.test | 10 | 0.001207s | 0.001221s | 0.001373s | byte equality observed |
| vec_register_test.test | 10 | 0.001225s | 0.001178s | 0.001434s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001261s | 0.001247s | 0.001375s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001178s | 0.001168s | 0.001408s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001269s | 0.001202s | 0.001425s | byte equality observed |
| zero_mat_test.test | 10 | 0.001222s | 0.001176s | 0.001371s | byte equality observed |
| zero_quat_test.test | 10 | 0.001246s | 0.001184s | 0.001404s | byte equality observed |
| zero_vec_test.test | 10 | 0.001296s | 0.001264s | 0.001418s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
