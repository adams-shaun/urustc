# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.344485 | 0.880885 | 1.234642 | 0.002564 | 0.002624 | 0.002624 |
| mat_traits_array_test.test | RUN | 0.265647 | 0.904566 | 0.959609 | 0.001462 | 0.001671 | 0.001778 |
| mat_traits_std_array_test.test | RUN | 0.267309 | 0.690568 | 1.005202 | 0.001811 | 0.001710 | 0.001602 |
| vec_traits_array_test.test | RUN | 0.237295 | 0.678263 | 0.828259 | 0.001790 | 0.001825 | 0.001756 |
| vec_traits_gnuc_test.test | RUN | 0.446985 | 0.889851 | 1.641619 | 0.001851 | 0.002038 | 0.001944 |
| vec_traits_std_array_test.test | RUN | 0.237937 | 0.545044 | 0.825554 | 0.001894 | 0.001818 | 0.001769 |
| quat_traits_array_test.test | RUN | 0.234492 | 0.748925 | 0.825782 | 0.001766 | 0.001340 | 0.001339 |
| quat_traits_std_array_test.test | RUN | 0.236519 | 0.562168 | 0.845007 | 0.001794 | 0.001926 | 0.001838 |
| access_m_test.test | RUN | 0.377417 | 1.351525 | 1.829815 | 0.001764 | 0.002032 | 0.001591 |
| access_m_fail1.test | COMPILE_FAIL | 0.037319 | 0.061116 | 0.131799 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.037025 | 0.060499 | 0.132374 | — | — | — |
| access_q_test.test | RUN | 0.315262 | 0.689193 | 0.991276 | 0.001744 | 0.001996 | 0.002058 |
| access_q_fail.test | COMPILE_FAIL | 0.028334 | 0.044510 | 0.096179 | — | — | — |
| access_v_test.test | RUN | 0.317722 | 0.690173 | 1.051483 | 0.001772 | 0.002012 | 0.001761 |
| access_v_fail1.test | COMPILE_FAIL | 0.025379 | 0.038960 | 0.086457 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.026343 | 0.043728 | 0.086501 | — | — | — |
| assign_test.test | RUN | 0.464810 | 1.105644 | 1.888790 | 0.001842 | 0.002112 | 0.001964 |
| to_string_test.test | RUN | 0.544743 | 1.759012 | 10.192528 | 0.001718 | 0.002032 | 0.002071 |
| cmp_vv_test.test | RUN | 0.380509 | 0.902384 | 1.342540 | 0.001863 | 0.001874 | 0.001710 |
| cross_test.test | RUN | 0.381955 | 0.806457 | 1.321178 | 0.001830 | 0.002158 | 0.001674 |
| div_eq_vs_test.test | RUN | 0.352725 | 0.767585 | 1.210575 | 0.001934 | 0.002030 | 0.001868 |
| div_vs_test.test | RUN | 0.369860 | 0.886374 | 1.370892 | 0.001964 | 0.001773 | 0.001676 |
| dot_vv_test.test | RUN | 0.359201 | 0.834597 | 1.292503 | 0.001688 | 0.001807 | 0.001670 |
| eq_vv_test.test | RUN | 0.387448 | 0.957165 | 1.280420 | 0.001825 | 0.001927 | 0.002039 |
| mag_v_test.test | RUN | 0.353330 | 0.777806 | 1.248728 | 0.002039 | 0.001960 | 0.001926 |
| mag_sqr_v_test.test | RUN | 0.354397 | 0.770614 | 1.248317 | 0.001710 | 0.002128 | 0.001633 |
| minus_v_test.test | RUN | 0.360313 | 0.902393 | 1.243047 | 0.001720 | 0.002118 | 0.001791 |
| minus_eq_vv_test.test | RUN | 0.362603 | 0.843810 | 1.303459 | 0.001358 | 0.001934 | 0.001798 |
| minus_vv_test.test | RUN | 0.375132 | 0.942457 | 1.336178 | 0.002010 | 0.002122 | 0.001668 |
| mul_eq_vs_test.test | RUN | 0.363875 | 0.790117 | 1.212073 | 0.001904 | 0.002136 | 0.001966 |
| mul_vs_test.test | RUN | 0.390402 | 0.934857 | 1.397818 | 0.001900 | 0.002113 | 0.001764 |
| mul_sv_test.test | RUN | 0.375995 | 0.942797 | 1.396460 | 0.001776 | 0.002012 | 0.001630 |
| mul_vm_test.test | RUN | 0.522351 | 1.703240 | 1.920159 | 0.001788 | 0.002174 | 0.001516 |
| normalize_v_test.test | RUN | 0.378015 | 1.094049 | 1.395078 | 0.001736 | 0.002020 | 0.001874 |
| plus_eq_vv_test.test | RUN | 0.371704 | 0.910357 | 1.317814 | 0.001724 | 0.002164 | 0.001546 |
| plus_vv_test.test | RUN | 0.369089 | 0.921114 | 1.322299 | 0.001560 | 0.002235 | 0.002038 |
| scalar_cast_v_test.test | RUN | 0.343705 | 0.711461 | 1.132440 | 0.001652 | 0.002028 | 0.001476 |
| vec_index_test.test | RUN | 0.300690 | 0.728287 | 1.080175 | 0.001923 | 0.001966 | 0.001844 |
| vec_register_test.test | RUN | 0.200177 | 0.639168 | 0.771953 | 0.002078 | 0.002151 | 0.001625 |
| cmp_mm_test.test | RUN | 0.610804 | 2.032361 | 2.589696 | 0.002032 | 0.002064 | 0.002134 |
| determinant_test.test | RUN | 0.417204 | 1.028869 | 1.444736 | 0.002070 | 0.002118 | 0.002060 |
| div_eq_ms_test.test | RUN | 0.416777 | 0.982708 | 1.645005 | 0.001782 | 0.001990 | 0.001950 |
| div_ms_test.test | RUN | 0.482182 | 1.545454 | 2.012726 | 0.001693 | 0.002116 | 0.002103 |
| eq_mm_test.test | RUN | 0.591022 | 1.888769 | 2.465851 | 0.002048 | 0.001974 | 0.001858 |
| minus_m_test.test | RUN | 0.478753 | 1.492257 | 1.873054 | 0.001873 | 0.001878 | 0.002067 |
| minus_eq_mm_test.test | RUN | 0.455591 | 1.389860 | 1.769094 | 0.001744 | 0.002073 | 0.001879 |
| minus_mm_test.test | RUN | 0.501452 | 1.776592 | 2.117156 | 0.001926 | 0.002064 | 0.002009 |
| mul_eq_mm_test.test | RUN | 0.428948 | 1.321995 | 1.613153 | 0.002000 | 0.002050 | 0.001870 |
| mul_eq_ms_test.test | RUN | 0.428944 | 0.963603 | 1.707877 | 0.002112 | 0.001924 | 0.001994 |
| mul_mm_test.test | RUN | 0.622108 | 2.911364 | 2.653563 | 0.001886 | 0.001761 | 0.002027 |
| mul_ms_test.test | RUN | 0.493143 | 1.548263 | 2.034952 | 0.002046 | 0.002101 | 0.001859 |
| mul_sm_test.test | RUN | 0.492572 | 1.538733 | 2.067188 | 0.002196 | 0.002148 | 0.002042 |
| mul_mv_test.test | RUN | 0.517267 | 1.646501 | 2.074430 | 0.001975 | 0.001789 | 0.002098 |
| inverse_m_test.test | RUN | 0.646273 | 2.931045 | 2.782444 | 0.002112 | 0.001932 | 0.001962 |
| plus_eq_mm_test.test | RUN | 0.478990 | 1.431115 | 1.763991 | 0.001976 | 0.001980 | 0.002076 |
| plus_mm_test.test | RUN | 0.509549 | 1.766702 | 2.125655 | 0.001911 | 0.002076 | 0.002036 |
| scalar_cast_m_test.test | RUN | 0.395463 | 0.814322 | 1.357172 | 0.001892 | 0.002087 | 0.001810 |
| mat_index_test.test | RUN | 0.321627 | 0.765542 | 1.139895 | 0.002024 | 0.001887 | 0.002166 |
| cmp_qq_test.test | RUN | 0.357877 | 0.721453 | 1.160846 | 0.001958 | 0.001965 | 0.002062 |
| conjugate_test.test | RUN | 0.347997 | 0.750120 | 1.183626 | 0.001789 | 0.001940 | 0.002162 |
| normalize_q_test.test | RUN | 0.358378 | 0.833073 | 1.184113 | 0.002146 | 0.001757 | 0.002012 |
| div_eq_qs_test.test | RUN | 0.349398 | 0.701308 | 1.151377 | 0.001825 | 0.001750 | 0.002086 |
| div_qs_test.test | RUN | 0.348780 | 0.756560 | 1.188133 | 0.001989 | 0.001936 | 0.002148 |
| dot_qq_test.test | RUN | 0.352264 | 0.726647 | 1.164383 | 0.002014 | 0.002110 | 0.001994 |
| eq_qq_test.test | RUN | 0.350696 | 0.773030 | 1.200889 | 0.001824 | 0.001909 | 0.002149 |
| inverse_q_test.test | RUN | 0.413434 | 0.981333 | 1.485643 | 0.001950 | 0.001767 | 0.002060 |
| mag_q_test.test | RUN | 0.353107 | 0.759291 | 1.083121 | 0.002044 | 0.001860 | 0.002004 |
| mag_sqr_q_test.test | RUN | 0.347489 | 0.737341 | 1.167896 | 0.002291 | 0.001998 | 0.002056 |
| minus_q_test.test | RUN | 0.358629 | 0.759393 | 1.145619 | 0.001746 | 0.001850 | 0.002109 |
| minus_eq_qq_test.test | RUN | 0.344375 | 0.738973 | 1.153969 | 0.001825 | 0.002128 | 0.001849 |
| minus_qq_test.test | RUN | 0.349101 | 0.759272 | 1.179186 | 0.001902 | 0.002203 | 0.001890 |
| mul_eq_qs_test.test | RUN | 0.355276 | 0.698387 | 1.132470 | 0.002078 | 0.002146 | 0.001638 |
| mul_qs_test.test | RUN | 0.351638 | 0.756762 | 1.195758 | 0.002102 | 0.002142 | 0.002036 |
| mul_qv_test.test | RUN | 0.456092 | 1.041635 | 1.531014 | 0.001979 | 0.002274 | 0.002063 |
| mul_qq_test.test | RUN | 0.408820 | 1.041620 | 1.456445 | 0.002060 | 0.001865 | 0.001984 |
| mul_eq_qq_test.test | RUN | 0.421951 | 1.039946 | 1.459284 | 0.001974 | 0.002164 | 0.001732 |
| plus_eq_qq_test.test | RUN | 0.355478 | 0.732741 | 1.201459 | 0.001712 | 0.001894 | 0.001622 |
| plus_qq_test.test | RUN | 0.350493 | 0.749456 | 1.157978 | 0.001892 | 0.002071 | 0.002002 |
| scalar_cast_q_test.test | RUN | 0.344048 | 0.701108 | 1.153346 | 0.001974 | 0.001972 | 0.002090 |
| slerp_test.test | RUN | 0.369089 | 1.445781 | 1.427250 | 0.024071 | 0.019972 | 0.020884 |
| convert_to_test.test | RUN | 0.494669 | 1.331585 | 2.115030 | 0.002094 | 0.001874 | 0.002043 |
| rot_mat_test.test | RUN | 0.832750 | 5.797215 | 6.041737 | 0.072861 | 0.053070 | 0.051123 |
| rot_quat_test.test | RUN | 0.428254 | 1.204905 | 1.564524 | 0.001952 | 0.002080 | 0.001834 |
| rotx_mat_test.test | RUN | 0.452349 | 1.553855 | 1.942441 | 0.001944 | 0.002210 | 0.001863 |
| rotx_quat_test.test | RUN | 0.419122 | 1.042923 | 1.435928 | 0.001859 | 0.001956 | 0.002174 |
| roty_mat_test.test | RUN | 0.440649 | 1.566462 | 1.856562 | 0.002012 | 0.002002 | 0.001837 |
| roty_quat_test.test | RUN | 0.416057 | 1.019460 | 1.306196 | 0.001906 | 0.002180 | 0.001816 |
| rotz_mat_test.test | RUN | 0.468444 | 1.791422 | 2.050684 | 0.001787 | 0.002040 | 0.001804 |
| rotz_quat_test.test | RUN | 0.411490 | 1.008979 | 1.382592 | 0.001825 | 0.002132 | 0.002164 |
| zero_vec_test.test | RUN | 0.362983 | 0.891216 | 1.161058 | 0.001956 | 0.001714 | 0.001881 |
| zero_mat_test.test | RUN | 0.448803 | 1.426566 | 1.689066 | 0.002188 | 0.001946 | 0.001768 |
| zero_quat_test.test | RUN | 0.345680 | 0.728976 | 1.186342 | 0.001883 | 0.001937 | 0.001628 |
| identity_mat_test.test | RUN | 0.421871 | 1.068427 | 1.492625 | 0.001998 | 0.002009 | 0.001662 |
| identity_quat_test.test | RUN | 0.357174 | 0.702885 | 1.191465 | 0.002056 | 0.002012 | 0.001626 |
| col_test.test | RUN | 0.663633 | 2.250884 | 3.269910 | 0.001992 | 0.001798 | 0.002012 |
| col_mat_test.test | RUN | 0.426649 | 1.012830 | 1.573704 | 0.001916 | 0.002157 | 0.001839 |
| neg_col_test.test | RUN | 0.483764 | 1.446067 | 1.973345 | 0.001846 | 0.002077 | 0.001922 |
| neg_row_test.test | RUN | 0.517738 | 1.433678 | 1.997483 | 0.001928 | 0.001992 | 0.002038 |
| del_col_test.test | RUN | 0.494428 | 1.637344 | 2.015778 | 0.001952 | 0.001970 | 0.002084 |
| del_row_test.test | RUN | 0.507886 | 1.547171 | 2.028874 | 0.002112 | 0.002023 | 0.002077 |
| del_row_col_test.test | RUN | 0.687101 | 2.889024 | 3.920996 | 0.002051 | 0.002001 | 0.001829 |
| swap_cols_test.test | RUN | 0.863664 | 3.875292 | 4.536446 | 0.001978 | 0.002189 | 0.002009 |
| swap_rows_test.test | RUN | 0.907856 | 4.140866 | 4.512205 | 0.001972 | 0.001873 | 0.002054 |
| diag_test.test | RUN | 0.442985 | 1.066798 | 1.749507 | 0.002048 | 0.002034 | 0.001961 |
| diag_mat_test.test | RUN | 0.451497 | 1.086018 | 1.567281 | 0.001903 | 0.001958 | 0.001868 |
| row_test.test | RUN | 0.662392 | 2.265405 | 3.139379 | 0.001916 | 0.002062 | 0.001844 |
| row_mat_test.test | RUN | 0.430254 | 0.980734 | 1.585693 | 0.002020 | 0.001696 | 0.001788 |
| transpose_test.test | RUN | 0.508523 | 1.536705 | 2.016255 | 0.001755 | 0.002174 | 0.001422 |
| translation_test.test | RUN | 0.396887 | 0.979272 | 1.551174 | 0.001913 | 0.001769 | 0.002038 |
| translation_mat_test.test | RUN | 0.444235 | 1.019885 | 1.650847 | 0.001769 | 0.001939 | 0.002118 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.155850 | 0.284841 | 0.516653 | — | — | — |
| swizzle2_test2.test | RUN | 0.190905 | 0.417973 | 0.618069 | 0.001640 | 0.001988 | 0.001852 |
| swizzle2_test3.test | RUN | 0.182948 | 0.428955 | 0.631845 | 0.001698 | 0.002148 | 0.001886 |
| swizzle2_test4.test | RUN | 0.188503 | 0.416929 | 0.601886 | 0.001808 | 0.002114 | 0.001677 |
| swizzle2_test.test | RUN | 0.598334 | 1.188103 | 2.177623 | 0.002008 | 0.002068 | 0.002089 |
| swizzle3_test2.test | RUN | 0.211591 | 0.448932 | 0.735671 | 0.001852 | 0.002182 | 0.001822 |
| swizzle3_test3.test | RUN | 0.211775 | 0.439399 | 0.683269 | 0.001804 | 0.002084 | 0.002006 |
| swizzle3_test4.test | RUN | 0.214736 | 0.434954 | 0.692628 | 0.001756 | 0.002025 | 0.002056 |
| swizzle3_test.test | RUN | 0.594840 | 1.191513 | 2.175516 | 0.001702 | 0.001834 | 0.002074 |
| swizzle4_test2.test | RUN | 0.359863 | 0.654111 | 1.247605 | 0.001823 | 0.002110 | 0.002076 |
| swizzle4_test3.test | RUN | 0.357473 | 0.701681 | 1.251242 | 0.001754 | 0.001965 | 0.002237 |
| swizzle4_test4.test | RUN | 0.367413 | 0.657299 | 1.293707 | 0.002002 | 0.001940 | 0.002103 |
| swizzle4_test.test | RUN | 0.602114 | 1.315698 | 2.162782 | 0.001807 | 0.001937 | 0.002177 |
| deduce_scalar_test.test | COMPILE | 0.029623 | 0.060577 | 0.110279 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.233254 | 0.509585 | 0.722683 | 0.002034 | 0.001722 | 0.002042 |
| deduce_scalar_mv_test.test | RUN | 0.279100 | 0.566878 | 0.914813 | 0.001843 | 0.001948 | 0.002073 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.026006 | 0.039007 | 0.084058 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.026616 | 0.056345 | 0.091134 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.024061 | 0.055658 | 0.088191 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.026028 | 0.051145 | 0.094550 | — | — | — |
| interop_test.test | RUN | 0.232196 | 0.718545 | 1.351558 | 0.000695 | 0.000789 | 0.002018 |
| transform_test.test | RUN | 0.502618 | 1.067074 | 1.558455 | 0.001558 | 0.001450 | 0.001414 |
| projection_test.test | RUN | 0.340693 | 0.674048 | 1.265331 | 0.001643 | 0.001529 | 0.001524 |
| scalar_traits_test.test | COMPILE | 0.028321 | 0.056088 | 0.095283 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.972× | 0.961×, 0.983× | 1.018× |
| clang | 0.971× | 0.959×, 0.983× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001190s | 0.001215s | 0.001181s | byte equality observed |
| access_q_test.test | 10 | 0.001180s | 0.001176s | 0.001223s | byte equality observed |
| access_v_test.test | 10 | 0.001193s | 0.001246s | 0.001218s | byte equality observed |
| assign_test.test | 10 | 0.001198s | 0.001246s | 0.001196s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001203s | 0.001245s | 0.001247s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001200s | 0.001172s | 0.001183s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001245s | 0.001208s | 0.001231s | byte equality observed |
| col_mat_test.test | 9 | 0.001218s | 0.001207s | 0.001172s | byte equality observed |
| col_test.test | 10 | 0.001225s | 0.001240s | 0.001180s | byte equality observed |
| conjugate_test.test | 8 | 0.001232s | 0.001199s | 0.001207s | byte equality observed |
| convert_to_test.test | 10 | 0.001223s | 0.001225s | 0.001265s | byte equality observed |
| cross_test.test | 9 | 0.001221s | 0.001206s | 0.001204s | byte equality observed |
| deduce_scalar_mq_test.test | 9 | 0.001216s | 0.001239s | 0.001274s | byte equality observed |
| deduce_scalar_mv_test.test | 9 | 0.001223s | 0.001259s | 0.001194s | byte equality observed |
| del_col_test.test | 10 | 0.001237s | 0.001256s | 0.001181s | byte equality observed |
| del_row_col_test.test | 10 | 0.001232s | 0.001224s | 0.001201s | byte equality observed |
| del_row_test.test | 10 | 0.001228s | 0.001242s | 0.001188s | byte equality observed |
| determinant_test.test | 10 | 0.001206s | 0.001219s | 0.001206s | byte equality observed |
| diag_mat_test.test | 10 | 0.001190s | 0.001239s | 0.001245s | byte equality observed |
| diag_test.test | 10 | 0.001175s | 0.001201s | 0.001217s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001177s | 0.001209s | 0.001184s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001253s | 0.001244s | 0.001242s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001220s | 0.001248s | 0.001242s | byte equality observed |
| div_ms_test.test | 10 | 0.001248s | 0.001229s | 0.001227s | byte equality observed |
| div_qs_test.test | 10 | 0.001184s | 0.001230s | 0.001199s | byte equality observed |
| div_vs_test.test | 10 | 0.001198s | 0.001219s | 0.001263s | byte equality observed |
| dot_qq_test.test | 10 | 0.001257s | 0.001200s | 0.001212s | byte equality observed |
| dot_vv_test.test | 10 | 0.001203s | 0.001274s | 0.001256s | byte equality observed |
| eq_mm_test.test | 10 | 0.001220s | 0.001229s | 0.001224s | byte equality observed |
| eq_qq_test.test | 10 | 0.001200s | 0.001197s | 0.001184s | byte equality observed |
| eq_vv_test.test | 10 | 0.001204s | 0.001230s | 0.001194s | byte equality observed |
| identity_mat_test.test | 10 | 0.001210s | 0.001268s | 0.001190s | byte equality observed |
| identity_quat_test.test | 10 | 0.001211s | 0.001227s | 0.001181s | byte equality observed |
| interop_test.test | 10 | 0.000562s | 0.000577s | 0.001180s | byte equality observed |
| inverse_m_test.test | 10 | 0.001268s | 0.001289s | 0.001242s | byte equality observed |
| inverse_q_test.test | 10 | 0.001218s | 0.001235s | 0.001166s | byte equality observed |
| mag_q_test.test | 10 | 0.001213s | 0.001184s | 0.001222s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001192s | 0.001208s | 0.001283s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001200s | 0.001220s | 0.001248s | byte equality observed |
| mag_v_test.test | 10 | 0.001240s | 0.001227s | 0.001185s | byte equality observed |
| mat_index_test.test | 10 | 0.001211s | 0.001172s | 0.001189s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001180s | 0.001221s | 0.001229s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001158s | 0.001190s | 0.001169s | byte equality observed |
| math_test.test | 10 | 0.001803s | 0.001749s | 0.001622s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001227s | 0.001194s | 0.001221s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001205s | 0.001253s | 0.001218s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001211s | 0.001284s | 0.001224s | byte equality observed |
| minus_m_test.test | 10 | 0.001196s | 0.001232s | 0.001244s | byte equality observed |
| minus_mm_test.test | 10 | 0.001250s | 0.001240s | 0.001223s | byte equality observed |
| minus_q_test.test | 10 | 0.001233s | 0.001201s | 0.001189s | byte equality observed |
| minus_qq_test.test | 10 | 0.001224s | 0.001190s | 0.001185s | byte equality observed |
| minus_v_test.test | 10 | 0.001228s | 0.001178s | 0.001233s | byte equality observed |
| minus_vv_test.test | 10 | 0.001266s | 0.001198s | 0.001202s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001215s | 0.001227s | 0.001191s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001227s | 0.001193s | 0.001236s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001216s | 0.001232s | 0.001182s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001234s | 0.001249s | 0.001172s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001226s | 0.001255s | 0.001205s | byte equality observed |
| mul_mm_test.test | 10 | 0.001212s | 0.001241s | 0.001239s | byte equality observed |
| mul_ms_test.test | 10 | 0.001215s | 0.001193s | 0.001279s | byte equality observed |
| mul_mv_test.test | 10 | 0.001222s | 0.001278s | 0.001284s | byte equality observed |
| mul_qq_test.test | 10 | 0.001225s | 0.001227s | 0.001291s | byte equality observed |
| mul_qs_test.test | 10 | 0.001270s | 0.001272s | 0.001327s | byte equality observed |
| mul_qv_test.test | 10 | 0.001271s | 0.001226s | 0.001319s | byte equality observed |
| mul_sm_test.test | 10 | 0.001213s | 0.001190s | 0.001305s | byte equality observed |
| mul_sv_test.test | 10 | 0.001208s | 0.001140s | 0.001359s | byte equality observed |
| mul_vm_test.test | 10 | 0.001201s | 0.001162s | 0.001420s | byte equality observed |
| mul_vs_test.test | 10 | 0.001207s | 0.001217s | 0.001387s | byte equality observed |
| neg_col_test.test | 10 | 0.001195s | 0.001206s | 0.001428s | byte equality observed |
| neg_row_test.test | 10 | 0.001256s | 0.001252s | 0.001444s | byte equality observed |
| normalize_q_test.test | 10 | 0.001274s | 0.001220s | 0.001408s | byte equality observed |
| normalize_v_test.test | 10 | 0.001238s | 0.001232s | 0.001445s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001261s | 0.001198s | 0.001420s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001226s | 0.001242s | 0.001410s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001246s | 0.001262s | 0.001453s | byte equality observed |
| plus_mm_test.test | 10 | 0.001239s | 0.001257s | 0.001417s | byte equality observed |
| plus_qq_test.test | 10 | 0.001209s | 0.001254s | 0.001422s | byte equality observed |
| plus_vv_test.test | 10 | 0.001197s | 0.001194s | 0.001453s | byte equality observed |
| projection_test.test | 10 | 0.001223s | 0.001297s | 0.001438s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001207s | 0.001354s | 0.001439s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001186s | 0.001288s | 0.001390s | byte equality observed |
| rot_mat_test.test | 1 | 0.048225s | 0.048549s | 0.043031s | byte equality observed |
| rot_quat_test.test | 10 | 0.001123s | 0.001393s | 0.001405s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001166s | 0.001415s | 0.001419s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001275s | 0.001358s | 0.001421s | byte equality observed |
| roty_mat_test.test | 10 | 0.001313s | 0.001384s | 0.001462s | byte equality observed |
| roty_quat_test.test | 10 | 0.001333s | 0.001394s | 0.001460s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001438s | 0.001385s | 0.001422s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001417s | 0.001462s | 0.001444s | byte equality observed |
| row_mat_test.test | 10 | 0.001411s | 0.001402s | 0.001406s | byte equality observed |
| row_test.test | 10 | 0.001454s | 0.001438s | 0.001415s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001449s | 0.001422s | 0.001436s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001458s | 0.001367s | 0.001406s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001404s | 0.001376s | 0.001403s | byte equality observed |
| slerp_test.test | 2 | 0.022859s | 0.017773s | 0.019629s | byte equality observed |
| swap_cols_test.test | 10 | 0.001410s | 0.001378s | 0.001402s | byte equality observed |
| swap_rows_test.test | 10 | 0.001395s | 0.001380s | 0.001406s | byte equality observed |
| swizzle2_test.test | 10 | 0.001408s | 0.001406s | 0.001395s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001394s | 0.001393s | 0.001396s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001414s | 0.001415s | 0.001427s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001437s | 0.001431s | 0.001446s | byte equality observed |
| swizzle3_test.test | 9 | 0.001447s | 0.001433s | 0.001435s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001421s | 0.001409s | 0.001469s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001442s | 0.001450s | 0.001439s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001434s | 0.001463s | 0.001445s | byte equality observed |
| swizzle4_test.test | 10 | 0.001435s | 0.001412s | 0.001450s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001428s | 0.001438s | 0.001426s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001429s | 0.001415s | 0.001450s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001422s | 0.001427s | 0.001434s | byte equality observed |
| to_string_test.test | 10 | 0.001458s | 0.001481s | 0.001481s | byte equality observed |
| transform_test.test | 10 | 0.001433s | 0.001463s | 0.001473s | byte equality observed |
| translation_mat_test.test | 10 | 0.001429s | 0.001465s | 0.001437s | byte equality observed |
| translation_test.test | 10 | 0.001428s | 0.001435s | 0.001438s | byte equality observed |
| transpose_test.test | 10 | 0.001432s | 0.001460s | 0.001469s | byte equality observed |
| vec_index_test.test | 10 | 0.001439s | 0.001480s | 0.001451s | byte equality observed |
| vec_register_test.test | 10 | 0.001447s | 0.001454s | 0.001477s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001446s | 0.001458s | 0.001438s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001436s | 0.001444s | 0.001448s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001426s | 0.001438s | 0.001398s | byte equality observed |
| zero_mat_test.test | 10 | 0.001422s | 0.001444s | 0.001451s | byte equality observed |
| zero_quat_test.test | 10 | 0.001443s | 0.001421s | 0.001450s | byte equality observed |
| zero_vec_test.test | 10 | 0.001449s | 0.001415s | 0.001403s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
