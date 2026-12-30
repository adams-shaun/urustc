# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.201749 | 0.515665 | 0.514003 | 0.001818 | 0.001994 | 0.001803 |
| mat_traits_array_test.test | RUN | 0.155176 | 0.502489 | 0.395569 | 0.001187 | 0.001406 | 0.001309 |
| mat_traits_std_array_test.test | RUN | 0.156960 | 0.388674 | 0.404252 | 0.001605 | 0.001588 | 0.001323 |
| vec_traits_array_test.test | RUN | 0.142411 | 0.398165 | 0.357178 | 0.001447 | 0.001728 | 0.001566 |
| vec_traits_gnuc_test.test | RUN | 0.241523 | 0.485276 | 0.627600 | 0.001570 | 0.001453 | 0.001245 |
| vec_traits_std_array_test.test | RUN | 0.137866 | 0.311085 | 0.343542 | 0.001479 | 0.001526 | 0.001513 |
| quat_traits_array_test.test | RUN | 0.132750 | 0.421557 | 0.343078 | 0.001259 | 0.001297 | 0.001337 |
| quat_traits_std_array_test.test | RUN | 0.131370 | 0.321536 | 0.349152 | 0.001440 | 0.001451 | 0.001493 |
| access_m_test.test | RUN | 0.217205 | 0.720223 | 0.791993 | 0.001451 | 0.001651 | 0.001445 |
| access_m_fail1.test | COMPILE_FAIL | 0.020738 | 0.032620 | 0.055866 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020504 | 0.032676 | 0.051364 | — | — | — |
| access_q_test.test | RUN | 0.183796 | 0.385993 | 0.472606 | 0.001520 | 0.001654 | 0.001459 |
| access_q_fail.test | COMPILE_FAIL | 0.015371 | 0.027319 | 0.043288 | — | — | — |
| access_v_test.test | RUN | 0.185823 | 0.393407 | 0.464281 | 0.001450 | 0.001573 | 0.001335 |
| access_v_fail1.test | COMPILE_FAIL | 0.014646 | 0.023832 | 0.043057 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.014549 | 0.025691 | 0.043565 | — | — | — |
| assign_test.test | RUN | 0.265791 | 0.637785 | 0.853295 | 0.001649 | 0.001704 | 0.001592 |
| to_string_test.test | RUN | 0.320668 | 1.029194 | 4.897430 | 0.001393 | 0.001441 | 0.001415 |
| cmp_vv_test.test | RUN | 0.217991 | 0.511790 | 0.562364 | 0.001437 | 0.001557 | 0.001379 |
| cross_test.test | RUN | 0.221197 | 0.472863 | 0.561298 | 0.001486 | 0.001703 | 0.001529 |
| div_eq_vs_test.test | RUN | 0.201273 | 0.432989 | 0.543565 | 0.001811 | 0.001466 | 0.001516 |
| div_vs_test.test | RUN | 0.214035 | 0.530678 | 0.598367 | 0.001419 | 0.001670 | 0.001605 |
| dot_vv_test.test | RUN | 0.204711 | 0.484204 | 0.549396 | 0.001368 | 0.001370 | 0.001249 |
| eq_vv_test.test | RUN | 0.219470 | 0.521779 | 0.623251 | 0.001424 | 0.001579 | 0.001486 |
| mag_v_test.test | RUN | 0.200861 | 0.444683 | 0.542822 | 0.001478 | 0.001775 | 0.001370 |
| mag_sqr_v_test.test | RUN | 0.197649 | 0.422334 | 0.511454 | 0.001432 | 0.001712 | 0.001318 |
| minus_v_test.test | RUN | 0.207058 | 0.510197 | 0.574284 | 0.001320 | 0.001677 | 0.001599 |
| minus_eq_vv_test.test | RUN | 0.208301 | 0.499338 | 0.562497 | 0.001353 | 0.001518 | 0.001308 |
| minus_vv_test.test | RUN | 0.209624 | 0.551207 | 0.560697 | 0.001513 | 0.001612 | 0.001278 |
| mul_eq_vs_test.test | RUN | 0.198202 | 0.439503 | 0.535385 | 0.001321 | 0.001619 | 0.001503 |
| mul_vs_test.test | RUN | 0.213610 | 0.548498 | 0.575428 | 0.001384 | 0.001780 | 0.001308 |
| mul_sv_test.test | RUN | 0.217765 | 0.541869 | 0.567805 | 0.001459 | 0.001849 | 0.001365 |
| mul_vm_test.test | RUN | 0.290247 | 0.943090 | 0.919590 | 0.001430 | 0.001772 | 0.001518 |
| normalize_v_test.test | RUN | 0.215448 | 0.673104 | 0.562283 | 0.001461 | 0.001706 | 0.001480 |
| plus_eq_vv_test.test | RUN | 0.209320 | 0.520667 | 0.557300 | 0.001460 | 0.001707 | 0.001407 |
| plus_vv_test.test | RUN | 0.218568 | 0.558713 | 0.571881 | 0.001391 | 0.001749 | 0.001430 |
| scalar_cast_v_test.test | RUN | 0.199554 | 0.404478 | 0.496614 | 0.001280 | 0.001500 | 0.001613 |
| vec_index_test.test | RUN | 0.177859 | 0.425420 | 0.455056 | 0.001302 | 0.001612 | 0.001390 |
| vec_register_test.test | RUN | 0.116690 | 0.363381 | 0.334241 | 0.001477 | 0.001344 | 0.001681 |
| cmp_mm_test.test | RUN | 0.339654 | 1.157080 | 1.181920 | 0.001675 | 0.001800 | 0.001568 |
| determinant_test.test | RUN | 0.234525 | 0.600365 | 0.643215 | 0.001674 | 0.001614 | 0.001595 |
| div_eq_ms_test.test | RUN | 0.238048 | 0.570323 | 0.716028 | 0.001435 | 0.001702 | 0.001594 |
| div_ms_test.test | RUN | 0.278426 | 0.886154 | 0.886585 | 0.001518 | 0.001789 | 0.001517 |
| eq_mm_test.test | RUN | 0.327537 | 1.112123 | 1.129601 | 0.001739 | 0.001710 | 0.001274 |
| minus_m_test.test | RUN | 0.284310 | 0.888537 | 0.864443 | 0.001386 | 0.001581 | 0.001651 |
| minus_eq_mm_test.test | RUN | 0.270264 | 0.851229 | 0.803726 | 0.001485 | 0.001758 | 0.001660 |
| minus_mm_test.test | RUN | 0.297059 | 1.061814 | 0.947049 | 0.001753 | 0.001722 | 0.001592 |
| mul_eq_mm_test.test | RUN | 0.251815 | 0.780431 | 0.706267 | 0.001825 | 0.001786 | 0.001682 |
| mul_eq_ms_test.test | RUN | 0.240900 | 0.559540 | 0.739347 | 0.001619 | 0.001602 | 0.001805 |
| mul_mm_test.test | RUN | 0.373842 | 1.691581 | 1.229566 | 0.001671 | 0.001714 | 0.001574 |
| mul_ms_test.test | RUN | 0.293953 | 0.903076 | 0.921327 | 0.001396 | 0.001755 | 0.001171 |
| mul_sm_test.test | RUN | 0.282463 | 0.911154 | 0.920395 | 0.001731 | 0.001780 | 0.001509 |
| mul_mv_test.test | RUN | 0.288672 | 0.982011 | 0.920428 | 0.001564 | 0.001972 | 0.001410 |
| inverse_m_test.test | RUN | 0.399465 | 1.754148 | 1.311579 | 0.001642 | 0.001633 | 0.001565 |
| plus_eq_mm_test.test | RUN | 0.272774 | 0.830322 | 0.797822 | 0.001560 | 0.001707 | 0.001608 |
| plus_mm_test.test | RUN | 0.307275 | 1.057982 | 0.959631 | 0.001704 | 0.001818 | 0.001625 |
| scalar_cast_m_test.test | RUN | 0.228697 | 0.488894 | 0.592536 | 0.001438 | 0.001769 | 0.001497 |
| mat_index_test.test | RUN | 0.189812 | 0.450326 | 0.518331 | 0.001712 | 0.001645 | 0.001590 |
| cmp_qq_test.test | RUN | 0.201514 | 0.433851 | 0.475579 | 0.001582 | 0.001704 | 0.001526 |
| conjugate_test.test | RUN | 0.203492 | 0.423736 | 0.517199 | 0.001749 | 0.001850 | 0.001620 |
| normalize_q_test.test | RUN | 0.210606 | 0.474203 | 0.525425 | 0.001472 | 0.001409 | 0.001624 |
| div_eq_qs_test.test | RUN | 0.201576 | 0.410075 | 0.495608 | 0.001535 | 0.001440 | 0.001530 |
| div_qs_test.test | RUN | 0.201372 | 0.442757 | 0.522918 | 0.001488 | 0.001662 | 0.001301 |
| dot_qq_test.test | RUN | 0.200793 | 0.407778 | 0.501241 | 0.001689 | 0.001723 | 0.001539 |
| eq_qq_test.test | RUN | 0.199828 | 0.425232 | 0.522272 | 0.001413 | 0.001505 | 0.001404 |
| inverse_q_test.test | RUN | 0.235528 | 0.565039 | 0.636686 | 0.001592 | 0.001623 | 0.001542 |
| mag_q_test.test | RUN | 0.199128 | 0.422143 | 0.501601 | 0.001540 | 0.001651 | 0.001363 |
| mag_sqr_q_test.test | RUN | 0.206743 | 0.427881 | 0.497474 | 0.001681 | 0.001806 | 0.001559 |
| minus_q_test.test | RUN | 0.203366 | 0.435552 | 0.501557 | 0.001411 | 0.001613 | 0.001550 |
| minus_eq_qq_test.test | RUN | 0.196133 | 0.455873 | 0.498731 | 0.001642 | 0.001784 | 0.001503 |
| minus_qq_test.test | RUN | 0.195463 | 0.448202 | 0.519490 | 0.001614 | 0.001458 | 0.001373 |
| mul_eq_qs_test.test | RUN | 0.196846 | 0.423230 | 0.504714 | 0.001717 | 0.001930 | 0.001328 |
| mul_qs_test.test | RUN | 0.202366 | 0.455183 | 0.506396 | 0.001818 | 0.001694 | 0.001494 |
| mul_qv_test.test | RUN | 0.253248 | 0.599779 | 0.656132 | 0.001490 | 0.001708 | 0.001544 |
| mul_qq_test.test | RUN | 0.232368 | 0.609934 | 0.640574 | 0.001552 | 0.001722 | 0.001410 |
| mul_eq_qq_test.test | RUN | 0.234573 | 0.615340 | 0.637349 | 0.001500 | 0.001767 | 0.001336 |
| plus_eq_qq_test.test | RUN | 0.197800 | 0.465985 | 0.494811 | 0.001279 | 0.001480 | 0.001533 |
| plus_qq_test.test | RUN | 0.201479 | 0.452400 | 0.512429 | 0.001742 | 0.001685 | 0.001536 |
| scalar_cast_q_test.test | RUN | 0.194803 | 0.422162 | 0.495417 | 0.001668 | 0.001433 | 0.001530 |
| slerp_test.test | RUN | 0.211432 | 0.827517 | 0.609919 | 0.014252 | 0.011755 | 0.013126 |
| convert_to_test.test | RUN | 0.285072 | 0.764309 | 0.929752 | 0.001732 | 0.001742 | 0.001547 |
| rot_mat_test.test | RUN | 0.433985 | 3.382863 | 2.938766 | 0.037704 | 0.031216 | 0.029579 |
| rot_quat_test.test | RUN | 0.247370 | 0.705481 | 0.657740 | 0.001651 | 0.001801 | 0.001610 |
| rotx_mat_test.test | RUN | 0.261907 | 0.900329 | 0.879919 | 0.001461 | 0.001791 | 0.001460 |
| rotx_quat_test.test | RUN | 0.233790 | 0.600927 | 0.627376 | 0.001383 | 0.001727 | 0.001535 |
| roty_mat_test.test | RUN | 0.260430 | 0.914589 | 0.845991 | 0.001545 | 0.001808 | 0.001568 |
| roty_quat_test.test | RUN | 0.238896 | 0.594920 | 0.623732 | 0.001595 | 0.001682 | 0.001602 |
| rotz_mat_test.test | RUN | 0.268455 | 1.025996 | 0.920638 | 0.001225 | 0.001651 | 0.001681 |
| rotz_quat_test.test | RUN | 0.234850 | 0.614264 | 0.600965 | 0.001261 | 0.001496 | 0.001572 |
| zero_vec_test.test | RUN | 0.207033 | 0.518575 | 0.524310 | 0.001478 | 0.001487 | 0.001368 |
| zero_mat_test.test | RUN | 0.251315 | 0.817302 | 0.757833 | 0.001466 | 0.001789 | 0.001266 |
| zero_quat_test.test | RUN | 0.194187 | 0.424133 | 0.504511 | 0.001484 | 0.001376 | 0.001614 |
| identity_mat_test.test | RUN | 0.231478 | 0.614430 | 0.654135 | 0.001411 | 0.001872 | 0.001538 |
| identity_quat_test.test | RUN | 0.198434 | 0.411231 | 0.520826 | 0.001694 | 0.001752 | 0.001361 |
| col_test.test | RUN | 0.359408 | 1.332556 | 1.386987 | 0.001526 | 0.001628 | 0.001570 |
| col_mat_test.test | RUN | 0.247985 | 0.597392 | 0.651885 | 0.001440 | 0.001758 | 0.001589 |
| neg_col_test.test | RUN | 0.270093 | 0.859874 | 0.854134 | 0.001379 | 0.001572 | 0.001450 |
| neg_row_test.test | RUN | 0.278741 | 0.859494 | 0.845323 | 0.001662 | 0.001794 | 0.001281 |
| del_col_test.test | RUN | 0.287685 | 0.951410 | 0.896532 | 0.001587 | 0.001784 | 0.001699 |
| del_row_test.test | RUN | 0.283222 | 0.886055 | 0.866709 | 0.001463 | 0.001719 | 0.001542 |
| del_row_col_test.test | RUN | 0.392438 | 1.684085 | 1.625552 | 0.001651 | 0.001428 | 0.001574 |
| swap_cols_test.test | RUN | 0.465578 | 2.243742 | 2.023320 | 0.001550 | 0.001766 | 0.001446 |
| swap_rows_test.test | RUN | 0.497797 | 2.363801 | 2.046026 | 0.001531 | 0.001611 | 0.001566 |
| diag_test.test | RUN | 0.244626 | 0.656135 | 0.752195 | 0.001572 | 0.001575 | 0.001669 |
| diag_mat_test.test | RUN | 0.255410 | 0.611904 | 0.674562 | 0.001626 | 0.001485 | 0.001575 |
| row_test.test | RUN | 0.373317 | 1.290862 | 1.385000 | 0.001496 | 0.001635 | 0.001510 |
| row_mat_test.test | RUN | 0.256397 | 0.606276 | 0.657023 | 0.001631 | 0.001466 | 0.001581 |
| transpose_test.test | RUN | 0.291151 | 0.872451 | 0.918524 | 0.001236 | 0.001705 | 0.001340 |
| translation_test.test | RUN | 0.229260 | 0.545754 | 0.682304 | 0.001584 | 0.001359 | 0.001519 |
| translation_mat_test.test | RUN | 0.250058 | 0.549777 | 0.716455 | 0.001598 | 0.001307 | 0.001627 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.087039 | 0.164570 | 0.187800 | — | — | — |
| swizzle2_test2.test | RUN | 0.106775 | 0.239830 | 0.284666 | 0.001285 | 0.001609 | 0.001334 |
| swizzle2_test3.test | RUN | 0.108088 | 0.249156 | 0.280055 | 0.001312 | 0.001717 | 0.001227 |
| swizzle2_test4.test | RUN | 0.109213 | 0.239834 | 0.285083 | 0.001567 | 0.001658 | 0.001224 |
| swizzle2_test.test | RUN | 0.328261 | 0.643670 | 0.861414 | 0.001591 | 0.001610 | 0.001529 |
| swizzle3_test2.test | RUN | 0.118052 | 0.255447 | 0.304625 | 0.001474 | 0.001664 | 0.001400 |
| swizzle3_test3.test | RUN | 0.118754 | 0.253056 | 0.299595 | 0.001235 | 0.001609 | 0.001516 |
| swizzle3_test4.test | RUN | 0.123554 | 0.251938 | 0.306548 | 0.001448 | 0.001724 | 0.001298 |
| swizzle3_test.test | RUN | 0.321175 | 0.671439 | 0.851267 | 0.001460 | 0.002020 | 0.001611 |
| swizzle4_test2.test | RUN | 0.195700 | 0.358891 | 0.488948 | 0.001668 | 0.001744 | 0.001467 |
| swizzle4_test3.test | RUN | 0.197240 | 0.363142 | 0.470113 | 0.001660 | 0.002120 | 0.001356 |
| swizzle4_test4.test | RUN | 0.200252 | 0.367908 | 0.479919 | 0.001468 | 0.001546 | 0.001565 |
| swizzle4_test.test | RUN | 0.330105 | 0.746480 | 0.888890 | 0.001364 | 0.001624 | 0.001533 |
| deduce_scalar_test.test | COMPILE | 0.018132 | 0.037315 | 0.048236 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.130824 | 0.279882 | 0.320466 | 0.001479 | 0.001514 | 0.001446 |
| deduce_scalar_mv_test.test | RUN | 0.156187 | 0.329084 | 0.383738 | 0.001461 | 0.001488 | 0.001548 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013962 | 0.023784 | 0.040342 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.015863 | 0.033151 | 0.045398 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015902 | 0.033938 | 0.047646 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.016937 | 0.032460 | 0.045101 | — | — | — |
| interop_test.test | RUN | 0.136661 | 0.406575 | 0.551768 | 0.000584 | 0.000810 | 0.001591 |
| transform_test.test | RUN | 0.305120 | 0.559547 | 0.686289 | 0.001200 | 0.001219 | 0.001071 |
| projection_test.test | RUN | 0.214548 | 0.458415 | 0.520323 | 0.001241 | 0.001345 | 0.001170 |
| scalar_traits_test.test | COMPILE | 0.017060 | 0.034852 | 0.049360 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.960× | 0.965×, 0.955× | 0.984× |
| clang | 0.952× | 0.952×, 0.952× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000914s | 0.000909s | 0.000901s | byte equality observed |
| access_q_test.test | 10 | 0.000929s | 0.000891s | 0.000897s | byte equality observed |
| access_v_test.test | 10 | 0.000910s | 0.000907s | 0.000920s | byte equality observed |
| assign_test.test | 10 | 0.000901s | 0.000896s | 0.000932s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000918s | 0.000913s | 0.000922s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000907s | 0.000907s | 0.000910s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000894s | 0.000905s | 0.000917s | byte equality observed |
| col_mat_test.test | 10 | 0.000912s | 0.000888s | 0.000896s | byte equality observed |
| col_test.test | 10 | 0.000913s | 0.000906s | 0.000909s | byte equality observed |
| conjugate_test.test | 10 | 0.000906s | 0.000902s | 0.000930s | byte equality observed |
| convert_to_test.test | 10 | 0.000923s | 0.000911s | 0.000921s | byte equality observed |
| cross_test.test | 10 | 0.000906s | 0.000896s | 0.000926s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000936s | 0.000891s | 0.000938s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000932s | 0.000880s | 0.000912s | byte equality observed |
| del_col_test.test | 10 | 0.000911s | 0.000895s | 0.000919s | byte equality observed |
| del_row_col_test.test | 10 | 0.000913s | 0.000887s | 0.000935s | byte equality observed |
| del_row_test.test | 10 | 0.000917s | 0.000889s | 0.000914s | byte equality observed |
| determinant_test.test | 10 | 0.000924s | 0.000899s | 0.000929s | byte equality observed |
| diag_mat_test.test | 10 | 0.000897s | 0.000889s | 0.000935s | byte equality observed |
| diag_test.test | 10 | 0.000902s | 0.000885s | 0.000926s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000893s | 0.000902s | 0.000927s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000898s | 0.000907s | 0.000917s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000915s | 0.000896s | 0.000899s | byte equality observed |
| div_ms_test.test | 10 | 0.000900s | 0.000892s | 0.000916s | byte equality observed |
| div_qs_test.test | 10 | 0.000900s | 0.000902s | 0.000918s | byte equality observed |
| div_vs_test.test | 10 | 0.000908s | 0.000894s | 0.000905s | byte equality observed |
| dot_qq_test.test | 10 | 0.000896s | 0.000901s | 0.000898s | byte equality observed |
| dot_vv_test.test | 10 | 0.000904s | 0.000905s | 0.000897s | byte equality observed |
| eq_mm_test.test | 10 | 0.000923s | 0.000896s | 0.000888s | byte equality observed |
| eq_qq_test.test | 10 | 0.000909s | 0.000892s | 0.000899s | byte equality observed |
| eq_vv_test.test | 10 | 0.000902s | 0.000915s | 0.000911s | byte equality observed |
| identity_mat_test.test | 10 | 0.000926s | 0.000889s | 0.000897s | byte equality observed |
| identity_quat_test.test | 10 | 0.000930s | 0.000918s | 0.000903s | byte equality observed |
| interop_test.test | 10 | 0.000434s | 0.000432s | 0.000887s | byte equality observed |
| inverse_m_test.test | 10 | 0.000956s | 0.000943s | 0.000961s | byte equality observed |
| inverse_q_test.test | 10 | 0.000916s | 0.000918s | 0.000903s | byte equality observed |
| mag_q_test.test | 10 | 0.000901s | 0.000900s | 0.000895s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000900s | 0.000897s | 0.000901s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000905s | 0.000901s | 0.000911s | byte equality observed |
| mag_v_test.test | 10 | 0.000919s | 0.000897s | 0.000923s | byte equality observed |
| mat_index_test.test | 10 | 0.000918s | 0.000892s | 0.000916s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000914s | 0.000932s | 0.000927s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000898s | 0.000895s | 0.000889s | byte equality observed |
| math_test.test | 10 | 0.001365s | 0.001289s | 0.001206s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000898s | 0.000888s | 0.000930s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000903s | 0.000880s | 0.000927s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000911s | 0.000895s | 0.000906s | byte equality observed |
| minus_m_test.test | 10 | 0.000903s | 0.000907s | 0.000919s | byte equality observed |
| minus_mm_test.test | 10 | 0.000903s | 0.000890s | 0.000943s | byte equality observed |
| minus_q_test.test | 10 | 0.000916s | 0.000899s | 0.000898s | byte equality observed |
| minus_qq_test.test | 10 | 0.000908s | 0.000874s | 0.000913s | byte equality observed |
| minus_v_test.test | 10 | 0.000908s | 0.000903s | 0.000916s | byte equality observed |
| minus_vv_test.test | 10 | 0.000909s | 0.000892s | 0.000932s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000914s | 0.000902s | 0.000916s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000907s | 0.000883s | 0.000906s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000924s | 0.000914s | 0.000938s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000896s | 0.000911s | 0.000928s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000922s | 0.000920s | 0.000935s | byte equality observed |
| mul_mm_test.test | 10 | 0.000898s | 0.000895s | 0.000924s | byte equality observed |
| mul_ms_test.test | 10 | 0.000917s | 0.000898s | 0.000917s | byte equality observed |
| mul_mv_test.test | 10 | 0.000914s | 0.000907s | 0.000947s | byte equality observed |
| mul_qq_test.test | 10 | 0.000918s | 0.000904s | 0.000934s | byte equality observed |
| mul_qs_test.test | 10 | 0.000913s | 0.000893s | 0.000910s | byte equality observed |
| mul_qv_test.test | 10 | 0.000918s | 0.000895s | 0.000911s | byte equality observed |
| mul_sm_test.test | 10 | 0.000926s | 0.000900s | 0.000927s | byte equality observed |
| mul_sv_test.test | 10 | 0.000917s | 0.000886s | 0.000911s | byte equality observed |
| mul_vm_test.test | 10 | 0.000917s | 0.000887s | 0.000926s | byte equality observed |
| mul_vs_test.test | 10 | 0.000910s | 0.000882s | 0.000900s | byte equality observed |
| neg_col_test.test | 10 | 0.000913s | 0.000911s | 0.000916s | byte equality observed |
| neg_row_test.test | 10 | 0.000931s | 0.000891s | 0.000902s | byte equality observed |
| normalize_q_test.test | 10 | 0.000904s | 0.000915s | 0.000902s | byte equality observed |
| normalize_v_test.test | 10 | 0.000911s | 0.000908s | 0.000920s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000905s | 0.000927s | 0.000927s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000907s | 0.000902s | 0.000906s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000904s | 0.000908s | 0.000916s | byte equality observed |
| plus_mm_test.test | 10 | 0.000908s | 0.000905s | 0.000920s | byte equality observed |
| plus_qq_test.test | 10 | 0.000914s | 0.000898s | 0.000903s | byte equality observed |
| plus_vv_test.test | 10 | 0.000901s | 0.000897s | 0.000911s | byte equality observed |
| projection_test.test | 10 | 0.000912s | 0.000912s | 0.000907s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000909s | 0.000904s | 0.000925s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000893s | 0.000906s | 0.000903s | byte equality observed |
| rot_mat_test.test | 1 | 0.025965s | 0.021265s | 0.019800s | byte equality observed |
| rot_quat_test.test | 10 | 0.000877s | 0.000892s | 0.000907s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000900s | 0.000922s | 0.000910s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000909s | 0.000950s | 0.000935s | byte equality observed |
| roty_mat_test.test | 10 | 0.000923s | 0.000932s | 0.000941s | byte equality observed |
| roty_quat_test.test | 10 | 0.000915s | 0.000912s | 0.000948s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000938s | 0.000928s | 0.000951s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000921s | 0.000911s | 0.000951s | byte equality observed |
| row_mat_test.test | 10 | 0.000909s | 0.000913s | 0.000932s | byte equality observed |
| row_test.test | 10 | 0.000907s | 0.000905s | 0.000925s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000904s | 0.000922s | 0.000906s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000919s | 0.000921s | 0.000918s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000888s | 0.000883s | 0.000891s | byte equality observed |
| slerp_test.test | 2 | 0.009806s | 0.008391s | 0.008947s | byte equality observed |
| swap_cols_test.test | 10 | 0.000882s | 0.000880s | 0.000914s | byte equality observed |
| swap_rows_test.test | 10 | 0.000917s | 0.000879s | 0.000940s | byte equality observed |
| swizzle2_test.test | 10 | 0.000900s | 0.000887s | 0.000917s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000891s | 0.000893s | 0.000905s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000886s | 0.000889s | 0.000912s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000912s | 0.000895s | 0.000917s | byte equality observed |
| swizzle3_test.test | 10 | 0.000919s | 0.000892s | 0.000913s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000899s | 0.000900s | 0.000929s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000915s | 0.000885s | 0.000915s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000891s | 0.000906s | 0.000919s | byte equality observed |
| swizzle4_test.test | 10 | 0.000905s | 0.000902s | 0.000922s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000903s | 0.000910s | 0.000933s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000894s | 0.000903s | 0.000911s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000902s | 0.000904s | 0.000934s | byte equality observed |
| to_string_test.test | 10 | 0.000933s | 0.000940s | 0.000943s | byte equality observed |
| transform_test.test | 10 | 0.000907s | 0.000909s | 0.000925s | byte equality observed |
| translation_mat_test.test | 10 | 0.000910s | 0.000908s | 0.000903s | byte equality observed |
| translation_test.test | 10 | 0.000897s | 0.000903s | 0.000924s | byte equality observed |
| transpose_test.test | 10 | 0.000921s | 0.000917s | 0.000924s | byte equality observed |
| vec_index_test.test | 10 | 0.000918s | 0.000900s | 0.000917s | byte equality observed |
| vec_register_test.test | 10 | 0.000920s | 0.000926s | 0.000904s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000901s | 0.000914s | 0.000904s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000911s | 0.000912s | 0.000919s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000901s | 0.000910s | 0.000898s | byte equality observed |
| zero_mat_test.test | 10 | 0.000910s | 0.000901s | 0.000920s | byte equality observed |
| zero_quat_test.test | 10 | 0.000914s | 0.000921s | 0.000924s | byte equality observed |
| zero_vec_test.test | 10 | 0.000917s | 0.000899s | 0.000897s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
