# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.211170 | 0.565223 | 0.580565 | 0.001760 | 0.001974 | 0.002314 |
| mat_traits_array_test.test | RUN | 0.169304 | 0.542684 | 0.450820 | 0.001503 | 0.001602 | 0.001288 |
| mat_traits_std_array_test.test | RUN | 0.170518 | 0.430050 | 0.451158 | 0.001783 | 0.001631 | 0.001567 |
| vec_traits_array_test.test | RUN | 0.148371 | 0.431890 | 0.385642 | 0.001382 | 0.001524 | 0.001377 |
| vec_traits_gnuc_test.test | RUN | 0.270785 | 0.520944 | 0.745887 | 0.001751 | 0.001858 | 0.001761 |
| vec_traits_std_array_test.test | RUN | 0.153702 | 0.338667 | 0.400186 | 0.001688 | 0.001790 | 0.001801 |
| quat_traits_array_test.test | RUN | 0.151651 | 0.446915 | 0.405474 | 0.001542 | 0.001615 | 0.001609 |
| quat_traits_std_array_test.test | RUN | 0.151189 | 0.348952 | 0.401405 | 0.001602 | 0.001662 | 0.001794 |
| access_m_test.test | RUN | 0.246382 | 0.825195 | 0.896571 | 0.001530 | 0.001827 | 0.001772 |
| access_m_fail1.test | COMPILE_FAIL | 0.023240 | 0.035258 | 0.064373 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.022549 | 0.035735 | 0.060248 | — | — | — |
| access_q_test.test | RUN | 0.199787 | 0.434577 | 0.510557 | 0.001514 | 0.001572 | 0.001717 |
| access_q_fail.test | COMPILE_FAIL | 0.018513 | 0.031808 | 0.054466 | — | — | — |
| access_v_test.test | RUN | 0.201240 | 0.457408 | 0.525372 | 0.001564 | 0.001761 | 0.001467 |
| access_v_fail1.test | COMPILE_FAIL | 0.015957 | 0.028039 | 0.050273 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.016114 | 0.028495 | 0.049538 | — | — | — |
| assign_test.test | RUN | 0.286568 | 0.692152 | 0.950104 | 0.001672 | 0.001823 | 0.001836 |
| to_string_test.test | RUN | 0.344084 | 1.172281 | 6.090880 | 0.001619 | 0.001860 | 0.001832 |
| cmp_vv_test.test | RUN | 0.235695 | 0.580012 | 0.646015 | 0.001572 | 0.002048 | 0.001780 |
| cross_test.test | RUN | 0.237294 | 0.526835 | 0.647132 | 0.001452 | 0.001968 | 0.001456 |
| div_eq_vs_test.test | RUN | 0.221813 | 0.518802 | 0.646236 | 0.001732 | 0.001520 | 0.001828 |
| div_vs_test.test | RUN | 0.237493 | 0.600666 | 0.687431 | 0.001487 | 0.001850 | 0.001800 |
| dot_vv_test.test | RUN | 0.223650 | 0.543452 | 0.601005 | 0.001448 | 0.001534 | 0.001661 |
| eq_vv_test.test | RUN | 0.236054 | 0.591125 | 0.716617 | 0.001509 | 0.001596 | 0.001588 |
| mag_v_test.test | RUN | 0.226907 | 0.492556 | 0.577751 | 0.001772 | 0.001841 | 0.001885 |
| mag_sqr_v_test.test | RUN | 0.223104 | 0.492925 | 0.624749 | 0.001600 | 0.001874 | 0.001564 |
| minus_v_test.test | RUN | 0.233307 | 0.572460 | 0.633217 | 0.001467 | 0.001910 | 0.001904 |
| minus_eq_vv_test.test | RUN | 0.230472 | 0.575463 | 0.670034 | 0.001453 | 0.001932 | 0.001974 |
| minus_vv_test.test | RUN | 0.235407 | 0.637811 | 0.698159 | 0.001521 | 0.001766 | 0.001823 |
| mul_eq_vs_test.test | RUN | 0.221827 | 0.510346 | 0.659257 | 0.001579 | 0.001723 | 0.001633 |
| mul_vs_test.test | RUN | 0.238123 | 0.633507 | 0.674512 | 0.001777 | 0.001921 | 0.001974 |
| mul_sv_test.test | RUN | 0.234875 | 0.619263 | 0.707545 | 0.001480 | 0.001956 | 0.001906 |
| mul_vm_test.test | RUN | 0.309487 | 1.062471 | 1.073334 | 0.001532 | 0.001498 | 0.001876 |
| normalize_v_test.test | RUN | 0.235286 | 0.739061 | 0.662232 | 0.001928 | 0.001584 | 0.001699 |
| plus_eq_vv_test.test | RUN | 0.228561 | 0.587815 | 0.646823 | 0.001518 | 0.001649 | 0.001890 |
| plus_vv_test.test | RUN | 0.238670 | 0.652616 | 0.692927 | 0.001436 | 0.001842 | 0.001851 |
| scalar_cast_v_test.test | RUN | 0.223811 | 0.479322 | 0.605110 | 0.001655 | 0.001685 | 0.001600 |
| vec_index_test.test | RUN | 0.195139 | 0.486415 | 0.529976 | 0.001273 | 0.001436 | 0.001611 |
| vec_register_test.test | RUN | 0.126904 | 0.436215 | 0.389806 | 0.002104 | 0.001538 | 0.001794 |
| cmp_mm_test.test | RUN | 0.382224 | 1.270567 | 1.396550 | 0.001850 | 0.001514 | 0.001934 |
| determinant_test.test | RUN | 0.262115 | 0.675868 | 0.747813 | 0.001866 | 0.001568 | 0.001698 |
| div_eq_ms_test.test | RUN | 0.260238 | 0.614209 | 0.847036 | 0.001669 | 0.001756 | 0.001879 |
| div_ms_test.test | RUN | 0.303301 | 0.962636 | 1.051886 | 0.001515 | 0.001814 | 0.001732 |
| eq_mm_test.test | RUN | 0.353681 | 1.186785 | 1.377394 | 0.002358 | 0.001831 | 0.001787 |
| minus_m_test.test | RUN | 0.317097 | 0.979696 | 1.005312 | 0.001798 | 0.001579 | 0.001893 |
| minus_eq_mm_test.test | RUN | 0.300627 | 0.899571 | 0.942735 | 0.001525 | 0.001854 | 0.001638 |
| minus_mm_test.test | RUN | 0.327122 | 1.139772 | 1.099298 | 0.001735 | 0.001838 | 0.002126 |
| mul_eq_mm_test.test | RUN | 0.280437 | 0.825265 | 0.832006 | 0.001764 | 0.001718 | 0.001788 |
| mul_eq_ms_test.test | RUN | 0.269808 | 0.624227 | 0.832045 | 0.001534 | 0.001790 | 0.001852 |
| mul_mm_test.test | RUN | 0.398053 | 1.801369 | 1.424819 | 0.001684 | 0.001890 | 0.001606 |
| mul_ms_test.test | RUN | 0.315687 | 0.982567 | 1.088622 | 0.001610 | 0.001881 | 0.001796 |
| mul_sm_test.test | RUN | 0.319819 | 0.978941 | 1.099878 | 0.001966 | 0.001510 | 0.001694 |
| mul_mv_test.test | RUN | 0.327756 | 1.042209 | 1.094736 | 0.001856 | 0.001904 | 0.001958 |
| inverse_m_test.test | RUN | 0.434751 | 1.950588 | 1.576733 | 0.001796 | 0.001762 | 0.001919 |
| plus_eq_mm_test.test | RUN | 0.295737 | 0.927293 | 0.964119 | 0.001612 | 0.001862 | 0.002006 |
| plus_mm_test.test | RUN | 0.324418 | 1.151335 | 1.127205 | 0.001695 | 0.001839 | 0.002004 |
| scalar_cast_m_test.test | RUN | 0.239149 | 0.549054 | 0.696917 | 0.001736 | 0.001919 | 0.002098 |
| mat_index_test.test | RUN | 0.193079 | 0.500270 | 0.599656 | 0.001617 | 0.001441 | 0.001893 |
| cmp_qq_test.test | RUN | 0.209876 | 0.454273 | 0.552480 | 0.001757 | 0.001747 | 0.001964 |
| conjugate_test.test | RUN | 0.215335 | 0.467496 | 0.601366 | 0.001751 | 0.001862 | 0.001813 |
| normalize_q_test.test | RUN | 0.220736 | 0.503328 | 0.618479 | 0.001652 | 0.001537 | 0.001804 |
| div_eq_qs_test.test | RUN | 0.212132 | 0.434139 | 0.576854 | 0.001372 | 0.001807 | 0.001929 |
| div_qs_test.test | RUN | 0.219408 | 0.474725 | 0.591594 | 0.001850 | 0.001896 | 0.001693 |
| dot_qq_test.test | RUN | 0.239814 | 0.453149 | 0.569346 | 0.001968 | 0.001778 | 0.001741 |
| eq_qq_test.test | RUN | 0.243806 | 0.477213 | 0.569768 | 0.001854 | 0.001814 | 0.001925 |
| inverse_q_test.test | RUN | 0.285810 | 0.623891 | 0.743217 | 0.001771 | 0.001567 | 0.001855 |
| mag_q_test.test | RUN | 0.220288 | 0.448902 | 0.569807 | 0.001878 | 0.001810 | 0.001873 |
| mag_sqr_q_test.test | RUN | 0.222117 | 0.467551 | 0.559290 | 0.001734 | 0.001796 | 0.001790 |
| minus_q_test.test | RUN | 0.225573 | 0.462358 | 0.566883 | 0.001921 | 0.001888 | 0.001870 |
| minus_eq_qq_test.test | RUN | 0.219183 | 0.463343 | 0.547295 | 0.001535 | 0.001921 | 0.001812 |
| minus_qq_test.test | RUN | 0.226395 | 0.479554 | 0.577377 | 0.001716 | 0.001709 | 0.001834 |
| mul_eq_qs_test.test | RUN | 0.222848 | 0.455398 | 0.571981 | 0.001684 | 0.002004 | 0.001650 |
| mul_qs_test.test | RUN | 0.229268 | 0.478267 | 0.563746 | 0.001637 | 0.001855 | 0.001869 |
| mul_qv_test.test | RUN | 0.279904 | 0.640929 | 0.744382 | 0.001796 | 0.001919 | 0.001848 |
| mul_qq_test.test | RUN | 0.262036 | 0.661833 | 0.730643 | 0.001848 | 0.001746 | 0.001684 |
| mul_eq_qq_test.test | RUN | 0.260589 | 0.656626 | 0.722120 | 0.001960 | 0.001838 | 0.001658 |
| plus_eq_qq_test.test | RUN | 0.221385 | 0.495588 | 0.551722 | 0.001801 | 0.001934 | 0.001708 |
| plus_qq_test.test | RUN | 0.228547 | 0.480585 | 0.569741 | 0.001848 | 0.001672 | 0.001888 |
| scalar_cast_q_test.test | RUN | 0.217897 | 0.434964 | 0.562153 | 0.001586 | 0.001836 | 0.001659 |
| slerp_test.test | RUN | 0.234898 | 0.896693 | 0.672317 | 0.014952 | 0.012812 | 0.013960 |
| convert_to_test.test | RUN | 0.318615 | 0.813770 | 1.112752 | 0.001828 | 0.001606 | 0.001962 |
| rot_mat_test.test | RUN | 0.482071 | 3.667216 | 3.559634 | 0.039000 | 0.033254 | 0.029726 |
| rot_quat_test.test | RUN | 0.280196 | 0.746431 | 0.766371 | 0.001858 | 0.002004 | 0.001909 |
| rotx_mat_test.test | RUN | 0.294578 | 0.974563 | 1.029230 | 0.001662 | 0.001984 | 0.001995 |
| rotx_quat_test.test | RUN | 0.275653 | 0.655163 | 0.733393 | 0.001803 | 0.001937 | 0.001833 |
| roty_mat_test.test | RUN | 0.292569 | 1.010289 | 1.036961 | 0.001779 | 0.001942 | 0.001636 |
| roty_quat_test.test | RUN | 0.259441 | 0.625456 | 0.712743 | 0.001783 | 0.001955 | 0.001757 |
| rotz_mat_test.test | RUN | 0.289993 | 1.142081 | 0.952466 | 0.001863 | 0.001682 | 0.001798 |
| rotz_quat_test.test | RUN | 0.266113 | 0.651749 | 0.683829 | 0.001746 | 0.001856 | 0.001611 |
| zero_vec_test.test | RUN | 0.228989 | 0.577396 | 0.596472 | 0.001557 | 0.001528 | 0.001418 |
| zero_mat_test.test | RUN | 0.278768 | 0.906777 | 0.833834 | 0.001726 | 0.002029 | 0.001829 |
| zero_quat_test.test | RUN | 0.223590 | 0.482751 | 0.534224 | 0.001523 | 0.001703 | 0.001672 |
| identity_mat_test.test | RUN | 0.266632 | 0.699186 | 0.692407 | 0.001738 | 0.001960 | 0.001768 |
| identity_quat_test.test | RUN | 0.225343 | 0.461597 | 0.544796 | 0.001786 | 0.001879 | 0.001721 |
| col_test.test | RUN | 0.403870 | 1.403156 | 1.617329 | 0.001882 | 0.001950 | 0.001859 |
| col_mat_test.test | RUN | 0.272858 | 0.628945 | 0.719556 | 0.003205 | 0.001888 | 0.001942 |
| neg_col_test.test | RUN | 0.324510 | 0.875054 | 0.958233 | 0.001678 | 0.001941 | 0.001844 |
| neg_row_test.test | RUN | 0.333379 | 0.931953 | 0.968282 | 0.001888 | 0.002008 | 0.001826 |
| del_col_test.test | RUN | 0.323573 | 0.978976 | 1.058507 | 0.001810 | 0.002024 | 0.002052 |
| del_row_test.test | RUN | 0.317687 | 0.944832 | 1.034227 | 0.001784 | 0.001961 | 0.001832 |
| del_row_col_test.test | RUN | 0.434804 | 1.798917 | 1.993861 | 0.001739 | 0.002840 | 0.001703 |
| swap_cols_test.test | RUN | 0.524095 | 2.438377 | 2.443223 | 0.001928 | 0.001742 | 0.001926 |
| swap_rows_test.test | RUN | 0.535911 | 2.549669 | 2.388349 | 0.001595 | 0.002056 | 0.001803 |
| diag_test.test | RUN | 0.272387 | 0.687767 | 0.881416 | 0.001930 | 0.001739 | 0.001854 |
| diag_mat_test.test | RUN | 0.280468 | 0.680580 | 0.789628 | 0.001545 | 0.001992 | 0.001776 |
| row_test.test | RUN | 0.397005 | 1.438133 | 1.680337 | 0.001605 | 0.001956 | 0.001862 |
| row_mat_test.test | RUN | 0.278646 | 0.627561 | 0.760689 | 0.001820 | 0.001874 | 0.001827 |
| transpose_test.test | RUN | 0.317267 | 0.977213 | 1.051834 | 0.001514 | 0.001960 | 0.001666 |
| translation_test.test | RUN | 0.254923 | 0.629421 | 0.776772 | 0.001500 | 0.001922 | 0.001857 |
| translation_mat_test.test | RUN | 0.276251 | 0.645135 | 0.826843 | 0.001577 | 0.001554 | 0.001454 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.094807 | 0.186787 | 0.213211 | — | — | — |
| swizzle2_test2.test | RUN | 0.119211 | 0.288555 | 0.316081 | 0.001632 | 0.001903 | 0.001734 |
| swizzle2_test3.test | RUN | 0.121040 | 0.275507 | 0.317608 | 0.001390 | 0.001830 | 0.001177 |
| swizzle2_test4.test | RUN | 0.122274 | 0.283646 | 0.308355 | 0.001766 | 0.001960 | 0.001408 |
| swizzle2_test.test | RUN | 0.362431 | 0.722618 | 0.940830 | 0.001806 | 0.001975 | 0.001738 |
| swizzle3_test2.test | RUN | 0.135189 | 0.289339 | 0.339996 | 0.001703 | 0.001786 | 0.001390 |
| swizzle3_test3.test | RUN | 0.132997 | 0.295609 | 0.334331 | 0.001488 | 0.001542 | 0.001377 |
| swizzle3_test4.test | RUN | 0.133658 | 0.294311 | 0.335412 | 0.001816 | 0.001507 | 0.001466 |
| swizzle3_test.test | RUN | 0.352935 | 0.741913 | 0.925237 | 0.001488 | 0.001832 | 0.001862 |
| swizzle4_test2.test | RUN | 0.217844 | 0.411696 | 0.523756 | 0.001649 | 0.001734 | 0.001768 |
| swizzle4_test3.test | RUN | 0.214065 | 0.394647 | 0.525482 | 0.001746 | 0.001836 | 0.001628 |
| swizzle4_test4.test | RUN | 0.219936 | 0.409892 | 0.515202 | 0.001652 | 0.001417 | 0.001896 |
| swizzle4_test.test | RUN | 0.364049 | 0.794826 | 1.006556 | 0.001413 | 0.001886 | 0.001936 |
| deduce_scalar_test.test | COMPILE | 0.020414 | 0.040932 | 0.058812 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.145990 | 0.318940 | 0.386944 | 0.001600 | 0.001524 | 0.001775 |
| deduce_scalar_mv_test.test | RUN | 0.172685 | 0.360093 | 0.431218 | 0.001843 | 0.001510 | 0.001700 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.016456 | 0.025633 | 0.047193 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.017858 | 0.038218 | 0.052697 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.017457 | 0.035084 | 0.052445 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.017523 | 0.035394 | 0.049428 | — | — | — |
| interop_test.test | RUN | 0.170996 | 0.454021 | 0.534514 | 0.000822 | 0.000873 | 0.001399 |
| transform_test.test | RUN | 0.322713 | 0.617634 | 0.898275 | 0.001378 | 0.001409 | 0.001389 |
| projection_test.test | RUN | 0.212411 | 0.527825 | 0.632323 | 0.001402 | 0.001458 | 0.001486 |
| scalar_traits_test.test | COMPILE | 0.018412 | 0.037565 | 0.056964 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.936× | 0.955×, 0.917× | 1.009× |
| clang | 0.938× | 0.946×, 0.929× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000943s | 0.000966s | 0.000918s | byte equality observed |
| access_q_test.test | 10 | 0.000938s | 0.000960s | 0.000894s | byte equality observed |
| access_v_test.test | 10 | 0.000941s | 0.000956s | 0.000921s | byte equality observed |
| assign_test.test | 10 | 0.000931s | 0.000939s | 0.000918s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000971s | 0.000944s | 0.000921s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000935s | 0.000938s | 0.000921s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000938s | 0.000936s | 0.000893s | byte equality observed |
| col_mat_test.test | 10 | 0.000929s | 0.000920s | 0.000907s | byte equality observed |
| col_test.test | 10 | 0.000934s | 0.000928s | 0.000929s | byte equality observed |
| conjugate_test.test | 10 | 0.000925s | 0.000923s | 0.000906s | byte equality observed |
| convert_to_test.test | 10 | 0.000930s | 0.000932s | 0.000926s | byte equality observed |
| cross_test.test | 10 | 0.000927s | 0.000941s | 0.000913s | byte equality observed |
| deduce_scalar_mq_test.test | 8 | 0.000960s | 0.000941s | 0.000915s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000937s | 0.000945s | 0.000938s | byte equality observed |
| del_col_test.test | 10 | 0.000923s | 0.000929s | 0.000908s | byte equality observed |
| del_row_col_test.test | 10 | 0.000926s | 0.000952s | 0.000916s | byte equality observed |
| del_row_test.test | 10 | 0.000940s | 0.000941s | 0.000903s | byte equality observed |
| determinant_test.test | 10 | 0.000950s | 0.000963s | 0.000909s | byte equality observed |
| diag_mat_test.test | 10 | 0.000956s | 0.000956s | 0.000880s | byte equality observed |
| diag_test.test | 10 | 0.000926s | 0.000966s | 0.000913s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000933s | 0.000945s | 0.000907s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000926s | 0.000951s | 0.000913s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000925s | 0.000926s | 0.000909s | byte equality observed |
| div_ms_test.test | 10 | 0.000929s | 0.000929s | 0.000924s | byte equality observed |
| div_qs_test.test | 10 | 0.000949s | 0.000954s | 0.000932s | byte equality observed |
| div_vs_test.test | 10 | 0.000933s | 0.000921s | 0.000934s | byte equality observed |
| dot_qq_test.test | 10 | 0.000932s | 0.000970s | 0.000909s | byte equality observed |
| dot_vv_test.test | 10 | 0.000938s | 0.000945s | 0.000924s | byte equality observed |
| eq_mm_test.test | 10 | 0.000948s | 0.000943s | 0.000911s | byte equality observed |
| eq_qq_test.test | 10 | 0.000946s | 0.000916s | 0.000916s | byte equality observed |
| eq_vv_test.test | 10 | 0.000931s | 0.000946s | 0.000913s | byte equality observed |
| identity_mat_test.test | 10 | 0.000926s | 0.000935s | 0.000919s | byte equality observed |
| identity_quat_test.test | 10 | 0.000940s | 0.000952s | 0.000906s | byte equality observed |
| interop_test.test | 10 | 0.000442s | 0.000447s | 0.000888s | byte equality observed |
| inverse_m_test.test | 10 | 0.000982s | 0.001015s | 0.000942s | byte equality observed |
| inverse_q_test.test | 10 | 0.000936s | 0.000951s | 0.000904s | byte equality observed |
| mag_q_test.test | 10 | 0.000943s | 0.000927s | 0.000910s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000929s | 0.000934s | 0.000904s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000929s | 0.000926s | 0.000905s | byte equality observed |
| mag_v_test.test | 10 | 0.000938s | 0.000934s | 0.000901s | byte equality observed |
| mat_index_test.test | 10 | 0.000958s | 0.000944s | 0.000900s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000933s | 0.000952s | 0.000897s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000924s | 0.000924s | 0.000920s | byte equality observed |
| math_test.test | 10 | 0.001413s | 0.001370s | 0.001200s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000925s | 0.000936s | 0.000908s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000927s | 0.000948s | 0.000951s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000947s | 0.000940s | 0.000930s | byte equality observed |
| minus_m_test.test | 10 | 0.000938s | 0.000936s | 0.000961s | byte equality observed |
| minus_mm_test.test | 10 | 0.000943s | 0.000942s | 0.000935s | byte equality observed |
| minus_q_test.test | 10 | 0.000962s | 0.000926s | 0.000935s | byte equality observed |
| minus_qq_test.test | 10 | 0.000932s | 0.000927s | 0.000906s | byte equality observed |
| minus_v_test.test | 9 | 0.000944s | 0.000922s | 0.000932s | byte equality observed |
| minus_vv_test.test | 10 | 0.000947s | 0.000963s | 0.000920s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000936s | 0.000918s | 0.000929s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000907s | 0.000941s | 0.000894s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000947s | 0.000974s | 0.000939s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000941s | 0.000945s | 0.000906s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000938s | 0.000947s | 0.000900s | byte equality observed |
| mul_mm_test.test | 10 | 0.000940s | 0.000962s | 0.000913s | byte equality observed |
| mul_ms_test.test | 10 | 0.000948s | 0.000932s | 0.000918s | byte equality observed |
| mul_mv_test.test | 10 | 0.000939s | 0.000935s | 0.000906s | byte equality observed |
| mul_qq_test.test | 10 | 0.000964s | 0.000953s | 0.000916s | byte equality observed |
| mul_qs_test.test | 10 | 0.000955s | 0.000954s | 0.000900s | byte equality observed |
| mul_qv_test.test | 10 | 0.000948s | 0.000941s | 0.000919s | byte equality observed |
| mul_sm_test.test | 10 | 0.000963s | 0.000952s | 0.000917s | byte equality observed |
| mul_sv_test.test | 10 | 0.000945s | 0.000965s | 0.000899s | byte equality observed |
| mul_vm_test.test | 10 | 0.000941s | 0.000969s | 0.000916s | byte equality observed |
| mul_vs_test.test | 10 | 0.000942s | 0.000927s | 0.000918s | byte equality observed |
| neg_col_test.test | 10 | 0.000957s | 0.000956s | 0.000905s | byte equality observed |
| neg_row_test.test | 10 | 0.000932s | 0.000929s | 0.000938s | byte equality observed |
| normalize_q_test.test | 10 | 0.000942s | 0.000956s | 0.000932s | byte equality observed |
| normalize_v_test.test | 10 | 0.000958s | 0.000957s | 0.000926s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000958s | 0.000950s | 0.000927s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000952s | 0.000992s | 0.000928s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000952s | 0.000945s | 0.000921s | byte equality observed |
| plus_mm_test.test | 10 | 0.000952s | 0.000939s | 0.000921s | byte equality observed |
| plus_qq_test.test | 10 | 0.000944s | 0.000919s | 0.000912s | byte equality observed |
| plus_vv_test.test | 10 | 0.000937s | 0.000948s | 0.000912s | byte equality observed |
| projection_test.test | 10 | 0.000953s | 0.000943s | 0.000912s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000946s | 0.000925s | 0.000905s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000921s | 0.000984s | 0.000884s | byte equality observed |
| rot_mat_test.test | 1 | 0.027095s | 0.022038s | 0.019291s | byte equality observed |
| rot_quat_test.test | 10 | 0.000920s | 0.000948s | 0.000893s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000919s | 0.000927s | 0.000917s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000945s | 0.000952s | 0.000901s | byte equality observed |
| roty_mat_test.test | 10 | 0.000949s | 0.000974s | 0.000932s | byte equality observed |
| roty_quat_test.test | 10 | 0.000943s | 0.000949s | 0.000937s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000938s | 0.000979s | 0.000941s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000956s | 0.000960s | 0.000900s | byte equality observed |
| row_mat_test.test | 10 | 0.000933s | 0.000962s | 0.000892s | byte equality observed |
| row_test.test | 10 | 0.000949s | 0.000947s | 0.000939s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000939s | 0.000940s | 0.000901s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000957s | 0.000957s | 0.000907s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000917s | 0.000957s | 0.000900s | byte equality observed |
| slerp_test.test | 2 | 0.010331s | 0.008574s | 0.008845s | byte equality observed |
| swap_cols_test.test | 10 | 0.000916s | 0.000957s | 0.000896s | byte equality observed |
| swap_rows_test.test | 9 | 0.000944s | 0.000961s | 0.000920s | byte equality observed |
| swizzle2_test.test | 10 | 0.000969s | 0.000972s | 0.000935s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000963s | 0.000967s | 0.000922s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000930s | 0.000959s | 0.000913s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000952s | 0.000994s | 0.000908s | byte equality observed |
| swizzle3_test.test | 10 | 0.000959s | 0.000948s | 0.000897s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000950s | 0.000953s | 0.000947s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000953s | 0.000926s | 0.000893s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000958s | 0.000940s | 0.000905s | byte equality observed |
| swizzle4_test.test | 10 | 0.000962s | 0.000941s | 0.000931s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000960s | 0.000925s | 0.000908s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000946s | 0.000957s | 0.000919s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000958s | 0.000948s | 0.000930s | byte equality observed |
| to_string_test.test | 10 | 0.000997s | 0.000964s | 0.000940s | byte equality observed |
| transform_test.test | 10 | 0.000950s | 0.000921s | 0.000898s | byte equality observed |
| translation_mat_test.test | 10 | 0.000945s | 0.000925s | 0.000889s | byte equality observed |
| translation_test.test | 10 | 0.000940s | 0.000929s | 0.000908s | byte equality observed |
| transpose_test.test | 10 | 0.000937s | 0.000907s | 0.000919s | byte equality observed |
| vec_index_test.test | 10 | 0.000953s | 0.000920s | 0.000914s | byte equality observed |
| vec_register_test.test | 10 | 0.000948s | 0.000941s | 0.000919s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000956s | 0.000936s | 0.000896s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000933s | 0.000932s | 0.000898s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000949s | 0.000923s | 0.000911s | byte equality observed |
| zero_mat_test.test | 10 | 0.000935s | 0.000955s | 0.000907s | byte equality observed |
| zero_quat_test.test | 10 | 0.000956s | 0.000935s | 0.000896s | byte equality observed |
| zero_vec_test.test | 10 | 0.000960s | 0.000943s | 0.000912s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
