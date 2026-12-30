# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.243588 | 0.639750 | 0.782415 | 0.001994 | 0.001915 | 0.002130 |
| mat_traits_array_test.test | RUN | 0.198207 | 0.645747 | 0.599068 | 0.001587 | 0.001662 | 0.001556 |
| mat_traits_std_array_test.test | RUN | 0.197853 | 0.496250 | 0.633385 | 0.001540 | 0.001580 | 0.001350 |
| vec_traits_array_test.test | RUN | 0.172246 | 0.487850 | 0.516857 | 0.001428 | 0.001730 | 0.001255 |
| vec_traits_gnuc_test.test | RUN | 0.308127 | 0.619542 | 1.037728 | 0.001588 | 0.001678 | 0.001366 |
| vec_traits_std_array_test.test | RUN | 0.170360 | 0.383222 | 0.522927 | 0.001565 | 0.001574 | 0.001512 |
| quat_traits_array_test.test | RUN | 0.166575 | 0.523098 | 0.516463 | 0.001486 | 0.001446 | 0.001373 |
| quat_traits_std_array_test.test | RUN | 0.167447 | 0.395140 | 0.530889 | 0.001469 | 0.001557 | 0.001649 |
| access_m_test.test | RUN | 0.269327 | 0.937827 | 1.142696 | 0.001810 | 0.001670 | 0.001620 |
| access_m_fail1.test | COMPILE_FAIL | 0.026903 | 0.042472 | 0.088961 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.025284 | 0.039583 | 0.078266 | — | — | — |
| access_q_test.test | RUN | 0.223417 | 0.478480 | 0.704996 | 0.001721 | 0.001567 | 0.001520 |
| access_q_fail.test | COMPILE_FAIL | 0.020392 | 0.035238 | 0.055397 | — | — | — |
| access_v_test.test | RUN | 0.222777 | 0.503961 | 0.682001 | 0.001395 | 0.001629 | 0.001629 |
| access_v_fail1.test | COMPILE_FAIL | 0.018230 | 0.032098 | 0.058749 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.018277 | 0.030622 | 0.059003 | — | — | — |
| assign_test.test | RUN | 0.337876 | 0.789319 | 1.226254 | 0.001668 | 0.001720 | 0.001615 |
| to_string_test.test | RUN | 0.410515 | 1.300243 | 6.638016 | 0.001590 | 0.001656 | 0.001410 |
| cmp_vv_test.test | RUN | 0.270886 | 0.632384 | 0.837040 | 0.001762 | 0.001576 | 0.001502 |
| cross_test.test | RUN | 0.278742 | 0.577352 | 0.817684 | 0.001467 | 0.001552 | 0.001531 |
| div_eq_vs_test.test | RUN | 0.258816 | 0.543648 | 0.802303 | 0.001768 | 0.001648 | 0.001708 |
| div_vs_test.test | RUN | 0.272172 | 0.665941 | 0.847889 | 0.001595 | 0.001590 | 0.001493 |
| dot_vv_test.test | RUN | 0.257137 | 0.598035 | 0.759864 | 0.001530 | 0.001796 | 0.001670 |
| eq_vv_test.test | RUN | 0.277841 | 0.655366 | 0.872325 | 0.001555 | 0.001630 | 0.001536 |
| mag_v_test.test | RUN | 0.254885 | 0.539086 | 0.779841 | 0.001702 | 0.001824 | 0.001338 |
| mag_sqr_v_test.test | RUN | 0.254351 | 0.534374 | 0.725362 | 0.001665 | 0.001756 | 0.001530 |
| minus_v_test.test | RUN | 0.263538 | 0.629276 | 0.777971 | 0.001575 | 0.001658 | 0.001510 |
| minus_eq_vv_test.test | RUN | 0.268896 | 0.625706 | 0.827620 | 0.001563 | 0.001736 | 0.001494 |
| minus_vv_test.test | RUN | 0.269279 | 0.672294 | 0.857027 | 0.001630 | 0.001716 | 0.001454 |
| mul_eq_vs_test.test | RUN | 0.255269 | 0.542812 | 0.804216 | 0.001590 | 0.001730 | 0.001515 |
| mul_vs_test.test | RUN | 0.272175 | 0.671338 | 0.822663 | 0.001524 | 0.001822 | 0.001626 |
| mul_sv_test.test | RUN | 0.273527 | 0.667955 | 0.847421 | 0.001566 | 0.001727 | 0.001409 |
| mul_vm_test.test | RUN | 0.359702 | 1.183237 | 1.321234 | 0.001481 | 0.001688 | 0.001319 |
| normalize_v_test.test | RUN | 0.270038 | 0.806330 | 0.900956 | 0.001768 | 0.001704 | 0.001730 |
| plus_eq_vv_test.test | RUN | 0.258971 | 0.632048 | 0.756987 | 0.001502 | 0.001479 | 0.001645 |
| plus_vv_test.test | RUN | 0.271014 | 0.675817 | 0.868220 | 0.001474 | 0.001673 | 0.001472 |
| scalar_cast_v_test.test | RUN | 0.247797 | 0.489948 | 0.772675 | 0.001492 | 0.001685 | 0.001315 |
| vec_index_test.test | RUN | 0.217962 | 0.515128 | 0.654522 | 0.001501 | 0.001673 | 0.001651 |
| vec_register_test.test | RUN | 0.144235 | 0.465470 | 0.496754 | 0.001760 | 0.001673 | 0.001390 |
| cmp_mm_test.test | RUN | 0.418276 | 1.428639 | 1.650061 | 0.001829 | 0.001793 | 0.001669 |
| determinant_test.test | RUN | 0.306392 | 0.741892 | 0.945508 | 0.001562 | 0.001616 | 0.001580 |
| div_eq_ms_test.test | RUN | 0.307007 | 0.701886 | 1.054970 | 0.001556 | 0.001577 | 0.001676 |
| div_ms_test.test | RUN | 0.349701 | 1.090632 | 1.292401 | 0.001744 | 0.001604 | 0.001675 |
| eq_mm_test.test | RUN | 0.405636 | 1.333032 | 1.584555 | 0.001664 | 0.001581 | 0.001305 |
| minus_m_test.test | RUN | 0.359099 | 1.065639 | 1.256615 | 0.001727 | 0.001773 | 0.001625 |
| minus_eq_mm_test.test | RUN | 0.324691 | 0.992438 | 1.151113 | 0.001650 | 0.001654 | 0.001436 |
| minus_mm_test.test | RUN | 0.371326 | 1.274415 | 1.352365 | 0.001761 | 0.001694 | 0.001726 |
| mul_eq_mm_test.test | RUN | 0.310112 | 0.924723 | 1.028252 | 0.001768 | 0.001453 | 0.001738 |
| mul_eq_ms_test.test | RUN | 0.302870 | 0.689132 | 1.094771 | 0.001698 | 0.001771 | 0.001653 |
| mul_mm_test.test | RUN | 0.449816 | 2.077365 | 1.647143 | 0.001685 | 0.001710 | 0.001740 |
| mul_ms_test.test | RUN | 0.359041 | 1.092002 | 1.317118 | 0.001481 | 0.001665 | 0.001415 |
| mul_sm_test.test | RUN | 0.369954 | 1.092770 | 1.336676 | 0.001638 | 0.001703 | 0.001554 |
| mul_mv_test.test | RUN | 0.379961 | 1.177804 | 1.267567 | 0.001718 | 0.001601 | 0.001654 |
| inverse_m_test.test | RUN | 0.474448 | 2.114688 | 1.824936 | 0.001856 | 0.001640 | 0.001591 |
| plus_eq_mm_test.test | RUN | 0.330020 | 1.017547 | 1.179972 | 0.001724 | 0.001733 | 0.001724 |
| plus_mm_test.test | RUN | 0.368815 | 1.254441 | 1.308983 | 0.001609 | 0.001734 | 0.001685 |
| scalar_cast_m_test.test | RUN | 0.279022 | 0.585955 | 0.868601 | 0.001798 | 0.001697 | 0.001657 |
| mat_index_test.test | RUN | 0.228746 | 0.546405 | 0.714551 | 0.001546 | 0.001587 | 0.001674 |
| cmp_qq_test.test | RUN | 0.244223 | 0.517061 | 0.680139 | 0.001767 | 0.001466 | 0.001530 |
| conjugate_test.test | RUN | 0.250412 | 0.528889 | 0.744676 | 0.001771 | 0.001820 | 0.001759 |
| normalize_q_test.test | RUN | 0.253038 | 0.588385 | 0.780549 | 0.001719 | 0.001773 | 0.001493 |
| div_eq_qs_test.test | RUN | 0.249577 | 0.497606 | 0.687443 | 0.001588 | 0.001565 | 0.001358 |
| div_qs_test.test | RUN | 0.253404 | 0.537155 | 0.759808 | 0.001766 | 0.001692 | 0.001573 |
| dot_qq_test.test | RUN | 0.255004 | 0.507754 | 0.761123 | 0.001625 | 0.001809 | 0.001664 |
| eq_qq_test.test | RUN | 0.257473 | 0.537811 | 0.756129 | 0.001636 | 0.001503 | 0.001680 |
| inverse_q_test.test | RUN | 0.309747 | 0.704858 | 0.932441 | 0.001642 | 0.001625 | 0.001565 |
| mag_q_test.test | RUN | 0.245293 | 0.534660 | 0.742383 | 0.001793 | 0.001694 | 0.001476 |
| mag_sqr_q_test.test | RUN | 0.249045 | 0.525701 | 0.742064 | 0.001804 | 0.001783 | 0.001539 |
| minus_q_test.test | RUN | 0.253932 | 0.524889 | 0.722981 | 0.001608 | 0.001816 | 0.001718 |
| minus_eq_qq_test.test | RUN | 0.250068 | 0.515498 | 0.732435 | 0.001629 | 0.001755 | 0.001604 |
| minus_qq_test.test | RUN | 0.250603 | 0.544094 | 0.758664 | 0.001720 | 0.001684 | 0.001480 |
| mul_eq_qs_test.test | RUN | 0.243386 | 0.493855 | 0.741379 | 0.001604 | 0.001794 | 0.001559 |
| mul_qs_test.test | RUN | 0.252286 | 0.528610 | 0.733443 | 0.001756 | 0.001830 | 0.001668 |
| mul_qv_test.test | RUN | 0.309110 | 0.721862 | 0.965116 | 0.001801 | 0.001620 | 0.001662 |
| mul_qq_test.test | RUN | 0.301852 | 0.705727 | 0.962733 | 0.001684 | 0.001615 | 0.001615 |
| mul_eq_qq_test.test | RUN | 0.301884 | 0.725847 | 0.954849 | 0.001793 | 0.001513 | 0.001424 |
| plus_eq_qq_test.test | RUN | 0.245622 | 0.537669 | 0.724200 | 0.001803 | 0.001671 | 0.001612 |
| plus_qq_test.test | RUN | 0.254136 | 0.535309 | 0.748009 | 0.001747 | 0.001685 | 0.001628 |
| scalar_cast_q_test.test | RUN | 0.249833 | 0.508616 | 0.725294 | 0.001692 | 0.001604 | 0.001702 |
| slerp_test.test | RUN | 0.266054 | 1.010083 | 0.897474 | 0.017600 | 0.014392 | 0.015738 |
| convert_to_test.test | RUN | 0.361708 | 0.946752 | 1.343964 | 0.001802 | 0.001596 | 0.001689 |
| rot_mat_test.test | RUN | 0.554130 | 4.153865 | 3.977901 | 0.052193 | 0.038822 | 0.035562 |
| rot_quat_test.test | RUN | 0.308210 | 0.859108 | 0.985871 | 0.001760 | 0.001813 | 0.001610 |
| rotx_mat_test.test | RUN | 0.324331 | 1.136006 | 1.236308 | 0.001587 | 0.001758 | 0.001646 |
| rotx_quat_test.test | RUN | 0.301817 | 0.729988 | 0.907615 | 0.001758 | 0.001706 | 0.001727 |
| roty_mat_test.test | RUN | 0.327045 | 1.137793 | 1.138988 | 0.001830 | 0.001784 | 0.001622 |
| roty_quat_test.test | RUN | 0.295038 | 0.741728 | 0.927131 | 0.001532 | 0.001714 | 0.001684 |
| rotz_mat_test.test | RUN | 0.336992 | 1.242371 | 1.322160 | 0.001656 | 0.001350 | 0.001689 |
| rotz_quat_test.test | RUN | 0.298808 | 0.723918 | 0.832539 | 0.001544 | 0.001776 | 0.001654 |
| zero_vec_test.test | RUN | 0.264262 | 0.631364 | 0.759580 | 0.001774 | 0.001655 | 0.001575 |
| zero_mat_test.test | RUN | 0.313843 | 1.009274 | 1.108724 | 0.001600 | 0.001761 | 0.001786 |
| zero_quat_test.test | RUN | 0.247032 | 0.532471 | 0.710132 | 0.001508 | 0.001749 | 0.001552 |
| identity_mat_test.test | RUN | 0.295466 | 0.748058 | 0.942904 | 0.001577 | 0.001756 | 0.001767 |
| identity_quat_test.test | RUN | 0.249086 | 0.507909 | 0.718181 | 0.001694 | 0.001806 | 0.001715 |
| col_test.test | RUN | 0.458144 | 1.672765 | 2.035107 | 0.001459 | 0.001892 | 0.001624 |
| col_mat_test.test | RUN | 0.322346 | 0.711797 | 0.990378 | 0.001680 | 0.001806 | 0.001714 |
| neg_col_test.test | RUN | 0.348469 | 1.024614 | 1.313943 | 0.001611 | 0.002076 | 0.001672 |
| neg_row_test.test | RUN | 0.359511 | 1.042786 | 1.263899 | 0.001742 | 0.001478 | 0.001715 |
| del_col_test.test | RUN | 0.359438 | 1.163543 | 1.321380 | 0.001828 | 0.001734 | 0.001641 |
| del_row_test.test | RUN | 0.359686 | 1.136409 | 1.284267 | 0.001732 | 0.001888 | 0.001594 |
| del_row_col_test.test | RUN | 0.490793 | 2.101173 | 2.418217 | 0.001691 | 0.001760 | 0.001571 |
| swap_cols_test.test | RUN | 0.616174 | 2.799870 | 2.949287 | 0.001788 | 0.001571 | 0.001750 |
| swap_rows_test.test | RUN | 0.635528 | 2.956742 | 2.935518 | 0.001796 | 0.001776 | 0.001658 |
| diag_test.test | RUN | 0.314194 | 0.770270 | 1.144664 | 0.001732 | 0.002096 | 0.001601 |
| diag_mat_test.test | RUN | 0.323849 | 0.753614 | 0.948622 | 0.001792 | 0.001694 | 0.001660 |
| row_test.test | RUN | 0.478518 | 1.591258 | 1.959489 | 0.001711 | 0.001796 | 0.001718 |
| row_mat_test.test | RUN | 0.319558 | 0.687846 | 0.961304 | 0.001774 | 0.001635 | 0.001679 |
| transpose_test.test | RUN | 0.365829 | 1.090040 | 1.311674 | 0.001589 | 0.001819 | 0.001429 |
| translation_test.test | RUN | 0.291589 | 0.688714 | 0.943762 | 0.001459 | 0.001734 | 0.001361 |
| translation_mat_test.test | RUN | 0.323579 | 0.717887 | 1.068888 | 0.001359 | 0.001765 | 0.001253 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.109299 | 0.197073 | 0.275539 | — | — | — |
| swizzle2_test2.test | RUN | 0.138159 | 0.301651 | 0.404366 | 0.001739 | 0.001475 | 0.001553 |
| swizzle2_test3.test | RUN | 0.132320 | 0.305563 | 0.410233 | 0.001291 | 0.001503 | 0.001374 |
| swizzle2_test4.test | RUN | 0.134636 | 0.293769 | 0.407222 | 0.001486 | 0.001800 | 0.001320 |
| swizzle2_test.test | RUN | 0.418235 | 0.831095 | 1.341744 | 0.001770 | 0.001699 | 0.001690 |
| swizzle3_test2.test | RUN | 0.149644 | 0.320306 | 0.453245 | 0.001778 | 0.001745 | 0.001780 |
| swizzle3_test3.test | RUN | 0.147464 | 0.324874 | 0.473694 | 0.001496 | 0.001521 | 0.001409 |
| swizzle3_test4.test | RUN | 0.152752 | 0.331400 | 0.461574 | 0.001520 | 0.001706 | 0.001362 |
| swizzle3_test.test | RUN | 0.410391 | 0.848727 | 1.357708 | 0.001764 | 0.001650 | 0.001686 |
| swizzle4_test2.test | RUN | 0.246742 | 0.466442 | 0.813055 | 0.001827 | 0.001836 | 0.001697 |
| swizzle4_test3.test | RUN | 0.249024 | 0.454178 | 0.807030 | 0.001548 | 0.001776 | 0.001676 |
| swizzle4_test4.test | RUN | 0.253747 | 0.475612 | 0.760289 | 0.001676 | 0.001474 | 0.001612 |
| swizzle4_test.test | RUN | 0.430380 | 0.901828 | 1.361700 | 0.001694 | 0.001487 | 0.001639 |
| deduce_scalar_test.test | COMPILE | 0.021963 | 0.045087 | 0.071769 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.168219 | 0.365513 | 0.498359 | 0.001717 | 0.001723 | 0.001396 |
| deduce_scalar_mv_test.test | RUN | 0.200039 | 0.397216 | 0.567257 | 0.001507 | 0.001778 | 0.001670 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.018518 | 0.028555 | 0.051718 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.020250 | 0.041823 | 0.057803 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.018699 | 0.040416 | 0.055520 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.020856 | 0.038793 | 0.057422 | — | — | — |
| interop_test.test | RUN | 0.171753 | 0.502196 | 0.858471 | 0.000640 | 0.000786 | 0.001684 |
| transform_test.test | RUN | 0.393296 | 0.733228 | 1.178946 | 0.001344 | 0.001235 | 0.001193 |
| projection_test.test | RUN | 0.261868 | 0.496476 | 0.632884 | 0.001356 | 0.001384 | 0.001202 |
| scalar_traits_test.test | COMPILE | 0.021149 | 0.042211 | 0.064613 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.911× | 0.909×, 0.913× | 0.992× |
| clang | 0.925× | 0.930×, 0.920× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000959s | 0.000956s | 0.000973s | byte equality observed |
| access_q_test.test | 10 | 0.000961s | 0.000953s | 0.000970s | byte equality observed |
| access_v_test.test | 10 | 0.000953s | 0.001002s | 0.000962s | byte equality observed |
| assign_test.test | 10 | 0.000993s | 0.000963s | 0.000964s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000960s | 0.000982s | 0.001005s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000976s | 0.000968s | 0.000955s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000976s | 0.000975s | 0.000977s | byte equality observed |
| col_mat_test.test | 10 | 0.001000s | 0.000972s | 0.000957s | byte equality observed |
| col_test.test | 10 | 0.001016s | 0.000973s | 0.000966s | byte equality observed |
| conjugate_test.test | 10 | 0.000954s | 0.000938s | 0.000974s | byte equality observed |
| convert_to_test.test | 10 | 0.000957s | 0.000962s | 0.000945s | byte equality observed |
| cross_test.test | 10 | 0.000978s | 0.000955s | 0.000948s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000991s | 0.000990s | 0.000984s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000964s | 0.000966s | 0.000943s | byte equality observed |
| del_col_test.test | 10 | 0.000971s | 0.000953s | 0.000951s | byte equality observed |
| del_row_col_test.test | 10 | 0.000962s | 0.000988s | 0.000960s | byte equality observed |
| del_row_test.test | 10 | 0.000962s | 0.000997s | 0.000953s | byte equality observed |
| determinant_test.test | 10 | 0.000969s | 0.001006s | 0.000975s | byte equality observed |
| diag_mat_test.test | 10 | 0.000970s | 0.000977s | 0.000969s | byte equality observed |
| diag_test.test | 10 | 0.000986s | 0.000988s | 0.000955s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000981s | 0.000969s | 0.000976s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000966s | 0.001008s | 0.000950s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000972s | 0.000953s | 0.000957s | byte equality observed |
| div_ms_test.test | 10 | 0.000976s | 0.000972s | 0.000951s | byte equality observed |
| div_qs_test.test | 10 | 0.000984s | 0.000975s | 0.001002s | byte equality observed |
| div_vs_test.test | 10 | 0.000987s | 0.000973s | 0.000979s | byte equality observed |
| dot_qq_test.test | 10 | 0.000972s | 0.000987s | 0.000987s | byte equality observed |
| dot_vv_test.test | 10 | 0.000975s | 0.000957s | 0.001003s | byte equality observed |
| eq_mm_test.test | 10 | 0.001000s | 0.000972s | 0.000987s | byte equality observed |
| eq_qq_test.test | 10 | 0.000961s | 0.000964s | 0.000989s | byte equality observed |
| eq_vv_test.test | 10 | 0.000980s | 0.000962s | 0.001004s | byte equality observed |
| identity_mat_test.test | 10 | 0.000962s | 0.000971s | 0.000978s | byte equality observed |
| identity_quat_test.test | 10 | 0.000981s | 0.001000s | 0.000963s | byte equality observed |
| interop_test.test | 10 | 0.000462s | 0.000466s | 0.000981s | byte equality observed |
| inverse_m_test.test | 10 | 0.001038s | 0.001013s | 0.000993s | byte equality observed |
| inverse_q_test.test | 10 | 0.000967s | 0.000987s | 0.000979s | byte equality observed |
| mag_q_test.test | 10 | 0.000959s | 0.000960s | 0.000976s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000979s | 0.000953s | 0.000968s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000966s | 0.000954s | 0.000971s | byte equality observed |
| mag_v_test.test | 10 | 0.000976s | 0.000976s | 0.000983s | byte equality observed |
| mat_index_test.test | 10 | 0.000972s | 0.000947s | 0.001017s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000984s | 0.000977s | 0.000968s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000953s | 0.000966s | 0.000961s | byte equality observed |
| math_test.test | 10 | 0.001488s | 0.001423s | 0.001292s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000970s | 0.000964s | 0.000975s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000969s | 0.000988s | 0.000968s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000968s | 0.000959s | 0.000984s | byte equality observed |
| minus_m_test.test | 10 | 0.000982s | 0.000985s | 0.001008s | byte equality observed |
| minus_mm_test.test | 10 | 0.000959s | 0.000983s | 0.000956s | byte equality observed |
| minus_q_test.test | 10 | 0.000967s | 0.000954s | 0.000976s | byte equality observed |
| minus_qq_test.test | 10 | 0.000961s | 0.000977s | 0.000966s | byte equality observed |
| minus_v_test.test | 10 | 0.000991s | 0.000982s | 0.000984s | byte equality observed |
| minus_vv_test.test | 10 | 0.000964s | 0.000973s | 0.000985s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000963s | 0.000968s | 0.001007s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000981s | 0.000979s | 0.000979s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000979s | 0.000985s | 0.000977s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000957s | 0.000989s | 0.000977s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000954s | 0.000972s | 0.000975s | byte equality observed |
| mul_mm_test.test | 10 | 0.000964s | 0.000996s | 0.000986s | byte equality observed |
| mul_ms_test.test | 10 | 0.000973s | 0.000968s | 0.000986s | byte equality observed |
| mul_mv_test.test | 10 | 0.000967s | 0.001004s | 0.000997s | byte equality observed |
| mul_qq_test.test | 10 | 0.000971s | 0.000995s | 0.000978s | byte equality observed |
| mul_qs_test.test | 10 | 0.000989s | 0.000975s | 0.000977s | byte equality observed |
| mul_qv_test.test | 10 | 0.000980s | 0.001015s | 0.001027s | byte equality observed |
| mul_sm_test.test | 10 | 0.000966s | 0.000976s | 0.000990s | byte equality observed |
| mul_sv_test.test | 10 | 0.000963s | 0.000970s | 0.000977s | byte equality observed |
| mul_vm_test.test | 10 | 0.000995s | 0.000999s | 0.000988s | byte equality observed |
| mul_vs_test.test | 10 | 0.000972s | 0.000982s | 0.000999s | byte equality observed |
| neg_col_test.test | 10 | 0.000963s | 0.000973s | 0.001003s | byte equality observed |
| neg_row_test.test | 10 | 0.000970s | 0.000989s | 0.001007s | byte equality observed |
| normalize_q_test.test | 10 | 0.000972s | 0.001003s | 0.000979s | byte equality observed |
| normalize_v_test.test | 10 | 0.000969s | 0.000989s | 0.000964s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000979s | 0.000988s | 0.000977s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000956s | 0.000959s | 0.000972s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000992s | 0.000965s | 0.000976s | byte equality observed |
| plus_mm_test.test | 10 | 0.000994s | 0.000971s | 0.000984s | byte equality observed |
| plus_qq_test.test | 10 | 0.000987s | 0.000970s | 0.000991s | byte equality observed |
| plus_vv_test.test | 10 | 0.000976s | 0.000981s | 0.000977s | byte equality observed |
| projection_test.test | 10 | 0.000973s | 0.000964s | 0.001000s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000983s | 0.000972s | 0.000976s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000943s | 0.000943s | 0.000918s | byte equality observed |
| rot_mat_test.test | 1 | 0.037313s | 0.024516s | 0.025704s | byte equality observed |
| rot_quat_test.test | 10 | 0.000921s | 0.000933s | 0.000932s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000952s | 0.000971s | 0.001001s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000987s | 0.000974s | 0.000974s | byte equality observed |
| roty_mat_test.test | 10 | 0.001015s | 0.001022s | 0.001001s | byte equality observed |
| roty_quat_test.test | 10 | 0.000989s | 0.001013s | 0.001004s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001013s | 0.001021s | 0.000983s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000981s | 0.000983s | 0.001002s | byte equality observed |
| row_mat_test.test | 10 | 0.000938s | 0.000976s | 0.000971s | byte equality observed |
| row_test.test | 10 | 0.000986s | 0.000992s | 0.000973s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000963s | 0.000978s | 0.000965s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000984s | 0.000967s | 0.000989s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000942s | 0.000942s | 0.000933s | byte equality observed |
| slerp_test.test | 2 | 0.012953s | 0.011014s | 0.011424s | byte equality observed |
| swap_cols_test.test | 10 | 0.000931s | 0.000942s | 0.000930s | byte equality observed |
| swap_rows_test.test | 10 | 0.000957s | 0.000970s | 0.000976s | byte equality observed |
| swizzle2_test.test | 10 | 0.000984s | 0.000962s | 0.000988s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000968s | 0.000999s | 0.000969s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000975s | 0.000977s | 0.000958s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000987s | 0.000958s | 0.000954s | byte equality observed |
| swizzle3_test.test | 10 | 0.000971s | 0.000966s | 0.001029s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000977s | 0.000953s | 0.000973s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000977s | 0.000959s | 0.001003s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000977s | 0.000940s | 0.000976s | byte equality observed |
| swizzle4_test.test | 10 | 0.000963s | 0.000944s | 0.000955s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000973s | 0.000968s | 0.000980s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000983s | 0.000965s | 0.000971s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000982s | 0.000965s | 0.000953s | byte equality observed |
| to_string_test.test | 10 | 0.001001s | 0.000989s | 0.000995s | byte equality observed |
| transform_test.test | 10 | 0.000981s | 0.000960s | 0.000993s | byte equality observed |
| translation_mat_test.test | 10 | 0.000962s | 0.000987s | 0.000972s | byte equality observed |
| translation_test.test | 10 | 0.000993s | 0.000959s | 0.000992s | byte equality observed |
| transpose_test.test | 10 | 0.000991s | 0.000955s | 0.001000s | byte equality observed |
| vec_index_test.test | 10 | 0.000976s | 0.000974s | 0.000966s | byte equality observed |
| vec_register_test.test | 10 | 0.000971s | 0.000958s | 0.001008s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000970s | 0.000976s | 0.001007s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000957s | 0.000978s | 0.000963s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000976s | 0.000977s | 0.001001s | byte equality observed |
| zero_mat_test.test | 10 | 0.000976s | 0.000951s | 0.000973s | byte equality observed |
| zero_quat_test.test | 10 | 0.000981s | 0.000969s | 0.000987s | byte equality observed |
| zero_vec_test.test | 10 | 0.000981s | 0.000970s | 0.001014s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
