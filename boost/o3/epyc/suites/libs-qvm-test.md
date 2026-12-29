# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.203882 | 0.524857 | 0.544922 | 0.001838 | 0.001906 | 0.001856 |
| mat_traits_array_test.test | RUN | 0.160199 | 0.502639 | 0.403965 | 0.001554 | 0.001281 | 0.001297 |
| mat_traits_std_array_test.test | RUN | 0.156518 | 0.395824 | 0.406734 | 0.001520 | 0.001484 | 0.001380 |
| vec_traits_array_test.test | RUN | 0.141612 | 0.394611 | 0.361159 | 0.001377 | 0.001470 | 0.001272 |
| vec_traits_gnuc_test.test | RUN | 0.237245 | 0.480359 | 0.648467 | 0.001684 | 0.001376 | 0.001439 |
| vec_traits_std_array_test.test | RUN | 0.132506 | 0.317088 | 0.353182 | 0.001752 | 0.001450 | 0.001656 |
| quat_traits_array_test.test | RUN | 0.132428 | 0.417566 | 0.350354 | 0.001360 | 0.001389 | 0.001362 |
| quat_traits_std_array_test.test | RUN | 0.130460 | 0.319764 | 0.347377 | 0.001399 | 0.001509 | 0.001522 |
| access_m_test.test | RUN | 0.209533 | 0.728384 | 0.816388 | 0.001193 | 0.001618 | 0.001494 |
| access_m_fail1.test | COMPILE_FAIL | 0.019693 | 0.032882 | 0.051877 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019579 | 0.034288 | 0.057400 | — | — | — |
| access_q_test.test | RUN | 0.181212 | 0.376662 | 0.481256 | 0.001547 | 0.001734 | 0.001544 |
| access_q_fail.test | COMPILE_FAIL | 0.015908 | 0.027119 | 0.046949 | — | — | — |
| access_v_test.test | RUN | 0.177041 | 0.396978 | 0.460033 | 0.001472 | 0.001459 | 0.001615 |
| access_v_fail1.test | COMPILE_FAIL | 0.014398 | 0.024780 | 0.044370 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014201 | 0.025357 | 0.045079 | — | — | — |
| assign_test.test | RUN | 0.263934 | 0.622250 | 0.842229 | 0.001709 | 0.001772 | 0.001484 |
| to_string_test.test | RUN | 0.296131 | 1.005477 | 5.144829 | 0.001409 | 0.001169 | 0.001728 |
| cmp_vv_test.test | RUN | 0.216855 | 0.499944 | 0.575268 | 0.001150 | 0.001498 | 0.001488 |
| cross_test.test | RUN | 0.215960 | 0.464341 | 0.571227 | 0.001515 | 0.001618 | 0.001440 |
| div_eq_vs_test.test | RUN | 0.208172 | 0.421913 | 0.568823 | 0.001608 | 0.001474 | 0.001650 |
| div_vs_test.test | RUN | 0.219747 | 0.537287 | 0.591140 | 0.001362 | 0.001513 | 0.001457 |
| dot_vv_test.test | RUN | 0.210036 | 0.488282 | 0.566990 | 0.001543 | 0.001360 | 0.001394 |
| eq_vv_test.test | RUN | 0.217968 | 0.509936 | 0.622513 | 0.001270 | 0.001502 | 0.001350 |
| mag_v_test.test | RUN | 0.206421 | 0.424506 | 0.513688 | 0.001764 | 0.001588 | 0.001690 |
| mag_sqr_v_test.test | RUN | 0.199466 | 0.430374 | 0.540960 | 0.001442 | 0.001420 | 0.001264 |
| minus_v_test.test | RUN | 0.209252 | 0.502115 | 0.586876 | 0.001212 | 0.001560 | 0.001524 |
| minus_eq_vv_test.test | RUN | 0.203220 | 0.478973 | 0.555441 | 0.001344 | 0.001616 | 0.001409 |
| minus_vv_test.test | RUN | 0.218794 | 0.536816 | 0.614035 | 0.001761 | 0.001390 | 0.001523 |
| mul_eq_vs_test.test | RUN | 0.212276 | 0.418731 | 0.544146 | 0.001377 | 0.001555 | 0.001619 |
| mul_vs_test.test | RUN | 0.212308 | 0.508648 | 0.611907 | 0.001413 | 0.001780 | 0.001597 |
| mul_sv_test.test | RUN | 0.224160 | 0.528713 | 0.616344 | 0.001310 | 0.001677 | 0.001633 |
| mul_vm_test.test | RUN | 0.290058 | 0.902220 | 0.952209 | 0.001379 | 0.001521 | 0.001738 |
| normalize_v_test.test | RUN | 0.213821 | 0.643562 | 0.583268 | 0.001346 | 0.001524 | 0.001563 |
| plus_eq_vv_test.test | RUN | 0.208541 | 0.467764 | 0.592133 | 0.001327 | 0.001475 | 0.001792 |
| plus_vv_test.test | RUN | 0.213835 | 0.530453 | 0.613167 | 0.001450 | 0.001726 | 0.001594 |
| scalar_cast_v_test.test | RUN | 0.201485 | 0.401660 | 0.525495 | 0.001553 | 0.001608 | 0.001465 |
| vec_index_test.test | RUN | 0.177665 | 0.450762 | 0.484387 | 0.003222 | 0.001651 | 0.001544 |
| vec_register_test.test | RUN | 0.117081 | 0.407501 | 0.341257 | 0.002082 | 0.001933 | 0.001604 |
| cmp_mm_test.test | RUN | 0.393139 | 1.183058 | 1.211222 | 0.001804 | 0.001724 | 0.001598 |
| determinant_test.test | RUN | 0.242925 | 0.584995 | 0.664400 | 0.001690 | 0.001595 | 0.001619 |
| div_eq_ms_test.test | RUN | 0.254492 | 0.549671 | 0.750696 | 0.001743 | 0.001460 | 0.001677 |
| div_ms_test.test | RUN | 0.285751 | 0.872302 | 0.900993 | 0.001582 | 0.001868 | 0.001675 |
| eq_mm_test.test | RUN | 0.344505 | 1.043837 | 1.148672 | 0.002188 | 0.001722 | 0.001421 |
| minus_m_test.test | RUN | 0.282529 | 0.845504 | 0.870289 | 0.001699 | 0.001769 | 0.001660 |
| minus_eq_mm_test.test | RUN | 0.268935 | 0.795719 | 0.818889 | 0.001452 | 0.001361 | 0.001668 |
| minus_mm_test.test | RUN | 0.302091 | 1.001865 | 0.965442 | 0.001627 | 0.001717 | 0.001712 |
| mul_eq_mm_test.test | RUN | 0.259266 | 0.751641 | 0.723391 | 0.001745 | 0.001608 | 0.001578 |
| mul_eq_ms_test.test | RUN | 0.238862 | 0.561946 | 0.741784 | 0.001481 | 0.001628 | 0.001566 |
| mul_mm_test.test | RUN | 0.343621 | 1.667263 | 1.227810 | 0.001444 | 0.001484 | 0.001710 |
| mul_ms_test.test | RUN | 0.283275 | 0.889543 | 0.935486 | 0.001421 | 0.001792 | 0.001634 |
| mul_sm_test.test | RUN | 0.289607 | 0.885359 | 0.939075 | 0.001764 | 0.001712 | 0.001634 |
| mul_mv_test.test | RUN | 0.295240 | 0.951698 | 0.950862 | 0.001688 | 0.001401 | 0.001719 |
| inverse_m_test.test | RUN | 0.372788 | 1.727319 | 1.349588 | 0.001873 | 0.001602 | 0.001672 |
| plus_eq_mm_test.test | RUN | 0.261630 | 0.859724 | 0.821165 | 0.001678 | 0.001600 | 0.001680 |
| plus_mm_test.test | RUN | 0.299758 | 1.038279 | 0.974797 | 0.001476 | 0.001573 | 0.001560 |
| scalar_cast_m_test.test | RUN | 0.229623 | 0.493625 | 0.606875 | 0.001722 | 0.001687 | 0.001630 |
| mat_index_test.test | RUN | 0.190588 | 0.437229 | 0.539445 | 0.001519 | 0.001553 | 0.001596 |
| cmp_qq_test.test | RUN | 0.211624 | 0.413293 | 0.511116 | 0.001700 | 0.001620 | 0.001635 |
| conjugate_test.test | RUN | 0.205424 | 0.426239 | 0.525582 | 0.001478 | 0.001615 | 0.001509 |
| normalize_q_test.test | RUN | 0.205725 | 0.474706 | 0.517323 | 0.001736 | 0.001644 | 0.001339 |
| div_eq_qs_test.test | RUN | 0.196786 | 0.389609 | 0.491230 | 0.001592 | 0.001710 | 0.001658 |
| div_qs_test.test | RUN | 0.205074 | 0.422033 | 0.523528 | 0.001582 | 0.001614 | 0.001556 |
| dot_qq_test.test | RUN | 0.216407 | 0.405593 | 0.530865 | 0.001624 | 0.001750 | 0.001500 |
| eq_qq_test.test | RUN | 0.219568 | 0.433860 | 0.520103 | 0.001796 | 0.001664 | 0.001663 |
| inverse_q_test.test | RUN | 0.249553 | 0.574646 | 0.644348 | 0.001799 | 0.001555 | 0.001747 |
| mag_q_test.test | RUN | 0.202660 | 0.437731 | 0.514168 | 0.001467 | 0.001361 | 0.001433 |
| mag_sqr_q_test.test | RUN | 0.207645 | 0.426577 | 0.522108 | 0.001530 | 0.001740 | 0.001330 |
| minus_q_test.test | RUN | 0.210170 | 0.427500 | 0.504381 | 0.001778 | 0.001677 | 0.001605 |
| minus_eq_qq_test.test | RUN | 0.204277 | 0.417775 | 0.487233 | 0.001905 | 0.001496 | 0.001722 |
| minus_qq_test.test | RUN | 0.203305 | 0.427097 | 0.506858 | 0.001523 | 0.001410 | 0.001347 |
| mul_eq_qs_test.test | RUN | 0.213775 | 0.396952 | 0.508809 | 0.001570 | 0.001626 | 0.001458 |
| mul_qs_test.test | RUN | 0.207952 | 0.420924 | 0.509404 | 0.001700 | 0.001649 | 0.001656 |
| mul_qv_test.test | RUN | 0.251298 | 0.545572 | 0.639132 | 0.001777 | 0.001613 | 0.001735 |
| mul_qq_test.test | RUN | 0.242281 | 0.556179 | 0.658471 | 0.001503 | 0.001357 | 0.001518 |
| mul_eq_qq_test.test | RUN | 0.244090 | 0.557751 | 0.619221 | 0.001692 | 0.001564 | 0.001490 |
| plus_eq_qq_test.test | RUN | 0.207517 | 0.420888 | 0.514256 | 0.001436 | 0.001580 | 0.001379 |
| plus_qq_test.test | RUN | 0.208407 | 0.420134 | 0.516536 | 0.001663 | 0.001465 | 0.001674 |
| scalar_cast_q_test.test | RUN | 0.201736 | 0.393817 | 0.516672 | 0.001419 | 0.001296 | 0.001526 |
| slerp_test.test | RUN | 0.217651 | 0.769760 | 0.599283 | 0.013214 | 0.011544 | 0.013254 |
| convert_to_test.test | RUN | 0.315730 | 0.715201 | 0.994709 | 0.001909 | 0.001626 | 0.001751 |
| rot_mat_test.test | RUN | 0.484779 | 3.347620 | 3.092495 | 0.038870 | 0.031541 | 0.028733 |
| rot_quat_test.test | RUN | 0.303844 | 0.670373 | 0.694647 | 0.001477 | 0.003189 | 0.001650 |
| rotx_mat_test.test | RUN | 0.266944 | 0.938290 | 0.897559 | 0.001588 | 0.001758 | 0.001627 |
| rotx_quat_test.test | RUN | 0.250067 | 0.638166 | 0.648451 | 0.001593 | 0.001714 | 0.001641 |
| roty_mat_test.test | RUN | 0.263929 | 0.898111 | 0.858775 | 0.001750 | 0.001662 | 0.001502 |
| roty_quat_test.test | RUN | 0.242449 | 0.573360 | 0.586208 | 0.001726 | 0.001622 | 0.001674 |
| rotz_mat_test.test | RUN | 0.267201 | 1.010513 | 0.928363 | 0.001432 | 0.001414 | 0.001710 |
| rotz_quat_test.test | RUN | 0.241819 | 0.572915 | 0.617797 | 0.001804 | 0.001582 | 0.001388 |
| zero_vec_test.test | RUN | 0.207464 | 0.499275 | 0.515682 | 0.001694 | 0.001361 | 0.001463 |
| zero_mat_test.test | RUN | 0.251877 | 0.802841 | 0.774720 | 0.001629 | 0.001742 | 0.001462 |
| zero_quat_test.test | RUN | 0.200535 | 0.420699 | 0.495050 | 0.001246 | 0.001642 | 0.001714 |
| identity_mat_test.test | RUN | 0.245552 | 0.605122 | 0.643535 | 0.001341 | 0.001491 | 0.001601 |
| identity_quat_test.test | RUN | 0.202895 | 0.446985 | 0.506987 | 0.001664 | 0.001768 | 0.001617 |
| col_test.test | RUN | 0.352365 | 1.355239 | 1.468124 | 0.001704 | 0.001608 | 0.001715 |
| col_mat_test.test | RUN | 0.236233 | 0.620592 | 0.655785 | 0.001557 | 0.002194 | 0.001692 |
| neg_col_test.test | RUN | 0.268354 | 0.866138 | 0.881092 | 0.001439 | 0.001710 | 0.001580 |
| neg_row_test.test | RUN | 0.272792 | 0.869447 | 0.860480 | 0.001705 | 0.001703 | 0.001588 |
| del_col_test.test | RUN | 0.277250 | 0.886339 | 0.914849 | 0.001730 | 0.001817 | 0.001655 |
| del_row_test.test | RUN | 0.281390 | 0.867496 | 0.926751 | 0.001642 | 0.001718 | 0.001684 |
| del_row_col_test.test | RUN | 0.383774 | 1.593498 | 1.691454 | 0.001759 | 0.001597 | 0.001578 |
| swap_cols_test.test | RUN | 0.478355 | 2.134832 | 2.097631 | 0.001790 | 0.001475 | 0.001549 |
| swap_rows_test.test | RUN | 0.508147 | 2.269281 | 2.050522 | 0.001394 | 0.001719 | 0.001249 |
| diag_test.test | RUN | 0.273035 | 0.578963 | 0.764057 | 0.001596 | 0.001509 | 0.001394 |
| diag_mat_test.test | RUN | 0.273765 | 0.602922 | 0.718127 | 0.001758 | 0.001508 | 0.001646 |
| row_test.test | RUN | 0.375055 | 1.273145 | 1.484035 | 0.001665 | 0.001533 | 0.001700 |
| row_mat_test.test | RUN | 0.260159 | 0.572684 | 0.676170 | 0.001334 | 0.001586 | 0.001668 |
| transpose_test.test | RUN | 0.290368 | 0.837800 | 0.909122 | 0.001418 | 0.001658 | 0.001444 |
| translation_test.test | RUN | 0.235420 | 0.528321 | 0.691613 | 0.001566 | 0.001781 | 0.001598 |
| translation_mat_test.test | RUN | 0.256852 | 0.548806 | 0.708222 | 0.001504 | 0.001286 | 0.001640 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.090586 | 0.162452 | 0.196776 | — | — | — |
| swizzle2_test2.test | RUN | 0.109733 | 0.250548 | 0.277930 | 0.001540 | 0.001466 | 0.001468 |
| swizzle2_test3.test | RUN | 0.109764 | 0.238533 | 0.278885 | 0.001316 | 0.001300 | 0.001447 |
| swizzle2_test4.test | RUN | 0.111520 | 0.236181 | 0.284448 | 0.001438 | 0.001734 | 0.001684 |
| swizzle2_test.test | RUN | 0.338943 | 0.646876 | 0.877276 | 0.001781 | 0.001633 | 0.001656 |
| swizzle3_test2.test | RUN | 0.123289 | 0.247788 | 0.326785 | 0.001669 | 0.001689 | 0.001268 |
| swizzle3_test3.test | RUN | 0.122446 | 0.247740 | 0.327857 | 0.001255 | 0.001512 | 0.001164 |
| swizzle3_test4.test | RUN | 0.127185 | 0.258690 | 0.317850 | 0.001399 | 0.001516 | 0.001706 |
| swizzle3_test.test | RUN | 0.334937 | 0.650473 | 0.866521 | 0.001715 | 0.001392 | 0.001620 |
| swizzle4_test2.test | RUN | 0.204932 | 0.344988 | 0.496701 | 0.001446 | 0.001850 | 0.001619 |
| swizzle4_test3.test | RUN | 0.206452 | 0.353080 | 0.491075 | 0.001436 | 0.001582 | 0.001531 |
| swizzle4_test4.test | RUN | 0.206326 | 0.361060 | 0.485176 | 0.001670 | 0.001348 | 0.001470 |
| swizzle4_test.test | RUN | 0.338547 | 0.702236 | 0.897131 | 0.001402 | 0.001410 | 0.001593 |
| deduce_scalar_test.test | COMPILE | 0.018036 | 0.036966 | 0.054008 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.136504 | 0.274788 | 0.321653 | 0.001413 | 0.001484 | 0.001450 |
| deduce_scalar_mv_test.test | RUN | 0.163879 | 0.320825 | 0.403228 | 0.001364 | 0.001456 | 0.001594 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014964 | 0.023739 | 0.042869 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.016191 | 0.033116 | 0.044555 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.016304 | 0.029701 | 0.043775 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015649 | 0.029717 | 0.046614 | — | — | — |
| interop_test.test | RUN | 0.142367 | 0.322683 | 0.546578 | 0.000658 | 0.000538 | 0.001594 |
| transform_test.test | RUN | 0.311047 | 0.556461 | 0.708348 | 0.001345 | 0.001131 | 0.001172 |
| projection_test.test | RUN | 0.213796 | 0.418719 | 0.504101 | 0.001510 | 0.001217 | 0.001191 |
| scalar_traits_test.test | COMPILE | 0.016829 | 0.032881 | 0.048400 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.966× | 0.965×, 0.967× | 1.022× |
| clang | 0.958× | 0.968×, 0.948× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000885s | 0.000864s | 0.000870s | byte equality observed |
| access_q_test.test | 10 | 0.000875s | 0.000849s | 0.000866s | byte equality observed |
| access_v_test.test | 10 | 0.000873s | 0.000860s | 0.000870s | byte equality observed |
| assign_test.test | 10 | 0.000895s | 0.000875s | 0.000856s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000890s | 0.000866s | 0.000886s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000874s | 0.000832s | 0.000875s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000883s | 0.000878s | 0.000920s | byte equality observed |
| col_mat_test.test | 10 | 0.000874s | 0.000847s | 0.000893s | byte equality observed |
| col_test.test | 10 | 0.000878s | 0.000870s | 0.000882s | byte equality observed |
| conjugate_test.test | 10 | 0.000895s | 0.000853s | 0.000887s | byte equality observed |
| convert_to_test.test | 10 | 0.000876s | 0.000850s | 0.000893s | byte equality observed |
| cross_test.test | 10 | 0.000878s | 0.000844s | 0.000907s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000888s | 0.000856s | 0.000885s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000880s | 0.000866s | 0.000899s | byte equality observed |
| del_col_test.test | 10 | 0.000861s | 0.000861s | 0.000891s | byte equality observed |
| del_row_col_test.test | 10 | 0.000867s | 0.000860s | 0.000866s | byte equality observed |
| del_row_test.test | 10 | 0.000876s | 0.000854s | 0.000921s | byte equality observed |
| determinant_test.test | 10 | 0.000889s | 0.000863s | 0.000898s | byte equality observed |
| diag_mat_test.test | 10 | 0.000897s | 0.000864s | 0.000874s | byte equality observed |
| diag_test.test | 10 | 0.000876s | 0.000854s | 0.000879s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000864s | 0.000885s | 0.000873s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000874s | 0.000856s | 0.000877s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000859s | 0.000867s | 0.000878s | byte equality observed |
| div_ms_test.test | 10 | 0.000887s | 0.000861s | 0.000901s | byte equality observed |
| div_qs_test.test | 10 | 0.000863s | 0.000856s | 0.000891s | byte equality observed |
| div_vs_test.test | 10 | 0.000874s | 0.000840s | 0.000869s | byte equality observed |
| dot_qq_test.test | 10 | 0.000862s | 0.000857s | 0.000896s | byte equality observed |
| dot_vv_test.test | 10 | 0.000861s | 0.000847s | 0.000867s | byte equality observed |
| eq_mm_test.test | 10 | 0.000874s | 0.000853s | 0.000879s | byte equality observed |
| eq_qq_test.test | 10 | 0.000868s | 0.000856s | 0.000879s | byte equality observed |
| eq_vv_test.test | 10 | 0.000865s | 0.000858s | 0.000869s | byte equality observed |
| identity_mat_test.test | 10 | 0.000862s | 0.000853s | 0.000865s | byte equality observed |
| identity_quat_test.test | 10 | 0.000878s | 0.000855s | 0.000860s | byte equality observed |
| interop_test.test | 10 | 0.000421s | 0.000405s | 0.000862s | byte equality observed |
| inverse_m_test.test | 10 | 0.000935s | 0.000897s | 0.000943s | byte equality observed |
| inverse_q_test.test | 10 | 0.000872s | 0.000875s | 0.000896s | byte equality observed |
| mag_q_test.test | 10 | 0.000874s | 0.000859s | 0.000886s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000884s | 0.000862s | 0.000886s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000861s | 0.000853s | 0.000858s | byte equality observed |
| mag_v_test.test | 10 | 0.000872s | 0.000841s | 0.000892s | byte equality observed |
| mat_index_test.test | 10 | 0.000881s | 0.000862s | 0.000871s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000849s | 0.000859s | 0.000886s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000871s | 0.000856s | 0.000886s | byte equality observed |
| math_test.test | 10 | 0.001310s | 0.001240s | 0.001143s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000867s | 0.000868s | 0.000856s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000882s | 0.000854s | 0.000861s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000860s | 0.000872s | 0.000845s | byte equality observed |
| minus_m_test.test | 10 | 0.000856s | 0.000869s | 0.000871s | byte equality observed |
| minus_mm_test.test | 10 | 0.000873s | 0.000862s | 0.000877s | byte equality observed |
| minus_q_test.test | 10 | 0.000850s | 0.000863s | 0.000858s | byte equality observed |
| minus_qq_test.test | 10 | 0.000873s | 0.000881s | 0.000861s | byte equality observed |
| minus_v_test.test | 10 | 0.000862s | 0.000878s | 0.000881s | byte equality observed |
| minus_vv_test.test | 10 | 0.000888s | 0.000892s | 0.000876s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000885s | 0.000872s | 0.000858s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000858s | 0.000873s | 0.000873s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000889s | 0.000898s | 0.000874s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000869s | 0.000883s | 0.000879s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000882s | 0.000933s | 0.000879s | byte equality observed |
| mul_mm_test.test | 10 | 0.000887s | 0.000910s | 0.000858s | byte equality observed |
| mul_ms_test.test | 10 | 0.000872s | 0.000920s | 0.000878s | byte equality observed |
| mul_mv_test.test | 10 | 0.000879s | 0.000887s | 0.000869s | byte equality observed |
| mul_qq_test.test | 10 | 0.000878s | 0.000911s | 0.000869s | byte equality observed |
| mul_qs_test.test | 10 | 0.000859s | 0.000911s | 0.000870s | byte equality observed |
| mul_qv_test.test | 10 | 0.000886s | 0.000868s | 0.000894s | byte equality observed |
| mul_sm_test.test | 10 | 0.000878s | 0.000864s | 0.000886s | byte equality observed |
| mul_sv_test.test | 10 | 0.000870s | 0.000908s | 0.000855s | byte equality observed |
| mul_vm_test.test | 10 | 0.000860s | 0.000945s | 0.000867s | byte equality observed |
| mul_vs_test.test | 10 | 0.000875s | 0.000899s | 0.000857s | byte equality observed |
| neg_col_test.test | 10 | 0.000871s | 0.000894s | 0.000860s | byte equality observed |
| neg_row_test.test | 10 | 0.000877s | 0.000864s | 0.000865s | byte equality observed |
| normalize_q_test.test | 10 | 0.000885s | 0.000886s | 0.000857s | byte equality observed |
| normalize_v_test.test | 10 | 0.000866s | 0.000877s | 0.000871s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000884s | 0.000889s | 0.000878s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000882s | 0.000851s | 0.000853s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000895s | 0.000855s | 0.000878s | byte equality observed |
| plus_mm_test.test | 10 | 0.000867s | 0.000855s | 0.000862s | byte equality observed |
| plus_qq_test.test | 10 | 0.000886s | 0.000869s | 0.000853s | byte equality observed |
| plus_vv_test.test | 10 | 0.000881s | 0.000848s | 0.000855s | byte equality observed |
| projection_test.test | 10 | 0.000876s | 0.000869s | 0.000865s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000882s | 0.000854s | 0.000875s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000858s | 0.000848s | 0.000847s | byte equality observed |
| rot_mat_test.test | 1 | 0.025041s | 0.020401s | 0.019015s | byte equality observed |
| rot_quat_test.test | 10 | 0.000850s | 0.000844s | 0.000845s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000876s | 0.000901s | 0.000873s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000879s | 0.000859s | 0.000872s | byte equality observed |
| roty_mat_test.test | 10 | 0.000897s | 0.000865s | 0.000885s | byte equality observed |
| roty_quat_test.test | 10 | 0.000900s | 0.000855s | 0.000883s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000878s | 0.000891s | 0.000894s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000906s | 0.000861s | 0.000888s | byte equality observed |
| row_mat_test.test | 10 | 0.000868s | 0.000838s | 0.000861s | byte equality observed |
| row_test.test | 10 | 0.000886s | 0.000858s | 0.000878s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000875s | 0.000866s | 0.000894s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000868s | 0.000853s | 0.000875s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000871s | 0.000836s | 0.000833s | byte equality observed |
| slerp_test.test | 3 | 0.009867s | 0.008039s | 0.009187s | byte equality observed |
| swap_cols_test.test | 10 | 0.000855s | 0.000835s | 0.000864s | byte equality observed |
| swap_rows_test.test | 10 | 0.000860s | 0.000829s | 0.000885s | byte equality observed |
| swizzle2_test.test | 10 | 0.000860s | 0.000866s | 0.000912s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000883s | 0.000856s | 0.000898s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000863s | 0.000867s | 0.000906s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000883s | 0.000863s | 0.000894s | byte equality observed |
| swizzle3_test.test | 10 | 0.000868s | 0.000855s | 0.000887s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000878s | 0.000850s | 0.000867s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000891s | 0.000867s | 0.000867s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000873s | 0.000872s | 0.000864s | byte equality observed |
| swizzle4_test.test | 10 | 0.000886s | 0.000858s | 0.000859s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000872s | 0.000849s | 0.000872s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000876s | 0.000876s | 0.000855s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000869s | 0.000855s | 0.000855s | byte equality observed |
| to_string_test.test | 10 | 0.000919s | 0.000882s | 0.000903s | byte equality observed |
| transform_test.test | 10 | 0.000911s | 0.000865s | 0.000877s | byte equality observed |
| translation_mat_test.test | 10 | 0.000882s | 0.000863s | 0.000866s | byte equality observed |
| translation_test.test | 10 | 0.000858s | 0.000854s | 0.000868s | byte equality observed |
| transpose_test.test | 10 | 0.000870s | 0.000869s | 0.000840s | byte equality observed |
| vec_index_test.test | 10 | 0.000877s | 0.000870s | 0.000882s | byte equality observed |
| vec_register_test.test | 10 | 0.000889s | 0.000863s | 0.000852s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000880s | 0.000869s | 0.000875s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000886s | 0.000860s | 0.000885s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000893s | 0.000868s | 0.000872s | byte equality observed |
| zero_mat_test.test | 10 | 0.000878s | 0.000875s | 0.000874s | byte equality observed |
| zero_quat_test.test | 10 | 0.000868s | 0.000864s | 0.000894s | byte equality observed |
| zero_vec_test.test | 10 | 0.000874s | 0.000889s | 0.000884s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
