# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.193865 | 0.572188 | 0.591982 | 0.001486 | 0.001661 | 0.001442 |
| mat_traits_array_test.test | RUN | 0.153104 | 0.560873 | 0.444694 | 0.001189 | 0.001308 | 0.001169 |
| mat_traits_std_array_test.test | RUN | 0.151955 | 0.428066 | 0.466781 | 0.001319 | 0.001172 | 0.001240 |
| vec_traits_array_test.test | RUN | 0.132723 | 0.432965 | 0.381589 | 0.001079 | 0.001408 | 0.001052 |
| vec_traits_gnuc_test.test | RUN | 0.243697 | 0.534903 | 0.734021 | 0.001249 | 0.001325 | 0.001074 |
| vec_traits_std_array_test.test | RUN | 0.130956 | 0.339060 | 0.384946 | 0.001185 | 0.001365 | 0.001086 |
| quat_traits_array_test.test | RUN | 0.127902 | 0.464977 | 0.385662 | 0.001062 | 0.001295 | 0.001172 |
| quat_traits_std_array_test.test | RUN | 0.127406 | 0.343050 | 0.380792 | 0.001025 | 0.001230 | 0.001016 |
| access_m_test.test | RUN | 0.210913 | 0.822577 | 0.863894 | 0.001472 | 0.001502 | 0.000831 |
| access_m_fail1.test | COMPILE_FAIL | 0.019881 | 0.035506 | 0.054714 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020360 | 0.033415 | 0.057682 | — | — | — |
| access_q_test.test | RUN | 0.170157 | 0.418051 | 0.514190 | 0.001123 | 0.001335 | 0.001099 |
| access_q_fail.test | COMPILE_FAIL | 0.015304 | 0.028016 | 0.048746 | — | — | — |
| access_v_test.test | RUN | 0.170397 | 0.434179 | 0.500294 | 0.001029 | 0.001402 | 0.001279 |
| access_v_fail1.test | COMPILE_FAIL | 0.013017 | 0.024843 | 0.042039 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.012726 | 0.025934 | 0.043298 | — | — | — |
| assign_test.test | RUN | 0.262622 | 0.697407 | 0.940323 | 0.001185 | 0.001367 | 0.001220 |
| to_string_test.test | RUN | 0.332464 | 1.173960 | 5.513075 | 0.000887 | 0.001536 | 0.001192 |
| cmp_vv_test.test | RUN | 0.216929 | 0.557935 | 0.628200 | 0.001093 | 0.001246 | 0.001254 |
| cross_test.test | RUN | 0.209293 | 0.513596 | 0.624391 | 0.001386 | 0.001504 | 0.001063 |
| div_eq_vs_test.test | RUN | 0.179824 | 0.474098 | 0.607814 | 0.001330 | 0.001315 | 0.001303 |
| div_vs_test.test | RUN | 0.210513 | 0.592430 | 0.655122 | 0.001078 | 0.001416 | 0.001040 |
| dot_vv_test.test | RUN | 0.199134 | 0.521008 | 0.609516 | 0.001171 | 0.001458 | 0.001112 |
| eq_vv_test.test | RUN | 0.217756 | 0.588568 | 0.660005 | 0.001062 | 0.001399 | 0.001253 |
| mag_v_test.test | RUN | 0.195169 | 0.481328 | 0.588810 | 0.001234 | 0.001319 | 0.001202 |
| mag_sqr_v_test.test | RUN | 0.201207 | 0.482007 | 0.579364 | 0.001168 | 0.001386 | 0.001083 |
| minus_v_test.test | RUN | 0.207110 | 0.559148 | 0.632554 | 0.001199 | 0.001288 | 0.001086 |
| minus_eq_vv_test.test | RUN | 0.200515 | 0.531186 | 0.619327 | 0.001082 | 0.001389 | 0.001030 |
| minus_vv_test.test | RUN | 0.211252 | 0.575781 | 0.630729 | 0.001276 | 0.001256 | 0.001055 |
| mul_eq_vs_test.test | RUN | 0.198423 | 0.471280 | 0.611630 | 0.001226 | 0.001371 | 0.001121 |
| mul_vs_test.test | RUN | 0.215342 | 0.590250 | 0.658504 | 0.001199 | 0.001399 | 0.001111 |
| mul_sv_test.test | RUN | 0.214871 | 0.594094 | 0.637511 | 0.001179 | 0.001397 | 0.001197 |
| mul_vm_test.test | RUN | 0.286671 | 1.055095 | 1.014945 | 0.001295 | 0.001280 | 0.001141 |
| normalize_v_test.test | RUN | 0.205868 | 0.724893 | 0.670585 | 0.001152 | 0.001532 | 0.001084 |
| plus_eq_vv_test.test | RUN | 0.198440 | 0.552744 | 0.575013 | 0.001197 | 0.001264 | 0.001257 |
| plus_vv_test.test | RUN | 0.198284 | 0.594701 | 0.659754 | 0.001099 | 0.001349 | 0.000965 |
| scalar_cast_v_test.test | RUN | 0.197688 | 0.439893 | 0.574525 | 0.001188 | 0.001234 | 0.001061 |
| vec_index_test.test | RUN | 0.177303 | 0.449061 | 0.505001 | 0.001123 | 0.001364 | 0.001162 |
| vec_register_test.test | RUN | 0.115980 | 0.404791 | 0.376026 | 0.001348 | 0.000985 | 0.001129 |
| cmp_mm_test.test | RUN | 0.356338 | 1.297492 | 1.339922 | 0.001276 | 0.001253 | 0.001130 |
| determinant_test.test | RUN | 0.232985 | 0.665226 | 0.706901 | 0.001307 | 0.001201 | 0.001141 |
| div_eq_ms_test.test | RUN | 0.235235 | 0.603870 | 0.821261 | 0.001251 | 0.001327 | 0.001250 |
| div_ms_test.test | RUN | 0.277900 | 0.983155 | 0.992107 | 0.001141 | 0.001501 | 0.001256 |
| eq_mm_test.test | RUN | 0.321084 | 1.210703 | 1.284547 | 0.001241 | 0.001381 | 0.001118 |
| minus_m_test.test | RUN | 0.279238 | 0.969402 | 0.956733 | 0.001078 | 0.001418 | 0.001190 |
| minus_eq_mm_test.test | RUN | 0.267570 | 0.891112 | 0.892653 | 0.001169 | 0.001222 | 0.001192 |
| minus_mm_test.test | RUN | 0.292105 | 1.124979 | 1.055363 | 0.001208 | 0.001378 | 0.001162 |
| mul_eq_mm_test.test | RUN | 0.243282 | 0.820718 | 0.796544 | 0.001287 | 0.001288 | 0.001190 |
| mul_eq_ms_test.test | RUN | 0.230984 | 0.612017 | 0.814912 | 0.001171 | 0.001268 | 0.001118 |
| mul_mm_test.test | RUN | 0.366496 | 1.871577 | 1.330136 | 0.001082 | 0.001371 | 0.001208 |
| mul_ms_test.test | RUN | 0.282878 | 0.980277 | 1.013610 | 0.001221 | 0.001332 | 0.001160 |
| mul_sm_test.test | RUN | 0.291014 | 0.967606 | 1.018364 | 0.001309 | 0.001219 | 0.001153 |
| mul_mv_test.test | RUN | 0.290890 | 1.050293 | 1.023447 | 0.001347 | 0.001104 | 0.001070 |
| inverse_m_test.test | RUN | 0.403562 | 1.918101 | 1.456188 | 0.001339 | 0.001522 | 0.001298 |
| plus_eq_mm_test.test | RUN | 0.266051 | 0.895406 | 0.899882 | 0.001182 | 0.001267 | 0.001139 |
| plus_mm_test.test | RUN | 0.290255 | 1.127940 | 1.054871 | 0.001252 | 0.001356 | 0.001119 |
| scalar_cast_m_test.test | RUN | 0.220063 | 0.501243 | 0.651452 | 0.001184 | 0.001271 | 0.001253 |
| mat_index_test.test | RUN | 0.177937 | 0.479249 | 0.571301 | 0.001189 | 0.001350 | 0.001255 |
| cmp_qq_test.test | RUN | 0.192995 | 0.444710 | 0.539344 | 0.001228 | 0.001283 | 0.001127 |
| conjugate_test.test | RUN | 0.196262 | 0.466918 | 0.567366 | 0.001229 | 0.001369 | 0.001278 |
| normalize_q_test.test | RUN | 0.197494 | 0.514118 | 0.586916 | 0.001180 | 0.001263 | 0.001176 |
| div_eq_qs_test.test | RUN | 0.190621 | 0.424783 | 0.555935 | 0.001162 | 0.001192 | 0.001290 |
| div_qs_test.test | RUN | 0.189900 | 0.446597 | 0.564963 | 0.001253 | 0.001112 | 0.001142 |
| dot_qq_test.test | RUN | 0.192722 | 0.451138 | 0.576983 | 0.001145 | 0.001464 | 0.001223 |
| eq_qq_test.test | RUN | 0.190925 | 0.477561 | 0.577865 | 0.001130 | 0.001306 | 0.001062 |
| inverse_q_test.test | RUN | 0.232151 | 0.621001 | 0.720947 | 0.001362 | 0.001300 | 0.001164 |
| mag_q_test.test | RUN | 0.199461 | 0.459722 | 0.560263 | 0.001167 | 0.001296 | 0.001063 |
| mag_sqr_q_test.test | RUN | 0.189602 | 0.459830 | 0.552670 | 0.001443 | 0.001352 | 0.001113 |
| minus_q_test.test | RUN | 0.194384 | 0.464732 | 0.560308 | 0.001151 | 0.001303 | 0.001236 |
| minus_eq_qq_test.test | RUN | 0.193401 | 0.461510 | 0.568768 | 0.001147 | 0.001145 | 0.001268 |
| minus_qq_test.test | RUN | 0.199428 | 0.469979 | 0.568792 | 0.001243 | 0.001288 | 0.001274 |
| mul_eq_qs_test.test | RUN | 0.191545 | 0.436060 | 0.550834 | 0.001432 | 0.001276 | 0.001101 |
| mul_qs_test.test | RUN | 0.188929 | 0.464086 | 0.565075 | 0.001299 | 0.001358 | 0.001176 |
| mul_qv_test.test | RUN | 0.238437 | 0.624002 | 0.731003 | 0.001398 | 0.001337 | 0.001065 |
| mul_qq_test.test | RUN | 0.228864 | 0.640347 | 0.717536 | 0.001174 | 0.001025 | 0.001222 |
| mul_eq_qq_test.test | RUN | 0.234385 | 0.641240 | 0.705952 | 0.001195 | 0.001291 | 0.001127 |
| plus_eq_qq_test.test | RUN | 0.197029 | 0.459013 | 0.566341 | 0.001148 | 0.001311 | 0.001156 |
| plus_qq_test.test | RUN | 0.195342 | 0.468751 | 0.563631 | 0.001304 | 0.001377 | 0.001180 |
| scalar_cast_q_test.test | RUN | 0.190639 | 0.432791 | 0.552844 | 0.001146 | 0.001408 | 0.001187 |
| slerp_test.test | RUN | 0.210233 | 0.910189 | 0.674229 | 0.014746 | 0.012916 | 0.013214 |
| convert_to_test.test | RUN | 0.286026 | 0.823603 | 1.064845 | 0.001258 | 0.001110 | 0.001171 |
| rot_mat_test.test | RUN | 0.467043 | 3.816984 | 3.286027 | 0.029827 | 0.031482 | 0.034606 |
| rot_quat_test.test | RUN | 0.239185 | 0.754263 | 0.729961 | 0.001235 | 0.001323 | 0.001290 |
| rotx_mat_test.test | RUN | 0.258194 | 1.002030 | 0.961944 | 0.000888 | 0.001322 | 0.001191 |
| rotx_quat_test.test | RUN | 0.236419 | 0.635091 | 0.684482 | 0.001244 | 0.001332 | 0.001238 |
| roty_mat_test.test | RUN | 0.264971 | 0.997301 | 0.968452 | 0.001288 | 0.001421 | 0.001221 |
| roty_quat_test.test | RUN | 0.232506 | 0.629865 | 0.650999 | 0.001209 | 0.001438 | 0.001285 |
| rotz_mat_test.test | RUN | 0.264005 | 1.131645 | 1.014710 | 0.001412 | 0.001541 | 0.001303 |
| rotz_quat_test.test | RUN | 0.232543 | 0.647852 | 0.663868 | 0.001178 | 0.001157 | 0.001143 |
| zero_vec_test.test | RUN | 0.200794 | 0.544412 | 0.581329 | 0.001378 | 0.001323 | 0.001243 |
| zero_mat_test.test | RUN | 0.245039 | 0.924111 | 0.810090 | 0.001328 | 0.001137 | 0.001162 |
| zero_quat_test.test | RUN | 0.194439 | 0.452671 | 0.556338 | 0.001155 | 0.001334 | 0.001095 |
| identity_mat_test.test | RUN | 0.229616 | 0.681954 | 0.722257 | 0.001182 | 0.001189 | 0.001154 |
| identity_quat_test.test | RUN | 0.193881 | 0.444629 | 0.552716 | 0.001304 | 0.001281 | 0.001124 |
| col_test.test | RUN | 0.370055 | 1.437675 | 1.577144 | 0.001127 | 0.001217 | 0.001046 |
| col_mat_test.test | RUN | 0.247965 | 0.629549 | 0.750539 | 0.001251 | 0.001317 | 0.001101 |
| neg_col_test.test | RUN | 0.277943 | 0.890615 | 0.965638 | 0.001282 | 0.001404 | 0.001206 |
| neg_row_test.test | RUN | 0.281799 | 0.912674 | 0.967456 | 0.001183 | 0.001273 | 0.001195 |
| del_col_test.test | RUN | 0.285049 | 1.000080 | 0.999506 | 0.001400 | 0.001357 | 0.001215 |
| del_row_test.test | RUN | 0.286918 | 0.974095 | 0.992723 | 0.001351 | 0.001440 | 0.001104 |
| del_row_col_test.test | RUN | 0.403174 | 1.820194 | 1.834813 | 0.001304 | 0.001262 | 0.001154 |
| swap_cols_test.test | RUN | 0.503298 | 2.450504 | 2.285666 | 0.001433 | 0.001210 | 0.001091 |
| swap_rows_test.test | RUN | 0.527734 | 2.591263 | 2.249742 | 0.001236 | 0.001332 | 0.001078 |
| diag_test.test | RUN | 0.251470 | 0.665213 | 0.852319 | 0.001219 | 0.001415 | 0.001185 |
| diag_mat_test.test | RUN | 0.253909 | 0.656483 | 0.793594 | 0.001362 | 0.001311 | 0.001081 |
| row_test.test | RUN | 0.373403 | 1.431029 | 1.621272 | 0.001182 | 0.001328 | 0.001237 |
| row_mat_test.test | RUN | 0.244960 | 0.610932 | 0.733445 | 0.001542 | 0.001154 | 0.001114 |
| transpose_test.test | RUN | 0.288764 | 0.960399 | 1.025747 | 0.001119 | 0.001371 | 0.001116 |
| translation_test.test | RUN | 0.226307 | 0.612362 | 0.747699 | 0.001167 | 0.001169 | 0.001117 |
| translation_mat_test.test | RUN | 0.249181 | 0.613472 | 0.821345 | 0.001095 | 0.001181 | 0.001234 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.080227 | 0.172545 | 0.214909 | — | — | — |
| swizzle2_test2.test | RUN | 0.102972 | 0.265283 | 0.312715 | 0.001162 | 0.001253 | 0.001179 |
| swizzle2_test3.test | RUN | 0.101593 | 0.259581 | 0.316061 | 0.001040 | 0.001178 | 0.001178 |
| swizzle2_test4.test | RUN | 0.105037 | 0.262656 | 0.310565 | 0.001252 | 0.001204 | 0.001072 |
| swizzle2_test.test | RUN | 0.330113 | 0.711484 | 0.973428 | 0.001188 | 0.001288 | 0.001115 |
| swizzle3_test2.test | RUN | 0.115695 | 0.277070 | 0.347595 | 0.001164 | 0.001360 | 0.001148 |
| swizzle3_test3.test | RUN | 0.112808 | 0.275259 | 0.345535 | 0.001166 | 0.001181 | 0.000992 |
| swizzle3_test4.test | RUN | 0.116203 | 0.273270 | 0.340064 | 0.001103 | 0.001230 | 0.001048 |
| swizzle3_test.test | RUN | 0.319640 | 0.732868 | 0.967850 | 0.001171 | 0.001304 | 0.001208 |
| swizzle4_test2.test | RUN | 0.191254 | 0.397079 | 0.574685 | 0.001163 | 0.001409 | 0.001177 |
| swizzle4_test3.test | RUN | 0.188629 | 0.386745 | 0.577396 | 0.001239 | 0.001209 | 0.001311 |
| swizzle4_test4.test | RUN | 0.191566 | 0.389985 | 0.546812 | 0.001218 | 0.001117 | 0.001178 |
| swizzle4_test.test | RUN | 0.326687 | 0.806580 | 1.015540 | 0.001282 | 0.001389 | 0.001192 |
| deduce_scalar_test.test | COMPILE | 0.016519 | 0.040244 | 0.053174 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.126705 | 0.309785 | 0.372599 | 0.001321 | 0.001604 | 0.001090 |
| deduce_scalar_mv_test.test | RUN | 0.147650 | 0.350729 | 0.435400 | 0.001241 | 0.001151 | 0.001121 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.012613 | 0.025587 | 0.042984 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.013978 | 0.034917 | 0.048296 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.013407 | 0.032766 | 0.044309 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.014269 | 0.033231 | 0.047064 | — | — | — |
| interop_test.test | RUN | 0.154909 | 0.466034 | 0.615084 | 0.000535 | 0.000534 | 0.001246 |
| transform_test.test | RUN | 0.287290 | 0.575689 | 0.827365 | 0.000879 | 0.000826 | 0.000858 |
| projection_test.test | RUN | 0.170720 | 0.529353 | 0.592715 | 0.000910 | 0.000926 | 0.000828 |
| scalar_traits_test.test | COMPILE | 0.015139 | 0.036094 | 0.049757 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.994×, 0.998× | 1.004× |
| clang | 1.027× | 1.035×, 1.019× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000782s | 0.000785s | 0.000775s | byte equality observed |
| access_q_test.test | 10 | 0.000798s | 0.000780s | 0.000771s | byte equality observed |
| access_v_test.test | 10 | 0.000770s | 0.000777s | 0.000799s | byte equality observed |
| assign_test.test | 10 | 0.000759s | 0.000777s | 0.000775s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000781s | 0.000789s | 0.000789s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000792s | 0.000788s | 0.000776s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000792s | 0.000788s | 0.000795s | byte equality observed |
| col_mat_test.test | 10 | 0.000795s | 0.000777s | 0.000796s | byte equality observed |
| col_test.test | 10 | 0.000780s | 0.000787s | 0.000782s | byte equality observed |
| conjugate_test.test | 10 | 0.000796s | 0.000774s | 0.000806s | byte equality observed |
| convert_to_test.test | 10 | 0.000800s | 0.000788s | 0.000772s | byte equality observed |
| cross_test.test | 10 | 0.000766s | 0.000783s | 0.000800s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000812s | 0.000793s | 0.000796s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000800s | 0.000771s | 0.000764s | byte equality observed |
| del_col_test.test | 10 | 0.000796s | 0.000796s | 0.000804s | byte equality observed |
| del_row_col_test.test | 10 | 0.000783s | 0.000781s | 0.000790s | byte equality observed |
| del_row_test.test | 10 | 0.000775s | 0.000799s | 0.000799s | byte equality observed |
| determinant_test.test | 10 | 0.000802s | 0.000816s | 0.000807s | byte equality observed |
| diag_mat_test.test | 10 | 0.000765s | 0.000788s | 0.000790s | byte equality observed |
| diag_test.test | 10 | 0.000774s | 0.000829s | 0.000796s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000772s | 0.000787s | 0.000769s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000789s | 0.000765s | 0.000777s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000784s | 0.000781s | 0.000785s | byte equality observed |
| div_ms_test.test | 10 | 0.000812s | 0.000786s | 0.000792s | byte equality observed |
| div_qs_test.test | 10 | 0.000786s | 0.000801s | 0.000806s | byte equality observed |
| div_vs_test.test | 10 | 0.000782s | 0.000756s | 0.000786s | byte equality observed |
| dot_qq_test.test | 10 | 0.000799s | 0.000766s | 0.000781s | byte equality observed |
| dot_vv_test.test | 10 | 0.000782s | 0.000775s | 0.000800s | byte equality observed |
| eq_mm_test.test | 10 | 0.000801s | 0.000817s | 0.000781s | byte equality observed |
| eq_qq_test.test | 10 | 0.000803s | 0.000800s | 0.000786s | byte equality observed |
| eq_vv_test.test | 10 | 0.000799s | 0.000779s | 0.000795s | byte equality observed |
| identity_mat_test.test | 10 | 0.000786s | 0.000791s | 0.000802s | byte equality observed |
| identity_quat_test.test | 10 | 0.000779s | 0.000774s | 0.000789s | byte equality observed |
| interop_test.test | 10 | 0.000365s | 0.000362s | 0.000763s | byte equality observed |
| inverse_m_test.test | 10 | 0.000809s | 0.000817s | 0.000821s | byte equality observed |
| inverse_q_test.test | 10 | 0.000782s | 0.000829s | 0.000771s | byte equality observed |
| mag_q_test.test | 10 | 0.000789s | 0.000765s | 0.000783s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000791s | 0.000784s | 0.000788s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000771s | 0.000787s | 0.000794s | byte equality observed |
| mag_v_test.test | 10 | 0.000787s | 0.000795s | 0.000778s | byte equality observed |
| mat_index_test.test | 10 | 0.000812s | 0.000806s | 0.000770s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000788s | 0.000795s | 0.000794s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000777s | 0.000762s | 0.000774s | byte equality observed |
| math_test.test | 10 | 0.001178s | 0.001151s | 0.001055s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000766s | 0.000782s | 0.000773s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000783s | 0.000816s | 0.000819s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000771s | 0.000841s | 0.000771s | byte equality observed |
| minus_m_test.test | 10 | 0.000773s | 0.000817s | 0.000782s | byte equality observed |
| minus_mm_test.test | 10 | 0.000764s | 0.000781s | 0.000785s | byte equality observed |
| minus_q_test.test | 10 | 0.000766s | 0.000781s | 0.000769s | byte equality observed |
| minus_qq_test.test | 10 | 0.000774s | 0.000767s | 0.000774s | byte equality observed |
| minus_v_test.test | 10 | 0.000776s | 0.000797s | 0.000769s | byte equality observed |
| minus_vv_test.test | 10 | 0.000777s | 0.000777s | 0.000764s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000777s | 0.000761s | 0.000776s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000791s | 0.000780s | 0.000781s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000820s | 0.000771s | 0.000821s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000796s | 0.000776s | 0.000800s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000792s | 0.000789s | 0.000811s | byte equality observed |
| mul_mm_test.test | 10 | 0.000802s | 0.000820s | 0.000790s | byte equality observed |
| mul_ms_test.test | 10 | 0.000784s | 0.000760s | 0.000812s | byte equality observed |
| mul_mv_test.test | 10 | 0.000800s | 0.000770s | 0.000785s | byte equality observed |
| mul_qq_test.test | 10 | 0.000800s | 0.000796s | 0.000795s | byte equality observed |
| mul_qs_test.test | 10 | 0.000798s | 0.000778s | 0.000792s | byte equality observed |
| mul_qv_test.test | 10 | 0.000796s | 0.000799s | 0.000777s | byte equality observed |
| mul_sm_test.test | 10 | 0.000758s | 0.000793s | 0.000776s | byte equality observed |
| mul_sv_test.test | 10 | 0.000770s | 0.000829s | 0.000783s | byte equality observed |
| mul_vm_test.test | 10 | 0.000773s | 0.000805s | 0.000778s | byte equality observed |
| mul_vs_test.test | 10 | 0.000770s | 0.000772s | 0.000787s | byte equality observed |
| neg_col_test.test | 10 | 0.000790s | 0.000784s | 0.000780s | byte equality observed |
| neg_row_test.test | 10 | 0.000802s | 0.000776s | 0.000801s | byte equality observed |
| normalize_q_test.test | 10 | 0.000784s | 0.000788s | 0.000776s | byte equality observed |
| normalize_v_test.test | 10 | 0.000793s | 0.000794s | 0.000777s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000773s | 0.000777s | 0.000780s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000789s | 0.000772s | 0.000769s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000792s | 0.000758s | 0.000809s | byte equality observed |
| plus_mm_test.test | 10 | 0.000793s | 0.000758s | 0.000798s | byte equality observed |
| plus_qq_test.test | 10 | 0.000786s | 0.000801s | 0.000817s | byte equality observed |
| plus_vv_test.test | 10 | 0.000777s | 0.000754s | 0.000827s | byte equality observed |
| projection_test.test | 10 | 0.000810s | 0.000767s | 0.000794s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000796s | 0.000801s | 0.000780s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000770s | 0.000746s | 0.000745s | byte equality observed |
| rot_mat_test.test | 1 | 0.022187s | 0.022911s | 0.026781s | byte equality observed |
| rot_quat_test.test | 10 | 0.000730s | 0.000718s | 0.000717s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000737s | 0.000725s | 0.000708s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000804s | 0.000791s | 0.000769s | byte equality observed |
| roty_mat_test.test | 10 | 0.000819s | 0.000794s | 0.000803s | byte equality observed |
| roty_quat_test.test | 10 | 0.000796s | 0.000787s | 0.000819s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000819s | 0.000813s | 0.000777s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000812s | 0.000808s | 0.000782s | byte equality observed |
| row_mat_test.test | 10 | 0.000797s | 0.000815s | 0.000799s | byte equality observed |
| row_test.test | 10 | 0.000765s | 0.000792s | 0.000792s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000778s | 0.000805s | 0.000809s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000777s | 0.000811s | 0.000763s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000784s | 0.000784s | 0.000766s | byte equality observed |
| slerp_test.test | 2 | 0.010894s | 0.009484s | 0.009725s | byte equality observed |
| swap_cols_test.test | 10 | 0.000738s | 0.000722s | 0.000721s | byte equality observed |
| swap_rows_test.test | 10 | 0.000732s | 0.000745s | 0.000713s | byte equality observed |
| swizzle2_test.test | 10 | 0.000806s | 0.000784s | 0.000763s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000796s | 0.000763s | 0.000784s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000788s | 0.000764s | 0.000809s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000786s | 0.000792s | 0.000788s | byte equality observed |
| swizzle3_test.test | 10 | 0.000780s | 0.000795s | 0.000810s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000785s | 0.000794s | 0.000794s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000772s | 0.000776s | 0.000765s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000786s | 0.000772s | 0.000778s | byte equality observed |
| swizzle4_test.test | 10 | 0.000799s | 0.000786s | 0.000795s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000795s | 0.000765s | 0.000764s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000781s | 0.000781s | 0.000771s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000777s | 0.000793s | 0.000768s | byte equality observed |
| to_string_test.test | 10 | 0.000812s | 0.000817s | 0.000810s | byte equality observed |
| transform_test.test | 10 | 0.000757s | 0.000794s | 0.000802s | byte equality observed |
| translation_mat_test.test | 10 | 0.000779s | 0.000808s | 0.000779s | byte equality observed |
| translation_test.test | 10 | 0.000763s | 0.000800s | 0.000789s | byte equality observed |
| transpose_test.test | 10 | 0.000778s | 0.000786s | 0.000810s | byte equality observed |
| vec_index_test.test | 10 | 0.000791s | 0.000818s | 0.000798s | byte equality observed |
| vec_register_test.test | 10 | 0.000795s | 0.000788s | 0.000783s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000792s | 0.000807s | 0.000793s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000806s | 0.000802s | 0.000769s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000782s | 0.000786s | 0.000776s | byte equality observed |
| zero_mat_test.test | 10 | 0.000785s | 0.000762s | 0.000788s | byte equality observed |
| zero_quat_test.test | 10 | 0.000790s | 0.000793s | 0.000832s | byte equality observed |
| zero_vec_test.test | 10 | 0.000802s | 0.000783s | 0.000786s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
