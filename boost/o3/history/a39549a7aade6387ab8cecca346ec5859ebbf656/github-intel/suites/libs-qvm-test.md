# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.269581 | 0.761289 | 0.803648 | 0.002085 | 0.002002 | 0.001897 |
| mat_traits_array_test.test | RUN | 0.219674 | 0.751187 | 0.621615 | 0.001633 | 0.001444 | 0.001252 |
| mat_traits_std_array_test.test | RUN | 0.226359 | 0.578732 | 0.624952 | 0.001374 | 0.001610 | 0.001313 |
| vec_traits_array_test.test | RUN | 0.186972 | 0.594898 | 0.536029 | 0.001419 | 0.001508 | 0.001442 |
| vec_traits_gnuc_test.test | RUN | 0.334534 | 0.708804 | 1.016801 | 0.001557 | 0.001367 | 0.001491 |
| vec_traits_std_array_test.test | RUN | 0.184563 | 0.461872 | 0.530387 | 0.001516 | 0.001512 | 0.001377 |
| quat_traits_array_test.test | RUN | 0.180872 | 0.608670 | 0.529317 | 0.001532 | 0.001520 | 0.001453 |
| quat_traits_std_array_test.test | RUN | 0.180769 | 0.468917 | 0.527171 | 0.001574 | 0.001568 | 0.001522 |
| access_m_test.test | RUN | 0.287281 | 1.120934 | 1.202676 | 0.001603 | 0.001544 | 0.001399 |
| access_m_fail1.test | COMPILE_FAIL | 0.028079 | 0.047251 | 0.075917 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.027661 | 0.047963 | 0.073404 | — | — | — |
| access_q_test.test | RUN | 0.241531 | 0.554782 | 0.716181 | 0.001808 | 0.001570 | 0.001558 |
| access_q_fail.test | COMPILE_FAIL | 0.021688 | 0.037860 | 0.061790 | — | — | — |
| access_v_test.test | RUN | 0.244296 | 0.599248 | 0.714528 | 0.001718 | 0.001632 | 0.001442 |
| access_v_fail1.test | COMPILE_FAIL | 0.019611 | 0.034804 | 0.056853 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.018685 | 0.035448 | 0.059117 | — | — | — |
| assign_test.test | RUN | 0.370661 | 0.928378 | 1.290833 | 0.001582 | 0.001641 | 0.001566 |
| to_string_test.test | RUN | 0.445516 | 1.568440 | 7.581587 | 0.001494 | 0.001713 | 0.001699 |
| cmp_vv_test.test | RUN | 0.295883 | 0.769346 | 0.857003 | 0.001633 | 0.001563 | 0.001503 |
| cross_test.test | RUN | 0.293729 | 0.678328 | 0.852674 | 0.001473 | 0.001602 | 0.001388 |
| div_eq_vs_test.test | RUN | 0.270369 | 0.629879 | 0.825590 | 0.001410 | 0.001685 | 0.001533 |
| div_vs_test.test | RUN | 0.287447 | 0.791398 | 0.881973 | 0.001370 | 0.001580 | 0.001366 |
| dot_vv_test.test | RUN | 0.272807 | 0.697895 | 0.808443 | 0.001582 | 0.001575 | 0.001495 |
| eq_vv_test.test | RUN | 0.298281 | 0.794248 | 0.885350 | 0.001495 | 0.001662 | 0.001561 |
| mag_v_test.test | RUN | 0.289578 | 0.644847 | 0.808226 | 0.001526 | 0.001456 | 0.001537 |
| mag_sqr_v_test.test | RUN | 0.284876 | 0.656860 | 0.808321 | 0.001506 | 0.001624 | 0.001452 |
| minus_v_test.test | RUN | 0.293056 | 0.755403 | 0.866875 | 0.001364 | 0.001548 | 0.001614 |
| minus_eq_vv_test.test | RUN | 0.286742 | 0.739741 | 0.850775 | 0.001437 | 0.001492 | 0.001623 |
| minus_vv_test.test | RUN | 0.291848 | 0.808420 | 0.860893 | 0.001523 | 0.001648 | 0.001378 |
| mul_eq_vs_test.test | RUN | 0.272930 | 0.636948 | 0.839808 | 0.001373 | 0.001610 | 0.001533 |
| mul_vs_test.test | RUN | 0.292927 | 0.815143 | 0.896294 | 0.001416 | 0.001734 | 0.001536 |
| mul_sv_test.test | RUN | 0.290662 | 0.812027 | 0.862002 | 0.001515 | 0.001600 | 0.001441 |
| mul_vm_test.test | RUN | 0.406543 | 1.438946 | 1.391406 | 0.001397 | 0.001482 | 0.001584 |
| normalize_v_test.test | RUN | 0.293290 | 0.992475 | 0.914446 | 0.001707 | 0.001473 | 0.001472 |
| plus_eq_vv_test.test | RUN | 0.286235 | 0.746720 | 0.774268 | 0.001461 | 0.001518 | 0.001608 |
| plus_vv_test.test | RUN | 0.299949 | 0.794577 | 0.900500 | 0.001451 | 0.001782 | 0.001461 |
| scalar_cast_v_test.test | RUN | 0.269643 | 0.593430 | 0.778448 | 0.001410 | 0.001586 | 0.001418 |
| vec_index_test.test | RUN | 0.239678 | 0.604659 | 0.666294 | 0.001344 | 0.001597 | 0.001472 |
| vec_register_test.test | RUN | 0.160394 | 0.557924 | 0.498428 | 0.001665 | 0.001588 | 0.001437 |
| cmp_mm_test.test | RUN | 0.466048 | 1.758720 | 1.853723 | 0.001592 | 0.001755 | 0.001460 |
| determinant_test.test | RUN | 0.319102 | 0.891333 | 0.995402 | 0.001812 | 0.001744 | 0.001647 |
| div_eq_ms_test.test | RUN | 0.322949 | 0.818322 | 1.110921 | 0.001664 | 0.001410 | 0.001503 |
| div_ms_test.test | RUN | 0.382649 | 1.333015 | 1.347183 | 0.001493 | 0.001606 | 0.001417 |
| eq_mm_test.test | RUN | 0.449365 | 1.624505 | 1.749941 | 0.001733 | 0.001644 | 0.001466 |
| minus_m_test.test | RUN | 0.391380 | 1.298536 | 1.305650 | 0.001664 | 0.001704 | 0.001628 |
| minus_eq_mm_test.test | RUN | 0.366848 | 1.219856 | 1.215112 | 0.001468 | 0.001638 | 0.001481 |
| minus_mm_test.test | RUN | 0.402952 | 1.538149 | 1.429769 | 0.001624 | 0.001690 | 0.001542 |
| mul_eq_mm_test.test | RUN | 0.336743 | 1.131592 | 1.079715 | 0.001644 | 0.001458 | 0.001566 |
| mul_eq_ms_test.test | RUN | 0.326135 | 0.827761 | 1.127256 | 0.001589 | 0.001255 | 0.001577 |
| mul_mm_test.test | RUN | 0.501598 | 2.553053 | 1.833647 | 0.001414 | 0.001676 | 0.001558 |
| mul_ms_test.test | RUN | 0.386659 | 1.367073 | 1.383180 | 0.001559 | 0.001686 | 0.001620 |
| mul_sm_test.test | RUN | 0.394848 | 1.323571 | 1.390799 | 0.001612 | 0.001639 | 0.001490 |
| mul_mv_test.test | RUN | 0.405768 | 1.444172 | 1.396688 | 0.001566 | 0.001722 | 0.001560 |
| inverse_m_test.test | RUN | 0.542192 | 2.647629 | 1.989253 | 0.001666 | 0.001668 | 0.001753 |
| plus_eq_mm_test.test | RUN | 0.366865 | 1.213663 | 1.234494 | 0.001479 | 0.001634 | 0.001616 |
| plus_mm_test.test | RUN | 0.404077 | 1.536436 | 1.453694 | 0.001534 | 0.001630 | 0.001435 |
| scalar_cast_m_test.test | RUN | 0.307222 | 0.687655 | 0.890335 | 0.001512 | 0.001645 | 0.001671 |
| mat_index_test.test | RUN | 0.248285 | 0.664887 | 0.795236 | 0.001526 | 0.001642 | 0.001648 |
| cmp_qq_test.test | RUN | 0.259976 | 0.604937 | 0.755355 | 0.001524 | 0.001502 | 0.001602 |
| conjugate_test.test | RUN | 0.269235 | 0.627671 | 0.784945 | 0.001796 | 0.001600 | 0.001508 |
| normalize_q_test.test | RUN | 0.276084 | 0.695875 | 0.814222 | 0.002024 | 0.001468 | 0.001527 |
| div_eq_qs_test.test | RUN | 0.269555 | 0.572212 | 0.741062 | 0.001700 | 0.001650 | 0.001548 |
| div_qs_test.test | RUN | 0.274172 | 0.635410 | 0.768787 | 0.001660 | 0.001568 | 0.001576 |
| dot_qq_test.test | RUN | 0.269798 | 0.598080 | 0.785825 | 0.001576 | 0.001674 | 0.001514 |
| eq_qq_test.test | RUN | 0.267773 | 0.649358 | 0.774830 | 0.001538 | 0.001629 | 0.001415 |
| inverse_q_test.test | RUN | 0.319569 | 0.835099 | 0.985684 | 0.001554 | 0.001535 | 0.001479 |
| mag_q_test.test | RUN | 0.263932 | 0.606587 | 0.753101 | 0.001681 | 0.001632 | 0.001425 |
| mag_sqr_q_test.test | RUN | 0.269138 | 0.622644 | 0.751106 | 0.001652 | 0.001689 | 0.001560 |
| minus_q_test.test | RUN | 0.273328 | 0.621435 | 0.775376 | 0.001517 | 0.001437 | 0.001473 |
| minus_eq_qq_test.test | RUN | 0.278556 | 0.619336 | 0.762306 | 0.001716 | 0.001465 | 0.001518 |
| minus_qq_test.test | RUN | 0.273020 | 0.647564 | 0.760870 | 0.001566 | 0.001529 | 0.001423 |
| mul_eq_qs_test.test | RUN | 0.275067 | 0.581404 | 0.745312 | 0.001606 | 0.001551 | 0.001372 |
| mul_qs_test.test | RUN | 0.278917 | 0.624676 | 0.769780 | 0.001691 | 0.001592 | 0.001454 |
| mul_qv_test.test | RUN | 0.331518 | 0.856258 | 1.000674 | 0.001554 | 0.001736 | 0.001518 |
| mul_qq_test.test | RUN | 0.326982 | 0.854215 | 0.967445 | 0.001732 | 0.001577 | 0.001447 |
| mul_eq_qq_test.test | RUN | 0.322639 | 0.868582 | 0.956564 | 0.001744 | 0.001564 | 0.001458 |
| plus_eq_qq_test.test | RUN | 0.275273 | 0.622274 | 0.766377 | 0.001528 | 0.001514 | 0.001614 |
| plus_qq_test.test | RUN | 0.264662 | 0.624349 | 0.776829 | 0.001578 | 0.001605 | 0.001288 |
| scalar_cast_q_test.test | RUN | 0.264745 | 0.589809 | 0.767258 | 0.001552 | 0.001388 | 0.001424 |
| slerp_test.test | RUN | 0.287755 | 1.215359 | 0.929726 | 0.021666 | 0.017850 | 0.018465 |
| convert_to_test.test | RUN | 0.403266 | 1.122700 | 1.432302 | 0.001667 | 0.001410 | 0.001564 |
| rot_mat_test.test | RUN | 0.649486 | 5.208610 | 4.631131 | 0.043854 | 0.043628 | 0.048751 |
| rot_quat_test.test | RUN | 0.340892 | 1.031059 | 1.021773 | 0.001552 | 0.001652 | 0.001668 |
| rotx_mat_test.test | RUN | 0.359654 | 1.369971 | 1.334520 | 0.001617 | 0.001648 | 0.001389 |
| rotx_quat_test.test | RUN | 0.325156 | 0.878300 | 0.945599 | 0.001620 | 0.001672 | 0.001568 |
| roty_mat_test.test | RUN | 0.360690 | 1.346201 | 1.297254 | 0.001586 | 0.001768 | 0.001601 |
| roty_quat_test.test | RUN | 0.315577 | 0.874613 | 0.958681 | 0.001720 | 0.001706 | 0.001578 |
| rotz_mat_test.test | RUN | 0.362355 | 1.547458 | 1.421425 | 0.001721 | 0.001635 | 0.001525 |
| rotz_quat_test.test | RUN | 0.325886 | 0.845625 | 0.886708 | 0.001605 | 0.001652 | 0.001561 |
| zero_vec_test.test | RUN | 0.287333 | 0.744244 | 0.786387 | 0.001624 | 0.001634 | 0.001424 |
| zero_mat_test.test | RUN | 0.346288 | 1.240065 | 1.152752 | 0.001507 | 0.001395 | 0.001535 |
| zero_quat_test.test | RUN | 0.276853 | 0.635792 | 0.771029 | 0.001214 | 0.001560 | 0.001433 |
| identity_mat_test.test | RUN | 0.316383 | 0.899357 | 0.948539 | 0.001481 | 0.001483 | 0.001599 |
| identity_quat_test.test | RUN | 0.264483 | 0.591943 | 0.746411 | 0.001658 | 0.001682 | 0.001554 |
| col_test.test | RUN | 0.521273 | 1.930208 | 2.181957 | 0.001601 | 0.001524 | 0.001606 |
| col_mat_test.test | RUN | 0.338415 | 0.841138 | 1.038936 | 0.001501 | 0.001520 | 0.001606 |
| neg_col_test.test | RUN | 0.369759 | 1.192261 | 1.335698 | 0.001637 | 0.001640 | 0.001525 |
| neg_row_test.test | RUN | 0.397475 | 1.257182 | 1.308751 | 0.001644 | 0.001493 | 0.001460 |
| del_col_test.test | RUN | 0.405902 | 1.347881 | 1.358523 | 0.001590 | 0.001582 | 0.001522 |
| del_row_test.test | RUN | 0.406274 | 1.321433 | 1.355854 | 0.001683 | 0.001605 | 0.001464 |
| del_row_col_test.test | RUN | 0.570941 | 2.494062 | 2.524697 | 0.001608 | 0.001637 | 0.001512 |
| swap_cols_test.test | RUN | 0.695139 | 3.416773 | 3.161479 | 0.001650 | 0.001586 | 0.001550 |
| swap_rows_test.test | RUN | 0.726364 | 3.519258 | 3.091402 | 0.001714 | 0.001472 | 0.001525 |
| diag_test.test | RUN | 0.348120 | 0.905044 | 1.157258 | 0.001659 | 0.001604 | 0.001564 |
| diag_mat_test.test | RUN | 0.340196 | 0.893482 | 1.064588 | 0.001658 | 0.001609 | 0.001543 |
| row_test.test | RUN | 0.523988 | 1.919822 | 2.177690 | 0.001581 | 0.001581 | 0.001585 |
| row_mat_test.test | RUN | 0.351464 | 0.833684 | 0.982363 | 0.001566 | 0.001438 | 0.001511 |
| transpose_test.test | RUN | 0.405295 | 1.300478 | 1.392852 | 0.001376 | 0.001520 | 0.001399 |
| translation_test.test | RUN | 0.325842 | 0.812751 | 1.034341 | 0.001526 | 0.001571 | 0.001582 |
| translation_mat_test.test | RUN | 0.344715 | 0.831195 | 1.122786 | 0.001401 | 0.001424 | 0.001394 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.115065 | 0.228110 | 0.293282 | — | — | — |
| swizzle2_test2.test | RUN | 0.144996 | 0.351444 | 0.414956 | 0.001413 | 0.001510 | 0.001519 |
| swizzle2_test3.test | RUN | 0.139145 | 0.350983 | 0.408300 | 0.001475 | 0.001594 | 0.001502 |
| swizzle2_test4.test | RUN | 0.143166 | 0.351674 | 0.409007 | 0.001630 | 0.001431 | 0.001497 |
| swizzle2_test.test | RUN | 0.455609 | 0.976070 | 1.323414 | 0.001611 | 0.001418 | 0.001497 |
| swizzle3_test2.test | RUN | 0.163779 | 0.389930 | 0.465309 | 0.001568 | 0.001505 | 0.001526 |
| swizzle3_test3.test | RUN | 0.163119 | 0.376548 | 0.470815 | 0.001177 | 0.001698 | 0.001384 |
| swizzle3_test4.test | RUN | 0.163726 | 0.378385 | 0.468616 | 0.001750 | 0.001541 | 0.001349 |
| swizzle3_test.test | RUN | 0.452061 | 0.992649 | 1.318865 | 0.001659 | 0.001644 | 0.001499 |
| swizzle4_test2.test | RUN | 0.270604 | 0.544452 | 0.750494 | 0.001502 | 0.001653 | 0.001536 |
| swizzle4_test3.test | RUN | 0.268777 | 0.546684 | 0.740146 | 0.001625 | 0.001550 | 0.001317 |
| swizzle4_test4.test | RUN | 0.268244 | 0.562542 | 0.757052 | 0.001446 | 0.001611 | 0.001448 |
| swizzle4_test.test | RUN | 0.440720 | 1.088307 | 1.384761 | 0.001408 | 0.001628 | 0.001509 |
| deduce_scalar_test.test | COMPILE | 0.022537 | 0.051883 | 0.069460 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.175241 | 0.415823 | 0.503880 | 0.001473 | 0.001289 | 0.001520 |
| deduce_scalar_mv_test.test | RUN | 0.211617 | 0.475040 | 0.587318 | 0.001584 | 0.001498 | 0.001490 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.019017 | 0.033834 | 0.056506 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.021720 | 0.046102 | 0.064726 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.021460 | 0.044906 | 0.062157 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.020865 | 0.046068 | 0.060409 | — | — | — |
| interop_test.test | RUN | 0.218453 | 0.603490 | 0.750170 | 0.000748 | 0.000741 | 0.001498 |
| transform_test.test | RUN | 0.333108 | 0.845165 | 1.167233 | 0.001164 | 0.001167 | 0.001088 |
| projection_test.test | RUN | 0.292273 | 0.676147 | 0.793788 | 0.001237 | 0.001123 | 0.001158 |
| scalar_traits_test.test | COMPILE | 0.021598 | 0.047260 | 0.065925 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973× | 0.970×, 0.976× | 1.021× |
| clang | 1.033× | 1.047×, 1.020× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001017s | 0.001003s | 0.001011s | byte equality observed |
| access_q_test.test | 10 | 0.001045s | 0.001020s | 0.001052s | byte equality observed |
| access_v_test.test | 10 | 0.001003s | 0.001013s | 0.001019s | byte equality observed |
| assign_test.test | 10 | 0.001013s | 0.001051s | 0.001060s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001029s | 0.001036s | 0.001039s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001020s | 0.001012s | 0.001049s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001018s | 0.001000s | 0.001025s | byte equality observed |
| col_mat_test.test | 10 | 0.001027s | 0.001034s | 0.001000s | byte equality observed |
| col_test.test | 10 | 0.001009s | 0.001029s | 0.001049s | byte equality observed |
| conjugate_test.test | 10 | 0.001025s | 0.001040s | 0.001020s | byte equality observed |
| convert_to_test.test | 10 | 0.001035s | 0.001017s | 0.001056s | byte equality observed |
| cross_test.test | 10 | 0.001015s | 0.001044s | 0.001010s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001052s | 0.000984s | 0.001026s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001039s | 0.001014s | 0.001067s | byte equality observed |
| del_col_test.test | 10 | 0.001061s | 0.000995s | 0.001009s | byte equality observed |
| del_row_col_test.test | 10 | 0.001034s | 0.001011s | 0.001042s | byte equality observed |
| del_row_test.test | 10 | 0.001008s | 0.001004s | 0.001000s | byte equality observed |
| determinant_test.test | 10 | 0.001030s | 0.001073s | 0.001048s | byte equality observed |
| diag_mat_test.test | 10 | 0.001020s | 0.001024s | 0.001041s | byte equality observed |
| diag_test.test | 10 | 0.001040s | 0.000993s | 0.001025s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001026s | 0.001001s | 0.001033s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001040s | 0.001041s | 0.001046s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001036s | 0.001044s | 0.001066s | byte equality observed |
| div_ms_test.test | 10 | 0.001027s | 0.001044s | 0.001014s | byte equality observed |
| div_qs_test.test | 10 | 0.001030s | 0.001022s | 0.001037s | byte equality observed |
| div_vs_test.test | 10 | 0.001004s | 0.001040s | 0.001017s | byte equality observed |
| dot_qq_test.test | 10 | 0.001017s | 0.001033s | 0.001047s | byte equality observed |
| dot_vv_test.test | 10 | 0.001020s | 0.001005s | 0.001012s | byte equality observed |
| eq_mm_test.test | 10 | 0.001016s | 0.001033s | 0.001001s | byte equality observed |
| eq_qq_test.test | 10 | 0.001031s | 0.001031s | 0.001027s | byte equality observed |
| eq_vv_test.test | 10 | 0.001023s | 0.000993s | 0.001019s | byte equality observed |
| identity_mat_test.test | 10 | 0.001031s | 0.001009s | 0.000998s | byte equality observed |
| identity_quat_test.test | 10 | 0.001020s | 0.001052s | 0.000992s | byte equality observed |
| interop_test.test | 10 | 0.000469s | 0.000469s | 0.001005s | byte equality observed |
| inverse_m_test.test | 10 | 0.001094s | 0.001063s | 0.001044s | byte equality observed |
| inverse_q_test.test | 10 | 0.001051s | 0.001040s | 0.000969s | byte equality observed |
| mag_q_test.test | 10 | 0.001051s | 0.001015s | 0.001001s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001028s | 0.001056s | 0.000998s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001017s | 0.001030s | 0.000992s | byte equality observed |
| mag_v_test.test | 9 | 0.001026s | 0.000998s | 0.001023s | byte equality observed |
| mat_index_test.test | 10 | 0.001026s | 0.001028s | 0.000993s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001031s | 0.001035s | 0.001015s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001017s | 0.000989s | 0.000998s | byte equality observed |
| math_test.test | 10 | 0.001522s | 0.001481s | 0.001348s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001017s | 0.001001s | 0.001029s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001029s | 0.001020s | 0.001012s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001006s | 0.001002s | 0.001030s | byte equality observed |
| minus_m_test.test | 10 | 0.000988s | 0.000992s | 0.001031s | byte equality observed |
| minus_mm_test.test | 10 | 0.001026s | 0.001041s | 0.001005s | byte equality observed |
| minus_q_test.test | 10 | 0.001044s | 0.001019s | 0.001004s | byte equality observed |
| minus_qq_test.test | 10 | 0.000999s | 0.001000s | 0.000996s | byte equality observed |
| minus_v_test.test | 10 | 0.001015s | 0.001018s | 0.001033s | byte equality observed |
| minus_vv_test.test | 10 | 0.001000s | 0.001000s | 0.001024s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001046s | 0.001010s | 0.001026s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001030s | 0.001006s | 0.001028s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001018s | 0.001047s | 0.001018s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001042s | 0.001009s | 0.001031s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001010s | 0.000993s | 0.001025s | byte equality observed |
| mul_mm_test.test | 10 | 0.000999s | 0.001014s | 0.001047s | byte equality observed |
| mul_ms_test.test | 10 | 0.001036s | 0.001035s | 0.001049s | byte equality observed |
| mul_mv_test.test | 10 | 0.001030s | 0.000995s | 0.000999s | byte equality observed |
| mul_qq_test.test | 10 | 0.001035s | 0.000988s | 0.001031s | byte equality observed |
| mul_qs_test.test | 10 | 0.001034s | 0.001001s | 0.001031s | byte equality observed |
| mul_qv_test.test | 10 | 0.001018s | 0.001013s | 0.001052s | byte equality observed |
| mul_sm_test.test | 10 | 0.001061s | 0.000981s | 0.001039s | byte equality observed |
| mul_sv_test.test | 10 | 0.001030s | 0.001004s | 0.001007s | byte equality observed |
| mul_vm_test.test | 10 | 0.001037s | 0.001059s | 0.001011s | byte equality observed |
| mul_vs_test.test | 10 | 0.001017s | 0.000994s | 0.001048s | byte equality observed |
| neg_col_test.test | 10 | 0.001029s | 0.000962s | 0.001019s | byte equality observed |
| neg_row_test.test | 10 | 0.001032s | 0.000984s | 0.001026s | byte equality observed |
| normalize_q_test.test | 10 | 0.001048s | 0.001012s | 0.001033s | byte equality observed |
| normalize_v_test.test | 10 | 0.001054s | 0.001016s | 0.001028s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001021s | 0.001008s | 0.001017s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001018s | 0.001018s | 0.001021s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001043s | 0.000994s | 0.001031s | byte equality observed |
| plus_mm_test.test | 10 | 0.001043s | 0.001024s | 0.001002s | byte equality observed |
| plus_qq_test.test | 10 | 0.001045s | 0.001025s | 0.001046s | byte equality observed |
| plus_vv_test.test | 10 | 0.001012s | 0.000992s | 0.001012s | byte equality observed |
| projection_test.test | 10 | 0.001074s | 0.000995s | 0.001009s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001028s | 0.001001s | 0.001033s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000980s | 0.001020s | 0.000982s | byte equality observed |
| rot_mat_test.test | 1 | 0.029881s | 0.030662s | 0.033021s | byte equality observed |
| rot_quat_test.test | 10 | 0.000956s | 0.000936s | 0.000978s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001027s | 0.000981s | 0.001031s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001020s | 0.001063s | 0.001028s | byte equality observed |
| roty_mat_test.test | 10 | 0.001032s | 0.001074s | 0.001090s | byte equality observed |
| roty_quat_test.test | 10 | 0.001047s | 0.001027s | 0.001064s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001070s | 0.001061s | 0.001110s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001038s | 0.001003s | 0.001126s | byte equality observed |
| row_mat_test.test | 10 | 0.001040s | 0.001002s | 0.001015s | byte equality observed |
| row_test.test | 10 | 0.001047s | 0.001017s | 0.001041s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001029s | 0.001027s | 0.001040s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001043s | 0.001035s | 0.001051s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001002s | 0.000982s | 0.000982s | byte equality observed |
| slerp_test.test | 2 | 0.014761s | 0.012112s | 0.013349s | byte equality observed |
| swap_cols_test.test | 10 | 0.000959s | 0.000942s | 0.000954s | byte equality observed |
| swap_rows_test.test | 10 | 0.001031s | 0.001000s | 0.000989s | byte equality observed |
| swizzle2_test.test | 10 | 0.001049s | 0.001055s | 0.001015s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001009s | 0.000999s | 0.001068s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001056s | 0.001019s | 0.001076s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001025s | 0.001031s | 0.001056s | byte equality observed |
| swizzle3_test.test | 10 | 0.001006s | 0.000990s | 0.001035s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001002s | 0.000977s | 0.001054s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001018s | 0.000981s | 0.001088s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001008s | 0.001025s | 0.001096s | byte equality observed |
| swizzle4_test.test | 10 | 0.000995s | 0.001051s | 0.001092s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001012s | 0.000993s | 0.001142s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001041s | 0.001014s | 0.001079s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001009s | 0.001027s | 0.001126s | byte equality observed |
| to_string_test.test | 10 | 0.001084s | 0.001027s | 0.001222s | byte equality observed |
| transform_test.test | 10 | 0.001059s | 0.001003s | 0.001133s | byte equality observed |
| translation_mat_test.test | 10 | 0.001022s | 0.000999s | 0.001171s | byte equality observed |
| translation_test.test | 10 | 0.001042s | 0.000994s | 0.001162s | byte equality observed |
| transpose_test.test | 10 | 0.001024s | 0.001037s | 0.001131s | byte equality observed |
| vec_index_test.test | 10 | 0.001022s | 0.001031s | 0.001178s | byte equality observed |
| vec_register_test.test | 10 | 0.001021s | 0.001006s | 0.001171s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001023s | 0.001012s | 0.001145s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001000s | 0.000998s | 0.001155s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001041s | 0.001009s | 0.001138s | byte equality observed |
| zero_mat_test.test | 10 | 0.001036s | 0.000987s | 0.001187s | byte equality observed |
| zero_quat_test.test | 10 | 0.001026s | 0.000976s | 0.001167s | byte equality observed |
| zero_vec_test.test | 10 | 0.001021s | 0.001004s | 0.001152s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
