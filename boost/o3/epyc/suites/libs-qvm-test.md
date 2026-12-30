# libs/qvm/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| math_test.test | RUN | 0.341273 | 0.814009 | 0.962033 | 0.002637 | 0.002863 | 0.002859 |
| mat_traits_array_test.test | RUN | 0.264096 | 0.788019 | 0.733347 | 0.002227 | 0.001838 | 0.001787 |
| mat_traits_std_array_test.test | RUN | 0.264362 | 0.617094 | 0.779021 | 0.001471 | 0.002040 | 0.001608 |
| vec_traits_array_test.test | RUN | 0.228840 | 0.637852 | 0.639935 | 0.001812 | 0.002110 | 0.001674 |
| vec_traits_gnuc_test.test | RUN | 0.407238 | 0.790500 | 1.248112 | 0.002099 | 0.002106 | 0.002219 |
| vec_traits_std_array_test.test | RUN | 0.224862 | 0.496213 | 0.640521 | 0.002159 | 0.002160 | 0.001672 |
| quat_traits_array_test.test | RUN | 0.229848 | 0.662435 | 0.595251 | 0.001956 | 0.001988 | 0.001915 |
| quat_traits_std_array_test.test | RUN | 0.229784 | 0.509021 | 0.587716 | 0.002024 | 0.002176 | 0.002118 |
| access_m_test.test | RUN | 0.348104 | 1.242760 | 1.349599 | 0.002378 | 0.002356 | 0.002374 |
| access_m_fail1.test | COMPILE_FAIL | 0.032557 | 0.053269 | 0.091028 | — | — | — |
| access_m_fail2.test | COMPILE_FAIL | 0.032802 | 0.056363 | 0.089515 | — | — | — |
| access_q_test.test | RUN | 0.287325 | 0.607217 | 0.822012 | 0.002148 | 0.002039 | 0.001997 |
| access_q_fail.test | COMPILE_FAIL | 0.025909 | 0.045159 | 0.092114 | — | — | — |
| access_v_test.test | RUN | 0.289142 | 0.662500 | 0.790410 | 0.001906 | 0.002194 | 0.002367 |
| access_v_fail1.test | COMPILE_FAIL | 0.022319 | 0.039624 | 0.077046 | — | — | — |
| access_v_fail2.test | COMPILE_FAIL | 0.022631 | 0.040291 | 0.068308 | — | — | — |
| assign_test.test | RUN | 0.450235 | 1.047589 | 1.397810 | 0.002074 | 0.002431 | 0.002474 |
| to_string_test.test | RUN | 0.532347 | 1.662460 | 8.356573 | 0.002164 | 0.001858 | 0.002517 |
| cmp_vv_test.test | RUN | 0.356824 | 0.813203 | 0.960548 | 0.002265 | 0.002086 | 0.002466 |
| cross_test.test | RUN | 0.355234 | 0.767131 | 1.013897 | 0.001981 | 0.002278 | 0.001892 |
| div_eq_vs_test.test | RUN | 0.351294 | 0.689965 | 0.971074 | 0.002056 | 0.001939 | 0.002420 |
| div_vs_test.test | RUN | 0.371440 | 0.856306 | 1.029622 | 0.002278 | 0.002196 | 0.002063 |
| dot_vv_test.test | RUN | 0.355716 | 0.795253 | 0.940250 | 0.001859 | 0.002090 | 0.002128 |
| eq_vv_test.test | RUN | 0.370662 | 0.858786 | 1.067691 | 0.001970 | 0.002344 | 0.002207 |
| mag_v_test.test | RUN | 0.348893 | 0.720903 | 0.945489 | 0.002034 | 0.002327 | 0.002538 |
| mag_sqr_v_test.test | RUN | 0.338561 | 0.714946 | 0.895695 | 0.002175 | 0.002516 | 0.002430 |
| minus_v_test.test | RUN | 0.359325 | 0.831737 | 1.019575 | 0.002056 | 0.002475 | 0.001918 |
| minus_eq_vv_test.test | RUN | 0.351644 | 0.815229 | 0.987239 | 0.002082 | 0.002064 | 0.002338 |
| minus_vv_test.test | RUN | 0.361928 | 0.895011 | 0.980807 | 0.002287 | 0.002142 | 0.002288 |
| mul_eq_vs_test.test | RUN | 0.334954 | 0.708038 | 0.989212 | 0.002385 | 0.002500 | 0.001881 |
| mul_vs_test.test | RUN | 0.357353 | 0.866295 | 1.001406 | 0.001914 | 0.002496 | 0.001736 |
| mul_sv_test.test | RUN | 0.356224 | 0.860367 | 1.039458 | 0.001534 | 0.002372 | 0.001800 |
| mul_vm_test.test | RUN | 0.478884 | 1.528007 | 1.507200 | 0.002179 | 0.002417 | 0.002316 |
| normalize_v_test.test | RUN | 0.359407 | 1.029019 | 1.097169 | 0.002194 | 0.002110 | 0.001956 |
| plus_eq_vv_test.test | RUN | 0.340751 | 0.804986 | 1.030563 | 0.002190 | 0.002374 | 0.002150 |
| plus_vv_test.test | RUN | 0.355326 | 0.892992 | 1.066779 | 0.001896 | 0.002586 | 0.001617 |
| scalar_cast_v_test.test | RUN | 0.336623 | 0.648333 | 0.957572 | 0.001970 | 0.002338 | 0.001876 |
| vec_index_test.test | RUN | 0.296283 | 0.667913 | 0.789300 | 0.002305 | 0.002524 | 0.001794 |
| vec_register_test.test | RUN | 0.192800 | 0.613305 | 0.606665 | 0.002404 | 0.002025 | 0.001752 |
| cmp_mm_test.test | RUN | 0.556533 | 1.891861 | 2.102547 | 0.002832 | 0.002423 | 0.002444 |
| determinant_test.test | RUN | 0.408581 | 0.995886 | 1.162909 | 0.002770 | 0.002451 | 0.001927 |
| div_eq_ms_test.test | RUN | 0.416497 | 0.902186 | 1.320892 | 0.002260 | 0.002026 | 0.002520 |
| div_ms_test.test | RUN | 0.478481 | 1.406030 | 1.561881 | 0.001943 | 0.002322 | 0.002301 |
| eq_mm_test.test | RUN | 0.550848 | 1.741277 | 1.958050 | 0.002498 | 0.002250 | 0.002148 |
| minus_m_test.test | RUN | 0.485900 | 1.410167 | 1.480227 | 0.002284 | 0.002350 | 0.002356 |
| minus_eq_mm_test.test | RUN | 0.464072 | 1.295147 | 1.410432 | 0.002034 | 0.002582 | 0.001665 |
| minus_mm_test.test | RUN | 0.498163 | 1.647809 | 1.680362 | 0.002590 | 0.002747 | 0.002454 |
| mul_eq_mm_test.test | RUN | 0.432835 | 1.212992 | 1.235121 | 0.002478 | 0.001902 | 0.001960 |
| mul_eq_ms_test.test | RUN | 0.440919 | 0.924006 | 1.323802 | 0.002110 | 0.001776 | 0.002439 |
| mul_mm_test.test | RUN | 0.635026 | 2.621084 | 2.083303 | 0.002231 | 0.002258 | 0.002131 |
| mul_ms_test.test | RUN | 0.506387 | 1.424077 | 1.580186 | 0.002403 | 0.002205 | 0.002350 |
| mul_sm_test.test | RUN | 0.517107 | 1.374741 | 1.593737 | 0.002466 | 0.002258 | 0.002336 |
| mul_mv_test.test | RUN | 0.519337 | 1.481980 | 1.605897 | 0.002514 | 0.002246 | 0.002248 |
| inverse_m_test.test | RUN | 0.672112 | 2.712408 | 2.204497 | 0.002197 | 0.002366 | 0.001962 |
| plus_eq_mm_test.test | RUN | 0.450952 | 1.297200 | 1.381147 | 0.002266 | 0.002406 | 0.002182 |
| plus_mm_test.test | RUN | 0.529799 | 1.645285 | 1.628508 | 0.002308 | 0.002652 | 0.002325 |
| scalar_cast_m_test.test | RUN | 0.408748 | 0.761870 | 1.033223 | 0.002458 | 0.002508 | 0.001979 |
| mat_index_test.test | RUN | 0.317813 | 0.725282 | 0.905388 | 0.001934 | 0.002219 | 0.002424 |
| cmp_qq_test.test | RUN | 0.343925 | 0.669941 | 0.892828 | 0.002466 | 0.002509 | 0.002374 |
| conjugate_test.test | RUN | 0.358601 | 0.694216 | 0.909466 | 0.002394 | 0.002288 | 0.001624 |
| normalize_q_test.test | RUN | 0.354473 | 0.745243 | 0.890368 | 0.002392 | 0.002535 | 0.002230 |
| div_eq_qs_test.test | RUN | 0.331520 | 0.687164 | 0.854356 | 0.001918 | 0.002349 | 0.002072 |
| div_qs_test.test | RUN | 0.340226 | 0.719987 | 0.939345 | 0.002265 | 0.002550 | 0.001897 |
| dot_qq_test.test | RUN | 0.364595 | 0.665976 | 0.940389 | 0.002379 | 0.002565 | 0.001781 |
| eq_qq_test.test | RUN | 0.358728 | 0.722608 | 0.883226 | 0.002386 | 0.002389 | 0.002155 |
| inverse_q_test.test | RUN | 0.402829 | 0.950414 | 1.135632 | 0.002021 | 0.002430 | 0.002128 |
| mag_q_test.test | RUN | 0.350259 | 0.684248 | 0.923768 | 0.002458 | 0.001968 | 0.001880 |
| mag_sqr_q_test.test | RUN | 0.341161 | 0.707268 | 0.925935 | 0.002536 | 0.002622 | 0.001658 |
| minus_q_test.test | RUN | 0.362077 | 0.714496 | 0.864159 | 0.002568 | 0.002214 | 0.002374 |
| minus_eq_qq_test.test | RUN | 0.370863 | 0.703551 | 0.890794 | 0.002334 | 0.002214 | 0.002060 |
| minus_qq_test.test | RUN | 0.364415 | 0.741137 | 0.928239 | 0.002502 | 0.001950 | 0.001994 |
| mul_eq_qs_test.test | RUN | 0.341980 | 0.660356 | 0.918859 | 0.002634 | 0.002388 | 0.001872 |
| mul_qs_test.test | RUN | 0.367735 | 0.720049 | 0.880876 | 0.002311 | 0.002402 | 0.001616 |
| mul_qv_test.test | RUN | 0.442108 | 0.948508 | 1.149914 | 0.002198 | 0.002043 | 0.002348 |
| mul_qq_test.test | RUN | 0.423399 | 0.983756 | 1.159238 | 0.002608 | 0.002020 | 0.001854 |
| mul_eq_qq_test.test | RUN | 0.415141 | 0.963842 | 1.121979 | 0.002301 | 0.002480 | 0.001701 |
| plus_eq_qq_test.test | RUN | 0.339872 | 0.698444 | 0.860590 | 0.002494 | 0.002027 | 0.002226 |
| plus_qq_test.test | RUN | 0.353690 | 0.704774 | 0.894968 | 0.002524 | 0.001699 | 0.002031 |
| scalar_cast_q_test.test | RUN | 0.355901 | 0.665803 | 0.909368 | 0.002533 | 0.001942 | 0.001944 |
| slerp_test.test | RUN | 0.372137 | 1.339865 | 1.091128 | 0.023610 | 0.019552 | 0.018213 |
| convert_to_test.test | RUN | 0.503211 | 1.235236 | 1.609527 | 0.002434 | 0.002542 | 0.001898 |
| rot_mat_test.test | RUN | 0.754695 | 5.346927 | 4.877761 | 0.063585 | 0.048045 | 0.041973 |
| rot_quat_test.test | RUN | 0.411603 | 1.097068 | 1.123765 | 0.002436 | 0.002450 | 0.002257 |
| rotx_mat_test.test | RUN | 0.453982 | 1.463093 | 1.489537 | 0.002256 | 0.002608 | 0.002276 |
| rotx_quat_test.test | RUN | 0.411654 | 0.943522 | 1.091117 | 0.002372 | 0.002596 | 0.001858 |
| roty_mat_test.test | RUN | 0.469864 | 1.459596 | 1.549017 | 0.002160 | 0.002537 | 0.002292 |
| roty_quat_test.test | RUN | 0.429125 | 0.937585 | 1.079592 | 0.002280 | 0.002592 | 0.002274 |
| rotz_mat_test.test | RUN | 0.453507 | 1.624439 | 1.424645 | 0.002175 | 0.002494 | 0.002197 |
| rotz_quat_test.test | RUN | 0.436731 | 0.951298 | 1.057791 | 0.002626 | 0.002096 | 0.002104 |
| zero_vec_test.test | RUN | 0.351477 | 0.836164 | 0.971191 | 0.003067 | 0.002436 | 0.002338 |
| zero_mat_test.test | RUN | 0.442560 | 1.358901 | 1.315321 | 0.002306 | 0.002450 | 0.002124 |
| zero_quat_test.test | RUN | 0.348780 | 0.717479 | 0.906951 | 0.002289 | 0.002284 | 0.002040 |
| identity_mat_test.test | RUN | 0.431194 | 0.993533 | 1.111478 | 0.002494 | 0.002138 | 0.002044 |
| identity_quat_test.test | RUN | 0.336574 | 0.671321 | 0.876970 | 0.002422 | 0.002516 | 0.002275 |
| col_test.test | RUN | 0.673218 | 2.131484 | 2.453414 | 0.002526 | 0.002700 | 0.002188 |
| col_mat_test.test | RUN | 0.440449 | 1.009372 | 1.148393 | 0.002680 | 0.002722 | 0.002292 |
| neg_col_test.test | RUN | 0.496998 | 1.325800 | 1.534651 | 0.002214 | 0.002488 | 0.001579 |
| neg_row_test.test | RUN | 0.520012 | 1.356472 | 1.479368 | 0.002492 | 0.002108 | 0.002242 |
| del_col_test.test | RUN | 0.508638 | 1.432028 | 1.557520 | 0.002642 | 0.002386 | 0.002184 |
| del_row_test.test | RUN | 0.501061 | 1.443688 | 1.541608 | 0.002642 | 0.002667 | 0.002162 |
| del_row_col_test.test | RUN | 0.688066 | 2.765285 | 3.017681 | 0.002528 | 0.002235 | 0.002150 |
| swap_cols_test.test | RUN | 0.849905 | 3.663821 | 3.617189 | 0.002388 | 0.002452 | 0.002112 |
| swap_rows_test.test | RUN | 0.905545 | 3.880391 | 3.569676 | 0.002582 | 0.002516 | 0.002218 |
| diag_test.test | RUN | 0.443420 | 0.988809 | 1.337784 | 0.002445 | 0.002488 | 0.002088 |
| diag_mat_test.test | RUN | 0.474195 | 0.976119 | 1.193029 | 0.002323 | 0.002214 | 0.001914 |
| row_test.test | RUN | 0.663281 | 2.102820 | 2.439913 | 0.002422 | 0.002618 | 0.002544 |
| row_mat_test.test | RUN | 0.449939 | 0.950415 | 1.245949 | 0.002592 | 0.002584 | 0.002326 |
| transpose_test.test | RUN | 0.516555 | 1.446238 | 1.611313 | 0.002116 | 0.002602 | 0.001866 |
| translation_test.test | RUN | 0.416107 | 0.934387 | 1.252513 | 0.002347 | 0.002197 | 0.002356 |
| translation_mat_test.test | RUN | 0.461597 | 0.934261 | 1.248952 | 0.002202 | 0.002221 | 0.002218 |
| swizzle_const_fail.test | COMPILE_FAIL | 0.151685 | 0.290377 | 0.334113 | — | — | — |
| swizzle2_test2.test | RUN | 0.189118 | 0.398956 | 0.505584 | 0.002059 | 0.002090 | 0.001893 |
| swizzle2_test3.test | RUN | 0.191425 | 0.379373 | 0.498584 | 0.002201 | 0.002308 | 0.001861 |
| swizzle2_test4.test | RUN | 0.200684 | 0.394383 | 0.495889 | 0.002070 | 0.002322 | 0.001344 |
| swizzle2_test.test | RUN | 0.574821 | 1.134424 | 1.613272 | 0.002336 | 0.002431 | 0.002449 |
| swizzle3_test2.test | RUN | 0.208411 | 0.424519 | 0.557859 | 0.002130 | 0.002399 | 0.002016 |
| swizzle3_test3.test | RUN | 0.207821 | 0.404507 | 0.555416 | 0.002572 | 0.002185 | 0.001822 |
| swizzle3_test4.test | RUN | 0.215567 | 0.448539 | 0.565474 | 0.002446 | 0.002298 | 0.001832 |
| swizzle3_test.test | RUN | 0.574578 | 1.117121 | 1.676089 | 0.002602 | 0.002204 | 0.002367 |
| swizzle4_test2.test | RUN | 0.350397 | 0.600944 | 0.943129 | 0.002042 | 0.002432 | 0.002388 |
| swizzle4_test3.test | RUN | 0.344053 | 0.610466 | 0.991352 | 0.002310 | 0.002162 | 0.001964 |
| swizzle4_test4.test | RUN | 0.355996 | 0.645157 | 0.889520 | 0.002372 | 0.002336 | 0.002390 |
| swizzle4_test.test | RUN | 0.603709 | 1.245225 | 1.687398 | 0.002046 | 0.002374 | 0.002137 |
| deduce_scalar_test.test | COMPILE | 0.030532 | 0.060476 | 0.098715 | — | — | — |
| deduce_scalar_mq_test.test | RUN | 0.231995 | 0.466956 | 0.566982 | 0.002145 | 0.002223 | 0.001724 |
| deduce_scalar_mv_test.test | RUN | 0.270963 | 0.534803 | 0.757520 | 0.002422 | 0.002502 | 0.002028 |
| deduce_scalar_fail.test | COMPILE_FAIL | 0.024380 | 0.041855 | 0.068430 | — | — | — |
| deduce_mat_test.test | COMPILE | 0.027625 | 0.055446 | 0.074164 | — | — | — |
| deduce_quat_test.test | COMPILE | 0.024849 | 0.055195 | 0.076566 | — | — | — |
| deduce_vec_test.test | COMPILE | 0.026202 | 0.051166 | 0.072997 | — | — | — |
| interop_test.test | RUN | 0.281652 | 0.587248 | 1.076795 | 0.000840 | 0.000897 | 0.001714 |
| transform_test.test | RUN | 0.551431 | 0.998700 | 1.521908 | 0.002062 | 0.001748 | 0.001657 |
| projection_test.test | RUN | 0.412705 | 0.724436 | 0.787748 | 0.002012 | 0.001862 | 0.001694 |
| scalar_traits_test.test | COMPILE | 0.030187 | 0.053649 | 0.085938 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 1.006×, 0.980× | 0.989× |
| clang | 0.931×† | 0.942×, 0.919× | 0.946× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| access_m_test.test | 10 | 0.001126s | 0.001220s | 0.001128s | byte equality observed |
| access_q_test.test | 10 | 0.001121s | 0.001191s | 0.001165s | byte equality observed |
| access_v_test.test | 10 | 0.001145s | 0.001218s | 0.001125s | byte equality observed |
| assign_test.test | 10 | 0.001117s | 0.001222s | 0.001108s | byte equality observed |
| cmp_mm_test.test | 10 | 0.001151s | 0.001279s | 0.001157s | byte equality observed |
| cmp_qq_test.test | 10 | 0.001129s | 0.001195s | 0.001122s | byte equality observed |
| cmp_vv_test.test | 10 | 0.001143s | 0.001175s | 0.001114s | byte equality observed |
| col_mat_test.test | 10 | 0.001119s | 0.001192s | 0.001108s | byte equality observed |
| col_test.test | 10 | 0.001150s | 0.001212s | 0.001109s | byte equality observed |
| conjugate_test.test | 10 | 0.001175s | 0.001240s | 0.001135s | byte equality observed |
| convert_to_test.test | 10 | 0.001160s | 0.001187s | 0.001116s | byte equality observed |
| cross_test.test | 10 | 0.001161s | 0.001222s | 0.001104s | byte equality observed |
| deduce_scalar_mq_test.test | 10 | 0.001170s | 0.001240s | 0.001141s | byte equality observed |
| deduce_scalar_mv_test.test | 10 | 0.001198s | 0.001206s | 0.001138s | byte equality observed |
| del_col_test.test | 10 | 0.001179s | 0.001238s | 0.001171s | byte equality observed |
| del_row_col_test.test | 10 | 0.001192s | 0.001230s | 0.001195s | byte equality observed |
| del_row_test.test | 10 | 0.001174s | 0.001193s | 0.001141s | byte equality observed |
| determinant_test.test | 10 | 0.001237s | 0.001208s | 0.001203s | byte equality observed |
| diag_mat_test.test | 10 | 0.001174s | 0.001186s | 0.001134s | byte equality observed |
| diag_test.test | 10 | 0.001154s | 0.001151s | 0.001117s | byte equality observed |
| div_eq_ms_test.test | 10 | 0.001170s | 0.001158s | 0.001143s | byte equality observed |
| div_eq_qs_test.test | 10 | 0.001164s | 0.001134s | 0.001113s | byte equality observed |
| div_eq_vs_test.test | 10 | 0.001231s | 0.001105s | 0.001125s | byte equality observed |
| div_ms_test.test | 10 | 0.001248s | 0.001154s | 0.001140s | byte equality observed |
| div_qs_test.test | 10 | 0.001241s | 0.001133s | 0.001131s | byte equality observed |
| div_vs_test.test | 10 | 0.001208s | 0.001126s | 0.001164s | byte equality observed |
| dot_qq_test.test | 10 | 0.001172s | 0.001209s | 0.001183s | byte equality observed |
| dot_vv_test.test | 10 | 0.001181s | 0.001200s | 0.001165s | byte equality observed |
| eq_mm_test.test | 10 | 0.001227s | 0.001148s | 0.001144s | byte equality observed |
| eq_qq_test.test | 10 | 0.001192s | 0.001139s | 0.001133s | byte equality observed |
| eq_vv_test.test | 10 | 0.001210s | 0.001169s | 0.001110s | byte equality observed |
| identity_mat_test.test | 10 | 0.001222s | 0.001141s | 0.001147s | byte equality observed |
| identity_quat_test.test | 10 | 0.001219s | 0.001209s | 0.001203s | byte equality observed |
| interop_test.test | 10 | 0.000555s | 0.000538s | 0.001120s | byte equality observed |
| inverse_m_test.test | 10 | 0.001317s | 0.001215s | 0.001181s | byte equality observed |
| inverse_q_test.test | 10 | 0.001222s | 0.001181s | 0.001128s | byte equality observed |
| mag_q_test.test | 10 | 0.001205s | 0.001169s | 0.001131s | byte equality observed |
| mag_sqr_q_test.test | 10 | 0.001228s | 0.001193s | 0.001122s | byte equality observed |
| mag_sqr_v_test.test | 10 | 0.001225s | 0.001162s | 0.001109s | byte equality observed |
| mag_v_test.test | 10 | 0.001227s | 0.001176s | 0.001119s | byte equality observed |
| mat_index_test.test | 10 | 0.001178s | 0.001183s | 0.001165s | byte equality observed |
| mat_traits_array_test.test | 10 | 0.001165s | 0.001222s | 0.001145s | byte equality observed |
| mat_traits_std_array_test.test | 10 | 0.001116s | 0.001146s | 0.001151s | byte equality observed |
| math_test.test | 10 | 0.001784s | 0.001668s | 0.001548s | byte equality observed |
| minus_eq_mm_test.test | 10 | 0.001139s | 0.001142s | 0.001117s | byte equality observed |
| minus_eq_qq_test.test | 10 | 0.001173s | 0.001156s | 0.001147s | byte equality observed |
| minus_eq_vv_test.test | 10 | 0.001177s | 0.001158s | 0.001167s | byte equality observed |
| minus_m_test.test | 10 | 0.001213s | 0.001139s | 0.001119s | byte equality observed |
| minus_mm_test.test | 10 | 0.001198s | 0.001195s | 0.001135s | byte equality observed |
| minus_q_test.test | 10 | 0.001268s | 0.001176s | 0.001124s | byte equality observed |
| minus_qq_test.test | 10 | 0.001185s | 0.001216s | 0.001133s | byte equality observed |
| minus_v_test.test | 10 | 0.001182s | 0.001221s | 0.001108s | byte equality observed |
| minus_vv_test.test | 10 | 0.001175s | 0.001252s | 0.001165s | byte equality observed |
| mul_eq_mm_test.test | 10 | 0.001156s | 0.001265s | 0.001148s | byte equality observed |
| mul_eq_ms_test.test | 10 | 0.001135s | 0.001254s | 0.001133s | byte equality observed |
| mul_eq_qq_test.test | 10 | 0.001202s | 0.001301s | 0.001148s | byte equality observed |
| mul_eq_qs_test.test | 10 | 0.001175s | 0.001226s | 0.001120s | byte equality observed |
| mul_eq_vs_test.test | 10 | 0.001132s | 0.001267s | 0.001149s | byte equality observed |
| mul_mm_test.test | 10 | 0.001125s | 0.001271s | 0.001145s | byte equality observed |
| mul_ms_test.test | 10 | 0.001174s | 0.001254s | 0.001146s | byte equality observed |
| mul_mv_test.test | 10 | 0.001161s | 0.001275s | 0.001128s | byte equality observed |
| mul_qq_test.test | 10 | 0.001215s | 0.001322s | 0.001147s | byte equality observed |
| mul_qs_test.test | 10 | 0.001204s | 0.001304s | 0.001119s | byte equality observed |
| mul_qv_test.test | 10 | 0.001178s | 0.001316s | 0.001132s | byte equality observed |
| mul_sm_test.test | 10 | 0.001201s | 0.001293s | 0.001110s | byte equality observed |
| mul_sv_test.test | 10 | 0.001156s | 0.001306s | 0.001138s | byte equality observed |
| mul_vm_test.test | 10 | 0.001197s | 0.001327s | 0.001136s | byte equality observed |
| mul_vs_test.test | 10 | 0.001150s | 0.001313s | 0.001127s | byte equality observed |
| neg_col_test.test | 10 | 0.001147s | 0.001315s | 0.001145s | byte equality observed |
| neg_row_test.test | 10 | 0.001150s | 0.001287s | 0.001210s | byte equality observed |
| normalize_q_test.test | 10 | 0.001194s | 0.001290s | 0.001209s | byte equality observed |
| normalize_v_test.test | 10 | 0.001228s | 0.001309s | 0.001182s | byte equality observed |
| plus_eq_mm_test.test | 10 | 0.001197s | 0.001324s | 0.001193s | byte equality observed |
| plus_eq_qq_test.test | 10 | 0.001186s | 0.001289s | 0.001185s | byte equality observed |
| plus_eq_vv_test.test | 10 | 0.001200s | 0.001307s | 0.001210s | byte equality observed |
| plus_mm_test.test | 10 | 0.001231s | 0.001312s | 0.001176s | byte equality observed |
| plus_qq_test.test | 10 | 0.001199s | 0.001294s | 0.001166s | byte equality observed |
| plus_vv_test.test | 10 | 0.001188s | 0.001299s | 0.001241s | byte equality observed |
| projection_test.test | 10 | 0.001235s | 0.001294s | 0.001256s | byte equality observed |
| quat_traits_array_test.test | 10 | 0.001165s | 0.001290s | 0.001241s | byte equality observed |
| quat_traits_std_array_test.test | 10 | 0.001148s | 0.001314s | 0.001212s | byte equality observed |
| rot_mat_test.test | 1 | 0.041968s | 0.040052s | 0.030623s | byte equality observed |
| rot_quat_test.test | 10 | 0.001111s | 0.001323s | 0.001208s | byte equality observed |
| rotx_mat_test.test | 10 | 0.001111s | 0.001335s | 0.001252s | byte equality observed |
| rotx_quat_test.test | 10 | 0.001133s | 0.001310s | 0.001228s | byte equality observed |
| roty_mat_test.test | 10 | 0.001181s | 0.001329s | 0.001250s | byte equality observed |
| roty_quat_test.test | 10 | 0.001155s | 0.001322s | 0.001227s | byte equality observed |
| rotz_mat_test.test | 10 | 0.001157s | 0.001335s | 0.001226s | byte equality observed |
| rotz_quat_test.test | 10 | 0.001142s | 0.001333s | 0.001194s | byte equality observed |
| row_mat_test.test | 10 | 0.001135s | 0.001287s | 0.001165s | byte equality observed |
| row_test.test | 10 | 0.001145s | 0.001334s | 0.001217s | byte equality observed |
| scalar_cast_m_test.test | 10 | 0.001171s | 0.001334s | 0.001209s | byte equality observed |
| scalar_cast_q_test.test | 10 | 0.001163s | 0.001317s | 0.001190s | byte equality observed |
| scalar_cast_v_test.test | 10 | 0.001119s | 0.001320s | 0.001177s | byte equality observed |
| slerp_test.test | 2 | 0.015368s | 0.016023s | 0.013611s | byte equality observed |
| swap_cols_test.test | 10 | 0.001084s | 0.001310s | 0.001124s | byte equality observed |
| swap_rows_test.test | 10 | 0.001140s | 0.001281s | 0.001149s | byte equality observed |
| swizzle2_test.test | 10 | 0.001154s | 0.001319s | 0.001154s | byte equality observed |
| swizzle2_test2.test | 10 | 0.001164s | 0.001342s | 0.001171s | byte equality observed |
| swizzle2_test3.test | 10 | 0.001155s | 0.001360s | 0.001153s | byte equality observed |
| swizzle2_test4.test | 10 | 0.001123s | 0.001350s | 0.001144s | byte equality observed |
| swizzle3_test.test | 10 | 0.001135s | 0.001391s | 0.001167s | byte equality observed |
| swizzle3_test2.test | 10 | 0.001141s | 0.001365s | 0.001136s | byte equality observed |
| swizzle3_test3.test | 10 | 0.001137s | 0.001360s | 0.001164s | byte equality observed |
| swizzle3_test4.test | 10 | 0.001153s | 0.001385s | 0.001131s | byte equality observed |
| swizzle4_test.test | 10 | 0.001168s | 0.001366s | 0.001109s | byte equality observed |
| swizzle4_test2.test | 10 | 0.001165s | 0.001374s | 0.001116s | byte equality observed |
| swizzle4_test3.test | 10 | 0.001152s | 0.001372s | 0.001104s | byte equality observed |
| swizzle4_test4.test | 10 | 0.001151s | 0.001387s | 0.001170s | byte equality observed |
| to_string_test.test | 10 | 0.001215s | 0.001430s | 0.001188s | byte equality observed |
| transform_test.test | 10 | 0.001228s | 0.001381s | 0.001120s | byte equality observed |
| translation_mat_test.test | 10 | 0.001205s | 0.001399s | 0.001153s | byte equality observed |
| translation_test.test | 10 | 0.001147s | 0.001412s | 0.001154s | byte equality observed |
| transpose_test.test | 10 | 0.001161s | 0.001416s | 0.001151s | byte equality observed |
| vec_index_test.test | 10 | 0.001184s | 0.001338s | 0.001153s | byte equality observed |
| vec_register_test.test | 10 | 0.001137s | 0.001366s | 0.001138s | byte equality observed |
| vec_traits_array_test.test | 10 | 0.001164s | 0.001348s | 0.001143s | byte equality observed |
| vec_traits_gnuc_test.test | 10 | 0.001160s | 0.001362s | 0.001137s | byte equality observed |
| vec_traits_std_array_test.test | 10 | 0.001161s | 0.001345s | 0.001172s | byte equality observed |
| zero_mat_test.test | 10 | 0.001146s | 0.001344s | 0.001178s | byte equality observed |
| zero_quat_test.test | 10 | 0.001185s | 0.001323s | 0.001147s | byte equality observed |
| zero_vec_test.test | 10 | 0.001238s | 0.001319s | 0.001146s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
