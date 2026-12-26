# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.349355 | 0.871795 | 1.230458 | 0.002634 | 0.002614 | 0.002570 |
| mat_traits_array_test.test | RUN | 0.273491 | 0.881985 | 0.977203 | 0.001932 | 0.001604 | 0.001685 |
| mat_traits_std_array_test.test | RUN | 0.273072 | 0.695188 | 0.973638 | 0.001658 | 0.001924 | 0.001482 |
| vec_traits_array_test.test | RUN | 0.241574 | 0.678420 | 0.854774 | 0.001822 | 0.002028 | 0.001625 |
| vec_traits_gnuc_test.test | RUN | 0.446913 | 0.870727 | 1.667469 | 0.001817 | 0.001643 | 0.001746 |
| vec_traits_std_array_test.test | RUN | 0.239298 | 0.536843 | 0.815363 | 0.001779 | 0.002090 | 0.002014 |
| quat_traits_array_test.test | RUN | 0.232536 | 0.697309 | 0.827283 | 0.001734 | 0.001974 | 0.001880 |
| quat_traits_std_array_test.test | RUN | 0.235714 | 0.530154 | 0.851541 | 0.001742 | 0.001752 | 0.001930 |
| access_m_test.test | RUN | 0.366418 | 1.333692 | 1.793742 | 0.001923 | 0.001889 | 0.001969 |
| access_m_fail1.test | COMPILE_FAIL | 0.038538 | 0.056707 | 0.130131 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.036670 | 0.065433 | 0.131875 | — | — | — |
| access_q_test.test | RUN | 0.306713 | 0.663288 | 1.072641 | 0.002032 | 0.002028 | 0.001857 |
| access_q_fail.test | COMPILE_FAIL | 0.027860 | 0.044977 | 0.087948 | — | — | — |
| access_v_test.test | RUN | 0.304566 | 0.701418 | 1.074753 | 0.001910 | 0.001920 | 0.001881 |
| access_v_fail1.test | COMPILE_FAIL | 0.024144 | 0.045305 | 0.087089 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.023952 | 0.043957 | 0.085797 | — | — | — |
| assign_test.test | RUN | 0.461885 | 1.122304 | 1.944675 | 0.001920 | 0.002102 | 0.002118 |
| to_string_test.test | RUN | 0.535054 | 1.799672 | 10.228256 | 0.001709 | 0.002144 | 0.001700 |
| cmp_vv_test.test | RUN | 0.385453 | 0.884483 | 1.320855 | 0.001942 | 0.001886 | 0.002052 |
| cross_test.test | RUN | 0.387406 | 0.825813 | 1.351356 | 0.001742 | 0.002008 | 0.001755 |
| div_eq_vs_test.test | RUN | 0.350517 | 0.744593 | 1.284382 | 0.001866 | 0.002042 | 0.002164 |
| div_vs_test.test | RUN | 0.363447 | 0.891047 | 1.365531 | 0.001722 | 0.001980 | 0.002034 |
| dot_vv_test.test | RUN | 0.355949 | 0.832791 | 1.221378 | 0.001722 | 0.002005 | 0.001948 |
| eq_vv_test.test | RUN | 0.383734 | 0.926142 | 1.376532 | 0.001708 | 0.001654 | 0.001944 |
| mag_v_test.test | RUN | 0.351606 | 0.764363 | 1.157382 | 0.001799 | 0.002116 | 0.001867 |
| mag_sqr_v_test.test | RUN | 0.351658 | 0.765612 | 1.241058 | 0.001901 | 0.002126 | 0.002142 |
| minus_v_test.test | RUN | 0.357531 | 0.882033 | 1.219344 | 0.001725 | 0.002154 | 0.002018 |
| minus_eq_vv_test.test | RUN | 0.353198 | 0.846883 | 1.303672 | 0.001670 | 0.002176 | 0.001961 |
| minus_vv_test.test | RUN | 0.374303 | 0.947462 | 1.351800 | 0.001844 | 0.002096 | 0.002010 |
| mul_eq_vs_test.test | RUN | 0.350669 | 0.776063 | 1.317918 | 0.001948 | 0.001933 | 0.002148 |
| mul_vs_test.test | RUN | 0.379651 | 0.924806 | 1.389319 | 0.001805 | 0.002185 | 0.001928 |
| mul_sv_test.test | RUN | 0.368829 | 0.920965 | 1.318532 | 0.001530 | 0.002031 | 0.001875 |
| mul_vm_test.test | RUN | 0.507586 | 1.653291 | 1.949089 | 0.001706 | 0.002126 | 0.001776 |
| normalize_v_test.test | RUN | 0.378164 | 1.135789 | 1.390741 | 0.001828 | 0.001976 | 0.001828 |
| plus_eq_vv_test.test | RUN | 0.344675 | 0.898633 | 1.305812 | 0.001962 | 0.001874 | 0.001713 |
| plus_vv_test.test | RUN | 0.360071 | 0.920973 | 1.358536 | 0.001722 | 0.002092 | 0.001782 |
| scalar_cast_v_test.test | RUN | 0.340416 | 0.703080 | 1.205732 | 0.001757 | 0.002029 | 0.001639 |
| vec_index_test.test | RUN | 0.298908 | 0.702893 | 1.025469 | 0.001880 | 0.002149 | 0.001926 |
| vec_register_test.test | RUN | 0.198177 | 0.649778 | 0.782585 | 0.002164 | 0.001861 | 0.002106 |
| cmp_mm_test.test | RUN | 0.606645 | 2.012444 | 2.566610 | 0.002072 | 0.002088 | 0.002170 |
| determinant_test.test | RUN | 0.393683 | 1.034293 | 1.515203 | 0.001956 | 0.001996 | 0.001780 |
| div_eq_ms_test.test | RUN | 0.421464 | 0.982459 | 1.691456 | 0.001937 | 0.002023 | 0.001932 |
| div_ms_test.test | RUN | 0.481913 | 1.519086 | 1.991457 | 0.001879 | 0.002002 | 0.002150 |
| eq_mm_test.test | RUN | 0.578324 | 1.875466 | 2.430980 | 0.002120 | 0.002080 | 0.001954 |
| minus_m_test.test | RUN | 0.477169 | 1.510676 | 1.963829 | 0.001808 | 0.002050 | 0.002074 |
| minus_eq_mm_test.test | RUN | 0.449711 | 1.378631 | 1.815474 | 0.001768 | 0.002058 | 0.002118 |
| minus_mm_test.test | RUN | 0.506455 | 1.789118 | 2.056028 | 0.002028 | 0.002058 | 0.001929 |
| mul_eq_mm_test.test | RUN | 0.420321 | 1.318145 | 1.634345 | 0.002010 | 0.002186 | 0.002206 |
| mul_eq_ms_test.test | RUN | 0.424273 | 0.946317 | 1.649505 | 0.001944 | 0.002146 | 0.002250 |
| mul_mm_test.test | RUN | 0.604254 | 2.905397 | 2.649028 | 0.002103 | 0.002001 | 0.002164 |
| mul_ms_test.test | RUN | 0.485178 | 1.537811 | 2.106026 | 0.001654 | 0.002230 | 0.002041 |
| mul_sm_test.test | RUN | 0.494553 | 1.513224 | 2.031979 | 0.001976 | 0.001943 | 0.002085 |
| mul_mv_test.test | RUN | 0.510648 | 1.679722 | 2.164558 | 0.002064 | 0.002010 | 0.001889 |
| inverse_m_test.test | RUN | 0.639361 | 2.942808 | 2.810258 | 0.002125 | 0.001826 | 0.002128 |
| plus_eq_mm_test.test | RUN | 0.450282 | 1.399251 | 1.803073 | 0.001940 | 0.001954 | 0.002060 |
| plus_mm_test.test | RUN | 0.490955 | 1.787249 | 2.161791 | 0.001936 | 0.001900 | 0.001914 |
| scalar_cast_m_test.test | RUN | 0.408367 | 0.824810 | 1.373679 | 0.001938 | 0.002094 | 0.001960 |
| mat_index_test.test | RUN | 0.314739 | 0.765980 | 1.167634 | 0.001971 | 0.001914 | 0.002158 |
| cmp_qq_test.test | RUN | 0.360515 | 0.724083 | 1.184441 | 0.002046 | 0.002120 | 0.002283 |
| conjugate_test.test | RUN | 0.356902 | 0.734937 | 1.188223 | 0.001928 | 0.002186 | 0.002036 |
| normalize_q_test.test | RUN | 0.364473 | 0.802836 | 1.196556 | 0.001946 | 0.001922 | 0.002144 |
| div_eq_qs_test.test | RUN | 0.344604 | 0.718642 | 1.158166 | 0.001846 | 0.001827 | 0.001994 |
| div_qs_test.test | RUN | 0.344107 | 0.752785 | 1.170803 | 0.002071 | 0.001785 | 0.002166 |
| dot_qq_test.test | RUN | 0.346749 | 0.705938 | 1.177994 | 0.002069 | 0.002150 | 0.001864 |
| eq_qq_test.test | RUN | 0.348904 | 0.748623 | 1.181090 | 0.001894 | 0.001974 | 0.002110 |
| inverse_q_test.test | RUN | 0.407160 | 0.987568 | 1.504571 | 0.001842 | 0.001945 | 0.002132 |
| mag_q_test.test | RUN | 0.344320 | 0.746306 | 1.168485 | 0.001976 | 0.001829 | 0.002150 |
| mag_sqr_q_test.test | RUN | 0.347310 | 0.748268 | 1.157735 | 0.001872 | 0.002210 | 0.001889 |
| minus_q_test.test | RUN | 0.343734 | 0.745859 | 1.178884 | 0.001930 | 0.001980 | 0.002136 |
| minus_eq_qq_test.test | RUN | 0.333585 | 0.719958 | 1.168673 | 0.001868 | 0.002105 | 0.002070 |
| minus_qq_test.test | RUN | 0.344261 | 0.762258 | 1.206804 | 0.001892 | 0.002156 | 0.002120 |
| mul_eq_qs_test.test | RUN | 0.337420 | 0.694052 | 1.112297 | 0.001928 | 0.002116 | 0.001834 |
| mul_qs_test.test | RUN | 0.344223 | 0.742418 | 1.163427 | 0.002050 | 0.002126 | 0.002076 |
| mul_qv_test.test | RUN | 0.435174 | 1.017040 | 1.550185 | 0.002044 | 0.002301 | 0.002132 |
| mul_qq_test.test | RUN | 0.409053 | 1.014655 | 1.473963 | 0.001828 | 0.001956 | 0.001759 |
| mul_eq_qq_test.test | RUN | 0.392607 | 1.016022 | 1.449920 | 0.001993 | 0.001754 | 0.001926 |
| plus_eq_qq_test.test | RUN | 0.350938 | 0.738078 | 1.200234 | 0.001943 | 0.001877 | 0.001503 |
| plus_qq_test.test | RUN | 0.347413 | 0.754895 | 1.197651 | 0.002046 | 0.002058 | 0.002149 |
| scalar_cast_q_test.test | RUN | 0.344838 | 0.713401 | 1.185501 | 0.001888 | 0.002116 | 0.002086 |
| slerp_test.test | RUN | 0.370188 | 1.396775 | 1.375056 | 0.025304 | 0.020166 | 0.021660 |
| convert_to_test.test | RUN | 0.505250 | 1.303435 | 2.147015 | 0.002012 | 0.002180 | 0.002086 |
| rot_mat_test.test | RUN | 0.833117 | 5.761262 | 6.121283 | 0.070689 | 0.054965 | 0.050726 |
| rot_quat_test.test | RUN | 0.416550 | 1.184736 | 1.509034 | 0.002164 | 0.002084 | 0.002169 |
| rotx_mat_test.test | RUN | 0.456652 | 1.548835 | 1.967547 | 0.001851 | 0.001946 | 0.001958 |
| rotx_quat_test.test | RUN | 0.394594 | 1.018246 | 1.455122 | 0.001934 | 0.002094 | 0.002067 |
| roty_mat_test.test | RUN | 0.455638 | 1.597264 | 1.972813 | 0.002218 | 0.001970 | 0.001932 |
| roty_quat_test.test | RUN | 0.416195 | 1.007112 | 1.246472 | 0.002052 | 0.002090 | 0.002068 |
| rotz_mat_test.test | RUN | 0.461725 | 1.729141 | 2.032662 | 0.002088 | 0.001889 | 0.002067 |
| rotz_quat_test.test | RUN | 0.416099 | 1.016339 | 1.324613 | 0.001852 | 0.001738 | 0.001648 |
| zero_vec_test.test | RUN | 0.364488 | 0.893709 | 1.170664 | 0.002088 | 0.001872 | 0.001832 |
| zero_mat_test.test | RUN | 0.442819 | 1.437386 | 1.736449 | 0.002066 | 0.002166 | 0.002100 |
| zero_quat_test.test | RUN | 0.351398 | 0.764664 | 1.121187 | 0.001859 | 0.002006 | 0.002105 |
| identity_mat_test.test | RUN | 0.407701 | 1.050511 | 1.498760 | 0.001966 | 0.001966 | 0.001888 |
| identity_quat_test.test | RUN | 0.335223 | 0.706637 | 1.140847 | 0.001998 | 0.002130 | 0.002066 |
| col_test.test | RUN | 0.655742 | 2.246680 | 3.164851 | 0.001999 | 0.002168 | 0.002111 |
| col_mat_test.test | RUN | 0.435204 | 1.004528 | 1.541058 | 0.001852 | 0.002072 | 0.002146 |
| neg_col_test.test | RUN | 0.477533 | 1.474139 | 2.006460 | 0.001902 | 0.002016 | 0.001866 |
| neg_row_test.test | RUN | 0.511283 | 1.448513 | 1.939762 | 0.002068 | 0.002160 | 0.001858 |
| del_col_test.test | RUN | 0.498561 | 1.610431 | 2.002644 | 0.001949 | 0.002156 | 0.002165 |
| del_row_test.test | RUN | 0.496270 | 1.545669 | 2.023111 | 0.002004 | 0.001965 | 0.002102 |
| del_row_col_test.test | RUN | 0.717275 | 3.006232 | 3.815105 | 0.002034 | 0.001944 | 0.002056 |
| swap_cols_test.test | RUN | 0.864934 | 3.984883 | 4.527188 | 0.002068 | 0.001904 | 0.002068 |
| swap_rows_test.test | RUN | 0.885347 | 4.169539 | 4.566535 | 0.001880 | 0.002018 | 0.002025 |
| diag_test.test | RUN | 0.439861 | 1.086303 | 1.776574 | 0.002016 | 0.002053 | 0.002056 |
| diag_mat_test.test | RUN | 0.435440 | 1.057489 | 1.558050 | 0.002072 | 0.001938 | 0.002096 |
| row_test.test | RUN | 0.642546 | 2.208618 | 3.017550 | 0.002044 | 0.001994 | 0.002042 |
| row_mat_test.test | RUN | 0.435931 | 0.987645 | 1.527734 | 0.001951 | 0.001728 | 0.002046 |
| transpose_test.test | RUN | 0.505346 | 1.523589 | 2.022769 | 0.001715 | 0.001869 | 0.001857 |
| translation_test.test | RUN | 0.393593 | 0.963655 | 1.584313 | 0.001857 | 0.001820 | 0.001806 |
| translation_mat_test.test | RUN | 0.443063 | 0.993746 | 1.642149 | 0.001793 | 0.001776 | 0.001676 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.149109 | 0.287791 | 0.466122 | — | — | — |
| swizzle2_test2.test | RUN | 0.185080 | 0.422681 | 0.631010 | 0.001773 | 0.001963 | 0.001950 |
| swizzle2_test3.test | RUN | 0.187725 | 0.435333 | 0.642664 | 0.001836 | 0.002098 | 0.001721 |
| swizzle2_test4.test | RUN | 0.186813 | 0.409869 | 0.631310 | 0.001699 | 0.002031 | 0.001622 |
| swizzle2_test.test | RUN | 0.595139 | 1.187451 | 2.145802 | 0.001990 | 0.001815 | 0.001744 |
| swizzle3_test2.test | RUN | 0.215444 | 0.432721 | 0.724098 | 0.002054 | 0.002052 | 0.001884 |
| swizzle3_test3.test | RUN | 0.206281 | 0.448055 | 0.742962 | 0.001602 | 0.002004 | 0.001881 |
| swizzle3_test4.test | RUN | 0.216938 | 0.459539 | 0.720704 | 0.001821 | 0.001814 | 0.001621 |
| swizzle3_test.test | RUN | 0.597229 | 1.194047 | 2.241245 | 0.001829 | 0.002088 | 0.002094 |
| swizzle4_test2.test | RUN | 0.359620 | 0.659818 | 1.273755 | 0.001863 | 0.002192 | 0.001898 |
| swizzle4_test3.test | RUN | 0.356915 | 0.648056 | 1.229933 | 0.001759 | 0.001938 | 0.002016 |
| swizzle4_test4.test | RUN | 0.378214 | 0.667682 | 1.233732 | 0.001966 | 0.001897 | 0.002068 |
| swizzle4_test.test | RUN | 0.589320 | 1.328043 | 2.169412 | 0.001732 | 0.001910 | 0.002048 |
| deduce_scalar_test.test | COMPILE | 0.029131 | 0.064870 | 0.108042 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.226881 | 0.484074 | 0.798623 | 0.002026 | 0.002218 | 0.001888 |
| deduce_scalar_mv_test.test | RUN | 0.273624 | 0.588500 | 0.879793 | 0.001874 | 0.001940 | 0.002044 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.025006 | 0.042602 | 0.080552 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.028707 | 0.056513 | 0.093016 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.025769 | 0.053341 | 0.091518 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.026905 | 0.054133 | 0.090967 | — | — | — |
| interop_test.test | RUN | 0.282181 | 0.713758 | 1.418178 | 0.000662 | 0.000969 | 0.001361 |
| transform_test.test | RUN | 0.512309 | 1.051197 | 1.907333 | 0.001400 | 0.001555 | 0.001488 |
| projection_test.test | RUN | 0.281017 | 0.703652 | 0.943859 | 0.001520 | 0.001434 | 0.001442 |
| scalar_traits_test.test | COMPILE | 0.028166 | 0.057251 | 0.094963 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.891×† | 0.867×, 0.915× | 0.984× |
| clang | 1.014×† | 1.031×, 0.996× | 0.929× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001214s | 0.001230s | 0.001214s | byte equality observed |
| access_q_test.test | 10 | 0.001203s | 0.001231s | 0.001265s | byte equality observed |
| access_v_test.test | 10 | 0.001218s | 0.001238s | 0.001189s | byte equality observed |
| assign_test.test | 10 | 0.001222s | 0.001200s | 0.001231s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001237s | 0.001206s | 0.001233s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001233s | 0.001208s | 0.001312s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001240s | 0.001194s | 0.001262s | byte equality observed |
| col_mat_test.test | 10 | 0.001201s | 0.001213s | 0.001205s | byte equality observed |
| col_test.test | 10 | 0.001216s | 0.001197s | 0.001231s | byte equality observed |
| conjugate_test.test | 10 | 0.001221s | 0.001216s | 0.001229s | byte equality observed |
| convert_to_test.test | 10 | 0.001216s | 0.001233s | 0.001251s | byte equality observed |
| cross_test.test | 10 | 0.001214s | 0.001232s | 0.001210s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001215s | 0.001242s | 0.001252s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001263s | 0.001265s | 0.001244s | byte equality observed |
| del_col_test.test | 10 | 0.001235s | 0.001262s | 0.001217s | byte equality observed |
| del_row_col_test.test | 10 | 0.001223s | 0.001216s | 0.001203s | byte equality observed |
| del_row_test.test | 10 | 0.001212s | 0.001181s | 0.001220s | byte equality observed |
| determinant_test.test | 10 | 0.001246s | 0.001269s | 0.001290s | byte equality observed |
| diag_mat_test.test | 10 | 0.001265s | 0.001223s | 0.001252s | byte equality observed |
| diag_test.test | 10 | 0.001225s | 0.001196s | 0.001270s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001218s | 0.001238s | 0.001253s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001238s | 0.001233s | 0.001241s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001234s | 0.001246s | 0.001250s | byte equality observed |
| div_ms_test.test | 10 | 0.001231s | 0.001236s | 0.001221s | byte equality observed |
| div_qs_test.test | 10 | 0.001227s | 0.001216s | 0.001223s | byte equality observed |
| div_vs_test.test | 10 | 0.001216s | 0.001223s | 0.001214s | byte equality observed |
| dot_qq_test.test | 10 | 0.001212s | 0.001207s | 0.001245s | byte equality observed |
| dot_vv_test.test | 10 | 0.001234s | 0.001174s | 0.001207s | byte equality observed |
| eq_mm_test.test | 10 | 0.001238s | 0.001223s | 0.001227s | byte equality observed |
| eq_qq_test.test | 10 | 0.001287s | 0.001178s | 0.001283s | byte equality observed |
| eq_vv_test.test | 10 | 0.001255s | 0.001236s | 0.001265s | byte equality observed |
| identity_mat_test.test | 10 | 0.001230s | 0.001247s | 0.001220s | byte equality observed |
| identity_quat_test.test | 10 | 0.001210s | 0.001217s | 0.001218s | byte equality observed |
| interop_test.test | 10 | 0.000589s | 0.000568s | 0.001246s | byte equality observed |
| inverse_m_test.test | 10 | 0.001274s | 0.001296s | 0.001223s | byte equality observed |
| inverse_q_test.test | 10 | 0.001194s | 0.001210s | 0.001203s | byte equality observed |
| mag_q_test.test | 10 | 0.001211s | 0.001209s | 0.001232s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001233s | 0.001244s | 0.001204s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001220s | 0.001240s | 0.001237s | byte equality observed |
| mag_v_test.test | 10 | 0.001218s | 0.001228s | 0.001231s | byte equality observed |
| mat_index_test.test | 10 | 0.001266s | 0.001264s | 0.001249s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001240s | 0.001211s | 0.001258s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001187s | 0.001192s | 0.001200s | byte equality observed |
| math_test.test | 10 | 0.001824s | 0.001772s | 0.001642s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001224s | 0.001214s | 0.001226s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001189s | 0.001204s | 0.001229s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001220s | 0.001218s | 0.001230s | byte equality observed |
| minus_m_test.test | 10 | 0.001236s | 0.001282s | 0.001214s | byte equality observed |
| minus_mm_test.test | 10 | 0.001224s | 0.001270s | 0.001265s | byte equality observed |
| minus_q_test.test | 10 | 0.001264s | 0.001227s | 0.001170s | byte equality observed |
| minus_qq_test.test | 10 | 0.001197s | 0.001193s | 0.001241s | byte equality observed |
| minus_v_test.test | 10 | 0.001203s | 0.001188s | 0.001183s | byte equality observed |
| minus_vv_test.test | 10 | 0.001203s | 0.001235s | 0.001206s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001240s | 0.001236s | 0.001232s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001230s | 0.001201s | 0.001238s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001271s | 0.001247s | 0.001245s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001226s | 0.001207s | 0.001220s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001262s | 0.001214s | 0.001200s | byte equality observed |
| mul_mm_test.test | 10 | 0.001265s | 0.001220s | 0.001218s | byte equality observed |
| mul_ms_test.test | 10 | 0.001243s | 0.001217s | 0.001221s | byte equality observed |
| mul_mv_test.test | 10 | 0.001258s | 0.001242s | 0.001210s | byte equality observed |
| mul_qq_test.test | 10 | 0.001232s | 0.001243s | 0.001209s | byte equality observed |
| mul_qs_test.test | 10 | 0.001225s | 0.001244s | 0.001282s | byte equality observed |
| mul_qv_test.test | 10 | 0.001240s | 0.001218s | 0.001318s | byte equality observed |
| mul_sm_test.test | 9 | 0.001251s | 0.001209s | 0.001323s | byte equality observed |
| mul_sv_test.test | 10 | 0.001253s | 0.001189s | 0.001360s | byte equality observed |
| mul_vm_test.test | 10 | 0.001234s | 0.001271s | 0.001324s | byte equality observed |
| mul_vs_test.test | 10 | 0.001219s | 0.001241s | 0.001350s | byte equality observed |
| neg_col_test.test | 10 | 0.001223s | 0.001210s | 0.001387s | byte equality observed |
| neg_row_test.test | 10 | 0.001234s | 0.001177s | 0.001355s | byte equality observed |
| normalize_q_test.test | 10 | 0.001265s | 0.001215s | 0.001418s | byte equality observed |
| normalize_v_test.test | 10 | 0.001236s | 0.001248s | 0.001399s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001252s | 0.001171s | 0.001391s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001261s | 0.001194s | 0.001415s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001216s | 0.001162s | 0.001445s | byte equality observed |
| plus_mm_test.test | 10 | 0.001231s | 0.001200s | 0.001437s | byte equality observed |
| plus_qq_test.test | 10 | 0.001210s | 0.001187s | 0.001448s | byte equality observed |
| plus_vv_test.test | 9 | 0.001244s | 0.001267s | 0.001439s | byte equality observed |
| projection_test.test | 10 | 0.001239s | 0.001199s | 0.001441s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001265s | 0.001216s | 0.001419s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001203s | 0.001246s | 0.001419s | byte equality observed |
| rot_mat_test.test | 1 | 0.047079s | 0.030977s | 0.044961s | byte equality observed |
| rot_quat_test.test | 10 | 0.001150s | 0.001137s | 0.001454s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001156s | 0.001166s | 0.001424s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001207s | 0.001255s | 0.001409s | byte equality observed |
| roty_mat_test.test | 10 | 0.001262s | 0.001241s | 0.001483s | byte equality observed |
| roty_quat_test.test | 10 | 0.001332s | 0.001231s | 0.001475s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001268s | 0.001238s | 0.001509s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001296s | 0.001269s | 0.001479s | byte equality observed |
| row_mat_test.test | 10 | 0.001276s | 0.001236s | 0.001453s | byte equality observed |
| row_test.test | 10 | 0.001229s | 0.001184s | 0.001492s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001247s | 0.001254s | 0.001423s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001273s | 0.001184s | 0.001451s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001277s | 0.001141s | 0.001431s | byte equality observed |
| slerp_test.test | 2 | 0.017662s | 0.013950s | 0.019400s | byte equality observed |
| swap_cols_test.test | 10 | 0.001250s | 0.001132s | 0.001405s | byte equality observed |
| swap_rows_test.test | 10 | 0.001268s | 0.001144s | 0.001389s | byte equality observed |
| swizzle2_test.test | 10 | 0.001341s | 0.001247s | 0.001420s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001333s | 0.001185s | 0.001437s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001341s | 0.001241s | 0.001444s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001388s | 0.001224s | 0.001451s | byte equality observed |
| swizzle3_test.test | 10 | 0.001414s | 0.001197s | 0.001457s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001410s | 0.001253s | 0.001408s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001443s | 0.001244s | 0.001476s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001436s | 0.001345s | 0.001466s | byte equality observed |
| swizzle4_test.test | 10 | 0.001416s | 0.001341s | 0.001450s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001443s | 0.001362s | 0.001455s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001442s | 0.001414s | 0.001413s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001417s | 0.001379s | 0.001480s | byte equality observed |
| to_string_test.test | 10 | 0.001499s | 0.001491s | 0.001497s | byte equality observed |
| transform_test.test | 10 | 0.001437s | 0.001431s | 0.001452s | byte equality observed |
| translation_mat_test.test | 10 | 0.001405s | 0.001399s | 0.001428s | byte equality observed |
| translation_test.test | 10 | 0.001436s | 0.001416s | 0.001455s | byte equality observed |
| transpose_test.test | 10 | 0.001447s | 0.001431s | 0.001449s | byte equality observed |
| vec_index_test.test | 10 | 0.001424s | 0.001437s | 0.001441s | byte equality observed |
| vec_register_test.test | 10 | 0.001437s | 0.001410s | 0.001432s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001442s | 0.001434s | 0.001470s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001459s | 0.001421s | 0.001429s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001447s | 0.001431s | 0.001464s | byte equality observed |
| zero_mat_test.test | 10 | 0.001427s | 0.001432s | 0.001474s | byte equality observed |
| zero_quat_test.test | 10 | 0.001423s | 0.001423s | 0.001473s | byte equality observed |
| zero_vec_test.test | 10 | 0.001418s | 0.001443s | 0.001460s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
