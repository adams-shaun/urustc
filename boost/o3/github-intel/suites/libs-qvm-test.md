# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.192139 | 0.557751 | 0.619134 | 0.001642 | 0.001581 | 0.001659 |
| mat_traits_array_test.test | RUN | 0.155767 | 0.548436 | 0.470507 | 0.001236 | 0.001163 | 0.001287 |
| mat_traits_std_array_test.test | RUN | 0.156062 | 0.417639 | 0.493071 | 0.001337 | 0.001340 | 0.001188 |
| vec_traits_array_test.test | RUN | 0.134733 | 0.419896 | 0.406034 | 0.001100 | 0.001132 | 0.001052 |
| vec_traits_gnuc_test.test | RUN | 0.253533 | 0.515677 | 0.771140 | 0.001286 | 0.001227 | 0.001073 |
| vec_traits_std_array_test.test | RUN | 0.136099 | 0.324476 | 0.409150 | 0.001386 | 0.001199 | 0.001211 |
| quat_traits_array_test.test | RUN | 0.132019 | 0.451156 | 0.402579 | 0.001204 | 0.001091 | 0.001121 |
| quat_traits_std_array_test.test | RUN | 0.135967 | 0.331984 | 0.401849 | 0.001069 | 0.001236 | 0.001185 |
| access_m_test.test | RUN | 0.217657 | 0.790270 | 0.894711 | 0.001560 | 0.001413 | 0.001232 |
| access_m_fail1.test | COMPILE_FAIL | 0.019983 | 0.033425 | 0.059526 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020053 | 0.034068 | 0.061742 | — | — | — |
| access_q_test.test | RUN | 0.178341 | 0.410184 | 0.549285 | 0.001291 | 0.001348 | 0.001316 |
| access_q_fail.test | COMPILE_FAIL | 0.016393 | 0.027255 | 0.050545 | — | — | — |
| access_v_test.test | RUN | 0.178814 | 0.421236 | 0.545457 | 0.001263 | 0.001092 | 0.001202 |
| access_v_fail1.test | COMPILE_FAIL | 0.013930 | 0.025691 | 0.044934 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013057 | 0.025665 | 0.046695 | — | — | — |
| assign_test.test | RUN | 0.271071 | 0.681118 | 0.955786 | 0.001237 | 0.001214 | 0.001228 |
| to_string_test.test | RUN | 0.327603 | 1.134138 | 5.760685 | 0.001321 | 0.001451 | 0.001343 |
| cmp_vv_test.test | RUN | 0.217265 | 0.548146 | 0.648449 | 0.001150 | 0.001395 | 0.001309 |
| cross_test.test | RUN | 0.212553 | 0.498146 | 0.644431 | 0.001273 | 0.001213 | 0.001201 |
| div_eq_vs_test.test | RUN | 0.204326 | 0.462055 | 0.636131 | 0.001438 | 0.001386 | 0.001227 |
| div_vs_test.test | RUN | 0.220894 | 0.576451 | 0.676215 | 0.001124 | 0.001208 | 0.001222 |
| dot_vv_test.test | RUN | 0.209288 | 0.515919 | 0.628087 | 0.001324 | 0.001151 | 0.001404 |
| eq_vv_test.test | RUN | 0.234594 | 0.573248 | 0.714983 | 0.001256 | 0.001234 | 0.001105 |
| mag_v_test.test | RUN | 0.203981 | 0.469189 | 0.615727 | 0.001142 | 0.001172 | 0.001161 |
| mag_sqr_v_test.test | RUN | 0.201010 | 0.469893 | 0.595384 | 0.001294 | 0.001455 | 0.001171 |
| minus_v_test.test | RUN | 0.217689 | 0.541090 | 0.660348 | 0.001151 | 0.001165 | 0.001325 |
| minus_eq_vv_test.test | RUN | 0.211717 | 0.524794 | 0.631384 | 0.001256 | 0.001290 | 0.001183 |
| minus_vv_test.test | RUN | 0.218156 | 0.563576 | 0.678822 | 0.001286 | 0.001201 | 0.001078 |
| mul_eq_vs_test.test | RUN | 0.202218 | 0.464649 | 0.640915 | 0.001332 | 0.001299 | 0.001260 |
| mul_vs_test.test | RUN | 0.223297 | 0.575011 | 0.665184 | 0.001378 | 0.001357 | 0.001122 |
| mul_sv_test.test | RUN | 0.231473 | 0.573845 | 0.685435 | 0.001365 | 0.001311 | 0.001121 |
| mul_vm_test.test | RUN | 0.311149 | 1.019342 | 1.046940 | 0.001301 | 0.001369 | 0.001466 |
| normalize_v_test.test | RUN | 0.224772 | 0.696398 | 0.654059 | 0.001231 | 0.001411 | 0.001382 |
| plus_eq_vv_test.test | RUN | 0.211269 | 0.537804 | 0.637314 | 0.001284 | 0.001407 | 0.001226 |
| plus_vv_test.test | RUN | 0.227277 | 0.573911 | 0.663539 | 0.001249 | 0.001222 | 0.001332 |
| scalar_cast_v_test.test | RUN | 0.198775 | 0.430686 | 0.574071 | 0.001251 | 0.001240 | 0.001327 |
| vec_index_test.test | RUN | 0.177015 | 0.437828 | 0.533299 | 0.001155 | 0.001391 | 0.001212 |
| vec_register_test.test | RUN | 0.118745 | 0.394319 | 0.386061 | 0.001356 | 0.001195 | 0.001281 |
| cmp_mm_test.test | RUN | 0.366940 | 1.243209 | 1.407833 | 0.001436 | 0.001217 | 0.001256 |
| determinant_test.test | RUN | 0.238434 | 0.647300 | 0.749665 | 0.001408 | 0.001297 | 0.001478 |
| div_eq_ms_test.test | RUN | 0.242033 | 0.589375 | 0.848960 | 0.001392 | 0.001189 | 0.001216 |
| div_ms_test.test | RUN | 0.290409 | 0.944941 | 1.032463 | 0.001338 | 0.001251 | 0.001312 |
| eq_mm_test.test | RUN | 0.349290 | 1.162840 | 1.331045 | 0.001622 | 0.001216 | 0.001253 |
| minus_m_test.test | RUN | 0.281244 | 0.932996 | 1.003271 | 0.001210 | 0.001352 | 0.001213 |
| minus_eq_mm_test.test | RUN | 0.270389 | 0.860260 | 0.935086 | 0.001356 | 0.001189 | 0.001170 |
| minus_mm_test.test | RUN | 0.293929 | 1.090691 | 1.088335 | 0.001293 | 0.001522 | 0.001220 |
| mul_eq_mm_test.test | RUN | 0.247594 | 0.812695 | 0.832808 | 0.001488 | 0.001244 | 0.001210 |
| mul_eq_ms_test.test | RUN | 0.243368 | 0.592148 | 0.843616 | 0.001224 | 0.001411 | 0.001141 |
| mul_mm_test.test | RUN | 0.365304 | 1.778165 | 1.377703 | 0.000998 | 0.001363 | 0.001209 |
| mul_ms_test.test | RUN | 0.288084 | 0.952243 | 1.048326 | 0.001192 | 0.001283 | 0.001317 |
| mul_sm_test.test | RUN | 0.289574 | 0.951436 | 1.060509 | 0.001667 | 0.001098 | 0.001232 |
| mul_mv_test.test | RUN | 0.302377 | 1.017056 | 1.068587 | 0.001303 | 0.001210 | 0.001189 |
| inverse_m_test.test | RUN | 0.398155 | 1.852677 | 1.518984 | 0.001563 | 0.001187 | 0.001348 |
| plus_eq_mm_test.test | RUN | 0.281707 | 0.867232 | 0.937608 | 0.001174 | 0.001274 | 0.001558 |
| plus_mm_test.test | RUN | 0.300342 | 1.087982 | 1.109355 | 0.001215 | 0.001289 | 0.001288 |
| scalar_cast_m_test.test | RUN | 0.233958 | 0.481371 | 0.679668 | 0.001365 | 0.001284 | 0.001552 |
| mat_index_test.test | RUN | 0.188048 | 0.471103 | 0.606373 | 0.001255 | 0.001165 | 0.001406 |
| cmp_qq_test.test | RUN | 0.200449 | 0.441971 | 0.577479 | 0.001276 | 0.001313 | 0.001421 |
| conjugate_test.test | RUN | 0.198875 | 0.451187 | 0.586759 | 0.001462 | 0.001265 | 0.001367 |
| normalize_q_test.test | RUN | 0.193477 | 0.502696 | 0.614109 | 0.001272 | 0.001207 | 0.001289 |
| div_eq_qs_test.test | RUN | 0.197033 | 0.431970 | 0.585826 | 0.001306 | 0.001208 | 0.001332 |
| div_qs_test.test | RUN | 0.209025 | 0.455529 | 0.609909 | 0.001398 | 0.001251 | 0.001445 |
| dot_qq_test.test | RUN | 0.194044 | 0.441337 | 0.595896 | 0.001467 | 0.001315 | 0.001210 |
| eq_qq_test.test | RUN | 0.192227 | 0.459934 | 0.610019 | 0.001276 | 0.001367 | 0.001397 |
| inverse_q_test.test | RUN | 0.241440 | 0.608065 | 0.759139 | 0.001314 | 0.001418 | 0.001308 |
| mag_q_test.test | RUN | 0.205530 | 0.445487 | 0.591471 | 0.001260 | 0.001205 | 0.001265 |
| mag_sqr_q_test.test | RUN | 0.196801 | 0.446935 | 0.577820 | 0.001341 | 0.001423 | 0.001204 |
| minus_q_test.test | RUN | 0.196860 | 0.458289 | 0.599620 | 0.001086 | 0.001329 | 0.001414 |
| minus_eq_qq_test.test | RUN | 0.199702 | 0.455730 | 0.586982 | 0.001254 | 0.001444 | 0.001315 |
| minus_qq_test.test | RUN | 0.198047 | 0.454294 | 0.599647 | 0.001386 | 0.001158 | 0.001129 |
| mul_eq_qs_test.test | RUN | 0.198572 | 0.431001 | 0.579929 | 0.001278 | 0.001191 | 0.001251 |
| mul_qs_test.test | RUN | 0.202704 | 0.454933 | 0.606968 | 0.001111 | 0.001226 | 0.001210 |
| mul_qv_test.test | RUN | 0.244123 | 0.618531 | 0.764788 | 0.001447 | 0.001319 | 0.001297 |
| mul_qq_test.test | RUN | 0.239413 | 0.618388 | 0.758973 | 0.001369 | 0.001171 | 0.001320 |
| mul_eq_qq_test.test | RUN | 0.232308 | 0.623223 | 0.737068 | 0.001217 | 0.001367 | 0.001355 |
| plus_eq_qq_test.test | RUN | 0.197209 | 0.445809 | 0.593886 | 0.001249 | 0.001270 | 0.001427 |
| plus_qq_test.test | RUN | 0.204886 | 0.454447 | 0.591607 | 0.001269 | 0.001293 | 0.001233 |
| scalar_cast_q_test.test | RUN | 0.195767 | 0.424110 | 0.582269 | 0.001315 | 0.001316 | 0.001345 |
| slerp_test.test | RUN | 0.221424 | 0.869494 | 0.694894 | 0.014934 | 0.012472 | 0.013739 |
| convert_to_test.test | RUN | 0.293571 | 0.799137 | 1.130091 | 0.001580 | 0.001211 | 0.001298 |
| rot_mat_test.test | RUN | 0.472369 | 3.653449 | 3.452749 | 0.031449 | 0.028804 | 0.033654 |
| rot_quat_test.test | RUN | 0.248375 | 0.733311 | 0.760953 | 0.001382 | 0.001460 | 0.001287 |
| rotx_mat_test.test | RUN | 0.268365 | 0.957383 | 1.001821 | 0.001464 | 0.001254 | 0.001500 |
| rotx_quat_test.test | RUN | 0.235473 | 0.626413 | 0.718705 | 0.001306 | 0.001401 | 0.001238 |
| roty_mat_test.test | RUN | 0.263333 | 0.970017 | 0.999350 | 0.001396 | 0.001217 | 0.001308 |
| roty_quat_test.test | RUN | 0.249420 | 0.622989 | 0.714613 | 0.000965 | 0.001444 | 0.001433 |
| rotz_mat_test.test | RUN | 0.270318 | 1.073724 | 1.006152 | 0.001394 | 0.001165 | 0.001374 |
| rotz_quat_test.test | RUN | 0.234082 | 0.619908 | 0.724964 | 0.001285 | 0.001456 | 0.001338 |
| zero_vec_test.test | RUN | 0.207866 | 0.540695 | 0.622737 | 0.001429 | 0.001304 | 0.001332 |
| zero_mat_test.test | RUN | 0.245606 | 0.888612 | 0.863442 | 0.001276 | 0.001128 | 0.001428 |
| zero_quat_test.test | RUN | 0.189839 | 0.453226 | 0.580817 | 0.001249 | 0.001496 | 0.001236 |
| identity_mat_test.test | RUN | 0.230298 | 0.643829 | 0.747791 | 0.001262 | 0.001473 | 0.001470 |
| identity_quat_test.test | RUN | 0.201518 | 0.438151 | 0.594141 | 0.001509 | 0.001419 | 0.001251 |
| col_test.test | RUN | 0.378043 | 1.379014 | 1.671257 | 0.001271 | 0.001313 | 0.001256 |
| col_mat_test.test | RUN | 0.248444 | 0.616036 | 0.796627 | 0.001497 | 0.001290 | 0.001350 |
| neg_col_test.test | RUN | 0.281971 | 0.870207 | 1.014527 | 0.001255 | 0.001151 | 0.001374 |
| neg_row_test.test | RUN | 0.295809 | 0.890575 | 1.022325 | 0.001420 | 0.001209 | 0.001281 |
| del_col_test.test | RUN | 0.296083 | 0.979974 | 1.072711 | 0.001228 | 0.001303 | 0.001233 |
| del_row_test.test | RUN | 0.303093 | 0.942786 | 1.048369 | 0.001256 | 0.001290 | 0.001321 |
| del_row_col_test.test | RUN | 0.416135 | 1.800727 | 1.964134 | 0.001290 | 0.001343 | 0.001186 |
| swap_cols_test.test | RUN | 0.514855 | 2.390345 | 2.350131 | 0.001524 | 0.001414 | 0.001297 |
| swap_rows_test.test | RUN | 0.536306 | 2.519850 | 2.335268 | 0.001262 | 0.001144 | 0.001115 |
| diag_test.test | RUN | 0.253573 | 0.643340 | 0.883889 | 0.001252 | 0.001395 | 0.001128 |
| diag_mat_test.test | RUN | 0.261048 | 0.636057 | 0.816440 | 0.001314 | 0.001308 | 0.001133 |
| row_test.test | RUN | 0.386302 | 1.379530 | 1.642245 | 0.001338 | 0.001353 | 0.001397 |
| row_mat_test.test | RUN | 0.256317 | 0.600749 | 0.764296 | 0.001278 | 0.001278 | 0.001062 |
| transpose_test.test | RUN | 0.300997 | 0.930812 | 1.039160 | 0.001345 | 0.001392 | 0.001224 |
| translation_test.test | RUN | 0.239026 | 0.580900 | 0.786133 | 0.001300 | 0.001239 | 0.001168 |
| translation_mat_test.test | RUN | 0.260393 | 0.594728 | 0.851685 | 0.001196 | 0.001202 | 0.001174 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.088341 | 0.170770 | 0.239889 | — | — | — |
| swizzle2_test2.test | RUN | 0.107667 | 0.262700 | 0.325295 | 0.001330 | 0.001394 | 0.001213 |
| swizzle2_test3.test | RUN | 0.108508 | 0.257005 | 0.320370 | 0.001103 | 0.001200 | 0.001246 |
| swizzle2_test4.test | RUN | 0.108765 | 0.250773 | 0.319839 | 0.001254 | 0.001234 | 0.001160 |
| swizzle2_test.test | RUN | 0.340419 | 0.704950 | 1.015228 | 0.001204 | 0.001144 | 0.001304 |
| swizzle3_test2.test | RUN | 0.121542 | 0.271626 | 0.354500 | 0.001205 | 0.001332 | 0.001390 |
| swizzle3_test3.test | RUN | 0.120263 | 0.266699 | 0.357845 | 0.001298 | 0.001056 | 0.001303 |
| swizzle3_test4.test | RUN | 0.124710 | 0.273861 | 0.355148 | 0.001183 | 0.001221 | 0.001185 |
| swizzle3_test.test | RUN | 0.322709 | 0.710795 | 1.053069 | 0.001286 | 0.001320 | 0.001379 |
| swizzle4_test2.test | RUN | 0.198411 | 0.388807 | 0.592220 | 0.001491 | 0.001237 | 0.001335 |
| swizzle4_test3.test | RUN | 0.189602 | 0.398777 | 0.585509 | 0.001278 | 0.001228 | 0.001255 |
| swizzle4_test4.test | RUN | 0.196201 | 0.391650 | 0.574885 | 0.001399 | 0.001275 | 0.001409 |
| swizzle4_test.test | RUN | 0.350906 | 0.792646 | 1.104089 | 0.001184 | 0.001360 | 0.001364 |
| deduce_scalar_test.test | COMPILE | 0.018379 | 0.037332 | 0.055848 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.131620 | 0.307397 | 0.379958 | 0.001256 | 0.001282 | 0.001332 |
| deduce_scalar_mv_test.test | RUN | 0.164740 | 0.354155 | 0.483614 | 0.001314 | 0.001183 | 0.001570 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014164 | 0.025966 | 0.045694 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.015657 | 0.034136 | 0.053284 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015745 | 0.032765 | 0.050325 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.016751 | 0.032727 | 0.050408 | — | — | — |
| interop_test.test | RUN | 0.155769 | 0.434570 | 0.606293 | 0.000437 | 0.000541 | 0.000976 |
| transform_test.test | RUN | 0.309181 | 0.629668 | 0.952596 | 0.000999 | 0.000901 | 0.001003 |
| projection_test.test | RUN | 0.205692 | 0.475934 | 0.650262 | 0.000993 | 0.000974 | 0.000965 |
| scalar_traits_test.test | COMPILE | 0.016484 | 0.034158 | 0.055043 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.982× | 0.995×, 0.969× | 1.005× |
| clang | 1.014× | 1.003×, 1.026× | 1.027× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000828s | 0.000789s | 0.000835s | byte equality observed |
| access_q_test.test | 10 | 0.000816s | 0.000792s | 0.000827s | byte equality observed |
| access_v_test.test | 10 | 0.000825s | 0.000792s | 0.000814s | byte equality observed |
| assign_test.test | 10 | 0.000830s | 0.000812s | 0.000837s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000840s | 0.000832s | 0.000848s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000832s | 0.000820s | 0.000843s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000839s | 0.000812s | 0.000822s | byte equality observed |
| col_mat_test.test | 10 | 0.000821s | 0.000844s | 0.000835s | byte equality observed |
| col_test.test | 10 | 0.000828s | 0.000825s | 0.000791s | byte equality observed |
| conjugate_test.test | 10 | 0.000815s | 0.000824s | 0.000801s | byte equality observed |
| convert_to_test.test | 10 | 0.000823s | 0.000830s | 0.000818s | byte equality observed |
| cross_test.test | 10 | 0.000825s | 0.000838s | 0.000827s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000825s | 0.000821s | 0.000834s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000842s | 0.000816s | 0.000814s | byte equality observed |
| del_col_test.test | 10 | 0.000838s | 0.000829s | 0.000820s | byte equality observed |
| del_row_col_test.test | 10 | 0.000833s | 0.000841s | 0.000821s | byte equality observed |
| del_row_test.test | 10 | 0.000831s | 0.000815s | 0.000836s | byte equality observed |
| determinant_test.test | 10 | 0.000846s | 0.000846s | 0.000844s | byte equality observed |
| diag_mat_test.test | 10 | 0.000824s | 0.000853s | 0.000810s | byte equality observed |
| diag_test.test | 10 | 0.000825s | 0.000857s | 0.000811s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000832s | 0.000850s | 0.000825s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000815s | 0.000824s | 0.000809s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000830s | 0.000852s | 0.000830s | byte equality observed |
| div_ms_test.test | 10 | 0.000831s | 0.000853s | 0.000824s | byte equality observed |
| div_qs_test.test | 10 | 0.000846s | 0.000828s | 0.000819s | byte equality observed |
| div_vs_test.test | 10 | 0.000826s | 0.000871s | 0.000843s | byte equality observed |
| dot_qq_test.test | 10 | 0.000819s | 0.000823s | 0.000808s | byte equality observed |
| dot_vv_test.test | 10 | 0.000828s | 0.000851s | 0.000824s | byte equality observed |
| eq_mm_test.test | 10 | 0.000835s | 0.000831s | 0.000807s | byte equality observed |
| eq_qq_test.test | 10 | 0.000833s | 0.000862s | 0.000815s | byte equality observed |
| eq_vv_test.test | 10 | 0.000824s | 0.000870s | 0.000797s | byte equality observed |
| identity_mat_test.test | 10 | 0.000815s | 0.000830s | 0.000799s | byte equality observed |
| identity_quat_test.test | 10 | 0.000826s | 0.000838s | 0.000826s | byte equality observed |
| interop_test.test | 10 | 0.000379s | 0.000361s | 0.000803s | byte equality observed |
| inverse_m_test.test | 10 | 0.000861s | 0.000860s | 0.000841s | byte equality observed |
| inverse_q_test.test | 10 | 0.000832s | 0.000822s | 0.000797s | byte equality observed |
| mag_q_test.test | 10 | 0.000818s | 0.000837s | 0.000788s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000816s | 0.000830s | 0.000795s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000811s | 0.000822s | 0.000800s | byte equality observed |
| mag_v_test.test | 10 | 0.000830s | 0.000812s | 0.000800s | byte equality observed |
| mat_index_test.test | 10 | 0.000819s | 0.000825s | 0.000812s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000818s | 0.000829s | 0.000813s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000826s | 0.000802s | 0.000814s | byte equality observed |
| math_test.test | 10 | 0.001255s | 0.001203s | 0.001063s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000840s | 0.000811s | 0.000829s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000820s | 0.000822s | 0.000804s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000836s | 0.000824s | 0.000805s | byte equality observed |
| minus_m_test.test | 10 | 0.000821s | 0.000810s | 0.000815s | byte equality observed |
| minus_mm_test.test | 10 | 0.000833s | 0.000807s | 0.000807s | byte equality observed |
| minus_q_test.test | 10 | 0.000850s | 0.000823s | 0.000795s | byte equality observed |
| minus_qq_test.test | 10 | 0.000839s | 0.000805s | 0.000811s | byte equality observed |
| minus_v_test.test | 10 | 0.000841s | 0.000793s | 0.000789s | byte equality observed |
| minus_vv_test.test | 10 | 0.000813s | 0.000790s | 0.000804s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000820s | 0.000834s | 0.000813s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000817s | 0.000830s | 0.000821s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000830s | 0.000812s | 0.000852s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000790s | 0.000798s | 0.000805s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000828s | 0.000812s | 0.000837s | byte equality observed |
| mul_mm_test.test | 10 | 0.000833s | 0.000815s | 0.000826s | byte equality observed |
| mul_ms_test.test | 10 | 0.000832s | 0.000815s | 0.000820s | byte equality observed |
| mul_mv_test.test | 10 | 0.000826s | 0.000801s | 0.000827s | byte equality observed |
| mul_qq_test.test | 10 | 0.000843s | 0.000847s | 0.000823s | byte equality observed |
| mul_qs_test.test | 10 | 0.000806s | 0.000840s | 0.000808s | byte equality observed |
| mul_qv_test.test | 10 | 0.000839s | 0.000834s | 0.000845s | byte equality observed |
| mul_sm_test.test | 10 | 0.000826s | 0.000815s | 0.000820s | byte equality observed |
| mul_sv_test.test | 10 | 0.000811s | 0.000810s | 0.000809s | byte equality observed |
| mul_vm_test.test | 10 | 0.000822s | 0.000816s | 0.000826s | byte equality observed |
| mul_vs_test.test | 10 | 0.000819s | 0.000821s | 0.000847s | byte equality observed |
| neg_col_test.test | 10 | 0.000818s | 0.000825s | 0.000816s | byte equality observed |
| neg_row_test.test | 10 | 0.000836s | 0.000829s | 0.000816s | byte equality observed |
| normalize_q_test.test | 10 | 0.000814s | 0.000846s | 0.000833s | byte equality observed |
| normalize_v_test.test | 10 | 0.000826s | 0.000831s | 0.000831s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000816s | 0.000840s | 0.000832s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000825s | 0.000835s | 0.000806s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000826s | 0.000839s | 0.000821s | byte equality observed |
| plus_mm_test.test | 10 | 0.000836s | 0.000828s | 0.000811s | byte equality observed |
| plus_qq_test.test | 10 | 0.000813s | 0.000834s | 0.000829s | byte equality observed |
| plus_vv_test.test | 10 | 0.000818s | 0.000839s | 0.000818s | byte equality observed |
| projection_test.test | 10 | 0.000833s | 0.000837s | 0.000808s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000812s | 0.000834s | 0.000795s | byte equality observed |
| quat_traits_std_array_test.test | 8 | 0.000805s | 0.000817s | 0.000802s | byte equality observed |
| rot_mat_test.test | 1 | 0.022756s | 0.023059s | 0.027112s | byte equality observed |
| rot_quat_test.test | 10 | 0.000796s | 0.000783s | 0.000765s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000810s | 0.000817s | 0.000789s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000832s | 0.000825s | 0.000817s | byte equality observed |
| roty_mat_test.test | 10 | 0.000836s | 0.000828s | 0.000841s | byte equality observed |
| roty_quat_test.test | 10 | 0.000834s | 0.000800s | 0.000837s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000830s | 0.000836s | 0.000834s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000820s | 0.000830s | 0.000821s | byte equality observed |
| row_mat_test.test | 10 | 0.000819s | 0.000824s | 0.000799s | byte equality observed |
| row_test.test | 10 | 0.000817s | 0.000831s | 0.000807s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000818s | 0.000826s | 0.000789s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000817s | 0.000820s | 0.000787s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000785s | 0.000772s | 0.000784s | byte equality observed |
| slerp_test.test | 2 | 0.011386s | 0.009720s | 0.009800s | byte equality observed |
| swap_cols_test.test | 10 | 0.000767s | 0.000776s | 0.000757s | byte equality observed |
| swap_rows_test.test | 10 | 0.000827s | 0.000805s | 0.000778s | byte equality observed |
| swizzle2_test.test | 10 | 0.000838s | 0.000820s | 0.000811s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000846s | 0.000824s | 0.000789s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000833s | 0.000780s | 0.000824s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000839s | 0.000797s | 0.000813s | byte equality observed |
| swizzle3_test.test | 10 | 0.000840s | 0.000817s | 0.000781s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000816s | 0.000798s | 0.000827s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000816s | 0.000808s | 0.000821s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000828s | 0.000815s | 0.000810s | byte equality observed |
| swizzle4_test.test | 10 | 0.000837s | 0.000817s | 0.000816s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000817s | 0.000838s | 0.000815s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000830s | 0.000827s | 0.000805s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000820s | 0.000826s | 0.000817s | byte equality observed |
| to_string_test.test | 10 | 0.000872s | 0.000838s | 0.000839s | byte equality observed |
| transform_test.test | 10 | 0.000849s | 0.000821s | 0.000815s | byte equality observed |
| translation_mat_test.test | 10 | 0.000816s | 0.000815s | 0.000815s | byte equality observed |
| translation_test.test | 10 | 0.000832s | 0.000815s | 0.000831s | byte equality observed |
| transpose_test.test | 10 | 0.000797s | 0.000828s | 0.000810s | byte equality observed |
| vec_index_test.test | 10 | 0.000807s | 0.000792s | 0.000815s | byte equality observed |
| vec_register_test.test | 10 | 0.000823s | 0.000799s | 0.000863s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000844s | 0.000832s | 0.000826s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000824s | 0.000856s | 0.000815s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000832s | 0.000834s | 0.000816s | byte equality observed |
| zero_mat_test.test | 10 | 0.000824s | 0.000834s | 0.000840s | byte equality observed |
| zero_quat_test.test | 10 | 0.000827s | 0.000804s | 0.000824s | byte equality observed |
| zero_vec_test.test | 10 | 0.000830s | 0.000834s | 0.000790s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
