# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.030503 | 0.059958 | 0.091166 | — | — | — |
| complex_h.test | COMPILE | 0.125066 | 0.258156 | 0.330827 | — | — | — |
| mp_size.test | RUN | 0.146834 | 0.840888 | 0.488650 | 0.001497 | 0.001264 | 0.001186 |
| mp_size_2.test | RUN | 0.012555 | 0.029474 | 0.040852 | 0.000587 | 0.000510 | 0.001171 |
| mp_empty.test | RUN | 0.139498 | 0.516851 | 0.459116 | 0.001316 | 0.001236 | 0.001272 |
| mp_empty_2.test | RUN | 0.013094 | 0.030492 | 0.044229 | 0.000478 | 0.000537 | 0.001130 |
| mp_assign.test | RUN | 0.162233 | 1.120215 | 0.596568 | 0.001232 | 0.001222 | 0.001223 |
| mp_assign_2.test | RUN | 0.012728 | 0.030352 | 0.044580 | 0.000501 | 0.000513 | 0.001048 |
| mp_clear.test | RUN | 0.141712 | 0.476563 | 0.433056 | 0.001280 | 0.001322 | 0.001174 |
| mp_clear_2.test | RUN | 0.012858 | 0.029484 | 0.044862 | 0.000500 | 0.000501 | 0.001129 |
| mp_front.test | RUN | 0.151652 | 0.769546 | 0.522104 | 0.001175 | 0.001375 | 0.001091 |
| mp_front_2.test | RUN | 0.012937 | 0.030051 | 0.043893 | 0.000528 | 0.000529 | 0.001197 |
| mp_pop_front.test | RUN | 0.149593 | 0.803987 | 0.528867 | 0.001220 | 0.001270 | 0.001139 |
| mp_pop_front_2.test | RUN | 0.012785 | 0.030091 | 0.044447 | 0.000433 | 0.000506 | 0.001297 |
| mp_second.test | RUN | 0.150361 | 0.504417 | 0.491217 | 0.001200 | 0.001395 | 0.001111 |
| mp_second_2.test | RUN | 0.013115 | 0.030292 | 0.044606 | 0.000531 | 0.000515 | 0.001290 |
| mp_third.test | RUN | 0.141587 | 0.467245 | 0.451968 | 0.001291 | 0.001182 | 0.001191 |
| mp_third_2.test | RUN | 0.012690 | 0.028738 | 0.041063 | 0.000587 | 0.000441 | 0.001164 |
| mp_push_front.test | RUN | 0.182468 | 1.725105 | 0.841773 | 0.001374 | 0.001416 | 0.001165 |
| mp_push_front_2.test | RUN | 0.013091 | 0.028921 | 0.043422 | 0.000505 | 0.000496 | 0.001233 |
| mp_push_back.test | RUN | 0.183210 | 1.731618 | 0.850764 | 0.001189 | 0.001300 | 0.001098 |
| mp_push_back_2.test | RUN | 0.012355 | 0.030726 | 0.044348 | 0.000490 | 0.000477 | 0.001152 |
| mp_rename.test | RUN | 0.178376 | 1.577935 | 0.732409 | 0.001420 | 0.001283 | 0.001226 |
| mp_rename_2.test | RUN | 0.012965 | 0.030580 | 0.044614 | 0.000506 | 0.000507 | 0.001198 |
| mp_append.test | RUN | 0.188552 | 1.808890 | 0.800617 | 0.001455 | 0.001358 | 0.001202 |
| mp_append_2.test | RUN | 0.444594 | 4.046492 | 1.092699 | 0.001223 | 0.001202 | 0.001180 |
| mp_append_3.test | RUN | 0.012761 | 0.030454 | 0.044953 | 0.000617 | 0.000543 | 0.001246 |
| mp_append_sf.test | RUN | 0.140253 | 0.425826 | 0.427926 | 0.001262 | 0.001159 | 0.001277 |
| mp_replace_front.test | RUN | 0.165292 | 1.264420 | 0.645795 | 0.001074 | 0.001339 | 0.001175 |
| mp_replace_front_2.test | RUN | 0.012888 | 0.030052 | 0.045791 | 0.000503 | 0.000460 | 0.001161 |
| mp_replace_second.test | RUN | 0.165794 | 0.812242 | 0.595991 | 0.001275 | 0.001142 | 0.001212 |
| mp_replace_second_2.test | RUN | 0.013601 | 0.030630 | 0.046430 | 0.000514 | 0.000551 | 0.001208 |
| mp_replace_third.test | RUN | 0.155524 | 0.672300 | 0.535455 | 0.001405 | 0.001335 | 0.001313 |
| mp_replace_third_2.test | RUN | 0.012262 | 0.029820 | 0.043570 | 0.000476 | 0.000487 | 0.001066 |
| mp_apply_q.test | RUN | 0.172915 | 1.562567 | 0.716467 | 0.001133 | 0.001237 | 0.001339 |
| mp_apply_q_sf.test | RUN | 0.141536 | 0.433300 | 0.432987 | 0.001288 | 0.001219 | 0.001297 |
| mp_is_list.test | RUN | 0.143133 | 0.513751 | 0.456395 | 0.001330 | 0.001158 | 0.001130 |
| mp_list_c.test | RUN | 0.151078 | 0.641903 | 0.489565 | 0.000984 | 0.001345 | 0.001378 |
| mp_transform_front.test | RUN | 0.166244 | 1.282765 | 0.632483 | 0.001233 | 0.001280 | 0.001209 |
| mp_transform_front_2.test | RUN | 0.013598 | 0.030493 | 0.044739 | 0.000455 | 0.000519 | 0.001328 |
| mp_transform_second.test | RUN | 0.152551 | 1.093564 | 0.589838 | 0.001350 | 0.001289 | 0.001185 |
| mp_transform_second_2.test | RUN | 0.012490 | 0.030230 | 0.043002 | 0.000586 | 0.000500 | 0.001178 |
| mp_transform_third.test | RUN | 0.145008 | 0.818327 | 0.511542 | 0.001303 | 0.001455 | 0.001284 |
| mp_transform_third_2.test | RUN | 0.013886 | 0.029913 | 0.043979 | 0.000485 | 0.000487 | 0.001060 |
| mp_list_v.test | RUN | 0.013377 | 0.030014 | 0.044703 | 0.000503 | 0.000502 | 0.001177 |
| mp_rename_v.test | RUN | 0.012365 | 0.029917 | 0.040786 | 0.000524 | 0.000520 | 0.001211 |
| mp_is_value_list.test | RUN | 0.139622 | 0.324105 | 0.426170 | 0.001307 | 0.001347 | 0.001298 |
| mp_transform.test | RUN | 0.364419 | 2.702011 | 1.346357 | 0.001262 | 0.001213 | 0.001108 |
| mp_transform_2.test | RUN | 0.135976 | 0.286127 | 0.384620 | 0.001437 | 0.001319 | 0.001210 |
| mp_transform_q.test | RUN | 0.351839 | 2.581646 | 1.302605 | 0.001238 | 0.001237 | 0.001353 |
| mp_transform_q_2.test | RUN | 0.332851 | 0.810165 | 1.659119 | 0.001429 | 0.001178 | 0.001132 |
| mp_transform_sf.test | RUN | 0.147435 | 0.450931 | 0.460799 | 0.001430 | 0.001168 | 0.001114 |
| mp_transform_if.test | RUN | 0.174931 | 1.283027 | 0.710318 | 0.001396 | 0.001295 | 0.001270 |
| mp_transform_if_q.test | RUN | 0.176845 | 1.285839 | 0.710033 | 0.001222 | 0.001248 | 0.001229 |
| mp_filter.test | RUN | 0.159595 | 0.752136 | 0.534354 | 0.001379 | 0.001385 | 0.001233 |
| mp_fill.test | RUN | 0.150808 | 0.567987 | 0.501122 | 0.001315 | 0.001304 | 0.001243 |
| mp_fill_2.test | RUN | 0.023256 | 0.047704 | 0.070163 | 0.000490 | 0.000522 | 0.001209 |
| mp_count.test | RUN | 0.304427 | 1.393421 | 0.779438 | 0.000879 | 0.001341 | 0.001226 |
| mp_count_if.test | RUN | 0.312304 | 1.409811 | 0.857690 | 0.001294 | 0.001208 | 0.001224 |
| mp_count_if_q.test | RUN | 0.150298 | 0.906983 | 0.489931 | 0.001222 | 0.001221 | 0.001236 |
| mp_contains.test | RUN | 0.146058 | 0.544183 | 0.452567 | 0.001279 | 0.001324 | 0.001222 |
| mp_starts_with.test | RUN | 0.147336 | 0.536260 | 0.472920 | 0.001350 | 0.001348 | 0.001356 |
| mp_starts_with_sf.test | RUN | 0.142370 | 0.455323 | 0.453683 | 0.001329 | 0.001190 | 0.001169 |
| mp_repeat.test | RUN | 0.201201 | 2.294414 | 0.901560 | 0.001392 | 0.001321 | 0.001268 |
| mp_repeat_2.test | RUN | 0.023204 | 0.048259 | 0.072008 | 0.000615 | 0.000596 | 0.001258 |
| mp_repeat_3.test | RUN | 0.192656 | 0.282251 | 0.446043 | 0.001079 | 0.001284 | 0.001161 |
| mp_product.test | RUN | 0.170168 | 1.378597 | 0.641111 | 0.001209 | 0.001318 | 0.001189 |
| mp_drop.test | RUN | 0.181253 | 1.730061 | 0.750016 | 0.001160 | 0.001331 | 0.001145 |
| mp_drop_2.test | RUN | 0.022425 | 0.047829 | 0.073264 | 0.000536 | 0.000536 | 0.001150 |
| mp_iota.test | RUN | 0.174789 | 1.447955 | 0.659649 | 0.001572 | 0.001367 | 0.001326 |
| mp_iota_2.test | RUN | 0.186946 | 1.748738 | 0.766149 | 0.001125 | 0.001249 | 0.001284 |
| mp_at.test | RUN | 0.153800 | 0.760453 | 0.513566 | 0.001249 | 0.001303 | 0.001253 |
| mp_at_2.test | RUN | 0.022730 | 0.046289 | 0.071012 | 0.000492 | 0.000490 | 0.001158 |
| mp_at_sf.test | RUN | 0.148264 | 0.460323 | 0.444809 | 0.001295 | 0.001218 | 0.001068 |
| mp_take.test | RUN | 0.242972 | 2.263553 | 0.903261 | 0.001386 | 0.001226 | 0.001186 |
| mp_take_2.test | RUN | 0.022812 | 0.047367 | 0.070904 | 0.000563 | 0.000519 | 0.001070 |
| mp_slice.test | RUN | 0.315195 | 2.289587 | 1.182345 | 0.001373 | 0.001385 | 0.001274 |
| mp_slice_2.test | RUN | 0.023077 | 0.046810 | 0.070300 | 0.000580 | 0.000509 | 0.001305 |
| mp_replace.test | RUN | 0.177976 | 1.152250 | 0.724822 | 0.001417 | 0.001168 | 0.001122 |
| mp_replace_if.test | RUN | 0.172634 | 1.010493 | 0.674426 | 0.001050 | 0.001197 | 0.001275 |
| mp_replace_if_q.test | RUN | 0.172804 | 1.027994 | 0.681192 | 0.001112 | 0.001302 | 0.001261 |
| mp_copy_if.test | RUN | 0.159460 | 1.439709 | 0.638819 | 0.001270 | 0.001312 | 0.001360 |
| mp_copy_if_q.test | RUN | 0.170064 | 1.429626 | 0.648384 | 0.001523 | 0.001279 | 0.001204 |
| mp_remove.test | RUN | 0.173413 | 0.966650 | 0.664572 | 0.001103 | 0.001280 | 0.001144 |
| mp_remove_if.test | RUN | 0.179065 | 1.525765 | 0.675798 | 0.001279 | 0.001425 | 0.001274 |
| mp_remove_if_q.test | RUN | 0.178902 | 1.513451 | 0.688439 | 0.001435 | 0.001246 | 0.001155 |
| mp_partition.test | RUN | 0.176354 | 1.439409 | 0.740910 | 0.001209 | 0.001252 | 0.001154 |
| mp_partition_q.test | RUN | 0.176644 | 1.437179 | 0.737819 | 0.001148 | 0.001346 | 0.001307 |
| mp_sort.test | RUN | 0.166702 | 1.021288 | 0.641220 | 0.001233 | 0.001337 | 0.001196 |
| mp_sort_q.test | RUN | 0.167271 | 1.021867 | 0.639073 | 0.001490 | 0.001293 | 0.001146 |
| mp_find.test | RUN | 0.161821 | 1.105824 | 0.546710 | 0.001392 | 0.001247 | 0.001275 |
| mp_find_if.test | RUN | 0.158207 | 1.001493 | 0.518369 | 0.001325 | 0.001342 | 0.001208 |
| mp_find_if_q.test | RUN | 0.170168 | 1.131753 | 0.640536 | 0.001218 | 0.001420 | 0.001106 |
| mp_reverse.test | RUN | 0.356966 | 3.022483 | 1.276062 | 0.001369 | 0.001325 | 0.001175 |
| mp_fold.test | RUN | 0.622256 | 2.378419 | 3.269405 | 0.001239 | 0.001389 | 0.001071 |
| mp_fold_q.test | RUN | 0.162852 | 1.004513 | 0.598792 | 0.001306 | 0.001330 | 0.001337 |
| mp_fold_q_sf.test | RUN | 0.145356 | 0.459957 | 0.457281 | 0.001175 | 0.001167 | 0.001247 |
| mp_reverse_fold.test | RUN | 0.310606 | 2.248288 | 0.900677 | 0.001226 | 0.001181 | 0.001209 |
| mp_reverse_fold_q.test | RUN | 0.167498 | 1.240562 | 0.659259 | 0.001348 | 0.001372 | 0.001081 |
| mp_unique.test | RUN | 0.166931 | 1.103523 | 0.639431 | 0.001231 | 0.001237 | 0.001157 |
| mp_unique_if.test | RUN | 0.333544 | 2.362117 | 1.029106 | 0.001370 | 0.001387 | 0.001337 |
| mp_unique_if_q.test | RUN | 0.284673 | 2.321855 | 0.811441 | 0.001191 | 0.001401 | 0.001301 |
| mp_all_of.test | RUN | 0.432318 | 1.241822 | 1.063083 | 0.001388 | 0.001338 | 0.001212 |
| mp_all_of_q.test | RUN | 0.143681 | 0.524827 | 0.467373 | 0.001270 | 0.001346 | 0.001284 |
| mp_any_of.test | RUN | 0.434827 | 1.300999 | 1.063637 | 0.001251 | 0.001243 | 0.001349 |
| mp_any_of_q.test | RUN | 0.146934 | 0.517497 | 0.460389 | 0.001438 | 0.001272 | 0.001388 |
| mp_none_of.test | RUN | 0.433254 | 1.289643 | 1.054512 | 0.001391 | 0.001307 | 0.001291 |
| mp_none_of_q.test | RUN | 0.143181 | 0.516886 | 0.453048 | 0.001416 | 0.001138 | 0.001214 |
| mp_replace_at.test | RUN | 0.175921 | 1.127556 | 0.720889 | 0.001302 | 0.001304 | 0.001381 |
| mp_replace_at_c.test | RUN | 0.180021 | 1.123200 | 0.725295 | 0.001276 | 0.001325 | 0.001230 |
| mp_for_each.test | RUN | 0.173033 | 0.718600 | 0.728633 | 0.001263 | 0.001426 | 0.001213 |
| mp_insert.test | RUN | 0.294365 | 2.289869 | 1.065928 | 0.001276 | 0.001259 | 0.001222 |
| mp_insert_2.test | RUN | 0.023113 | 0.046135 | 0.067916 | 0.000608 | 0.000495 | 0.001103 |
| mp_erase.test | RUN | 0.315515 | 2.402772 | 1.211832 | 0.001380 | 0.001256 | 0.001280 |
| mp_erase_2.test | RUN | 0.022514 | 0.047003 | 0.071010 | 0.000628 | 0.000529 | 0.001097 |
| mp_with_index.test | RUN | 0.431912 | 4.882019 | 2.695405 | 0.002332 | 0.001588 | 0.001453 |
| mp_with_index_cx.test | RUN | 0.002846 | 0.014413 | 0.021610 | 0.000601 | 0.000534 | 0.001128 |
| mp_from_sequence.test | RUN | 0.176012 | 1.271476 | 0.695992 | 0.001328 | 0.001201 | 0.001061 |
| mp_from_sequence_2.test | RUN | 0.184426 | 1.497810 | 0.753559 | 0.001293 | 0.001228 | 0.001272 |
| mp_from_sequence_3.test | RUN | 0.156507 | 0.662154 | 0.514654 | 0.001321 | 0.001300 | 0.001051 |
| mp_min_element.test | RUN | 0.154776 | 0.586540 | 0.496700 | 0.001205 | 0.001180 | 0.001227 |
| mp_min_element_2.test | RUN | 0.022797 | 0.047887 | 0.072164 | 0.000502 | 0.000496 | 0.001291 |
| mp_min_element_q.test | RUN | 0.151868 | 0.593158 | 0.487226 | 0.001214 | 0.001286 | 0.001178 |
| mp_min_element_q_2.test | RUN | 0.022986 | 0.046241 | 0.071138 | 0.000565 | 0.000487 | 0.001419 |
| mp_max_element.test | RUN | 0.152399 | 0.585233 | 0.485660 | 0.001373 | 0.001356 | 0.001177 |
| mp_max_element_2.test | RUN | 0.022902 | 0.047114 | 0.072011 | 0.000551 | 0.000653 | 0.001118 |
| mp_max_element_q.test | RUN | 0.151269 | 0.591645 | 0.484324 | 0.001500 | 0.001295 | 0.001335 |
| mp_max_element_q_2.test | RUN | 0.022825 | 0.046778 | 0.069294 | 0.000514 | 0.000558 | 0.001123 |
| mp_nth_element.test | RUN | 0.165976 | 0.844513 | 0.601536 | 0.001157 | 0.001263 | 0.001069 |
| mp_nth_element_q.test | RUN | 0.167573 | 0.829095 | 0.585005 | 0.001188 | 0.001233 | 0.001198 |
| mp_back.test | RUN | 0.165161 | 0.690953 | 0.569142 | 0.001297 | 0.001242 | 0.001072 |
| mp_back_2.test | RUN | 0.023302 | 0.040941 | 0.072091 | 0.000550 | 0.000469 | 0.001185 |
| mp_pop_back.test | RUN | 0.489096 | 4.673495 | 1.231941 | 0.001339 | 0.001232 | 0.001286 |
| mp_pop_back_2.test | RUN | 0.022660 | 0.045278 | 0.072140 | 0.000628 | 0.000532 | 0.001066 |
| mp_flatten.test | RUN | 0.190382 | 1.644225 | 0.826661 | 0.001511 | 0.001205 | 0.001178 |
| mp_rotate_left.test | RUN | 0.189859 | 1.766367 | 0.789306 | 0.001273 | 0.001458 | 0.001201 |
| mp_rotate_right.test | RUN | 0.192392 | 1.769214 | 0.794224 | 0.001312 | 0.001291 | 0.001076 |
| mp_power_set.test | RUN | 0.186590 | 1.678369 | 0.815765 | 0.001348 | 0.001302 | 0.001084 |
| mp_partial_sum.test | RUN | 0.275548 | 2.285294 | 0.927199 | 0.001430 | 0.001297 | 0.001084 |
| mp_iterate.test | RUN | 0.168073 | 0.668672 | 0.631147 | 0.001288 | 0.001293 | 0.001309 |
| mp_pairwise_fold.test | RUN | 0.186330 | 1.560250 | 0.815984 | 0.001320 | 0.001333 | 0.001247 |
| mp_pairwise_fold_q.test | RUN | 0.151833 | 0.445310 | 0.465111 | 0.001445 | 0.001265 | 0.001183 |
| mp_sliding_fold.test | RUN | 0.406554 | 3.007006 | 1.552191 | 0.001357 | 0.001252 | 0.001287 |
| mp_sliding_fold_q.test | RUN | 0.404617 | 2.995845 | 1.549263 | 0.001141 | 0.001104 | 0.001281 |
| mp_intersperse.test | RUN | 0.177109 | 1.109228 | 0.714577 | 0.001376 | 0.001340 | 0.001218 |
| mp_split.test | RUN | 0.279570 | 2.162885 | 0.999562 | 0.001248 | 0.001311 | 0.001210 |
| mp_join.test | RUN | 0.201823 | 1.808185 | 0.894930 | 0.001310 | 0.001416 | 0.001212 |
| integral.test | RUN | 0.154253 | 0.799480 | 0.538882 | 0.001451 | 0.001200 | 0.001198 |
| mp_value.test | RUN | 0.009874 | 0.022482 | 0.036338 | 0.000611 | 0.000554 | 0.001151 |
| mp_identity.test | RUN | 0.147189 | 0.723575 | 0.510481 | 0.001325 | 0.001234 | 0.001179 |
| mp_inherit.test | RUN | 0.142956 | 0.515799 | 0.471735 | 0.001558 | 0.001358 | 0.001218 |
| mp_if.test | RUN | 0.144709 | 0.582583 | 0.459640 | 0.001165 | 0.001203 | 0.001281 |
| mp_if_sf.test | RUN | 0.135723 | 0.436044 | 0.422487 | 0.001684 | 0.001479 | 0.001242 |
| mp_eval_if.test | RUN | 0.146340 | 0.631923 | 0.478908 | 0.001311 | 0.001298 | 0.001069 |
| mp_eval_if_sf.test | RUN | 0.138988 | 0.445449 | 0.432204 | 0.001602 | 0.001406 | 0.001305 |
| mp_valid.test | RUN | 0.139685 | 0.444806 | 0.437775 | 0.001302 | 0.001244 | 0.001191 |
| mp_defer.test | RUN | 0.150393 | 0.767015 | 0.532731 | 0.001620 | 0.001261 | 0.001260 |
| mp_quote.test | RUN | 0.150902 | 0.769574 | 0.546247 | 0.001337 | 0.001403 | 0.001363 |
| mp_invoke_q.test | RUN | 0.162761 | 1.024309 | 0.607719 | 0.001268 | 0.001383 | 0.001181 |
| mp_invoke_q_sf.test | RUN | 0.134997 | 0.448430 | 0.437477 | 0.001210 | 0.001272 | 0.001117 |
| mp_quote_trait.test | RUN | 0.151378 | 0.855647 | 0.521940 | 0.001503 | 0.001344 | 0.001283 |
| mp_cond.test | RUN | 0.144228 | 0.515742 | 0.464089 | 0.001284 | 0.001264 | 0.001136 |
| mp_cond_sf.test | RUN | 0.140539 | 0.451410 | 0.439474 | 0.001517 | 0.001172 | 0.001091 |
| mp_not_fn.test | RUN | 0.139228 | 0.442388 | 0.421159 | 0.001142 | 0.001251 | 0.001090 |
| mp_eval_if_not.test | RUN | 0.146419 | 0.631269 | 0.483039 | 0.001483 | 0.001473 | 0.001346 |
| mp_eval_or.test | RUN | 0.137909 | 0.333568 | 0.451135 | 0.001281 | 0.001209 | 0.001268 |
| mp_compose.test | RUN | 0.155933 | 1.051481 | 0.577231 | 0.001442 | 0.001399 | 0.001192 |
| mp_valid_and_true.test | RUN | 0.140940 | 0.529059 | 0.450764 | 0.001216 | 0.001348 | 0.001214 |
| mp_compose_sf.test | COMPILE | 0.032413 | 0.060774 | 0.103805 | — | — | — |
| integer_sequence.test | RUN | 0.165774 | 1.038713 | 0.662466 | 0.001526 | 0.001152 | 0.001093 |
| tuple_for_each.test | RUN | 0.143951 | 0.373929 | 0.460255 | 0.001311 | 0.001280 | 0.001278 |
| tuple_for_each_cx.test | COMPILE | 0.025623 | 0.054335 | 0.079156 | — | — | — |
| tuple_apply.test | RUN | 0.145014 | 0.371381 | 0.467571 | 0.001334 | 0.001172 | 0.001131 |
| tuple_apply_cx.test | COMPILE | 0.038469 | 0.069191 | 0.109149 | — | — | — |
| construct_from_tuple.test | RUN | 0.143915 | 0.394383 | 0.472961 | 0.001361 | 0.001207 | 0.001195 |
| construct_from_tuple_cx.test | COMPILE | 0.040766 | 0.075784 | 0.102370 | — | — | — |
| tuple_transform.test | RUN | 0.231314 | 0.820507 | 0.923267 | 0.001610 | 0.001245 | 0.001153 |
| tuple_transform_2.test | RUN | 0.198818 | 0.590042 | 0.821988 | 0.001319 | 0.001195 | 0.001324 |
| tuple_transform_cx.test | COMPILE | 0.034741 | 0.072952 | 0.107421 | — | — | — |
| mp_set_contains.test | RUN | 0.146203 | 0.536644 | 0.471906 | 0.001300 | 0.001195 | 0.001352 |
| mp_set_push_back.test | RUN | 0.190341 | 1.690977 | 0.813591 | 0.001456 | 0.001246 | 0.001192 |
| mp_set_push_front.test | RUN | 0.266192 | 2.047196 | 0.927743 | 0.001502 | 0.001451 | 0.001138 |
| mp_is_set.test | RUN | 0.146052 | 0.539254 | 0.476213 | 0.001315 | 0.001480 | 0.001254 |
| mp_set_union.test | RUN | 0.180993 | 1.434555 | 0.772207 | 0.001208 | 0.001374 | 0.001243 |
| mp_set_union_sf.test | RUN | 0.143381 | 0.430039 | 0.441789 | 0.001445 | 0.001315 | 0.001167 |
| mp_set_difference.test | RUN | 0.170662 | 1.125226 | 0.652903 | 0.001385 | 0.001283 | 0.001241 |
| mp_set_difference_sf.test | RUN | 0.141182 | 0.435803 | 0.429633 | 0.001410 | 0.001254 | 0.001218 |
| mp_set_intersection.test | RUN | 0.164225 | 1.117120 | 0.644651 | 0.001232 | 0.001273 | 0.001192 |
| mp_set_intersection_sf.test | RUN | 0.143320 | 0.431418 | 0.430198 | 0.001345 | 0.001192 | 0.001218 |
| mp_all.test | RUN | 0.145758 | 0.536315 | 0.471537 | 0.001304 | 0.001394 | 0.001378 |
| mp_all_2.test | RUN | 0.441267 | 1.151560 | 1.054142 | 0.001269 | 0.001109 | 0.001273 |
| mp_and.test | RUN | 0.142218 | 0.537014 | 0.463373 | 0.001291 | 0.001433 | 0.001157 |
| mp_any.test | RUN | 0.147554 | 0.538313 | 0.444529 | 0.001346 | 0.001309 | 0.001178 |
| mp_any_2.test | RUN | 0.434415 | 1.135176 | 1.058260 | 0.001501 | 0.001262 | 0.001361 |
| mp_or.test | RUN | 0.146260 | 0.534832 | 0.454174 | 0.001341 | 0.001312 | 0.001256 |
| mp_same.test | RUN | 0.286228 | 0.902301 | 0.735023 | 0.001340 | 0.001215 | 0.001399 |
| mp_plus.test | RUN | 0.151631 | 0.642551 | 0.509913 | 0.001319 | 0.001119 | 0.001153 |
| mp_less.test | RUN | 0.141758 | 0.533000 | 0.456616 | 0.001308 | 0.001056 | 0.001119 |
| mp_min.test | RUN | 0.139329 | 0.481117 | 0.449446 | 0.001371 | 0.001418 | 0.001157 |
| mp_max.test | RUN | 0.144904 | 0.545853 | 0.471896 | 0.001265 | 0.001137 | 0.001066 |
| mp_similar.test | RUN | 0.142724 | 0.534774 | 0.462776 | 0.001194 | 0.001234 | 0.001140 |
| mp_map_find.test | RUN | 0.166378 | 0.986863 | 0.624916 | 0.001364 | 0.001279 | 0.001179 |
| mp_map_find_2.test | RUN | 0.156261 | 0.374369 | 0.526358 | 0.001227 | 0.000992 | 0.001152 |
| mp_map_find_3.test | RUN | 0.155636 | 0.365588 | 0.527192 | 0.001263 | 0.001214 | 0.000949 |
| mp_map_find_4.test | RUN | 0.146677 | 0.345821 | 0.481351 | 0.001285 | 0.001281 | 0.001007 |
| mp_map_contains.test | RUN | 0.149819 | 0.541510 | 0.478897 | 0.001387 | 0.001391 | 0.001193 |
| mp_map_insert.test | RUN | 0.193152 | 1.909464 | 0.884915 | 0.001322 | 0.001325 | 0.001127 |
| mp_map_replace.test | RUN | 0.285295 | 2.168444 | 1.013737 | 0.001351 | 0.001300 | 0.001153 |
| mp_map_erase.test | RUN | 0.188694 | 1.593297 | 0.837200 | 0.001472 | 0.001443 | 0.001041 |
| mp_map_update.test | RUN | 0.167784 | 1.036910 | 0.648915 | 0.001050 | 0.001432 | 0.001049 |
| mp_map_update_q.test | RUN | 0.162728 | 1.041581 | 0.649618 | 0.001363 | 0.001343 | 0.001087 |
| mp_map_keys.test | RUN | 0.165416 | 0.922272 | 0.626271 | 0.001313 | 0.001456 | 0.001366 |
| mp_is_map.test | RUN | 0.144735 | 0.550717 | 0.502362 | 0.001206 | 0.001317 | 0.001059 |
| mp_bind.test | RUN | 0.183326 | 1.691800 | 0.765178 | 0.001237 | 0.001285 | 0.001172 |
| mp_bind_q.test | RUN | 0.165636 | 1.045730 | 0.614305 | 0.001214 | 0.001555 | 0.001147 |
| mp_bind_front.test | RUN | 0.162154 | 1.140060 | 0.583877 | 0.001312 | 0.001214 | 0.001213 |
| mp_bind_back.test | RUN | 0.163898 | 1.129484 | 0.600568 | 0.001244 | 0.001195 | 0.001039 |
| mp_lambda.test | RUN | 0.407006 | 3.395746 | 1.575898 | 0.001500 | 0.000927 | 0.000959 |
| mpl.test | RUN | 0.336234 | 0.864852 | 1.253839 | 0.001317 | 0.001244 | 0.001116 |
| mpl_list.test | RUN | 0.184731 | 0.658643 | 0.565992 | 0.001329 | 0.001161 | 0.001198 |
| mpl_tuple.test | RUN | 0.183450 | 0.650595 | 0.571531 | 0.001484 | 0.001073 | 0.001160 |
| version.test | RUN | 0.093169 | 0.234828 | 0.293710 | 0.001375 | 0.001288 | 0.001144 |
| mp11_version.test | RUN | 0.115135 | 0.264329 | 0.341653 | 0.001268 | 0.001236 | 0.001005 |
| list_version.test | RUN | 0.093520 | 0.239589 | 0.299981 | 0.000864 | 0.001257 | 0.001137 |
| algorithm_version.test | RUN | 0.110159 | 0.254190 | 0.318532 | 0.001310 | 0.001373 | 0.001314 |
| integral_version.test | RUN | 0.092885 | 0.231397 | 0.284730 | 0.001330 | 0.001315 | 0.001139 |
| utility_version.test | RUN | 0.093401 | 0.234148 | 0.287735 | 0.001195 | 0.001177 | 0.001142 |
| function_version.test | RUN | 0.095697 | 0.238264 | 0.300776 | 0.001142 | 0.001207 | 0.001154 |
| map_version.test | RUN | 0.107986 | 0.254529 | 0.318670 | 0.001377 | 0.001271 | 0.001035 |
| set_version.test | RUN | 0.097540 | 0.240933 | 0.297365 | 0.001308 | 0.001294 | 0.001183 |
| bind_version.test | RUN | 0.107939 | 0.250312 | 0.321526 | 0.001165 | 0.000916 | 0.001053 |
| integer_sequence_version.test | RUN | 0.090556 | 0.225197 | 0.218747 | 0.001128 | 0.001180 | 0.000846 |
| tuple_version.test | RUN | 0.104566 | 0.253085 | 0.312460 | 0.000956 | 0.001256 | 0.000793 |
| mpl_version.test | RUN | 0.084253 | 0.185481 | 0.313992 | 0.000968 | 0.000958 | 0.000772 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.996×, 1.005× | 1.000× |
| clang | 1.093× | 1.095×, 1.092× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000731s | 0.000703s | 0.000720s | byte equality observed |
| bind_version.test | 10 | 0.000732s | 0.000706s | 0.000719s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000740s | 0.000725s | 0.000725s | byte equality observed |
| function_version.test | 10 | 0.000730s | 0.000720s | 0.000729s | byte equality observed |
| integer_sequence.test | 10 | 0.000726s | 0.000720s | 0.000728s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000728s | 0.000697s | 0.000706s | byte equality observed |
| integral.test | 10 | 0.000734s | 0.000698s | 0.000727s | byte equality observed |
| integral_version.test | 10 | 0.000736s | 0.000700s | 0.000725s | byte equality observed |
| list_version.test | 10 | 0.000733s | 0.000704s | 0.000725s | byte equality observed |
| map_version.test | 10 | 0.000723s | 0.000715s | 0.000737s | byte equality observed |
| mp11_version.test | 10 | 0.000719s | 0.000713s | 0.000786s | byte equality observed |
| mp_all.test | 10 | 0.000714s | 0.000728s | 0.000816s | byte equality observed |
| mp_all_2.test | 10 | 0.000715s | 0.000721s | 0.000825s | byte equality observed |
| mp_all_of.test | 10 | 0.000709s | 0.000721s | 0.000787s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000723s | 0.000727s | 0.000809s | byte equality observed |
| mp_and.test | 10 | 0.000729s | 0.000723s | 0.000790s | byte equality observed |
| mp_any.test | 10 | 0.000701s | 0.000724s | 0.000796s | byte equality observed |
| mp_any_2.test | 10 | 0.000717s | 0.000708s | 0.000778s | byte equality observed |
| mp_any_of.test | 10 | 0.000715s | 0.000699s | 0.000794s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000721s | 0.000707s | 0.000783s | byte equality observed |
| mp_append.test | 10 | 0.000717s | 0.000710s | 0.000792s | byte equality observed |
| mp_append_2.test | 10 | 0.000743s | 0.000725s | 0.000768s | byte equality observed |
| mp_append_3.test | 10 | 0.000349s | 0.000329s | 0.000783s | byte equality observed |
| mp_append_sf.test | 10 | 0.000735s | 0.000738s | 0.000792s | byte equality observed |
| mp_apply_q.test | 10 | 0.000734s | 0.000731s | 0.000805s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000726s | 0.000729s | 0.000785s | byte equality observed |
| mp_assign.test | 10 | 0.000727s | 0.000705s | 0.000800s | byte equality observed |
| mp_assign_2.test | 10 | 0.000351s | 0.000347s | 0.000778s | byte equality observed |
| mp_at.test | 10 | 0.000772s | 0.000738s | 0.000777s | byte equality observed |
| mp_at_2.test | 10 | 0.000365s | 0.000342s | 0.000761s | byte equality observed |
| mp_at_sf.test | 10 | 0.000808s | 0.000738s | 0.000767s | byte equality observed |
| mp_back.test | 10 | 0.000811s | 0.000733s | 0.000779s | byte equality observed |
| mp_back_2.test | 10 | 0.000362s | 0.000344s | 0.000771s | byte equality observed |
| mp_bind.test | 10 | 0.000785s | 0.000776s | 0.000791s | byte equality observed |
| mp_bind_back.test | 10 | 0.000775s | 0.000825s | 0.000819s | byte equality observed |
| mp_bind_front.test | 10 | 0.000786s | 0.000788s | 0.000814s | byte equality observed |
| mp_bind_q.test | 10 | 0.000801s | 0.000771s | 0.000785s | byte equality observed |
| mp_clear.test | 10 | 0.000787s | 0.000779s | 0.000764s | byte equality observed |
| mp_clear_2.test | 10 | 0.000363s | 0.000362s | 0.000793s | byte equality observed |
| mp_compose.test | 10 | 0.000803s | 0.000787s | 0.000763s | byte equality observed |
| mp_cond.test | 10 | 0.000781s | 0.000816s | 0.000771s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000807s | 0.000770s | 0.000795s | byte equality observed |
| mp_contains.test | 10 | 0.000792s | 0.000804s | 0.000775s | byte equality observed |
| mp_copy_if.test | 10 | 0.000809s | 0.000771s | 0.000800s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000810s | 0.000780s | 0.000787s | byte equality observed |
| mp_count.test | 10 | 0.000781s | 0.000772s | 0.000796s | byte equality observed |
| mp_count_if.test | 10 | 0.000820s | 0.000787s | 0.000766s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000787s | 0.000791s | 0.000828s | byte equality observed |
| mp_defer.test | 10 | 0.000796s | 0.000802s | 0.000784s | byte equality observed |
| mp_drop.test | 10 | 0.000783s | 0.000780s | 0.000778s | byte equality observed |
| mp_drop_2.test | 10 | 0.000362s | 0.000358s | 0.000774s | byte equality observed |
| mp_empty.test | 10 | 0.000776s | 0.000777s | 0.000768s | byte equality observed |
| mp_empty_2.test | 10 | 0.000355s | 0.000358s | 0.000741s | byte equality observed |
| mp_erase.test | 10 | 0.000795s | 0.000789s | 0.000779s | byte equality observed |
| mp_erase_2.test | 10 | 0.000364s | 0.000363s | 0.000741s | byte equality observed |
| mp_eval_if.test | 10 | 0.000778s | 0.000793s | 0.000786s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000774s | 0.000801s | 0.000799s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000770s | 0.000778s | 0.000775s | byte equality observed |
| mp_eval_or.test | 10 | 0.000773s | 0.000816s | 0.000773s | byte equality observed |
| mp_fill.test | 10 | 0.000788s | 0.000792s | 0.000763s | byte equality observed |
| mp_fill_2.test | 10 | 0.000357s | 0.000365s | 0.000754s | byte equality observed |
| mp_filter.test | 10 | 0.000787s | 0.000795s | 0.000778s | byte equality observed |
| mp_find.test | 10 | 0.000803s | 0.000798s | 0.000770s | byte equality observed |
| mp_find_if.test | 10 | 0.000800s | 0.000778s | 0.000770s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000805s | 0.000785s | 0.000792s | byte equality observed |
| mp_flatten.test | 10 | 0.000792s | 0.000792s | 0.000799s | byte equality observed |
| mp_fold.test | 10 | 0.000843s | 0.000797s | 0.000776s | byte equality observed |
| mp_fold_q.test | 10 | 0.000815s | 0.000774s | 0.000767s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000810s | 0.000766s | 0.000812s | byte equality observed |
| mp_for_each.test | 10 | 0.000788s | 0.000752s | 0.000795s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000794s | 0.000794s | 0.000804s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000779s | 0.000820s | 0.000783s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000783s | 0.000809s | 0.000796s | byte equality observed |
| mp_front.test | 10 | 0.000769s | 0.000798s | 0.000761s | byte equality observed |
| mp_front_2.test | 10 | 0.000374s | 0.000360s | 0.000777s | byte equality observed |
| mp_identity.test | 10 | 0.000802s | 0.000784s | 0.000782s | byte equality observed |
| mp_if.test | 10 | 0.000761s | 0.000818s | 0.000804s | byte equality observed |
| mp_if_sf.test | 10 | 0.000783s | 0.000789s | 0.000796s | byte equality observed |
| mp_inherit.test | 10 | 0.000788s | 0.000786s | 0.000791s | byte equality observed |
| mp_insert.test | 10 | 0.000787s | 0.000812s | 0.000798s | byte equality observed |
| mp_insert_2.test | 10 | 0.000359s | 0.000369s | 0.000762s | byte equality observed |
| mp_intersperse.test | 10 | 0.000795s | 0.000796s | 0.000785s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000768s | 0.000789s | 0.000782s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000807s | 0.000803s | 0.000791s | byte equality observed |
| mp_iota.test | 10 | 0.000806s | 0.000777s | 0.000768s | byte equality observed |
| mp_iota_2.test | 10 | 0.000781s | 0.000803s | 0.000787s | byte equality observed |
| mp_is_list.test | 10 | 0.000793s | 0.000787s | 0.000810s | byte equality observed |
| mp_is_map.test | 10 | 0.000784s | 0.000800s | 0.000778s | byte equality observed |
| mp_is_set.test | 10 | 0.000772s | 0.000817s | 0.000788s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000795s | 0.000802s | 0.000797s | byte equality observed |
| mp_iterate.test | 10 | 0.000796s | 0.000830s | 0.000795s | byte equality observed |
| mp_join.test | 10 | 0.000781s | 0.000807s | 0.000794s | byte equality observed |
| mp_lambda.test | 10 | 0.000809s | 0.000815s | 0.000790s | byte equality observed |
| mp_less.test | 10 | 0.000782s | 0.000789s | 0.000791s | byte equality observed |
| mp_list_c.test | 10 | 0.000785s | 0.000781s | 0.000786s | byte equality observed |
| mp_list_v.test | 10 | 0.000363s | 0.000362s | 0.000749s | byte equality observed |
| mp_map_contains.test | 10 | 0.000765s | 0.000784s | 0.000764s | byte equality observed |
| mp_map_erase.test | 10 | 0.000789s | 0.000789s | 0.000783s | byte equality observed |
| mp_map_find.test | 10 | 0.000775s | 0.000766s | 0.000797s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000781s | 0.000775s | 0.000815s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000806s | 0.000799s | 0.000805s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000790s | 0.000779s | 0.000813s | byte equality observed |
| mp_map_insert.test | 10 | 0.000783s | 0.000830s | 0.000797s | byte equality observed |
| mp_map_keys.test | 10 | 0.000790s | 0.000816s | 0.000811s | byte equality observed |
| mp_map_replace.test | 10 | 0.000811s | 0.000793s | 0.000771s | byte equality observed |
| mp_map_update.test | 10 | 0.000793s | 0.000794s | 0.000794s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000777s | 0.000786s | 0.000800s | byte equality observed |
| mp_max.test | 10 | 0.000796s | 0.000785s | 0.000784s | byte equality observed |
| mp_max_element.test | 10 | 0.000780s | 0.000802s | 0.000768s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000359s | 0.000361s | 0.000766s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000772s | 0.000796s | 0.000785s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000365s | 0.000361s | 0.000794s | byte equality observed |
| mp_min.test | 10 | 0.000791s | 0.000776s | 0.000781s | byte equality observed |
| mp_min_element.test | 10 | 0.000785s | 0.000783s | 0.000802s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000360s | 0.000362s | 0.000777s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000778s | 0.000783s | 0.000767s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000357s | 0.000356s | 0.000780s | byte equality observed |
| mp_none_of.test | 10 | 0.000820s | 0.000788s | 0.000789s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000807s | 0.000798s | 0.000794s | byte equality observed |
| mp_not_fn.test | 10 | 0.000771s | 0.000822s | 0.000830s | byte equality observed |
| mp_nth_element.test | 10 | 0.000785s | 0.000825s | 0.000820s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000777s | 0.000809s | 0.000790s | byte equality observed |
| mp_or.test | 10 | 0.000785s | 0.000778s | 0.000798s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000785s | 0.000799s | 0.000808s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000795s | 0.000768s | 0.000797s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000794s | 0.000806s | 0.000812s | byte equality observed |
| mp_partition.test | 10 | 0.000777s | 0.000823s | 0.000819s | byte equality observed |
| mp_partition_q.test | 10 | 0.000797s | 0.000818s | 0.000814s | byte equality observed |
| mp_plus.test | 10 | 0.000788s | 0.000791s | 0.000798s | byte equality observed |
| mp_pop_back.test | 10 | 0.000813s | 0.000794s | 0.000798s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000367s | 0.000360s | 0.000793s | byte equality observed |
| mp_pop_front.test | 10 | 0.000791s | 0.000791s | 0.000760s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000361s | 0.000359s | 0.000778s | byte equality observed |
| mp_power_set.test | 10 | 0.000775s | 0.000815s | 0.000760s | byte equality observed |
| mp_product.test | 10 | 0.000783s | 0.000810s | 0.000760s | byte equality observed |
| mp_push_back.test | 10 | 0.000792s | 0.000789s | 0.000769s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000359s | 0.000363s | 0.000770s | byte equality observed |
| mp_push_front.test | 10 | 0.000793s | 0.000780s | 0.000762s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000360s | 0.000359s | 0.000765s | byte equality observed |
| mp_quote.test | 10 | 0.000773s | 0.000805s | 0.000806s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000791s | 0.000794s | 0.000792s | byte equality observed |
| mp_remove.test | 10 | 0.000814s | 0.000797s | 0.000815s | byte equality observed |
| mp_remove_if.test | 10 | 0.000807s | 0.000793s | 0.000802s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000811s | 0.000790s | 0.000801s | byte equality observed |
| mp_rename.test | 10 | 0.000788s | 0.000792s | 0.000810s | byte equality observed |
| mp_rename_2.test | 10 | 0.000368s | 0.000363s | 0.000767s | byte equality observed |
| mp_rename_v.test | 10 | 0.000364s | 0.000356s | 0.000751s | byte equality observed |
| mp_repeat.test | 10 | 0.000770s | 0.000799s | 0.000770s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000362s | 0.000361s | 0.000762s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000784s | 0.000796s | 0.000790s | byte equality observed |
| mp_replace.test | 10 | 0.000807s | 0.000786s | 0.000762s | byte equality observed |
| mp_replace_at.test | 10 | 0.000826s | 0.000804s | 0.000795s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000814s | 0.000805s | 0.000775s | byte equality observed |
| mp_replace_front.test | 10 | 0.000783s | 0.000776s | 0.000785s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000365s | 0.000363s | 0.000808s | byte equality observed |
| mp_replace_if.test | 10 | 0.000794s | 0.000798s | 0.000776s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000774s | 0.000801s | 0.000786s | byte equality observed |
| mp_replace_second.test | 10 | 0.000780s | 0.000787s | 0.000780s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000356s | 0.000351s | 0.000765s | byte equality observed |
| mp_replace_third.test | 10 | 0.000766s | 0.000780s | 0.000741s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000371s | 0.000353s | 0.000790s | byte equality observed |
| mp_reverse.test | 10 | 0.000818s | 0.000808s | 0.000780s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000821s | 0.000796s | 0.000803s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000798s | 0.000786s | 0.000784s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000789s | 0.000800s | 0.000773s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000814s | 0.000819s | 0.000797s | byte equality observed |
| mp_same.test | 10 | 0.000811s | 0.000822s | 0.000778s | byte equality observed |
| mp_second.test | 10 | 0.000761s | 0.000789s | 0.000787s | byte equality observed |
| mp_second_2.test | 10 | 0.000358s | 0.000363s | 0.000765s | byte equality observed |
| mp_set_contains.test | 10 | 0.000781s | 0.000808s | 0.000781s | byte equality observed |
| mp_set_difference.test | 10 | 0.000768s | 0.000846s | 0.000776s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000807s | 0.000819s | 0.000779s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000808s | 0.000801s | 0.000816s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000822s | 0.000805s | 0.000820s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000811s | 0.000809s | 0.000803s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000808s | 0.000818s | 0.000774s | byte equality observed |
| mp_set_union.test | 10 | 0.000789s | 0.000814s | 0.000805s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000806s | 0.000795s | 0.000806s | byte equality observed |
| mp_similar.test | 10 | 0.000804s | 0.000803s | 0.000786s | byte equality observed |
| mp_size.test | 10 | 0.000779s | 0.000782s | 0.000807s | byte equality observed |
| mp_size_2.test | 10 | 0.000366s | 0.000364s | 0.000782s | byte equality observed |
| mp_slice.test | 10 | 0.000783s | 0.000799s | 0.000759s | byte equality observed |
| mp_slice_2.test | 10 | 0.000364s | 0.000364s | 0.000766s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000819s | 0.000821s | 0.000763s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000827s | 0.000827s | 0.000765s | byte equality observed |
| mp_sort.test | 10 | 0.000789s | 0.000797s | 0.000805s | byte equality observed |
| mp_sort_q.test | 10 | 0.000804s | 0.000788s | 0.000787s | byte equality observed |
| mp_split.test | 10 | 0.000828s | 0.000811s | 0.000803s | byte equality observed |
| mp_starts_with.test | 10 | 0.000789s | 0.000788s | 0.000805s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000797s | 0.000792s | 0.000775s | byte equality observed |
| mp_take.test | 10 | 0.000793s | 0.000795s | 0.000783s | byte equality observed |
| mp_take_2.test | 10 | 0.000366s | 0.000352s | 0.000729s | byte equality observed |
| mp_third.test | 10 | 0.000775s | 0.000781s | 0.000772s | byte equality observed |
| mp_third_2.test | 10 | 0.000360s | 0.000365s | 0.000739s | byte equality observed |
| mp_transform.test | 10 | 0.000791s | 0.000780s | 0.000750s | byte equality observed |
| mp_transform_2.test | 10 | 0.000751s | 0.000766s | 0.000792s | byte equality observed |
| mp_transform_front.test | 10 | 0.000780s | 0.000769s | 0.000762s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000359s | 0.000358s | 0.000786s | byte equality observed |
| mp_transform_if.test | 10 | 0.000776s | 0.000797s | 0.000748s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000780s | 0.000782s | 0.000792s | byte equality observed |
| mp_transform_q.test | 10 | 0.000797s | 0.000777s | 0.000761s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000804s | 0.000793s | 0.000777s | byte equality observed |
| mp_transform_second.test | 10 | 0.000786s | 0.000789s | 0.000777s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000359s | 0.000365s | 0.000755s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000771s | 0.000811s | 0.000759s | byte equality observed |
| mp_transform_third.test | 10 | 0.000788s | 0.000803s | 0.000777s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000365s | 0.000356s | 0.000787s | byte equality observed |
| mp_unique.test | 10 | 0.000772s | 0.000808s | 0.000789s | byte equality observed |
| mp_unique_if.test | 10 | 0.000785s | 0.000818s | 0.000786s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000799s | 0.000819s | 0.000788s | byte equality observed |
| mp_valid.test | 10 | 0.000781s | 0.000808s | 0.000789s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000783s | 0.000788s | 0.000769s | byte equality observed |
| mp_value.test | 10 | 0.000366s | 0.000366s | 0.000774s | byte equality observed |
| mp_with_index.test | 10 | 0.001135s | 0.001038s | 0.001005s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000357s | 0.000360s | 0.000779s | byte equality observed |
| mpl.test | 10 | 0.000800s | 0.000799s | 0.000793s | byte equality observed |
| mpl_list.test | 10 | 0.000781s | 0.000801s | 0.000774s | byte equality observed |
| mpl_tuple.test | 10 | 0.000796s | 0.000772s | 0.000793s | byte equality observed |
| mpl_version.test | 10 | 0.000793s | 0.000813s | 0.000803s | byte equality observed |
| set_version.test | 10 | 0.000782s | 0.000800s | 0.000780s | byte equality observed |
| tuple_apply.test | 10 | 0.000787s | 0.000798s | 0.000758s | byte equality observed |
| tuple_for_each.test | 10 | 0.000809s | 0.000785s | 0.000787s | byte equality observed |
| tuple_transform.test | 10 | 0.000791s | 0.000801s | 0.000784s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000816s | 0.000790s | 0.000809s | byte equality observed |
| tuple_version.test | 10 | 0.000811s | 0.000825s | 0.000796s | byte equality observed |
| utility_version.test | 10 | 0.000805s | 0.000793s | 0.000798s | byte equality observed |
| version.test | 10 | 0.000791s | 0.000793s | 0.000800s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
