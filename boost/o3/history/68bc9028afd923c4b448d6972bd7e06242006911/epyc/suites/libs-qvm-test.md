# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.207050 | 0.478159 | 0.494976 | 0.001866 | 0.001875 | 0.002118 |
| mat_traits_array_test.test | RUN | 0.165465 | 0.454181 | 0.384399 | 0.001309 | 0.001352 | 0.001272 |
| mat_traits_std_array_test.test | RUN | 0.164513 | 0.357033 | 0.382620 | 0.001642 | 0.001435 | 0.001126 |
| vec_traits_array_test.test | RUN | 0.148874 | 0.360386 | 0.326188 | 0.001418 | 0.001342 | 0.001254 |
| vec_traits_gnuc_test.test | RUN | 0.258422 | 0.450155 | 0.637223 | 0.001676 | 0.001321 | 0.001454 |
| vec_traits_std_array_test.test | RUN | 0.146149 | 0.292912 | 0.329717 | 0.001537 | 0.001364 | 0.001310 |
| quat_traits_array_test.test | RUN | 0.145071 | 0.387027 | 0.333430 | 0.001516 | 0.001229 | 0.001390 |
| quat_traits_std_array_test.test | RUN | 0.140917 | 0.298636 | 0.320465 | 0.001337 | 0.001553 | 0.001461 |
| access_m_test.test | RUN | 0.230533 | 0.663904 | 0.787558 | 0.001589 | 0.001490 | 0.001297 |
| access_m_fail1.test | COMPILE_FAIL | 0.021969 | 0.030526 | 0.051358 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.021745 | 0.030918 | 0.050382 | — | — | — |
| access_q_test.test | RUN | 0.194309 | 0.350852 | 0.473730 | 0.001771 | 0.001502 | 0.001548 |
| access_q_fail.test | COMPILE_FAIL | 0.017126 | 0.024857 | 0.041801 | — | — | — |
| access_v_test.test | RUN | 0.193349 | 0.365659 | 0.473657 | 0.001553 | 0.001321 | 0.001446 |
| access_v_fail1.test | COMPILE_FAIL | 0.015745 | 0.023418 | 0.042311 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.015752 | 0.023835 | 0.042809 | — | — | — |
| assign_test.test | RUN | 0.280312 | 0.581838 | 0.807532 | 0.001698 | 0.001734 | 0.001678 |
| to_string_test.test | RUN | 0.313250 | 0.994877 | 4.997860 | 0.001247 | 0.001512 | 0.001618 |
| cmp_vv_test.test | RUN | 0.228676 | 0.504235 | 0.540211 | 0.001544 | 0.001596 | 0.001544 |
| cross_test.test | RUN | 0.233187 | 0.478811 | 0.530762 | 0.001504 | 0.001553 | 0.001309 |
| div_eq_vs_test.test | RUN | 0.206424 | 0.405609 | 0.569670 | 0.001581 | 0.001280 | 0.001673 |
| div_vs_test.test | RUN | 0.221612 | 0.500516 | 0.619834 | 0.001634 | 0.001446 | 0.001253 |
| dot_vv_test.test | RUN | 0.211126 | 0.454418 | 0.583973 | 0.001196 | 0.001314 | 0.001284 |
| eq_vv_test.test | RUN | 0.223281 | 0.503095 | 0.570718 | 0.001326 | 0.001444 | 0.001487 |
| mag_v_test.test | RUN | 0.218546 | 0.420821 | 0.508916 | 0.001714 | 0.001579 | 0.001567 |
| mag_sqr_v_test.test | RUN | 0.216690 | 0.419620 | 0.500339 | 0.001622 | 0.001405 | 0.001497 |
| minus_v_test.test | RUN | 0.224567 | 0.484555 | 0.552487 | 0.001348 | 0.001448 | 0.001412 |
| minus_eq_vv_test.test | RUN | 0.225740 | 0.475136 | 0.512192 | 0.001450 | 0.001430 | 0.001596 |
| minus_vv_test.test | RUN | 0.233190 | 0.516723 | 0.558478 | 0.001778 | 0.001417 | 0.001378 |
| mul_eq_vs_test.test | RUN | 0.216329 | 0.404392 | 0.593245 | 0.001506 | 0.001604 | 0.001508 |
| mul_vs_test.test | RUN | 0.228997 | 0.511939 | 0.603254 | 0.001216 | 0.001637 | 0.001582 |
| mul_sv_test.test | RUN | 0.226598 | 0.504135 | 0.583199 | 0.001373 | 0.001570 | 0.001448 |
| mul_vm_test.test | RUN | 0.301060 | 0.876516 | 0.927262 | 0.001378 | 0.001600 | 0.001610 |
| normalize_v_test.test | RUN | 0.225865 | 0.610404 | 0.583122 | 0.001448 | 0.001629 | 0.001540 |
| plus_eq_vv_test.test | RUN | 0.216555 | 0.473289 | 0.515306 | 0.001615 | 0.001253 | 0.001568 |
| plus_vv_test.test | RUN | 0.221192 | 0.490679 | 0.558456 | 0.001258 | 0.001604 | 0.001271 |
| scalar_cast_v_test.test | RUN | 0.212166 | 0.363529 | 0.478653 | 0.001454 | 0.001519 | 0.001559 |
| vec_index_test.test | RUN | 0.189212 | 0.370679 | 0.454788 | 0.001689 | 0.001325 | 0.001407 |
| vec_register_test.test | RUN | 0.122202 | 0.326476 | 0.340227 | 0.001847 | 0.001517 | 0.001348 |
| cmp_mm_test.test | RUN | 0.350646 | 1.065240 | 1.130985 | 0.001714 | 0.001572 | 0.001582 |
| determinant_test.test | RUN | 0.250902 | 0.558318 | 0.625522 | 0.001876 | 0.001405 | 0.001631 |
| div_eq_ms_test.test | RUN | 0.262463 | 0.495666 | 0.692779 | 0.001682 | 0.001564 | 0.001609 |
| div_ms_test.test | RUN | 0.291555 | 0.803779 | 0.857975 | 0.001540 | 0.001415 | 0.001395 |
| eq_mm_test.test | RUN | 0.356249 | 0.980485 | 1.134968 | 0.001760 | 0.001329 | 0.001549 |
| minus_m_test.test | RUN | 0.295980 | 0.793664 | 0.889809 | 0.001734 | 0.001502 | 0.001488 |
| minus_eq_mm_test.test | RUN | 0.281918 | 0.743527 | 0.815958 | 0.001798 | 0.001548 | 0.001472 |
| minus_mm_test.test | RUN | 0.313228 | 0.931168 | 0.975002 | 0.001710 | 0.001543 | 0.001692 |
| mul_eq_mm_test.test | RUN | 0.267741 | 0.701666 | 0.687880 | 0.001769 | 0.002626 | 0.001658 |
| mul_eq_ms_test.test | RUN | 0.267210 | 0.508596 | 0.709000 | 0.001658 | 0.001598 | 0.001647 |
| mul_mm_test.test | RUN | 0.364847 | 1.540702 | 1.155530 | 0.001664 | 0.001332 | 0.001432 |
| mul_ms_test.test | RUN | 0.299539 | 0.833761 | 0.898747 | 0.001642 | 0.001481 | 0.001251 |
| mul_sm_test.test | RUN | 0.305840 | 0.817641 | 0.913649 | 0.001774 | 0.001380 | 0.001538 |
| mul_mv_test.test | RUN | 0.312274 | 0.882213 | 0.897561 | 0.001501 | 0.001342 | 0.001582 |
| inverse_m_test.test | RUN | 0.400165 | 1.598696 | 1.271671 | 0.001726 | 0.001556 | 0.001377 |
| plus_eq_mm_test.test | RUN | 0.271079 | 0.758462 | 0.787206 | 0.001581 | 0.001524 | 0.001581 |
| plus_mm_test.test | RUN | 0.314257 | 0.909508 | 0.903859 | 0.001656 | 0.001498 | 0.001520 |
| scalar_cast_m_test.test | RUN | 0.253654 | 0.417245 | 0.582211 | 0.001720 | 0.001473 | 0.001699 |
| mat_index_test.test | RUN | 0.205967 | 0.411540 | 0.491171 | 0.001814 | 0.001503 | 0.001372 |
| cmp_qq_test.test | RUN | 0.217702 | 0.379073 | 0.474323 | 0.001754 | 0.001603 | 0.001633 |
| conjugate_test.test | RUN | 0.220629 | 0.394018 | 0.489505 | 0.001620 | 0.001680 | 0.001635 |
| normalize_q_test.test | RUN | 0.221829 | 0.436864 | 0.496684 | 0.001735 | 0.001611 | 0.001416 |
| div_eq_qs_test.test | RUN | 0.215507 | 0.379109 | 0.467925 | 0.001460 | 0.001370 | 0.001393 |
| div_qs_test.test | RUN | 0.213178 | 0.410453 | 0.483781 | 0.001694 | 0.001596 | 0.001612 |
| dot_qq_test.test | RUN | 0.211785 | 0.400469 | 0.488041 | 0.001572 | 0.001596 | 0.001549 |
| eq_qq_test.test | RUN | 0.217463 | 0.407847 | 0.486007 | 0.001692 | 0.001528 | 0.003738 |
| inverse_q_test.test | RUN | 0.258190 | 0.539301 | 0.674228 | 0.001556 | 0.001321 | 0.001632 |
| mag_q_test.test | RUN | 0.219077 | 0.393017 | 0.527396 | 0.001760 | 0.001531 | 0.001570 |
| mag_sqr_q_test.test | RUN | 0.222270 | 0.396519 | 0.519800 | 0.001698 | 0.001571 | 0.001556 |
| minus_q_test.test | RUN | 0.218195 | 0.387129 | 0.491898 | 0.001788 | 0.001502 | 0.001647 |
| minus_eq_qq_test.test | RUN | 0.217315 | 0.390269 | 0.472555 | 0.001906 | 0.001423 | 0.001586 |
| minus_qq_test.test | RUN | 0.301543 | 0.395776 | 0.483665 | 0.001996 | 0.001427 | 0.001587 |
| mul_eq_qs_test.test | RUN | 0.286691 | 0.369904 | 0.468060 | 0.001574 | 0.001616 | 0.001369 |
| mul_qs_test.test | RUN | 0.231293 | 0.401853 | 0.481626 | 0.001752 | 0.001592 | 0.001728 |
| mul_qv_test.test | RUN | 0.276592 | 0.526886 | 0.615642 | 0.001652 | 0.001522 | 0.001616 |
| mul_qq_test.test | RUN | 0.259286 | 0.541464 | 0.612536 | 0.001793 | 0.001420 | 0.001497 |
| mul_eq_qq_test.test | RUN | 0.251586 | 0.564724 | 0.589211 | 0.001562 | 0.001497 | 0.001470 |
| plus_eq_qq_test.test | RUN | 0.212295 | 0.400949 | 0.539901 | 0.001676 | 0.001466 | 0.001542 |
| plus_qq_test.test | RUN | 0.208362 | 0.399177 | 0.547915 | 0.001670 | 0.001514 | 0.001589 |
| scalar_cast_q_test.test | RUN | 0.202772 | 0.375948 | 0.472013 | 0.001756 | 0.001570 | 0.001591 |
| slerp_test.test | RUN | 0.218189 | 0.737350 | 0.562985 | 0.014106 | 0.011185 | 0.012260 |
| convert_to_test.test | RUN | 0.300771 | 0.683329 | 0.899225 | 0.001705 | 0.001635 | 0.001593 |
| rot_mat_test.test | RUN | 0.431245 | 3.132574 | 2.848587 | 0.038182 | 0.030110 | 0.027344 |
| rot_quat_test.test | RUN | 0.259471 | 0.649218 | 0.657032 | 0.001689 | 0.001600 | 0.001570 |
| rotx_mat_test.test | RUN | 0.280989 | 0.851551 | 0.848634 | 0.001879 | 0.001619 | 0.001564 |
| rotx_quat_test.test | RUN | 0.264241 | 0.568867 | 0.634907 | 0.001680 | 0.001496 | 0.001633 |
| roty_mat_test.test | RUN | 0.275700 | 0.844064 | 0.825876 | 0.001472 | 0.001552 | 0.001521 |
| roty_quat_test.test | RUN | 0.253692 | 0.538769 | 0.545723 | 0.001444 | 0.001571 | 0.001282 |
| rotz_mat_test.test | RUN | 0.285263 | 0.942963 | 0.879040 | 0.001740 | 0.001480 | 0.001477 |
| rotz_quat_test.test | RUN | 0.259807 | 0.547797 | 0.565075 | 0.001762 | 0.001449 | 0.001356 |
| zero_vec_test.test | RUN | 0.217995 | 0.468537 | 0.501196 | 0.001564 | 0.001410 | 0.001312 |
| zero_mat_test.test | RUN | 0.262481 | 0.773837 | 0.720225 | 0.001606 | 0.001335 | 0.001343 |
| zero_quat_test.test | RUN | 0.216747 | 0.403805 | 0.477980 | 0.001602 | 0.001285 | 0.001566 |
| identity_mat_test.test | RUN | 0.254236 | 0.591640 | 0.590500 | 0.001763 | 0.001535 | 0.001402 |
| identity_quat_test.test | RUN | 0.210840 | 0.388568 | 0.467537 | 0.001795 | 0.001652 | 0.001382 |
| col_test.test | RUN | 0.388041 | 1.210051 | 1.348243 | 0.001468 | 0.001556 | 0.001522 |
| col_mat_test.test | RUN | 0.277994 | 0.548461 | 0.645197 | 0.001704 | 0.001649 | 0.001630 |
| neg_col_test.test | RUN | 0.290272 | 0.760180 | 0.827715 | 0.001632 | 0.001658 | 0.001580 |
| neg_row_test.test | RUN | 0.298223 | 0.788322 | 0.832361 | 0.001615 | 0.001488 | 0.001493 |
| del_col_test.test | RUN | 0.306253 | 0.840494 | 0.848756 | 0.001647 | 0.001570 | 0.001703 |
| del_row_test.test | RUN | 0.304053 | 0.820543 | 0.854154 | 0.001597 | 0.001633 | 0.001556 |
| del_row_col_test.test | RUN | 0.414520 | 1.511755 | 1.613814 | 0.001749 | 0.001592 | 0.001586 |
| swap_cols_test.test | RUN | 0.496321 | 2.061333 | 1.991245 | 0.001665 | 0.001542 | 0.001651 |
| swap_rows_test.test | RUN | 0.517021 | 2.135045 | 1.994932 | 0.001584 | 0.001605 | 0.001591 |
| diag_test.test | RUN | 0.265610 | 0.555235 | 0.722827 | 0.001459 | 0.001646 | 0.001517 |
| diag_mat_test.test | RUN | 0.274192 | 0.578690 | 0.679759 | 0.001580 | 0.001527 | 0.001489 |
| row_test.test | RUN | 0.378114 | 1.183167 | 1.399091 | 0.001788 | 0.001554 | 0.001384 |
| row_mat_test.test | RUN | 0.270191 | 0.537600 | 0.678204 | 0.001748 | 0.001614 | 0.001459 |
| transpose_test.test | RUN | 0.310758 | 0.833957 | 0.870292 | 0.001694 | 0.001483 | 0.001590 |
| translation_test.test | RUN | 0.253462 | 0.518195 | 0.658596 | 0.001745 | 0.001606 | 0.001361 |
| translation_mat_test.test | RUN | 0.278881 | 0.552090 | 0.706337 | 0.001691 | 0.001443 | 0.001324 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.094143 | 0.156448 | 0.188480 | — | — | — |
| swizzle2_test2.test | RUN | 0.118315 | 0.230463 | 0.268692 | 0.001532 | 0.001418 | 0.001366 |
| swizzle2_test3.test | RUN | 0.115926 | 0.275350 | 0.274446 | 0.001605 | 0.001443 | 0.001186 |
| swizzle2_test4.test | RUN | 0.118056 | 0.250471 | 0.271955 | 0.001610 | 0.001670 | 0.001335 |
| swizzle2_test.test | RUN | 0.371673 | 0.632122 | 0.799563 | 0.001686 | 0.001676 | 0.001624 |
| swizzle3_test2.test | RUN | 0.133688 | 0.246921 | 0.289727 | 0.002490 | 0.001532 | 0.001206 |
| swizzle3_test3.test | RUN | 0.134241 | 0.249105 | 0.284382 | 0.001396 | 0.001516 | 0.001327 |
| swizzle3_test4.test | RUN | 0.145979 | 0.246370 | 0.286234 | 0.001402 | 0.001491 | 0.001228 |
| swizzle3_test.test | RUN | 0.344783 | 0.638664 | 0.782883 | 0.001105 | 0.001271 | 0.001630 |
| swizzle4_test2.test | RUN | 0.209180 | 0.345158 | 0.474947 | 0.001838 | 0.001619 | 0.001683 |
| swizzle4_test3.test | RUN | 0.207908 | 0.362395 | 0.460909 | 0.001414 | 0.001537 | 0.001356 |
| swizzle4_test4.test | RUN | 0.222990 | 0.349080 | 0.478556 | 0.001592 | 0.001404 | 0.001646 |
| swizzle4_test.test | RUN | 0.358960 | 0.689930 | 0.851842 | 0.001634 | 0.001693 | 0.001678 |
| deduce_scalar_test.test | COMPILE | 0.018320 | 0.036751 | 0.052438 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.145248 | 0.264678 | 0.323724 | 0.001663 | 0.001486 | 0.001376 |
| deduce_scalar_mv_test.test | RUN | 0.169052 | 0.313729 | 0.390280 | 0.001568 | 0.001401 | 0.001471 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.015323 | 0.023436 | 0.041328 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.016599 | 0.032202 | 0.046526 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.016117 | 0.029428 | 0.042803 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.017998 | 0.029614 | 0.041199 | — | — | — |
| interop_test.test | RUN | 0.166713 | 0.371751 | 0.431572 | 0.000667 | 0.000686 | 0.001230 |
| transform_test.test | RUN | 0.329931 | 0.525691 | 0.768770 | 0.001516 | 0.000964 | 0.001112 |
| projection_test.test | RUN | 0.229623 | 0.423362 | 0.534842 | 0.001378 | 0.001120 | 0.001100 |
| scalar_traits_test.test | COMPILE | 0.017740 | 0.032565 | 0.047171 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.946× | 0.960×, 0.931× | 1.013× |
| clang | 0.970× | 0.967×, 0.973× | 0.975× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000835s | 0.000830s | 0.000851s | byte equality observed |
| access_q_test.test | 10 | 0.000832s | 0.000814s | 0.000838s | byte equality observed |
| access_v_test.test | 10 | 0.000830s | 0.000825s | 0.000849s | byte equality observed |
| assign_test.test | 10 | 0.000831s | 0.000831s | 0.000860s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000845s | 0.000874s | 0.000844s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000830s | 0.000823s | 0.000848s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000845s | 0.000820s | 0.000836s | byte equality observed |
| col_mat_test.test | 10 | 0.000853s | 0.000888s | 0.000845s | byte equality observed |
| col_test.test | 10 | 0.000839s | 0.000830s | 0.000844s | byte equality observed |
| conjugate_test.test | 10 | 0.000831s | 0.000863s | 0.000835s | byte equality observed |
| convert_to_test.test | 10 | 0.000824s | 0.000836s | 0.000843s | byte equality observed |
| cross_test.test | 10 | 0.000830s | 0.000851s | 0.000826s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000824s | 0.000842s | 0.000824s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000843s | 0.000843s | 0.000827s | byte equality observed |
| del_col_test.test | 10 | 0.000828s | 0.000856s | 0.000843s | byte equality observed |
| del_row_col_test.test | 10 | 0.000835s | 0.000845s | 0.000840s | byte equality observed |
| del_row_test.test | 10 | 0.000836s | 0.000864s | 0.000835s | byte equality observed |
| determinant_test.test | 10 | 0.000870s | 0.000838s | 0.000855s | byte equality observed |
| diag_mat_test.test | 10 | 0.000833s | 0.000865s | 0.000837s | byte equality observed |
| diag_test.test | 10 | 0.000829s | 0.000840s | 0.000836s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000821s | 0.000838s | 0.000821s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000820s | 0.000830s | 0.000821s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000827s | 0.000826s | 0.000834s | byte equality observed |
| div_ms_test.test | 10 | 0.000830s | 0.000817s | 0.000849s | byte equality observed |
| div_qs_test.test | 10 | 0.000825s | 0.000818s | 0.000850s | byte equality observed |
| div_vs_test.test | 10 | 0.000844s | 0.000839s | 0.000838s | byte equality observed |
| dot_qq_test.test | 10 | 0.000831s | 0.000851s | 0.000832s | byte equality observed |
| dot_vv_test.test | 10 | 0.000841s | 0.000821s | 0.000839s | byte equality observed |
| eq_mm_test.test | 10 | 0.000853s | 0.000844s | 0.000846s | byte equality observed |
| eq_qq_test.test | 10 | 0.000828s | 0.000823s | 0.000818s | byte equality observed |
| eq_vv_test.test | 10 | 0.000834s | 0.000822s | 0.000824s | byte equality observed |
| identity_mat_test.test | 10 | 0.000825s | 0.000817s | 0.000860s | byte equality observed |
| identity_quat_test.test | 10 | 0.000842s | 0.000834s | 0.000845s | byte equality observed |
| interop_test.test | 10 | 0.000399s | 0.000402s | 0.000824s | byte equality observed |
| inverse_m_test.test | 10 | 0.000872s | 0.000869s | 0.000865s | byte equality observed |
| inverse_q_test.test | 10 | 0.000830s | 0.000854s | 0.000943s | byte equality observed |
| mag_q_test.test | 10 | 0.000835s | 0.000850s | 0.000890s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000832s | 0.000827s | 0.000850s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000827s | 0.000837s | 0.000846s | byte equality observed |
| mag_v_test.test | 10 | 0.000825s | 0.000863s | 0.000825s | byte equality observed |
| mat_index_test.test | 10 | 0.000818s | 0.000855s | 0.000834s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000828s | 0.000818s | 0.000846s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000827s | 0.000830s | 0.000848s | byte equality observed |
| math_test.test | 10 | 0.001225s | 0.001196s | 0.001090s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000839s | 0.000836s | 0.000844s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000824s | 0.000843s | 0.000845s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000842s | 0.000829s | 0.000835s | byte equality observed |
| minus_m_test.test | 10 | 0.000837s | 0.000838s | 0.000830s | byte equality observed |
| minus_mm_test.test | 10 | 0.000824s | 0.000835s | 0.000838s | byte equality observed |
| minus_q_test.test | 10 | 0.000843s | 0.000837s | 0.000860s | byte equality observed |
| minus_qq_test.test | 10 | 0.000838s | 0.000835s | 0.000850s | byte equality observed |
| minus_v_test.test | 10 | 0.000823s | 0.000842s | 0.000863s | byte equality observed |
| minus_vv_test.test | 10 | 0.000832s | 0.000834s | 0.000849s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000857s | 0.000836s | 0.000854s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000836s | 0.000843s | 0.000852s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000843s | 0.000838s | 0.000861s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000837s | 0.000848s | 0.000850s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000829s | 0.000845s | 0.000861s | byte equality observed |
| mul_mm_test.test | 10 | 0.000827s | 0.000835s | 0.000851s | byte equality observed |
| mul_ms_test.test | 10 | 0.000845s | 0.000829s | 0.000845s | byte equality observed |
| mul_mv_test.test | 10 | 0.000829s | 0.000857s | 0.000826s | byte equality observed |
| mul_qq_test.test | 10 | 0.000864s | 0.000888s | 0.000883s | byte equality observed |
| mul_qs_test.test | 10 | 0.000837s | 0.000841s | 0.000832s | byte equality observed |
| mul_qv_test.test | 10 | 0.000852s | 0.000855s | 0.000838s | byte equality observed |
| mul_sm_test.test | 10 | 0.000830s | 0.000827s | 0.000830s | byte equality observed |
| mul_sv_test.test | 10 | 0.000828s | 0.000839s | 0.000845s | byte equality observed |
| mul_vm_test.test | 10 | 0.000837s | 0.000832s | 0.000853s | byte equality observed |
| mul_vs_test.test | 10 | 0.000816s | 0.000836s | 0.000867s | byte equality observed |
| neg_col_test.test | 10 | 0.000848s | 0.000830s | 0.000836s | byte equality observed |
| neg_row_test.test | 10 | 0.000826s | 0.000842s | 0.000848s | byte equality observed |
| normalize_q_test.test | 10 | 0.000845s | 0.000850s | 0.000840s | byte equality observed |
| normalize_v_test.test | 10 | 0.000857s | 0.000832s | 0.000834s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000851s | 0.000836s | 0.000836s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000842s | 0.000855s | 0.000853s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000829s | 0.000836s | 0.000858s | byte equality observed |
| plus_mm_test.test | 10 | 0.000850s | 0.000843s | 0.000835s | byte equality observed |
| plus_qq_test.test | 10 | 0.000837s | 0.000841s | 0.000852s | byte equality observed |
| plus_vv_test.test | 10 | 0.000841s | 0.000839s | 0.000835s | byte equality observed |
| projection_test.test | 10 | 0.000838s | 0.000829s | 0.000836s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000838s | 0.000846s | 0.000839s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000838s | 0.000820s | 0.000837s | byte equality observed |
| rot_mat_test.test | 1 | 0.024404s | 0.020410s | 0.018079s | byte equality observed |
| rot_quat_test.test | 10 | 0.000831s | 0.000817s | 0.000810s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000836s | 0.000854s | 0.000857s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000837s | 0.000850s | 0.000867s | byte equality observed |
| roty_mat_test.test | 10 | 0.000861s | 0.000871s | 0.000851s | byte equality observed |
| roty_quat_test.test | 10 | 0.000840s | 0.000851s | 0.000845s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000859s | 0.000870s | 0.000868s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000837s | 0.000865s | 0.000860s | byte equality observed |
| row_mat_test.test | 10 | 0.000829s | 0.000838s | 0.000851s | byte equality observed |
| row_test.test | 10 | 0.000834s | 0.000846s | 0.000838s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000820s | 0.000845s | 0.000815s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000845s | 0.000858s | 0.000849s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000825s | 0.000808s | 0.000818s | byte equality observed |
| slerp_test.test | 3 | 0.009195s | 0.007779s | 0.008342s | byte equality observed |
| swap_cols_test.test | 10 | 0.000824s | 0.000815s | 0.000805s | byte equality observed |
| swap_rows_test.test | 10 | 0.000815s | 0.000812s | 0.000819s | byte equality observed |
| swizzle2_test.test | 10 | 0.000822s | 0.000828s | 0.000840s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000851s | 0.000858s | 0.000838s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000846s | 0.000825s | 0.000829s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000851s | 0.000822s | 0.000853s | byte equality observed |
| swizzle3_test.test | 10 | 0.000847s | 0.000815s | 0.000821s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000867s | 0.000851s | 0.000845s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000874s | 0.000847s | 0.000829s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000843s | 0.000839s | 0.000831s | byte equality observed |
| swizzle4_test.test | 10 | 0.000845s | 0.000830s | 0.000831s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000853s | 0.000833s | 0.000838s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000838s | 0.000852s | 0.000858s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000834s | 0.000851s | 0.000833s | byte equality observed |
| to_string_test.test | 10 | 0.000878s | 0.000867s | 0.000852s | byte equality observed |
| transform_test.test | 10 | 0.000862s | 0.000858s | 0.000832s | byte equality observed |
| translation_mat_test.test | 10 | 0.000853s | 0.000838s | 0.000850s | byte equality observed |
| translation_test.test | 10 | 0.000869s | 0.000835s | 0.000851s | byte equality observed |
| transpose_test.test | 10 | 0.000862s | 0.000824s | 0.000828s | byte equality observed |
| vec_index_test.test | 10 | 0.000836s | 0.000856s | 0.000848s | byte equality observed |
| vec_register_test.test | 10 | 0.000859s | 0.000836s | 0.000855s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000830s | 0.000832s | 0.000856s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000844s | 0.000832s | 0.000841s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000830s | 0.000838s | 0.000854s | byte equality observed |
| zero_mat_test.test | 10 | 0.000839s | 0.000839s | 0.000838s | byte equality observed |
| zero_quat_test.test | 10 | 0.000826s | 0.000827s | 0.000854s | byte equality observed |
| zero_vec_test.test | 10 | 0.000826s | 0.000847s | 0.000849s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
