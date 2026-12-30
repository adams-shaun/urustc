# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.208919 | 0.514693 | 0.561531 | 0.001956 | 0.001722 | 0.002102 |
| mat_traits_array_test.test | RUN | 0.165734 | 0.507501 | 0.431030 | 0.001552 | 0.001283 | 0.001767 |
| mat_traits_std_array_test.test | RUN | 0.170189 | 0.387407 | 0.440947 | 0.001753 | 0.001633 | 0.001424 |
| vec_traits_array_test.test | RUN | 0.147472 | 0.399809 | 0.375348 | 0.001157 | 0.001465 | 0.001339 |
| vec_traits_gnuc_test.test | RUN | 0.262472 | 0.490980 | 0.713762 | 0.001643 | 0.001457 | 0.001360 |
| vec_traits_std_array_test.test | RUN | 0.143787 | 0.319029 | 0.377747 | 0.001591 | 0.001512 | 0.001489 |
| quat_traits_array_test.test | RUN | 0.142254 | 0.424056 | 0.380977 | 0.001563 | 0.001393 | 0.001444 |
| quat_traits_std_array_test.test | RUN | 0.142351 | 0.324278 | 0.380095 | 0.001503 | 0.001412 | 0.001743 |
| access_m_test.test | RUN | 0.225772 | 0.727672 | 0.862125 | 0.001537 | 0.001748 | 0.001596 |
| access_m_fail1.test | COMPILE_FAIL | 0.021651 | 0.033047 | 0.061611 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.021775 | 0.032624 | 0.056359 | — | — | — |
| access_q_test.test | RUN | 0.188618 | 0.391464 | 0.513754 | 0.001531 | 0.001754 | 0.001724 |
| access_q_fail.test | COMPILE_FAIL | 0.017009 | 0.026405 | 0.049363 | — | — | — |
| access_v_test.test | RUN | 0.188573 | 0.391369 | 0.493828 | 0.001553 | 0.001618 | 0.001804 |
| access_v_fail1.test | COMPILE_FAIL | 0.015248 | 0.023894 | 0.047636 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.015668 | 0.025355 | 0.047038 | — | — | — |
| assign_test.test | RUN | 0.282420 | 0.642334 | 0.896565 | 0.001696 | 0.001824 | 0.001755 |
| to_string_test.test | RUN | 0.330331 | 1.015316 | 5.377534 | 0.001400 | 0.001730 | 0.001830 |
| cmp_vv_test.test | RUN | 0.231923 | 0.509484 | 0.598754 | 0.001662 | 0.001518 | 0.001716 |
| cross_test.test | RUN | 0.231124 | 0.482634 | 0.597189 | 0.001572 | 0.001705 | 0.001398 |
| div_eq_vs_test.test | RUN | 0.224329 | 0.426227 | 0.590383 | 0.001533 | 0.001722 | 0.001676 |
| div_vs_test.test | RUN | 0.232842 | 0.539187 | 0.607305 | 0.001300 | 0.001768 | 0.001486 |
| dot_vv_test.test | RUN | 0.215125 | 0.478699 | 0.578381 | 0.001632 | 0.001578 | 0.001642 |
| eq_vv_test.test | RUN | 0.227089 | 0.544920 | 0.646846 | 0.001385 | 0.001523 | 0.001323 |
| mag_v_test.test | RUN | 0.213859 | 0.459955 | 0.563645 | 0.001766 | 0.001688 | 0.001479 |
| mag_sqr_v_test.test | RUN | 0.212722 | 0.466272 | 0.522745 | 0.001672 | 0.001744 | 0.001535 |
| minus_v_test.test | RUN | 0.221327 | 0.532061 | 0.571900 | 0.001570 | 0.001844 | 0.001684 |
| minus_eq_vv_test.test | RUN | 0.218492 | 0.515589 | 0.598595 | 0.001532 | 0.001890 | 0.001310 |
| minus_vv_test.test | RUN | 0.234731 | 0.572896 | 0.623979 | 0.001715 | 0.001775 | 0.001544 |
| mul_eq_vs_test.test | RUN | 0.224904 | 0.458438 | 0.592777 | 0.001505 | 0.001650 | 0.001463 |
| mul_vs_test.test | RUN | 0.239415 | 0.557333 | 0.594328 | 0.001509 | 0.001792 | 0.001623 |
| mul_sv_test.test | RUN | 0.242294 | 0.559448 | 0.640739 | 0.001419 | 0.001726 | 0.001619 |
| mul_vm_test.test | RUN | 0.317302 | 0.977588 | 0.998017 | 0.001506 | 0.001509 | 0.001805 |
| normalize_v_test.test | RUN | 0.241833 | 0.680376 | 0.641535 | 0.001542 | 0.001606 | 0.001530 |
| plus_eq_vv_test.test | RUN | 0.225582 | 0.497877 | 0.553397 | 0.001534 | 0.001588 | 0.001549 |
| plus_vv_test.test | RUN | 0.238393 | 0.596788 | 0.609901 | 0.001281 | 0.001765 | 0.001745 |
| scalar_cast_v_test.test | RUN | 0.216907 | 0.398009 | 0.512337 | 0.001642 | 0.001628 | 0.001904 |
| vec_index_test.test | RUN | 0.190626 | 0.406491 | 0.470801 | 0.001762 | 0.001447 | 0.001796 |
| vec_register_test.test | RUN | 0.126272 | 0.362490 | 0.345618 | 0.001826 | 0.001398 | 0.001280 |
| cmp_mm_test.test | RUN | 0.358405 | 1.156185 | 1.243806 | 0.001790 | 0.001510 | 0.001637 |
| determinant_test.test | RUN | 0.253753 | 0.595228 | 0.652729 | 0.001784 | 0.001629 | 0.001766 |
| div_eq_ms_test.test | RUN | 0.264170 | 0.549643 | 0.768956 | 0.001836 | 0.001301 | 0.001748 |
| div_ms_test.test | RUN | 0.309797 | 0.875445 | 0.948349 | 0.001660 | 0.001754 | 0.001353 |
| eq_mm_test.test | RUN | 0.350594 | 1.028640 | 1.207333 | 0.001806 | 0.001600 | 0.001814 |
| minus_m_test.test | RUN | 0.300192 | 0.838163 | 0.927942 | 0.001662 | 0.001632 | 0.001499 |
| minus_eq_mm_test.test | RUN | 0.286999 | 0.783624 | 0.861642 | 0.001499 | 0.001632 | 0.001839 |
| minus_mm_test.test | RUN | 0.313642 | 0.987813 | 1.041367 | 0.001870 | 0.001737 | 0.001735 |
| mul_eq_mm_test.test | RUN | 0.270105 | 0.767075 | 0.778847 | 0.001744 | 0.001715 | 0.001737 |
| mul_eq_ms_test.test | RUN | 0.258137 | 0.578542 | 0.779047 | 0.001864 | 0.001364 | 0.001418 |
| mul_mm_test.test | RUN | 0.407932 | 1.693777 | 1.283045 | 0.001658 | 0.001501 | 0.001588 |
| mul_ms_test.test | RUN | 0.336695 | 0.922759 | 0.992329 | 0.001618 | 0.001604 | 0.001878 |
| mul_sm_test.test | RUN | 0.334067 | 0.883075 | 0.959537 | 0.001772 | 0.001735 | 0.001722 |
| mul_mv_test.test | RUN | 0.302525 | 0.956055 | 0.977612 | 0.001812 | 0.001498 | 0.001387 |
| inverse_m_test.test | RUN | 0.404920 | 1.800875 | 1.410759 | 0.001555 | 0.001655 | 0.001754 |
| plus_eq_mm_test.test | RUN | 0.279986 | 0.822975 | 0.860689 | 0.002829 | 0.001732 | 0.001733 |
| plus_mm_test.test | RUN | 0.323315 | 1.067087 | 0.994003 | 0.001479 | 0.001790 | 0.001756 |
| scalar_cast_m_test.test | RUN | 0.259874 | 0.484988 | 0.618291 | 0.001579 | 0.001673 | 0.001778 |
| mat_index_test.test | RUN | 0.192561 | 0.438472 | 0.534490 | 0.001810 | 0.001600 | 0.001710 |
| cmp_qq_test.test | RUN | 0.205765 | 0.427762 | 0.506637 | 0.001296 | 0.001750 | 0.001649 |
| conjugate_test.test | RUN | 0.207554 | 0.423649 | 0.521369 | 0.001563 | 0.001594 | 0.001769 |
| normalize_q_test.test | RUN | 0.216339 | 0.469558 | 0.539271 | 0.001732 | 0.001728 | 0.001828 |
| div_eq_qs_test.test | RUN | 0.210984 | 0.408605 | 0.526210 | 0.001720 | 0.001440 | 0.001767 |
| div_qs_test.test | RUN | 0.216310 | 0.445656 | 0.527606 | 0.001344 | 0.001727 | 0.001809 |
| dot_qq_test.test | RUN | 0.206297 | 0.422704 | 0.546871 | 0.001761 | 0.001820 | 0.001714 |
| eq_qq_test.test | RUN | 0.204637 | 0.445863 | 0.529225 | 0.001566 | 0.001781 | 0.001740 |
| inverse_q_test.test | RUN | 0.236950 | 0.590641 | 0.645176 | 0.001714 | 0.001579 | 0.001659 |
| mag_q_test.test | RUN | 0.200773 | 0.441460 | 0.520956 | 0.001333 | 0.001427 | 0.001686 |
| mag_sqr_q_test.test | RUN | 0.200251 | 0.436371 | 0.540962 | 0.001624 | 0.001802 | 0.001718 |
| minus_q_test.test | RUN | 0.205124 | 0.434371 | 0.525959 | 0.001601 | 0.001701 | 0.001721 |
| minus_eq_qq_test.test | RUN | 0.207324 | 0.444482 | 0.516783 | 0.001623 | 0.001728 | 0.001725 |
| minus_qq_test.test | RUN | 0.206379 | 0.440762 | 0.518615 | 0.001217 | 0.001484 | 0.001735 |
| mul_eq_qs_test.test | RUN | 0.197371 | 0.407608 | 0.509311 | 0.001656 | 0.001690 | 0.001767 |
| mul_qs_test.test | RUN | 0.202647 | 0.426551 | 0.550249 | 0.001768 | 0.001778 | 0.001773 |
| mul_qv_test.test | RUN | 0.244811 | 0.589141 | 0.692538 | 0.001614 | 0.001584 | 0.001725 |
| mul_qq_test.test | RUN | 0.233062 | 0.570739 | 0.646620 | 0.001560 | 0.001649 | 0.001803 |
| mul_eq_qq_test.test | RUN | 0.232382 | 0.591153 | 0.656636 | 0.001584 | 0.001614 | 0.001830 |
| plus_eq_qq_test.test | RUN | 0.207637 | 0.424060 | 0.519700 | 0.001612 | 0.001840 | 0.001662 |
| plus_qq_test.test | RUN | 0.201711 | 0.436957 | 0.525103 | 0.001489 | 0.001532 | 0.001614 |
| scalar_cast_q_test.test | RUN | 0.197399 | 0.401618 | 0.507045 | 0.001759 | 0.001658 | 0.001675 |
| slerp_test.test | RUN | 0.214205 | 0.810497 | 0.627945 | 0.014003 | 0.012523 | 0.012967 |
| convert_to_test.test | RUN | 0.294965 | 0.749638 | 0.974599 | 0.001748 | 0.001483 | 0.001475 |
| rot_mat_test.test | RUN | 0.441884 | 3.349519 | 3.222023 | 0.039765 | 0.032561 | 0.029007 |
| rot_quat_test.test | RUN | 0.249191 | 0.700974 | 0.684084 | 0.001726 | 0.001748 | 0.001745 |
| rotx_mat_test.test | RUN | 0.267809 | 0.899664 | 0.907872 | 0.001673 | 0.001726 | 0.001811 |
| rotx_quat_test.test | RUN | 0.255807 | 0.594024 | 0.656725 | 0.001760 | 0.001675 | 0.001634 |
| roty_mat_test.test | RUN | 0.279922 | 0.896333 | 0.926511 | 0.001704 | 0.001820 | 0.001792 |
| roty_quat_test.test | RUN | 0.246142 | 0.592918 | 0.654837 | 0.001426 | 0.001755 | 0.001686 |
| rotz_mat_test.test | RUN | 0.289874 | 1.015789 | 0.938433 | 0.001674 | 0.001751 | 0.001767 |
| rotz_quat_test.test | RUN | 0.253626 | 0.598598 | 0.623727 | 0.001521 | 0.001521 | 0.001742 |
| zero_vec_test.test | RUN | 0.206979 | 0.507649 | 0.563436 | 0.001576 | 0.001491 | 0.001548 |
| zero_mat_test.test | RUN | 0.249442 | 0.809107 | 0.788196 | 0.001436 | 0.001554 | 0.001720 |
| zero_quat_test.test | RUN | 0.201807 | 0.431461 | 0.527490 | 0.001397 | 0.001736 | 0.001621 |
| identity_mat_test.test | RUN | 0.240468 | 0.613425 | 0.678975 | 0.001694 | 0.001814 | 0.001457 |
| identity_quat_test.test | RUN | 0.200932 | 0.402782 | 0.527114 | 0.002018 | 0.001998 | 0.001649 |
| col_test.test | RUN | 0.373625 | 1.269869 | 1.502501 | 0.001702 | 0.001770 | 0.001704 |
| col_mat_test.test | RUN | 0.256054 | 0.596775 | 0.703475 | 0.001674 | 0.001808 | 0.001707 |
| neg_col_test.test | RUN | 0.288210 | 0.815033 | 0.873920 | 0.001366 | 0.001655 | 0.001710 |
| neg_row_test.test | RUN | 0.297025 | 0.832176 | 0.874168 | 0.001714 | 0.001732 | 0.001321 |
| del_col_test.test | RUN | 0.286859 | 0.914957 | 0.949184 | 0.001601 | 0.001762 | 0.001752 |
| del_row_test.test | RUN | 0.290641 | 0.894018 | 0.950697 | 0.001681 | 0.001788 | 0.001761 |
| del_row_col_test.test | RUN | 0.397722 | 1.649384 | 1.796603 | 0.001774 | 0.001780 | 0.001844 |
| swap_cols_test.test | RUN | 0.498225 | 2.220789 | 2.223659 | 0.001594 | 0.001420 | 0.001845 |
| swap_rows_test.test | RUN | 0.524340 | 2.307194 | 2.235050 | 0.001352 | 0.001596 | 0.001798 |
| diag_test.test | RUN | 0.268354 | 0.603821 | 0.824133 | 0.001514 | 0.001673 | 0.001471 |
| diag_mat_test.test | RUN | 0.277609 | 0.622113 | 0.724700 | 0.001645 | 0.001553 | 0.001704 |
| row_test.test | RUN | 0.382996 | 1.297272 | 1.540040 | 0.001806 | 0.001539 | 0.001787 |
| row_mat_test.test | RUN | 0.263002 | 0.594919 | 0.734487 | 0.001772 | 0.001578 | 0.001919 |
| transpose_test.test | RUN | 0.306053 | 0.918518 | 0.993479 | 0.001611 | 0.001672 | 0.001892 |
| translation_test.test | RUN | 0.241478 | 0.575212 | 0.739196 | 0.001644 | 0.001606 | 0.001552 |
| translation_mat_test.test | RUN | 0.259015 | 0.590723 | 0.772214 | 0.001619 | 0.001616 | 0.001597 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.087095 | 0.169064 | 0.204258 | — | — | — |
| swizzle2_test2.test | RUN | 0.108407 | 0.253189 | 0.317070 | 0.001811 | 0.001658 | 0.001655 |
| swizzle2_test3.test | RUN | 0.110623 | 0.255105 | 0.305014 | 0.001411 | 0.001495 | 0.001486 |
| swizzle2_test4.test | RUN | 0.113393 | 0.247080 | 0.311904 | 0.001742 | 0.001664 | 0.001522 |
| swizzle2_test.test | RUN | 0.341772 | 0.672499 | 0.927109 | 0.001471 | 0.001724 | 0.001896 |
| swizzle3_test2.test | RUN | 0.126696 | 0.261009 | 0.330159 | 0.001498 | 0.001668 | 0.001727 |
| swizzle3_test3.test | RUN | 0.127196 | 0.259457 | 0.334282 | 0.001490 | 0.001605 | 0.001686 |
| swizzle3_test4.test | RUN | 0.129351 | 0.263706 | 0.332829 | 0.001829 | 0.001704 | 0.001346 |
| swizzle3_test.test | RUN | 0.338235 | 0.678822 | 0.916458 | 0.001574 | 0.001472 | 0.001652 |
| swizzle4_test2.test | RUN | 0.210303 | 0.371759 | 0.521149 | 0.002117 | 0.001747 | 0.001747 |
| swizzle4_test3.test | RUN | 0.207692 | 0.370708 | 0.498514 | 0.001580 | 0.001595 | 0.001542 |
| swizzle4_test4.test | RUN | 0.213266 | 0.385344 | 0.503447 | 0.001474 | 0.001690 | 0.001700 |
| swizzle4_test.test | RUN | 0.346302 | 0.744084 | 0.951078 | 0.001580 | 0.001662 | 0.001844 |
| deduce_scalar_test.test | COMPILE | 0.020146 | 0.037621 | 0.057100 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.139460 | 0.284082 | 0.339159 | 0.001556 | 0.001468 | 0.001760 |
| deduce_scalar_mv_test.test | RUN | 0.160558 | 0.329134 | 0.425324 | 0.001850 | 0.001540 | 0.001781 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.015185 | 0.024710 | 0.042360 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.016749 | 0.034354 | 0.050187 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.017368 | 0.031228 | 0.049644 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.018654 | 0.033513 | 0.051218 | — | — | — |
| interop_test.test | RUN | 0.167602 | 0.404116 | 0.594512 | 0.000832 | 0.000638 | 0.001764 |
| transform_test.test | RUN | 0.320975 | 0.610116 | 0.777477 | 0.001624 | 0.001224 | 0.001241 |
| projection_test.test | RUN | 0.202856 | 0.397699 | 0.561852 | 0.001501 | 0.001354 | 0.001358 |
| scalar_traits_test.test | COMPILE | 0.017656 | 0.033587 | 0.052048 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.997×, 0.975× | 1.031× |
| clang | 0.974× | 0.976×, 0.972× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000907s | 0.000911s | 0.000911s | byte equality observed |
| access_q_test.test | 10 | 0.000914s | 0.000916s | 0.000911s | byte equality observed |
| access_v_test.test | 10 | 0.000891s | 0.000912s | 0.000900s | byte equality observed |
| assign_test.test | 10 | 0.000907s | 0.000947s | 0.000913s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000900s | 0.000908s | 0.000910s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000895s | 0.000926s | 0.000898s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000904s | 0.000909s | 0.000909s | byte equality observed |
| col_mat_test.test | 10 | 0.000894s | 0.000909s | 0.000917s | byte equality observed |
| col_test.test | 10 | 0.000894s | 0.000926s | 0.000904s | byte equality observed |
| conjugate_test.test | 10 | 0.000897s | 0.000925s | 0.000915s | byte equality observed |
| convert_to_test.test | 10 | 0.000894s | 0.000917s | 0.000920s | byte equality observed |
| cross_test.test | 10 | 0.000896s | 0.000911s | 0.000924s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000900s | 0.000912s | 0.000913s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000901s | 0.000901s | 0.000918s | byte equality observed |
| del_col_test.test | 10 | 0.000901s | 0.000910s | 0.000909s | byte equality observed |
| del_row_col_test.test | 10 | 0.000905s | 0.000916s | 0.000909s | byte equality observed |
| del_row_test.test | 10 | 0.000887s | 0.000909s | 0.000882s | byte equality observed |
| determinant_test.test | 10 | 0.000913s | 0.000943s | 0.000925s | byte equality observed |
| diag_mat_test.test | 10 | 0.000889s | 0.000912s | 0.000891s | byte equality observed |
| diag_test.test | 10 | 0.000882s | 0.000930s | 0.000898s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000874s | 0.000925s | 0.000904s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000882s | 0.000907s | 0.000896s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000903s | 0.000918s | 0.000889s | byte equality observed |
| div_ms_test.test | 10 | 0.000881s | 0.000925s | 0.000897s | byte equality observed |
| div_qs_test.test | 10 | 0.000896s | 0.000891s | 0.000901s | byte equality observed |
| div_vs_test.test | 10 | 0.000891s | 0.000908s | 0.000904s | byte equality observed |
| dot_qq_test.test | 10 | 0.000894s | 0.000903s | 0.000906s | byte equality observed |
| dot_vv_test.test | 10 | 0.000905s | 0.000894s | 0.000910s | byte equality observed |
| eq_mm_test.test | 10 | 0.000906s | 0.000913s | 0.000912s | byte equality observed |
| eq_qq_test.test | 10 | 0.000910s | 0.000924s | 0.000900s | byte equality observed |
| eq_vv_test.test | 10 | 0.000896s | 0.000905s | 0.000893s | byte equality observed |
| identity_mat_test.test | 10 | 0.000891s | 0.000905s | 0.000916s | byte equality observed |
| identity_quat_test.test | 10 | 0.000914s | 0.000922s | 0.000895s | byte equality observed |
| interop_test.test | 10 | 0.000434s | 0.000437s | 0.000861s | byte equality observed |
| inverse_m_test.test | 10 | 0.000936s | 0.000959s | 0.000947s | byte equality observed |
| inverse_q_test.test | 10 | 0.000895s | 0.000923s | 0.000922s | byte equality observed |
| mag_q_test.test | 10 | 0.000896s | 0.000916s | 0.000898s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000890s | 0.000922s | 0.000913s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000905s | 0.000907s | 0.000901s | byte equality observed |
| mag_v_test.test | 10 | 0.000899s | 0.000902s | 0.000903s | byte equality observed |
| mat_index_test.test | 10 | 0.000893s | 0.000926s | 0.000915s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000893s | 0.000926s | 0.000908s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000881s | 0.000907s | 0.000903s | byte equality observed |
| math_test.test | 10 | 0.001344s | 0.001325s | 0.001188s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000900s | 0.000910s | 0.000881s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000896s | 0.000945s | 0.000904s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000897s | 0.000911s | 0.000904s | byte equality observed |
| minus_m_test.test | 10 | 0.000903s | 0.000923s | 0.000895s | byte equality observed |
| minus_mm_test.test | 10 | 0.000898s | 0.000926s | 0.000888s | byte equality observed |
| minus_q_test.test | 10 | 0.000891s | 0.000902s | 0.000916s | byte equality observed |
| minus_qq_test.test | 10 | 0.000879s | 0.000937s | 0.000904s | byte equality observed |
| minus_v_test.test | 10 | 0.000884s | 0.000927s | 0.000871s | byte equality observed |
| minus_vv_test.test | 10 | 0.000887s | 0.000939s | 0.000849s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000893s | 0.000930s | 0.000893s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000888s | 0.000927s | 0.000871s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000915s | 0.000953s | 0.000887s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000889s | 0.000925s | 0.000887s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000893s | 0.000926s | 0.000897s | byte equality observed |
| mul_mm_test.test | 10 | 0.000903s | 0.000913s | 0.000886s | byte equality observed |
| mul_ms_test.test | 10 | 0.000906s | 0.000928s | 0.000892s | byte equality observed |
| mul_mv_test.test | 10 | 0.000915s | 0.000910s | 0.000898s | byte equality observed |
| mul_qq_test.test | 10 | 0.000893s | 0.000929s | 0.000914s | byte equality observed |
| mul_qs_test.test | 10 | 0.000900s | 0.000921s | 0.000899s | byte equality observed |
| mul_qv_test.test | 10 | 0.000894s | 0.000960s | 0.000914s | byte equality observed |
| mul_sm_test.test | 10 | 0.000886s | 0.000907s | 0.000907s | byte equality observed |
| mul_sv_test.test | 10 | 0.000889s | 0.000910s | 0.000897s | byte equality observed |
| mul_vm_test.test | 10 | 0.000904s | 0.000918s | 0.000887s | byte equality observed |
| mul_vs_test.test | 10 | 0.000884s | 0.000916s | 0.000882s | byte equality observed |
| neg_col_test.test | 10 | 0.000877s | 0.000941s | 0.000904s | byte equality observed |
| neg_row_test.test | 10 | 0.000890s | 0.000936s | 0.000896s | byte equality observed |
| normalize_q_test.test | 10 | 0.000909s | 0.000925s | 0.000900s | byte equality observed |
| normalize_v_test.test | 10 | 0.000907s | 0.000938s | 0.000894s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000910s | 0.000923s | 0.000890s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000879s | 0.000926s | 0.000910s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000882s | 0.000920s | 0.000892s | byte equality observed |
| plus_mm_test.test | 10 | 0.000888s | 0.000911s | 0.000906s | byte equality observed |
| plus_qq_test.test | 10 | 0.000881s | 0.000926s | 0.000882s | byte equality observed |
| plus_vv_test.test | 10 | 0.000887s | 0.000920s | 0.000907s | byte equality observed |
| projection_test.test | 10 | 0.000904s | 0.000932s | 0.000946s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000893s | 0.000916s | 0.000912s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000890s | 0.000913s | 0.000893s | byte equality observed |
| rot_mat_test.test | 1 | 0.025179s | 0.021838s | 0.019191s | byte equality observed |
| rot_quat_test.test | 10 | 0.000881s | 0.000912s | 0.000892s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000884s | 0.000961s | 0.000937s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000907s | 0.000941s | 0.000899s | byte equality observed |
| roty_mat_test.test | 10 | 0.000913s | 0.000930s | 0.000943s | byte equality observed |
| roty_quat_test.test | 10 | 0.000900s | 0.000912s | 0.000906s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000911s | 0.000945s | 0.000908s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000903s | 0.000936s | 0.000919s | byte equality observed |
| row_mat_test.test | 10 | 0.000894s | 0.000909s | 0.000908s | byte equality observed |
| row_test.test | 10 | 0.000886s | 0.000920s | 0.000912s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000891s | 0.000922s | 0.000921s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000888s | 0.000929s | 0.000891s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000866s | 0.000900s | 0.000893s | byte equality observed |
| slerp_test.test | 3 | 0.010109s | 0.008448s | 0.009042s | byte equality observed |
| swap_cols_test.test | 10 | 0.000872s | 0.000890s | 0.000898s | byte equality observed |
| swap_rows_test.test | 10 | 0.000858s | 0.000909s | 0.000910s | byte equality observed |
| swizzle2_test.test | 10 | 0.000895s | 0.000923s | 0.000946s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000893s | 0.000899s | 0.000912s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000873s | 0.000932s | 0.000896s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000898s | 0.000935s | 0.000902s | byte equality observed |
| swizzle3_test.test | 10 | 0.000898s | 0.000900s | 0.000903s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000888s | 0.000896s | 0.000939s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000896s | 0.000909s | 0.000898s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000887s | 0.000883s | 0.000943s | byte equality observed |
| swizzle4_test.test | 10 | 0.000913s | 0.000912s | 0.001016s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000893s | 0.000892s | 0.000995s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000896s | 0.000893s | 0.000892s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000903s | 0.000893s | 0.000954s | byte equality observed |
| to_string_test.test | 10 | 0.000942s | 0.000958s | 0.001009s | byte equality observed |
| transform_test.test | 10 | 0.000901s | 0.000916s | 0.000926s | byte equality observed |
| translation_mat_test.test | 10 | 0.000901s | 0.000897s | 0.001163s | byte equality observed |
| translation_test.test | 10 | 0.000911s | 0.000923s | 0.001080s | byte equality observed |
| transpose_test.test | 10 | 0.000894s | 0.000899s | 0.000878s | byte equality observed |
| vec_index_test.test | 10 | 0.000909s | 0.000883s | 0.000886s | byte equality observed |
| vec_register_test.test | 10 | 0.000908s | 0.000906s | 0.000941s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000909s | 0.000908s | 0.000927s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000912s | 0.000908s | 0.000907s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000904s | 0.000909s | 0.000903s | byte equality observed |
| zero_mat_test.test | 10 | 0.000925s | 0.000919s | 0.000897s | byte equality observed |
| zero_quat_test.test | 10 | 0.000914s | 0.000892s | 0.000910s | byte equality observed |
| zero_vec_test.test | 10 | 0.000910s | 0.000891s | 0.000891s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
