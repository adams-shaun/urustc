# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.033430 | 0.063072 | 0.096317 | — | — | — |
| complex_h.test | COMPILE | 0.139013 | 0.259384 | 0.368901 | — | — | — |
| mp_size.test | RUN | 0.166086 | 0.876486 | 0.481327 | 0.001257 | 0.001295 | 0.001444 |
| mp_size_2.test | RUN | 0.014011 | 0.032022 | 0.045432 | 0.000553 | 0.000490 | 0.001204 |
| mp_empty.test | RUN | 0.156696 | 0.528371 | 0.464359 | 0.001475 | 0.001438 | 0.001198 |
| mp_empty_2.test | RUN | 0.013828 | 0.031263 | 0.046910 | 0.000508 | 0.000501 | 0.001165 |
| mp_assign.test | RUN | 0.173835 | 1.164412 | 0.628419 | 0.001326 | 0.001402 | 0.001111 |
| mp_assign_2.test | RUN | 0.014875 | 0.032987 | 0.044500 | 0.000514 | 0.000566 | 0.001158 |
| mp_clear.test | RUN | 0.152636 | 0.480292 | 0.454895 | 0.001347 | 0.001311 | 0.001120 |
| mp_clear_2.test | RUN | 0.014121 | 0.031358 | 0.047209 | 0.000477 | 0.000489 | 0.001200 |
| mp_front.test | RUN | 0.154845 | 0.801179 | 0.528357 | 0.001361 | 0.001323 | 0.001147 |
| mp_front_2.test | RUN | 0.013523 | 0.029865 | 0.046713 | 0.000398 | 0.000489 | 0.001053 |
| mp_pop_front.test | RUN | 0.150127 | 0.836778 | 0.539996 | 0.001201 | 0.001206 | 0.001128 |
| mp_pop_front_2.test | RUN | 0.013102 | 0.030210 | 0.046479 | 0.000443 | 0.000630 | 0.001223 |
| mp_second.test | RUN | 0.150910 | 0.527881 | 0.512207 | 0.001420 | 0.001327 | 0.001170 |
| mp_second_2.test | RUN | 0.013252 | 0.031483 | 0.045293 | 0.000490 | 0.000481 | 0.001154 |
| mp_third.test | RUN | 0.146766 | 0.478321 | 0.462678 | 0.001323 | 0.001410 | 0.001083 |
| mp_third_2.test | RUN | 0.012904 | 0.032511 | 0.047440 | 0.000500 | 0.000493 | 0.001146 |
| mp_push_front.test | RUN | 0.189400 | 1.755958 | 0.864522 | 0.001274 | 0.001408 | 0.001188 |
| mp_push_front_2.test | RUN | 0.012616 | 0.030682 | 0.047192 | 0.000482 | 0.000519 | 0.001216 |
| mp_push_back.test | RUN | 0.182697 | 1.760001 | 0.872553 | 0.001277 | 0.001394 | 0.001121 |
| mp_push_back_2.test | RUN | 0.012391 | 0.030311 | 0.048223 | 0.000486 | 0.000489 | 0.001270 |
| mp_rename.test | RUN | 0.176706 | 1.619683 | 0.745650 | 0.001203 | 0.001446 | 0.001165 |
| mp_rename_2.test | RUN | 0.012967 | 0.030756 | 0.048342 | 0.000493 | 0.000522 | 0.001129 |
| mp_append.test | RUN | 0.190758 | 1.852407 | 0.829873 | 0.001448 | 0.001231 | 0.001093 |
| mp_append_2.test | RUN | 0.472393 | 4.095193 | 1.121345 | 0.001542 | 0.001497 | 0.001271 |
| mp_append_3.test | RUN | 0.013973 | 0.031080 | 0.045128 | 0.000485 | 0.000508 | 0.001247 |
| mp_append_sf.test | RUN | 0.138550 | 0.443423 | 0.436726 | 0.001178 | 0.001189 | 0.001191 |
| mp_replace_front.test | RUN | 0.173533 | 1.297156 | 0.639168 | 0.001323 | 0.001315 | 0.001149 |
| mp_replace_front_2.test | RUN | 0.013704 | 0.032439 | 0.045613 | 0.000505 | 0.000607 | 0.001157 |
| mp_replace_second.test | RUN | 0.175618 | 0.841829 | 0.611719 | 0.001307 | 0.001248 | 0.001250 |
| mp_replace_second_2.test | RUN | 0.014430 | 0.031593 | 0.047044 | 0.000476 | 0.000596 | 0.001064 |
| mp_replace_third.test | RUN | 0.164450 | 0.694001 | 0.547076 | 0.001514 | 0.001497 | 0.001150 |
| mp_replace_third_2.test | RUN | 0.013274 | 0.030936 | 0.043649 | 0.000556 | 0.000507 | 0.001092 |
| mp_apply_q.test | RUN | 0.176257 | 1.641324 | 0.734782 | 0.001239 | 0.001419 | 0.001177 |
| mp_apply_q_sf.test | RUN | 0.148959 | 0.481848 | 0.439348 | 0.001250 | 0.001350 | 0.001157 |
| mp_is_list.test | RUN | 0.155696 | 0.556604 | 0.475614 | 0.001259 | 0.001379 | 0.001141 |
| mp_list_c.test | RUN | 0.155227 | 0.663249 | 0.521171 | 0.001320 | 0.001373 | 0.001069 |
| mp_transform_front.test | RUN | 0.171507 | 1.318970 | 0.628007 | 0.001305 | 0.001216 | 0.001138 |
| mp_transform_front_2.test | RUN | 0.013091 | 0.030807 | 0.047682 | 0.000557 | 0.000494 | 0.001107 |
| mp_transform_second.test | RUN | 0.167230 | 1.143220 | 0.567121 | 0.001299 | 0.001400 | 0.001159 |
| mp_transform_second_2.test | RUN | 0.012848 | 0.033784 | 0.043972 | 0.000501 | 0.000510 | 0.001032 |
| mp_transform_third.test | RUN | 0.156460 | 0.857330 | 0.518080 | 0.001548 | 0.001233 | 0.001301 |
| mp_transform_third_2.test | RUN | 0.013132 | 0.028880 | 0.042402 | 0.000523 | 0.000497 | 0.001147 |
| mp_list_v.test | RUN | 0.013151 | 0.031681 | 0.045491 | 0.000517 | 0.000523 | 0.001169 |
| mp_rename_v.test | RUN | 0.012851 | 0.031972 | 0.042777 | 0.000432 | 0.000424 | 0.001251 |
| mp_is_value_list.test | RUN | 0.136241 | 0.333394 | 0.428266 | 0.001183 | 0.001333 | 0.001205 |
| mp_transform.test | RUN | 0.360760 | 2.768609 | 1.348191 | 0.001366 | 0.001216 | 0.001319 |
| mp_transform_2.test | RUN | 0.132811 | 0.303514 | 0.397449 | 0.001231 | 0.001226 | 0.001192 |
| mp_transform_q.test | RUN | 0.356351 | 2.654348 | 1.320587 | 0.001202 | 0.001250 | 0.001232 |
| mp_transform_q_2.test | RUN | 0.345575 | 0.863789 | 1.715330 | 0.001277 | 0.001274 | 0.001086 |
| mp_transform_sf.test | RUN | 0.149719 | 0.485256 | 0.469587 | 0.001187 | 0.001272 | 0.001313 |
| mp_transform_if.test | RUN | 0.188497 | 1.278412 | 0.749481 | 0.001274 | 0.001345 | 0.001312 |
| mp_transform_if_q.test | RUN | 0.185277 | 1.292400 | 0.758133 | 0.001271 | 0.001092 | 0.001120 |
| mp_filter.test | RUN | 0.167942 | 0.769099 | 0.566352 | 0.001244 | 0.001314 | 0.001086 |
| mp_fill.test | RUN | 0.153278 | 0.587021 | 0.515052 | 0.001375 | 0.001509 | 0.001182 |
| mp_fill_2.test | RUN | 0.024652 | 0.047070 | 0.073171 | 0.000499 | 0.000454 | 0.001132 |
| mp_count.test | RUN | 0.360754 | 1.405350 | 0.796223 | 0.001378 | 0.001430 | 0.001149 |
| mp_count_if.test | RUN | 0.346330 | 1.441162 | 0.872954 | 0.001220 | 0.001482 | 0.001066 |
| mp_count_if_q.test | RUN | 0.172651 | 0.929347 | 0.504275 | 0.001396 | 0.001226 | 0.001274 |
| mp_contains.test | RUN | 0.172678 | 0.565952 | 0.465782 | 0.001304 | 0.001207 | 0.001073 |
| mp_starts_with.test | RUN | 0.157275 | 0.546363 | 0.498502 | 0.001182 | 0.001313 | 0.001189 |
| mp_starts_with_sf.test | RUN | 0.154899 | 0.465179 | 0.470676 | 0.001165 | 0.001185 | 0.001127 |
| mp_repeat.test | RUN | 0.209942 | 2.340722 | 0.909767 | 0.001166 | 0.001290 | 0.000925 |
| mp_repeat_2.test | RUN | 0.024420 | 0.047324 | 0.077232 | 0.000482 | 0.000548 | 0.001144 |
| mp_repeat_3.test | RUN | 0.188218 | 0.304774 | 0.466243 | 0.001330 | 0.001314 | 0.001198 |
| mp_product.test | RUN | 0.175801 | 1.430151 | 0.686124 | 0.001306 | 0.001515 | 0.001100 |
| mp_drop.test | RUN | 0.183812 | 1.777052 | 0.779403 | 0.001125 | 0.001314 | 0.001045 |
| mp_drop_2.test | RUN | 0.023767 | 0.051073 | 0.072237 | 0.000478 | 0.000577 | 0.001149 |
| mp_iota.test | RUN | 0.185865 | 1.497672 | 0.677061 | 0.001389 | 0.001310 | 0.001250 |
| mp_iota_2.test | RUN | 0.202355 | 1.809725 | 0.780893 | 0.001203 | 0.001359 | 0.001225 |
| mp_at.test | RUN | 0.165531 | 0.768103 | 0.518313 | 0.001274 | 0.001322 | 0.001191 |
| mp_at_2.test | RUN | 0.025315 | 0.047862 | 0.071352 | 0.000470 | 0.000466 | 0.001064 |
| mp_at_sf.test | RUN | 0.153593 | 0.470328 | 0.461672 | 0.001193 | 0.001402 | 0.001174 |
| mp_take.test | RUN | 0.245741 | 2.359607 | 0.945651 | 0.001183 | 0.001235 | 0.001216 |
| mp_take_2.test | RUN | 0.023210 | 0.051417 | 0.073513 | 0.000463 | 0.000530 | 0.001128 |
| mp_slice.test | RUN | 0.320024 | 2.408510 | 1.202960 | 0.001331 | 0.001330 | 0.001082 |
| mp_slice_2.test | RUN | 0.021443 | 0.050045 | 0.075343 | 0.000381 | 0.000516 | 0.001266 |
| mp_replace.test | RUN | 0.179966 | 1.216098 | 0.790717 | 0.001289 | 0.001300 | 0.001204 |
| mp_replace_if.test | RUN | 0.171368 | 1.077039 | 0.716745 | 0.001156 | 0.001367 | 0.000990 |
| mp_replace_if_q.test | RUN | 0.177253 | 1.055019 | 0.687546 | 0.001288 | 0.001572 | 0.001324 |
| mp_copy_if.test | RUN | 0.185391 | 1.505625 | 0.661884 | 0.001376 | 0.001249 | 0.001392 |
| mp_copy_if_q.test | RUN | 0.186291 | 1.512843 | 0.675291 | 0.001268 | 0.001281 | 0.001249 |
| mp_remove.test | RUN | 0.169054 | 0.999616 | 0.690430 | 0.001423 | 0.001345 | 0.001098 |
| mp_remove_if.test | RUN | 0.185779 | 1.597668 | 0.730343 | 0.001326 | 0.001352 | 0.001166 |
| mp_remove_if_q.test | RUN | 0.185914 | 1.616673 | 0.713264 | 0.001373 | 0.001391 | 0.001245 |
| mp_partition.test | RUN | 0.181673 | 1.518652 | 0.743213 | 0.001246 | 0.001344 | 0.001308 |
| mp_partition_q.test | RUN | 0.183760 | 1.509727 | 0.749104 | 0.001179 | 0.001196 | 0.001341 |
| mp_sort.test | RUN | 0.178012 | 1.050562 | 0.652411 | 0.001160 | 0.001334 | 0.001153 |
| mp_sort_q.test | RUN | 0.171237 | 1.040445 | 0.656546 | 0.001321 | 0.001484 | 0.001258 |
| mp_find.test | RUN | 0.164789 | 1.121359 | 0.561155 | 0.001283 | 0.001360 | 0.001101 |
| mp_find_if.test | RUN | 0.164413 | 1.031037 | 0.535126 | 0.001291 | 0.001219 | 0.001104 |
| mp_find_if_q.test | RUN | 0.182530 | 1.153621 | 0.664140 | 0.001237 | 0.001291 | 0.001403 |
| mp_reverse.test | RUN | 0.362396 | 3.162429 | 1.313026 | 0.001107 | 0.001467 | 0.001154 |
| mp_fold.test | RUN | 0.631401 | 2.325506 | 3.327627 | 0.001463 | 0.001418 | 0.001208 |
| mp_fold_q.test | RUN | 0.169600 | 1.042022 | 0.626145 | 0.001227 | 0.001430 | 0.001063 |
| mp_fold_q_sf.test | RUN | 0.151754 | 0.477385 | 0.485889 | 0.001309 | 0.001347 | 0.001245 |
| mp_reverse_fold.test | RUN | 0.317640 | 2.353835 | 0.924500 | 0.001174 | 0.001506 | 0.001214 |
| mp_reverse_fold_q.test | RUN | 0.169450 | 1.293726 | 0.671582 | 0.001189 | 0.001416 | 0.001172 |
| mp_unique.test | RUN | 0.166541 | 1.170707 | 0.665143 | 0.001147 | 0.001341 | 0.001368 |
| mp_unique_if.test | RUN | 0.336193 | 2.449032 | 1.076574 | 0.001071 | 0.001282 | 0.001306 |
| mp_unique_if_q.test | RUN | 0.289197 | 2.392888 | 0.873231 | 0.001087 | 0.001260 | 0.001398 |
| mp_all_of.test | RUN | 0.444744 | 1.314602 | 1.137933 | 0.001252 | 0.001526 | 0.001290 |
| mp_all_of_q.test | RUN | 0.142009 | 0.568922 | 0.489795 | 0.001222 | 0.001478 | 0.001278 |
| mp_any_of.test | RUN | 0.439464 | 1.368603 | 1.082894 | 0.001338 | 0.001484 | 0.001201 |
| mp_any_of_q.test | RUN | 0.143285 | 0.565060 | 0.505785 | 0.001254 | 0.001465 | 0.001385 |
| mp_none_of.test | RUN | 0.431684 | 1.362294 | 1.077711 | 0.001359 | 0.001426 | 0.001215 |
| mp_none_of_q.test | RUN | 0.142991 | 0.562544 | 0.499492 | 0.001218 | 0.001561 | 0.001480 |
| mp_replace_at.test | RUN | 0.174030 | 1.160482 | 0.768044 | 0.001234 | 0.001290 | 0.001177 |
| mp_replace_at_c.test | RUN | 0.183930 | 1.159737 | 0.770940 | 0.001290 | 0.001336 | 0.001147 |
| mp_for_each.test | RUN | 0.174801 | 0.735081 | 0.752107 | 0.001426 | 0.001248 | 0.001109 |
| mp_insert.test | RUN | 0.294724 | 2.432112 | 1.069990 | 0.001292 | 0.001377 | 0.001208 |
| mp_insert_2.test | RUN | 0.022886 | 0.048093 | 0.076188 | 0.000404 | 0.000497 | 0.001267 |
| mp_erase.test | RUN | 0.331415 | 2.550346 | 1.281620 | 0.001384 | 0.001400 | 0.001265 |
| mp_erase_2.test | RUN | 0.023207 | 0.051620 | 0.076335 | 0.000459 | 0.000536 | 0.001259 |
| mp_with_index.test | RUN | 0.453537 | 5.037035 | 2.776324 | 0.001694 | 0.001689 | 0.001430 |
| mp_with_index_cx.test | RUN | 0.002656 | 0.016493 | 0.024076 | 0.000480 | 0.000525 | 0.001252 |
| mp_from_sequence.test | RUN | 0.191031 | 1.380322 | 0.705394 | 0.001146 | 0.001392 | 0.001342 |
| mp_from_sequence_2.test | RUN | 0.195704 | 1.556129 | 0.787504 | 0.001382 | 0.001267 | 0.001307 |
| mp_from_sequence_3.test | RUN | 0.162515 | 0.683500 | 0.557167 | 0.001235 | 0.001419 | 0.001086 |
| mp_min_element.test | RUN | 0.160608 | 0.621149 | 0.493629 | 0.001275 | 0.001323 | 0.001339 |
| mp_min_element_2.test | RUN | 0.023275 | 0.049280 | 0.074526 | 0.000479 | 0.000466 | 0.001277 |
| mp_min_element_q.test | RUN | 0.159011 | 0.614132 | 0.505955 | 0.001371 | 0.001471 | 0.001366 |
| mp_min_element_q_2.test | RUN | 0.023983 | 0.048822 | 0.077166 | 0.000492 | 0.000564 | 0.001227 |
| mp_max_element.test | RUN | 0.156097 | 0.613558 | 0.505885 | 0.001360 | 0.001220 | 0.001279 |
| mp_max_element_2.test | RUN | 0.023594 | 0.048697 | 0.073798 | 0.000453 | 0.000524 | 0.001267 |
| mp_max_element_q.test | RUN | 0.153016 | 0.601815 | 0.516373 | 0.001324 | 0.001303 | 0.001366 |
| mp_max_element_q_2.test | RUN | 0.022673 | 0.044729 | 0.071087 | 0.000486 | 0.000479 | 0.001051 |
| mp_nth_element.test | RUN | 0.179464 | 0.846168 | 0.628288 | 0.001255 | 0.001292 | 0.001180 |
| mp_nth_element_q.test | RUN | 0.174710 | 0.833832 | 0.622397 | 0.001253 | 0.001096 | 0.001058 |
| mp_back.test | RUN | 0.171929 | 0.692736 | 0.587148 | 0.001307 | 0.001146 | 0.001150 |
| mp_back_2.test | RUN | 0.022531 | 0.047742 | 0.076764 | 0.000549 | 0.000478 | 0.001176 |
| mp_pop_back.test | RUN | 0.528207 | 4.846226 | 1.280688 | 0.001289 | 0.001492 | 0.001120 |
| mp_pop_back_2.test | RUN | 0.023387 | 0.048450 | 0.075251 | 0.000531 | 0.000492 | 0.001139 |
| mp_flatten.test | RUN | 0.207198 | 1.677147 | 0.843751 | 0.001354 | 0.001329 | 0.001190 |
| mp_rotate_left.test | RUN | 0.202866 | 1.813010 | 0.820888 | 0.001309 | 0.001081 | 0.001292 |
| mp_rotate_right.test | RUN | 0.198139 | 1.800963 | 0.844538 | 0.001391 | 0.001405 | 0.001190 |
| mp_power_set.test | RUN | 0.206205 | 1.768891 | 0.841105 | 0.001442 | 0.001392 | 0.001284 |
| mp_partial_sum.test | RUN | 0.284679 | 2.340006 | 0.956653 | 0.001306 | 0.001461 | 0.001342 |
| mp_iterate.test | RUN | 0.181584 | 0.709923 | 0.641950 | 0.001449 | 0.001462 | 0.001143 |
| mp_pairwise_fold.test | RUN | 0.203273 | 1.598140 | 0.833323 | 0.001420 | 0.001054 | 0.001437 |
| mp_pairwise_fold_q.test | RUN | 0.160606 | 0.462527 | 0.485242 | 0.001377 | 0.001308 | 0.001401 |
| mp_sliding_fold.test | RUN | 0.430018 | 3.080644 | 1.615554 | 0.001233 | 0.001357 | 0.001057 |
| mp_sliding_fold_q.test | RUN | 0.436135 | 3.110863 | 1.599663 | 0.001242 | 0.001178 | 0.001189 |
| mp_intersperse.test | RUN | 0.188103 | 1.138048 | 0.752501 | 0.001279 | 0.001291 | 0.001182 |
| mp_split.test | RUN | 0.301780 | 2.200634 | 1.023409 | 0.001361 | 0.001490 | 0.001327 |
| mp_join.test | RUN | 0.212224 | 1.875953 | 0.923759 | 0.001199 | 0.001546 | 0.001145 |
| integral.test | RUN | 0.166840 | 0.839929 | 0.547463 | 0.001520 | 0.001287 | 0.001324 |
| mp_value.test | RUN | 0.010566 | 0.027922 | 0.037795 | 0.000562 | 0.000524 | 0.001271 |
| mp_identity.test | RUN | 0.158819 | 0.773371 | 0.514396 | 0.001289 | 0.001522 | 0.001161 |
| mp_inherit.test | RUN | 0.148276 | 0.544094 | 0.493617 | 0.001346 | 0.001412 | 0.001300 |
| mp_if.test | RUN | 0.153792 | 0.642102 | 0.487961 | 0.001287 | 0.001354 | 0.001225 |
| mp_if_sf.test | RUN | 0.145483 | 0.463363 | 0.441002 | 0.001159 | 0.001372 | 0.001228 |
| mp_eval_if.test | RUN | 0.153219 | 0.667234 | 0.492999 | 0.001275 | 0.001246 | 0.001078 |
| mp_eval_if_sf.test | RUN | 0.142803 | 0.455853 | 0.456841 | 0.001396 | 0.001316 | 0.001210 |
| mp_valid.test | RUN | 0.149415 | 0.468820 | 0.454368 | 0.001289 | 0.001432 | 0.001346 |
| mp_defer.test | RUN | 0.159586 | 0.794412 | 0.554972 | 0.001237 | 0.001340 | 0.001244 |
| mp_quote.test | RUN | 0.160058 | 0.805994 | 0.571452 | 0.001302 | 0.001598 | 0.001222 |
| mp_invoke_q.test | RUN | 0.173873 | 1.064065 | 0.637857 | 0.001342 | 0.001252 | 0.001133 |
| mp_invoke_q_sf.test | RUN | 0.141957 | 0.469460 | 0.455126 | 0.001198 | 0.001481 | 0.001235 |
| mp_quote_trait.test | RUN | 0.155539 | 0.851360 | 0.557895 | 0.001301 | 0.001504 | 0.001310 |
| mp_cond.test | RUN | 0.147033 | 0.554289 | 0.482460 | 0.001447 | 0.001482 | 0.001217 |
| mp_cond_sf.test | RUN | 0.143045 | 0.478338 | 0.447485 | 0.001306 | 0.001471 | 0.001263 |
| mp_not_fn.test | RUN | 0.140919 | 0.462318 | 0.438159 | 0.001294 | 0.001381 | 0.001372 |
| mp_eval_if_not.test | RUN | 0.160091 | 0.668890 | 0.504261 | 0.001272 | 0.001379 | 0.001120 |
| mp_eval_or.test | RUN | 0.141393 | 0.346451 | 0.463647 | 0.001427 | 0.001517 | 0.001143 |
| mp_compose.test | RUN | 0.162225 | 1.112985 | 0.624259 | 0.001299 | 0.001387 | 0.001118 |
| mp_valid_and_true.test | RUN | 0.149186 | 0.562134 | 0.478845 | 0.001313 | 0.001488 | 0.001363 |
| mp_compose_sf.test | COMPILE | 0.034865 | 0.064627 | 0.109887 | — | — | — |
| integer_sequence.test | RUN | 0.178564 | 1.087075 | 0.692123 | 0.001183 | 0.001473 | 0.001150 |
| tuple_for_each.test | RUN | 0.148801 | 0.401985 | 0.468250 | 0.001314 | 0.001190 | 0.001202 |
| tuple_for_each_cx.test | COMPILE | 0.026221 | 0.058314 | 0.082667 | — | — | — |
| tuple_apply.test | RUN | 0.149806 | 0.397953 | 0.493230 | 0.001372 | 0.001370 | 0.001275 |
| tuple_apply_cx.test | COMPILE | 0.037731 | 0.078650 | 0.117371 | — | — | — |
| construct_from_tuple.test | RUN | 0.145759 | 0.413587 | 0.481489 | 0.001412 | 0.001466 | 0.001229 |
| construct_from_tuple_cx.test | COMPILE | 0.039342 | 0.080283 | 0.108228 | — | — | — |
| tuple_transform.test | RUN | 0.236423 | 0.863507 | 0.954793 | 0.001400 | 0.001280 | 0.001086 |
| tuple_transform_2.test | RUN | 0.206559 | 0.632275 | 0.862819 | 0.001535 | 0.001318 | 0.001198 |
| tuple_transform_cx.test | COMPILE | 0.034318 | 0.078497 | 0.117122 | — | — | — |
| mp_set_contains.test | RUN | 0.158463 | 0.561203 | 0.484819 | 0.001281 | 0.001294 | 0.001124 |
| mp_set_push_back.test | RUN | 0.206290 | 1.770923 | 0.846742 | 0.001415 | 0.001414 | 0.001359 |
| mp_set_push_front.test | RUN | 0.290302 | 2.137878 | 0.967679 | 0.001376 | 0.001250 | 0.001184 |
| mp_is_set.test | RUN | 0.159149 | 0.576112 | 0.491550 | 0.001413 | 0.001313 | 0.001246 |
| mp_set_union.test | RUN | 0.198688 | 1.488046 | 0.788993 | 0.001382 | 0.001440 | 0.001137 |
| mp_set_union_sf.test | RUN | 0.143185 | 0.450719 | 0.453901 | 0.001362 | 0.001396 | 0.001345 |
| mp_set_difference.test | RUN | 0.175713 | 1.171382 | 0.679713 | 0.001486 | 0.001335 | 0.001247 |
| mp_set_difference_sf.test | RUN | 0.147829 | 0.447798 | 0.444505 | 0.001341 | 0.001236 | 0.001157 |
| mp_set_intersection.test | RUN | 0.170475 | 1.151518 | 0.645231 | 0.001252 | 0.001360 | 0.001116 |
| mp_set_intersection_sf.test | RUN | 0.153854 | 0.454169 | 0.435285 | 0.001331 | 0.001167 | 0.001182 |
| mp_all.test | RUN | 0.153625 | 0.556461 | 0.491878 | 0.001342 | 0.001334 | 0.001191 |
| mp_all_2.test | RUN | 0.478532 | 1.261042 | 1.115000 | 0.001542 | 0.001477 | 0.001291 |
| mp_and.test | RUN | 0.154244 | 0.556821 | 0.466551 | 0.001282 | 0.001421 | 0.001275 |
| mp_any.test | RUN | 0.152418 | 0.546916 | 0.498596 | 0.001426 | 0.001381 | 0.001386 |
| mp_any_2.test | RUN | 0.474190 | 1.234414 | 1.087539 | 0.001346 | 0.001508 | 0.001201 |
| mp_or.test | RUN | 0.152105 | 0.544757 | 0.508474 | 0.001404 | 0.001502 | 0.001274 |
| mp_same.test | RUN | 0.331469 | 0.980530 | 0.793402 | 0.001519 | 0.001452 | 0.001141 |
| mp_plus.test | RUN | 0.164155 | 0.691067 | 0.527002 | 0.001295 | 0.001246 | 0.001047 |
| mp_less.test | RUN | 0.162001 | 0.582009 | 0.468505 | 0.001310 | 0.001278 | 0.001183 |
| mp_min.test | RUN | 0.152072 | 0.523720 | 0.473523 | 0.001393 | 0.001441 | 0.001207 |
| mp_max.test | RUN | 0.154375 | 0.575697 | 0.489848 | 0.001269 | 0.001431 | 0.001136 |
| mp_similar.test | RUN | 0.152214 | 0.556984 | 0.478501 | 0.001194 | 0.001309 | 0.001243 |
| mp_map_find.test | RUN | 0.184388 | 1.025869 | 0.641597 | 0.001157 | 0.001244 | 0.001192 |
| mp_map_find_2.test | RUN | 0.162522 | 0.398410 | 0.549701 | 0.001382 | 0.001292 | 0.001232 |
| mp_map_find_3.test | RUN | 0.159810 | 0.394967 | 0.547974 | 0.001273 | 0.001506 | 0.001225 |
| mp_map_find_4.test | RUN | 0.152031 | 0.367682 | 0.497104 | 0.001178 | 0.001409 | 0.001102 |
| mp_map_contains.test | RUN | 0.155504 | 0.561639 | 0.499076 | 0.001290 | 0.001375 | 0.001420 |
| mp_map_insert.test | RUN | 0.202628 | 1.982077 | 0.908534 | 0.001388 | 0.001228 | 0.001123 |
| mp_map_replace.test | RUN | 0.294669 | 2.248379 | 1.062031 | 0.000992 | 0.001488 | 0.001174 |
| mp_map_erase.test | RUN | 0.197430 | 1.684554 | 0.870175 | 0.001386 | 0.001424 | 0.001329 |
| mp_map_update.test | RUN | 0.172037 | 1.074395 | 0.684679 | 0.001495 | 0.001454 | 0.001125 |
| mp_map_update_q.test | RUN | 0.170094 | 1.073083 | 0.668980 | 0.001461 | 0.001224 | 0.001076 |
| mp_map_keys.test | RUN | 0.167074 | 0.963806 | 0.648723 | 0.001198 | 0.001545 | 0.001237 |
| mp_is_map.test | RUN | 0.153609 | 0.586123 | 0.517952 | 0.001229 | 0.001421 | 0.001347 |
| mp_bind.test | RUN | 0.184888 | 1.756049 | 0.784050 | 0.001118 | 0.001385 | 0.001155 |
| mp_bind_q.test | RUN | 0.175029 | 1.087511 | 0.624773 | 0.001361 | 0.001333 | 0.001032 |
| mp_bind_front.test | RUN | 0.168663 | 1.172455 | 0.605344 | 0.001236 | 0.001196 | 0.001120 |
| mp_bind_back.test | RUN | 0.165823 | 1.176328 | 0.604080 | 0.001118 | 0.001427 | 0.001188 |
| mp_lambda.test | RUN | 0.420608 | 3.577863 | 1.645097 | 0.001204 | 0.001049 | 0.001471 |
| mpl.test | RUN | 0.340606 | 0.901266 | 1.320129 | 0.001246 | 0.001129 | 0.001133 |
| mpl_list.test | RUN | 0.186279 | 0.700374 | 0.591971 | 0.001234 | 0.001380 | 0.001213 |
| mpl_tuple.test | RUN | 0.190727 | 0.693128 | 0.601689 | 0.001246 | 0.001222 | 0.001140 |
| version.test | RUN | 0.097185 | 0.245292 | 0.313038 | 0.001262 | 0.001375 | 0.001197 |
| mp11_version.test | RUN | 0.118668 | 0.283753 | 0.350473 | 0.001296 | 0.001441 | 0.001272 |
| list_version.test | RUN | 0.099209 | 0.254642 | 0.310813 | 0.001237 | 0.001336 | 0.001294 |
| algorithm_version.test | RUN | 0.111638 | 0.266477 | 0.333538 | 0.001273 | 0.001386 | 0.001303 |
| integral_version.test | RUN | 0.098274 | 0.246488 | 0.291342 | 0.001355 | 0.001325 | 0.001185 |
| utility_version.test | RUN | 0.101191 | 0.248399 | 0.301565 | 0.001182 | 0.001389 | 0.001168 |
| function_version.test | RUN | 0.105340 | 0.258505 | 0.309305 | 0.001205 | 0.001452 | 0.001260 |
| map_version.test | RUN | 0.115716 | 0.271861 | 0.333344 | 0.001292 | 0.001526 | 0.000965 |
| set_version.test | RUN | 0.103844 | 0.256969 | 0.313336 | 0.001378 | 0.001321 | 0.001219 |
| bind_version.test | RUN | 0.108936 | 0.273074 | 0.327769 | 0.001212 | 0.001167 | 0.001429 |
| integer_sequence_version.test | RUN | 0.094878 | 0.245915 | 0.305044 | 0.001129 | 0.001342 | 0.000867 |
| tuple_version.test | RUN | 0.108343 | 0.273303 | 0.244596 | 0.000891 | 0.000973 | 0.001245 |
| mpl_version.test | RUN | 0.082469 | 0.198728 | 0.330974 | 0.000906 | 0.001005 | 0.000868 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.984×, 1.002× | 1.011× |
| clang | 1.101× | 1.124×, 1.077× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000761s | 0.000731s | 0.000774s | byte equality observed |
| bind_version.test | 10 | 0.000757s | 0.000764s | 0.000771s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000752s | 0.000751s | 0.000771s | byte equality observed |
| function_version.test | 10 | 0.000753s | 0.000761s | 0.000828s | byte equality observed |
| integer_sequence.test | 10 | 0.000759s | 0.000750s | 0.000834s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000760s | 0.000746s | 0.000809s | byte equality observed |
| integral.test | 10 | 0.000768s | 0.000745s | 0.000824s | byte equality observed |
| integral_version.test | 10 | 0.000768s | 0.000742s | 0.000808s | byte equality observed |
| list_version.test | 10 | 0.000769s | 0.000738s | 0.000805s | byte equality observed |
| map_version.test | 10 | 0.000771s | 0.000759s | 0.000796s | byte equality observed |
| mp11_version.test | 10 | 0.000757s | 0.000743s | 0.000821s | byte equality observed |
| mp_all.test | 10 | 0.000771s | 0.000752s | 0.000790s | byte equality observed |
| mp_all_2.test | 10 | 0.000776s | 0.000764s | 0.000806s | byte equality observed |
| mp_all_of.test | 10 | 0.000772s | 0.000782s | 0.000795s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000771s | 0.000778s | 0.000781s | byte equality observed |
| mp_and.test | 10 | 0.000760s | 0.000780s | 0.000804s | byte equality observed |
| mp_any.test | 10 | 0.000764s | 0.000776s | 0.000799s | byte equality observed |
| mp_any_2.test | 10 | 0.000800s | 0.000767s | 0.000806s | byte equality observed |
| mp_any_of.test | 10 | 0.000811s | 0.000805s | 0.000785s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000810s | 0.000785s | 0.000806s | byte equality observed |
| mp_append.test | 10 | 0.000814s | 0.000778s | 0.000797s | byte equality observed |
| mp_append_2.test | 10 | 0.000824s | 0.000812s | 0.000806s | byte equality observed |
| mp_append_3.test | 10 | 0.000360s | 0.000365s | 0.000788s | byte equality observed |
| mp_append_sf.test | 10 | 0.000814s | 0.000811s | 0.000804s | byte equality observed |
| mp_apply_q.test | 10 | 0.000822s | 0.000794s | 0.000801s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000800s | 0.000789s | 0.000808s | byte equality observed |
| mp_assign.test | 10 | 0.000812s | 0.000795s | 0.000821s | byte equality observed |
| mp_assign_2.test | 10 | 0.000363s | 0.000359s | 0.000784s | byte equality observed |
| mp_at.test | 10 | 0.000817s | 0.000815s | 0.000823s | byte equality observed |
| mp_at_2.test | 10 | 0.000359s | 0.000379s | 0.000797s | byte equality observed |
| mp_at_sf.test | 10 | 0.000803s | 0.000796s | 0.000789s | byte equality observed |
| mp_back.test | 10 | 0.000787s | 0.000801s | 0.000808s | byte equality observed |
| mp_back_2.test | 10 | 0.000369s | 0.000367s | 0.000783s | byte equality observed |
| mp_bind.test | 10 | 0.000806s | 0.000788s | 0.000820s | byte equality observed |
| mp_bind_back.test | 10 | 0.000820s | 0.000800s | 0.000826s | byte equality observed |
| mp_bind_front.test | 10 | 0.000797s | 0.000777s | 0.000805s | byte equality observed |
| mp_bind_q.test | 10 | 0.000795s | 0.000776s | 0.000813s | byte equality observed |
| mp_clear.test | 10 | 0.000814s | 0.000811s | 0.000826s | byte equality observed |
| mp_clear_2.test | 10 | 0.000370s | 0.000373s | 0.000802s | byte equality observed |
| mp_compose.test | 10 | 0.000804s | 0.000814s | 0.000823s | byte equality observed |
| mp_cond.test | 10 | 0.000812s | 0.000813s | 0.000793s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000804s | 0.000800s | 0.000800s | byte equality observed |
| mp_contains.test | 10 | 0.000813s | 0.000814s | 0.000798s | byte equality observed |
| mp_copy_if.test | 10 | 0.000815s | 0.000813s | 0.000805s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000798s | 0.000808s | 0.000793s | byte equality observed |
| mp_count.test | 10 | 0.000803s | 0.000789s | 0.000806s | byte equality observed |
| mp_count_if.test | 10 | 0.000793s | 0.000800s | 0.000792s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000800s | 0.000819s | 0.000813s | byte equality observed |
| mp_defer.test | 10 | 0.000795s | 0.000812s | 0.000831s | byte equality observed |
| mp_drop.test | 10 | 0.000803s | 0.000830s | 0.000803s | byte equality observed |
| mp_drop_2.test | 10 | 0.000367s | 0.000372s | 0.000780s | byte equality observed |
| mp_empty.test | 10 | 0.000804s | 0.000805s | 0.000777s | byte equality observed |
| mp_empty_2.test | 10 | 0.000356s | 0.000380s | 0.000779s | byte equality observed |
| mp_erase.test | 10 | 0.000824s | 0.000836s | 0.000784s | byte equality observed |
| mp_erase_2.test | 10 | 0.000365s | 0.000367s | 0.000762s | byte equality observed |
| mp_eval_if.test | 10 | 0.000806s | 0.000801s | 0.000787s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000798s | 0.000802s | 0.000822s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000798s | 0.000801s | 0.000773s | byte equality observed |
| mp_eval_or.test | 10 | 0.000813s | 0.000803s | 0.000790s | byte equality observed |
| mp_fill.test | 10 | 0.000787s | 0.000822s | 0.000774s | byte equality observed |
| mp_fill_2.test | 10 | 0.000359s | 0.000372s | 0.000764s | byte equality observed |
| mp_filter.test | 10 | 0.000791s | 0.000802s | 0.000806s | byte equality observed |
| mp_find.test | 10 | 0.000788s | 0.000809s | 0.000794s | byte equality observed |
| mp_find_if.test | 10 | 0.000800s | 0.000793s | 0.000796s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000812s | 0.000802s | 0.000790s | byte equality observed |
| mp_flatten.test | 10 | 0.000783s | 0.000791s | 0.000795s | byte equality observed |
| mp_fold.test | 10 | 0.000820s | 0.000800s | 0.000808s | byte equality observed |
| mp_fold_q.test | 10 | 0.000784s | 0.000805s | 0.000807s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000781s | 0.000795s | 0.000791s | byte equality observed |
| mp_for_each.test | 10 | 0.000788s | 0.000778s | 0.000806s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000785s | 0.000819s | 0.000804s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000783s | 0.000804s | 0.000796s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000791s | 0.000814s | 0.000796s | byte equality observed |
| mp_front.test | 10 | 0.000798s | 0.000829s | 0.000817s | byte equality observed |
| mp_front_2.test | 10 | 0.000364s | 0.000369s | 0.000779s | byte equality observed |
| mp_identity.test | 10 | 0.000794s | 0.000801s | 0.000795s | byte equality observed |
| mp_if.test | 10 | 0.000779s | 0.000806s | 0.000804s | byte equality observed |
| mp_if_sf.test | 10 | 0.000774s | 0.000815s | 0.000785s | byte equality observed |
| mp_inherit.test | 10 | 0.000809s | 0.000811s | 0.000790s | byte equality observed |
| mp_insert.test | 10 | 0.000839s | 0.000813s | 0.000811s | byte equality observed |
| mp_insert_2.test | 10 | 0.000380s | 0.000371s | 0.000776s | byte equality observed |
| mp_intersperse.test | 10 | 0.000797s | 0.000802s | 0.000782s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000807s | 0.000803s | 0.000775s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000793s | 0.000814s | 0.000768s | byte equality observed |
| mp_iota.test | 10 | 0.000791s | 0.000810s | 0.000809s | byte equality observed |
| mp_iota_2.test | 10 | 0.000808s | 0.000804s | 0.000793s | byte equality observed |
| mp_is_list.test | 10 | 0.000794s | 0.000807s | 0.000809s | byte equality observed |
| mp_is_map.test | 10 | 0.000802s | 0.000801s | 0.000811s | byte equality observed |
| mp_is_set.test | 5 | 0.000790s | 0.000811s | 0.000812s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000788s | 0.000808s | 0.000810s | byte equality observed |
| mp_iterate.test | 10 | 0.000788s | 0.000821s | 0.000820s | byte equality observed |
| mp_join.test | 10 | 0.000787s | 0.000817s | 0.000802s | byte equality observed |
| mp_lambda.test | 10 | 0.000823s | 0.000820s | 0.000803s | byte equality observed |
| mp_less.test | 10 | 0.000802s | 0.000809s | 0.000799s | byte equality observed |
| mp_list_c.test | 10 | 0.000798s | 0.000812s | 0.000827s | byte equality observed |
| mp_list_v.test | 10 | 0.000370s | 0.000370s | 0.000785s | byte equality observed |
| mp_map_contains.test | 10 | 0.000814s | 0.000815s | 0.000812s | byte equality observed |
| mp_map_erase.test | 10 | 0.000787s | 0.000813s | 0.000806s | byte equality observed |
| mp_map_find.test | 10 | 0.000801s | 0.000810s | 0.000816s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000802s | 0.000783s | 0.000811s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000819s | 0.000815s | 0.000825s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000804s | 0.000819s | 0.000824s | byte equality observed |
| mp_map_insert.test | 10 | 0.000790s | 0.000800s | 0.000817s | byte equality observed |
| mp_map_keys.test | 10 | 0.000821s | 0.000798s | 0.000818s | byte equality observed |
| mp_map_replace.test | 10 | 0.000825s | 0.000822s | 0.000789s | byte equality observed |
| mp_map_update.test | 10 | 0.000804s | 0.000788s | 0.000794s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000806s | 0.000831s | 0.000782s | byte equality observed |
| mp_max.test | 10 | 0.000820s | 0.000807s | 0.000769s | byte equality observed |
| mp_max_element.test | 10 | 0.000799s | 0.000805s | 0.000799s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000367s | 0.000358s | 0.000783s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000816s | 0.000816s | 0.000813s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000369s | 0.000359s | 0.000795s | byte equality observed |
| mp_min.test | 10 | 0.000804s | 0.000793s | 0.000799s | byte equality observed |
| mp_min_element.test | 10 | 0.000809s | 0.000808s | 0.000804s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000382s | 0.000358s | 0.000773s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000831s | 0.000809s | 0.000824s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000373s | 0.000357s | 0.000798s | byte equality observed |
| mp_none_of.test | 10 | 0.000826s | 0.000784s | 0.000786s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000806s | 0.000807s | 0.000816s | byte equality observed |
| mp_not_fn.test | 10 | 0.000816s | 0.000805s | 0.000815s | byte equality observed |
| mp_nth_element.test | 10 | 0.000805s | 0.000798s | 0.000840s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000820s | 0.000804s | 0.000816s | byte equality observed |
| mp_or.test | 10 | 0.000819s | 0.000805s | 0.000808s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000806s | 0.000802s | 0.000818s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000797s | 0.000799s | 0.000815s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000815s | 0.000793s | 0.000814s | byte equality observed |
| mp_partition.test | 10 | 0.000812s | 0.000806s | 0.000828s | byte equality observed |
| mp_partition_q.test | 10 | 0.000820s | 0.000801s | 0.000807s | byte equality observed |
| mp_plus.test | 10 | 0.000836s | 0.000784s | 0.000827s | byte equality observed |
| mp_pop_back.test | 10 | 0.000844s | 0.000806s | 0.000817s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000383s | 0.000367s | 0.000800s | byte equality observed |
| mp_pop_front.test | 10 | 0.000815s | 0.000828s | 0.000808s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000382s | 0.000358s | 0.000789s | byte equality observed |
| mp_power_set.test | 10 | 0.000803s | 0.000789s | 0.000799s | byte equality observed |
| mp_product.test | 10 | 0.000809s | 0.000804s | 0.000806s | byte equality observed |
| mp_push_back.test | 10 | 0.000814s | 0.000804s | 0.000823s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000370s | 0.000358s | 0.000785s | byte equality observed |
| mp_push_front.test | 10 | 0.000820s | 0.000815s | 0.000811s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000365s | 0.000368s | 0.000811s | byte equality observed |
| mp_quote.test | 10 | 0.000795s | 0.000838s | 0.000807s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000825s | 0.000804s | 0.000817s | byte equality observed |
| mp_remove.test | 10 | 0.000804s | 0.000816s | 0.000795s | byte equality observed |
| mp_remove_if.test | 10 | 0.000794s | 0.000802s | 0.000809s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000786s | 0.000815s | 0.000780s | byte equality observed |
| mp_rename.test | 10 | 0.000809s | 0.000823s | 0.000795s | byte equality observed |
| mp_rename_2.test | 10 | 0.000369s | 0.000367s | 0.000785s | byte equality observed |
| mp_rename_v.test | 10 | 0.000375s | 0.000357s | 0.000778s | byte equality observed |
| mp_repeat.test | 10 | 0.000823s | 0.000826s | 0.000811s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000367s | 0.000361s | 0.000788s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000808s | 0.000775s | 0.000802s | byte equality observed |
| mp_replace.test | 10 | 0.000814s | 0.000790s | 0.000795s | byte equality observed |
| mp_replace_at.test | 10 | 0.000810s | 0.000804s | 0.000814s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000785s | 0.000813s | 0.000794s | byte equality observed |
| mp_replace_front.test | 10 | 0.000816s | 0.000823s | 0.000782s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000373s | 0.000369s | 0.000800s | byte equality observed |
| mp_replace_if.test | 10 | 0.000832s | 0.000823s | 0.000823s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000812s | 0.000822s | 0.000782s | byte equality observed |
| mp_replace_second.test | 10 | 0.000800s | 0.000813s | 0.000839s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000362s | 0.000379s | 0.000777s | byte equality observed |
| mp_replace_third.test | 10 | 0.000798s | 0.000812s | 0.000795s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000367s | 0.000368s | 0.000787s | byte equality observed |
| mp_reverse.test | 10 | 0.000820s | 0.000800s | 0.000799s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000816s | 0.000799s | 0.000792s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000797s | 0.000797s | 0.000802s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000802s | 0.000799s | 0.000827s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000801s | 0.000801s | 0.000795s | byte equality observed |
| mp_same.test | 10 | 0.000789s | 0.000799s | 0.000835s | byte equality observed |
| mp_second.test | 10 | 0.000797s | 0.000779s | 0.000810s | byte equality observed |
| mp_second_2.test | 10 | 0.000360s | 0.000365s | 0.000778s | byte equality observed |
| mp_set_contains.test | 10 | 0.000800s | 0.000791s | 0.000800s | byte equality observed |
| mp_set_difference.test | 10 | 0.000807s | 0.000803s | 0.000810s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000788s | 0.000800s | 0.000822s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000805s | 0.000807s | 0.000782s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000797s | 0.000802s | 0.000783s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000809s | 0.000830s | 0.000786s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000816s | 0.000807s | 0.000784s | byte equality observed |
| mp_set_union.test | 10 | 0.000800s | 0.000801s | 0.000802s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000794s | 0.000796s | 0.000790s | byte equality observed |
| mp_similar.test | 10 | 0.000797s | 0.000825s | 0.000817s | byte equality observed |
| mp_size.test | 10 | 0.000796s | 0.000854s | 0.000805s | byte equality observed |
| mp_size_2.test | 10 | 0.000373s | 0.000374s | 0.000780s | byte equality observed |
| mp_slice.test | 10 | 0.000817s | 0.000834s | 0.000797s | byte equality observed |
| mp_slice_2.test | 10 | 0.000363s | 0.000380s | 0.000795s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000834s | 0.000843s | 0.000819s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000830s | 0.000809s | 0.000808s | byte equality observed |
| mp_sort.test | 10 | 0.000808s | 0.000810s | 0.000815s | byte equality observed |
| mp_sort_q.test | 10 | 0.000802s | 0.000794s | 0.000792s | byte equality observed |
| mp_split.test | 10 | 0.000824s | 0.000795s | 0.000792s | byte equality observed |
| mp_starts_with.test | 10 | 0.000808s | 0.000809s | 0.000791s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000793s | 0.000785s | 0.000788s | byte equality observed |
| mp_take.test | 10 | 0.000821s | 0.000839s | 0.000796s | byte equality observed |
| mp_take_2.test | 10 | 0.000372s | 0.000368s | 0.000786s | byte equality observed |
| mp_third.test | 10 | 0.000812s | 0.000803s | 0.000814s | byte equality observed |
| mp_third_2.test | 10 | 0.000367s | 0.000369s | 0.000779s | byte equality observed |
| mp_transform.test | 10 | 0.000828s | 0.000834s | 0.000832s | byte equality observed |
| mp_transform_2.test | 10 | 0.000790s | 0.000771s | 0.000815s | byte equality observed |
| mp_transform_front.test | 10 | 0.000811s | 0.000813s | 0.000817s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000371s | 0.000360s | 0.000817s | byte equality observed |
| mp_transform_if.test | 10 | 0.000794s | 0.000817s | 0.000817s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000788s | 0.000818s | 0.000811s | byte equality observed |
| mp_transform_q.test | 10 | 0.000826s | 0.000821s | 0.000809s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000803s | 0.000774s | 0.000798s | byte equality observed |
| mp_transform_second.test | 10 | 0.000802s | 0.000823s | 0.000824s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000366s | 0.000366s | 0.000778s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000802s | 0.000793s | 0.000805s | byte equality observed |
| mp_transform_third.test | 10 | 0.000802s | 0.000796s | 0.000820s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000365s | 0.000363s | 0.000815s | byte equality observed |
| mp_unique.test | 10 | 0.000809s | 0.000815s | 0.000803s | byte equality observed |
| mp_unique_if.test | 10 | 0.000814s | 0.000818s | 0.000798s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000796s | 0.000804s | 0.000806s | byte equality observed |
| mp_valid.test | 10 | 0.000794s | 0.000808s | 0.000785s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000802s | 0.000808s | 0.000814s | byte equality observed |
| mp_value.test | 10 | 0.000370s | 0.000364s | 0.000790s | byte equality observed |
| mp_with_index.test | 10 | 0.001186s | 0.001057s | 0.001059s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000362s | 0.000351s | 0.000783s | byte equality observed |
| mpl.test | 10 | 0.000806s | 0.000785s | 0.000827s | byte equality observed |
| mpl_list.test | 10 | 0.000799s | 0.000814s | 0.000836s | byte equality observed |
| mpl_tuple.test | 10 | 0.000805s | 0.000792s | 0.000828s | byte equality observed |
| mpl_version.test | 10 | 0.000797s | 0.000794s | 0.000803s | byte equality observed |
| set_version.test | 10 | 0.000809s | 0.000789s | 0.000814s | byte equality observed |
| tuple_apply.test | 10 | 0.000805s | 0.000797s | 0.000809s | byte equality observed |
| tuple_for_each.test | 10 | 0.000807s | 0.000793s | 0.000814s | byte equality observed |
| tuple_transform.test | 10 | 0.000815s | 0.000814s | 0.000805s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000802s | 0.000802s | 0.000802s | byte equality observed |
| tuple_version.test | 10 | 0.000815s | 0.000783s | 0.000792s | byte equality observed |
| utility_version.test | 10 | 0.000812s | 0.000797s | 0.000825s | byte equality observed |
| version.test | 10 | 0.000814s | 0.000794s | 0.000779s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
