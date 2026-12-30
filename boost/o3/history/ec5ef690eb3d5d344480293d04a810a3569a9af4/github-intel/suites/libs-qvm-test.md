# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.292017 | 0.813233 | 0.915461 | 0.002056 | 0.002096 | 0.001840 |
| mat_traits_array_test.test | RUN | 0.229087 | 0.827780 | 0.716150 | 0.001551 | 0.001393 | 0.001176 |
| mat_traits_std_array_test.test | RUN | 0.237702 | 0.640284 | 0.716709 | 0.001443 | 0.001334 | 0.001263 |
| vec_traits_array_test.test | RUN | 0.201998 | 0.631492 | 0.602615 | 0.001363 | 0.001412 | 0.001390 |
| vec_traits_gnuc_test.test | RUN | 0.370132 | 0.786815 | 1.224640 | 0.001641 | 0.001452 | 0.001551 |
| vec_traits_std_array_test.test | RUN | 0.199391 | 0.489496 | 0.597767 | 0.001636 | 0.001498 | 0.001242 |
| quat_traits_array_test.test | RUN | 0.196082 | 0.670480 | 0.593715 | 0.001381 | 0.001407 | 0.001308 |
| quat_traits_std_array_test.test | RUN | 0.195566 | 0.499645 | 0.601106 | 0.001357 | 0.001473 | 0.001318 |
| access_m_test.test | RUN | 0.313463 | 1.251152 | 1.397206 | 0.001436 | 0.001490 | 0.001411 |
| access_m_fail1.test | COMPILE_FAIL | 0.031101 | 0.052169 | 0.089963 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.031020 | 0.051242 | 0.090104 | — | — | — |
| access_q_test.test | RUN | 0.255789 | 0.605174 | 0.790845 | 0.001463 | 0.001525 | 0.001428 |
| access_q_fail.test | COMPILE_FAIL | 0.023482 | 0.040712 | 0.070876 | — | — | — |
| access_v_test.test | RUN | 0.257927 | 0.638273 | 0.799854 | 0.001369 | 0.001442 | 0.001402 |
| access_v_fail1.test | COMPILE_FAIL | 0.020946 | 0.036865 | 0.063819 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.020504 | 0.037400 | 0.062861 | — | — | — |
| assign_test.test | RUN | 0.388692 | 1.026129 | 1.402989 | 0.001643 | 0.001673 | 0.001417 |
| to_string_test.test | RUN | 0.495999 | 1.809087 | 8.261758 | 0.001477 | 0.001496 | 0.001451 |
| cmp_vv_test.test | RUN | 0.323800 | 0.807786 | 0.977365 | 0.001552 | 0.003282 | 0.001492 |
| cross_test.test | RUN | 0.312971 | 0.812151 | 0.970459 | 0.001528 | 0.002646 | 0.001462 |
| div_eq_vs_test.test | RUN | 0.300264 | 0.831399 | 0.939580 | 0.001898 | 0.001493 | 0.001394 |
| div_vs_test.test | RUN | 0.318617 | 0.936446 | 1.006731 | 0.001393 | 0.001586 | 0.001427 |
| dot_vv_test.test | RUN | 0.301947 | 0.799389 | 0.923767 | 0.001456 | 0.001549 | 0.001426 |
| eq_vv_test.test | RUN | 0.331940 | 0.843986 | 1.032365 | 0.001479 | 0.001448 | 0.001440 |
| mag_v_test.test | RUN | 0.294606 | 0.702278 | 0.884008 | 0.001505 | 0.001540 | 0.001403 |
| mag_sqr_v_test.test | RUN | 0.293618 | 0.702890 | 0.907341 | 0.001455 | 0.001505 | 0.001347 |
| minus_v_test.test | RUN | 0.307278 | 0.795956 | 0.976024 | 0.001497 | 0.001551 | 0.001340 |
| minus_eq_vv_test.test | RUN | 0.305032 | 0.788720 | 0.955507 | 0.001485 | 0.001557 | 0.001496 |
| minus_vv_test.test | RUN | 0.313928 | 0.853781 | 0.986409 | 0.001465 | 0.001509 | 0.001272 |
| mul_eq_vs_test.test | RUN | 0.296148 | 0.695747 | 0.925536 | 0.001469 | 0.001428 | 0.001514 |
| mul_vs_test.test | RUN | 0.315833 | 0.837876 | 1.013810 | 0.001410 | 0.001569 | 0.001467 |
| mul_sv_test.test | RUN | 0.323917 | 0.848690 | 1.018690 | 0.001522 | 0.001450 | 0.001406 |
| mul_vm_test.test | RUN | 0.435942 | 1.522265 | 1.509619 | 0.001638 | 0.001544 | 0.001417 |
| normalize_v_test.test | RUN | 0.321807 | 1.042041 | 1.026262 | 0.001454 | 0.001339 | 0.001433 |
| plus_eq_vv_test.test | RUN | 0.301810 | 0.781808 | 0.959249 | 0.001351 | 0.001526 | 0.001257 |
| plus_vv_test.test | RUN | 0.319521 | 0.853607 | 1.009311 | 0.001611 | 0.001536 | 0.001429 |
| scalar_cast_v_test.test | RUN | 0.290482 | 0.630569 | 0.880020 | 0.001458 | 0.001542 | 0.001383 |
| vec_index_test.test | RUN | 0.255773 | 0.651634 | 0.760600 | 0.001457 | 0.001491 | 0.001342 |
| vec_register_test.test | RUN | 0.169678 | 0.589668 | 0.568793 | 0.001634 | 0.001495 | 0.001414 |
| cmp_mm_test.test | RUN | 0.513225 | 1.893405 | 2.033951 | 0.001511 | 0.001510 | 0.001373 |
| determinant_test.test | RUN | 0.350423 | 0.966763 | 1.114593 | 0.001582 | 0.001682 | 0.001477 |
| div_eq_ms_test.test | RUN | 0.357639 | 0.877215 | 1.229067 | 0.001540 | 0.001452 | 0.001451 |
| div_ms_test.test | RUN | 0.412227 | 1.410986 | 1.513667 | 0.001513 | 0.001534 | 0.001419 |
| eq_mm_test.test | RUN | 0.487496 | 1.751687 | 1.924886 | 0.001652 | 0.001515 | 0.001473 |
| minus_m_test.test | RUN | 0.418658 | 1.386684 | 1.460701 | 0.001478 | 0.001567 | 0.001450 |
| minus_eq_mm_test.test | RUN | 0.392425 | 1.288635 | 1.366399 | 0.001501 | 0.001530 | 0.001427 |
| minus_mm_test.test | RUN | 0.442797 | 1.662441 | 1.612398 | 0.001606 | 0.001471 | 0.001460 |
| mul_eq_mm_test.test | RUN | 0.367370 | 1.223019 | 1.221225 | 0.001703 | 0.001486 | 0.001376 |
| mul_eq_ms_test.test | RUN | 0.356290 | 0.885741 | 1.248188 | 0.001339 | 0.001517 | 0.001429 |
| mul_mm_test.test | RUN | 0.561059 | 2.717916 | 2.029474 | 0.001493 | 0.001612 | 0.001430 |
| mul_ms_test.test | RUN | 0.424745 | 1.421130 | 1.583774 | 0.001621 | 0.001522 | 0.001418 |
| mul_sm_test.test | RUN | 0.425203 | 1.424483 | 1.557711 | 0.001646 | 0.001431 | 0.001406 |
| mul_mv_test.test | RUN | 0.432471 | 1.535188 | 1.598603 | 0.001626 | 0.001740 | 0.001398 |
| inverse_m_test.test | RUN | 0.570669 | 2.765340 | 2.189859 | 0.001645 | 0.001489 | 0.001304 |
| plus_eq_mm_test.test | RUN | 0.400167 | 1.285619 | 1.349669 | 0.001644 | 0.001500 | 0.001456 |
| plus_mm_test.test | RUN | 0.435898 | 1.663205 | 1.605066 | 0.001409 | 0.001508 | 0.001419 |
| scalar_cast_m_test.test | RUN | 0.332128 | 0.742622 | 1.033105 | 0.001350 | 0.001398 | 0.001413 |
| mat_index_test.test | RUN | 0.265570 | 0.701923 | 0.879044 | 0.001626 | 0.001369 | 0.001428 |
| cmp_qq_test.test | RUN | 0.283211 | 0.666200 | 0.841736 | 0.001594 | 0.001500 | 0.001498 |
| conjugate_test.test | RUN | 0.290637 | 0.675046 | 0.884762 | 0.001547 | 0.001602 | 0.001408 |
| normalize_q_test.test | RUN | 0.296838 | 0.745756 | 0.901225 | 0.001429 | 0.001379 | 0.001406 |
| div_eq_qs_test.test | RUN | 0.287495 | 0.636210 | 0.864670 | 0.001563 | 0.001396 | 0.001380 |
| div_qs_test.test | RUN | 0.293893 | 0.679982 | 0.870389 | 0.001630 | 0.001420 | 0.001333 |
| dot_qq_test.test | RUN | 0.298304 | 0.648450 | 0.884224 | 0.001408 | 0.001480 | 0.001482 |
| eq_qq_test.test | RUN | 0.293804 | 0.685821 | 0.879765 | 0.001442 | 0.001512 | 0.001391 |
| inverse_q_test.test | RUN | 0.353839 | 0.893995 | 1.114714 | 0.001539 | 0.001517 | 0.001270 |
| mag_q_test.test | RUN | 0.283389 | 0.668649 | 0.854433 | 0.001673 | 0.001492 | 0.001439 |
| mag_sqr_q_test.test | RUN | 0.285347 | 0.662642 | 0.868392 | 0.001442 | 0.001502 | 0.001409 |
| minus_q_test.test | RUN | 0.282119 | 0.671995 | 0.862606 | 0.001399 | 0.001536 | 0.001352 |
| minus_eq_qq_test.test | RUN | 0.285628 | 0.668858 | 0.872763 | 0.001478 | 0.001475 | 0.001363 |
| minus_qq_test.test | RUN | 0.287702 | 0.690255 | 0.864961 | 0.001642 | 0.001444 | 0.001498 |
| mul_eq_qs_test.test | RUN | 0.281487 | 0.628107 | 0.865300 | 0.001423 | 0.001515 | 0.001415 |
| mul_qs_test.test | RUN | 0.282963 | 0.666274 | 0.868913 | 0.001462 | 0.001507 | 0.001280 |
| mul_qv_test.test | RUN | 0.353527 | 0.920744 | 1.137148 | 0.001508 | 0.001470 | 0.001461 |
| mul_qq_test.test | RUN | 0.345856 | 0.938457 | 1.087407 | 0.001606 | 0.001480 | 0.001021 |
| mul_eq_qq_test.test | RUN | 0.345916 | 0.926870 | 1.087790 | 0.001473 | 0.001465 | 0.001475 |
| plus_eq_qq_test.test | RUN | 0.283958 | 0.676286 | 0.861936 | 0.001556 | 0.001528 | 0.001356 |
| plus_qq_test.test | RUN | 0.285519 | 0.681441 | 0.875055 | 0.001496 | 0.001414 | 0.001388 |
| scalar_cast_q_test.test | RUN | 0.284264 | 0.643611 | 0.860541 | 0.001507 | 0.001429 | 0.001395 |
| slerp_test.test | RUN | 0.307083 | 1.290896 | 1.025976 | 0.023596 | 0.020906 | 0.021462 |
| convert_to_test.test | RUN | 0.433736 | 1.198594 | 1.589956 | 0.001602 | 0.001339 | 0.001418 |
| rot_mat_test.test | RUN | 0.673748 | 5.503380 | 5.064138 | 0.051639 | 0.049850 | 0.053490 |
| rot_quat_test.test | RUN | 0.356852 | 1.106405 | 1.139526 | 0.001593 | 0.001566 | 0.001550 |
| rotx_mat_test.test | RUN | 0.383465 | 1.445615 | 1.493098 | 0.001446 | 0.001528 | 0.001462 |
| rotx_quat_test.test | RUN | 0.350249 | 0.932964 | 1.071727 | 0.001482 | 0.001480 | 0.001437 |
| roty_mat_test.test | RUN | 0.391124 | 1.456397 | 1.466888 | 0.001654 | 0.001611 | 0.001479 |
| roty_quat_test.test | RUN | 0.349924 | 0.935030 | 1.064656 | 0.001646 | 0.001550 | 0.001507 |
| rotz_mat_test.test | RUN | 0.395217 | 1.644120 | 1.581886 | 0.001532 | 0.001543 | 0.001475 |
| rotz_quat_test.test | RUN | 0.345173 | 0.927523 | 1.037206 | 0.001401 | 0.001430 | 0.001428 |
| zero_vec_test.test | RUN | 0.296400 | 0.803904 | 0.912902 | 0.001813 | 0.001469 | 0.001294 |
| zero_mat_test.test | RUN | 0.365682 | 1.333420 | 1.294257 | 0.001666 | 0.001347 | 0.001241 |
| zero_quat_test.test | RUN | 0.283867 | 0.662332 | 0.826540 | 0.001437 | 0.001482 | 0.001409 |
| identity_mat_test.test | RUN | 0.339145 | 1.000765 | 1.124551 | 0.001452 | 0.001360 | 0.001397 |
| identity_quat_test.test | RUN | 0.283485 | 0.637951 | 0.855751 | 0.001596 | 0.001544 | 0.001372 |
| col_test.test | RUN | 0.560754 | 2.101109 | 2.456614 | 0.001584 | 0.001480 | 0.001438 |
| col_mat_test.test | RUN | 0.367667 | 0.915124 | 1.145079 | 0.001464 | 0.001492 | 0.001400 |
| neg_col_test.test | RUN | 0.411517 | 1.299187 | 1.481157 | 0.001494 | 0.001505 | 0.001443 |
| neg_row_test.test | RUN | 0.422937 | 1.341305 | 1.505231 | 0.001583 | 0.001738 | 0.001303 |
| del_col_test.test | RUN | 0.432186 | 1.445456 | 1.521007 | 0.001556 | 0.001536 | 0.001431 |
| del_row_test.test | RUN | 0.428476 | 1.420898 | 1.547808 | 0.001583 | 0.001524 | 0.001491 |
| del_row_col_test.test | RUN | 0.598808 | 2.759973 | 2.905247 | 0.001598 | 0.001494 | 0.001452 |
| swap_cols_test.test | RUN | 0.740007 | 3.747665 | 3.520836 | 0.001691 | 0.001569 | 0.001400 |
| swap_rows_test.test | RUN | 0.782026 | 3.900057 | 3.516436 | 0.001610 | 0.001618 | 0.001390 |
| diag_test.test | RUN | 0.368796 | 0.960973 | 1.310409 | 0.001481 | 0.001466 | 0.001358 |
| diag_mat_test.test | RUN | 0.378397 | 0.961878 | 1.190983 | 0.001678 | 0.001532 | 0.001428 |
| row_test.test | RUN | 0.555008 | 2.083080 | 2.433927 | 0.001550 | 0.001457 | 0.001438 |
| row_mat_test.test | RUN | 0.366701 | 0.904962 | 1.157280 | 0.001538 | 0.001336 | 0.001446 |
| transpose_test.test | RUN | 0.426210 | 1.385369 | 1.524716 | 0.001384 | 0.001365 | 0.001457 |
| translation_test.test | RUN | 0.333089 | 0.873524 | 1.145406 | 0.001495 | 0.001435 | 0.001334 |
| translation_mat_test.test | RUN | 0.377248 | 0.903921 | 1.252487 | 0.001519 | 0.001582 | 0.001432 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.128463 | 0.259261 | 0.357827 | — | — | — |
| swizzle2_test2.test | RUN | 0.153911 | 0.377946 | 0.470096 | 0.001500 | 0.001568 | 0.001380 |
| swizzle2_test3.test | RUN | 0.153191 | 0.372644 | 0.476338 | 0.001380 | 0.001493 | 0.001438 |
| swizzle2_test4.test | RUN | 0.152554 | 0.378041 | 0.453645 | 0.001362 | 0.001476 | 0.001424 |
| swizzle2_test.test | RUN | 0.493183 | 1.070648 | 1.562587 | 0.001513 | 0.001520 | 0.001436 |
| swizzle3_test2.test | RUN | 0.175363 | 0.400870 | 0.531040 | 0.001453 | 0.001535 | 0.001392 |
| swizzle3_test3.test | RUN | 0.173254 | 0.408310 | 0.521587 | 0.001454 | 0.001430 | 0.001545 |
| swizzle3_test4.test | RUN | 0.172626 | 0.405604 | 0.524089 | 0.001393 | 0.001443 | 0.001387 |
| swizzle3_test.test | RUN | 0.494428 | 1.087341 | 1.573860 | 0.001468 | 0.001362 | 0.001433 |
| swizzle4_test2.test | RUN | 0.298799 | 0.595787 | 0.905070 | 0.001305 | 0.001447 | 0.001356 |
| swizzle4_test3.test | RUN | 0.291211 | 0.602525 | 0.900535 | 0.001504 | 0.001426 | 0.001377 |
| swizzle4_test4.test | RUN | 0.289080 | 0.607963 | 0.906022 | 0.001474 | 0.001415 | 0.001453 |
| swizzle4_test.test | RUN | 0.494011 | 1.206821 | 1.659043 | 0.001574 | 0.001440 | 0.001377 |
| deduce_scalar_test.test | COMPILE | 0.024902 | 0.056149 | 0.079381 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.187537 | 0.446914 | 0.566562 | 0.001395 | 0.001385 | 0.001528 |
| deduce_scalar_mv_test.test | RUN | 0.225737 | 0.506404 | 0.686481 | 0.001499 | 0.001468 | 0.001381 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.020265 | 0.035168 | 0.058419 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.021929 | 0.048270 | 0.067836 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.021354 | 0.047081 | 0.065468 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.022663 | 0.047758 | 0.066753 | — | — | — |
| interop_test.test | RUN | 0.239423 | 0.651312 | 0.987277 | 0.000767 | 0.000505 | 0.001408 |
| transform_test.test | RUN | 0.403755 | 0.952248 | 1.300747 | 0.001084 | 0.001038 | 0.000969 |
| projection_test.test | RUN | 0.290223 | 0.711240 | 0.904521 | 0.001157 | 0.001024 | 0.000997 |
| scalar_traits_test.test | COMPILE | 0.023962 | 0.047818 | 0.070045 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973× | 0.974×, 0.972× | 0.997× |
| clang | 0.996× | 0.997×, 0.994× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000939s | 0.000957s | 0.000938s | byte equality observed |
| access_q_test.test | 10 | 0.000951s | 0.000974s | 0.000938s | byte equality observed |
| access_v_test.test | 10 | 0.000977s | 0.000927s | 0.000957s | byte equality observed |
| assign_test.test | 10 | 0.000946s | 0.000965s | 0.000986s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000962s | 0.000943s | 0.000963s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000946s | 0.000955s | 0.000939s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000961s | 0.000942s | 0.000939s | byte equality observed |
| col_mat_test.test | 10 | 0.000962s | 0.000924s | 0.001011s | byte equality observed |
| col_test.test | 10 | 0.000975s | 0.000972s | 0.001001s | byte equality observed |
| conjugate_test.test | 10 | 0.000964s | 0.000941s | 0.000958s | byte equality observed |
| convert_to_test.test | 10 | 0.000952s | 0.000972s | 0.000965s | byte equality observed |
| cross_test.test | 10 | 0.000939s | 0.000929s | 0.000955s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000963s | 0.000925s | 0.000949s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000972s | 0.000974s | 0.000980s | byte equality observed |
| del_col_test.test | 10 | 0.000947s | 0.000998s | 0.000981s | byte equality observed |
| del_row_col_test.test | 10 | 0.000951s | 0.000938s | 0.000987s | byte equality observed |
| del_row_test.test | 10 | 0.000967s | 0.000916s | 0.000958s | byte equality observed |
| determinant_test.test | 10 | 0.000960s | 0.000972s | 0.000992s | byte equality observed |
| diag_mat_test.test | 10 | 0.000939s | 0.000924s | 0.000947s | byte equality observed |
| diag_test.test | 10 | 0.000942s | 0.000937s | 0.000988s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000947s | 0.000940s | 0.000950s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000948s | 0.000958s | 0.000958s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000922s | 0.000937s | 0.000941s | byte equality observed |
| div_ms_test.test | 10 | 0.000950s | 0.000936s | 0.000951s | byte equality observed |
| div_qs_test.test | 10 | 0.000971s | 0.000958s | 0.000968s | byte equality observed |
| div_vs_test.test | 10 | 0.000970s | 0.000940s | 0.000941s | byte equality observed |
| dot_qq_test.test | 10 | 0.000968s | 0.000963s | 0.000952s | byte equality observed |
| dot_vv_test.test | 10 | 0.000946s | 0.000948s | 0.000970s | byte equality observed |
| eq_mm_test.test | 10 | 0.000973s | 0.000951s | 0.000968s | byte equality observed |
| eq_qq_test.test | 10 | 0.000942s | 0.000958s | 0.000907s | byte equality observed |
| eq_vv_test.test | 10 | 0.000943s | 0.000953s | 0.000983s | byte equality observed |
| identity_mat_test.test | 10 | 0.000962s | 0.000986s | 0.000976s | byte equality observed |
| identity_quat_test.test | 10 | 0.000964s | 0.000994s | 0.000939s | byte equality observed |
| interop_test.test | 10 | 0.000421s | 0.000452s | 0.000956s | byte equality observed |
| inverse_m_test.test | 10 | 0.000980s | 0.001029s | 0.000983s | byte equality observed |
| inverse_q_test.test | 10 | 0.000952s | 0.000964s | 0.000945s | byte equality observed |
| mag_q_test.test | 10 | 0.000976s | 0.000944s | 0.000954s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000960s | 0.000945s | 0.001016s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000941s | 0.000937s | 0.000960s | byte equality observed |
| mag_v_test.test | 10 | 0.000935s | 0.000963s | 0.000948s | byte equality observed |
| mat_index_test.test | 10 | 0.000965s | 0.000932s | 0.000964s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000990s | 0.000984s | 0.000929s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000933s | 0.000919s | 0.000940s | byte equality observed |
| math_test.test | 10 | 0.001441s | 0.001429s | 0.001256s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000944s | 0.000947s | 0.001013s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000973s | 0.000963s | 0.000947s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000949s | 0.000976s | 0.000998s | byte equality observed |
| minus_m_test.test | 10 | 0.000969s | 0.000965s | 0.000929s | byte equality observed |
| minus_mm_test.test | 10 | 0.000960s | 0.000963s | 0.000923s | byte equality observed |
| minus_q_test.test | 10 | 0.000955s | 0.000968s | 0.000942s | byte equality observed |
| minus_qq_test.test | 10 | 0.000954s | 0.000934s | 0.000930s | byte equality observed |
| minus_v_test.test | 10 | 0.000966s | 0.000940s | 0.000936s | byte equality observed |
| minus_vv_test.test | 10 | 0.000950s | 0.000987s | 0.000918s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000935s | 0.000960s | 0.000926s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000953s | 0.000964s | 0.000972s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000968s | 0.000977s | 0.000918s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000946s | 0.000970s | 0.000948s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000933s | 0.000976s | 0.000937s | byte equality observed |
| mul_mm_test.test | 10 | 0.000967s | 0.000979s | 0.000951s | byte equality observed |
| mul_ms_test.test | 10 | 0.000980s | 0.000956s | 0.000952s | byte equality observed |
| mul_mv_test.test | 10 | 0.000931s | 0.000975s | 0.000967s | byte equality observed |
| mul_qq_test.test | 10 | 0.000923s | 0.000952s | 0.000968s | byte equality observed |
| mul_qs_test.test | 10 | 0.000970s | 0.000971s | 0.000936s | byte equality observed |
| mul_qv_test.test | 10 | 0.000981s | 0.000976s | 0.000938s | byte equality observed |
| mul_sm_test.test | 10 | 0.000953s | 0.000988s | 0.000980s | byte equality observed |
| mul_sv_test.test | 10 | 0.000944s | 0.000951s | 0.000951s | byte equality observed |
| mul_vm_test.test | 10 | 0.000984s | 0.000938s | 0.000973s | byte equality observed |
| mul_vs_test.test | 10 | 0.000930s | 0.000988s | 0.000939s | byte equality observed |
| neg_col_test.test | 10 | 0.000942s | 0.000946s | 0.000976s | byte equality observed |
| neg_row_test.test | 10 | 0.000952s | 0.000961s | 0.000917s | byte equality observed |
| normalize_q_test.test | 10 | 0.000934s | 0.000977s | 0.000946s | byte equality observed |
| normalize_v_test.test | 10 | 0.000955s | 0.000921s | 0.000958s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000961s | 0.000956s | 0.000944s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000943s | 0.000934s | 0.000968s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000969s | 0.000961s | 0.000985s | byte equality observed |
| plus_mm_test.test | 10 | 0.000960s | 0.000998s | 0.000953s | byte equality observed |
| plus_qq_test.test | 10 | 0.000970s | 0.000969s | 0.000936s | byte equality observed |
| plus_vv_test.test | 10 | 0.000959s | 0.000957s | 0.000977s | byte equality observed |
| projection_test.test | 10 | 0.000954s | 0.000981s | 0.000978s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000970s | 0.000985s | 0.000948s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000924s | 0.000902s | 0.000880s | byte equality observed |
| rot_mat_test.test | 1 | 0.033720s | 0.028606s | 0.034246s | byte equality observed |
| rot_quat_test.test | 10 | 0.000877s | 0.000894s | 0.000898s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000872s | 0.000923s | 0.000903s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000923s | 0.000922s | 0.000980s | byte equality observed |
| roty_mat_test.test | 10 | 0.000959s | 0.000936s | 0.000965s | byte equality observed |
| roty_quat_test.test | 10 | 0.000985s | 0.000955s | 0.001007s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000944s | 0.001021s | 0.001006s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000965s | 0.000934s | 0.000996s | byte equality observed |
| row_mat_test.test | 10 | 0.000982s | 0.000960s | 0.000939s | byte equality observed |
| row_test.test | 10 | 0.000961s | 0.001008s | 0.000937s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000977s | 0.000941s | 0.000991s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000978s | 0.000981s | 0.000972s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000944s | 0.000989s | 0.000985s | byte equality observed |
| slerp_test.test | 2 | 0.016398s | 0.014426s | 0.014877s | byte equality observed |
| swap_cols_test.test | 10 | 0.000879s | 0.000885s | 0.000888s | byte equality observed |
| swap_rows_test.test | 10 | 0.000883s | 0.000872s | 0.000899s | byte equality observed |
| swizzle2_test.test | 10 | 0.000913s | 0.000921s | 0.000972s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000962s | 0.000974s | 0.000973s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000921s | 0.000953s | 0.000936s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000969s | 0.000965s | 0.000992s | byte equality observed |
| swizzle3_test.test | 10 | 0.000964s | 0.000978s | 0.000979s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000934s | 0.000931s | 0.000946s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000928s | 0.000966s | 0.000975s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000953s | 0.000957s | 0.000989s | byte equality observed |
| swizzle4_test.test | 10 | 0.000937s | 0.000916s | 0.000954s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000973s | 0.000989s | 0.000951s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000964s | 0.000961s | 0.000984s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000943s | 0.000958s | 0.000983s | byte equality observed |
| to_string_test.test | 10 | 0.000979s | 0.000983s | 0.001000s | byte equality observed |
| transform_test.test | 10 | 0.000952s | 0.000940s | 0.000953s | byte equality observed |
| translation_mat_test.test | 10 | 0.000931s | 0.000934s | 0.000956s | byte equality observed |
| translation_test.test | 10 | 0.000955s | 0.000928s | 0.001003s | byte equality observed |
| transpose_test.test | 10 | 0.000944s | 0.001002s | 0.000983s | byte equality observed |
| vec_index_test.test | 10 | 0.000939s | 0.000935s | 0.000973s | byte equality observed |
| vec_register_test.test | 10 | 0.000936s | 0.000950s | 0.000952s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000932s | 0.000966s | 0.000989s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001000s | 0.000945s | 0.000964s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000946s | 0.000975s | 0.000930s | byte equality observed |
| zero_mat_test.test | 9 | 0.000940s | 0.000946s | 0.000962s | byte equality observed |
| zero_quat_test.test | 10 | 0.000989s | 0.000935s | 0.000982s | byte equality observed |
| zero_vec_test.test | 10 | 0.000921s | 0.000987s | 0.000951s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
