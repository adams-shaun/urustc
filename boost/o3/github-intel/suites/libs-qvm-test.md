# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.195199 | 0.554880 | 0.595920 | 0.001536 | 0.001431 | 0.001510 |
| mat_traits_array_test.test | RUN | 0.150815 | 0.560746 | 0.458759 | 0.001380 | 0.001094 | 0.001107 |
| mat_traits_std_array_test.test | RUN | 0.153543 | 0.418588 | 0.463460 | 0.001237 | 0.001057 | 0.000957 |
| vec_traits_array_test.test | RUN | 0.131237 | 0.425055 | 0.396550 | 0.001122 | 0.001241 | 0.001184 |
| vec_traits_gnuc_test.test | RUN | 0.242770 | 0.502720 | 0.748952 | 0.001182 | 0.001230 | 0.001145 |
| vec_traits_std_array_test.test | RUN | 0.131466 | 0.324206 | 0.392840 | 0.001055 | 0.001377 | 0.001126 |
| quat_traits_array_test.test | RUN | 0.131266 | 0.448851 | 0.382613 | 0.001172 | 0.001065 | 0.001126 |
| quat_traits_std_array_test.test | RUN | 0.128204 | 0.331403 | 0.390145 | 0.001198 | 0.001167 | 0.001172 |
| access_m_test.test | RUN | 0.207467 | 0.787666 | 0.881332 | 0.001340 | 0.001154 | 0.001120 |
| access_m_fail1.test | COMPILE_FAIL | 0.020101 | 0.033204 | 0.055088 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.019436 | 0.032653 | 0.057770 | — | — | — |
| access_q_test.test | RUN | 0.174771 | 0.398942 | 0.515989 | 0.001151 | 0.001140 | 0.001261 |
| access_q_fail.test | COMPILE_FAIL | 0.014839 | 0.024884 | 0.048806 | — | — | — |
| access_v_test.test | RUN | 0.174236 | 0.421582 | 0.516867 | 0.001244 | 0.001163 | 0.001126 |
| access_v_fail1.test | COMPILE_FAIL | 0.013349 | 0.023543 | 0.042795 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013029 | 0.023576 | 0.043584 | — | — | — |
| assign_test.test | RUN | 0.264254 | 0.658391 | 0.956064 | 0.001088 | 0.001321 | 0.001225 |
| to_string_test.test | RUN | 0.316772 | 1.148757 | 5.606664 | 0.001146 | 0.001212 | 0.001277 |
| cmp_vv_test.test | RUN | 0.213859 | 0.544808 | 0.643138 | 0.001203 | 0.001115 | 0.001168 |
| cross_test.test | RUN | 0.208626 | 0.482095 | 0.629771 | 0.001149 | 0.001183 | 0.001191 |
| div_eq_vs_test.test | RUN | 0.198813 | 0.447484 | 0.623013 | 0.001185 | 0.001305 | 0.001177 |
| div_vs_test.test | RUN | 0.211857 | 0.564473 | 0.662165 | 0.001254 | 0.001300 | 0.001178 |
| dot_vv_test.test | RUN | 0.201921 | 0.505828 | 0.599636 | 0.001266 | 0.001177 | 0.001072 |
| eq_vv_test.test | RUN | 0.217792 | 0.565060 | 0.695345 | 0.001029 | 0.001284 | 0.001219 |
| mag_v_test.test | RUN | 0.196666 | 0.462306 | 0.600900 | 0.001335 | 0.001084 | 0.001099 |
| mag_sqr_v_test.test | RUN | 0.197404 | 0.463882 | 0.564495 | 0.001364 | 0.001258 | 0.001170 |
| minus_v_test.test | RUN | 0.211223 | 0.540272 | 0.628941 | 0.001163 | 0.001057 | 0.001142 |
| minus_eq_vv_test.test | RUN | 0.203831 | 0.523988 | 0.626982 | 0.001117 | 0.001291 | 0.001119 |
| minus_vv_test.test | RUN | 0.212492 | 0.561921 | 0.655469 | 0.001059 | 0.001141 | 0.001129 |
| mul_eq_vs_test.test | RUN | 0.202359 | 0.454670 | 0.602031 | 0.001242 | 0.001114 | 0.001136 |
| mul_vs_test.test | RUN | 0.213780 | 0.576298 | 0.672863 | 0.001136 | 0.001150 | 0.001203 |
| mul_sv_test.test | RUN | 0.215565 | 0.561486 | 0.667163 | 0.001101 | 0.001254 | 0.001103 |
| mul_vm_test.test | RUN | 0.294560 | 1.027748 | 1.041678 | 0.001204 | 0.001139 | 0.001231 |
| normalize_v_test.test | RUN | 0.215965 | 0.697288 | 0.641654 | 0.001295 | 0.001217 | 0.001342 |
| plus_eq_vv_test.test | RUN | 0.203851 | 0.527293 | 0.626002 | 0.001053 | 0.001180 | 0.001167 |
| plus_vv_test.test | RUN | 0.213631 | 0.568107 | 0.660739 | 0.001124 | 0.001143 | 0.001265 |
| scalar_cast_v_test.test | RUN | 0.195805 | 0.420381 | 0.558320 | 0.001153 | 0.001075 | 0.001280 |
| vec_index_test.test | RUN | 0.171346 | 0.435565 | 0.519083 | 0.001169 | 0.001078 | 0.001219 |
| vec_register_test.test | RUN | 0.111668 | 0.395577 | 0.377667 | 0.001122 | 0.001116 | 0.001265 |
| cmp_mm_test.test | RUN | 0.342059 | 1.257955 | 1.374106 | 0.001323 | 0.001309 | 0.001472 |
| determinant_test.test | RUN | 0.231870 | 0.644474 | 0.725965 | 0.001434 | 0.001155 | 0.001242 |
| div_eq_ms_test.test | RUN | 0.233976 | 0.584736 | 0.833481 | 0.001251 | 0.001179 | 0.001161 |
| div_ms_test.test | RUN | 0.280999 | 0.949925 | 1.004457 | 0.001242 | 0.001171 | 0.001163 |
| eq_mm_test.test | RUN | 0.315610 | 1.174540 | 1.290919 | 0.001229 | 0.001156 | 0.001199 |
| minus_m_test.test | RUN | 0.283516 | 0.925125 | 0.982009 | 0.001490 | 0.001242 | 0.001334 |
| minus_eq_mm_test.test | RUN | 0.263706 | 0.851287 | 0.911404 | 0.001278 | 0.001137 | 0.001146 |
| minus_mm_test.test | RUN | 0.288964 | 1.092194 | 1.063550 | 0.001299 | 0.001316 | 0.001153 |
| mul_eq_mm_test.test | RUN | 0.245544 | 0.804237 | 0.806660 | 0.001261 | 0.001227 | 0.001184 |
| mul_eq_ms_test.test | RUN | 0.238048 | 0.576954 | 0.828066 | 0.001125 | 0.001114 | 0.001134 |
| mul_mm_test.test | RUN | 0.365073 | 1.800479 | 1.326693 | 0.001239 | 0.001183 | 0.001115 |
| mul_ms_test.test | RUN | 0.281358 | 0.954183 | 1.034168 | 0.001188 | 0.001249 | 0.001151 |
| mul_sm_test.test | RUN | 0.290253 | 0.933939 | 1.040094 | 0.001319 | 0.001282 | 0.001291 |
| mul_mv_test.test | RUN | 0.289084 | 1.014411 | 1.039092 | 0.001247 | 0.001145 | 0.001023 |
| inverse_m_test.test | RUN | 0.405511 | 1.878650 | 1.476477 | 0.001219 | 0.001126 | 0.001336 |
| plus_eq_mm_test.test | RUN | 0.263074 | 0.867335 | 0.911775 | 0.001386 | 0.001153 | 0.001273 |
| plus_mm_test.test | RUN | 0.299109 | 1.085041 | 1.072394 | 0.001336 | 0.001271 | 0.001220 |
| scalar_cast_m_test.test | RUN | 0.224079 | 0.475325 | 0.663359 | 0.001175 | 0.001187 | 0.001185 |
| mat_index_test.test | RUN | 0.183051 | 0.464637 | 0.563455 | 0.001200 | 0.001236 | 0.001227 |
| cmp_qq_test.test | RUN | 0.193343 | 0.421691 | 0.550767 | 0.001387 | 0.001282 | 0.001251 |
| conjugate_test.test | RUN | 0.191546 | 0.441535 | 0.571849 | 0.001242 | 0.001235 | 0.001167 |
| normalize_q_test.test | RUN | 0.200741 | 0.501047 | 0.603766 | 0.001161 | 0.001163 | 0.001313 |
| div_eq_qs_test.test | RUN | 0.192404 | 0.419572 | 0.568271 | 0.001226 | 0.001136 | 0.001138 |
| div_qs_test.test | RUN | 0.193274 | 0.450269 | 0.572075 | 0.001384 | 0.001086 | 0.001198 |
| dot_qq_test.test | RUN | 0.187076 | 0.431034 | 0.581955 | 0.001335 | 0.001162 | 0.001207 |
| eq_qq_test.test | RUN | 0.201209 | 0.458977 | 0.585405 | 0.001162 | 0.001315 | 0.001180 |
| inverse_q_test.test | RUN | 0.243052 | 0.601085 | 0.733672 | 0.001284 | 0.001186 | 0.001185 |
| mag_q_test.test | RUN | 0.195523 | 0.442775 | 0.562364 | 0.001371 | 0.001268 | 0.001214 |
| mag_sqr_q_test.test | RUN | 0.192974 | 0.440903 | 0.563178 | 0.001169 | 0.001158 | 0.001176 |
| minus_q_test.test | RUN | 0.190179 | 0.441951 | 0.562937 | 0.001167 | 0.001218 | 0.001173 |
| minus_eq_qq_test.test | RUN | 0.196326 | 0.441582 | 0.568755 | 0.001253 | 0.001177 | 0.001096 |
| minus_qq_test.test | RUN | 0.195728 | 0.453797 | 0.575187 | 0.001193 | 0.001083 | 0.001186 |
| mul_eq_qs_test.test | RUN | 0.189748 | 0.412027 | 0.566022 | 0.001187 | 0.001216 | 0.001263 |
| mul_qs_test.test | RUN | 0.198363 | 0.445278 | 0.572247 | 0.001256 | 0.001173 | 0.001167 |
| mul_qv_test.test | RUN | 0.238050 | 0.606248 | 0.746569 | 0.001362 | 0.001163 | 0.001316 |
| mul_qq_test.test | RUN | 0.233513 | 0.620419 | 0.727165 | 0.001292 | 0.001171 | 0.001358 |
| mul_eq_qq_test.test | RUN | 0.230149 | 0.621512 | 0.713607 | 0.001264 | 0.001215 | 0.001320 |
| plus_eq_qq_test.test | RUN | 0.192228 | 0.440183 | 0.564581 | 0.001205 | 0.001119 | 0.001077 |
| plus_qq_test.test | RUN | 0.195393 | 0.457291 | 0.580309 | 0.001347 | 0.001262 | 0.001171 |
| scalar_cast_q_test.test | RUN | 0.190368 | 0.422378 | 0.561560 | 0.001559 | 0.001121 | 0.001124 |
| slerp_test.test | RUN | 0.212173 | 0.886185 | 0.684008 | 0.015535 | 0.012704 | 0.013357 |
| convert_to_test.test | RUN | 0.293757 | 0.794394 | 1.080946 | 0.001195 | 0.001159 | 0.001182 |
| rot_mat_test.test | RUN | 0.464266 | 3.679999 | 3.362851 | 0.032437 | 0.033217 | 0.034367 |
| rot_quat_test.test | RUN | 0.237411 | 0.740871 | 0.738160 | 0.001428 | 0.001169 | 0.001382 |
| rotx_mat_test.test | RUN | 0.256069 | 0.963577 | 0.982807 | 0.001328 | 0.001290 | 0.001330 |
| rotx_quat_test.test | RUN | 0.239202 | 0.628065 | 0.691642 | 0.001288 | 0.001241 | 0.001178 |
| roty_mat_test.test | RUN | 0.259832 | 0.955074 | 0.979491 | 0.001274 | 0.001259 | 0.001259 |
| roty_quat_test.test | RUN | 0.236777 | 0.602561 | 0.697815 | 0.001302 | 0.001077 | 0.001148 |
| rotz_mat_test.test | RUN | 0.270206 | 1.102450 | 0.967677 | 0.001184 | 0.001126 | 0.001191 |
| rotz_quat_test.test | RUN | 0.233431 | 0.620275 | 0.708672 | 0.001261 | 0.001138 | 0.001301 |
| zero_vec_test.test | RUN | 0.200722 | 0.524266 | 0.603857 | 0.001393 | 0.001171 | 0.001237 |
| zero_mat_test.test | RUN | 0.245390 | 0.896662 | 0.827365 | 0.001212 | 0.001134 | 0.001091 |
| zero_quat_test.test | RUN | 0.193227 | 0.435877 | 0.560997 | 0.001157 | 0.001232 | 0.001155 |
| identity_mat_test.test | RUN | 0.228875 | 0.659536 | 0.724353 | 0.001302 | 0.001143 | 0.001212 |
| identity_quat_test.test | RUN | 0.192132 | 0.417143 | 0.563130 | 0.001189 | 0.001223 | 0.001426 |
| col_test.test | RUN | 0.376146 | 1.384517 | 1.637498 | 0.001190 | 0.001226 | 0.001275 |
| col_mat_test.test | RUN | 0.247941 | 0.619038 | 0.759528 | 0.001274 | 0.001283 | 0.001302 |
| neg_col_test.test | RUN | 0.273354 | 0.866671 | 0.991647 | 0.001176 | 0.001237 | 0.001250 |
| neg_row_test.test | RUN | 0.272809 | 0.871232 | 0.991544 | 0.001250 | 0.001286 | 0.001363 |
| del_col_test.test | RUN | 0.280272 | 0.943677 | 1.017375 | 0.001306 | 0.001238 | 0.001222 |
| del_row_test.test | RUN | 0.284138 | 0.954511 | 1.012473 | 0.001182 | 0.001163 | 0.001287 |
| del_row_col_test.test | RUN | 0.398184 | 1.787867 | 1.887168 | 0.001274 | 0.001177 | 0.001242 |
| swap_cols_test.test | RUN | 0.496481 | 2.363947 | 2.318490 | 0.001220 | 0.001274 | 0.001156 |
| swap_rows_test.test | RUN | 0.527465 | 2.494301 | 2.289356 | 0.001210 | 0.001336 | 0.001147 |
| diag_test.test | RUN | 0.252774 | 0.632154 | 0.864842 | 0.001216 | 0.001172 | 0.001274 |
| diag_mat_test.test | RUN | 0.256944 | 0.624899 | 0.768740 | 0.001252 | 0.001260 | 0.001202 |
| row_test.test | RUN | 0.371655 | 1.373990 | 1.626271 | 0.001326 | 0.001227 | 0.001358 |
| row_mat_test.test | RUN | 0.245862 | 0.591043 | 0.758452 | 0.001376 | 0.001056 | 0.001208 |
| transpose_test.test | RUN | 0.295116 | 0.938842 | 1.046114 | 0.001185 | 0.001216 | 0.001173 |
| translation_test.test | RUN | 0.236648 | 0.568941 | 0.762430 | 0.001186 | 0.001209 | 0.001152 |
| translation_mat_test.test | RUN | 0.249512 | 0.582648 | 0.834699 | 0.001209 | 0.001023 | 0.001189 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.080895 | 0.166491 | 0.219972 | — | — | — |
| swizzle2_test2.test | RUN | 0.103622 | 0.254555 | 0.320610 | 0.001159 | 0.001099 | 0.001101 |
| swizzle2_test3.test | RUN | 0.103481 | 0.249749 | 0.314585 | 0.001038 | 0.001157 | 0.001117 |
| swizzle2_test4.test | RUN | 0.104076 | 0.252406 | 0.310669 | 0.001163 | 0.001242 | 0.001102 |
| swizzle2_test.test | RUN | 0.330736 | 0.695897 | 0.983921 | 0.001197 | 0.001148 | 0.001227 |
| swizzle3_test2.test | RUN | 0.117633 | 0.271797 | 0.344864 | 0.001054 | 0.001274 | 0.001196 |
| swizzle3_test3.test | RUN | 0.115026 | 0.264651 | 0.344253 | 0.001098 | 0.001235 | 0.001141 |
| swizzle3_test4.test | RUN | 0.117018 | 0.269480 | 0.342828 | 0.001302 | 0.001190 | 0.000880 |
| swizzle3_test.test | RUN | 0.317437 | 0.699771 | 0.983131 | 0.000944 | 0.001222 | 0.001171 |
| swizzle4_test2.test | RUN | 0.191327 | 0.378177 | 0.559233 | 0.001228 | 0.001236 | 0.001118 |
| swizzle4_test3.test | RUN | 0.189906 | 0.384176 | 0.559866 | 0.001185 | 0.001262 | 0.001192 |
| swizzle4_test4.test | RUN | 0.190749 | 0.390728 | 0.546118 | 0.001138 | 0.001148 | 0.001101 |
| swizzle4_test.test | RUN | 0.329176 | 0.769951 | 1.031933 | 0.001187 | 0.001191 | 0.001280 |
| deduce_scalar_test.test | COMPILE | 0.016799 | 0.036388 | 0.052231 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.127248 | 0.296599 | 0.375058 | 0.001462 | 0.001146 | 0.001190 |
| deduce_scalar_mv_test.test | RUN | 0.152531 | 0.331408 | 0.441269 | 0.001300 | 0.001260 | 0.001194 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013391 | 0.021780 | 0.041904 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.014745 | 0.031267 | 0.049458 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015499 | 0.030610 | 0.047457 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015319 | 0.030044 | 0.047127 | — | — | — |
| interop_test.test | RUN | 0.156974 | 0.428244 | 0.627258 | 0.000541 | 0.000478 | 0.001162 |
| transform_test.test | RUN | 0.267497 | 0.612451 | 0.810050 | 0.000923 | 0.000833 | 0.000872 |
| projection_test.test | RUN | 0.201444 | 0.423424 | 0.610820 | 0.000881 | 0.000863 | 0.001033 |
| scalar_traits_test.test | COMPILE | 0.015663 | 0.032420 | 0.051432 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.978×, 0.992× | 1.005× |
| clang | 1.022× | 1.029×, 1.016× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000798s | 0.000804s | 0.000784s | byte equality observed |
| access_q_test.test | 10 | 0.000791s | 0.000838s | 0.000796s | byte equality observed |
| access_v_test.test | 10 | 0.000821s | 0.000808s | 0.000815s | byte equality observed |
| assign_test.test | 10 | 0.000791s | 0.000777s | 0.000810s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000795s | 0.000803s | 0.000816s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000814s | 0.000818s | 0.000798s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000783s | 0.000847s | 0.000811s | byte equality observed |
| col_mat_test.test | 10 | 0.000808s | 0.000832s | 0.000817s | byte equality observed |
| col_test.test | 10 | 0.000807s | 0.000797s | 0.000809s | byte equality observed |
| conjugate_test.test | 10 | 0.000825s | 0.000802s | 0.000785s | byte equality observed |
| convert_to_test.test | 10 | 0.000849s | 0.000816s | 0.000811s | byte equality observed |
| cross_test.test | 10 | 0.000795s | 0.000788s | 0.000811s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000818s | 0.000791s | 0.000797s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000806s | 0.000786s | 0.000795s | byte equality observed |
| del_col_test.test | 10 | 0.000802s | 0.000811s | 0.000786s | byte equality observed |
| del_row_col_test.test | 10 | 0.000796s | 0.000800s | 0.000799s | byte equality observed |
| del_row_test.test | 10 | 0.000821s | 0.000804s | 0.000828s | byte equality observed |
| determinant_test.test | 10 | 0.000838s | 0.000804s | 0.000797s | byte equality observed |
| diag_mat_test.test | 10 | 0.000812s | 0.000803s | 0.000802s | byte equality observed |
| diag_test.test | 10 | 0.000798s | 0.000805s | 0.000810s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000798s | 0.000811s | 0.000785s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000785s | 0.000837s | 0.000797s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000812s | 0.000843s | 0.000794s | byte equality observed |
| div_ms_test.test | 10 | 0.000817s | 0.000834s | 0.000799s | byte equality observed |
| div_qs_test.test | 10 | 0.000825s | 0.000815s | 0.000805s | byte equality observed |
| div_vs_test.test | 10 | 0.000813s | 0.000812s | 0.000774s | byte equality observed |
| dot_qq_test.test | 10 | 0.000798s | 0.000812s | 0.000781s | byte equality observed |
| dot_vv_test.test | 10 | 0.000808s | 0.000789s | 0.000790s | byte equality observed |
| eq_mm_test.test | 10 | 0.000819s | 0.000825s | 0.000811s | byte equality observed |
| eq_qq_test.test | 10 | 0.000809s | 0.000811s | 0.000793s | byte equality observed |
| eq_vv_test.test | 10 | 0.000809s | 0.000781s | 0.000797s | byte equality observed |
| identity_mat_test.test | 10 | 0.000825s | 0.000845s | 0.000793s | byte equality observed |
| identity_quat_test.test | 10 | 0.000811s | 0.000816s | 0.000785s | byte equality observed |
| interop_test.test | 10 | 0.000368s | 0.000359s | 0.000750s | byte equality observed |
| inverse_m_test.test | 10 | 0.000856s | 0.000818s | 0.000858s | byte equality observed |
| inverse_q_test.test | 10 | 0.000787s | 0.000782s | 0.000823s | byte equality observed |
| mag_q_test.test | 10 | 0.000804s | 0.000794s | 0.000792s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000788s | 0.000783s | 0.000810s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000785s | 0.000809s | 0.000792s | byte equality observed |
| mag_v_test.test | 10 | 0.000805s | 0.000815s | 0.000801s | byte equality observed |
| mat_index_test.test | 10 | 0.000834s | 0.000789s | 0.000779s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000802s | 0.000792s | 0.000824s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.000782s | 0.000790s | 0.000788s | byte equality observed |
| math_test.test | 10 | 0.001200s | 0.001149s | 0.001053s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000787s | 0.000804s | 0.000826s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000774s | 0.000789s | 0.000805s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000805s | 0.000789s | 0.000789s | byte equality observed |
| minus_m_test.test | 10 | 0.000810s | 0.000825s | 0.000815s | byte equality observed |
| minus_mm_test.test | 10 | 0.000813s | 0.000837s | 0.000835s | byte equality observed |
| minus_q_test.test | 10 | 0.000821s | 0.000823s | 0.000805s | byte equality observed |
| minus_qq_test.test | 10 | 0.000792s | 0.000801s | 0.000805s | byte equality observed |
| minus_v_test.test | 10 | 0.000798s | 0.000795s | 0.000791s | byte equality observed |
| minus_vv_test.test | 10 | 0.000798s | 0.000796s | 0.000811s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000815s | 0.000788s | 0.000782s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000819s | 0.000797s | 0.000784s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000805s | 0.000806s | 0.000804s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000799s | 0.000806s | 0.000808s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000826s | 0.000804s | 0.000794s | byte equality observed |
| mul_mm_test.test | 10 | 0.000844s | 0.000827s | 0.000822s | byte equality observed |
| mul_ms_test.test | 10 | 0.000837s | 0.000800s | 0.000815s | byte equality observed |
| mul_mv_test.test | 10 | 0.000806s | 0.000832s | 0.000807s | byte equality observed |
| mul_qq_test.test | 10 | 0.000846s | 0.000813s | 0.000816s | byte equality observed |
| mul_qs_test.test | 10 | 0.000804s | 0.000818s | 0.000810s | byte equality observed |
| mul_qv_test.test | 10 | 0.000843s | 0.000819s | 0.000809s | byte equality observed |
| mul_sm_test.test | 10 | 0.000825s | 0.000792s | 0.000800s | byte equality observed |
| mul_sv_test.test | 10 | 0.000799s | 0.000795s | 0.000826s | byte equality observed |
| mul_vm_test.test | 10 | 0.000806s | 0.000788s | 0.000800s | byte equality observed |
| mul_vs_test.test | 10 | 0.000787s | 0.000810s | 0.000850s | byte equality observed |
| neg_col_test.test | 10 | 0.000796s | 0.000783s | 0.000835s | byte equality observed |
| neg_row_test.test | 10 | 0.000793s | 0.000808s | 0.000831s | byte equality observed |
| normalize_q_test.test | 10 | 0.000813s | 0.000835s | 0.000796s | byte equality observed |
| normalize_v_test.test | 10 | 0.000826s | 0.000788s | 0.000783s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000817s | 0.000837s | 0.000809s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000827s | 0.000807s | 0.000817s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000818s | 0.000821s | 0.000835s | byte equality observed |
| plus_mm_test.test | 10 | 0.000806s | 0.000818s | 0.000817s | byte equality observed |
| plus_qq_test.test | 10 | 0.000792s | 0.000812s | 0.000824s | byte equality observed |
| plus_vv_test.test | 10 | 0.000824s | 0.000827s | 0.000788s | byte equality observed |
| projection_test.test | 10 | 0.000837s | 0.000797s | 0.000810s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000804s | 0.000824s | 0.000797s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000762s | 0.000785s | 0.000758s | byte equality observed |
| rot_mat_test.test | 1 | 0.022283s | 0.021798s | 0.026524s | byte equality observed |
| rot_quat_test.test | 10 | 0.000750s | 0.000742s | 0.000766s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000759s | 0.000763s | 0.000742s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000811s | 0.000806s | 0.000809s | byte equality observed |
| roty_mat_test.test | 10 | 0.000824s | 0.000820s | 0.000814s | byte equality observed |
| roty_quat_test.test | 10 | 0.000799s | 0.000806s | 0.000808s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000816s | 0.000830s | 0.000819s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000805s | 0.000827s | 0.000800s | byte equality observed |
| row_mat_test.test | 10 | 0.000815s | 0.000817s | 0.000798s | byte equality observed |
| row_test.test | 10 | 0.000780s | 0.000815s | 0.000807s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000802s | 0.000785s | 0.000809s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000789s | 0.000821s | 0.000801s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000781s | 0.000806s | 0.000769s | byte equality observed |
| slerp_test.test | 2 | 0.010913s | 0.009278s | 0.009885s | byte equality observed |
| swap_cols_test.test | 10 | 0.000732s | 0.000728s | 0.000731s | byte equality observed |
| swap_rows_test.test | 10 | 0.000737s | 0.000777s | 0.000736s | byte equality observed |
| swizzle2_test.test | 10 | 0.000783s | 0.000812s | 0.000794s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000798s | 0.000788s | 0.000770s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000802s | 0.000820s | 0.000793s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000810s | 0.000805s | 0.000792s | byte equality observed |
| swizzle3_test.test | 10 | 0.000824s | 0.000798s | 0.000794s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000820s | 0.000804s | 0.000805s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000801s | 0.000845s | 0.000809s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000800s | 0.000814s | 0.000791s | byte equality observed |
| swizzle4_test.test | 10 | 0.000807s | 0.000822s | 0.000811s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000829s | 0.000801s | 0.000841s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000837s | 0.000812s | 0.000808s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000835s | 0.000826s | 0.000812s | byte equality observed |
| to_string_test.test | 10 | 0.000828s | 0.000803s | 0.000828s | byte equality observed |
| transform_test.test | 10 | 0.000827s | 0.000800s | 0.000815s | byte equality observed |
| translation_mat_test.test | 10 | 0.000784s | 0.000827s | 0.000808s | byte equality observed |
| translation_test.test | 10 | 0.000794s | 0.000802s | 0.000809s | byte equality observed |
| transpose_test.test | 10 | 0.000800s | 0.000822s | 0.000798s | byte equality observed |
| vec_index_test.test | 10 | 0.000787s | 0.000861s | 0.000808s | byte equality observed |
| vec_register_test.test | 10 | 0.000820s | 0.000834s | 0.000831s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000827s | 0.000823s | 0.000820s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000818s | 0.000804s | 0.000802s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000800s | 0.000800s | 0.000777s | byte equality observed |
| zero_mat_test.test | 10 | 0.000792s | 0.000844s | 0.000818s | byte equality observed |
| zero_quat_test.test | 10 | 0.000813s | 0.000781s | 0.000813s | byte equality observed |
| zero_vec_test.test | 10 | 0.000831s | 0.000794s | 0.000796s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
