# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.328360 | 0.877827 | 1.178033 | 0.002464 | 0.002684 | 0.002442 |
| mat_traits_array_test.test | RUN | 0.260233 | 0.886215 | 0.972260 | 0.001586 | 0.001693 | 0.001528 |
| mat_traits_std_array_test.test | RUN | 0.258948 | 0.703259 | 0.948163 | 0.001831 | 0.001722 | 0.001814 |
| vec_traits_array_test.test | RUN | 0.226154 | 0.682545 | 0.810748 | 0.001675 | 0.001704 | 0.001510 |
| vec_traits_gnuc_test.test | RUN | 0.417214 | 0.860758 | 1.617971 | 0.001704 | 0.001689 | 0.001957 |
| vec_traits_std_array_test.test | RUN | 0.224955 | 0.535534 | 0.807791 | 0.001764 | 0.001968 | 0.001688 |
| quat_traits_array_test.test | RUN | 0.222481 | 0.695908 | 0.787991 | 0.001818 | 0.002028 | 0.001620 |
| quat_traits_std_array_test.test | RUN | 0.221791 | 0.533575 | 0.805383 | 0.001705 | 0.001828 | 0.001966 |
| access_m_test.test | RUN | 0.363516 | 1.316762 | 1.786443 | 0.001738 | 0.001882 | 0.001682 |
| access_m_fail1.test | COMPILE_FAIL | 0.035533 | 0.057590 | 0.128159 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.034457 | 0.056423 | 0.129443 | — | — | — |
| access_q_test.test | RUN | 0.304673 | 0.648523 | 0.975428 | 0.001839 | 0.001830 | 0.002098 |
| access_q_fail.test | COMPILE_FAIL | 0.026876 | 0.048271 | 0.094332 | — | — | — |
| access_v_test.test | RUN | 0.298129 | 0.689322 | 1.027496 | 0.001706 | 0.001855 | 0.001787 |
| access_v_fail1.test | COMPILE_FAIL | 0.024443 | 0.043362 | 0.084475 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.025396 | 0.042796 | 0.083011 | — | — | — |
| assign_test.test | RUN | 0.441512 | 1.103479 | 1.810294 | 0.001740 | 0.002127 | 0.001953 |
| to_string_test.test | RUN | 0.552234 | 1.765667 | 9.999144 | 0.001735 | 0.001924 | 0.002104 |
| cmp_vv_test.test | RUN | 0.370319 | 0.875486 | 1.282304 | 0.001582 | 0.001738 | 0.001752 |
| cross_test.test | RUN | 0.366231 | 0.815049 | 1.316137 | 0.001767 | 0.001922 | 0.001782 |
| div_eq_vs_test.test | RUN | 0.340355 | 0.735469 | 1.215853 | 0.001783 | 0.001932 | 0.002088 |
| div_vs_test.test | RUN | 0.365639 | 0.911098 | 1.341098 | 0.001716 | 0.001740 | 0.001595 |
| dot_vv_test.test | RUN | 0.338260 | 0.843554 | 1.266073 | 0.001816 | 0.001797 | 0.001959 |
| eq_vv_test.test | RUN | 0.370377 | 0.914927 | 1.296611 | 0.001912 | 0.001976 | 0.001744 |
| mag_v_test.test | RUN | 0.332910 | 0.774277 | 1.214362 | 0.002083 | 0.001636 | 0.001718 |
| mag_sqr_v_test.test | RUN | 0.336107 | 0.744240 | 1.222550 | 0.001586 | 0.002134 | 0.001669 |
| minus_v_test.test | RUN | 0.349267 | 0.870680 | 1.198250 | 0.001749 | 0.001880 | 0.001825 |
| minus_eq_vv_test.test | RUN | 0.350135 | 0.796041 | 1.247017 | 0.001818 | 0.001883 | 0.001707 |
| minus_vv_test.test | RUN | 0.350606 | 0.864673 | 1.336119 | 0.001742 | 0.001768 | 0.001878 |
| mul_eq_vs_test.test | RUN | 0.341426 | 0.736463 | 1.177407 | 0.002070 | 0.002048 | 0.002050 |
| mul_vs_test.test | RUN | 0.368678 | 0.919176 | 1.363447 | 0.001736 | 0.002100 | 0.001936 |
| mul_sv_test.test | RUN | 0.371425 | 0.928705 | 1.357232 | 0.001788 | 0.002006 | 0.002034 |
| mul_vm_test.test | RUN | 0.490871 | 1.646460 | 1.876914 | 0.001740 | 0.001898 | 0.001790 |
| normalize_v_test.test | RUN | 0.357502 | 1.109881 | 1.365099 | 0.001837 | 0.001943 | 0.001813 |
| plus_eq_vv_test.test | RUN | 0.364557 | 0.863160 | 1.281123 | 0.001710 | 0.001716 | 0.001745 |
| plus_vv_test.test | RUN | 0.355933 | 0.909389 | 1.346900 | 0.001672 | 0.002072 | 0.001626 |
| scalar_cast_v_test.test | RUN | 0.322668 | 0.685907 | 1.216815 | 0.001700 | 0.001832 | 0.001998 |
| vec_index_test.test | RUN | 0.286515 | 0.684291 | 0.997581 | 0.001772 | 0.001950 | 0.001482 |
| vec_register_test.test | RUN | 0.191481 | 0.633852 | 0.769978 | 0.001915 | 0.001898 | 0.001745 |
| cmp_mm_test.test | RUN | 0.564057 | 2.019869 | 2.502508 | 0.002072 | 0.002172 | 0.001762 |
| determinant_test.test | RUN | 0.390276 | 1.028976 | 1.448378 | 0.002004 | 0.001944 | 0.002029 |
| div_eq_ms_test.test | RUN | 0.400809 | 0.976287 | 1.643879 | 0.001718 | 0.001928 | 0.001905 |
| div_ms_test.test | RUN | 0.460982 | 1.515425 | 1.965318 | 0.001610 | 0.001972 | 0.002022 |
| eq_mm_test.test | RUN | 0.539195 | 1.850808 | 2.391437 | 0.001888 | 0.002016 | 0.001881 |
| minus_m_test.test | RUN | 0.471992 | 1.484276 | 1.824030 | 0.001836 | 0.002030 | 0.001905 |
| minus_eq_mm_test.test | RUN | 0.438692 | 1.359042 | 1.722247 | 0.001704 | 0.002010 | 0.002062 |
| minus_mm_test.test | RUN | 0.484279 | 1.734105 | 2.034378 | 0.001905 | 0.002160 | 0.001909 |
| mul_eq_mm_test.test | RUN | 0.412288 | 1.288497 | 1.552333 | 0.001950 | 0.001844 | 0.002075 |
| mul_eq_ms_test.test | RUN | 0.410282 | 0.989355 | 1.651821 | 0.001724 | 0.001526 | 0.001954 |
| mul_mm_test.test | RUN | 0.606020 | 2.850662 | 2.582458 | 0.001771 | 0.001912 | 0.001828 |
| mul_ms_test.test | RUN | 0.476046 | 1.508020 | 2.025114 | 0.001868 | 0.001864 | 0.001806 |
| mul_sm_test.test | RUN | 0.469951 | 1.469232 | 2.056510 | 0.002116 | 0.002004 | 0.001588 |
| mul_mv_test.test | RUN | 0.491460 | 1.573471 | 1.969981 | 0.001916 | 0.001884 | 0.002032 |
| inverse_m_test.test | RUN | 0.631442 | 2.915952 | 2.755768 | 0.002150 | 0.001951 | 0.002084 |
| plus_eq_mm_test.test | RUN | 0.447114 | 1.384670 | 1.823696 | 0.002088 | 0.001939 | 0.001933 |
| plus_mm_test.test | RUN | 0.488629 | 1.745029 | 2.030497 | 0.001883 | 0.002050 | 0.001944 |
| scalar_cast_m_test.test | RUN | 0.371831 | 0.820384 | 1.363314 | 0.001807 | 0.001996 | 0.001647 |
| mat_index_test.test | RUN | 0.306399 | 0.757233 | 1.081416 | 0.001818 | 0.002042 | 0.001920 |
| cmp_qq_test.test | RUN | 0.329864 | 0.714066 | 1.099225 | 0.002002 | 0.001767 | 0.001932 |
| conjugate_test.test | RUN | 0.334237 | 0.732589 | 1.119312 | 0.001794 | 0.002072 | 0.001959 |
| normalize_q_test.test | RUN | 0.339907 | 0.824427 | 1.189052 | 0.001940 | 0.002047 | 0.001883 |
| div_eq_qs_test.test | RUN | 0.324924 | 0.692521 | 1.130162 | 0.001800 | 0.001722 | 0.001907 |
| div_qs_test.test | RUN | 0.320510 | 0.753951 | 1.121607 | 0.001875 | 0.002060 | 0.002052 |
| dot_qq_test.test | RUN | 0.329959 | 0.718320 | 1.183724 | 0.001847 | 0.002160 | 0.001945 |
| eq_qq_test.test | RUN | 0.332960 | 0.757913 | 1.191318 | 0.001962 | 0.002118 | 0.001964 |
| inverse_q_test.test | RUN | 0.400026 | 0.997310 | 1.419514 | 0.001925 | 0.001968 | 0.001976 |
| mag_q_test.test | RUN | 0.336004 | 0.765791 | 1.140834 | 0.001977 | 0.001893 | 0.002006 |
| mag_sqr_q_test.test | RUN | 0.326521 | 0.745389 | 1.141358 | 0.001840 | 0.002196 | 0.002024 |
| minus_q_test.test | RUN | 0.337948 | 0.770340 | 1.146095 | 0.001936 | 0.001961 | 0.001974 |
| minus_eq_qq_test.test | RUN | 0.331903 | 0.741652 | 1.114626 | 0.001782 | 0.001984 | 0.001960 |
| minus_qq_test.test | RUN | 0.340857 | 0.745932 | 1.160674 | 0.001931 | 0.001774 | 0.001884 |
| mul_eq_qs_test.test | RUN | 0.316600 | 0.706694 | 1.147762 | 0.001980 | 0.002116 | 0.001967 |
| mul_qs_test.test | RUN | 0.328494 | 0.736506 | 1.153657 | 0.002186 | 0.002106 | 0.001976 |
| mul_qv_test.test | RUN | 0.411462 | 0.989809 | 1.477765 | 0.001866 | 0.001990 | 0.001880 |
| mul_qq_test.test | RUN | 0.386883 | 1.074913 | 1.440074 | 0.002035 | 0.002107 | 0.002129 |
| mul_eq_qq_test.test | RUN | 0.387489 | 1.027570 | 1.441290 | 0.001894 | 0.001930 | 0.002008 |
| plus_eq_qq_test.test | RUN | 0.329993 | 0.721062 | 1.086750 | 0.001694 | 0.002140 | 0.002042 |
| plus_qq_test.test | RUN | 0.326032 | 0.737074 | 1.128397 | 0.001970 | 0.002042 | 0.001906 |
| scalar_cast_q_test.test | RUN | 0.326431 | 0.695384 | 1.109914 | 0.001990 | 0.002034 | 0.002016 |
| slerp_test.test | RUN | 0.347119 | 1.405995 | 1.361474 | 0.023978 | 0.019887 | 0.021249 |
| convert_to_test.test | RUN | 0.485969 | 1.284848 | 2.070572 | 0.001973 | 0.001856 | 0.001920 |
| rot_mat_test.test | RUN | 0.738033 | 5.760046 | 5.864281 | 0.066376 | 0.054779 | 0.048761 |
| rot_quat_test.test | RUN | 0.406023 | 1.164480 | 1.504112 | 0.001926 | 0.001963 | 0.002057 |
| rotx_mat_test.test | RUN | 0.432190 | 1.519636 | 1.860165 | 0.001848 | 0.001898 | 0.002093 |
| rotx_quat_test.test | RUN | 0.384526 | 0.989692 | 1.342720 | 0.002076 | 0.001934 | 0.002046 |
| roty_mat_test.test | RUN | 0.428890 | 1.513098 | 1.736730 | 0.001981 | 0.002010 | 0.001992 |
| roty_quat_test.test | RUN | 0.400960 | 0.988737 | 1.358377 | 0.001834 | 0.002060 | 0.001992 |
| rotz_mat_test.test | RUN | 0.447286 | 1.759577 | 1.863879 | 0.001836 | 0.002016 | 0.001903 |
| rotz_quat_test.test | RUN | 0.391836 | 1.043190 | 1.377420 | 0.001966 | 0.002036 | 0.002045 |
| zero_vec_test.test | RUN | 0.350693 | 0.866494 | 1.211661 | 0.001980 | 0.001824 | 0.001617 |
| zero_mat_test.test | RUN | 0.430417 | 1.450226 | 1.702745 | 0.001738 | 0.001526 | 0.001968 |
| zero_quat_test.test | RUN | 0.330824 | 0.727139 | 1.152489 | 0.001682 | 0.001708 | 0.001956 |
| identity_mat_test.test | RUN | 0.399732 | 1.109517 | 1.419975 | 0.001810 | 0.001840 | 0.001986 |
| identity_quat_test.test | RUN | 0.325203 | 0.700003 | 1.145394 | 0.001932 | 0.002068 | 0.001904 |
| col_test.test | RUN | 0.635167 | 2.232470 | 3.171995 | 0.001704 | 0.001857 | 0.002020 |
| col_mat_test.test | RUN | 0.421307 | 1.010335 | 1.529603 | 0.001822 | 0.002086 | 0.001933 |
| neg_col_test.test | RUN | 0.466660 | 1.417546 | 1.910840 | 0.001873 | 0.001948 | 0.001886 |
| neg_row_test.test | RUN | 0.485828 | 1.451258 | 1.926504 | 0.002031 | 0.002166 | 0.001966 |
| del_col_test.test | RUN | 0.481825 | 1.589857 | 1.982691 | 0.001848 | 0.002079 | 0.002058 |
| del_row_test.test | RUN | 0.482922 | 1.544801 | 1.955231 | 0.001939 | 0.002108 | 0.001968 |
| del_row_col_test.test | RUN | 0.662709 | 2.937327 | 3.686966 | 0.001937 | 0.002077 | 0.001962 |
| swap_cols_test.test | RUN | 0.828990 | 3.905308 | 4.517996 | 0.001832 | 0.001846 | 0.001844 |
| swap_rows_test.test | RUN | 0.857422 | 4.112115 | 4.397916 | 0.001862 | 0.001896 | 0.001998 |
| diag_test.test | RUN | 0.411467 | 1.062197 | 1.637935 | 0.002014 | 0.002042 | 0.001714 |
| diag_mat_test.test | RUN | 0.438563 | 1.062332 | 1.621791 | 0.001980 | 0.001888 | 0.001908 |
| row_test.test | RUN | 0.633211 | 2.164776 | 3.151270 | 0.001597 | 0.001964 | 0.002006 |
| row_mat_test.test | RUN | 0.411213 | 0.984335 | 1.433712 | 0.002040 | 0.001933 | 0.001973 |
| transpose_test.test | RUN | 0.477555 | 1.492819 | 1.954265 | 0.001674 | 0.002074 | 0.001624 |
| translation_test.test | RUN | 0.397341 | 0.947977 | 1.496191 | 0.001888 | 0.001684 | 0.001549 |
| translation_mat_test.test | RUN | 0.430485 | 1.002168 | 1.581593 | 0.001854 | 0.001877 | 0.002073 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.146648 | 0.295905 | 0.445524 | — | — | — |
| swizzle2_test2.test | RUN | 0.175680 | 0.423509 | 0.596628 | 0.001501 | 0.001704 | 0.001772 |
| swizzle2_test3.test | RUN | 0.179363 | 0.411310 | 0.636110 | 0.001716 | 0.001828 | 0.001608 |
| swizzle2_test4.test | RUN | 0.184207 | 0.397820 | 0.606009 | 0.001848 | 0.002044 | 0.001592 |
| swizzle2_test.test | RUN | 0.560037 | 1.179742 | 2.127668 | 0.001979 | 0.002048 | 0.001604 |
| swizzle3_test2.test | RUN | 0.201285 | 0.444397 | 0.705295 | 0.001862 | 0.001888 | 0.001764 |
| swizzle3_test3.test | RUN | 0.202099 | 0.442626 | 0.706179 | 0.001859 | 0.001901 | 0.001620 |
| swizzle3_test4.test | RUN | 0.201892 | 0.430800 | 0.724302 | 0.001847 | 0.001956 | 0.002022 |
| swizzle3_test.test | RUN | 0.546072 | 1.185314 | 2.039222 | 0.001916 | 0.001626 | 0.001906 |
| swizzle4_test2.test | RUN | 0.332694 | 0.670141 | 1.226893 | 0.001942 | 0.002035 | 0.002032 |
| swizzle4_test3.test | RUN | 0.329219 | 0.671720 | 1.224893 | 0.001815 | 0.001936 | 0.001976 |
| swizzle4_test4.test | RUN | 0.336277 | 0.664921 | 1.259795 | 0.001860 | 0.001917 | 0.001770 |
| swizzle4_test.test | RUN | 0.556444 | 1.301308 | 2.317978 | 0.001812 | 0.001750 | 0.002031 |
| deduce_scalar_test.test | COMPILE | 0.029777 | 0.059937 | 0.106041 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.221918 | 0.477197 | 0.702405 | 0.001977 | 0.001818 | 0.001640 |
| deduce_scalar_mv_test.test | RUN | 0.258553 | 0.562824 | 0.965738 | 0.001672 | 0.001751 | 0.001649 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.025329 | 0.041777 | 0.074334 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.024630 | 0.056238 | 0.080426 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.023853 | 0.056124 | 0.080769 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.027118 | 0.051761 | 0.080257 | — | — | — |
| interop_test.test | RUN | 0.240080 | 0.699416 | 1.180836 | 0.000749 | 0.000789 | 0.001387 |
| transform_test.test | RUN | 0.500595 | 1.055372 | 1.772648 | 0.001416 | 0.001338 | 0.001306 |
| projection_test.test | RUN | 0.342105 | 0.614654 | 1.171893 | 0.001477 | 0.001522 | 0.001337 |
| scalar_traits_test.test | COMPILE | 0.028842 | 0.052903 | 0.092044 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.931× | 0.933×, 0.928× | 0.996× |
| clang | 0.965× | 0.958×, 0.972× | 0.980× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001178s | 0.001209s | 0.001165s | byte equality observed |
| access_q_test.test | 10 | 0.001161s | 0.001193s | 0.001167s | byte equality observed |
| access_v_test.test | 10 | 0.001191s | 0.001180s | 0.001187s | byte equality observed |
| assign_test.test | 10 | 0.001249s | 0.001159s | 0.001223s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001228s | 0.001164s | 0.001261s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001186s | 0.001187s | 0.001212s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001164s | 0.001154s | 0.001236s | byte equality observed |
| col_mat_test.test | 10 | 0.001206s | 0.001157s | 0.001190s | byte equality observed |
| col_test.test | 10 | 0.001211s | 0.001177s | 0.001203s | byte equality observed |
| conjugate_test.test | 10 | 0.001202s | 0.001159s | 0.001233s | byte equality observed |
| convert_to_test.test | 10 | 0.001211s | 0.001187s | 0.001239s | byte equality observed |
| cross_test.test | 10 | 0.001258s | 0.001241s | 0.001240s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001211s | 0.001259s | 0.001203s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001209s | 0.001203s | 0.001177s | byte equality observed |
| del_col_test.test | 10 | 0.001193s | 0.001238s | 0.001195s | byte equality observed |
| del_row_col_test.test | 10 | 0.001214s | 0.001176s | 0.001190s | byte equality observed |
| del_row_test.test | 10 | 0.001199s | 0.001178s | 0.001185s | byte equality observed |
| determinant_test.test | 10 | 0.001219s | 0.001230s | 0.001278s | byte equality observed |
| diag_mat_test.test | 10 | 0.001169s | 0.001184s | 0.001215s | byte equality observed |
| diag_test.test | 10 | 0.001227s | 0.001202s | 0.001206s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001193s | 0.001186s | 0.001243s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001193s | 0.001217s | 0.001241s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001187s | 0.001190s | 0.001248s | byte equality observed |
| div_ms_test.test | 10 | 0.001239s | 0.001230s | 0.001182s | byte equality observed |
| div_qs_test.test | 10 | 0.001228s | 0.001225s | 0.001171s | byte equality observed |
| div_vs_test.test | 10 | 0.001246s | 0.001218s | 0.001182s | byte equality observed |
| dot_qq_test.test | 10 | 0.001173s | 0.001210s | 0.001222s | byte equality observed |
| dot_vv_test.test | 10 | 0.001167s | 0.001218s | 0.001167s | byte equality observed |
| eq_mm_test.test | 10 | 0.001188s | 0.001197s | 0.001196s | byte equality observed |
| eq_qq_test.test | 10 | 0.001226s | 0.001201s | 0.001205s | byte equality observed |
| eq_vv_test.test | 10 | 0.001172s | 0.001167s | 0.001231s | byte equality observed |
| identity_mat_test.test | 10 | 0.001161s | 0.001175s | 0.001250s | byte equality observed |
| identity_quat_test.test | 10 | 0.001216s | 0.001195s | 0.001197s | byte equality observed |
| interop_test.test | 10 | 0.000572s | 0.000563s | 0.001156s | byte equality observed |
| inverse_m_test.test | 10 | 0.001254s | 0.001239s | 0.001215s | byte equality observed |
| inverse_q_test.test | 9 | 0.001172s | 0.001141s | 0.001246s | byte equality observed |
| mag_q_test.test | 9 | 0.001215s | 0.001166s | 0.001156s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001203s | 0.001188s | 0.001222s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001235s | 0.001216s | 0.001225s | byte equality observed |
| mag_v_test.test | 10 | 0.001194s | 0.001199s | 0.001179s | byte equality observed |
| mat_index_test.test | 10 | 0.001233s | 0.001187s | 0.001196s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001232s | 0.001207s | 0.001210s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001178s | 0.001167s | 0.001173s | byte equality observed |
| math_test.test | 10 | 0.001830s | 0.001749s | 0.001606s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001186s | 0.001203s | 0.001212s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001185s | 0.001196s | 0.001222s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001199s | 0.001232s | 0.001227s | byte equality observed |
| minus_m_test.test | 10 | 0.001208s | 0.001202s | 0.001239s | byte equality observed |
| minus_mm_test.test | 10 | 0.001228s | 0.001218s | 0.001217s | byte equality observed |
| minus_q_test.test | 10 | 0.001226s | 0.001229s | 0.001221s | byte equality observed |
| minus_qq_test.test | 10 | 0.001194s | 0.001231s | 0.001216s | byte equality observed |
| minus_v_test.test | 10 | 0.001212s | 0.001205s | 0.001189s | byte equality observed |
| minus_vv_test.test | 10 | 0.001251s | 0.001187s | 0.001234s | byte equality observed |
| mul_eq_mm_test.test | 9 | 0.001232s | 0.001204s | 0.001154s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001231s | 0.001190s | 0.001232s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001219s | 0.001218s | 0.001198s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001170s | 0.001185s | 0.001209s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001216s | 0.001204s | 0.001162s | byte equality observed |
| mul_mm_test.test | 10 | 0.001200s | 0.001151s | 0.001209s | byte equality observed |
| mul_ms_test.test | 10 | 0.001239s | 0.001201s | 0.001216s | byte equality observed |
| mul_mv_test.test | 10 | 0.001181s | 0.001211s | 0.001218s | byte equality observed |
| mul_qq_test.test | 10 | 0.001194s | 0.001238s | 0.001180s | byte equality observed |
| mul_qs_test.test | 10 | 0.001188s | 0.001224s | 0.001167s | byte equality observed |
| mul_qv_test.test | 10 | 0.001239s | 0.001209s | 0.001191s | byte equality observed |
| mul_sm_test.test | 10 | 0.001197s | 0.001207s | 0.001244s | byte equality observed |
| mul_sv_test.test | 10 | 0.001198s | 0.001188s | 0.001207s | byte equality observed |
| mul_vm_test.test | 10 | 0.001220s | 0.001219s | 0.001209s | byte equality observed |
| mul_vs_test.test | 10 | 0.001205s | 0.001165s | 0.001220s | byte equality observed |
| neg_col_test.test | 10 | 0.001227s | 0.001183s | 0.001246s | byte equality observed |
| neg_row_test.test | 10 | 0.001218s | 0.001221s | 0.001236s | byte equality observed |
| normalize_q_test.test | 10 | 0.001195s | 0.001218s | 0.001188s | byte equality observed |
| normalize_v_test.test | 10 | 0.001192s | 0.001183s | 0.001226s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001221s | 0.001190s | 0.001212s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001241s | 0.001217s | 0.001176s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001198s | 0.001200s | 0.001184s | byte equality observed |
| plus_mm_test.test | 10 | 0.001195s | 0.001158s | 0.001131s | byte equality observed |
| plus_qq_test.test | 10 | 0.001226s | 0.001193s | 0.001182s | byte equality observed |
| plus_vv_test.test | 10 | 0.001224s | 0.001244s | 0.001238s | byte equality observed |
| projection_test.test | 10 | 0.001228s | 0.001197s | 0.001185s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001186s | 0.001198s | 0.001152s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001140s | 0.001157s | 0.001109s | byte equality observed |
| rot_mat_test.test | 1 | 0.044000s | 0.032760s | 0.033770s | byte equality observed |
| rot_quat_test.test | 10 | 0.001123s | 0.001120s | 0.001116s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001125s | 0.001144s | 0.001152s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001222s | 0.001178s | 0.001232s | byte equality observed |
| roty_mat_test.test | 10 | 0.001278s | 0.001193s | 0.001230s | byte equality observed |
| roty_quat_test.test | 10 | 0.001217s | 0.001220s | 0.001165s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001231s | 0.001203s | 0.001262s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001239s | 0.001197s | 0.001184s | byte equality observed |
| row_mat_test.test | 10 | 0.001194s | 0.001230s | 0.001213s | byte equality observed |
| row_test.test | 10 | 0.001188s | 0.001241s | 0.001217s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001241s | 0.001234s | 0.001211s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001180s | 0.001182s | 0.001215s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001134s | 0.001123s | 0.001227s | byte equality observed |
| slerp_test.test | 2 | 0.016682s | 0.014276s | 0.016751s | byte equality observed |
| swap_cols_test.test | 10 | 0.001109s | 0.001085s | 0.001243s | byte equality observed |
| swap_rows_test.test | 10 | 0.001125s | 0.001155s | 0.001351s | byte equality observed |
| swizzle2_test.test | 10 | 0.001226s | 0.001195s | 0.001345s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001202s | 0.001212s | 0.001368s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001219s | 0.001202s | 0.001439s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001221s | 0.001214s | 0.001421s | byte equality observed |
| swizzle3_test.test | 10 | 0.001236s | 0.001216s | 0.001368s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001219s | 0.001192s | 0.001441s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001199s | 0.001151s | 0.001440s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001179s | 0.001147s | 0.001439s | byte equality observed |
| swizzle4_test.test | 10 | 0.001196s | 0.001184s | 0.001415s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001206s | 0.001215s | 0.001436s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001214s | 0.001201s | 0.001423s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001174s | 0.001165s | 0.001403s | byte equality observed |
| to_string_test.test | 10 | 0.001266s | 0.001182s | 0.001467s | byte equality observed |
| transform_test.test | 10 | 0.001201s | 0.001206s | 0.001371s | byte equality observed |
| translation_mat_test.test | 10 | 0.001233s | 0.001213s | 0.001389s | byte equality observed |
| translation_test.test | 10 | 0.001273s | 0.001174s | 0.001407s | byte equality observed |
| transpose_test.test | 10 | 0.001229s | 0.001204s | 0.001406s | byte equality observed |
| vec_index_test.test | 10 | 0.001262s | 0.001309s | 0.001373s | byte equality observed |
| vec_register_test.test | 10 | 0.001271s | 0.001262s | 0.001416s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001243s | 0.001280s | 0.001441s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001298s | 0.001317s | 0.001438s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001359s | 0.001344s | 0.001376s | byte equality observed |
| zero_mat_test.test | 10 | 0.001385s | 0.001389s | 0.001415s | byte equality observed |
| zero_quat_test.test | 10 | 0.001373s | 0.001379s | 0.001401s | byte equality observed |
| zero_vec_test.test | 10 | 0.001409s | 0.001394s | 0.001419s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
