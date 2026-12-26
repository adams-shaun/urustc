# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.204137 | 0.552116 | 0.579444 | 0.001972 | 0.001576 | 0.001529 |
| mat_traits_array_test.test | RUN | 0.160237 | 0.561428 | 0.455436 | 0.001408 | 0.001222 | 0.001311 |
| mat_traits_std_array_test.test | RUN | 0.157563 | 0.425770 | 0.459982 | 0.001525 | 0.001472 | 0.001208 |
| vec_traits_array_test.test | RUN | 0.138515 | 0.434532 | 0.390976 | 0.001312 | 0.001468 | 0.000981 |
| vec_traits_gnuc_test.test | RUN | 0.253937 | 0.515466 | 0.745635 | 0.001430 | 0.001222 | 0.001233 |
| vec_traits_std_array_test.test | RUN | 0.137788 | 0.338905 | 0.389475 | 0.001069 | 0.001210 | 0.001149 |
| quat_traits_array_test.test | RUN | 0.135217 | 0.452532 | 0.384084 | 0.001059 | 0.001280 | 0.001001 |
| quat_traits_std_array_test.test | RUN | 0.134914 | 0.331442 | 0.388443 | 0.001063 | 0.001150 | 0.001095 |
| access_m_test.test | RUN | 0.220383 | 0.795772 | 0.861021 | 0.001284 | 0.001272 | 0.001126 |
| access_m_fail1.test | COMPILE_FAIL | 0.019656 | 0.033088 | 0.054285 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.020704 | 0.033450 | 0.058628 | — | — | — |
| access_q_test.test | RUN | 0.184818 | 0.419922 | 0.520530 | 0.001266 | 0.001105 | 0.001322 |
| access_q_fail.test | COMPILE_FAIL | 0.015821 | 0.025358 | 0.047557 | — | — | — |
| access_v_test.test | RUN | 0.183912 | 0.425186 | 0.518806 | 0.001279 | 0.001217 | 0.001127 |
| access_v_fail1.test | COMPILE_FAIL | 0.014287 | 0.024091 | 0.043324 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.013456 | 0.025117 | 0.044577 | — | — | — |
| assign_test.test | RUN | 0.274485 | 0.686568 | 0.928175 | 0.001247 | 0.001471 | 0.001244 |
| to_string_test.test | RUN | 0.328763 | 1.146864 | 5.540208 | 0.001244 | 0.001443 | 0.001336 |
| cmp_vv_test.test | RUN | 0.221901 | 0.552525 | 0.629755 | 0.001261 | 0.001248 | 0.001065 |
| cross_test.test | RUN | 0.222366 | 0.502692 | 0.617556 | 0.001273 | 0.001235 | 0.001253 |
| div_eq_vs_test.test | RUN | 0.208417 | 0.461884 | 0.615569 | 0.001314 | 0.001239 | 0.001131 |
| div_vs_test.test | RUN | 0.222267 | 0.575986 | 0.640517 | 0.001368 | 0.001267 | 0.001184 |
| dot_vv_test.test | RUN | 0.213283 | 0.510232 | 0.605642 | 0.001427 | 0.001370 | 0.001195 |
| eq_vv_test.test | RUN | 0.229005 | 0.579586 | 0.678343 | 0.001239 | 0.001274 | 0.001116 |
| mag_v_test.test | RUN | 0.208526 | 0.462917 | 0.584332 | 0.001300 | 0.001166 | 0.001050 |
| mag_sqr_v_test.test | RUN | 0.205796 | 0.471758 | 0.557618 | 0.001220 | 0.001390 | 0.001112 |
| minus_v_test.test | RUN | 0.210191 | 0.550958 | 0.640486 | 0.001374 | 0.001466 | 0.001121 |
| minus_eq_vv_test.test | RUN | 0.207804 | 0.537682 | 0.619949 | 0.001208 | 0.001411 | 0.001056 |
| minus_vv_test.test | RUN | 0.220199 | 0.581295 | 0.631722 | 0.001379 | 0.001168 | 0.001114 |
| mul_eq_vs_test.test | RUN | 0.208934 | 0.467055 | 0.618928 | 0.001312 | 0.001319 | 0.001121 |
| mul_vs_test.test | RUN | 0.216963 | 0.578182 | 0.658170 | 0.001212 | 0.001310 | 0.001101 |
| mul_sv_test.test | RUN | 0.218743 | 0.579736 | 0.637463 | 0.001185 | 0.001302 | 0.001214 |
| mul_vm_test.test | RUN | 0.302309 | 1.025871 | 1.032736 | 0.001314 | 0.001172 | 0.001256 |
| normalize_v_test.test | RUN | 0.225169 | 0.710416 | 0.631432 | 0.001251 | 0.001251 | 0.001114 |
| plus_eq_vv_test.test | RUN | 0.207242 | 0.540819 | 0.624800 | 0.001545 | 0.001306 | 0.001292 |
| plus_vv_test.test | RUN | 0.219569 | 0.587596 | 0.638146 | 0.001185 | 0.001342 | 0.001149 |
| scalar_cast_v_test.test | RUN | 0.199905 | 0.429566 | 0.563409 | 0.001149 | 0.001173 | 0.001189 |
| vec_index_test.test | RUN | 0.177009 | 0.441325 | 0.514744 | 0.001328 | 0.001163 | 0.001176 |
| vec_register_test.test | RUN | 0.118530 | 0.395428 | 0.368688 | 0.001475 | 0.001271 | 0.001219 |
| cmp_mm_test.test | RUN | 0.385905 | 1.284143 | 1.352437 | 0.001443 | 0.001218 | 0.001155 |
| determinant_test.test | RUN | 0.240241 | 0.643418 | 0.716748 | 0.001291 | 0.001241 | 0.001309 |
| div_eq_ms_test.test | RUN | 0.248795 | 0.593572 | 0.826835 | 0.001272 | 0.001211 | 0.001179 |
| div_ms_test.test | RUN | 0.287495 | 0.959102 | 1.001820 | 0.001292 | 0.001305 | 0.001177 |
| eq_mm_test.test | RUN | 0.362291 | 1.195866 | 1.292456 | 0.001324 | 0.001207 | 0.001115 |
| minus_m_test.test | RUN | 0.282064 | 0.943512 | 0.958626 | 0.001408 | 0.001269 | 0.001099 |
| minus_eq_mm_test.test | RUN | 0.271357 | 0.874204 | 0.906885 | 0.001224 | 0.001185 | 0.001160 |
| minus_mm_test.test | RUN | 0.302501 | 1.126427 | 1.042604 | 0.001347 | 0.001233 | 0.001164 |
| mul_eq_mm_test.test | RUN | 0.253044 | 0.812274 | 0.791777 | 0.001354 | 0.001253 | 0.001143 |
| mul_eq_ms_test.test | RUN | 0.245961 | 0.599232 | 0.812744 | 0.001186 | 0.001258 | 0.001135 |
| mul_mm_test.test | RUN | 0.376631 | 1.837270 | 1.333639 | 0.001228 | 0.001336 | 0.001133 |
| mul_ms_test.test | RUN | 0.295759 | 0.972500 | 1.026962 | 0.001462 | 0.001266 | 0.001329 |
| mul_sm_test.test | RUN | 0.295818 | 0.955385 | 1.016845 | 0.001394 | 0.001390 | 0.001171 |
| mul_mv_test.test | RUN | 0.308688 | 1.025612 | 1.034318 | 0.001420 | 0.001327 | 0.001204 |
| inverse_m_test.test | RUN | 0.415331 | 1.901630 | 1.461856 | 0.001401 | 0.001301 | 0.001150 |
| plus_eq_mm_test.test | RUN | 0.275072 | 0.877130 | 0.905778 | 0.001460 | 0.001275 | 0.001176 |
| plus_mm_test.test | RUN | 0.301472 | 1.109656 | 1.053757 | 0.001179 | 0.001261 | 0.001180 |
| scalar_cast_m_test.test | RUN | 0.236326 | 0.500533 | 0.658575 | 0.001328 | 0.001347 | 0.001139 |
| mat_index_test.test | RUN | 0.191774 | 0.478494 | 0.568816 | 0.001330 | 0.001306 | 0.001384 |
| cmp_qq_test.test | RUN | 0.201569 | 0.440865 | 0.551872 | 0.001488 | 0.001375 | 0.001052 |
| conjugate_test.test | RUN | 0.198755 | 0.453847 | 0.562721 | 0.001305 | 0.001280 | 0.001245 |
| normalize_q_test.test | RUN | 0.204139 | 0.509396 | 0.585878 | 0.001243 | 0.001339 | 0.001353 |
| div_eq_qs_test.test | RUN | 0.208822 | 0.425831 | 0.558946 | 0.001326 | 0.001396 | 0.001277 |
| div_qs_test.test | RUN | 0.209275 | 0.463069 | 0.573987 | 0.001191 | 0.001182 | 0.001399 |
| dot_qq_test.test | RUN | 0.207734 | 0.438841 | 0.577031 | 0.001255 | 0.001269 | 0.001144 |
| eq_qq_test.test | RUN | 0.204634 | 0.467962 | 0.574693 | 0.001173 | 0.001180 | 0.001261 |
| inverse_q_test.test | RUN | 0.252041 | 0.609301 | 0.733074 | 0.001300 | 0.001373 | 0.001290 |
| mag_q_test.test | RUN | 0.202899 | 0.448061 | 0.549320 | 0.001386 | 0.001337 | 0.001180 |
| mag_sqr_q_test.test | RUN | 0.204035 | 0.446048 | 0.558552 | 0.001481 | 0.001407 | 0.001252 |
| minus_q_test.test | RUN | 0.206142 | 0.449273 | 0.568032 | 0.001273 | 0.001181 | 0.001191 |
| minus_eq_qq_test.test | RUN | 0.201802 | 0.447722 | 0.563994 | 0.001279 | 0.001230 | 0.001160 |
| minus_qq_test.test | RUN | 0.202801 | 0.462504 | 0.565555 | 0.001536 | 0.001228 | 0.001278 |
| mul_eq_qs_test.test | RUN | 0.202439 | 0.429454 | 0.552998 | 0.001252 | 0.001199 | 0.001183 |
| mul_qs_test.test | RUN | 0.203020 | 0.451782 | 0.567963 | 0.001311 | 0.001334 | 0.001115 |
| mul_qv_test.test | RUN | 0.257504 | 0.619243 | 0.734726 | 0.001464 | 0.001349 | 0.001224 |
| mul_qq_test.test | RUN | 0.245207 | 0.628670 | 0.708804 | 0.001321 | 0.001222 | 0.001252 |
| mul_eq_qq_test.test | RUN | 0.243493 | 0.629043 | 0.696880 | 0.001288 | 0.001153 | 0.001166 |
| plus_eq_qq_test.test | RUN | 0.207258 | 0.449386 | 0.555934 | 0.001366 | 0.001323 | 0.001130 |
| plus_qq_test.test | RUN | 0.207550 | 0.460454 | 0.555747 | 0.001205 | 0.001270 | 0.001083 |
| scalar_cast_q_test.test | RUN | 0.201081 | 0.431038 | 0.551178 | 0.001344 | 0.001346 | 0.001073 |
| slerp_test.test | RUN | 0.217477 | 0.899355 | 0.673919 | 0.014730 | 0.012786 | 0.013288 |
| convert_to_test.test | RUN | 0.304675 | 0.815938 | 1.058182 | 0.001532 | 0.001265 | 0.001240 |
| rot_mat_test.test | RUN | 0.550525 | 3.780756 | 3.290250 | 0.032893 | 0.030179 | 0.034083 |
| rot_quat_test.test | RUN | 0.254780 | 0.746954 | 0.717663 | 0.001457 | 0.001424 | 0.001174 |
| rotx_mat_test.test | RUN | 0.272820 | 0.987730 | 0.968822 | 0.001430 | 0.001443 | 0.001203 |
| rotx_quat_test.test | RUN | 0.246886 | 0.623944 | 0.679263 | 0.001355 | 0.001294 | 0.001118 |
| roty_mat_test.test | RUN | 0.273105 | 0.986243 | 0.952222 | 0.001401 | 0.001373 | 0.001143 |
| roty_quat_test.test | RUN | 0.242065 | 0.626927 | 0.643180 | 0.001165 | 0.001303 | 0.001103 |
| rotz_mat_test.test | RUN | 0.281953 | 1.123328 | 1.022852 | 0.001215 | 0.001273 | 0.001225 |
| rotz_quat_test.test | RUN | 0.241231 | 0.616486 | 0.693808 | 0.001423 | 0.001195 | 0.001222 |
| zero_vec_test.test | RUN | 0.212601 | 0.538519 | 0.574964 | 0.001467 | 0.001262 | 0.001134 |
| zero_mat_test.test | RUN | 0.258063 | 0.893626 | 0.860020 | 0.001217 | 0.001183 | 0.001221 |
| zero_quat_test.test | RUN | 0.201279 | 0.448913 | 0.535431 | 0.001218 | 0.001340 | 0.001284 |
| identity_mat_test.test | RUN | 0.237635 | 0.655559 | 0.728141 | 0.001411 | 0.001565 | 0.001149 |
| identity_quat_test.test | RUN | 0.206279 | 0.440477 | 0.557762 | 0.001290 | 0.001335 | 0.001289 |
| col_test.test | RUN | 0.388231 | 1.411733 | 1.615272 | 0.001239 | 0.001198 | 0.001058 |
| col_mat_test.test | RUN | 0.251578 | 0.624548 | 0.761893 | 0.001324 | 0.001369 | 0.001128 |
| neg_col_test.test | RUN | 0.284066 | 0.881601 | 0.969645 | 0.001268 | 0.001362 | 0.001197 |
| neg_row_test.test | RUN | 0.290281 | 0.900666 | 0.971674 | 0.001362 | 0.001291 | 0.001123 |
| del_col_test.test | RUN | 0.295767 | 0.990031 | 1.010095 | 0.001498 | 0.001419 | 0.001294 |
| del_row_test.test | RUN | 0.296358 | 0.975704 | 1.003638 | 0.001426 | 0.001289 | 0.001196 |
| del_row_col_test.test | RUN | 0.426423 | 1.819463 | 1.837269 | 0.001506 | 0.001302 | 0.001045 |
| swap_cols_test.test | RUN | 0.533189 | 2.436295 | 2.279199 | 0.001317 | 0.001428 | 0.001240 |
| swap_rows_test.test | RUN | 0.552263 | 2.555529 | 2.283847 | 0.001403 | 0.001316 | 0.001244 |
| diag_test.test | RUN | 0.262267 | 0.645666 | 0.873561 | 0.001283 | 0.001310 | 0.001345 |
| diag_mat_test.test | RUN | 0.262497 | 0.638709 | 0.775484 | 0.001368 | 0.001502 | 0.001241 |
| row_test.test | RUN | 0.386951 | 1.413832 | 1.590791 | 0.001293 | 0.001306 | 0.001244 |
| row_mat_test.test | RUN | 0.253063 | 0.606724 | 0.753988 | 0.001253 | 0.001202 | 0.001362 |
| transpose_test.test | RUN | 0.299913 | 0.944308 | 1.018439 | 0.001131 | 0.001210 | 0.001148 |
| translation_test.test | RUN | 0.235043 | 0.596951 | 0.762235 | 0.001161 | 0.001383 | 0.001161 |
| translation_mat_test.test | RUN | 0.260354 | 0.605432 | 0.817716 | 0.001298 | 0.001203 | 0.001165 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.086391 | 0.170072 | 0.226055 | — | — | — |
| swizzle2_test2.test | RUN | 0.108175 | 0.258809 | 0.314456 | 0.001132 | 0.001289 | 0.001110 |
| swizzle2_test3.test | RUN | 0.108507 | 0.257133 | 0.307501 | 0.001394 | 0.001170 | 0.001072 |
| swizzle2_test4.test | RUN | 0.108374 | 0.256892 | 0.312335 | 0.001405 | 0.001222 | 0.001124 |
| swizzle2_test.test | RUN | 0.340410 | 0.701725 | 0.982978 | 0.001409 | 0.001326 | 0.001261 |
| swizzle3_test2.test | RUN | 0.121082 | 0.273410 | 0.346319 | 0.001481 | 0.001239 | 0.001156 |
| swizzle3_test3.test | RUN | 0.122018 | 0.274789 | 0.343681 | 0.001367 | 0.001130 | 0.001100 |
| swizzle3_test4.test | RUN | 0.122366 | 0.275486 | 0.344733 | 0.001570 | 0.001247 | 0.001175 |
| swizzle3_test.test | RUN | 0.343775 | 0.709401 | 0.978826 | 0.001548 | 0.001232 | 0.001331 |
| swizzle4_test2.test | RUN | 0.202345 | 0.381270 | 0.552478 | 0.001179 | 0.001260 | 0.001135 |
| swizzle4_test3.test | RUN | 0.200476 | 0.398897 | 0.553725 | 0.001213 | 0.001229 | 0.001140 |
| swizzle4_test4.test | RUN | 0.204687 | 0.386613 | 0.542551 | 0.001322 | 0.001267 | 0.001131 |
| swizzle4_test.test | RUN | 0.341310 | 0.777148 | 1.000410 | 0.001260 | 0.001355 | 0.001233 |
| deduce_scalar_test.test | COMPILE | 0.017537 | 0.039444 | 0.054361 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.129467 | 0.304843 | 0.367470 | 0.001327 | 0.001336 | 0.001165 |
| deduce_scalar_mv_test.test | RUN | 0.157419 | 0.342757 | 0.434833 | 0.001248 | 0.001147 | 0.001147 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.013750 | 0.024674 | 0.042071 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.015441 | 0.034178 | 0.047795 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.015532 | 0.032484 | 0.047670 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.015688 | 0.032426 | 0.048208 | — | — | — |
| interop_test.test | RUN | 0.162476 | 0.445522 | 0.635115 | 0.000532 | 0.000554 | 0.001116 |
| transform_test.test | RUN | 0.308523 | 0.578805 | 0.887146 | 0.000956 | 0.000905 | 0.000931 |
| projection_test.test | RUN | 0.183812 | 0.506741 | 0.479046 | 0.000966 | 0.000923 | 0.000897 |
| scalar_traits_test.test | COMPILE | 0.016030 | 0.034830 | 0.051086 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977× | 0.974×, 0.981× | 0.995× |
| clang | 1.023× | 1.024×, 1.022× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.000784s | 0.000778s | 0.000774s | byte equality observed |
| access_q_test.test | 10 | 0.000768s | 0.000790s | 0.000773s | byte equality observed |
| access_v_test.test | 10 | 0.000795s | 0.000829s | 0.000791s | byte equality observed |
| assign_test.test | 10 | 0.000822s | 0.000813s | 0.000779s | byte equality observed |
| cmp_mm_test.test | 10 | 0.000811s | 0.000830s | 0.000802s | byte equality observed |
| cmp_qq_test.test | 10 | 0.000787s | 0.000805s | 0.000803s | byte equality observed |
| cmp_vv_test.test | 10 | 0.000790s | 0.000770s | 0.000801s | byte equality observed |
| col_mat_test.test | 10 | 0.000807s | 0.000793s | 0.000797s | byte equality observed |
| col_test.test | 10 | 0.000794s | 0.000783s | 0.000789s | byte equality observed |
| conjugate_test.test | 10 | 0.000781s | 0.000791s | 0.000798s | byte equality observed |
| convert_to_test.test | 10 | 0.000800s | 0.000804s | 0.000791s | byte equality observed |
| cross_test.test | 10 | 0.000807s | 0.000833s | 0.000807s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.000788s | 0.000804s | 0.000815s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.000805s | 0.000770s | 0.000830s | byte equality observed |
| del_col_test.test | 10 | 0.000814s | 0.000776s | 0.000845s | byte equality observed |
| del_row_col_test.test | 10 | 0.000777s | 0.000819s | 0.000828s | byte equality observed |
| del_row_test.test | 10 | 0.000794s | 0.000805s | 0.000816s | byte equality observed |
| determinant_test.test | 10 | 0.000791s | 0.000819s | 0.000840s | byte equality observed |
| diag_mat_test.test | 10 | 0.000774s | 0.000803s | 0.000823s | byte equality observed |
| diag_test.test | 10 | 0.000781s | 0.000786s | 0.000810s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.000770s | 0.000778s | 0.000800s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.000787s | 0.000792s | 0.000806s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.000779s | 0.000816s | 0.000777s | byte equality observed |
| div_ms_test.test | 10 | 0.000776s | 0.000794s | 0.000792s | byte equality observed |
| div_qs_test.test | 10 | 0.000777s | 0.000786s | 0.000766s | byte equality observed |
| div_vs_test.test | 10 | 0.000786s | 0.000780s | 0.000794s | byte equality observed |
| dot_qq_test.test | 10 | 0.000794s | 0.000769s | 0.000802s | byte equality observed |
| dot_vv_test.test | 10 | 0.000805s | 0.000806s | 0.000819s | byte equality observed |
| eq_mm_test.test | 10 | 0.000805s | 0.000828s | 0.000781s | byte equality observed |
| eq_qq_test.test | 10 | 0.000799s | 0.000818s | 0.000771s | byte equality observed |
| eq_vv_test.test | 10 | 0.000784s | 0.000817s | 0.000765s | byte equality observed |
| identity_mat_test.test | 10 | 0.000787s | 0.000776s | 0.000767s | byte equality observed |
| identity_quat_test.test | 10 | 0.000769s | 0.000772s | 0.000773s | byte equality observed |
| interop_test.test | 10 | 0.000364s | 0.000361s | 0.000795s | byte equality observed |
| inverse_m_test.test | 10 | 0.000818s | 0.000809s | 0.000812s | byte equality observed |
| inverse_q_test.test | 10 | 0.000782s | 0.000765s | 0.000757s | byte equality observed |
| mag_q_test.test | 10 | 0.000783s | 0.000764s | 0.000795s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.000794s | 0.000813s | 0.000798s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.000766s | 0.000782s | 0.000810s | byte equality observed |
| mag_v_test.test | 10 | 0.000806s | 0.000772s | 0.000810s | byte equality observed |
| mat_index_test.test | 10 | 0.000820s | 0.000815s | 0.000818s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.000817s | 0.000791s | 0.000831s | byte equality observed |
| mat_traits_std_array_test.test | 9 | 0.000771s | 0.000763s | 0.000785s | byte equality observed |
| math_test.test | 10 | 0.001182s | 0.001160s | 0.001062s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.000777s | 0.000783s | 0.000783s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.000782s | 0.000749s | 0.000775s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.000803s | 0.000760s | 0.000795s | byte equality observed |
| minus_m_test.test | 10 | 0.000787s | 0.000765s | 0.000772s | byte equality observed |
| minus_mm_test.test | 10 | 0.000772s | 0.000788s | 0.000793s | byte equality observed |
| minus_q_test.test | 10 | 0.000774s | 0.000782s | 0.000785s | byte equality observed |
| minus_qq_test.test | 10 | 0.000775s | 0.000802s | 0.000774s | byte equality observed |
| minus_v_test.test | 10 | 0.000792s | 0.000788s | 0.000786s | byte equality observed |
| minus_vv_test.test | 10 | 0.000776s | 0.000790s | 0.000784s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.000784s | 0.000784s | 0.000773s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.000788s | 0.000751s | 0.000801s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.000794s | 0.000792s | 0.000784s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.000802s | 0.000760s | 0.000784s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.000790s | 0.000787s | 0.000763s | byte equality observed |
| mul_mm_test.test | 10 | 0.000797s | 0.000805s | 0.000796s | byte equality observed |
| mul_ms_test.test | 10 | 0.000781s | 0.000792s | 0.000780s | byte equality observed |
| mul_mv_test.test | 10 | 0.000780s | 0.000784s | 0.000791s | byte equality observed |
| mul_qq_test.test | 10 | 0.000787s | 0.000789s | 0.000801s | byte equality observed |
| mul_qs_test.test | 10 | 0.000765s | 0.000800s | 0.000808s | byte equality observed |
| mul_qv_test.test | 10 | 0.000785s | 0.000808s | 0.000801s | byte equality observed |
| mul_sm_test.test | 10 | 0.000787s | 0.000814s | 0.000793s | byte equality observed |
| mul_sv_test.test | 10 | 0.000779s | 0.000777s | 0.000791s | byte equality observed |
| mul_vm_test.test | 10 | 0.000793s | 0.000787s | 0.000798s | byte equality observed |
| mul_vs_test.test | 10 | 0.000783s | 0.000784s | 0.000788s | byte equality observed |
| neg_col_test.test | 10 | 0.000790s | 0.000770s | 0.000770s | byte equality observed |
| neg_row_test.test | 10 | 0.000820s | 0.000801s | 0.000794s | byte equality observed |
| normalize_q_test.test | 10 | 0.000795s | 0.000806s | 0.000798s | byte equality observed |
| normalize_v_test.test | 10 | 0.000770s | 0.000829s | 0.000769s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.000760s | 0.000816s | 0.000786s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.000761s | 0.000805s | 0.000786s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.000781s | 0.000776s | 0.000781s | byte equality observed |
| plus_mm_test.test | 10 | 0.000809s | 0.000794s | 0.000788s | byte equality observed |
| plus_qq_test.test | 10 | 0.000820s | 0.000772s | 0.000760s | byte equality observed |
| plus_vv_test.test | 10 | 0.000783s | 0.000765s | 0.000796s | byte equality observed |
| projection_test.test | 10 | 0.000817s | 0.000778s | 0.000788s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.000798s | 0.000811s | 0.000771s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.000789s | 0.000783s | 0.000741s | byte equality observed |
| rot_mat_test.test | 1 | 0.023370s | 0.022281s | 0.026309s | byte equality observed |
| rot_quat_test.test | 10 | 0.000742s | 0.000740s | 0.000751s | byte equality observed |
| rotx_mat_test.test | 10 | 0.000721s | 0.000743s | 0.000728s | byte equality observed |
| rotx_quat_test.test | 10 | 0.000805s | 0.000767s | 0.000784s | byte equality observed |
| roty_mat_test.test | 10 | 0.000841s | 0.000792s | 0.000842s | byte equality observed |
| roty_quat_test.test | 10 | 0.000812s | 0.000794s | 0.000791s | byte equality observed |
| rotz_mat_test.test | 10 | 0.000825s | 0.000816s | 0.000813s | byte equality observed |
| rotz_quat_test.test | 10 | 0.000816s | 0.000797s | 0.000821s | byte equality observed |
| row_mat_test.test | 10 | 0.000764s | 0.000775s | 0.000798s | byte equality observed |
| row_test.test | 10 | 0.000810s | 0.000776s | 0.000814s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.000802s | 0.000763s | 0.000816s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.000786s | 0.000791s | 0.000809s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.000779s | 0.000798s | 0.000798s | byte equality observed |
| slerp_test.test | 2 | 0.010895s | 0.009399s | 0.009749s | byte equality observed |
| swap_cols_test.test | 10 | 0.000732s | 0.000729s | 0.000705s | byte equality observed |
| swap_rows_test.test | 10 | 0.000731s | 0.000774s | 0.000751s | byte equality observed |
| swizzle2_test.test | 10 | 0.000781s | 0.000773s | 0.000801s | byte equality observed |
| swizzle2_test2.test | 10 | 0.000795s | 0.000796s | 0.000793s | byte equality observed |
| swizzle2_test3.test | 10 | 0.000799s | 0.000804s | 0.000779s | byte equality observed |
| swizzle2_test4.test | 10 | 0.000807s | 0.000781s | 0.000790s | byte equality observed |
| swizzle3_test.test | 10 | 0.000814s | 0.000784s | 0.000783s | byte equality observed |
| swizzle3_test2.test | 10 | 0.000804s | 0.000775s | 0.000781s | byte equality observed |
| swizzle3_test3.test | 10 | 0.000771s | 0.000770s | 0.000765s | byte equality observed |
| swizzle3_test4.test | 10 | 0.000792s | 0.000799s | 0.000785s | byte equality observed |
| swizzle4_test.test | 10 | 0.000792s | 0.000793s | 0.000768s | byte equality observed |
| swizzle4_test2.test | 10 | 0.000786s | 0.000789s | 0.000800s | byte equality observed |
| swizzle4_test3.test | 10 | 0.000797s | 0.000772s | 0.000779s | byte equality observed |
| swizzle4_test4.test | 10 | 0.000783s | 0.000788s | 0.000792s | byte equality observed |
| to_string_test.test | 10 | 0.000807s | 0.000787s | 0.000809s | byte equality observed |
| transform_test.test | 10 | 0.000779s | 0.000767s | 0.000794s | byte equality observed |
| translation_mat_test.test | 10 | 0.000773s | 0.000782s | 0.000817s | byte equality observed |
| translation_test.test | 10 | 0.000781s | 0.000798s | 0.000782s | byte equality observed |
| transpose_test.test | 10 | 0.000821s | 0.000793s | 0.000823s | byte equality observed |
| vec_index_test.test | 10 | 0.000813s | 0.000786s | 0.000817s | byte equality observed |
| vec_register_test.test | 10 | 0.000797s | 0.000781s | 0.000803s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.000795s | 0.000807s | 0.000802s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.000817s | 0.000813s | 0.000804s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.000809s | 0.000813s | 0.000797s | byte equality observed |
| zero_mat_test.test | 10 | 0.000809s | 0.000786s | 0.000804s | byte equality observed |
| zero_quat_test.test | 10 | 0.000806s | 0.000776s | 0.000783s | byte equality observed |
| zero_vec_test.test | 10 | 0.000804s | 0.000800s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
