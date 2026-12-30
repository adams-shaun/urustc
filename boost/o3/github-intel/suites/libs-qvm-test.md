# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.287418 | 0.786385 | 0.817001 | 0.002180 | 0.002075 | 0.002182 |
| mat_traits_array_test.test | RUN | 0.219749 | 0.765106 | 0.642459 | 0.001632 | 0.001573 | 0.001083 |
| mat_traits_std_array_test.test | RUN | 0.225330 | 0.594986 | 0.647492 | 0.001588 | 0.001544 | 0.001106 |
| vec_traits_array_test.test | RUN | 0.191236 | 0.607135 | 0.548701 | 0.001483 | 0.001564 | 0.001498 |
| vec_traits_gnuc_test.test | RUN | 0.349795 | 0.740033 | 1.043183 | 0.001610 | 0.001602 | 0.001599 |
| vec_traits_std_array_test.test | RUN | 0.192851 | 0.468529 | 0.536474 | 0.001762 | 0.001666 | 0.001500 |
| quat_traits_array_test.test | RUN | 0.189454 | 0.639740 | 0.544630 | 0.001516 | 0.001576 | 0.001561 |
| quat_traits_std_array_test.test | RUN | 0.190652 | 0.483304 | 0.535968 | 0.001619 | 0.001732 | 0.001676 |
| access_m_test.test | RUN | 0.301860 | 1.141718 | 1.244981 | 0.001227 | 0.001856 | 0.001412 |
| access_m_fail1.test | COMPILE_FAIL | 0.029131 | 0.048985 | 0.076629 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.026677 | 0.048957 | 0.079838 | — | — | — |
| access_q_test.test | RUN | 0.250374 | 0.584914 | 0.710630 | 0.001574 | 0.001900 | 0.001695 |
| access_q_fail.test | COMPILE_FAIL | 0.022273 | 0.039810 | 0.065979 | — | — | — |
| access_v_test.test | RUN | 0.251909 | 0.605517 | 0.708041 | 0.001476 | 0.001754 | 0.001469 |
| access_v_fail1.test | COMPILE_FAIL | 0.020097 | 0.035842 | 0.057003 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.019452 | 0.036099 | 0.059536 | — | — | — |
| assign_test.test | RUN | 0.379083 | 0.957589 | 1.322702 | 0.001515 | 0.001688 | 0.001694 |
| to_string_test.test | RUN | 0.481553 | 1.605596 | 7.865886 | 0.001610 | 0.001837 | 0.001574 |
| cmp_vv_test.test | RUN | 0.310615 | 0.777395 | 0.884649 | 0.001652 | 0.001778 | 0.001588 |
| cross_test.test | RUN | 0.302718 | 0.728961 | 0.873824 | 0.001484 | 0.001728 | 0.001492 |
| div_eq_vs_test.test | RUN | 0.291417 | 0.650056 | 0.848753 | 0.001510 | 0.001647 | 0.001712 |
| div_vs_test.test | RUN | 0.307869 | 0.814894 | 0.893161 | 0.001594 | 0.001808 | 0.001573 |
| dot_vv_test.test | RUN | 0.292703 | 0.718277 | 0.839507 | 0.001884 | 0.001744 | 0.001529 |
| eq_vv_test.test | RUN | 0.312318 | 0.813876 | 0.937610 | 0.001546 | 0.001746 | 0.001473 |
| mag_v_test.test | RUN | 0.287797 | 0.670360 | 0.781817 | 0.001516 | 0.001564 | 0.001560 |
| mag_sqr_v_test.test | RUN | 0.285717 | 0.664508 | 0.814075 | 0.001618 | 0.001770 | 0.001497 |
| minus_v_test.test | RUN | 0.293040 | 0.776809 | 0.886780 | 0.001516 | 0.001791 | 0.001672 |
| minus_eq_vv_test.test | RUN | 0.294173 | 0.754454 | 0.837275 | 0.001681 | 0.001674 | 0.001596 |
| minus_vv_test.test | RUN | 0.303982 | 0.821434 | 0.912829 | 0.001724 | 0.001514 | 0.001600 |
| mul_eq_vs_test.test | RUN | 0.285901 | 0.659901 | 0.860227 | 0.001607 | 0.001766 | 0.001636 |
| mul_vs_test.test | RUN | 0.305684 | 0.814544 | 0.888586 | 0.001177 | 0.001754 | 0.001532 |
| mul_sv_test.test | RUN | 0.305908 | 0.822322 | 0.922506 | 0.001531 | 0.001833 | 0.001735 |
| mul_vm_test.test | RUN | 0.421209 | 1.458497 | 1.444509 | 0.001292 | 0.001603 | 0.001599 |
| normalize_v_test.test | RUN | 0.304714 | 1.009514 | 0.948614 | 0.001553 | 0.001699 | 0.001515 |
| plus_eq_vv_test.test | RUN | 0.296816 | 0.758442 | 0.793592 | 0.001654 | 0.001514 | 0.001717 |
| plus_vv_test.test | RUN | 0.301437 | 0.820544 | 0.866918 | 0.001619 | 0.001762 | 0.001520 |
| scalar_cast_v_test.test | RUN | 0.277362 | 0.607320 | 0.780826 | 0.001508 | 0.001534 | 0.001643 |
| vec_index_test.test | RUN | 0.245398 | 0.614544 | 0.710064 | 0.001620 | 0.001370 | 0.001666 |
| vec_register_test.test | RUN | 0.162769 | 0.563984 | 0.524023 | 0.001691 | 0.001628 | 0.001650 |
| cmp_mm_test.test | RUN | 0.496008 | 1.810249 | 1.894873 | 0.001668 | 0.001762 | 0.001688 |
| determinant_test.test | RUN | 0.333587 | 0.928805 | 0.994599 | 0.001534 | 0.001718 | 0.001640 |
| div_eq_ms_test.test | RUN | 0.343352 | 0.836741 | 1.161233 | 0.001579 | 0.001582 | 0.001675 |
| div_ms_test.test | RUN | 0.405938 | 1.363746 | 1.398142 | 0.001588 | 0.001606 | 0.001709 |
| eq_mm_test.test | RUN | 0.462264 | 1.682012 | 1.815738 | 0.001719 | 0.001745 | 0.001640 |
| minus_m_test.test | RUN | 0.397360 | 1.336863 | 1.338413 | 0.001566 | 0.001669 | 0.002004 |
| minus_eq_mm_test.test | RUN | 0.376307 | 1.248246 | 1.266196 | 0.001474 | 0.001693 | 0.001746 |
| minus_mm_test.test | RUN | 0.417396 | 1.588366 | 1.464192 | 0.001657 | 0.001676 | 0.001662 |
| mul_eq_mm_test.test | RUN | 0.345531 | 1.159589 | 1.125517 | 0.001654 | 0.001664 | 0.001634 |
| mul_eq_ms_test.test | RUN | 0.337278 | 0.861912 | 1.152251 | 0.001652 | 0.001582 | 0.001630 |
| mul_mm_test.test | RUN | 0.544216 | 2.608684 | 1.884712 | 0.001481 | 0.001800 | 0.001482 |
| mul_ms_test.test | RUN | 0.401674 | 1.372475 | 1.435304 | 0.001875 | 0.001806 | 0.001739 |
| mul_sm_test.test | RUN | 0.411073 | 1.360051 | 1.426510 | 0.001762 | 0.001569 | 0.001562 |
| mul_mv_test.test | RUN | 0.423220 | 1.470946 | 1.440480 | 0.001667 | 0.001831 | 0.001728 |
| inverse_m_test.test | RUN | 0.575174 | 2.679677 | 2.056014 | 0.001807 | 0.001736 | 0.001831 |
| plus_eq_mm_test.test | RUN | 0.383576 | 1.236017 | 1.252524 | 0.001654 | 0.001718 | 0.001770 |
| plus_mm_test.test | RUN | 0.418356 | 1.591477 | 1.493732 | 0.001526 | 0.001666 | 0.001554 |
| scalar_cast_m_test.test | RUN | 0.317196 | 0.709046 | 0.902293 | 0.001432 | 0.001773 | 0.001713 |
| mat_index_test.test | RUN | 0.260615 | 0.681617 | 0.797212 | 0.001535 | 0.001892 | 0.001594 |
| cmp_qq_test.test | RUN | 0.276515 | 0.633367 | 0.756430 | 0.001704 | 0.001690 | 0.001662 |
| conjugate_test.test | RUN | 0.276892 | 0.641064 | 0.796242 | 0.001842 | 0.001732 | 0.001629 |
| normalize_q_test.test | RUN | 0.285500 | 0.713850 | 0.828154 | 0.001600 | 0.001467 | 0.001476 |
| div_eq_qs_test.test | RUN | 0.274474 | 0.618001 | 0.764265 | 0.001595 | 0.001686 | 0.001665 |
| div_qs_test.test | RUN | 0.279111 | 0.641718 | 0.800509 | 0.001827 | 0.001514 | 0.001711 |
| dot_qq_test.test | RUN | 0.282619 | 0.626876 | 0.793269 | 0.001700 | 0.001811 | 0.001550 |
| eq_qq_test.test | RUN | 0.288574 | 0.662256 | 0.797749 | 0.001580 | 0.001515 | 0.001703 |
| inverse_q_test.test | RUN | 0.351946 | 0.869951 | 1.013217 | 0.001699 | 0.001794 | 0.001640 |
| mag_q_test.test | RUN | 0.278427 | 0.642170 | 0.781654 | 0.001803 | 0.001408 | 0.001661 |
| mag_sqr_q_test.test | RUN | 0.276589 | 0.645398 | 0.775257 | 0.001729 | 0.001773 | 0.001656 |
| minus_q_test.test | RUN | 0.275841 | 0.642534 | 0.787992 | 0.001668 | 0.001659 | 0.001634 |
| minus_eq_qq_test.test | RUN | 0.278540 | 0.634689 | 0.779158 | 0.001739 | 0.001378 | 0.001704 |
| minus_qq_test.test | RUN | 0.283563 | 0.655839 | 0.791220 | 0.001586 | 0.001672 | 0.001670 |
| mul_eq_qs_test.test | RUN | 0.277080 | 0.617954 | 0.769436 | 0.001706 | 0.001808 | 0.001594 |
| mul_qs_test.test | RUN | 0.276786 | 0.644347 | 0.773888 | 0.001665 | 0.001784 | 0.001602 |
| mul_qv_test.test | RUN | 0.339966 | 0.879667 | 1.015768 | 0.001757 | 0.001836 | 0.001672 |
| mul_qq_test.test | RUN | 0.329286 | 0.897906 | 0.991773 | 0.001713 | 0.001756 | 0.001622 |
| mul_eq_qq_test.test | RUN | 0.332011 | 0.898802 | 0.993686 | 0.001727 | 0.001652 | 0.001602 |
| plus_eq_qq_test.test | RUN | 0.275067 | 0.640589 | 0.775190 | 0.001556 | 0.001684 | 0.001622 |
| plus_qq_test.test | RUN | 0.277546 | 0.667019 | 0.791763 | 0.001700 | 0.001711 | 0.001686 |
| scalar_cast_q_test.test | RUN | 0.271321 | 0.605771 | 0.774947 | 0.001633 | 0.001698 | 0.001655 |
| slerp_test.test | RUN | 0.300751 | 1.254638 | 0.943169 | 0.020565 | 0.017837 | 0.019031 |
| convert_to_test.test | RUN | 0.413245 | 1.147048 | 1.491743 | 0.001690 | 0.001608 | 0.001642 |
| rot_mat_test.test | RUN | 0.668245 | 5.366063 | 4.722843 | 0.042890 | 0.046428 | 0.048612 |
| rot_quat_test.test | RUN | 0.338258 | 1.080046 | 1.036886 | 0.001704 | 0.001748 | 0.001742 |
| rotx_mat_test.test | RUN | 0.368731 | 1.390860 | 1.359725 | 0.001500 | 0.001784 | 0.001704 |
| rotx_quat_test.test | RUN | 0.328841 | 0.895184 | 0.975568 | 0.001561 | 0.001659 | 0.001639 |
| roty_mat_test.test | RUN | 0.367424 | 1.384485 | 1.385148 | 0.001744 | 0.001756 | 0.001712 |
| roty_quat_test.test | RUN | 0.333536 | 0.887207 | 0.961408 | 0.001658 | 0.001639 | 0.001729 |
| rotz_mat_test.test | RUN | 0.385615 | 1.574923 | 1.360782 | 0.001532 | 0.001848 | 0.001634 |
| rotz_quat_test.test | RUN | 0.329263 | 0.895457 | 0.970086 | 0.001580 | 0.001465 | 0.001779 |
| zero_vec_test.test | RUN | 0.281699 | 0.777983 | 0.840219 | 0.001663 | 0.001548 | 0.001664 |
| zero_mat_test.test | RUN | 0.350363 | 1.278565 | 1.168502 | 0.001602 | 0.001467 | 0.001700 |
| zero_quat_test.test | RUN | 0.275321 | 0.636917 | 0.770691 | 0.001740 | 0.001710 | 0.001539 |
| identity_mat_test.test | RUN | 0.333777 | 0.965380 | 0.975429 | 0.001691 | 0.001602 | 0.001593 |
| identity_quat_test.test | RUN | 0.272206 | 0.611875 | 0.772876 | 0.001699 | 0.001795 | 0.001636 |
| col_test.test | RUN | 0.537808 | 2.003790 | 2.232831 | 0.001152 | 0.001764 | 0.001568 |
| col_mat_test.test | RUN | 0.348741 | 0.876335 | 1.034777 | 0.001632 | 0.001736 | 0.001650 |
| neg_col_test.test | RUN | 0.400497 | 1.252451 | 1.336161 | 0.001574 | 0.001760 | 0.001660 |
| neg_row_test.test | RUN | 0.398183 | 1.267952 | 1.358878 | 0.001689 | 0.001736 | 0.001573 |
| del_col_test.test | RUN | 0.407363 | 1.401800 | 1.373901 | 0.001781 | 0.001825 | 0.001602 |
| del_row_test.test | RUN | 0.420073 | 1.355149 | 1.405116 | 0.001690 | 0.001820 | 0.001652 |
| del_row_col_test.test | RUN | 0.572809 | 2.608543 | 2.606817 | 0.001722 | 0.001815 | 0.001592 |
| swap_cols_test.test | RUN | 0.715585 | 3.490818 | 3.259627 | 0.001808 | 0.001718 | 0.001845 |
| swap_rows_test.test | RUN | 0.749553 | 3.669416 | 3.226583 | 0.001552 | 0.001501 | 0.001670 |
| diag_test.test | RUN | 0.359479 | 0.930894 | 1.186898 | 0.001686 | 0.001751 | 0.001693 |
| diag_mat_test.test | RUN | 0.361158 | 0.908000 | 1.075462 | 0.001736 | 0.001720 | 0.001612 |
| row_test.test | RUN | 0.534943 | 1.985247 | 2.272930 | 0.001544 | 0.001702 | 0.001675 |
| row_mat_test.test | RUN | 0.346190 | 0.860349 | 1.011008 | 0.001626 | 0.001772 | 0.001705 |
| transpose_test.test | RUN | 0.417171 | 1.350530 | 1.436049 | 0.001540 | 0.001682 | 0.001711 |
| translation_test.test | RUN | 0.321636 | 0.838900 | 1.062613 | 0.001804 | 0.001736 | 0.001656 |
| translation_mat_test.test | RUN | 0.357320 | 0.837474 | 1.152834 | 0.001564 | 0.001636 | 0.001414 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.121284 | 0.244857 | 0.296535 | — | — | — |
| swizzle2_test2.test | RUN | 0.146820 | 0.363013 | 0.440539 | 0.001614 | 0.001569 | 0.001518 |
| swizzle2_test3.test | RUN | 0.145421 | 0.360847 | 0.442607 | 0.001610 | 0.001694 | 0.001657 |
| swizzle2_test4.test | RUN | 0.148916 | 0.364887 | 0.434623 | 0.001598 | 0.001780 | 0.001441 |
| swizzle2_test.test | RUN | 0.470023 | 0.999552 | 1.356993 | 0.001866 | 0.001583 | 0.001712 |
| swizzle3_test2.test | RUN | 0.166252 | 0.391482 | 0.473788 | 0.001717 | 0.001634 | 0.001617 |
| swizzle3_test3.test | RUN | 0.167664 | 0.383432 | 0.472867 | 0.001613 | 0.001715 | 0.001382 |
| swizzle3_test4.test | RUN | 0.169865 | 0.392059 | 0.475111 | 0.001439 | 0.001812 | 0.001510 |
| swizzle3_test.test | RUN | 0.461036 | 1.026032 | 1.382917 | 0.001542 | 0.001549 | 0.001657 |
| swizzle4_test2.test | RUN | 0.277215 | 0.554168 | 0.757015 | 0.001637 | 0.001912 | 0.001528 |
| swizzle4_test3.test | RUN | 0.278580 | 0.569331 | 0.771164 | 0.001507 | 0.001782 | 0.001485 |
| swizzle4_test4.test | RUN | 0.271399 | 0.564231 | 0.742022 | 0.001584 | 0.001464 | 0.001707 |
| swizzle4_test.test | RUN | 0.461750 | 1.123422 | 1.426464 | 0.001125 | 0.001732 | 0.001663 |
| deduce_scalar_test.test | COMPILE | 0.024264 | 0.053811 | 0.074181 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.181729 | 0.421874 | 0.520101 | 0.001630 | 0.001536 | 0.001514 |
| deduce_scalar_mv_test.test | RUN | 0.217422 | 0.495742 | 0.602243 | 0.001537 | 0.001732 | 0.001700 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.019673 | 0.034625 | 0.058610 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.021253 | 0.047573 | 0.065125 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.021913 | 0.045926 | 0.062829 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.021621 | 0.046481 | 0.063678 | — | — | — |
| interop_test.test | RUN | 0.222725 | 0.625642 | 0.881894 | 0.000682 | 0.000884 | 0.001617 |
| transform_test.test | RUN | 0.411074 | 0.839972 | 1.143409 | 0.001215 | 0.001208 | 0.001384 |
| projection_test.test | RUN | 0.235370 | 0.689008 | 0.838748 | 0.001270 | 0.001236 | 0.001209 |
| scalar_traits_test.test | COMPILE | 0.022675 | 0.049342 | 0.067792 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.992×, 0.994× | 1.044× |
| clang | 0.976× | 0.957×, 0.994× | 1.025× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001046s | 0.001039s | 0.001043s | byte equality observed |
| access_q_test.test | 10 | 0.001037s | 0.001022s | 0.001071s | byte equality observed |
| access_v_test.test | 10 | 0.001045s | 0.001091s | 0.001063s | byte equality observed |
| assign_test.test | 10 | 0.001032s | 0.001065s | 0.001034s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001043s | 0.001056s | 0.001041s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001042s | 0.001050s | 0.001054s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001017s | 0.001019s | 0.001046s | byte equality observed |
| col_mat_test.test | 10 | 0.001033s | 0.001067s | 0.001064s | byte equality observed |
| col_test.test | 10 | 0.001082s | 0.001032s | 0.001053s | byte equality observed |
| conjugate_test.test | 10 | 0.001041s | 0.001015s | 0.001066s | byte equality observed |
| convert_to_test.test | 10 | 0.001022s | 0.001025s | 0.001035s | byte equality observed |
| cross_test.test | 10 | 0.001017s | 0.001027s | 0.001049s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001026s | 0.001018s | 0.001044s | byte equality observed |
| deduce_scalar_mv_test.test | 8 | 0.001033s | 0.001012s | 0.001053s | byte equality observed |
| del_col_test.test | 10 | 0.001043s | 0.001014s | 0.001000s | byte equality observed |
| del_row_col_test.test | 10 | 0.001052s | 0.001042s | 0.001032s | byte equality observed |
| del_row_test.test | 10 | 0.001025s | 0.001053s | 0.001017s | byte equality observed |
| determinant_test.test | 10 | 0.001056s | 0.001037s | 0.001025s | byte equality observed |
| diag_mat_test.test | 10 | 0.001058s | 0.001056s | 0.001023s | byte equality observed |
| diag_test.test | 10 | 0.001054s | 0.001024s | 0.001081s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001023s | 0.001052s | 0.001021s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001042s | 0.001058s | 0.001063s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001048s | 0.001020s | 0.001056s | byte equality observed |
| div_ms_test.test | 10 | 0.001046s | 0.001027s | 0.001090s | byte equality observed |
| div_qs_test.test | 10 | 0.001040s | 0.001061s | 0.001036s | byte equality observed |
| div_vs_test.test | 10 | 0.001045s | 0.001043s | 0.001052s | byte equality observed |
| dot_qq_test.test | 10 | 0.001041s | 0.001029s | 0.001025s | byte equality observed |
| dot_vv_test.test | 10 | 0.001021s | 0.001044s | 0.001016s | byte equality observed |
| eq_mm_test.test | 10 | 0.001055s | 0.001028s | 0.001052s | byte equality observed |
| eq_qq_test.test | 10 | 0.001044s | 0.001079s | 0.001047s | byte equality observed |
| eq_vv_test.test | 10 | 0.001009s | 0.001048s | 0.001026s | byte equality observed |
| identity_mat_test.test | 10 | 0.001032s | 0.001070s | 0.001042s | byte equality observed |
| identity_quat_test.test | 10 | 0.001022s | 0.001047s | 0.001022s | byte equality observed |
| interop_test.test | 10 | 0.000479s | 0.000480s | 0.001034s | byte equality observed |
| inverse_m_test.test | 10 | 0.001127s | 0.001074s | 0.001087s | byte equality observed |
| inverse_q_test.test | 10 | 0.001014s | 0.001035s | 0.001022s | byte equality observed |
| mag_q_test.test | 10 | 0.001023s | 0.000992s | 0.001036s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001063s | 0.001025s | 0.001035s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001023s | 0.001031s | 0.001088s | byte equality observed |
| mag_v_test.test | 10 | 0.001039s | 0.001073s | 0.001051s | byte equality observed |
| mat_index_test.test | 10 | 0.001081s | 0.001053s | 0.001044s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001022s | 0.001041s | 0.001055s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001021s | 0.001041s | 0.001049s | byte equality observed |
| math_test.test | 9 | 0.001580s | 0.001487s | 0.001394s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001022s | 0.001043s | 0.001057s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001011s | 0.001031s | 0.001067s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001044s | 0.001041s | 0.001055s | byte equality observed |
| minus_m_test.test | 10 | 0.001024s | 0.001069s | 0.001027s | byte equality observed |
| minus_mm_test.test | 10 | 0.001035s | 0.001057s | 0.001075s | byte equality observed |
| minus_q_test.test | 10 | 0.001016s | 0.001008s | 0.001028s | byte equality observed |
| minus_qq_test.test | 10 | 0.001040s | 0.001026s | 0.001013s | byte equality observed |
| minus_v_test.test | 10 | 0.001040s | 0.001059s | 0.001033s | byte equality observed |
| minus_vv_test.test | 10 | 0.001037s | 0.001043s | 0.001045s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001065s | 0.001037s | 0.001066s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001063s | 0.001050s | 0.001063s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001035s | 0.001072s | 0.001054s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001030s | 0.001048s | 0.001005s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001052s | 0.001004s | 0.001034s | byte equality observed |
| mul_mm_test.test | 10 | 0.001077s | 0.001076s | 0.001063s | byte equality observed |
| mul_ms_test.test | 10 | 0.001025s | 0.001050s | 0.001032s | byte equality observed |
| mul_mv_test.test | 10 | 0.001022s | 0.001038s | 0.001056s | byte equality observed |
| mul_qq_test.test | 10 | 0.001037s | 0.001005s | 0.001042s | byte equality observed |
| mul_qs_test.test | 10 | 0.001035s | 0.001066s | 0.001035s | byte equality observed |
| mul_qv_test.test | 10 | 0.001057s | 0.001035s | 0.001066s | byte equality observed |
| mul_sm_test.test | 10 | 0.001019s | 0.001023s | 0.001067s | byte equality observed |
| mul_sv_test.test | 10 | 0.001035s | 0.001045s | 0.001025s | byte equality observed |
| mul_vm_test.test | 10 | 0.001035s | 0.001027s | 0.001051s | byte equality observed |
| mul_vs_test.test | 10 | 0.001028s | 0.001021s | 0.001042s | byte equality observed |
| neg_col_test.test | 10 | 0.001038s | 0.001033s | 0.001022s | byte equality observed |
| neg_row_test.test | 10 | 0.001053s | 0.001012s | 0.001032s | byte equality observed |
| normalize_q_test.test | 10 | 0.001085s | 0.001018s | 0.001044s | byte equality observed |
| normalize_v_test.test | 10 | 0.001038s | 0.001044s | 0.001060s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001020s | 0.001000s | 0.001053s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001052s | 0.001041s | 0.001004s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000997s | 0.001050s | 0.001009s | byte equality observed |
| plus_mm_test.test | 10 | 0.001018s | 0.001039s | 0.001014s | byte equality observed |
| plus_qq_test.test | 10 | 0.001030s | 0.001069s | 0.001000s | byte equality observed |
| plus_vv_test.test | 10 | 0.001056s | 0.001057s | 0.001057s | byte equality observed |
| projection_test.test | 10 | 0.001038s | 0.001036s | 0.001055s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001052s | 0.001049s | 0.001014s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001019s | 0.000981s | 0.000977s | byte equality observed |
| rot_mat_test.test | 1 | 0.030534s | 0.030322s | 0.034446s | byte equality observed |
| rot_quat_test.test | 10 | 0.000993s | 0.000965s | 0.000987s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001033s | 0.001052s | 0.001090s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001046s | 0.001076s | 0.001074s | byte equality observed |
| roty_mat_test.test | 10 | 0.001058s | 0.001067s | 0.001092s | byte equality observed |
| roty_quat_test.test | 10 | 0.001065s | 0.001024s | 0.001058s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001113s | 0.001059s | 0.001052s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001050s | 0.001044s | 0.001018s | byte equality observed |
| row_mat_test.test | 10 | 0.001047s | 0.001034s | 0.001043s | byte equality observed |
| row_test.test | 10 | 0.001040s | 0.001020s | 0.001042s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001068s | 0.001045s | 0.001040s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001101s | 0.001051s | 0.001031s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001007s | 0.000989s | 0.000981s | byte equality observed |
| slerp_test.test | 2 | 0.015498s | 0.012994s | 0.013863s | byte equality observed |
| swap_cols_test.test | 10 | 0.001007s | 0.000972s | 0.000940s | byte equality observed |
| swap_rows_test.test | 10 | 0.001059s | 0.001022s | 0.001050s | byte equality observed |
| swizzle2_test.test | 10 | 0.001069s | 0.001080s | 0.001051s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001045s | 0.001090s | 0.001062s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001087s | 0.001043s | 0.001072s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001131s | 0.001039s | 0.001052s | byte equality observed |
| swizzle3_test.test | 10 | 0.001089s | 0.001075s | 0.001053s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001045s | 0.001065s | 0.001083s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001025s | 0.001080s | 0.001041s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001110s | 0.001023s | 0.001006s | byte equality observed |
| swizzle4_test.test | 10 | 0.001054s | 0.001058s | 0.001117s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001038s | 0.001052s | 0.001121s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001053s | 0.001031s | 0.001115s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001111s | 0.001068s | 0.001129s | byte equality observed |
| to_string_test.test | 10 | 0.001079s | 0.001107s | 0.001205s | byte equality observed |
| transform_test.test | 10 | 0.001098s | 0.001027s | 0.001162s | byte equality observed |
| translation_mat_test.test | 10 | 0.001046s | 0.001031s | 0.001183s | byte equality observed |
| translation_test.test | 10 | 0.001101s | 0.001075s | 0.001140s | byte equality observed |
| transpose_test.test | 9 | 0.001079s | 0.001110s | 0.001154s | byte equality observed |
| vec_index_test.test | 10 | 0.001050s | 0.001068s | 0.001210s | byte equality observed |
| vec_register_test.test | 10 | 0.001093s | 0.001051s | 0.001186s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001064s | 0.001048s | 0.001160s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001089s | 0.001024s | 0.001175s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001016s | 0.001037s | 0.001186s | byte equality observed |
| zero_mat_test.test | 10 | 0.001079s | 0.001070s | 0.001212s | byte equality observed |
| zero_quat_test.test | 10 | 0.001087s | 0.001069s | 0.001174s | byte equality observed |
| zero_vec_test.test | 10 | 0.001098s | 0.001087s | 0.001195s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
