# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.185027 | 0.558788 | 0.604429 | 0.001552 | 0.001612 | 0.001649 |
| mat_traits_array_test.test | RUN | 0.146800 | 0.553579 | 0.471520 | 0.001418 | 0.001200 | 0.001037 |
| mat_traits_std_array_test.test | RUN | 0.148598 | 0.429498 | 0.452828 | 0.001218 | 0.001266 | 0.001325 |
| vec_traits_array_test.test | RUN | 0.127819 | 0.430365 | 0.395319 | 0.001078 | 0.001220 | 0.001157 |
| vec_traits_gnuc_test.test | RUN | 0.233942 | 0.513570 | 0.753840 | 0.001105 | 0.001377 | 0.001154 |
| vec_traits_std_array_test.test | RUN | 0.127323 | 0.330543 | 0.396328 | 0.001354 | 0.001304 | 0.001225 |
| quat_traits_array_test.test | RUN | 0.125583 | 0.448354 | 0.395072 | 0.001104 | 0.001239 | 0.001092 |
| quat_traits_std_array_test.test | RUN | 0.124731 | 0.335821 | 0.395248 | 0.001049 | 0.001289 | 0.001308 |
| access_m_test.test | RUN | 0.196714 | 0.793467 | 0.910508 | 0.001133 | 0.001139 | 0.001301 |
| access_m_fail1.test | COMPILE_FAIL | 0.019974 | 0.033679 | 0.061005 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.018753 | 0.033191 | 0.057296 | — | — | — |
| access_q_test.test | RUN | 0.170120 | 0.412150 | 0.548661 | 0.001254 | 0.001159 | 0.001312 |
| access_q_fail.test | COMPILE_FAIL | 0.014152 | 0.026867 | 0.049454 | — | — | — |
| access_v_test.test | RUN | 0.170000 | 0.422362 | 0.537733 | 0.001177 | 0.001210 | 0.001381 |
| access_v_fail1.test | COMPILE_FAIL | 0.012704 | 0.023956 | 0.044545 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.012351 | 0.025237 | 0.045351 | — | — | — |
| assign_test.test | RUN | 0.251983 | 0.693443 | 0.973933 | 0.001184 | 0.001302 | 0.001408 |
| to_string_test.test | RUN | 0.310566 | 1.158708 | 5.627588 | 0.001132 | 0.001333 | 0.001367 |
| cmp_vv_test.test | RUN | 0.204453 | 0.546671 | 0.652245 | 0.001173 | 0.001138 | 0.001306 |
| cross_test.test | RUN | 0.199745 | 0.503619 | 0.644049 | 0.001197 | 0.001183 | 0.001199 |
| div_eq_vs_test.test | RUN | 0.188507 | 0.466974 | 0.626630 | 0.000931 | 0.001280 | 0.001432 |
| div_vs_test.test | RUN | 0.207614 | 0.575565 | 0.679239 | 0.001057 | 0.001371 | 0.001220 |
| dot_vv_test.test | RUN | 0.194433 | 0.509304 | 0.628608 | 0.001306 | 0.001292 | 0.001211 |
| eq_vv_test.test | RUN | 0.212283 | 0.583822 | 0.676245 | 0.001087 | 0.001200 | 0.001434 |
| mag_v_test.test | RUN | 0.188397 | 0.481052 | 0.615750 | 0.001153 | 0.000998 | 0.001260 |
| mag_sqr_v_test.test | RUN | 0.187212 | 0.469870 | 0.612533 | 0.001232 | 0.001226 | 0.001251 |
| minus_v_test.test | RUN | 0.197883 | 0.548126 | 0.650352 | 0.001212 | 0.001343 | 0.001161 |
| minus_eq_vv_test.test | RUN | 0.202123 | 0.535118 | 0.611808 | 0.001022 | 0.001234 | 0.001113 |
| minus_vv_test.test | RUN | 0.198350 | 0.580349 | 0.666809 | 0.001154 | 0.001179 | 0.001186 |
| mul_eq_vs_test.test | RUN | 0.189359 | 0.462375 | 0.629211 | 0.001122 | 0.001198 | 0.001393 |
| mul_vs_test.test | RUN | 0.209271 | 0.575772 | 0.651525 | 0.001084 | 0.001350 | 0.001230 |
| mul_sv_test.test | RUN | 0.206330 | 0.576014 | 0.671368 | 0.001059 | 0.001378 | 0.001197 |
| mul_vm_test.test | RUN | 0.283594 | 1.017283 | 1.049702 | 0.001112 | 0.001295 | 0.001327 |
| normalize_v_test.test | RUN | 0.203491 | 0.707959 | 0.634546 | 0.001228 | 0.001220 | 0.001194 |
| plus_eq_vv_test.test | RUN | 0.192740 | 0.529265 | 0.629464 | 0.001177 | 0.001196 | 0.001267 |
| plus_vv_test.test | RUN | 0.203227 | 0.578749 | 0.641866 | 0.001049 | 0.001192 | 0.001189 |
| scalar_cast_v_test.test | RUN | 0.181574 | 0.421308 | 0.573753 | 0.001148 | 0.001215 | 0.001132 |
| vec_index_test.test | RUN | 0.161843 | 0.440205 | 0.522969 | 0.001153 | 0.001293 | 0.001312 |
| vec_register_test.test | RUN | 0.106908 | 0.386697 | 0.371322 | 0.001292 | 0.001207 | 0.001355 |
| cmp_mm_test.test | RUN | 0.345499 | 1.270365 | 1.357242 | 0.001288 | 0.001244 | 0.001077 |
| determinant_test.test | RUN | 0.221663 | 0.643545 | 0.733969 | 0.001430 | 0.001334 | 0.001334 |
| div_eq_ms_test.test | RUN | 0.232550 | 0.584542 | 0.838482 | 0.001228 | 0.001190 | 0.001388 |
| div_ms_test.test | RUN | 0.267411 | 0.950766 | 1.012929 | 0.001153 | 0.001300 | 0.001083 |
| eq_mm_test.test | RUN | 0.322437 | 1.180959 | 1.299832 | 0.001265 | 0.001252 | 0.001197 |
| minus_m_test.test | RUN | 0.264765 | 0.933961 | 0.982172 | 0.001263 | 0.001313 | 0.001393 |
| minus_eq_mm_test.test | RUN | 0.253973 | 0.872997 | 0.900122 | 0.001365 | 0.001302 | 0.001174 |
| minus_mm_test.test | RUN | 0.277179 | 1.106276 | 1.052499 | 0.001090 | 0.001239 | 0.001161 |
| mul_eq_mm_test.test | RUN | 0.226207 | 0.797033 | 0.809206 | 0.001329 | 0.001212 | 0.001292 |
| mul_eq_ms_test.test | RUN | 0.225745 | 0.593809 | 0.818576 | 0.001095 | 0.001146 | 0.001188 |
| mul_mm_test.test | RUN | 0.344845 | 1.819779 | 1.353635 | 0.001033 | 0.001348 | 0.001222 |
| mul_ms_test.test | RUN | 0.274075 | 0.950605 | 1.030377 | 0.001134 | 0.001210 | 0.001374 |
| mul_sm_test.test | RUN | 0.274117 | 0.936653 | 1.029463 | 0.001088 | 0.001238 | 0.001302 |
| mul_mv_test.test | RUN | 0.281474 | 1.012369 | 1.047414 | 0.001178 | 0.001148 | 0.001263 |
| inverse_m_test.test | RUN | 0.373841 | 1.874508 | 1.465604 | 0.001254 | 0.001336 | 0.001224 |
| plus_eq_mm_test.test | RUN | 0.253228 | 0.867341 | 0.909417 | 0.001248 | 0.001193 | 0.001340 |
| plus_mm_test.test | RUN | 0.283838 | 1.107057 | 1.060331 | 0.001153 | 0.001256 | 0.001301 |
| scalar_cast_m_test.test | RUN | 0.207615 | 0.491249 | 0.662260 | 0.001200 | 0.001225 | 0.001311 |
| mat_index_test.test | RUN | 0.175723 | 0.466673 | 0.571504 | 0.001176 | 0.001334 | 0.001314 |
| cmp_qq_test.test | RUN | 0.181931 | 0.431179 | 0.533877 | 0.001256 | 0.001331 | 0.001270 |
| conjugate_test.test | RUN | 0.183944 | 0.452722 | 0.574443 | 0.001152 | 0.001336 | 0.001413 |
| normalize_q_test.test | RUN | 0.192286 | 0.499011 | 0.598045 | 0.001141 | 0.001063 | 0.001323 |
| div_eq_qs_test.test | RUN | 0.185739 | 0.421727 | 0.560150 | 0.001094 | 0.001047 | 0.001340 |
| div_qs_test.test | RUN | 0.182925 | 0.451673 | 0.578716 | 0.001156 | 0.001131 | 0.001262 |
| dot_qq_test.test | RUN | 0.186297 | 0.431490 | 0.579333 | 0.001241 | 0.001250 | 0.001273 |
| eq_qq_test.test | RUN | 0.188902 | 0.456980 | 0.574102 | 0.001139 | 0.001199 | 0.001409 |
| inverse_q_test.test | RUN | 0.231533 | 0.603766 | 0.726889 | 0.001374 | 0.001227 | 0.001290 |
| mag_q_test.test | RUN | 0.185442 | 0.444305 | 0.574385 | 0.001125 | 0.001310 | 0.001227 |
| mag_sqr_q_test.test | RUN | 0.185499 | 0.445479 | 0.574312 | 0.001058 | 0.001201 | 0.001368 |
| minus_q_test.test | RUN | 0.186293 | 0.453821 | 0.560775 | 0.001107 | 0.001237 | 0.001433 |
| minus_eq_qq_test.test | RUN | 0.184713 | 0.445358 | 0.573302 | 0.001167 | 0.001104 | 0.001350 |
| minus_qq_test.test | RUN | 0.183934 | 0.460197 | 0.582410 | 0.001222 | 0.001143 | 0.001163 |
| mul_eq_qs_test.test | RUN | 0.181427 | 0.418355 | 0.555470 | 0.001269 | 0.001324 | 0.001146 |
| mul_qs_test.test | RUN | 0.179414 | 0.451981 | 0.565090 | 0.001176 | 0.001201 | 0.001244 |
| mul_qv_test.test | RUN | 0.227962 | 0.612410 | 0.749380 | 0.001282 | 0.001310 | 0.001177 |
| mul_qq_test.test | RUN | 0.215845 | 0.624529 | 0.731726 | 0.001198 | 0.001106 | 0.001188 |
| mul_eq_qq_test.test | RUN | 0.220347 | 0.621887 | 0.709238 | 0.001208 | 0.001267 | 0.001158 |
| plus_eq_qq_test.test | RUN | 0.180880 | 0.452459 | 0.561459 | 0.001094 | 0.001260 | 0.001201 |
| plus_qq_test.test | RUN | 0.186665 | 0.454459 | 0.579390 | 0.001263 | 0.001092 | 0.001198 |
| scalar_cast_q_test.test | RUN | 0.175211 | 0.430080 | 0.558607 | 0.001137 | 0.001147 | 0.001158 |
| slerp_test.test | RUN | 0.196680 | 0.887607 | 0.685559 | 0.014713 | 0.012735 | 0.013260 |
| convert_to_test.test | RUN | 0.275595 | 0.809902 | 1.071066 | 0.001273 | 0.001157 | 0.001257 |
| rot_mat_test.test | RUN | 0.446070 | 3.690280 | 3.318345 | 0.031031 | 0.033201 | 0.034116 |
| rot_quat_test.test | RUN | 0.230715 | 0.741527 | 0.744524 | 0.001272 | 0.001191 | 0.001331 |
| rotx_mat_test.test | RUN | 0.245939 | 0.974376 | 0.973841 | 0.001244 | 0.001248 | 0.001126 |
| rotx_quat_test.test | RUN | 0.225712 | 0.624756 | 0.696657 | 0.001238 | 0.001235 | 0.001205 |
| roty_mat_test.test | RUN | 0.251686 | 0.948632 | 0.954150 | 0.001299 | 0.001216 | 0.001186 |
| roty_quat_test.test | RUN | 0.227927 | 0.622093 | 0.704880 | 0.001304 | 0.001204 | 0.001207 |
| rotz_mat_test.test | RUN | 0.254512 | 1.118273 | 1.047083 | 0.001165 | 0.001159 | 0.001202 |
| rotz_quat_test.test | RUN | 0.223771 | 0.607225 | 0.669760 | 0.001063 | 0.001192 | 0.001106 |
| zero_vec_test.test | RUN | 0.197116 | 0.536589 | 0.597958 | 0.001260 | 0.001443 | 0.001272 |
| zero_mat_test.test | RUN | 0.236690 | 0.885192 | 0.826347 | 0.001180 | 0.001502 | 0.001435 |
| zero_quat_test.test | RUN | 0.183031 | 0.447247 | 0.564109 | 0.001313 | 0.001196 | 0.001307 |
| identity_mat_test.test | RUN | 0.217940 | 0.676909 | 0.728963 | 0.001180 | 0.001277 | 0.001215 |
| identity_quat_test.test | RUN | 0.186776 | 0.445949 | 0.559896 | 0.001107 | 0.001236 | 0.001166 |
| col_test.test | RUN | 0.359914 | 1.415021 | 1.624870 | 0.001186 | 0.001287 | 0.001263 |
| col_mat_test.test | RUN | 0.238246 | 0.613772 | 0.767853 | 0.001260 | 0.001340 | 0.001347 |
| neg_col_test.test | RUN | 0.265079 | 0.884265 | 0.981884 | 0.001154 | 0.001335 | 0.001186 |
| neg_row_test.test | RUN | 0.277121 | 0.877782 | 0.971442 | 0.001197 | 0.001205 | 0.001166 |
| del_col_test.test | RUN | 0.277869 | 0.981612 | 1.015025 | 0.001238 | 0.001177 | 0.001271 |
| del_row_test.test | RUN | 0.275547 | 0.953630 | 1.021027 | 0.001134 | 0.001270 | 0.001298 |
| del_row_col_test.test | RUN | 0.396021 | 1.780494 | 1.849347 | 0.001299 | 0.001356 | 0.001150 |
| swap_cols_test.test | RUN | 0.485590 | 2.438311 | 2.266087 | 0.001048 | 0.001470 | 0.001226 |
| swap_rows_test.test | RUN | 0.516851 | 2.552031 | 2.311513 | 0.001175 | 0.001310 | 0.001359 |
| diag_test.test | RUN | 0.246451 | 0.654192 | 0.890475 | 0.001285 | 0.001261 | 0.001183 |
| diag_mat_test.test | RUN | 0.247118 | 0.644952 | 0.760109 | 0.001203 | 0.001214 | 0.001268 |
| row_test.test | RUN | 0.361449 | 1.405583 | 1.619490 | 0.001113 | 0.001182 | 0.001180 |
| row_mat_test.test | RUN | 0.237562 | 0.598740 | 0.754168 | 0.001326 | 0.001280 | 0.001165 |
| transpose_test.test | RUN | 0.284207 | 0.954478 | 1.025353 | 0.001160 | 0.001262 | 0.001062 |
| translation_test.test | RUN | 0.222575 | 0.595495 | 0.774067 | 0.001121 | 0.001473 | 0.001344 |
| translation_mat_test.test | RUN | 0.236996 | 0.600804 | 0.833937 | 0.001166 | 0.001067 | 0.001332 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.082677 | 0.169802 | 0.221362 | — | — | — |
| swizzle2_test2.test | RUN | 0.094688 | 0.263132 | 0.314835 | 0.001192 | 0.001259 | 0.001260 |
| swizzle2_test3.test | RUN | 0.098534 | 0.259288 | 0.309827 | 0.001093 | 0.001170 | 0.001327 |
| swizzle2_test4.test | RUN | 0.100022 | 0.257038 | 0.300760 | 0.001034 | 0.001324 | 0.000931 |
| swizzle2_test.test | RUN | 0.313156 | 0.701290 | 0.983917 | 0.001143 | 0.001248 | 0.001210 |
| swizzle3_test2.test | RUN | 0.111976 | 0.278895 | 0.344835 | 0.001228 | 0.001271 | 0.001097 |
| swizzle3_test3.test | RUN | 0.111158 | 0.275628 | 0.347771 | 0.001127 | 0.001134 | 0.001031 |
| swizzle3_test4.test | RUN | 0.112062 | 0.275432 | 0.347132 | 0.001071 | 0.001196 | 0.001110 |
| swizzle3_test.test | RUN | 0.301103 | 0.732748 | 1.009682 | 0.001054 | 0.001213 | 0.001266 |
| swizzle4_test2.test | RUN | 0.183242 | 0.396173 | 0.565980 | 0.001186 | 0.001438 | 0.001146 |
| swizzle4_test3.test | RUN | 0.180393 | 0.398808 | 0.550880 | 0.001201 | 0.001336 | 0.001179 |
| swizzle4_test4.test | RUN | 0.183973 | 0.390356 | 0.536367 | 0.001143 | 0.001233 | 0.001229 |
| swizzle4_test.test | RUN | 0.318764 | 0.785354 | 1.026143 | 0.001195 | 0.001425 | 0.001319 |
| deduce_scalar_test.test | COMPILE | 0.015850 | 0.036212 | 0.054379 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.120532 | 0.308579 | 0.366972 | 0.001186 | 0.001322 | 0.001280 |
| deduce_scalar_mv_test.test | RUN | 0.140193 | 0.337424 | 0.436841 | 0.001148 | 0.001200 | 0.001307 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.012990 | 0.024024 | 0.041430 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.013827 | 0.033613 | 0.049283 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.013690 | 0.032405 | 0.048463 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.013372 | 0.032529 | 0.048135 | — | — | — |
| interop_test.test | RUN | 0.147050 | 0.369182 | 0.580923 | 0.000475 | 0.000415 | 0.001209 |
| transform_test.test | RUN | 0.276572 | 0.646509 | 0.911408 | 0.000886 | 0.000942 | 0.000946 |
| projection_test.test | RUN | 0.187252 | 0.496735 | 0.517139 | 0.000905 | 0.000933 | 0.000942 |
| scalar_traits_test.test | COMPILE | 0.014923 | 0.035326 | 0.049693 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.979×, 0.999× | 1.004× |
| clang | 1.026× | 1.024×, 1.027× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000790s | 0.000793s | 0.000808s | byte equality observed |
| access_q_test.test | 10 | 0.000766s | 0.000803s | 0.000823s | byte equality observed |
| access_v_test.test | 10 | 0.000783s | 0.000797s | 0.000790s | byte equality observed |
| assign_test.test | 10 | 0.000787s | 0.000796s | 0.000808s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000813s | 0.000818s | 0.000773s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000808s | 0.000832s | 0.000780s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000824s | 0.000806s | 0.000784s | byte equality observed |
| col_mat_test.test | 10 | 0.000824s | 0.000778s | 0.000798s | byte equality observed |
| col_test.test | 10 | 0.000832s | 0.000822s | 0.000816s | byte equality observed |
| conjugate_test.test | 10 | 0.000806s | 0.000830s | 0.000793s | byte equality observed |
| convert_to_test.test | 10 | 0.000808s | 0.000762s | 0.000801s | byte equality observed |
| cross_test.test | 10 | 0.000806s | 0.000812s | 0.000814s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000798s | 0.000814s | 0.000788s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000810s | 0.000822s | 0.000821s | byte equality observed |
| del_col_test.test | 10 | 0.000792s | 0.000845s | 0.000817s | byte equality observed |
| del_row_col_test.test | 10 | 0.000798s | 0.000815s | 0.000776s | byte equality observed |
| del_row_test.test | 10 | 0.000794s | 0.000818s | 0.000799s | byte equality observed |
| determinant_test.test | 10 | 0.000828s | 0.000845s | 0.000845s | byte equality observed |
| diag_mat_test.test | 10 | 0.000822s | 0.000802s | 0.000798s | byte equality observed |
| diag_test.test | 10 | 0.000830s | 0.000782s | 0.000799s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000825s | 0.000792s | 0.000787s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000812s | 0.000807s | 0.000778s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000789s | 0.000804s | 0.000817s | byte equality observed |
| div_ms_test.test | 10 | 0.000799s | 0.000832s | 0.000798s | byte equality observed |
| div_qs_test.test | 10 | 0.000802s | 0.000767s | 0.000782s | byte equality observed |
| div_vs_test.test | 10 | 0.000790s | 0.000793s | 0.000811s | byte equality observed |
| dot_qq_test.test | 10 | 0.000810s | 0.000778s | 0.000824s | byte equality observed |
| dot_vv_test.test | 10 | 0.000801s | 0.000780s | 0.000846s | byte equality observed |
| eq_mm_test.test | 10 | 0.000783s | 0.000807s | 0.000824s | byte equality observed |
| eq_qq_test.test | 10 | 0.000795s | 0.000830s | 0.000832s | byte equality observed |
| eq_vv_test.test | 10 | 0.000806s | 0.000845s | 0.000794s | byte equality observed |
| identity_mat_test.test | 10 | 0.000810s | 0.000836s | 0.000782s | byte equality observed |
| identity_quat_test.test | 10 | 0.000812s | 0.000797s | 0.000805s | byte equality observed |
| interop_test.test | 10 | 0.000364s | 0.000369s | 0.000761s | byte equality observed |
| inverse_m_test.test | 10 | 0.000830s | 0.000816s | 0.000849s | byte equality observed |
| inverse_q_test.test | 10 | 0.000798s | 0.000771s | 0.000778s | byte equality observed |
| mag_q_test.test | 10 | 0.000781s | 0.000782s | 0.000801s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000795s | 0.000774s | 0.000799s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000817s | 0.000815s | 0.000805s | byte equality observed |
| mag_v_test.test | 10 | 0.000813s | 0.000828s | 0.000790s | byte equality observed |
| mat_index_test.test | 10 | 0.000822s | 0.000817s | 0.000800s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000814s | 0.000805s | 0.000829s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000788s | 0.000759s | 0.000804s | byte equality observed |
| math_test.test | 10 | 0.001194s | 0.001149s | 0.001056s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000788s | 0.000803s | 0.000799s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000801s | 0.000789s | 0.000820s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000783s | 0.000818s | 0.000825s | byte equality observed |
| minus_m_test.test | 10 | 0.000797s | 0.000775s | 0.000812s | byte equality observed |
| minus_mm_test.test | 10 | 0.000778s | 0.000807s | 0.000843s | byte equality observed |
| minus_q_test.test | 10 | 0.000792s | 0.000808s | 0.000818s | byte equality observed |
| minus_qq_test.test | 10 | 0.000801s | 0.000822s | 0.000805s | byte equality observed |
| minus_v_test.test | 10 | 0.000803s | 0.000782s | 0.000799s | byte equality observed |
| minus_vv_test.test | 10 | 0.000792s | 0.000775s | 0.000805s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000777s | 0.000838s | 0.000796s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000790s | 0.000828s | 0.000813s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000804s | 0.000808s | 0.000798s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000791s | 0.000802s | 0.000779s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000778s | 0.000850s | 0.000814s | byte equality observed |
| mul_mm_test.test | 10 | 0.000799s | 0.000841s | 0.000793s | byte equality observed |
| mul_ms_test.test | 10 | 0.000815s | 0.000840s | 0.000802s | byte equality observed |
| mul_mv_test.test | 10 | 0.000816s | 0.000820s | 0.000795s | byte equality observed |
| mul_qq_test.test | 10 | 0.000818s | 0.000812s | 0.000799s | byte equality observed |
| mul_qs_test.test | 10 | 0.000796s | 0.000792s | 0.000782s | byte equality observed |
| mul_qv_test.test | 10 | 0.000813s | 0.000822s | 0.000799s | byte equality observed |
| mul_sm_test.test | 10 | 0.000832s | 0.000831s | 0.000830s | byte equality observed |
| mul_sv_test.test | 10 | 0.000799s | 0.000794s | 0.000806s | byte equality observed |
| mul_vm_test.test | 10 | 0.000811s | 0.000813s | 0.000804s | byte equality observed |
| mul_vs_test.test | 10 | 0.000787s | 0.000806s | 0.000802s | byte equality observed |
| neg_col_test.test | 10 | 0.000812s | 0.000787s | 0.000794s | byte equality observed |
| neg_row_test.test | 10 | 0.000788s | 0.000819s | 0.000777s | byte equality observed |
| normalize_q_test.test | 10 | 0.000801s | 0.000794s | 0.000788s | byte equality observed |
| normalize_v_test.test | 10 | 0.000819s | 0.000825s | 0.000792s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000771s | 0.000802s | 0.000810s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000810s | 0.000778s | 0.000796s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000804s | 0.000819s | 0.000796s | byte equality observed |
| plus_mm_test.test | 10 | 0.000801s | 0.000824s | 0.000794s | byte equality observed |
| plus_qq_test.test | 10 | 0.000806s | 0.000824s | 0.000808s | byte equality observed |
| plus_vv_test.test | 10 | 0.000815s | 0.000817s | 0.000797s | byte equality observed |
| projection_test.test | 10 | 0.000835s | 0.000814s | 0.000804s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000803s | 0.000818s | 0.000817s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000786s | 0.000755s | 0.000794s | byte equality observed |
| rot_mat_test.test | 1 | 0.022030s | 0.021959s | 0.026556s | byte equality observed |
| rot_quat_test.test | 10 | 0.000752s | 0.000756s | 0.000744s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000754s | 0.000762s | 0.000740s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000787s | 0.000791s | 0.000790s | byte equality observed |
| roty_mat_test.test | 10 | 0.000820s | 0.000824s | 0.000837s | byte equality observed |
| roty_quat_test.test | 10 | 0.000826s | 0.000813s | 0.000837s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000852s | 0.000855s | 0.000847s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000812s | 0.000797s | 0.000846s | byte equality observed |
| row_mat_test.test | 10 | 0.000803s | 0.000800s | 0.000796s | byte equality observed |
| row_test.test | 10 | 0.000808s | 0.000776s | 0.000797s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000813s | 0.000791s | 0.000775s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000822s | 0.000811s | 0.000815s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000782s | 0.000802s | 0.000808s | byte equality observed |
| slerp_test.test | 2 | 0.010930s | 0.009347s | 0.010046s | byte equality observed |
| swap_cols_test.test | 10 | 0.000744s | 0.000750s | 0.000724s | byte equality observed |
| swap_rows_test.test | 10 | 0.000739s | 0.000746s | 0.000731s | byte equality observed |
| swizzle2_test.test | 10 | 0.000799s | 0.000792s | 0.000794s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000782s | 0.000769s | 0.000807s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000797s | 0.000780s | 0.000814s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000790s | 0.000782s | 0.000783s | byte equality observed |
| swizzle3_test.test | 10 | 0.000807s | 0.000798s | 0.000794s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000801s | 0.000822s | 0.000828s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000780s | 0.000814s | 0.000782s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000806s | 0.000828s | 0.000806s | byte equality observed |
| swizzle4_test.test | 10 | 0.000818s | 0.000815s | 0.000787s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000817s | 0.000792s | 0.000785s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000823s | 0.000784s | 0.000785s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000791s | 0.000788s | 0.000806s | byte equality observed |
| to_string_test.test | 10 | 0.000860s | 0.000816s | 0.000848s | byte equality observed |
| transform_test.test | 10 | 0.000794s | 0.000820s | 0.000815s | byte equality observed |
| translation_mat_test.test | 10 | 0.000816s | 0.000811s | 0.000789s | byte equality observed |
| translation_test.test | 10 | 0.000799s | 0.000814s | 0.000796s | byte equality observed |
| transpose_test.test | 10 | 0.000807s | 0.000802s | 0.000787s | byte equality observed |
| vec_index_test.test | 10 | 0.000818s | 0.000800s | 0.000784s | byte equality observed |
| vec_register_test.test | 10 | 0.000792s | 0.000782s | 0.000781s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000807s | 0.000808s | 0.000769s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000803s | 0.000788s | 0.000828s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000800s | 0.000797s | 0.000817s | byte equality observed |
| zero_mat_test.test | 10 | 0.000790s | 0.000796s | 0.000810s | byte equality observed |
| zero_quat_test.test | 10 | 0.000790s | 0.000811s | 0.000833s | byte equality observed |
| zero_vec_test.test | 10 | 0.000775s | 0.000793s | 0.000806s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
