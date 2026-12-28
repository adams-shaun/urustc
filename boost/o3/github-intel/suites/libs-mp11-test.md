# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029392 | 0.060575 | 0.093480 | — | — | — |
| complex_h.test | COMPILE | 0.115791 | 0.245768 | 0.352861 | — | — | — |
| mp_size.test | RUN | 0.137888 | 0.863902 | 0.492074 | 0.001263 | 0.001236 | 0.001242 |
| mp_size_2.test | RUN | 0.012270 | 0.029324 | 0.041589 | 0.000495 | 0.000519 | 0.001122 |
| mp_empty.test | RUN | 0.130106 | 0.538808 | 0.453333 | 0.001224 | 0.001402 | 0.001179 |
| mp_empty_2.test | RUN | 0.011320 | 0.030717 | 0.043889 | 0.000487 | 0.000524 | 0.001284 |
| mp_assign.test | RUN | 0.145819 | 1.128784 | 0.609358 | 0.001186 | 0.001471 | 0.001267 |
| mp_assign_2.test | RUN | 0.011977 | 0.030950 | 0.045247 | 0.000472 | 0.000523 | 0.001145 |
| mp_clear.test | RUN | 0.134395 | 0.484411 | 0.460253 | 0.001262 | 0.001312 | 0.001230 |
| mp_clear_2.test | RUN | 0.011844 | 0.030391 | 0.044693 | 0.000467 | 0.000534 | 0.001254 |
| mp_front.test | RUN | 0.140814 | 0.776804 | 0.523001 | 0.001322 | 0.001264 | 0.001182 |
| mp_front_2.test | RUN | 0.012370 | 0.026225 | 0.043224 | 0.000459 | 0.000490 | 0.001182 |
| mp_pop_front.test | RUN | 0.137290 | 0.809203 | 0.513552 | 0.001214 | 0.001273 | 0.001226 |
| mp_pop_front_2.test | RUN | 0.012109 | 0.029847 | 0.044648 | 0.000472 | 0.000561 | 0.001202 |
| mp_second.test | RUN | 0.135649 | 0.505507 | 0.489634 | 0.001253 | 0.001350 | 0.001157 |
| mp_second_2.test | RUN | 0.012420 | 0.030688 | 0.045314 | 0.000429 | 0.000568 | 0.001214 |
| mp_third.test | RUN | 0.132958 | 0.473452 | 0.450499 | 0.001393 | 0.001366 | 0.001399 |
| mp_third_2.test | RUN | 0.011928 | 0.028630 | 0.044481 | 0.000473 | 0.000507 | 0.001145 |
| mp_push_front.test | RUN | 0.183188 | 1.745702 | 0.856029 | 0.000971 | 0.001339 | 0.001156 |
| mp_push_front_2.test | RUN | 0.012559 | 0.030285 | 0.044104 | 0.000409 | 0.000510 | 0.001148 |
| mp_push_back.test | RUN | 0.181092 | 1.728227 | 0.859174 | 0.001237 | 0.001345 | 0.001243 |
| mp_push_back_2.test | RUN | 0.012046 | 0.029754 | 0.044502 | 0.000472 | 0.000510 | 0.001273 |
| mp_rename.test | RUN | 0.161037 | 1.601200 | 0.713156 | 0.001200 | 0.001268 | 0.001144 |
| mp_rename_2.test | RUN | 0.012990 | 0.031172 | 0.043702 | 0.000470 | 0.000527 | 0.001160 |
| mp_append.test | RUN | 0.174777 | 1.826875 | 0.783720 | 0.001191 | 0.001229 | 0.001336 |
| mp_append_2.test | RUN | 0.424985 | 4.070655 | 1.094846 | 0.001234 | 0.001264 | 0.001430 |
| mp_append_3.test | RUN | 0.012314 | 0.030261 | 0.045822 | 0.000508 | 0.000511 | 0.001298 |
| mp_append_sf.test | RUN | 0.125902 | 0.428191 | 0.436835 | 0.001310 | 0.001406 | 0.001168 |
| mp_replace_front.test | RUN | 0.158491 | 1.286116 | 0.625438 | 0.001266 | 0.001375 | 0.001070 |
| mp_replace_front_2.test | RUN | 0.012235 | 0.030759 | 0.043995 | 0.000430 | 0.000543 | 0.001196 |
| mp_replace_second.test | RUN | 0.156093 | 0.813845 | 0.607950 | 0.001056 | 0.001340 | 0.001398 |
| mp_replace_second_2.test | RUN | 0.011874 | 0.031186 | 0.044904 | 0.000480 | 0.000571 | 0.001322 |
| mp_replace_third.test | RUN | 0.143856 | 0.674202 | 0.541126 | 0.001258 | 0.001278 | 0.001247 |
| mp_replace_third_2.test | RUN | 0.012431 | 0.030611 | 0.044029 | 0.000460 | 0.000538 | 0.001358 |
| mp_apply_q.test | RUN | 0.167382 | 1.576626 | 0.719683 | 0.001265 | 0.001314 | 0.001403 |
| mp_apply_q_sf.test | RUN | 0.123413 | 0.445502 | 0.440880 | 0.001254 | 0.001382 | 0.001201 |
| mp_is_list.test | RUN | 0.137330 | 0.531745 | 0.463838 | 0.001172 | 0.001259 | 0.001266 |
| mp_list_c.test | RUN | 0.140727 | 0.642180 | 0.518142 | 0.001237 | 0.001328 | 0.001159 |
| mp_transform_front.test | RUN | 0.151642 | 1.283828 | 0.632272 | 0.001221 | 0.001500 | 0.001250 |
| mp_transform_front_2.test | RUN | 0.010668 | 0.029901 | 0.045966 | 0.000465 | 0.000496 | 0.001229 |
| mp_transform_second.test | RUN | 0.145771 | 1.101595 | 0.574619 | 0.001146 | 0.001273 | 0.001131 |
| mp_transform_second_2.test | RUN | 0.011884 | 0.029962 | 0.043732 | 0.000529 | 0.000549 | 0.001252 |
| mp_transform_third.test | RUN | 0.136779 | 0.839593 | 0.496212 | 0.001256 | 0.001283 | 0.001111 |
| mp_transform_third_2.test | RUN | 0.012533 | 0.029578 | 0.044939 | 0.000498 | 0.000490 | 0.001301 |
| mp_list_v.test | RUN | 0.011229 | 0.029904 | 0.043505 | 0.000426 | 0.000486 | 0.001140 |
| mp_rename_v.test | RUN | 0.012188 | 0.028322 | 0.043758 | 0.000480 | 0.000562 | 0.001113 |
| mp_is_value_list.test | RUN | 0.123515 | 0.327628 | 0.412901 | 0.001220 | 0.001225 | 0.001191 |
| mp_transform.test | RUN | 0.341597 | 2.708780 | 1.346616 | 0.001279 | 0.001357 | 0.001204 |
| mp_transform_2.test | RUN | 0.121235 | 0.291252 | 0.392724 | 0.001093 | 0.001444 | 0.001133 |
| mp_transform_q.test | RUN | 0.342648 | 2.596151 | 1.313805 | 0.001259 | 0.001395 | 0.001411 |
| mp_transform_q_2.test | RUN | 0.321522 | 0.824577 | 1.693061 | 0.001291 | 0.001414 | 0.001280 |
| mp_transform_sf.test | RUN | 0.137772 | 0.455096 | 0.467765 | 0.001232 | 0.001188 | 0.001307 |
| mp_transform_if.test | RUN | 0.169890 | 1.281886 | 0.709917 | 0.001162 | 0.001423 | 0.001348 |
| mp_transform_if_q.test | RUN | 0.167147 | 1.292889 | 0.714554 | 0.001282 | 0.001230 | 0.001209 |
| mp_filter.test | RUN | 0.150411 | 0.768134 | 0.536423 | 0.001199 | 0.001481 | 0.001305 |
| mp_fill.test | RUN | 0.140365 | 0.570570 | 0.507593 | 0.001258 | 0.001323 | 0.001375 |
| mp_fill_2.test | RUN | 0.020838 | 0.045489 | 0.073623 | 0.000466 | 0.000489 | 0.001225 |
| mp_count.test | RUN | 0.286370 | 1.363260 | 0.773838 | 0.001105 | 0.001390 | 0.001392 |
| mp_count_if.test | RUN | 0.300610 | 1.374296 | 0.849000 | 0.000850 | 0.001186 | 0.001364 |
| mp_count_if_q.test | RUN | 0.142453 | 0.917273 | 0.521366 | 0.001318 | 0.001168 | 0.001189 |
| mp_contains.test | RUN | 0.134484 | 0.549336 | 0.491140 | 0.001091 | 0.001304 | 0.001400 |
| mp_starts_with.test | RUN | 0.127917 | 0.529782 | 0.487901 | 0.001297 | 0.001186 | 0.001192 |
| mp_starts_with_sf.test | RUN | 0.135813 | 0.451537 | 0.451909 | 0.001270 | 0.001170 | 0.001178 |
| mp_repeat.test | RUN | 0.190181 | 2.273870 | 0.912404 | 0.001108 | 0.001179 | 0.001243 |
| mp_repeat_2.test | RUN | 0.021191 | 0.047719 | 0.074280 | 0.000517 | 0.000546 | 0.001190 |
| mp_repeat_3.test | RUN | 0.170095 | 0.287269 | 0.460879 | 0.001246 | 0.001191 | 0.001451 |
| mp_product.test | RUN | 0.162354 | 1.388352 | 0.686439 | 0.001046 | 0.001385 | 0.001186 |
| mp_drop.test | RUN | 0.172156 | 1.728390 | 0.776133 | 0.001249 | 0.001341 | 0.001387 |
| mp_drop_2.test | RUN | 0.020763 | 0.046698 | 0.072886 | 0.000487 | 0.000479 | 0.001389 |
| mp_iota.test | RUN | 0.166351 | 1.446117 | 0.668139 | 0.001260 | 0.001398 | 0.001314 |
| mp_iota_2.test | RUN | 0.179892 | 1.733481 | 0.776289 | 0.001042 | 0.001334 | 0.001267 |
| mp_at.test | RUN | 0.146108 | 0.750320 | 0.535729 | 0.001209 | 0.001279 | 0.001333 |
| mp_at_2.test | RUN | 0.020814 | 0.047530 | 0.073048 | 0.000506 | 0.000524 | 0.000962 |
| mp_at_sf.test | RUN | 0.135545 | 0.456756 | 0.464872 | 0.001283 | 0.001435 | 0.001163 |
| mp_take.test | RUN | 0.235006 | 2.265913 | 0.914507 | 0.001247 | 0.001223 | 0.001315 |
| mp_take_2.test | RUN | 0.021100 | 0.047186 | 0.073865 | 0.000471 | 0.000479 | 0.001393 |
| mp_slice.test | RUN | 0.302310 | 2.319703 | 1.194020 | 0.001247 | 0.001213 | 0.001470 |
| mp_slice_2.test | RUN | 0.020733 | 0.047809 | 0.071688 | 0.000558 | 0.000497 | 0.001231 |
| mp_replace.test | RUN | 0.172581 | 1.152981 | 0.739700 | 0.001056 | 0.001322 | 0.001359 |
| mp_replace_if.test | RUN | 0.166404 | 1.012470 | 0.697844 | 0.001320 | 0.001334 | 0.001230 |
| mp_replace_if_q.test | RUN | 0.162713 | 1.014486 | 0.682787 | 0.001313 | 0.001278 | 0.001364 |
| mp_copy_if.test | RUN | 0.167395 | 1.426913 | 0.657649 | 0.001174 | 0.001361 | 0.001365 |
| mp_copy_if_q.test | RUN | 0.169017 | 1.419224 | 0.666142 | 0.001162 | 0.001304 | 0.001331 |
| mp_remove.test | RUN | 0.160796 | 0.968315 | 0.661463 | 0.001197 | 0.001427 | 0.001286 |
| mp_remove_if.test | RUN | 0.171275 | 1.518788 | 0.695071 | 0.001354 | 0.001412 | 0.001253 |
| mp_remove_if_q.test | RUN | 0.172439 | 1.532728 | 0.689866 | 0.001177 | 0.001243 | 0.001436 |
| mp_partition.test | RUN | 0.172035 | 1.422924 | 0.739905 | 0.001150 | 0.001235 | 0.001224 |
| mp_partition_q.test | RUN | 0.171083 | 1.430269 | 0.756095 | 0.001142 | 0.001230 | 0.001458 |
| mp_sort.test | RUN | 0.164390 | 1.011911 | 0.642343 | 0.001165 | 0.001341 | 0.001297 |
| mp_sort_q.test | RUN | 0.163925 | 1.013409 | 0.650611 | 0.001222 | 0.001220 | 0.001465 |
| mp_find.test | RUN | 0.158935 | 1.080731 | 0.568680 | 0.001199 | 0.001138 | 0.001451 |
| mp_find_if.test | RUN | 0.152166 | 1.005538 | 0.535650 | 0.001304 | 0.001279 | 0.001301 |
| mp_find_if_q.test | RUN | 0.168658 | 1.112482 | 0.645762 | 0.001294 | 0.001225 | 0.001350 |
| mp_reverse.test | RUN | 0.353090 | 3.003541 | 1.304714 | 0.001012 | 0.001344 | 0.001478 |
| mp_fold.test | RUN | 0.619975 | 2.370426 | 3.367922 | 0.001111 | 0.001271 | 0.001197 |
| mp_fold_q.test | RUN | 0.155898 | 0.990590 | 0.606023 | 0.001048 | 0.001146 | 0.001162 |
| mp_fold_q_sf.test | RUN | 0.138986 | 0.454196 | 0.472483 | 0.001247 | 0.001236 | 0.001380 |
| mp_reverse_fold.test | RUN | 0.303655 | 2.222880 | 0.910813 | 0.001195 | 0.001278 | 0.001276 |
| mp_reverse_fold_q.test | RUN | 0.160931 | 1.220851 | 0.656832 | 0.001308 | 0.001317 | 0.001446 |
| mp_unique.test | RUN | 0.159740 | 1.084605 | 0.654135 | 0.001179 | 0.001276 | 0.001350 |
| mp_unique_if.test | RUN | 0.329199 | 2.339307 | 1.023738 | 0.001204 | 0.001474 | 0.001234 |
| mp_unique_if_q.test | RUN | 0.280735 | 2.289182 | 0.836272 | 0.001126 | 0.001261 | 0.001474 |
| mp_all_of.test | RUN | 0.411019 | 1.228732 | 1.082535 | 0.001182 | 0.001225 | 0.001332 |
| mp_all_of_q.test | RUN | 0.134065 | 0.537790 | 0.481022 | 0.001256 | 0.001296 | 0.001252 |
| mp_any_of.test | RUN | 0.417569 | 1.298972 | 1.072158 | 0.001153 | 0.001280 | 0.001237 |
| mp_any_of_q.test | RUN | 0.137363 | 0.523913 | 0.493374 | 0.001292 | 0.001249 | 0.001344 |
| mp_none_of.test | RUN | 0.408960 | 1.271800 | 1.075531 | 0.001326 | 0.001258 | 0.001399 |
| mp_none_of_q.test | RUN | 0.134716 | 0.534701 | 0.453512 | 0.001217 | 0.001224 | 0.001205 |
| mp_replace_at.test | RUN | 0.163005 | 1.073230 | 0.697436 | 0.001210 | 0.001235 | 0.001297 |
| mp_replace_at_c.test | RUN | 0.171075 | 1.104834 | 0.727837 | 0.001296 | 0.001293 | 0.001199 |
| mp_for_each.test | RUN | 0.166649 | 0.718544 | 0.747734 | 0.001145 | 0.001179 | 0.001234 |
| mp_insert.test | RUN | 0.286851 | 2.241851 | 1.087609 | 0.001203 | 0.001191 | 0.001477 |
| mp_insert_2.test | RUN | 0.021233 | 0.047276 | 0.074945 | 0.000458 | 0.000559 | 0.001240 |
| mp_erase.test | RUN | 0.319722 | 2.407357 | 1.221887 | 0.001075 | 0.001307 | 0.001188 |
| mp_erase_2.test | RUN | 0.020757 | 0.046562 | 0.072376 | 0.000532 | 0.000445 | 0.001405 |
| mp_with_index.test | RUN | 0.417070 | 4.825685 | 2.721666 | 0.001797 | 0.001684 | 0.001534 |
| mp_with_index_cx.test | RUN | 0.002622 | 0.014345 | 0.022882 | 0.000456 | 0.000519 | 0.001308 |
| mp_from_sequence.test | RUN | 0.167368 | 1.268471 | 0.690382 | 0.001405 | 0.001255 | 0.001157 |
| mp_from_sequence_2.test | RUN | 0.175619 | 1.473848 | 0.779011 | 0.001305 | 0.001239 | 0.001352 |
| mp_from_sequence_3.test | RUN | 0.149298 | 0.641681 | 0.540816 | 0.001220 | 0.001292 | 0.001239 |
| mp_min_element.test | RUN | 0.140312 | 0.582934 | 0.500013 | 0.001220 | 0.001312 | 0.001292 |
| mp_min_element_2.test | RUN | 0.021181 | 0.047602 | 0.073030 | 0.000497 | 0.000477 | 0.001205 |
| mp_min_element_q.test | RUN | 0.145047 | 0.581896 | 0.485492 | 0.001247 | 0.001294 | 0.001250 |
| mp_min_element_q_2.test | RUN | 0.020667 | 0.044778 | 0.072039 | 0.000469 | 0.000505 | 0.001296 |
| mp_max_element.test | RUN | 0.143652 | 0.588846 | 0.487903 | 0.001188 | 0.001249 | 0.001196 |
| mp_max_element_2.test | RUN | 0.021352 | 0.045561 | 0.074289 | 0.000509 | 0.000475 | 0.001182 |
| mp_max_element_q.test | RUN | 0.142790 | 0.583734 | 0.490255 | 0.001146 | 0.001225 | 0.001194 |
| mp_max_element_q_2.test | RUN | 0.021312 | 0.046361 | 0.073272 | 0.000548 | 0.000524 | 0.001199 |
| mp_nth_element.test | RUN | 0.153664 | 0.837501 | 0.622411 | 0.001263 | 0.001390 | 0.001436 |
| mp_nth_element_q.test | RUN | 0.152894 | 0.830116 | 0.616689 | 0.001251 | 0.001093 | 0.001417 |
| mp_back.test | RUN | 0.156809 | 0.688147 | 0.560325 | 0.001135 | 0.001320 | 0.001173 |
| mp_back_2.test | RUN | 0.021535 | 0.046878 | 0.072936 | 0.000472 | 0.000474 | 0.001089 |
| mp_pop_back.test | RUN | 0.492742 | 4.658187 | 1.255254 | 0.001290 | 0.001285 | 0.001205 |
| mp_pop_back_2.test | RUN | 0.021436 | 0.046380 | 0.071520 | 0.000489 | 0.000482 | 0.001314 |
| mp_flatten.test | RUN | 0.181576 | 1.615110 | 0.810230 | 0.001249 | 0.001366 | 0.001195 |
| mp_rotate_left.test | RUN | 0.181749 | 1.763149 | 0.796246 | 0.001145 | 0.001154 | 0.001190 |
| mp_rotate_right.test | RUN | 0.182261 | 1.776800 | 0.829746 | 0.001151 | 0.001400 | 0.001273 |
| mp_power_set.test | RUN | 0.177134 | 1.662458 | 0.823887 | 0.001175 | 0.001325 | 0.001207 |
| mp_partial_sum.test | RUN | 0.266682 | 2.283972 | 0.938985 | 0.001168 | 0.001422 | 0.001438 |
| mp_iterate.test | RUN | 0.157209 | 0.665782 | 0.642766 | 0.001103 | 0.001265 | 0.001164 |
| mp_pairwise_fold.test | RUN | 0.182168 | 1.543783 | 0.841956 | 0.001441 | 0.001160 | 0.001554 |
| mp_pairwise_fold_q.test | RUN | 0.140478 | 0.436909 | 0.470103 | 0.001276 | 0.001268 | 0.001404 |
| mp_sliding_fold.test | RUN | 0.395425 | 2.988771 | 1.547611 | 0.001226 | 0.001322 | 0.001156 |
| mp_sliding_fold_q.test | RUN | 0.389426 | 3.023247 | 1.549569 | 0.001171 | 0.001237 | 0.001293 |
| mp_intersperse.test | RUN | 0.168341 | 1.097035 | 0.727997 | 0.001212 | 0.001268 | 0.001379 |
| mp_split.test | RUN | 0.270386 | 2.108438 | 1.017803 | 0.001207 | 0.001263 | 0.001172 |
| mp_join.test | RUN | 0.192398 | 1.769508 | 0.908098 | 0.001176 | 0.001232 | 0.001347 |
| integral.test | RUN | 0.146343 | 0.783912 | 0.536747 | 0.001301 | 0.001228 | 0.001226 |
| mp_value.test | RUN | 0.009221 | 0.023919 | 0.037808 | 0.000440 | 0.000470 | 0.001230 |
| mp_identity.test | RUN | 0.144080 | 0.720118 | 0.515940 | 0.001233 | 0.001058 | 0.001230 |
| mp_inherit.test | RUN | 0.132559 | 0.495943 | 0.474581 | 0.001326 | 0.001211 | 0.001302 |
| mp_if.test | RUN | 0.137692 | 0.579427 | 0.480476 | 0.001277 | 0.001332 | 0.001171 |
| mp_if_sf.test | RUN | 0.125546 | 0.422513 | 0.430230 | 0.001221 | 0.001069 | 0.001132 |
| mp_eval_if.test | RUN | 0.141166 | 0.627611 | 0.488699 | 0.001249 | 0.001291 | 0.001236 |
| mp_eval_if_sf.test | RUN | 0.131906 | 0.431392 | 0.438889 | 0.001197 | 0.001182 | 0.001352 |
| mp_valid.test | RUN | 0.135524 | 0.431910 | 0.446993 | 0.001164 | 0.001218 | 0.001173 |
| mp_defer.test | RUN | 0.143544 | 0.747142 | 0.532199 | 0.001129 | 0.001341 | 0.001209 |
| mp_quote.test | RUN | 0.145813 | 0.759276 | 0.547612 | 0.001240 | 0.001220 | 0.001461 |
| mp_invoke_q.test | RUN | 0.157648 | 0.995829 | 0.617992 | 0.001181 | 0.001256 | 0.001245 |
| mp_invoke_q_sf.test | RUN | 0.133201 | 0.438092 | 0.443263 | 0.001154 | 0.001346 | 0.001341 |
| mp_quote_trait.test | RUN | 0.141968 | 0.842422 | 0.535129 | 0.001126 | 0.001329 | 0.001263 |
| mp_cond.test | RUN | 0.135624 | 0.515031 | 0.465197 | 0.001137 | 0.001284 | 0.001418 |
| mp_cond_sf.test | RUN | 0.129972 | 0.435707 | 0.443967 | 0.001297 | 0.001294 | 0.001528 |
| mp_not_fn.test | RUN | 0.131245 | 0.428202 | 0.439165 | 0.001303 | 0.001348 | 0.001317 |
| mp_eval_if_not.test | RUN | 0.138593 | 0.631358 | 0.492393 | 0.001228 | 0.001207 | 0.001321 |
| mp_eval_or.test | RUN | 0.131627 | 0.332865 | 0.454454 | 0.001260 | 0.001213 | 0.001292 |
| mp_compose.test | RUN | 0.148811 | 1.031551 | 0.598986 | 0.001191 | 0.001237 | 0.001348 |
| mp_valid_and_true.test | RUN | 0.133541 | 0.529308 | 0.469393 | 0.001356 | 0.001329 | 0.001251 |
| mp_compose_sf.test | COMPILE | 0.030491 | 0.058873 | 0.101989 | — | — | — |
| integer_sequence.test | RUN | 0.157969 | 1.039565 | 0.672854 | 0.001149 | 0.001152 | 0.001383 |
| tuple_for_each.test | RUN | 0.133202 | 0.372078 | 0.483128 | 0.001313 | 0.001197 | 0.001230 |
| tuple_for_each_cx.test | COMPILE | 0.023803 | 0.052562 | 0.082245 | — | — | — |
| tuple_apply.test | RUN | 0.133831 | 0.368857 | 0.481314 | 0.001201 | 0.001207 | 0.001322 |
| tuple_apply_cx.test | COMPILE | 0.035304 | 0.075941 | 0.114663 | — | — | — |
| construct_from_tuple.test | RUN | 0.135750 | 0.394274 | 0.484046 | 0.001253 | 0.001237 | 0.001404 |
| construct_from_tuple_cx.test | COMPILE | 0.036530 | 0.076613 | 0.109793 | — | — | — |
| tuple_transform.test | RUN | 0.217547 | 0.818850 | 0.929798 | 0.001280 | 0.001083 | 0.001269 |
| tuple_transform_2.test | RUN | 0.187958 | 0.588921 | 0.841180 | 0.001377 | 0.001146 | 0.001314 |
| tuple_transform_cx.test | COMPILE | 0.032201 | 0.069948 | 0.112303 | — | — | — |
| mp_set_contains.test | RUN | 0.136992 | 0.533051 | 0.474104 | 0.001221 | 0.001194 | 0.001337 |
| mp_set_push_back.test | RUN | 0.183253 | 1.687950 | 0.825395 | 0.001243 | 0.001311 | 0.001308 |
| mp_set_push_front.test | RUN | 0.263285 | 2.017278 | 0.950008 | 0.001251 | 0.001299 | 0.001311 |
| mp_is_set.test | RUN | 0.141006 | 0.534229 | 0.482902 | 0.001202 | 0.001299 | 0.001396 |
| mp_set_union.test | RUN | 0.176731 | 1.422143 | 0.790351 | 0.001198 | 0.001406 | 0.001465 |
| mp_set_union_sf.test | RUN | 0.134209 | 0.427124 | 0.450160 | 0.001184 | 0.001332 | 0.001293 |
| mp_set_difference.test | RUN | 0.162911 | 1.113695 | 0.654872 | 0.001347 | 0.001209 | 0.001206 |
| mp_set_difference_sf.test | RUN | 0.134688 | 0.426759 | 0.437482 | 0.001184 | 0.001395 | 0.001608 |
| mp_set_intersection.test | RUN | 0.160371 | 1.112193 | 0.646811 | 0.001155 | 0.001237 | 0.001447 |
| mp_set_intersection_sf.test | RUN | 0.136443 | 0.432011 | 0.437237 | 0.001176 | 0.001320 | 0.001216 |
| mp_all.test | RUN | 0.137161 | 0.523218 | 0.467405 | 0.001124 | 0.001218 | 0.001402 |
| mp_all_2.test | RUN | 0.430908 | 1.148156 | 1.075066 | 0.001244 | 0.001233 | 0.001390 |
| mp_and.test | RUN | 0.137006 | 0.538539 | 0.470778 | 0.001145 | 0.001396 | 0.001400 |
| mp_any.test | RUN | 0.133991 | 0.519206 | 0.500802 | 0.001182 | 0.001326 | 0.001229 |
| mp_any_2.test | RUN | 0.423496 | 1.164882 | 1.060526 | 0.001177 | 0.001446 | 0.001355 |
| mp_or.test | RUN | 0.133152 | 0.519225 | 0.462092 | 0.001222 | 0.001274 | 0.001413 |
| mp_same.test | RUN | 0.289530 | 0.877990 | 0.718060 | 0.001216 | 0.001175 | 0.001292 |
| mp_plus.test | RUN | 0.139227 | 0.612767 | 0.532130 | 0.001173 | 0.001179 | 0.001408 |
| mp_less.test | RUN | 0.140147 | 0.529580 | 0.474978 | 0.001185 | 0.001154 | 0.001166 |
| mp_min.test | RUN | 0.137398 | 0.485842 | 0.458884 | 0.001216 | 0.001267 | 0.001334 |
| mp_max.test | RUN | 0.138178 | 0.535193 | 0.476579 | 0.001166 | 0.001390 | 0.001134 |
| mp_similar.test | RUN | 0.134232 | 0.528044 | 0.477127 | 0.001204 | 0.001081 | 0.001503 |
| mp_map_find.test | RUN | 0.158011 | 0.983635 | 0.624609 | 0.001337 | 0.001363 | 0.001274 |
| mp_map_find_2.test | RUN | 0.147691 | 0.376641 | 0.534842 | 0.001357 | 0.001257 | 0.001336 |
| mp_map_find_3.test | RUN | 0.149168 | 0.375286 | 0.539846 | 0.001160 | 0.001211 | 0.001379 |
| mp_map_find_4.test | RUN | 0.138641 | 0.345898 | 0.494694 | 0.001320 | 0.001096 | 0.001352 |
| mp_map_contains.test | RUN | 0.142962 | 0.544512 | 0.485245 | 0.001306 | 0.001261 | 0.001412 |
| mp_map_insert.test | RUN | 0.189455 | 1.894441 | 0.902174 | 0.001271 | 0.001454 | 0.001423 |
| mp_map_replace.test | RUN | 0.273968 | 2.150869 | 1.048847 | 0.001264 | 0.001254 | 0.001307 |
| mp_map_erase.test | RUN | 0.181605 | 1.592524 | 0.860858 | 0.001174 | 0.001366 | 0.001226 |
| mp_map_update.test | RUN | 0.159721 | 1.016187 | 0.658259 | 0.001130 | 0.001206 | 0.001524 |
| mp_map_update_q.test | RUN | 0.162353 | 1.046742 | 0.662088 | 0.001200 | 0.001185 | 0.001088 |
| mp_map_keys.test | RUN | 0.160354 | 0.920342 | 0.638947 | 0.001148 | 0.001352 | 0.001233 |
| mp_is_map.test | RUN | 0.146785 | 0.556463 | 0.509869 | 0.001160 | 0.001044 | 0.001189 |
| mp_bind.test | RUN | 0.180008 | 1.684830 | 0.783774 | 0.001173 | 0.001508 | 0.001343 |
| mp_bind_q.test | RUN | 0.155560 | 1.036285 | 0.622338 | 0.001198 | 0.001262 | 0.001159 |
| mp_bind_front.test | RUN | 0.152894 | 1.113722 | 0.600527 | 0.001170 | 0.001188 | 0.001209 |
| mp_bind_back.test | RUN | 0.153505 | 1.139682 | 0.598497 | 0.001189 | 0.001277 | 0.001180 |
| mp_lambda.test | RUN | 0.394953 | 3.365527 | 1.633918 | 0.001336 | 0.000970 | 0.001496 |
| mpl.test | RUN | 0.324158 | 0.866411 | 1.269955 | 0.001234 | 0.001375 | 0.001231 |
| mpl_list.test | RUN | 0.173361 | 0.653284 | 0.598284 | 0.001085 | 0.001478 | 0.001247 |
| mpl_tuple.test | RUN | 0.173612 | 0.649238 | 0.576186 | 0.001257 | 0.001241 | 0.001274 |
| version.test | RUN | 0.086225 | 0.229654 | 0.303927 | 0.001203 | 0.001422 | 0.001375 |
| mp11_version.test | RUN | 0.107926 | 0.266752 | 0.353958 | 0.001178 | 0.001226 | 0.001162 |
| list_version.test | RUN | 0.088595 | 0.237262 | 0.305388 | 0.001151 | 0.001232 | 0.001129 |
| algorithm_version.test | RUN | 0.100705 | 0.252033 | 0.329909 | 0.001180 | 0.001216 | 0.001150 |
| integral_version.test | RUN | 0.087559 | 0.234264 | 0.289866 | 0.001105 | 0.001263 | 0.001390 |
| utility_version.test | RUN | 0.088327 | 0.235377 | 0.300640 | 0.001284 | 0.001230 | 0.001224 |
| function_version.test | RUN | 0.090346 | 0.240605 | 0.306272 | 0.001105 | 0.001368 | 0.001455 |
| map_version.test | RUN | 0.102491 | 0.255750 | 0.332524 | 0.001159 | 0.001317 | 0.001224 |
| set_version.test | RUN | 0.091231 | 0.240760 | 0.306718 | 0.001219 | 0.001321 | 0.001208 |
| bind_version.test | RUN | 0.100960 | 0.252622 | 0.318378 | 0.001134 | 0.001184 | 0.000878 |
| integer_sequence_version.test | RUN | 0.086321 | 0.233909 | 0.269178 | 0.001144 | 0.001280 | 0.001360 |
| tuple_version.test | RUN | 0.100774 | 0.250287 | 0.292961 | 0.000887 | 0.001287 | 0.000911 |
| mpl_version.test | RUN | 0.084795 | 0.202236 | 0.216353 | 0.000913 | 0.000909 | 0.000904 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.006×, 1.010× | 1.006× |
| clang | 1.101× | 1.103×, 1.099× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000727s | 0.000730s | 0.000721s | byte equality observed |
| bind_version.test | 10 | 0.000722s | 0.000734s | 0.000727s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000735s | 0.000736s | 0.000720s | byte equality observed |
| function_version.test | 10 | 0.000713s | 0.000724s | 0.000723s | byte equality observed |
| integer_sequence.test | 10 | 0.000724s | 0.000752s | 0.000727s | byte equality observed |
| integer_sequence_version.test | 6 | 0.000731s | 0.000723s | 0.000727s | byte equality observed |
| integral.test | 10 | 0.000740s | 0.000731s | 0.000745s | byte equality observed |
| integral_version.test | 10 | 0.000726s | 0.000734s | 0.000739s | byte equality observed |
| list_version.test | 10 | 0.000726s | 0.000762s | 0.000723s | byte equality observed |
| map_version.test | 10 | 0.000730s | 0.000714s | 0.000712s | byte equality observed |
| mp11_version.test | 10 | 0.000721s | 0.000706s | 0.000719s | byte equality observed |
| mp_all.test | 10 | 0.000736s | 0.000709s | 0.000783s | byte equality observed |
| mp_all_2.test | 10 | 0.000713s | 0.000723s | 0.000775s | byte equality observed |
| mp_all_of.test | 10 | 0.000736s | 0.000712s | 0.000811s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000749s | 0.000712s | 0.000793s | byte equality observed |
| mp_and.test | 10 | 0.000743s | 0.000745s | 0.000823s | byte equality observed |
| mp_any.test | 10 | 0.000735s | 0.000742s | 0.000818s | byte equality observed |
| mp_any_2.test | 10 | 0.000736s | 0.000736s | 0.000783s | byte equality observed |
| mp_any_of.test | 10 | 0.000725s | 0.000741s | 0.000798s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000739s | 0.000737s | 0.000755s | byte equality observed |
| mp_append.test | 10 | 0.000736s | 0.000723s | 0.000794s | byte equality observed |
| mp_append_2.test | 10 | 0.000739s | 0.000733s | 0.000792s | byte equality observed |
| mp_append_3.test | 10 | 0.000351s | 0.000342s | 0.000769s | byte equality observed |
| mp_append_sf.test | 10 | 0.000743s | 0.000731s | 0.000784s | byte equality observed |
| mp_apply_q.test | 10 | 0.000743s | 0.000753s | 0.000831s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000742s | 0.000758s | 0.000802s | byte equality observed |
| mp_assign.test | 10 | 0.000727s | 0.000730s | 0.000815s | byte equality observed |
| mp_assign_2.test | 10 | 0.000353s | 0.000349s | 0.000777s | byte equality observed |
| mp_at.test | 10 | 0.000751s | 0.000762s | 0.000806s | byte equality observed |
| mp_at_2.test | 10 | 0.000366s | 0.000350s | 0.000798s | byte equality observed |
| mp_at_sf.test | 10 | 0.000781s | 0.000757s | 0.000810s | byte equality observed |
| mp_back.test | 10 | 0.000787s | 0.000775s | 0.000809s | byte equality observed |
| mp_back_2.test | 10 | 0.000362s | 0.000370s | 0.000792s | byte equality observed |
| mp_bind.test | 10 | 0.000798s | 0.000821s | 0.000797s | byte equality observed |
| mp_bind_back.test | 10 | 0.000800s | 0.000812s | 0.000824s | byte equality observed |
| mp_bind_front.test | 10 | 0.000776s | 0.000807s | 0.000806s | byte equality observed |
| mp_bind_q.test | 10 | 0.000804s | 0.000804s | 0.000835s | byte equality observed |
| mp_clear.test | 10 | 0.000802s | 0.000792s | 0.000826s | byte equality observed |
| mp_clear_2.test | 10 | 0.000364s | 0.000368s | 0.000795s | byte equality observed |
| mp_compose.test | 10 | 0.000797s | 0.000784s | 0.000766s | byte equality observed |
| mp_cond.test | 10 | 0.000792s | 0.000818s | 0.000815s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000808s | 0.000792s | 0.000812s | byte equality observed |
| mp_contains.test | 10 | 0.000799s | 0.000796s | 0.000805s | byte equality observed |
| mp_copy_if.test | 10 | 0.000776s | 0.000830s | 0.000782s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000798s | 0.000785s | 0.000814s | byte equality observed |
| mp_count.test | 10 | 0.000788s | 0.000830s | 0.000789s | byte equality observed |
| mp_count_if.test | 10 | 0.000803s | 0.000824s | 0.000793s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000791s | 0.000811s | 0.000794s | byte equality observed |
| mp_defer.test | 10 | 0.000805s | 0.000813s | 0.000823s | byte equality observed |
| mp_drop.test | 10 | 0.000789s | 0.000789s | 0.000822s | byte equality observed |
| mp_drop_2.test | 10 | 0.000367s | 0.000356s | 0.000764s | byte equality observed |
| mp_empty.test | 10 | 0.000786s | 0.000792s | 0.000780s | byte equality observed |
| mp_empty_2.test | 10 | 0.000362s | 0.000370s | 0.000788s | byte equality observed |
| mp_erase.test | 10 | 0.000811s | 0.000811s | 0.000772s | byte equality observed |
| mp_erase_2.test | 10 | 0.000368s | 0.000377s | 0.000753s | byte equality observed |
| mp_eval_if.test | 10 | 0.000777s | 0.000794s | 0.000813s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000786s | 0.000797s | 0.000795s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000812s | 0.000800s | 0.000790s | byte equality observed |
| mp_eval_or.test | 10 | 0.000799s | 0.000785s | 0.000800s | byte equality observed |
| mp_fill.test | 10 | 0.000781s | 0.000805s | 0.000788s | byte equality observed |
| mp_fill_2.test | 10 | 0.000367s | 0.000364s | 0.000778s | byte equality observed |
| mp_filter.test | 10 | 0.000814s | 0.000784s | 0.000795s | byte equality observed |
| mp_find.test | 10 | 0.000787s | 0.000790s | 0.000823s | byte equality observed |
| mp_find_if.test | 10 | 0.000804s | 0.000813s | 0.000819s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000836s | 0.000830s | 0.000807s | byte equality observed |
| mp_flatten.test | 10 | 0.000801s | 0.000808s | 0.000812s | byte equality observed |
| mp_fold.test | 10 | 0.000810s | 0.000792s | 0.000840s | byte equality observed |
| mp_fold_q.test | 10 | 0.000792s | 0.000808s | 0.000818s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000792s | 0.000827s | 0.000813s | byte equality observed |
| mp_for_each.test | 10 | 0.000772s | 0.000778s | 0.000804s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000788s | 0.000807s | 0.000818s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000771s | 0.000816s | 0.000789s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000788s | 0.000826s | 0.000811s | byte equality observed |
| mp_front.test | 10 | 0.000781s | 0.000813s | 0.000791s | byte equality observed |
| mp_front_2.test | 10 | 0.000368s | 0.000356s | 0.000803s | byte equality observed |
| mp_identity.test | 10 | 0.000793s | 0.000793s | 0.000778s | byte equality observed |
| mp_if.test | 10 | 0.000786s | 0.000789s | 0.000773s | byte equality observed |
| mp_if_sf.test | 10 | 0.000798s | 0.000791s | 0.000804s | byte equality observed |
| mp_inherit.test | 10 | 0.000813s | 0.000782s | 0.000817s | byte equality observed |
| mp_insert.test | 10 | 0.000815s | 0.000805s | 0.000794s | byte equality observed |
| mp_insert_2.test | 10 | 0.000365s | 0.000357s | 0.000775s | byte equality observed |
| mp_intersperse.test | 10 | 0.000777s | 0.000798s | 0.000764s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000785s | 0.000794s | 0.000793s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000776s | 0.000789s | 0.000770s | byte equality observed |
| mp_iota.test | 10 | 0.000796s | 0.000823s | 0.000781s | byte equality observed |
| mp_iota_2.test | 10 | 0.000784s | 0.000802s | 0.000802s | byte equality observed |
| mp_is_list.test | 10 | 0.000783s | 0.000785s | 0.000811s | byte equality observed |
| mp_is_map.test | 10 | 0.000785s | 0.000817s | 0.000797s | byte equality observed |
| mp_is_set.test | 10 | 0.000784s | 0.000811s | 0.000824s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000789s | 0.000790s | 0.000782s | byte equality observed |
| mp_iterate.test | 10 | 0.000790s | 0.000807s | 0.000796s | byte equality observed |
| mp_join.test | 10 | 0.000782s | 0.000780s | 0.000791s | byte equality observed |
| mp_lambda.test | 10 | 0.000813s | 0.000812s | 0.000805s | byte equality observed |
| mp_less.test | 10 | 0.000771s | 0.000785s | 0.000784s | byte equality observed |
| mp_list_c.test | 10 | 0.000777s | 0.000774s | 0.000799s | byte equality observed |
| mp_list_v.test | 10 | 0.000366s | 0.000357s | 0.000793s | byte equality observed |
| mp_map_contains.test | 10 | 0.000788s | 0.000785s | 0.000785s | byte equality observed |
| mp_map_erase.test | 10 | 0.000806s | 0.000796s | 0.000822s | byte equality observed |
| mp_map_find.test | 10 | 0.000784s | 0.000813s | 0.000803s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000792s | 0.000810s | 0.000798s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000806s | 0.000797s | 0.000796s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000808s | 0.000814s | 0.000829s | byte equality observed |
| mp_map_insert.test | 10 | 0.000814s | 0.000816s | 0.000822s | byte equality observed |
| mp_map_keys.test | 10 | 0.000799s | 0.000802s | 0.000794s | byte equality observed |
| mp_map_replace.test | 10 | 0.000815s | 0.000796s | 0.000788s | byte equality observed |
| mp_map_update.test | 10 | 0.000798s | 0.000830s | 0.000767s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000801s | 0.000782s | 0.000775s | byte equality observed |
| mp_max.test | 10 | 0.000791s | 0.000788s | 0.000817s | byte equality observed |
| mp_max_element.test | 10 | 0.000793s | 0.000772s | 0.000773s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000358s | 0.000366s | 0.000776s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000799s | 0.000803s | 0.000792s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000367s | 0.000365s | 0.000783s | byte equality observed |
| mp_min.test | 10 | 0.000777s | 0.000819s | 0.000799s | byte equality observed |
| mp_min_element.test | 10 | 0.000790s | 0.000794s | 0.000788s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000365s | 0.000361s | 0.000768s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000781s | 0.000795s | 0.000790s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000360s | 0.000365s | 0.000788s | byte equality observed |
| mp_none_of.test | 10 | 0.000786s | 0.000815s | 0.000770s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000789s | 0.000822s | 0.000778s | byte equality observed |
| mp_not_fn.test | 10 | 0.000792s | 0.000832s | 0.000795s | byte equality observed |
| mp_nth_element.test | 10 | 0.000771s | 0.000840s | 0.000816s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000802s | 0.000828s | 0.000802s | byte equality observed |
| mp_or.test | 10 | 0.000799s | 0.000822s | 0.000780s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000784s | 0.000799s | 0.000775s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000791s | 0.000815s | 0.000785s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000826s | 0.000784s | 0.000803s | byte equality observed |
| mp_partition.test | 10 | 0.000772s | 0.000798s | 0.000828s | byte equality observed |
| mp_partition_q.test | 10 | 0.000774s | 0.000812s | 0.000803s | byte equality observed |
| mp_plus.test | 10 | 0.000780s | 0.000815s | 0.000784s | byte equality observed |
| mp_pop_back.test | 10 | 0.000801s | 0.000801s | 0.000797s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000365s | 0.000371s | 0.000797s | byte equality observed |
| mp_pop_front.test | 10 | 0.000777s | 0.000789s | 0.000788s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000361s | 0.000366s | 0.000756s | byte equality observed |
| mp_power_set.test | 10 | 0.000795s | 0.000810s | 0.000779s | byte equality observed |
| mp_product.test | 10 | 0.000764s | 0.000831s | 0.000805s | byte equality observed |
| mp_push_back.test | 10 | 0.000796s | 0.000789s | 0.000797s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000364s | 0.000370s | 0.000764s | byte equality observed |
| mp_push_front.test | 10 | 0.000792s | 0.000846s | 0.000791s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000366s | 0.000369s | 0.000731s | byte equality observed |
| mp_quote.test | 10 | 0.000794s | 0.000800s | 0.000777s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000800s | 0.000799s | 0.000803s | byte equality observed |
| mp_remove.test | 10 | 0.000786s | 0.000805s | 0.000791s | byte equality observed |
| mp_remove_if.test | 10 | 0.000793s | 0.000800s | 0.000834s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000798s | 0.000800s | 0.000825s | byte equality observed |
| mp_rename.test | 10 | 0.000799s | 0.000803s | 0.000817s | byte equality observed |
| mp_rename_2.test | 10 | 0.000365s | 0.000359s | 0.000780s | byte equality observed |
| mp_rename_v.test | 10 | 0.000360s | 0.000365s | 0.000764s | byte equality observed |
| mp_repeat.test | 10 | 0.000785s | 0.000792s | 0.000788s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000360s | 0.000355s | 0.000801s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000813s | 0.000772s | 0.000807s | byte equality observed |
| mp_replace.test | 10 | 0.000790s | 0.000784s | 0.000838s | byte equality observed |
| mp_replace_at.test | 10 | 0.000797s | 0.000787s | 0.000831s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000789s | 0.000814s | 0.000782s | byte equality observed |
| mp_replace_front.test | 10 | 0.000785s | 0.000790s | 0.000797s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000365s | 0.000370s | 0.000788s | byte equality observed |
| mp_replace_if.test | 10 | 0.000790s | 0.000793s | 0.000800s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000791s | 0.000803s | 0.000803s | byte equality observed |
| mp_replace_second.test | 10 | 0.000799s | 0.000793s | 0.000797s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000366s | 0.000366s | 0.000788s | byte equality observed |
| mp_replace_third.test | 10 | 0.000783s | 0.000797s | 0.000792s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000360s | 0.000364s | 0.000800s | byte equality observed |
| mp_reverse.test | 10 | 0.000808s | 0.000806s | 0.000798s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000805s | 0.000808s | 0.000809s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000797s | 0.000791s | 0.000780s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000789s | 0.000802s | 0.000790s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000798s | 0.000791s | 0.000798s | byte equality observed |
| mp_same.test | 10 | 0.000802s | 0.000778s | 0.000808s | byte equality observed |
| mp_second.test | 10 | 0.000778s | 0.000791s | 0.000796s | byte equality observed |
| mp_second_2.test | 10 | 0.000361s | 0.000370s | 0.000778s | byte equality observed |
| mp_set_contains.test | 10 | 0.000778s | 0.000802s | 0.000773s | byte equality observed |
| mp_set_difference.test | 10 | 0.000815s | 0.000785s | 0.000798s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000806s | 0.000784s | 0.000809s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000814s | 0.000803s | 0.000794s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000805s | 0.000822s | 0.000791s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000781s | 0.000800s | 0.000822s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000810s | 0.000828s | 0.000802s | byte equality observed |
| mp_set_union.test | 10 | 0.000781s | 0.000825s | 0.000776s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000789s | 0.000817s | 0.000782s | byte equality observed |
| mp_similar.test | 10 | 0.000779s | 0.000826s | 0.000781s | byte equality observed |
| mp_size.test | 10 | 0.000784s | 0.000803s | 0.000795s | byte equality observed |
| mp_size_2.test | 10 | 0.000360s | 0.000363s | 0.000779s | byte equality observed |
| mp_slice.test | 10 | 0.000810s | 0.000789s | 0.000781s | byte equality observed |
| mp_slice_2.test | 10 | 0.000360s | 0.000359s | 0.000798s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000838s | 0.000794s | 0.000776s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000837s | 0.000820s | 0.000788s | byte equality observed |
| mp_sort.test | 10 | 0.000782s | 0.000829s | 0.000787s | byte equality observed |
| mp_sort_q.test | 10 | 0.000777s | 0.000798s | 0.000800s | byte equality observed |
| mp_split.test | 10 | 0.000797s | 0.000812s | 0.000803s | byte equality observed |
| mp_starts_with.test | 10 | 0.000789s | 0.000789s | 0.000807s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000793s | 0.000786s | 0.000789s | byte equality observed |
| mp_take.test | 10 | 0.000820s | 0.000791s | 0.000816s | byte equality observed |
| mp_take_2.test | 10 | 0.000361s | 0.000364s | 0.000762s | byte equality observed |
| mp_third.test | 10 | 0.000778s | 0.000795s | 0.000791s | byte equality observed |
| mp_third_2.test | 10 | 0.000370s | 0.000364s | 0.000776s | byte equality observed |
| mp_transform.test | 10 | 0.000795s | 0.000802s | 0.000785s | byte equality observed |
| mp_transform_2.test | 10 | 0.000773s | 0.000800s | 0.000754s | byte equality observed |
| mp_transform_front.test | 10 | 0.000786s | 0.000792s | 0.000773s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000361s | 0.000364s | 0.000797s | byte equality observed |
| mp_transform_if.test | 10 | 0.000789s | 0.000813s | 0.000799s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000767s | 0.000820s | 0.000813s | byte equality observed |
| mp_transform_q.test | 10 | 0.000795s | 0.000822s | 0.000814s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000787s | 0.000801s | 0.000830s | byte equality observed |
| mp_transform_second.test | 10 | 0.000813s | 0.000786s | 0.000825s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000362s | 0.000363s | 0.000785s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000787s | 0.000797s | 0.000792s | byte equality observed |
| mp_transform_third.test | 10 | 0.000767s | 0.000826s | 0.000795s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000365s | 0.000362s | 0.000795s | byte equality observed |
| mp_unique.test | 10 | 0.000782s | 0.000822s | 0.000775s | byte equality observed |
| mp_unique_if.test | 10 | 0.000825s | 0.000831s | 0.000799s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000811s | 0.000855s | 0.000797s | byte equality observed |
| mp_valid.test | 10 | 0.000798s | 0.000842s | 0.000813s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000798s | 0.000812s | 0.000802s | byte equality observed |
| mp_value.test | 10 | 0.000363s | 0.000362s | 0.000793s | byte equality observed |
| mp_with_index.test | 10 | 0.001141s | 0.001083s | 0.001017s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000364s | 0.000354s | 0.000782s | byte equality observed |
| mpl.test | 10 | 0.000814s | 0.000783s | 0.000770s | byte equality observed |
| mpl_list.test | 10 | 0.000803s | 0.000811s | 0.000809s | byte equality observed |
| mpl_tuple.test | 10 | 0.000799s | 0.000825s | 0.000809s | byte equality observed |
| mpl_version.test | 10 | 0.000827s | 0.000827s | 0.000804s | byte equality observed |
| set_version.test | 10 | 0.000805s | 0.000828s | 0.000794s | byte equality observed |
| tuple_apply.test | 10 | 0.000778s | 0.000809s | 0.000797s | byte equality observed |
| tuple_for_each.test | 10 | 0.000803s | 0.000826s | 0.000803s | byte equality observed |
| tuple_transform.test | 10 | 0.000788s | 0.000812s | 0.000800s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000800s | 0.000810s | 0.000792s | byte equality observed |
| tuple_version.test | 10 | 0.000813s | 0.000810s | 0.000780s | byte equality observed |
| utility_version.test | 10 | 0.000797s | 0.000803s | 0.000796s | byte equality observed |
| version.test | 10 | 0.000785s | 0.000801s | 0.000800s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
