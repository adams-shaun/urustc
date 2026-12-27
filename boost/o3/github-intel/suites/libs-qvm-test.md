# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.215830 | 0.592648 | 0.574916 | 0.001682 | 0.001648 | 0.001407 |
| mat_traits_array_test.test | RUN | 0.169601 | 0.591088 | 0.456154 | 0.001144 | 0.001235 | 0.001065 |
| mat_traits_std_array_test.test | RUN | 0.170189 | 0.449553 | 0.436642 | 0.001165 | 0.001351 | 0.001327 |
| vec_traits_array_test.test | RUN | 0.140516 | 0.459229 | 0.374535 | 0.001075 | 0.001590 | 0.000904 |
| vec_traits_gnuc_test.test | RUN | 0.270867 | 0.539787 | 0.726044 | 0.001286 | 0.001312 | 0.001091 |
| vec_traits_std_array_test.test | RUN | 0.145764 | 0.353723 | 0.381726 | 0.001102 | 0.001330 | 0.001080 |
| quat_traits_array_test.test | RUN | 0.141280 | 0.472421 | 0.371224 | 0.000943 | 0.001165 | 0.000983 |
| quat_traits_std_array_test.test | RUN | 0.142578 | 0.349655 | 0.379614 | 0.001216 | 0.001550 | 0.001126 |
| access_m_test.test | RUN | 0.225735 | 0.828122 | 0.870385 | 0.001560 | 0.001450 | 0.001147 |
| access_m_fail1.test | COMPILE_FAIL | 0.021564 | 0.035222 | 0.057455 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020547 | 0.035103 | 0.055545 | — | — | — |
| access_q_test.test | RUN | 0.191624 | 0.426478 | 0.523651 | 0.001268 | 0.001542 | 0.001153 |
| access_q_fail.test | COMPILE_FAIL | 0.015758 | 0.029186 | 0.046745 | — | — | — |
| access_v_test.test | RUN | 0.188763 | 0.442613 | 0.524652 | 0.001196 | 0.001319 | 0.001033 |
| access_v_fail1.test | COMPILE_FAIL | 0.015043 | 0.025533 | 0.044329 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013911 | 0.026979 | 0.043608 | — | — | — |
| assign_test.test | RUN | 0.282525 | 0.706178 | 0.956648 | 0.001186 | 0.001575 | 0.001124 |
| to_string_test.test | RUN | 0.333090 | 1.105531 | 5.516739 | 0.001295 | 0.001348 | 0.001330 |
| cmp_vv_test.test | RUN | 0.229476 | 0.588119 | 0.629689 | 0.001240 | 0.001289 | 0.001198 |
| cross_test.test | RUN | 0.224482 | 0.525038 | 0.626070 | 0.001152 | 0.001028 | 0.001062 |
| div_eq_vs_test.test | RUN | 0.214496 | 0.455844 | 0.630019 | 0.001412 | 0.001546 | 0.001064 |
| div_vs_test.test | RUN | 0.229949 | 0.580622 | 0.667754 | 0.001451 | 0.001366 | 0.001121 |
| dot_vv_test.test | RUN | 0.221443 | 0.519343 | 0.601232 | 0.001206 | 0.001453 | 0.001095 |
| eq_vv_test.test | RUN | 0.239149 | 0.589812 | 0.684630 | 0.001147 | 0.001252 | 0.001199 |
| mag_v_test.test | RUN | 0.215865 | 0.491824 | 0.554809 | 0.001442 | 0.001442 | 0.001178 |
| mag_sqr_v_test.test | RUN | 0.214067 | 0.481712 | 0.578928 | 0.001261 | 0.001178 | 0.001042 |
| minus_v_test.test | RUN | 0.221950 | 0.563550 | 0.617317 | 0.001345 | 0.001314 | 0.001228 |
| minus_eq_vv_test.test | RUN | 0.226663 | 0.551626 | 0.620511 | 0.001210 | 0.001298 | 0.001136 |
| minus_vv_test.test | RUN | 0.233059 | 0.606656 | 0.664180 | 0.001458 | 0.001298 | 0.001310 |
| mul_eq_vs_test.test | RUN | 0.217020 | 0.487058 | 0.612141 | 0.001317 | 0.001310 | 0.001308 |
| mul_vs_test.test | RUN | 0.230368 | 0.591837 | 0.667405 | 0.001352 | 0.001431 | 0.001225 |
| mul_sv_test.test | RUN | 0.232714 | 0.584699 | 0.678366 | 0.001174 | 0.001317 | 0.001284 |
| mul_vm_test.test | RUN | 0.310700 | 1.052132 | 1.033005 | 0.001052 | 0.001171 | 0.001276 |
| normalize_v_test.test | RUN | 0.229222 | 0.717265 | 0.644112 | 0.001386 | 0.001120 | 0.001266 |
| plus_eq_vv_test.test | RUN | 0.219934 | 0.536590 | 0.637381 | 0.001373 | 0.001291 | 0.001180 |
| plus_vv_test.test | RUN | 0.224129 | 0.590770 | 0.647053 | 0.001075 | 0.001304 | 0.001044 |
| scalar_cast_v_test.test | RUN | 0.209747 | 0.435597 | 0.567521 | 0.001283 | 0.000954 | 0.001048 |
| vec_index_test.test | RUN | 0.197189 | 0.447229 | 0.514672 | 0.001330 | 0.001335 | 0.001166 |
| vec_register_test.test | RUN | 0.119136 | 0.406900 | 0.366089 | 0.001378 | 0.001181 | 0.001226 |
| cmp_mm_test.test | RUN | 0.398985 | 1.285106 | 1.359928 | 0.001351 | 0.001371 | 0.001179 |
| determinant_test.test | RUN | 0.269761 | 0.649811 | 0.731137 | 0.001241 | 0.001382 | 0.001215 |
| div_eq_ms_test.test | RUN | 0.262818 | 0.600915 | 0.840031 | 0.001412 | 0.001336 | 0.001098 |
| div_ms_test.test | RUN | 0.307572 | 0.954895 | 1.019921 | 0.001270 | 0.001157 | 0.001260 |
| eq_mm_test.test | RUN | 0.366945 | 1.094439 | 1.290924 | 0.001580 | 0.001418 | 0.001245 |
| minus_m_test.test | RUN | 0.301632 | 0.809539 | 0.982832 | 0.001269 | 0.001501 | 0.001266 |
| minus_eq_mm_test.test | RUN | 0.291953 | 0.917445 | 0.904056 | 0.001441 | 0.001324 | 0.001036 |
| minus_mm_test.test | RUN | 0.323375 | 1.148416 | 1.055198 | 0.001308 | 0.001556 | 0.001194 |
| mul_eq_mm_test.test | RUN | 0.263325 | 0.864701 | 0.789572 | 0.001326 | 0.001296 | 0.001348 |
| mul_eq_ms_test.test | RUN | 0.268992 | 0.612763 | 0.803669 | 0.001273 | 0.001488 | 0.001325 |
| mul_mm_test.test | RUN | 0.379021 | 1.913595 | 1.318080 | 0.001435 | 0.001343 | 0.001177 |
| mul_ms_test.test | RUN | 0.312282 | 1.040479 | 1.018058 | 0.001418 | 0.001389 | 0.001482 |
| mul_sm_test.test | RUN | 0.309869 | 1.014070 | 1.033526 | 0.001339 | 0.001377 | 0.001276 |
| mul_mv_test.test | RUN | 0.318663 | 1.098689 | 1.044095 | 0.001317 | 0.001284 | 0.001104 |
| inverse_m_test.test | RUN | 0.423198 | 1.890275 | 1.455321 | 0.001288 | 0.001416 | 0.001355 |
| plus_eq_mm_test.test | RUN | 0.283293 | 0.873185 | 0.919454 | 0.001392 | 0.001211 | 0.001165 |
| plus_mm_test.test | RUN | 0.318067 | 1.100225 | 1.042435 | 0.001226 | 0.001387 | 0.001148 |
| scalar_cast_m_test.test | RUN | 0.241337 | 0.497274 | 0.647226 | 0.001181 | 0.001291 | 0.001250 |
| mat_index_test.test | RUN | 0.199470 | 0.486081 | 0.565966 | 0.001356 | 0.001222 | 0.001065 |
| cmp_qq_test.test | RUN | 0.220868 | 0.450536 | 0.543432 | 0.001301 | 0.001202 | 0.001297 |
| conjugate_test.test | RUN | 0.217752 | 0.461546 | 0.547397 | 0.001211 | 0.001358 | 0.001266 |
| normalize_q_test.test | RUN | 0.214657 | 0.512004 | 0.576175 | 0.001084 | 0.001278 | 0.001241 |
| div_eq_qs_test.test | RUN | 0.209934 | 0.433558 | 0.548101 | 0.001245 | 0.001298 | 0.001128 |
| div_qs_test.test | RUN | 0.216044 | 0.472619 | 0.564802 | 0.001237 | 0.001200 | 0.001223 |
| dot_qq_test.test | RUN | 0.210867 | 0.461745 | 0.571243 | 0.001258 | 0.001432 | 0.001102 |
| eq_qq_test.test | RUN | 0.212225 | 0.470052 | 0.568688 | 0.001098 | 0.001430 | 0.001224 |
| inverse_q_test.test | RUN | 0.256629 | 0.614622 | 0.726434 | 0.001244 | 0.001302 | 0.001151 |
| mag_q_test.test | RUN | 0.216497 | 0.452543 | 0.555314 | 0.001340 | 0.001190 | 0.001069 |
| mag_sqr_q_test.test | RUN | 0.212382 | 0.452607 | 0.559628 | 0.001388 | 0.001195 | 0.001298 |
| minus_q_test.test | RUN | 0.220302 | 0.457725 | 0.552790 | 0.001013 | 0.001247 | 0.001132 |
| minus_eq_qq_test.test | RUN | 0.212252 | 0.460979 | 0.560076 | 0.001267 | 0.001268 | 0.001139 |
| minus_qq_test.test | RUN | 0.211844 | 0.464235 | 0.568211 | 0.001462 | 0.001345 | 0.001257 |
| mul_eq_qs_test.test | RUN | 0.213483 | 0.431663 | 0.557152 | 0.001232 | 0.001186 | 0.001253 |
| mul_qs_test.test | RUN | 0.215607 | 0.453641 | 0.572443 | 0.001475 | 0.001309 | 0.001129 |
| mul_qv_test.test | RUN | 0.274469 | 0.646062 | 0.742327 | 0.001323 | 0.001273 | 0.001312 |
| mul_qq_test.test | RUN | 0.276430 | 0.667985 | 0.735962 | 0.001311 | 0.001366 | 0.001283 |
| mul_eq_qq_test.test | RUN | 0.256980 | 0.665724 | 0.739162 | 0.001245 | 0.001257 | 0.001353 |
| plus_eq_qq_test.test | RUN | 0.218078 | 0.494241 | 0.583952 | 0.001302 | 0.001463 | 0.001351 |
| plus_qq_test.test | RUN | 0.224365 | 0.486733 | 0.586501 | 0.001336 | 0.001204 | 0.001350 |
| scalar_cast_q_test.test | RUN | 0.210161 | 0.452585 | 0.582135 | 0.001367 | 0.001229 | 0.001413 |
| slerp_test.test | RUN | 0.230186 | 0.910151 | 0.715564 | 0.015750 | 0.012610 | 0.014058 |
| convert_to_test.test | RUN | 0.318602 | 0.833175 | 1.111902 | 0.001422 | 0.001333 | 0.001394 |
| rot_mat_test.test | RUN | 0.487333 | 3.785214 | 3.422488 | 0.033624 | 0.033926 | 0.034477 |
| rot_quat_test.test | RUN | 0.260249 | 0.747643 | 0.753684 | 0.001266 | 0.001543 | 0.001369 |
| rotx_mat_test.test | RUN | 0.274893 | 0.980356 | 1.023216 | 0.001351 | 0.001340 | 0.001265 |
| rotx_quat_test.test | RUN | 0.258181 | 0.638027 | 0.719110 | 0.001291 | 0.001446 | 0.001249 |
| roty_mat_test.test | RUN | 0.277387 | 1.007650 | 1.018143 | 0.001331 | 0.001373 | 0.001224 |
| roty_quat_test.test | RUN | 0.260867 | 0.645730 | 0.728199 | 0.001500 | 0.001279 | 0.001370 |
| rotz_mat_test.test | RUN | 0.282792 | 1.101204 | 1.001379 | 0.001371 | 0.001306 | 0.001422 |
| rotz_quat_test.test | RUN | 0.253979 | 0.644722 | 0.728340 | 0.001295 | 0.001300 | 0.001401 |
| zero_vec_test.test | RUN | 0.219299 | 0.568986 | 0.626835 | 0.001317 | 0.001204 | 0.001145 |
| zero_mat_test.test | RUN | 0.269457 | 0.940413 | 0.854279 | 0.001174 | 0.001376 | 0.001263 |
| zero_quat_test.test | RUN | 0.212843 | 0.469142 | 0.583267 | 0.001396 | 0.001283 | 0.001290 |
| identity_mat_test.test | RUN | 0.249297 | 0.700777 | 0.752513 | 0.001171 | 0.001396 | 0.001205 |
| identity_quat_test.test | RUN | 0.204447 | 0.469133 | 0.573795 | 0.001474 | 0.001300 | 0.001347 |
| col_test.test | RUN | 0.403029 | 1.485798 | 1.660065 | 0.001233 | 0.001289 | 0.001222 |
| col_mat_test.test | RUN | 0.266339 | 0.665252 | 0.755219 | 0.001288 | 0.001361 | 0.001225 |
| neg_col_test.test | RUN | 0.292993 | 0.929046 | 0.984588 | 0.001373 | 0.001257 | 0.001293 |
| neg_row_test.test | RUN | 0.302468 | 0.934880 | 0.999076 | 0.001388 | 0.001243 | 0.001097 |
| del_col_test.test | RUN | 0.306056 | 1.014295 | 1.031682 | 0.001352 | 0.001473 | 0.001169 |
| del_row_test.test | RUN | 0.310392 | 1.015091 | 1.008660 | 0.001255 | 0.001287 | 0.001209 |
| del_row_col_test.test | RUN | 0.430680 | 1.798297 | 1.897304 | 0.001233 | 0.001298 | 0.001349 |
| swap_cols_test.test | RUN | 0.540363 | 2.522045 | 2.331961 | 0.001372 | 0.001344 | 0.001399 |
| swap_rows_test.test | RUN | 0.569428 | 2.615126 | 2.323816 | 0.001203 | 0.001257 | 0.001221 |
| diag_test.test | RUN | 0.271124 | 0.664542 | 0.872379 | 0.001208 | 0.001304 | 0.001425 |
| diag_mat_test.test | RUN | 0.281645 | 0.682776 | 0.803169 | 0.001290 | 0.001237 | 0.001280 |
| row_test.test | RUN | 0.388601 | 1.469586 | 1.666467 | 0.001215 | 0.001334 | 0.001207 |
| row_mat_test.test | RUN | 0.262630 | 0.626886 | 0.784567 | 0.001325 | 0.001178 | 0.001322 |
| transpose_test.test | RUN | 0.311288 | 0.966573 | 1.061074 | 0.001380 | 0.001268 | 0.001189 |
| translation_test.test | RUN | 0.248737 | 0.545591 | 0.787676 | 0.001319 | 0.001407 | 0.001220 |
| translation_mat_test.test | RUN | 0.271120 | 0.446411 | 0.855859 | 0.001212 | 0.001281 | 0.001351 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.091910 | 0.177143 | 0.234949 | — | — | — |
| swizzle2_test2.test | RUN | 0.111315 | 0.270394 | 0.318098 | 0.001388 | 0.001515 | 0.001212 |
| swizzle2_test3.test | RUN | 0.109441 | 0.270397 | 0.319167 | 0.001296 | 0.001344 | 0.001218 |
| swizzle2_test4.test | RUN | 0.107906 | 0.267650 | 0.323626 | 0.001269 | 0.001220 | 0.001199 |
| swizzle2_test.test | RUN | 0.358560 | 0.736825 | 1.038225 | 0.001279 | 0.001323 | 0.001213 |
| swizzle3_test2.test | RUN | 0.124344 | 0.286764 | 0.364079 | 0.001346 | 0.001378 | 0.001309 |
| swizzle3_test3.test | RUN | 0.124218 | 0.286581 | 0.363989 | 0.001312 | 0.000998 | 0.001210 |
| swizzle3_test4.test | RUN | 0.123803 | 0.281951 | 0.356384 | 0.001178 | 0.001249 | 0.001153 |
| swizzle3_test.test | RUN | 0.358470 | 0.772404 | 1.029616 | 0.001306 | 0.001497 | 0.001174 |
| swizzle4_test2.test | RUN | 0.211293 | 0.420184 | 0.576877 | 0.001305 | 0.001074 | 0.001104 |
| swizzle4_test3.test | RUN | 0.210928 | 0.426013 | 0.583630 | 0.001201 | 0.001385 | 0.001141 |
| swizzle4_test4.test | RUN | 0.216658 | 0.417174 | 0.558693 | 0.001205 | 0.001227 | 0.001103 |
| swizzle4_test.test | RUN | 0.356748 | 0.828308 | 1.038758 | 0.001253 | 0.001351 | 0.001205 |
| deduce_scalar_test.test | COMPILE | 0.017123 | 0.039185 | 0.057009 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.141045 | 0.317037 | 0.367284 | 0.001465 | 0.001378 | 0.001098 |
| deduce_scalar_mv_test.test | RUN | 0.161020 | 0.361442 | 0.464763 | 0.001328 | 0.001354 | 0.001136 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.014434 | 0.026182 | 0.042736 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.015901 | 0.034715 | 0.048716 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015833 | 0.032033 | 0.049428 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.016192 | 0.035478 | 0.051336 | — | — | — |
| interop_test.test | RUN | 0.168517 | 0.452696 | 0.654389 | 0.000549 | 0.000607 | 0.001251 |
| transform_test.test | RUN | 0.304189 | 0.646091 | 0.886955 | 0.000971 | 0.001034 | 0.000897 |
| projection_test.test | RUN | 0.228886 | 0.527678 | 0.533766 | 0.000932 | 0.001011 | 0.000931 |
| scalar_traits_test.test | COMPILE | 0.016729 | 0.035547 | 0.054486 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981×† | 0.956×, 1.005× | 0.975× |
| clang | 1.024× | 1.048×, 1.001× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000794s | 0.000800s | 0.000816s | byte equality observed |
| access_q_test.test | 10 | 0.000796s | 0.000784s | 0.000837s | byte equality observed |
| access_v_test.test | 10 | 0.000806s | 0.000793s | 0.000855s | byte equality observed |
| assign_test.test | 10 | 0.000792s | 0.000801s | 0.000815s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000836s | 0.000797s | 0.000818s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000800s | 0.000782s | 0.000802s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000808s | 0.000780s | 0.000796s | byte equality observed |
| col_mat_test.test | 10 | 0.000793s | 0.000769s | 0.000809s | byte equality observed |
| col_test.test | 10 | 0.000817s | 0.000770s | 0.000799s | byte equality observed |
| conjugate_test.test | 10 | 0.000820s | 0.000779s | 0.000785s | byte equality observed |
| convert_to_test.test | 10 | 0.000812s | 0.000794s | 0.000789s | byte equality observed |
| cross_test.test | 10 | 0.000790s | 0.000795s | 0.000815s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000815s | 0.000769s | 0.000802s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000814s | 0.000778s | 0.000805s | byte equality observed |
| del_col_test.test | 10 | 0.000802s | 0.000795s | 0.000801s | byte equality observed |
| del_row_col_test.test | 10 | 0.000800s | 0.000803s | 0.000794s | byte equality observed |
| del_row_test.test | 10 | 0.000791s | 0.000782s | 0.000795s | byte equality observed |
| determinant_test.test | 10 | 0.000830s | 0.000807s | 0.000817s | byte equality observed |
| diag_mat_test.test | 10 | 0.000798s | 0.000799s | 0.000806s | byte equality observed |
| diag_test.test | 10 | 0.000817s | 0.000778s | 0.000798s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000812s | 0.000785s | 0.000795s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000815s | 0.000793s | 0.000808s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000828s | 0.000774s | 0.000804s | byte equality observed |
| div_ms_test.test | 10 | 0.000801s | 0.000797s | 0.000802s | byte equality observed |
| div_qs_test.test | 10 | 0.000807s | 0.000777s | 0.000809s | byte equality observed |
| div_vs_test.test | 10 | 0.000796s | 0.000786s | 0.000812s | byte equality observed |
| dot_qq_test.test | 10 | 0.000809s | 0.000802s | 0.000805s | byte equality observed |
| dot_vv_test.test | 10 | 0.000793s | 0.000779s | 0.000822s | byte equality observed |
| eq_mm_test.test | 10 | 0.000833s | 0.000780s | 0.000812s | byte equality observed |
| eq_qq_test.test | 10 | 0.000799s | 0.000796s | 0.000813s | byte equality observed |
| eq_vv_test.test | 10 | 0.000795s | 0.000783s | 0.000814s | byte equality observed |
| identity_mat_test.test | 10 | 0.000807s | 0.000787s | 0.000816s | byte equality observed |
| identity_quat_test.test | 10 | 0.000796s | 0.000803s | 0.000807s | byte equality observed |
| interop_test.test | 10 | 0.000373s | 0.000368s | 0.000823s | byte equality observed |
| inverse_m_test.test | 10 | 0.000830s | 0.000834s | 0.000846s | byte equality observed |
| inverse_q_test.test | 10 | 0.000809s | 0.000817s | 0.000828s | byte equality observed |
| mag_q_test.test | 10 | 0.000809s | 0.000806s | 0.000801s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000785s | 0.000800s | 0.000802s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000798s | 0.000802s | 0.000803s | byte equality observed |
| mag_v_test.test | 10 | 0.000813s | 0.000791s | 0.000829s | byte equality observed |
| mat_index_test.test | 10 | 0.000805s | 0.000809s | 0.000800s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000812s | 0.000791s | 0.000833s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000792s | 0.000771s | 0.000822s | byte equality observed |
| math_test.test | 10 | 0.001215s | 0.001137s | 0.001112s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000805s | 0.000820s | 0.000818s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000800s | 0.000809s | 0.000817s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000806s | 0.000806s | 0.000818s | byte equality observed |
| minus_m_test.test | 10 | 0.000815s | 0.000800s | 0.000830s | byte equality observed |
| minus_mm_test.test | 10 | 0.000807s | 0.000812s | 0.000830s | byte equality observed |
| minus_q_test.test | 10 | 0.000788s | 0.000804s | 0.000831s | byte equality observed |
| minus_qq_test.test | 10 | 0.000799s | 0.000828s | 0.000803s | byte equality observed |
| minus_v_test.test | 10 | 0.000788s | 0.000813s | 0.000799s | byte equality observed |
| minus_vv_test.test | 10 | 0.000788s | 0.000789s | 0.000793s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000807s | 0.000799s | 0.000811s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000799s | 0.000801s | 0.000798s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000823s | 0.000809s | 0.000825s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000803s | 0.000794s | 0.000796s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000819s | 0.000796s | 0.000809s | byte equality observed |
| mul_mm_test.test | 10 | 0.000831s | 0.000791s | 0.000822s | byte equality observed |
| mul_ms_test.test | 10 | 0.000810s | 0.000808s | 0.000827s | byte equality observed |
| mul_mv_test.test | 10 | 0.000818s | 0.000797s | 0.000835s | byte equality observed |
| mul_qq_test.test | 10 | 0.000809s | 0.000810s | 0.000820s | byte equality observed |
| mul_qs_test.test | 10 | 0.000796s | 0.000793s | 0.000811s | byte equality observed |
| mul_qv_test.test | 10 | 0.000819s | 0.000797s | 0.000840s | byte equality observed |
| mul_sm_test.test | 10 | 0.000817s | 0.000814s | 0.000810s | byte equality observed |
| mul_sv_test.test | 10 | 0.000804s | 0.000798s | 0.000831s | byte equality observed |
| mul_vm_test.test | 10 | 0.000807s | 0.000792s | 0.000812s | byte equality observed |
| mul_vs_test.test | 10 | 0.000812s | 0.000785s | 0.000811s | byte equality observed |
| neg_col_test.test | 10 | 0.000827s | 0.000811s | 0.000815s | byte equality observed |
| neg_row_test.test | 10 | 0.000800s | 0.000781s | 0.000823s | byte equality observed |
| normalize_q_test.test | 10 | 0.000807s | 0.000795s | 0.000834s | byte equality observed |
| normalize_v_test.test | 10 | 0.000793s | 0.000792s | 0.000807s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000817s | 0.000800s | 0.000828s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000814s | 0.000787s | 0.000814s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000780s | 0.000798s | 0.000818s | byte equality observed |
| plus_mm_test.test | 10 | 0.000819s | 0.000824s | 0.000814s | byte equality observed |
| plus_qq_test.test | 10 | 0.000807s | 0.000809s | 0.000820s | byte equality observed |
| plus_vv_test.test | 10 | 0.000812s | 0.000799s | 0.000807s | byte equality observed |
| projection_test.test | 10 | 0.000797s | 0.000790s | 0.000829s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000800s | 0.000788s | 0.000825s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000768s | 0.000779s | 0.000788s | byte equality observed |
| rot_mat_test.test | 1 | 0.022652s | 0.021921s | 0.026184s | byte equality observed |
| rot_quat_test.test | 10 | 0.000769s | 0.000739s | 0.000765s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000819s | 0.000783s | 0.000811s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000815s | 0.000796s | 0.000813s | byte equality observed |
| roty_mat_test.test | 10 | 0.000830s | 0.000785s | 0.000808s | byte equality observed |
| roty_quat_test.test | 10 | 0.000834s | 0.000804s | 0.000801s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000838s | 0.000817s | 0.000793s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000822s | 0.000803s | 0.000802s | byte equality observed |
| row_mat_test.test | 10 | 0.000813s | 0.000786s | 0.000789s | byte equality observed |
| row_test.test | 10 | 0.000807s | 0.000791s | 0.000805s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000799s | 0.000797s | 0.000790s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000796s | 0.000819s | 0.000819s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000764s | 0.000785s | 0.000773s | byte equality observed |
| slerp_test.test | 2 | 0.010678s | 0.009534s | 0.009669s | byte equality observed |
| swap_cols_test.test | 10 | 0.000761s | 0.000777s | 0.000758s | byte equality observed |
| swap_rows_test.test | 10 | 0.000798s | 0.000805s | 0.000810s | byte equality observed |
| swizzle2_test.test | 10 | 0.000779s | 0.000789s | 0.000828s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000788s | 0.000797s | 0.000814s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000787s | 0.000806s | 0.000826s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000788s | 0.000808s | 0.000824s | byte equality observed |
| swizzle3_test.test | 10 | 0.000782s | 0.000808s | 0.000797s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000795s | 0.000791s | 0.000814s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000799s | 0.000790s | 0.000806s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000779s | 0.000778s | 0.000808s | byte equality observed |
| swizzle4_test.test | 10 | 0.000824s | 0.000781s | 0.000808s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000784s | 0.000792s | 0.000799s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000786s | 0.000782s | 0.000815s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000790s | 0.000793s | 0.000806s | byte equality observed |
| to_string_test.test | 10 | 0.000825s | 0.000828s | 0.000849s | byte equality observed |
| transform_test.test | 10 | 0.000805s | 0.000800s | 0.000790s | byte equality observed |
| translation_mat_test.test | 10 | 0.000788s | 0.000788s | 0.000793s | byte equality observed |
| translation_test.test | 10 | 0.000806s | 0.000777s | 0.000810s | byte equality observed |
| transpose_test.test | 10 | 0.000798s | 0.000798s | 0.000796s | byte equality observed |
| vec_index_test.test | 10 | 0.000772s | 0.000792s | 0.000799s | byte equality observed |
| vec_register_test.test | 10 | 0.000784s | 0.000773s | 0.000809s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000786s | 0.000788s | 0.000804s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000796s | 0.000796s | 0.000813s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000792s | 0.000795s | 0.000781s | byte equality observed |
| zero_mat_test.test | 10 | 0.000796s | 0.000782s | 0.000801s | byte equality observed |
| zero_quat_test.test | 10 | 0.000782s | 0.000796s | 0.000786s | byte equality observed |
| zero_vec_test.test | 10 | 0.000809s | 0.000783s | 0.000784s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
