# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029841 | 0.058595 | 0.088812 | — | — | — |
| complex_h.test | COMPILE | 0.118560 | 0.251071 | 0.350246 | — | — | — |
| mp_size.test | RUN | 0.146130 | 0.830388 | 0.489010 | 0.001174 | 0.001206 | 0.001080 |
| mp_size_2.test | RUN | 0.012544 | 0.029059 | 0.041425 | 0.000515 | 0.000503 | 0.001034 |
| mp_empty.test | RUN | 0.138701 | 0.520031 | 0.453502 | 0.001218 | 0.001297 | 0.001014 |
| mp_empty_2.test | RUN | 0.012351 | 0.029741 | 0.043372 | 0.000511 | 0.000545 | 0.001144 |
| mp_assign.test | RUN | 0.153335 | 1.109481 | 0.615751 | 0.001345 | 0.001284 | 0.001121 |
| mp_assign_2.test | RUN | 0.012787 | 0.030134 | 0.042331 | 0.000448 | 0.000503 | 0.000939 |
| mp_clear.test | RUN | 0.133863 | 0.466882 | 0.460279 | 0.001276 | 0.001353 | 0.001134 |
| mp_clear_2.test | RUN | 0.012382 | 0.028785 | 0.041243 | 0.000501 | 0.000496 | 0.001085 |
| mp_front.test | RUN | 0.140731 | 0.755749 | 0.504253 | 0.001161 | 0.001183 | 0.001107 |
| mp_front_2.test | RUN | 0.012670 | 0.028629 | 0.043263 | 0.000493 | 0.000490 | 0.001034 |
| mp_pop_front.test | RUN | 0.138981 | 0.796889 | 0.514490 | 0.001133 | 0.001117 | 0.001065 |
| mp_pop_front_2.test | RUN | 0.012666 | 0.029207 | 0.041828 | 0.000522 | 0.000492 | 0.001041 |
| mp_second.test | RUN | 0.135582 | 0.495973 | 0.469185 | 0.001141 | 0.001243 | 0.001032 |
| mp_second_2.test | RUN | 0.012133 | 0.028891 | 0.043796 | 0.000478 | 0.000502 | 0.001113 |
| mp_third.test | RUN | 0.131481 | 0.456707 | 0.451545 | 0.001274 | 0.001278 | 0.001184 |
| mp_third_2.test | RUN | 0.012682 | 0.027066 | 0.042480 | 0.000498 | 0.000414 | 0.001117 |
| mp_push_front.test | RUN | 0.171877 | 1.716245 | 0.851439 | 0.001223 | 0.001303 | 0.001098 |
| mp_push_front_2.test | RUN | 0.011581 | 0.027255 | 0.041779 | 0.000556 | 0.000501 | 0.001036 |
| mp_push_back.test | RUN | 0.179239 | 1.710261 | 0.846153 | 0.001168 | 0.000888 | 0.001027 |
| mp_push_back_2.test | RUN | 0.011698 | 0.029173 | 0.043673 | 0.000494 | 0.000534 | 0.001389 |
| mp_rename.test | RUN | 0.165031 | 1.560606 | 0.712604 | 0.001006 | 0.001314 | 0.001204 |
| mp_rename_2.test | RUN | 0.012446 | 0.029314 | 0.044381 | 0.000482 | 0.000468 | 0.001181 |
| mp_append.test | RUN | 0.171556 | 1.776865 | 0.800262 | 0.001241 | 0.001306 | 0.001170 |
| mp_append_2.test | RUN | 0.434886 | 4.026003 | 1.078306 | 0.001174 | 0.001176 | 0.001140 |
| mp_append_3.test | RUN | 0.012382 | 0.028308 | 0.043723 | 0.000524 | 0.000489 | 0.001108 |
| mp_append_sf.test | RUN | 0.133240 | 0.432955 | 0.425749 | 0.001144 | 0.001280 | 0.001080 |
| mp_replace_front.test | RUN | 0.160865 | 1.251491 | 0.651231 | 0.001194 | 0.001275 | 0.001060 |
| mp_replace_front_2.test | RUN | 0.012664 | 0.029378 | 0.042206 | 0.000467 | 0.000510 | 0.001123 |
| mp_replace_second.test | RUN | 0.156433 | 0.804068 | 0.580461 | 0.001258 | 0.001222 | 0.001135 |
| mp_replace_second_2.test | RUN | 0.012786 | 0.028590 | 0.043671 | 0.000451 | 0.000480 | 0.001213 |
| mp_replace_third.test | RUN | 0.146294 | 0.653707 | 0.529784 | 0.001282 | 0.001150 | 0.001272 |
| mp_replace_third_2.test | RUN | 0.012254 | 0.028057 | 0.043697 | 0.000484 | 0.000487 | 0.001174 |
| mp_apply_q.test | RUN | 0.160155 | 1.542832 | 0.715010 | 0.001168 | 0.001123 | 0.001089 |
| mp_apply_q_sf.test | RUN | 0.130713 | 0.431837 | 0.436539 | 0.001253 | 0.001156 | 0.001181 |
| mp_is_list.test | RUN | 0.129620 | 0.517567 | 0.442104 | 0.001213 | 0.001137 | 0.001198 |
| mp_list_c.test | RUN | 0.133976 | 0.630849 | 0.507493 | 0.001324 | 0.001225 | 0.001021 |
| mp_transform_front.test | RUN | 0.157146 | 1.263805 | 0.611476 | 0.001314 | 0.001201 | 0.001301 |
| mp_transform_front_2.test | RUN | 0.012168 | 0.028243 | 0.043125 | 0.000490 | 0.000504 | 0.001171 |
| mp_transform_second.test | RUN | 0.152105 | 1.077664 | 0.583912 | 0.001349 | 0.001212 | 0.001080 |
| mp_transform_second_2.test | RUN | 0.012722 | 0.028962 | 0.044292 | 0.000496 | 0.000494 | 0.001065 |
| mp_transform_third.test | RUN | 0.144130 | 0.820277 | 0.514983 | 0.001228 | 0.001305 | 0.001099 |
| mp_transform_third_2.test | RUN | 0.012291 | 0.027981 | 0.039396 | 0.000392 | 0.000527 | 0.001104 |
| mp_list_v.test | RUN | 0.012992 | 0.029584 | 0.043217 | 0.000444 | 0.000458 | 0.001038 |
| mp_rename_v.test | RUN | 0.012421 | 0.028292 | 0.042082 | 0.000484 | 0.000489 | 0.001009 |
| mp_is_value_list.test | RUN | 0.132151 | 0.316297 | 0.405690 | 0.001214 | 0.001178 | 0.001106 |
| mp_transform.test | RUN | 0.352920 | 2.667989 | 1.351006 | 0.001237 | 0.001269 | 0.001135 |
| mp_transform_2.test | RUN | 0.126644 | 0.292750 | 0.387745 | 0.001270 | 0.001190 | 0.001082 |
| mp_transform_q.test | RUN | 0.343512 | 2.559242 | 1.305776 | 0.001212 | 0.001259 | 0.001075 |
| mp_transform_q_2.test | RUN | 0.323589 | 0.798903 | 1.654808 | 0.001179 | 0.001184 | 0.001097 |
| mp_transform_sf.test | RUN | 0.140722 | 0.439429 | 0.460819 | 0.001167 | 0.001200 | 0.001099 |
| mp_transform_if.test | RUN | 0.170630 | 1.264696 | 0.693382 | 0.001232 | 0.001270 | 0.001108 |
| mp_transform_if_q.test | RUN | 0.172485 | 1.275361 | 0.707658 | 0.001335 | 0.001117 | 0.001071 |
| mp_filter.test | RUN | 0.155723 | 0.733140 | 0.516510 | 0.001158 | 0.001262 | 0.001048 |
| mp_fill.test | RUN | 0.148764 | 0.556896 | 0.498721 | 0.001220 | 0.001212 | 0.001133 |
| mp_fill_2.test | RUN | 0.021974 | 0.045092 | 0.068054 | 0.000501 | 0.000542 | 0.000967 |
| mp_count.test | RUN | 0.304231 | 1.342390 | 0.776928 | 0.001287 | 0.001308 | 0.001089 |
| mp_count_if.test | RUN | 0.306335 | 1.373548 | 0.851603 | 0.001155 | 0.001250 | 0.001064 |
| mp_count_if_q.test | RUN | 0.146039 | 0.896357 | 0.492001 | 0.001232 | 0.001118 | 0.001047 |
| mp_contains.test | RUN | 0.140142 | 0.537095 | 0.453254 | 0.001114 | 0.001220 | 0.001054 |
| mp_starts_with.test | RUN | 0.141790 | 0.536030 | 0.479161 | 0.001257 | 0.001171 | 0.001090 |
| mp_starts_with_sf.test | RUN | 0.139457 | 0.449906 | 0.443496 | 0.001133 | 0.001100 | 0.001130 |
| mp_repeat.test | RUN | 0.188775 | 2.259917 | 0.904556 | 0.001152 | 0.001356 | 0.001064 |
| mp_repeat_2.test | RUN | 0.021915 | 0.042660 | 0.068121 | 0.000497 | 0.000506 | 0.001072 |
| mp_repeat_3.test | RUN | 0.184586 | 0.291542 | 0.437663 | 0.001482 | 0.001192 | 0.001171 |
| mp_product.test | RUN | 0.165379 | 1.373951 | 0.669691 | 0.001159 | 0.001254 | 0.001068 |
| mp_drop.test | RUN | 0.177177 | 1.719301 | 0.731820 | 0.001126 | 0.001157 | 0.001056 |
| mp_drop_2.test | RUN | 0.020958 | 0.046624 | 0.071830 | 0.000555 | 0.000498 | 0.000959 |
| mp_iota.test | RUN | 0.169927 | 1.423506 | 0.656652 | 0.001184 | 0.001137 | 0.001127 |
| mp_iota_2.test | RUN | 0.183050 | 1.734576 | 0.760331 | 0.001034 | 0.001183 | 0.001095 |
| mp_at.test | RUN | 0.150958 | 0.747458 | 0.532476 | 0.001197 | 0.001216 | 0.001087 |
| mp_at_2.test | RUN | 0.022154 | 0.043240 | 0.071928 | 0.000483 | 0.000506 | 0.001081 |
| mp_at_sf.test | RUN | 0.138513 | 0.450613 | 0.439236 | 0.001291 | 0.001298 | 0.001022 |
| mp_take.test | RUN | 0.238093 | 2.237595 | 0.899770 | 0.001388 | 0.001219 | 0.001156 |
| mp_take_2.test | RUN | 0.021046 | 0.046204 | 0.070861 | 0.000513 | 0.000509 | 0.001010 |
| mp_slice.test | RUN | 0.304868 | 2.267568 | 1.140557 | 0.001320 | 0.001178 | 0.001074 |
| mp_slice_2.test | RUN | 0.022154 | 0.043556 | 0.070477 | 0.000534 | 0.000501 | 0.001007 |
| mp_replace.test | RUN | 0.174171 | 1.143737 | 0.729848 | 0.001185 | 0.001237 | 0.001065 |
| mp_replace_if.test | RUN | 0.168280 | 1.003434 | 0.669620 | 0.001218 | 0.001170 | 0.001076 |
| mp_replace_if_q.test | RUN | 0.168648 | 1.010205 | 0.676888 | 0.001202 | 0.001249 | 0.001128 |
| mp_copy_if.test | RUN | 0.172393 | 1.427438 | 0.635006 | 0.001289 | 0.001277 | 0.001076 |
| mp_copy_if_q.test | RUN | 0.168513 | 1.414664 | 0.648409 | 0.001252 | 0.001157 | 0.001085 |
| mp_remove.test | RUN | 0.168408 | 0.952003 | 0.656435 | 0.001319 | 0.001212 | 0.001097 |
| mp_remove_if.test | RUN | 0.177346 | 1.504579 | 0.676299 | 0.001118 | 0.001226 | 0.001177 |
| mp_remove_if_q.test | RUN | 0.179988 | 1.506572 | 0.680273 | 0.001391 | 0.001059 | 0.001057 |
| mp_partition.test | RUN | 0.173765 | 1.414375 | 0.738219 | 0.001267 | 0.001276 | 0.001079 |
| mp_partition_q.test | RUN | 0.173513 | 1.414182 | 0.738431 | 0.001306 | 0.001044 | 0.001127 |
| mp_sort.test | RUN | 0.162478 | 1.008251 | 0.640765 | 0.001282 | 0.001235 | 0.001153 |
| mp_sort_q.test | RUN | 0.164139 | 1.005974 | 0.637705 | 0.001381 | 0.001274 | 0.001121 |
| mp_find.test | RUN | 0.160217 | 1.080799 | 0.546861 | 0.001246 | 0.001177 | 0.001091 |
| mp_find_if.test | RUN | 0.155131 | 0.991031 | 0.523186 | 0.001165 | 0.001186 | 0.000989 |
| mp_find_if_q.test | RUN | 0.165062 | 1.103998 | 0.648907 | 0.001165 | 0.001275 | 0.001223 |
| mp_reverse.test | RUN | 0.355758 | 2.978110 | 1.287690 | 0.001262 | 0.001226 | 0.001034 |
| mp_fold.test | RUN | 0.617084 | 2.290234 | 3.224140 | 0.001394 | 0.001122 | 0.000996 |
| mp_fold_q.test | RUN | 0.158499 | 0.988335 | 0.605097 | 0.000848 | 0.001140 | 0.001072 |
| mp_fold_q_sf.test | RUN | 0.141958 | 0.457628 | 0.469929 | 0.001152 | 0.001156 | 0.001175 |
| mp_reverse_fold.test | RUN | 0.310422 | 2.214028 | 0.895281 | 0.001488 | 0.001163 | 0.001096 |
| mp_reverse_fold_q.test | RUN | 0.163669 | 1.210596 | 0.650665 | 0.001049 | 0.001147 | 0.001143 |
| mp_unique.test | RUN | 0.164328 | 1.097268 | 0.626861 | 0.001187 | 0.001214 | 0.001125 |
| mp_unique_if.test | RUN | 0.334276 | 2.317314 | 1.024275 | 0.001045 | 0.001210 | 0.001086 |
| mp_unique_if_q.test | RUN | 0.285019 | 2.270074 | 0.817217 | 0.001207 | 0.001276 | 0.001209 |
| mp_all_of.test | RUN | 0.443828 | 1.203928 | 1.044123 | 0.001304 | 0.001160 | 0.001114 |
| mp_all_of_q.test | RUN | 0.137306 | 0.531114 | 0.478307 | 0.001322 | 0.001149 | 0.001102 |
| mp_any_of.test | RUN | 0.441167 | 1.228360 | 1.060757 | 0.000978 | 0.001200 | 0.001130 |
| mp_any_of_q.test | RUN | 0.146179 | 0.535964 | 0.482629 | 0.001307 | 0.001312 | 0.001174 |
| mp_none_of.test | RUN | 0.438356 | 1.237116 | 1.068821 | 0.001397 | 0.001212 | 0.001137 |
| mp_none_of_q.test | RUN | 0.146266 | 0.533506 | 0.445618 | 0.001423 | 0.001231 | 0.001140 |
| mp_replace_at.test | RUN | 0.173620 | 1.108561 | 0.693363 | 0.001286 | 0.001276 | 0.001074 |
| mp_replace_at_c.test | RUN | 0.173610 | 1.106982 | 0.714017 | 0.001273 | 0.001049 | 0.001018 |
| mp_for_each.test | RUN | 0.170174 | 0.704562 | 0.713628 | 0.001258 | 0.001325 | 0.001132 |
| mp_insert.test | RUN | 0.292307 | 2.265858 | 1.052485 | 0.001324 | 0.001132 | 0.001088 |
| mp_insert_2.test | RUN | 0.021917 | 0.041454 | 0.070953 | 0.000476 | 0.000471 | 0.001239 |
| mp_erase.test | RUN | 0.322958 | 2.373107 | 1.208395 | 0.001295 | 0.001229 | 0.000990 |
| mp_erase_2.test | RUN | 0.021723 | 0.043519 | 0.069990 | 0.000481 | 0.000492 | 0.001016 |
| mp_with_index.test | RUN | 0.418812 | 4.772391 | 2.635736 | 0.001608 | 0.001610 | 0.001302 |
| mp_with_index_cx.test | RUN | 0.002596 | 0.013067 | 0.020162 | 0.000598 | 0.000493 | 0.001041 |
| mp_from_sequence.test | RUN | 0.173471 | 1.260780 | 0.680911 | 0.001272 | 0.001267 | 0.000947 |
| mp_from_sequence_2.test | RUN | 0.182597 | 1.485058 | 0.759289 | 0.001258 | 0.001204 | 0.001209 |
| mp_from_sequence_3.test | RUN | 0.148767 | 0.639118 | 0.530273 | 0.001293 | 0.001218 | 0.001045 |
| mp_min_element.test | RUN | 0.138056 | 0.573506 | 0.491254 | 0.001224 | 0.001205 | 0.001109 |
| mp_min_element_2.test | RUN | 0.019587 | 0.045765 | 0.069621 | 0.000482 | 0.000458 | 0.001045 |
| mp_min_element_q.test | RUN | 0.148518 | 0.586074 | 0.481418 | 0.001338 | 0.001227 | 0.001089 |
| mp_min_element_q_2.test | RUN | 0.022554 | 0.043573 | 0.066023 | 0.000520 | 0.000469 | 0.001040 |
| mp_max_element.test | RUN | 0.147578 | 0.583166 | 0.475045 | 0.001316 | 0.001266 | 0.000952 |
| mp_max_element_2.test | RUN | 0.022936 | 0.043327 | 0.070703 | 0.000497 | 0.000547 | 0.000998 |
| mp_max_element_q.test | RUN | 0.142869 | 0.583134 | 0.490077 | 0.001219 | 0.001188 | 0.001115 |
| mp_max_element_q_2.test | RUN | 0.021639 | 0.045428 | 0.064862 | 0.000473 | 0.000485 | 0.000959 |
| mp_nth_element.test | RUN | 0.153874 | 0.816693 | 0.597862 | 0.001223 | 0.000965 | 0.001021 |
| mp_nth_element_q.test | RUN | 0.162393 | 0.826849 | 0.593252 | 0.001291 | 0.001220 | 0.001073 |
| mp_back.test | RUN | 0.159388 | 0.682159 | 0.568692 | 0.001214 | 0.001183 | 0.001057 |
| mp_back_2.test | RUN | 0.022240 | 0.043240 | 0.072336 | 0.000480 | 0.000459 | 0.001037 |
| mp_pop_back.test | RUN | 0.491014 | 4.593460 | 1.222630 | 0.001296 | 0.001228 | 0.001056 |
| mp_pop_back_2.test | RUN | 0.022613 | 0.045034 | 0.066365 | 0.000496 | 0.000443 | 0.001066 |
| mp_flatten.test | RUN | 0.185138 | 1.615481 | 0.811734 | 0.001161 | 0.001229 | 0.001074 |
| mp_rotate_left.test | RUN | 0.184136 | 1.737362 | 0.791697 | 0.001088 | 0.001134 | 0.001188 |
| mp_rotate_right.test | RUN | 0.184970 | 1.743850 | 0.798354 | 0.001153 | 0.001121 | 0.001076 |
| mp_power_set.test | RUN | 0.180219 | 1.660355 | 0.810814 | 0.001400 | 0.001245 | 0.001161 |
| mp_partial_sum.test | RUN | 0.267588 | 2.242669 | 0.926013 | 0.001227 | 0.001053 | 0.001041 |
| mp_iterate.test | RUN | 0.159512 | 0.650844 | 0.626809 | 0.001228 | 0.001217 | 0.001152 |
| mp_pairwise_fold.test | RUN | 0.180328 | 1.529753 | 0.826622 | 0.001135 | 0.001143 | 0.001078 |
| mp_pairwise_fold_q.test | RUN | 0.141187 | 0.433120 | 0.460866 | 0.001282 | 0.001264 | 0.001107 |
| mp_sliding_fold.test | RUN | 0.397324 | 2.970163 | 1.528807 | 0.001357 | 0.001181 | 0.001290 |
| mp_sliding_fold_q.test | RUN | 0.400123 | 2.979925 | 1.545744 | 0.001341 | 0.001216 | 0.000941 |
| mp_intersperse.test | RUN | 0.173842 | 1.098050 | 0.710546 | 0.001280 | 0.001242 | 0.001251 |
| mp_split.test | RUN | 0.277133 | 2.107018 | 1.006906 | 0.001287 | 0.001238 | 0.001098 |
| mp_join.test | RUN | 0.195984 | 1.765484 | 0.905182 | 0.001322 | 0.001101 | 0.001167 |
| integral.test | RUN | 0.149147 | 0.769337 | 0.540573 | 0.001198 | 0.001219 | 0.001084 |
| mp_value.test | RUN | 0.009721 | 0.023738 | 0.035990 | 0.000517 | 0.000477 | 0.001148 |
| mp_identity.test | RUN | 0.148933 | 0.711269 | 0.500411 | 0.001142 | 0.001133 | 0.001051 |
| mp_inherit.test | RUN | 0.135275 | 0.505027 | 0.473566 | 0.001179 | 0.001261 | 0.001106 |
| mp_if.test | RUN | 0.139230 | 0.582463 | 0.464240 | 0.001205 | 0.001086 | 0.001123 |
| mp_if_sf.test | RUN | 0.134713 | 0.421064 | 0.418265 | 0.001242 | 0.001078 | 0.001045 |
| mp_eval_if.test | RUN | 0.137179 | 0.608457 | 0.484046 | 0.001400 | 0.001023 | 0.001079 |
| mp_eval_if_sf.test | RUN | 0.133083 | 0.433051 | 0.430409 | 0.001262 | 0.001259 | 0.001061 |
| mp_valid.test | RUN | 0.136623 | 0.442803 | 0.439153 | 0.001287 | 0.001205 | 0.001071 |
| mp_defer.test | RUN | 0.147959 | 0.751709 | 0.537029 | 0.001205 | 0.001159 | 0.001223 |
| mp_quote.test | RUN | 0.146379 | 0.764074 | 0.544676 | 0.001208 | 0.001169 | 0.001105 |
| mp_invoke_q.test | RUN | 0.158692 | 0.998405 | 0.602504 | 0.001181 | 0.001203 | 0.001062 |
| mp_invoke_q_sf.test | RUN | 0.132564 | 0.434091 | 0.433559 | 0.001196 | 0.001240 | 0.001125 |
| mp_quote_trait.test | RUN | 0.148471 | 0.826236 | 0.527661 | 0.001220 | 0.001063 | 0.001134 |
| mp_cond.test | RUN | 0.135300 | 0.505775 | 0.457873 | 0.001333 | 0.001162 | 0.001073 |
| mp_cond_sf.test | RUN | 0.135457 | 0.435084 | 0.434553 | 0.001232 | 0.001074 | 0.001107 |
| mp_not_fn.test | RUN | 0.124843 | 0.429968 | 0.422847 | 0.001275 | 0.001235 | 0.001066 |
| mp_eval_if_not.test | RUN | 0.143191 | 0.620077 | 0.482554 | 0.001161 | 0.001121 | 0.001107 |
| mp_eval_or.test | RUN | 0.131098 | 0.322806 | 0.439758 | 0.001052 | 0.001166 | 0.001070 |
| mp_compose.test | RUN | 0.148687 | 1.034860 | 0.582709 | 0.001241 | 0.001110 | 0.001060 |
| mp_valid_and_true.test | RUN | 0.130496 | 0.519950 | 0.451590 | 0.001202 | 0.001245 | 0.001080 |
| mp_compose_sf.test | COMPILE | 0.031678 | 0.059087 | 0.102609 | — | — | — |
| integer_sequence.test | RUN | 0.164074 | 1.010458 | 0.653223 | 0.001154 | 0.001109 | 0.001121 |
| tuple_for_each.test | RUN | 0.134880 | 0.361347 | 0.453378 | 0.001201 | 0.001185 | 0.001182 |
| tuple_for_each_cx.test | COMPILE | 0.024370 | 0.048539 | 0.079397 | — | — | — |
| tuple_apply.test | RUN | 0.140712 | 0.356216 | 0.457950 | 0.001248 | 0.001311 | 0.001155 |
| tuple_apply_cx.test | COMPILE | 0.036316 | 0.070391 | 0.110450 | — | — | — |
| construct_from_tuple.test | RUN | 0.138588 | 0.395820 | 0.458198 | 0.001183 | 0.001212 | 0.001057 |
| construct_from_tuple_cx.test | COMPILE | 0.036795 | 0.069890 | 0.094713 | — | — | — |
| tuple_transform.test | RUN | 0.218949 | 0.789967 | 0.900805 | 0.001402 | 0.001253 | 0.001058 |
| tuple_transform_2.test | RUN | 0.190271 | 0.578197 | 0.813276 | 0.001179 | 0.000809 | 0.001102 |
| tuple_transform_cx.test | COMPILE | 0.033510 | 0.066086 | 0.103487 | — | — | — |
| mp_set_contains.test | RUN | 0.137813 | 0.530128 | 0.464026 | 0.001125 | 0.001024 | 0.001226 |
| mp_set_push_back.test | RUN | 0.178674 | 1.652452 | 0.809928 | 0.001206 | 0.001233 | 0.001125 |
| mp_set_push_front.test | RUN | 0.258222 | 1.986105 | 0.931704 | 0.001114 | 0.001232 | 0.000964 |
| mp_is_set.test | RUN | 0.136500 | 0.528524 | 0.465456 | 0.001293 | 0.001325 | 0.001048 |
| mp_set_union.test | RUN | 0.175534 | 1.411121 | 0.764895 | 0.001149 | 0.001134 | 0.001071 |
| mp_set_union_sf.test | RUN | 0.135340 | 0.423318 | 0.422832 | 0.001172 | 0.001165 | 0.001057 |
| mp_set_difference.test | RUN | 0.161103 | 1.101994 | 0.653834 | 0.001143 | 0.001221 | 0.001221 |
| mp_set_difference_sf.test | RUN | 0.130932 | 0.422521 | 0.434090 | 0.001056 | 0.001186 | 0.001099 |
| mp_set_intersection.test | RUN | 0.154921 | 1.090995 | 0.630333 | 0.001097 | 0.001083 | 0.001073 |
| mp_set_intersection_sf.test | RUN | 0.132398 | 0.419572 | 0.430895 | 0.001104 | 0.001288 | 0.001051 |
| mp_all.test | RUN | 0.138116 | 0.528010 | 0.465273 | 0.001260 | 0.001302 | 0.001114 |
| mp_all_2.test | RUN | 0.451152 | 1.114394 | 1.059874 | 0.001372 | 0.001147 | 0.001192 |
| mp_and.test | RUN | 0.138668 | 0.523792 | 0.460017 | 0.001361 | 0.001304 | 0.001014 |
| mp_any.test | RUN | 0.139936 | 0.530366 | 0.482422 | 0.001254 | 0.001234 | 0.001077 |
| mp_any_2.test | RUN | 0.438023 | 1.100113 | 1.034213 | 0.001247 | 0.001197 | 0.001156 |
| mp_or.test | RUN | 0.137265 | 0.526973 | 0.454533 | 0.001122 | 0.001135 | 0.001058 |
| mp_same.test | RUN | 0.290893 | 0.883531 | 0.692470 | 0.001450 | 0.001029 | 0.001250 |
| mp_plus.test | RUN | 0.147877 | 0.626298 | 0.534135 | 0.001238 | 0.001168 | 0.001061 |
| mp_less.test | RUN | 0.140391 | 0.520328 | 0.465693 | 0.001341 | 0.001149 | 0.001052 |
| mp_min.test | RUN | 0.138101 | 0.473185 | 0.455949 | 0.001210 | 0.001195 | 0.001042 |
| mp_max.test | RUN | 0.138469 | 0.529352 | 0.463819 | 0.001356 | 0.001248 | 0.001132 |
| mp_similar.test | RUN | 0.140762 | 0.522650 | 0.463465 | 0.001147 | 0.001119 | 0.001119 |
| mp_map_find.test | RUN | 0.162181 | 0.965584 | 0.624490 | 0.001273 | 0.001406 | 0.001015 |
| mp_map_find_2.test | RUN | 0.152145 | 0.372614 | 0.518526 | 0.001332 | 0.001092 | 0.001019 |
| mp_map_find_3.test | RUN | 0.148034 | 0.359821 | 0.518963 | 0.001430 | 0.001087 | 0.001038 |
| mp_map_find_4.test | RUN | 0.139972 | 0.335051 | 0.477600 | 0.001160 | 0.001201 | 0.001082 |
| mp_map_contains.test | RUN | 0.138995 | 0.530707 | 0.474338 | 0.001219 | 0.001134 | 0.001120 |
| mp_map_insert.test | RUN | 0.191189 | 1.861018 | 0.880582 | 0.001176 | 0.001236 | 0.001115 |
| mp_map_replace.test | RUN | 0.278553 | 2.122552 | 1.026151 | 0.001065 | 0.001187 | 0.001073 |
| mp_map_erase.test | RUN | 0.184018 | 1.555882 | 0.839681 | 0.001349 | 0.001321 | 0.001090 |
| mp_map_update.test | RUN | 0.162724 | 1.017343 | 0.640551 | 0.001281 | 0.001134 | 0.001036 |
| mp_map_update_q.test | RUN | 0.162088 | 1.014945 | 0.642529 | 0.001199 | 0.001246 | 0.001007 |
| mp_map_keys.test | RUN | 0.155641 | 0.902910 | 0.628742 | 0.001212 | 0.001224 | 0.001091 |
| mp_is_map.test | RUN | 0.148384 | 0.534545 | 0.493319 | 0.001136 | 0.001280 | 0.001306 |
| mp_bind.test | RUN | 0.176273 | 1.632438 | 0.751909 | 0.001188 | 0.001231 | 0.001043 |
| mp_bind_q.test | RUN | 0.160118 | 1.010754 | 0.609391 | 0.001396 | 0.001216 | 0.001039 |
| mp_bind_front.test | RUN | 0.152533 | 1.118112 | 0.586754 | 0.001234 | 0.001176 | 0.000951 |
| mp_bind_back.test | RUN | 0.156227 | 1.117427 | 0.583578 | 0.001115 | 0.001149 | 0.001054 |
| mp_lambda.test | RUN | 0.401241 | 3.321744 | 1.598974 | 0.001351 | 0.000859 | 0.000963 |
| mpl.test | RUN | 0.327873 | 0.834624 | 1.240463 | 0.001120 | 0.001117 | 0.000981 |
| mpl_list.test | RUN | 0.177481 | 0.649670 | 0.565707 | 0.001144 | 0.001094 | 0.001139 |
| mpl_tuple.test | RUN | 0.179710 | 0.654914 | 0.576651 | 0.001240 | 0.001122 | 0.001039 |
| version.test | RUN | 0.089546 | 0.226908 | 0.294341 | 0.001356 | 0.001204 | 0.001157 |
| mp11_version.test | RUN | 0.109292 | 0.261153 | 0.334138 | 0.001137 | 0.001160 | 0.000937 |
| list_version.test | RUN | 0.090806 | 0.233532 | 0.295649 | 0.001236 | 0.001041 | 0.001155 |
| algorithm_version.test | RUN | 0.101019 | 0.242098 | 0.312261 | 0.001084 | 0.001105 | 0.001077 |
| integral_version.test | RUN | 0.089519 | 0.228216 | 0.281902 | 0.001286 | 0.001087 | 0.001226 |
| utility_version.test | RUN | 0.089862 | 0.234093 | 0.289669 | 0.001120 | 0.001136 | 0.001064 |
| function_version.test | RUN | 0.092408 | 0.231043 | 0.298805 | 0.001195 | 0.001133 | 0.001116 |
| map_version.test | RUN | 0.101352 | 0.245783 | 0.316784 | 0.001110 | 0.001022 | 0.001003 |
| set_version.test | RUN | 0.094087 | 0.234177 | 0.294511 | 0.001121 | 0.000914 | 0.001036 |
| bind_version.test | RUN | 0.101360 | 0.247426 | 0.315795 | 0.001176 | 0.001172 | 0.001065 |
| integer_sequence_version.test | RUN | 0.090417 | 0.224348 | 0.220930 | 0.001107 | 0.001115 | 0.000803 |
| tuple_version.test | RUN | 0.103894 | 0.245733 | 0.286715 | 0.000874 | 0.000844 | 0.000857 |
| mpl_version.test | RUN | 0.070736 | 0.177571 | 0.293066 | 0.000810 | 0.000830 | 0.000776 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.003×, 1.005× | 0.994× |
| clang | 1.098× | 1.101×, 1.094× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000737s | 0.000725s | 0.000746s | byte equality observed |
| bind_version.test | 10 | 0.000739s | 0.000728s | 0.000725s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000744s | 0.000746s | 0.000725s | byte equality observed |
| function_version.test | 10 | 0.000726s | 0.000723s | 0.000744s | byte equality observed |
| integer_sequence.test | 10 | 0.000746s | 0.000723s | 0.000750s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000738s | 0.000705s | 0.000744s | byte equality observed |
| integral.test | 10 | 0.000730s | 0.000747s | 0.000737s | byte equality observed |
| integral_version.test | 10 | 0.000731s | 0.000733s | 0.000721s | byte equality observed |
| list_version.test | 10 | 0.000710s | 0.000735s | 0.000718s | byte equality observed |
| map_version.test | 10 | 0.000729s | 0.000730s | 0.000745s | byte equality observed |
| mp11_version.test | 10 | 0.000711s | 0.000733s | 0.000827s | byte equality observed |
| mp_all.test | 10 | 0.000737s | 0.000738s | 0.000836s | byte equality observed |
| mp_all_2.test | 10 | 0.000736s | 0.000749s | 0.000820s | byte equality observed |
| mp_all_of.test | 10 | 0.000732s | 0.000748s | 0.000812s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000734s | 0.000747s | 0.000828s | byte equality observed |
| mp_and.test | 10 | 0.000744s | 0.000726s | 0.000809s | byte equality observed |
| mp_any.test | 10 | 0.000723s | 0.000748s | 0.000795s | byte equality observed |
| mp_any_2.test | 10 | 0.000724s | 0.000747s | 0.000810s | byte equality observed |
| mp_any_of.test | 10 | 0.000724s | 0.000722s | 0.000770s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000721s | 0.000729s | 0.000797s | byte equality observed |
| mp_append.test | 10 | 0.000710s | 0.000754s | 0.000816s | byte equality observed |
| mp_append_2.test | 10 | 0.000744s | 0.000727s | 0.000839s | byte equality observed |
| mp_append_3.test | 10 | 0.000354s | 0.000348s | 0.000779s | byte equality observed |
| mp_append_sf.test | 10 | 0.000733s | 0.000734s | 0.000779s | byte equality observed |
| mp_apply_q.test | 10 | 0.000723s | 0.000747s | 0.000798s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000724s | 0.000758s | 0.000789s | byte equality observed |
| mp_assign.test | 10 | 0.000729s | 0.000743s | 0.000784s | byte equality observed |
| mp_assign_2.test | 10 | 0.000358s | 0.000342s | 0.000804s | byte equality observed |
| mp_at.test | 10 | 0.000743s | 0.000747s | 0.000789s | byte equality observed |
| mp_at_2.test | 10 | 0.000365s | 0.000350s | 0.000799s | byte equality observed |
| mp_at_sf.test | 10 | 0.000808s | 0.000765s | 0.000794s | byte equality observed |
| mp_back.test | 10 | 0.000813s | 0.000745s | 0.000783s | byte equality observed |
| mp_back_2.test | 10 | 0.000369s | 0.000351s | 0.000798s | byte equality observed |
| mp_bind.test | 10 | 0.000811s | 0.000801s | 0.000796s | byte equality observed |
| mp_bind_back.test | 10 | 0.000806s | 0.000810s | 0.000805s | byte equality observed |
| mp_bind_front.test | 10 | 0.000805s | 0.000795s | 0.000802s | byte equality observed |
| mp_bind_q.test | 10 | 0.000797s | 0.000797s | 0.000800s | byte equality observed |
| mp_clear.test | 10 | 0.000808s | 0.000807s | 0.000788s | byte equality observed |
| mp_clear_2.test | 10 | 0.000367s | 0.000373s | 0.000776s | byte equality observed |
| mp_compose.test | 10 | 0.000802s | 0.000807s | 0.000801s | byte equality observed |
| mp_cond.test | 10 | 0.000795s | 0.000821s | 0.000805s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000808s | 0.000819s | 0.000810s | byte equality observed |
| mp_contains.test | 10 | 0.000815s | 0.000812s | 0.000795s | byte equality observed |
| mp_copy_if.test | 10 | 0.000817s | 0.000825s | 0.000800s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000820s | 0.000826s | 0.000799s | byte equality observed |
| mp_count.test | 10 | 0.000797s | 0.000816s | 0.000811s | byte equality observed |
| mp_count_if.test | 10 | 0.000808s | 0.000828s | 0.000795s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000797s | 0.000835s | 0.000820s | byte equality observed |
| mp_defer.test | 10 | 0.000817s | 0.000833s | 0.000802s | byte equality observed |
| mp_drop.test | 10 | 0.000808s | 0.000803s | 0.000818s | byte equality observed |
| mp_drop_2.test | 10 | 0.000374s | 0.000364s | 0.000757s | byte equality observed |
| mp_empty.test | 10 | 0.000805s | 0.000798s | 0.000801s | byte equality observed |
| mp_empty_2.test | 10 | 0.000374s | 0.000372s | 0.000810s | byte equality observed |
| mp_erase.test | 10 | 0.000819s | 0.000828s | 0.000771s | byte equality observed |
| mp_erase_2.test | 10 | 0.000369s | 0.000369s | 0.000803s | byte equality observed |
| mp_eval_if.test | 10 | 0.000793s | 0.000827s | 0.000804s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000787s | 0.000800s | 0.000770s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000805s | 0.000792s | 0.000781s | byte equality observed |
| mp_eval_or.test | 10 | 0.000785s | 0.000799s | 0.000836s | byte equality observed |
| mp_fill.test | 10 | 0.000799s | 0.000793s | 0.000797s | byte equality observed |
| mp_fill_2.test | 10 | 0.000373s | 0.000366s | 0.000801s | byte equality observed |
| mp_filter.test | 10 | 0.000816s | 0.000813s | 0.000798s | byte equality observed |
| mp_find.test | 10 | 0.000791s | 0.000784s | 0.000821s | byte equality observed |
| mp_find_if.test | 10 | 0.000815s | 0.000794s | 0.000790s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000812s | 0.000790s | 0.000809s | byte equality observed |
| mp_flatten.test | 10 | 0.000817s | 0.000783s | 0.000831s | byte equality observed |
| mp_fold.test | 10 | 0.000831s | 0.000810s | 0.000827s | byte equality observed |
| mp_fold_q.test | 10 | 0.000836s | 0.000819s | 0.000785s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000829s | 0.000795s | 0.000791s | byte equality observed |
| mp_for_each.test | 10 | 0.000826s | 0.000845s | 0.000790s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000800s | 0.000842s | 0.000784s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000803s | 0.000818s | 0.000797s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000808s | 0.000817s | 0.000805s | byte equality observed |
| mp_front.test | 10 | 0.000801s | 0.000799s | 0.000827s | byte equality observed |
| mp_front_2.test | 10 | 0.000365s | 0.000373s | 0.000813s | byte equality observed |
| mp_identity.test | 10 | 0.000804s | 0.000788s | 0.000793s | byte equality observed |
| mp_if.test | 10 | 0.000783s | 0.000788s | 0.000798s | byte equality observed |
| mp_if_sf.test | 10 | 0.000790s | 0.000808s | 0.000817s | byte equality observed |
| mp_inherit.test | 10 | 0.000811s | 0.000789s | 0.000819s | byte equality observed |
| mp_insert.test | 10 | 0.000807s | 0.000801s | 0.000777s | byte equality observed |
| mp_insert_2.test | 10 | 0.000372s | 0.000371s | 0.000818s | byte equality observed |
| mp_intersperse.test | 10 | 0.000805s | 0.000798s | 0.000787s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000812s | 0.000803s | 0.000819s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000807s | 0.000809s | 0.000795s | byte equality observed |
| mp_iota.test | 10 | 0.000806s | 0.000804s | 0.000786s | byte equality observed |
| mp_iota_2.test | 10 | 0.000812s | 0.000806s | 0.000792s | byte equality observed |
| mp_is_list.test | 10 | 0.000834s | 0.000792s | 0.000826s | byte equality observed |
| mp_is_map.test | 10 | 0.000827s | 0.000803s | 0.000821s | byte equality observed |
| mp_is_set.test | 10 | 0.000790s | 0.000786s | 0.000807s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000806s | 0.000836s | 0.000777s | byte equality observed |
| mp_iterate.test | 10 | 0.000804s | 0.000848s | 0.000816s | byte equality observed |
| mp_join.test | 10 | 0.000789s | 0.000825s | 0.000789s | byte equality observed |
| mp_lambda.test | 10 | 0.000812s | 0.000819s | 0.000810s | byte equality observed |
| mp_less.test | 10 | 0.000790s | 0.000808s | 0.000797s | byte equality observed |
| mp_list_c.test | 10 | 0.000796s | 0.000781s | 0.000815s | byte equality observed |
| mp_list_v.test | 10 | 0.000370s | 0.000361s | 0.000766s | byte equality observed |
| mp_map_contains.test | 10 | 0.000785s | 0.000795s | 0.000783s | byte equality observed |
| mp_map_erase.test | 10 | 0.000803s | 0.000809s | 0.000838s | byte equality observed |
| mp_map_find.test | 10 | 0.000793s | 0.000844s | 0.000833s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000805s | 0.000795s | 0.000786s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000789s | 0.000815s | 0.000795s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000813s | 0.000803s | 0.000794s | byte equality observed |
| mp_map_insert.test | 10 | 0.000813s | 0.000783s | 0.000816s | byte equality observed |
| mp_map_keys.test | 10 | 0.000788s | 0.000811s | 0.000811s | byte equality observed |
| mp_map_replace.test | 10 | 0.000814s | 0.000779s | 0.000790s | byte equality observed |
| mp_map_update.test | 10 | 0.000806s | 0.000795s | 0.000812s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000816s | 0.000783s | 0.000825s | byte equality observed |
| mp_max.test | 10 | 0.000810s | 0.000791s | 0.000803s | byte equality observed |
| mp_max_element.test | 10 | 0.000796s | 0.000801s | 0.000789s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000376s | 0.000369s | 0.000776s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000805s | 0.000801s | 0.000801s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000373s | 0.000368s | 0.000779s | byte equality observed |
| mp_min.test | 10 | 0.000823s | 0.000798s | 0.000769s | byte equality observed |
| mp_min_element.test | 10 | 0.000800s | 0.000820s | 0.000828s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000366s | 0.000365s | 0.000801s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000784s | 0.000806s | 0.000808s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000379s | 0.000365s | 0.000801s | byte equality observed |
| mp_none_of.test | 10 | 0.000798s | 0.000797s | 0.000799s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000777s | 0.000814s | 0.000791s | byte equality observed |
| mp_not_fn.test | 10 | 0.000812s | 0.000781s | 0.000783s | byte equality observed |
| mp_nth_element.test | 10 | 0.000804s | 0.000831s | 0.000796s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000796s | 0.000800s | 0.000791s | byte equality observed |
| mp_or.test | 10 | 0.000827s | 0.000794s | 0.000822s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000825s | 0.000831s | 0.000822s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000813s | 0.000811s | 0.000830s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000807s | 0.000818s | 0.000837s | byte equality observed |
| mp_partition.test | 10 | 0.000785s | 0.000820s | 0.000829s | byte equality observed |
| mp_partition_q.test | 10 | 0.000783s | 0.000833s | 0.000816s | byte equality observed |
| mp_plus.test | 10 | 0.000802s | 0.000816s | 0.000841s | byte equality observed |
| mp_pop_back.test | 10 | 0.000830s | 0.000802s | 0.000812s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000368s | 0.000370s | 0.000779s | byte equality observed |
| mp_pop_front.test | 10 | 0.000809s | 0.000791s | 0.000804s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000368s | 0.000364s | 0.000817s | byte equality observed |
| mp_power_set.test | 10 | 0.000828s | 0.000806s | 0.000813s | byte equality observed |
| mp_product.test | 10 | 0.000802s | 0.000783s | 0.000813s | byte equality observed |
| mp_push_back.test | 10 | 0.000800s | 0.000805s | 0.000796s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000373s | 0.000369s | 0.000757s | byte equality observed |
| mp_push_front.test | 10 | 0.000793s | 0.000826s | 0.000810s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000368s | 0.000364s | 0.000775s | byte equality observed |
| mp_quote.test | 10 | 0.000806s | 0.000820s | 0.000818s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000778s | 0.000819s | 0.000831s | byte equality observed |
| mp_remove.test | 10 | 0.000785s | 0.000841s | 0.000819s | byte equality observed |
| mp_remove_if.test | 10 | 0.000789s | 0.000838s | 0.000809s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000827s | 0.000856s | 0.000808s | byte equality observed |
| mp_rename.test | 10 | 0.000822s | 0.000844s | 0.000836s | byte equality observed |
| mp_rename_2.test | 10 | 0.000376s | 0.000371s | 0.000821s | byte equality observed |
| mp_rename_v.test | 10 | 0.000362s | 0.000370s | 0.000801s | byte equality observed |
| mp_repeat.test | 10 | 0.000784s | 0.000811s | 0.000790s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000371s | 0.000370s | 0.000813s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000787s | 0.000770s | 0.000796s | byte equality observed |
| mp_replace.test | 10 | 0.000781s | 0.000795s | 0.000835s | byte equality observed |
| mp_replace_at.test | 10 | 0.000824s | 0.000794s | 0.000836s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000793s | 0.000812s | 0.000829s | byte equality observed |
| mp_replace_front.test | 10 | 0.000813s | 0.000819s | 0.000796s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000365s | 0.000364s | 0.000763s | byte equality observed |
| mp_replace_if.test | 10 | 0.000811s | 0.000798s | 0.000789s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000819s | 0.000797s | 0.000779s | byte equality observed |
| mp_replace_second.test | 10 | 0.000798s | 0.000805s | 0.000822s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000366s | 0.000362s | 0.000806s | byte equality observed |
| mp_replace_third.test | 10 | 0.000804s | 0.000800s | 0.000777s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000364s | 0.000368s | 0.000805s | byte equality observed |
| mp_reverse.test | 10 | 0.000804s | 0.000841s | 0.000817s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000831s | 0.000837s | 0.000831s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000818s | 0.000804s | 0.000804s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000815s | 0.000821s | 0.000808s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000801s | 0.000834s | 0.000795s | byte equality observed |
| mp_same.test | 10 | 0.000823s | 0.000820s | 0.000808s | byte equality observed |
| mp_second.test | 10 | 0.000796s | 0.000805s | 0.000791s | byte equality observed |
| mp_second_2.test | 10 | 0.000370s | 0.000373s | 0.000780s | byte equality observed |
| mp_set_contains.test | 10 | 0.000812s | 0.000811s | 0.000790s | byte equality observed |
| mp_set_difference.test | 10 | 0.000830s | 0.000849s | 0.000824s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000811s | 0.000788s | 0.000818s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000810s | 0.000828s | 0.000804s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000789s | 0.000794s | 0.000829s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000814s | 0.000802s | 0.000798s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000803s | 0.000821s | 0.000800s | byte equality observed |
| mp_set_union.test | 10 | 0.000815s | 0.000805s | 0.000807s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000815s | 0.000808s | 0.000829s | byte equality observed |
| mp_similar.test | 10 | 0.000796s | 0.000815s | 0.000783s | byte equality observed |
| mp_size.test | 10 | 0.000790s | 0.000803s | 0.000788s | byte equality observed |
| mp_size_2.test | 10 | 0.000373s | 0.000373s | 0.000798s | byte equality observed |
| mp_slice.test | 10 | 0.000818s | 0.000807s | 0.000817s | byte equality observed |
| mp_slice_2.test | 10 | 0.000373s | 0.000366s | 0.000826s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000809s | 0.000825s | 0.000821s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000819s | 0.000838s | 0.000832s | byte equality observed |
| mp_sort.test | 10 | 0.000817s | 0.000803s | 0.000781s | byte equality observed |
| mp_sort_q.test | 10 | 0.000800s | 0.000801s | 0.000791s | byte equality observed |
| mp_split.test | 10 | 0.000820s | 0.000804s | 0.000810s | byte equality observed |
| mp_starts_with.test | 10 | 0.000791s | 0.000829s | 0.000834s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000797s | 0.000810s | 0.000798s | byte equality observed |
| mp_take.test | 10 | 0.000816s | 0.000828s | 0.000798s | byte equality observed |
| mp_take_2.test | 10 | 0.000374s | 0.000364s | 0.000789s | byte equality observed |
| mp_third.test | 10 | 0.000780s | 0.000807s | 0.000803s | byte equality observed |
| mp_third_2.test | 10 | 0.000372s | 0.000370s | 0.000843s | byte equality observed |
| mp_transform.test | 10 | 0.000803s | 0.000826s | 0.000790s | byte equality observed |
| mp_transform_2.test | 10 | 0.000779s | 0.000784s | 0.000801s | byte equality observed |
| mp_transform_front.test | 10 | 0.000801s | 0.000795s | 0.000799s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000366s | 0.000366s | 0.000763s | byte equality observed |
| mp_transform_if.test | 10 | 0.000800s | 0.000804s | 0.000837s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000813s | 0.000810s | 0.000819s | byte equality observed |
| mp_transform_q.test | 10 | 0.000800s | 0.000808s | 0.000822s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000812s | 0.000776s | 0.000803s | byte equality observed |
| mp_transform_second.test | 10 | 0.000799s | 0.000817s | 0.000795s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000373s | 0.000370s | 0.000802s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000787s | 0.000788s | 0.000790s | byte equality observed |
| mp_transform_third.test | 10 | 0.000803s | 0.000814s | 0.000803s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000371s | 0.000369s | 0.000809s | byte equality observed |
| mp_unique.test | 10 | 0.000798s | 0.000789s | 0.000800s | byte equality observed |
| mp_unique_if.test | 10 | 0.000807s | 0.000813s | 0.000818s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000819s | 0.000844s | 0.000807s | byte equality observed |
| mp_valid.test | 10 | 0.000790s | 0.000841s | 0.000803s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000807s | 0.000802s | 0.000783s | byte equality observed |
| mp_value.test | 10 | 0.000366s | 0.000368s | 0.000782s | byte equality observed |
| mp_with_index.test | 10 | 0.001124s | 0.001061s | 0.000998s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000377s | 0.000369s | 0.000793s | byte equality observed |
| mpl.test | 10 | 0.000816s | 0.000810s | 0.000836s | byte equality observed |
| mpl_list.test | 10 | 0.000798s | 0.000801s | 0.000799s | byte equality observed |
| mpl_tuple.test | 10 | 0.000805s | 0.000796s | 0.000818s | byte equality observed |
| mpl_version.test | 10 | 0.000805s | 0.000794s | 0.000815s | byte equality observed |
| set_version.test | 10 | 0.000800s | 0.000819s | 0.000782s | byte equality observed |
| tuple_apply.test | 10 | 0.000811s | 0.000795s | 0.000807s | byte equality observed |
| tuple_for_each.test | 10 | 0.000813s | 0.000785s | 0.000839s | byte equality observed |
| tuple_transform.test | 10 | 0.000816s | 0.000773s | 0.000828s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000832s | 0.000823s | 0.000805s | byte equality observed |
| tuple_version.test | 10 | 0.000807s | 0.000811s | 0.000825s | byte equality observed |
| utility_version.test | 10 | 0.000796s | 0.000800s | 0.000807s | byte equality observed |
| version.test | 10 | 0.000810s | 0.000799s | 0.000790s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
