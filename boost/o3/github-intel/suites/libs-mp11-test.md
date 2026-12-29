# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.031373 | 0.059649 | 0.095411 | — | — | — |
| complex_h.test | COMPILE | 0.124271 | 0.259349 | 0.369426 | — | — | — |
| mp_size.test | RUN | 0.151347 | 0.812457 | 0.480773 | 0.001352 | 0.001436 | 0.001273 |
| mp_size_2.test | RUN | 0.013170 | 0.029348 | 0.045482 | 0.000507 | 0.000478 | 0.001159 |
| mp_empty.test | RUN | 0.136092 | 0.515995 | 0.469647 | 0.001401 | 0.001346 | 0.001120 |
| mp_empty_2.test | RUN | 0.013071 | 0.031182 | 0.046174 | 0.000557 | 0.000491 | 0.001312 |
| mp_assign.test | RUN | 0.155962 | 1.093269 | 0.653425 | 0.001332 | 0.001197 | 0.001329 |
| mp_assign_2.test | RUN | 0.013156 | 0.030344 | 0.047407 | 0.000468 | 0.000500 | 0.001262 |
| mp_clear.test | RUN | 0.131448 | 0.472173 | 0.491074 | 0.001295 | 0.001193 | 0.001200 |
| mp_clear_2.test | RUN | 0.012324 | 0.030428 | 0.046274 | 0.000436 | 0.000518 | 0.001183 |
| mp_front.test | RUN | 0.151478 | 0.750691 | 0.549511 | 0.001398 | 0.001426 | 0.001315 |
| mp_front_2.test | RUN | 0.012753 | 0.030253 | 0.050780 | 0.000450 | 0.000503 | 0.001313 |
| mp_pop_front.test | RUN | 0.150558 | 0.791146 | 0.555098 | 0.001474 | 0.001393 | 0.001146 |
| mp_pop_front_2.test | RUN | 0.011295 | 0.029950 | 0.047371 | 0.000552 | 0.000433 | 0.001354 |
| mp_second.test | RUN | 0.141651 | 0.499576 | 0.497358 | 0.001309 | 0.001266 | 0.001142 |
| mp_second_2.test | RUN | 0.012655 | 0.030550 | 0.047799 | 0.000458 | 0.000488 | 0.001198 |
| mp_third.test | RUN | 0.134015 | 0.465618 | 0.476076 | 0.001230 | 0.001217 | 0.001204 |
| mp_third_2.test | RUN | 0.011742 | 0.029550 | 0.046960 | 0.000441 | 0.000397 | 0.001149 |
| mp_push_front.test | RUN | 0.181494 | 1.674504 | 0.843553 | 0.001153 | 0.001400 | 0.001172 |
| mp_push_front_2.test | RUN | 0.011983 | 0.030014 | 0.043619 | 0.000492 | 0.000492 | 0.001079 |
| mp_push_back.test | RUN | 0.181517 | 1.685715 | 0.839985 | 0.001161 | 0.001358 | 0.001082 |
| mp_push_back_2.test | RUN | 0.012415 | 0.030521 | 0.046500 | 0.000471 | 0.000500 | 0.001166 |
| mp_rename.test | RUN | 0.175182 | 1.539016 | 0.716748 | 0.000896 | 0.001290 | 0.001041 |
| mp_rename_2.test | RUN | 0.012757 | 0.030545 | 0.045468 | 0.000474 | 0.000427 | 0.001058 |
| mp_append.test | RUN | 0.181421 | 1.744688 | 0.790757 | 0.001335 | 0.001280 | 0.001349 |
| mp_append_2.test | RUN | 0.435583 | 3.966477 | 1.052783 | 0.001237 | 0.001216 | 0.000986 |
| mp_append_3.test | RUN | 0.011774 | 0.029979 | 0.042672 | 0.000519 | 0.000489 | 0.001124 |
| mp_append_sf.test | RUN | 0.132899 | 0.416281 | 0.424316 | 0.001378 | 0.001285 | 0.001259 |
| mp_replace_front.test | RUN | 0.160399 | 1.250840 | 0.616768 | 0.001254 | 0.001265 | 0.001226 |
| mp_replace_front_2.test | RUN | 0.013542 | 0.030618 | 0.044882 | 0.000417 | 0.000453 | 0.001052 |
| mp_replace_second.test | RUN | 0.161684 | 0.789944 | 0.592476 | 0.001390 | 0.001044 | 0.001174 |
| mp_replace_second_2.test | RUN | 0.013477 | 0.030442 | 0.045858 | 0.000519 | 0.000488 | 0.001044 |
| mp_replace_third.test | RUN | 0.152554 | 0.656778 | 0.548125 | 0.001173 | 0.001213 | 0.001159 |
| mp_replace_third_2.test | RUN | 0.012624 | 0.029930 | 0.042641 | 0.000456 | 0.000425 | 0.001297 |
| mp_apply_q.test | RUN | 0.168099 | 1.542558 | 0.712198 | 0.001184 | 0.001177 | 0.001147 |
| mp_apply_q_sf.test | RUN | 0.134169 | 0.438322 | 0.434375 | 0.001495 | 0.001450 | 0.001260 |
| mp_is_list.test | RUN | 0.139215 | 0.519598 | 0.462803 | 0.000921 | 0.001255 | 0.001134 |
| mp_list_c.test | RUN | 0.141203 | 0.639239 | 0.530018 | 0.001283 | 0.001285 | 0.001080 |
| mp_transform_front.test | RUN | 0.164989 | 1.246978 | 0.636301 | 0.001388 | 0.001306 | 0.000994 |
| mp_transform_front_2.test | RUN | 0.011004 | 0.030490 | 0.045317 | 0.000434 | 0.000502 | 0.001229 |
| mp_transform_second.test | RUN | 0.168100 | 1.057472 | 0.566237 | 0.001271 | 0.001343 | 0.001175 |
| mp_transform_second_2.test | RUN | 0.013776 | 0.030644 | 0.045726 | 0.000522 | 0.000545 | 0.001063 |
| mp_transform_third.test | RUN | 0.154336 | 0.815218 | 0.519388 | 0.001301 | 0.001168 | 0.001326 |
| mp_transform_third_2.test | RUN | 0.012539 | 0.030458 | 0.042128 | 0.000516 | 0.000440 | 0.001044 |
| mp_list_v.test | RUN | 0.013200 | 0.029423 | 0.042548 | 0.000442 | 0.000477 | 0.001315 |
| mp_rename_v.test | RUN | 0.013302 | 0.030876 | 0.042446 | 0.000475 | 0.000477 | 0.001258 |
| mp_is_value_list.test | RUN | 0.133313 | 0.317209 | 0.434040 | 0.001331 | 0.001162 | 0.001303 |
| mp_transform.test | RUN | 0.364866 | 2.661154 | 1.387183 | 0.001481 | 0.001213 | 0.001273 |
| mp_transform_2.test | RUN | 0.133693 | 0.295682 | 0.413348 | 0.001196 | 0.001330 | 0.001259 |
| mp_transform_q.test | RUN | 0.350838 | 2.502817 | 1.303646 | 0.001420 | 0.001159 | 0.001086 |
| mp_transform_q_2.test | RUN | 0.335274 | 0.801470 | 1.694797 | 0.001401 | 0.001271 | 0.001333 |
| mp_transform_sf.test | RUN | 0.146342 | 0.443970 | 0.464464 | 0.001293 | 0.001218 | 0.001302 |
| mp_transform_if.test | RUN | 0.184587 | 1.261980 | 0.697583 | 0.001384 | 0.001128 | 0.001373 |
| mp_transform_if_q.test | RUN | 0.176846 | 1.256553 | 0.714322 | 0.001361 | 0.001122 | 0.001106 |
| mp_filter.test | RUN | 0.162572 | 0.731165 | 0.540428 | 0.001248 | 0.001288 | 0.001072 |
| mp_fill.test | RUN | 0.155101 | 0.551054 | 0.514923 | 0.001318 | 0.001426 | 0.001287 |
| mp_fill_2.test | RUN | 0.023707 | 0.046927 | 0.071211 | 0.000493 | 0.000442 | 0.001214 |
| mp_count.test | RUN | 0.302790 | 1.320098 | 0.808987 | 0.001316 | 0.001278 | 0.000828 |
| mp_count_if.test | RUN | 0.311083 | 1.361530 | 0.876542 | 0.001330 | 0.001215 | 0.001330 |
| mp_count_if_q.test | RUN | 0.148444 | 0.898950 | 0.512995 | 0.001152 | 0.001458 | 0.001154 |
| mp_contains.test | RUN | 0.140803 | 0.536750 | 0.475854 | 0.001364 | 0.001365 | 0.001215 |
| mp_starts_with.test | RUN | 0.149503 | 0.538201 | 0.478913 | 0.001343 | 0.001367 | 0.001103 |
| mp_starts_with_sf.test | RUN | 0.149759 | 0.446546 | 0.463420 | 0.001130 | 0.001220 | 0.001155 |
| mp_repeat.test | RUN | 0.201347 | 2.258072 | 0.916670 | 0.001432 | 0.001359 | 0.001165 |
| mp_repeat_2.test | RUN | 0.022756 | 0.048692 | 0.073974 | 0.000495 | 0.000474 | 0.001304 |
| mp_repeat_3.test | RUN | 0.200231 | 0.278786 | 0.453970 | 0.001347 | 0.001256 | 0.001196 |
| mp_product.test | RUN | 0.176760 | 1.364648 | 0.677295 | 0.001216 | 0.001267 | 0.001298 |
| mp_drop.test | RUN | 0.188917 | 1.677684 | 0.753265 | 0.001289 | 0.001130 | 0.001296 |
| mp_drop_2.test | RUN | 0.022281 | 0.047561 | 0.075016 | 0.000537 | 0.000450 | 0.001045 |
| mp_iota.test | RUN | 0.180532 | 1.422959 | 0.680748 | 0.001299 | 0.001242 | 0.001249 |
| mp_iota_2.test | RUN | 0.194979 | 1.723825 | 0.753869 | 0.001227 | 0.001262 | 0.001137 |
| mp_at.test | RUN | 0.159906 | 0.748163 | 0.530580 | 0.001251 | 0.001321 | 0.001210 |
| mp_at_2.test | RUN | 0.023255 | 0.046997 | 0.076293 | 0.000533 | 0.000420 | 0.001257 |
| mp_at_sf.test | RUN | 0.147187 | 0.446756 | 0.455112 | 0.001244 | 0.001280 | 0.001135 |
| mp_take.test | RUN | 0.246916 | 2.189451 | 0.928758 | 0.001345 | 0.001181 | 0.001342 |
| mp_take_2.test | RUN | 0.023569 | 0.047119 | 0.072574 | 0.000418 | 0.000518 | 0.001157 |
| mp_slice.test | RUN | 0.324198 | 2.266253 | 1.160621 | 0.001411 | 0.001301 | 0.001357 |
| mp_slice_2.test | RUN | 0.023998 | 0.047005 | 0.075233 | 0.000550 | 0.000488 | 0.001145 |
| mp_replace.test | RUN | 0.188589 | 1.134978 | 0.751412 | 0.001363 | 0.001429 | 0.001450 |
| mp_replace_if.test | RUN | 0.177220 | 1.000351 | 0.685769 | 0.001384 | 0.001200 | 0.001277 |
| mp_replace_if_q.test | RUN | 0.178123 | 0.994729 | 0.691036 | 0.001363 | 0.001393 | 0.001148 |
| mp_copy_if.test | RUN | 0.183219 | 1.398365 | 0.644687 | 0.001460 | 0.001337 | 0.001183 |
| mp_copy_if_q.test | RUN | 0.184149 | 1.410088 | 0.648170 | 0.001212 | 0.001351 | 0.001196 |
| mp_remove.test | RUN | 0.172937 | 0.962020 | 0.658242 | 0.001430 | 0.001448 | 0.001110 |
| mp_remove_if.test | RUN | 0.178911 | 1.485350 | 0.691039 | 0.001281 | 0.001337 | 0.001252 |
| mp_remove_if_q.test | RUN | 0.187106 | 1.491880 | 0.695671 | 0.001366 | 0.001257 | 0.001246 |
| mp_partition.test | RUN | 0.183688 | 1.407157 | 0.751356 | 0.001390 | 0.001342 | 0.001379 |
| mp_partition_q.test | RUN | 0.177353 | 1.419354 | 0.744076 | 0.001278 | 0.001526 | 0.001340 |
| mp_sort.test | RUN | 0.169466 | 0.996835 | 0.649043 | 0.001373 | 0.001312 | 0.001398 |
| mp_sort_q.test | RUN | 0.171725 | 1.010604 | 0.655342 | 0.001427 | 0.001242 | 0.001292 |
| mp_find.test | RUN | 0.169294 | 1.087240 | 0.551117 | 0.001319 | 0.001364 | 0.001180 |
| mp_find_if.test | RUN | 0.172104 | 1.005626 | 0.543292 | 0.001264 | 0.001256 | 0.001345 |
| mp_find_if_q.test | RUN | 0.175690 | 1.100905 | 0.654407 | 0.001327 | 0.001359 | 0.001155 |
| mp_reverse.test | RUN | 0.363393 | 2.944608 | 1.314327 | 0.001067 | 0.001368 | 0.001296 |
| mp_fold.test | RUN | 0.625964 | 2.344529 | 3.360464 | 0.001304 | 0.001467 | 0.001496 |
| mp_fold_q.test | RUN | 0.165179 | 0.985589 | 0.609789 | 0.001057 | 0.001268 | 0.001416 |
| mp_fold_q_sf.test | RUN | 0.143680 | 0.446245 | 0.468607 | 0.001181 | 0.001345 | 0.001338 |
| mp_reverse_fold.test | RUN | 0.316211 | 2.195011 | 0.914918 | 0.001345 | 0.001296 | 0.001384 |
| mp_reverse_fold_q.test | RUN | 0.169592 | 1.197922 | 0.669733 | 0.001308 | 0.001200 | 0.001259 |
| mp_unique.test | RUN | 0.167568 | 1.082358 | 0.653339 | 0.001110 | 0.001450 | 0.001497 |
| mp_unique_if.test | RUN | 0.329947 | 2.267708 | 1.047611 | 0.001358 | 0.001358 | 0.001132 |
| mp_unique_if_q.test | RUN | 0.282957 | 2.283895 | 0.862526 | 0.001225 | 0.001216 | 0.001209 |
| mp_all_of.test | RUN | 0.432926 | 1.232833 | 1.123355 | 0.001669 | 0.001468 | 0.001294 |
| mp_all_of_q.test | RUN | 0.138563 | 0.537999 | 0.489886 | 0.001314 | 0.001395 | 0.001224 |
| mp_any_of.test | RUN | 0.443741 | 1.276746 | 1.101591 | 0.001189 | 0.001302 | 0.001363 |
| mp_any_of_q.test | RUN | 0.142585 | 0.537279 | 0.498815 | 0.001334 | 0.001214 | 0.001358 |
| mp_none_of.test | RUN | 0.456799 | 1.309143 | 1.122957 | 0.001475 | 0.001255 | 0.001457 |
| mp_none_of_q.test | RUN | 0.145096 | 0.529806 | 0.460444 | 0.001165 | 0.001597 | 0.001163 |
| mp_replace_at.test | RUN | 0.176602 | 1.081618 | 0.731396 | 0.001223 | 0.001295 | 0.001332 |
| mp_replace_at_c.test | RUN | 0.176083 | 1.093162 | 0.748614 | 0.001522 | 0.001319 | 0.001209 |
| mp_for_each.test | RUN | 0.173429 | 0.710786 | 0.755263 | 0.001212 | 0.001114 | 0.001138 |
| mp_insert.test | RUN | 0.290226 | 2.273600 | 1.080547 | 0.001247 | 0.001135 | 0.001198 |
| mp_insert_2.test | RUN | 0.021763 | 0.045588 | 0.078256 | 0.000482 | 0.000526 | 0.000884 |
| mp_erase.test | RUN | 0.329107 | 2.393077 | 1.265177 | 0.001439 | 0.001268 | 0.001342 |
| mp_erase_2.test | RUN | 0.022388 | 0.046950 | 0.075922 | 0.000477 | 0.000468 | 0.001156 |
| mp_with_index.test | RUN | 0.433091 | 4.741449 | 2.724163 | 0.001660 | 0.001249 | 0.001447 |
| mp_with_index_cx.test | RUN | 0.003081 | 0.015039 | 0.024374 | 0.000533 | 0.000471 | 0.001353 |
| mp_from_sequence.test | RUN | 0.176459 | 1.285130 | 0.697407 | 0.001165 | 0.001178 | 0.001262 |
| mp_from_sequence_2.test | RUN | 0.180703 | 1.471189 | 0.765596 | 0.001280 | 0.001392 | 0.001356 |
| mp_from_sequence_3.test | RUN | 0.154285 | 0.645978 | 0.527447 | 0.001291 | 0.001234 | 0.001075 |
| mp_min_element.test | RUN | 0.150103 | 0.572385 | 0.498371 | 0.001340 | 0.001181 | 0.001028 |
| mp_min_element_2.test | RUN | 0.023308 | 0.047362 | 0.073893 | 0.000476 | 0.000498 | 0.001082 |
| mp_min_element_q.test | RUN | 0.148687 | 0.591486 | 0.476886 | 0.001224 | 0.001299 | 0.001141 |
| mp_min_element_q_2.test | RUN | 0.023094 | 0.046519 | 0.071807 | 0.000484 | 0.000491 | 0.001186 |
| mp_max_element.test | RUN | 0.143454 | 0.575875 | 0.486577 | 0.001247 | 0.001295 | 0.001013 |
| mp_max_element_2.test | RUN | 0.019652 | 0.046257 | 0.070058 | 0.000511 | 0.000451 | 0.001070 |
| mp_max_element_q.test | RUN | 0.152289 | 0.592543 | 0.486681 | 0.001198 | 0.001269 | 0.001285 |
| mp_max_element_q_2.test | RUN | 0.022598 | 0.044506 | 0.071935 | 0.000482 | 0.000468 | 0.001089 |
| mp_nth_element.test | RUN | 0.167750 | 0.827374 | 0.611985 | 0.001243 | 0.001064 | 0.001060 |
| mp_nth_element_q.test | RUN | 0.158498 | 0.807407 | 0.603507 | 0.001156 | 0.001348 | 0.001036 |
| mp_back.test | RUN | 0.155643 | 0.690875 | 0.569423 | 0.001271 | 0.001279 | 0.001310 |
| mp_back_2.test | RUN | 0.024172 | 0.047108 | 0.075788 | 0.000489 | 0.000489 | 0.001216 |
| mp_pop_back.test | RUN | 0.492063 | 4.631108 | 1.242038 | 0.001238 | 0.001311 | 0.001156 |
| mp_pop_back_2.test | RUN | 0.022181 | 0.043938 | 0.072540 | 0.000497 | 0.000530 | 0.001219 |
| mp_flatten.test | RUN | 0.183457 | 1.609666 | 0.803494 | 0.001195 | 0.001388 | 0.001268 |
| mp_rotate_left.test | RUN | 0.181154 | 1.747253 | 0.781365 | 0.001164 | 0.001313 | 0.001060 |
| mp_rotate_right.test | RUN | 0.193803 | 1.750016 | 0.814308 | 0.001412 | 0.001349 | 0.001057 |
| mp_power_set.test | RUN | 0.195626 | 1.663457 | 0.810002 | 0.001374 | 0.001400 | 0.001224 |
| mp_partial_sum.test | RUN | 0.274581 | 2.216770 | 0.924144 | 0.001435 | 0.001323 | 0.001128 |
| mp_iterate.test | RUN | 0.164699 | 0.663408 | 0.640535 | 0.001248 | 0.001276 | 0.001279 |
| mp_pairwise_fold.test | RUN | 0.187170 | 1.524198 | 0.837218 | 0.001248 | 0.001287 | 0.001131 |
| mp_pairwise_fold_q.test | RUN | 0.145268 | 0.441633 | 0.466073 | 0.001316 | 0.001345 | 0.001331 |
| mp_sliding_fold.test | RUN | 0.393080 | 2.930596 | 1.507278 | 0.001250 | 0.001270 | 0.001291 |
| mp_sliding_fold_q.test | RUN | 0.405028 | 2.965195 | 1.513379 | 0.001258 | 0.001309 | 0.001124 |
| mp_intersperse.test | RUN | 0.173305 | 1.077100 | 0.703200 | 0.001424 | 0.001348 | 0.001377 |
| mp_split.test | RUN | 0.275797 | 2.086353 | 1.011088 | 0.001404 | 0.001414 | 0.001085 |
| mp_join.test | RUN | 0.196220 | 1.728355 | 0.902755 | 0.001286 | 0.001332 | 0.001136 |
| integral.test | RUN | 0.153632 | 0.784858 | 0.535837 | 0.001201 | 0.001520 | 0.001148 |
| mp_value.test | RUN | 0.010263 | 0.025501 | 0.037661 | 0.000513 | 0.000529 | 0.001320 |
| mp_identity.test | RUN | 0.149334 | 0.710807 | 0.521778 | 0.001386 | 0.001189 | 0.001108 |
| mp_inherit.test | RUN | 0.145280 | 0.507165 | 0.470393 | 0.001223 | 0.001301 | 0.001137 |
| mp_if.test | RUN | 0.143749 | 0.577761 | 0.481862 | 0.001394 | 0.001230 | 0.001207 |
| mp_if_sf.test | RUN | 0.134044 | 0.428687 | 0.414279 | 0.001322 | 0.001285 | 0.001160 |
| mp_eval_if.test | RUN | 0.147089 | 0.616206 | 0.485861 | 0.001380 | 0.001392 | 0.001248 |
| mp_eval_if_sf.test | RUN | 0.143732 | 0.441313 | 0.436560 | 0.001309 | 0.001371 | 0.001110 |
| mp_valid.test | RUN | 0.149299 | 0.437382 | 0.459674 | 0.001332 | 0.001199 | 0.001220 |
| mp_defer.test | RUN | 0.153145 | 0.746611 | 0.537618 | 0.001240 | 0.001373 | 0.001190 |
| mp_quote.test | RUN | 0.146301 | 0.767718 | 0.562701 | 0.001219 | 0.001274 | 0.001163 |
| mp_invoke_q.test | RUN | 0.160145 | 0.992410 | 0.620052 | 0.001321 | 0.001278 | 0.001114 |
| mp_invoke_q_sf.test | RUN | 0.136701 | 0.433878 | 0.434134 | 0.001347 | 0.001244 | 0.001350 |
| mp_quote_trait.test | RUN | 0.142749 | 0.838832 | 0.529807 | 0.001201 | 0.001211 | 0.001222 |
| mp_cond.test | RUN | 0.146047 | 0.503542 | 0.472186 | 0.001212 | 0.001216 | 0.001206 |
| mp_cond_sf.test | RUN | 0.134925 | 0.438827 | 0.430691 | 0.001392 | 0.001265 | 0.001060 |
| mp_not_fn.test | RUN | 0.137427 | 0.436794 | 0.430823 | 0.001290 | 0.001273 | 0.001207 |
| mp_eval_if_not.test | RUN | 0.143759 | 0.619776 | 0.475750 | 0.001218 | 0.001132 | 0.001178 |
| mp_eval_or.test | RUN | 0.140480 | 0.333968 | 0.443728 | 0.001224 | 0.001322 | 0.001337 |
| mp_compose.test | RUN | 0.152791 | 1.025477 | 0.580952 | 0.001249 | 0.001109 | 0.001144 |
| mp_valid_and_true.test | RUN | 0.141923 | 0.525529 | 0.445233 | 0.001373 | 0.001484 | 0.001183 |
| mp_compose_sf.test | COMPILE | 0.031413 | 0.060467 | 0.104359 | — | — | — |
| integer_sequence.test | RUN | 0.159105 | 1.014110 | 0.657396 | 0.001164 | 0.000947 | 0.001107 |
| tuple_for_each.test | RUN | 0.142216 | 0.369088 | 0.470517 | 0.001297 | 0.001242 | 0.001318 |
| tuple_for_each_cx.test | COMPILE | 0.026000 | 0.051196 | 0.081727 | — | — | — |
| tuple_apply.test | RUN | 0.143163 | 0.363054 | 0.471262 | 0.001290 | 0.001379 | 0.001177 |
| tuple_apply_cx.test | COMPILE | 0.038146 | 0.074976 | 0.112772 | — | — | — |
| construct_from_tuple.test | RUN | 0.139913 | 0.394220 | 0.459494 | 0.001156 | 0.001206 | 0.001098 |
| construct_from_tuple_cx.test | COMPILE | 0.037778 | 0.075694 | 0.102352 | — | — | — |
| tuple_transform.test | RUN | 0.223049 | 0.791462 | 0.915777 | 0.001328 | 0.001169 | 0.001108 |
| tuple_transform_2.test | RUN | 0.197430 | 0.592246 | 0.827158 | 0.001402 | 0.001223 | 0.001058 |
| tuple_transform_cx.test | COMPILE | 0.033953 | 0.069601 | 0.110348 | — | — | — |
| mp_set_contains.test | RUN | 0.143696 | 0.528606 | 0.473717 | 0.001374 | 0.001332 | 0.001223 |
| mp_set_push_back.test | RUN | 0.184654 | 1.633451 | 0.806958 | 0.001323 | 0.001397 | 0.001288 |
| mp_set_push_front.test | RUN | 0.263423 | 1.982017 | 0.932338 | 0.001169 | 0.001320 | 0.001139 |
| mp_is_set.test | RUN | 0.144435 | 0.525587 | 0.484642 | 0.001179 | 0.001285 | 0.001103 |
| mp_set_union.test | RUN | 0.179471 | 1.403724 | 0.784435 | 0.001304 | 0.001292 | 0.001127 |
| mp_set_union_sf.test | RUN | 0.138153 | 0.422259 | 0.439491 | 0.001227 | 0.001280 | 0.001116 |
| mp_set_difference.test | RUN | 0.165486 | 1.103369 | 0.662902 | 0.001216 | 0.001346 | 0.001185 |
| mp_set_difference_sf.test | RUN | 0.140872 | 0.423163 | 0.431249 | 0.001588 | 0.001328 | 0.001062 |
| mp_set_intersection.test | RUN | 0.165230 | 1.093274 | 0.648705 | 0.001242 | 0.001370 | 0.001238 |
| mp_set_intersection_sf.test | RUN | 0.129915 | 0.431773 | 0.426426 | 0.001327 | 0.001253 | 0.001103 |
| mp_all.test | RUN | 0.144187 | 0.530155 | 0.480315 | 0.001378 | 0.001266 | 0.001249 |
| mp_all_2.test | RUN | 0.444042 | 1.169190 | 1.074095 | 0.001239 | 0.001294 | 0.001247 |
| mp_and.test | RUN | 0.135661 | 0.538347 | 0.474458 | 0.001250 | 0.001438 | 0.001463 |
| mp_any.test | RUN | 0.141412 | 0.537357 | 0.448150 | 0.001351 | 0.001449 | 0.001277 |
| mp_any_2.test | RUN | 0.429163 | 1.151225 | 1.104830 | 0.001200 | 0.001307 | 0.001123 |
| mp_or.test | RUN | 0.145548 | 0.540515 | 0.481698 | 0.001337 | 0.001382 | 0.001378 |
| mp_same.test | RUN | 0.280252 | 0.905624 | 0.730336 | 0.001401 | 0.001433 | 0.001017 |
| mp_plus.test | RUN | 0.147490 | 0.628262 | 0.505470 | 0.001085 | 0.001314 | 0.001106 |
| mp_less.test | RUN | 0.140375 | 0.516989 | 0.452608 | 0.001302 | 0.001282 | 0.001077 |
| mp_min.test | RUN | 0.137900 | 0.487272 | 0.458537 | 0.001385 | 0.001468 | 0.001334 |
| mp_max.test | RUN | 0.139593 | 0.536108 | 0.472062 | 0.001319 | 0.001312 | 0.001256 |
| mp_similar.test | RUN | 0.135333 | 0.523565 | 0.464515 | 0.001148 | 0.001145 | 0.001184 |
| mp_map_find.test | RUN | 0.160978 | 0.973837 | 0.633334 | 0.001255 | 0.001196 | 0.001414 |
| mp_map_find_2.test | RUN | 0.154641 | 0.369307 | 0.524522 | 0.001019 | 0.001313 | 0.001209 |
| mp_map_find_3.test | RUN | 0.150186 | 0.364767 | 0.526614 | 0.001171 | 0.001213 | 0.001045 |
| mp_map_find_4.test | RUN | 0.142234 | 0.343042 | 0.475881 | 0.001167 | 0.001269 | 0.001283 |
| mp_map_contains.test | RUN | 0.148128 | 0.536348 | 0.494430 | 0.001329 | 0.001316 | 0.001335 |
| mp_map_insert.test | RUN | 0.190752 | 1.812659 | 0.878684 | 0.001380 | 0.001540 | 0.001157 |
| mp_map_replace.test | RUN | 0.270584 | 2.110320 | 1.019703 | 0.001151 | 0.001381 | 0.001017 |
| mp_map_erase.test | RUN | 0.184595 | 1.562263 | 0.861426 | 0.001144 | 0.001395 | 0.001135 |
| mp_map_update.test | RUN | 0.169535 | 1.012543 | 0.657356 | 0.001357 | 0.001456 | 0.001177 |
| mp_map_update_q.test | RUN | 0.164474 | 1.019039 | 0.651306 | 0.001278 | 0.001249 | 0.001134 |
| mp_map_keys.test | RUN | 0.161649 | 0.895391 | 0.631100 | 0.001334 | 0.001299 | 0.001065 |
| mp_is_map.test | RUN | 0.148121 | 0.543666 | 0.497635 | 0.001138 | 0.001207 | 0.001302 |
| mp_bind.test | RUN | 0.185735 | 1.620647 | 0.751477 | 0.001210 | 0.001261 | 0.001475 |
| mp_bind_q.test | RUN | 0.162680 | 1.014701 | 0.625547 | 0.001225 | 0.001330 | 0.001338 |
| mp_bind_front.test | RUN | 0.159462 | 1.107430 | 0.587487 | 0.001124 | 0.001198 | 0.001226 |
| mp_bind_back.test | RUN | 0.162582 | 1.098415 | 0.601486 | 0.001236 | 0.001219 | 0.001155 |
| mp_lambda.test | RUN | 0.408783 | 3.306116 | 1.579025 | 0.001244 | 0.000956 | 0.001333 |
| mpl.test | RUN | 0.340745 | 0.862101 | 1.267689 | 0.001344 | 0.001123 | 0.001148 |
| mpl_list.test | RUN | 0.179180 | 0.638728 | 0.581595 | 0.001175 | 0.001482 | 0.001306 |
| mpl_tuple.test | RUN | 0.181377 | 0.639920 | 0.573202 | 0.001373 | 0.001241 | 0.001230 |
| version.test | RUN | 0.094993 | 0.234912 | 0.306422 | 0.001375 | 0.001251 | 0.001114 |
| mp11_version.test | RUN | 0.114864 | 0.264334 | 0.337716 | 0.001180 | 0.001110 | 0.001091 |
| list_version.test | RUN | 0.095165 | 0.236214 | 0.312308 | 0.001433 | 0.001193 | 0.001348 |
| algorithm_version.test | RUN | 0.108444 | 0.258476 | 0.323564 | 0.001270 | 0.001239 | 0.001167 |
| integral_version.test | RUN | 0.094137 | 0.233628 | 0.288432 | 0.001340 | 0.001330 | 0.001139 |
| utility_version.test | RUN | 0.094762 | 0.238302 | 0.297912 | 0.001105 | 0.001299 | 0.001264 |
| function_version.test | RUN | 0.095545 | 0.241986 | 0.311799 | 0.001122 | 0.001285 | 0.001239 |
| map_version.test | RUN | 0.106238 | 0.250668 | 0.326751 | 0.001189 | 0.000983 | 0.001041 |
| set_version.test | RUN | 0.092318 | 0.238949 | 0.299899 | 0.001272 | 0.001182 | 0.001149 |
| bind_version.test | RUN | 0.108206 | 0.250247 | 0.325896 | 0.001384 | 0.001293 | 0.001150 |
| integer_sequence_version.test | RUN | 0.090367 | 0.233288 | 0.298036 | 0.001037 | 0.001178 | 0.001242 |
| tuple_version.test | RUN | 0.108030 | 0.253773 | 0.316299 | 0.000944 | 0.001187 | 0.000892 |
| mpl_version.test | RUN | 0.087199 | 0.173577 | 0.230790 | 0.000966 | 0.001018 | 0.000927 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.011×, 0.992× | 1.005× |
| clang | 1.101× | 1.096×, 1.106× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000772s | 0.000792s | 0.000773s | byte equality observed |
| bind_version.test | 10 | 0.000775s | 0.000807s | 0.000744s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000767s | 0.000810s | 0.000757s | byte equality observed |
| function_version.test | 10 | 0.000773s | 0.000804s | 0.000783s | byte equality observed |
| integer_sequence.test | 10 | 0.000773s | 0.000808s | 0.000816s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000774s | 0.000772s | 0.000828s | byte equality observed |
| integral.test | 10 | 0.000771s | 0.000775s | 0.000811s | byte equality observed |
| integral_version.test | 10 | 0.000750s | 0.000764s | 0.000838s | byte equality observed |
| list_version.test | 10 | 0.000764s | 0.000772s | 0.000816s | byte equality observed |
| map_version.test | 10 | 0.000759s | 0.000776s | 0.000826s | byte equality observed |
| mp11_version.test | 10 | 0.000763s | 0.000791s | 0.000821s | byte equality observed |
| mp_all.test | 10 | 0.000759s | 0.000815s | 0.000834s | byte equality observed |
| mp_all_2.test | 10 | 0.000764s | 0.000790s | 0.000831s | byte equality observed |
| mp_all_of.test | 10 | 0.000755s | 0.000792s | 0.000833s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000788s | 0.000806s | 0.000846s | byte equality observed |
| mp_and.test | 10 | 0.000770s | 0.000790s | 0.000809s | byte equality observed |
| mp_any.test | 10 | 0.000763s | 0.000797s | 0.000835s | byte equality observed |
| mp_any_2.test | 10 | 0.000803s | 0.000805s | 0.000837s | byte equality observed |
| mp_any_of.test | 10 | 0.000830s | 0.000821s | 0.000817s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000809s | 0.000812s | 0.000836s | byte equality observed |
| mp_append.test | 10 | 0.000814s | 0.000852s | 0.000818s | byte equality observed |
| mp_append_2.test | 10 | 0.000860s | 0.000856s | 0.000828s | byte equality observed |
| mp_append_3.test | 10 | 0.000375s | 0.000395s | 0.000819s | byte equality observed |
| mp_append_sf.test | 10 | 0.000806s | 0.000824s | 0.000807s | byte equality observed |
| mp_apply_q.test | 10 | 0.000825s | 0.000878s | 0.000826s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000821s | 0.000810s | 0.000820s | byte equality observed |
| mp_assign.test | 10 | 0.000836s | 0.000838s | 0.000824s | byte equality observed |
| mp_assign_2.test | 10 | 0.000369s | 0.000368s | 0.000812s | byte equality observed |
| mp_at.test | 10 | 0.000840s | 0.000850s | 0.000830s | byte equality observed |
| mp_at_2.test | 10 | 0.000389s | 0.000371s | 0.000817s | byte equality observed |
| mp_at_sf.test | 10 | 0.000848s | 0.000830s | 0.000810s | byte equality observed |
| mp_back.test | 10 | 0.000830s | 0.000829s | 0.000811s | byte equality observed |
| mp_back_2.test | 10 | 0.000385s | 0.000365s | 0.000818s | byte equality observed |
| mp_bind.test | 10 | 0.000822s | 0.000811s | 0.000820s | byte equality observed |
| mp_bind_back.test | 10 | 0.000830s | 0.000840s | 0.000850s | byte equality observed |
| mp_bind_front.test | 10 | 0.000827s | 0.000817s | 0.000830s | byte equality observed |
| mp_bind_q.test | 10 | 0.000808s | 0.000840s | 0.000829s | byte equality observed |
| mp_clear.test | 10 | 0.000837s | 0.000820s | 0.000840s | byte equality observed |
| mp_clear_2.test | 10 | 0.000379s | 0.000356s | 0.000817s | byte equality observed |
| mp_compose.test | 10 | 0.000835s | 0.000810s | 0.000830s | byte equality observed |
| mp_cond.test | 10 | 0.000810s | 0.000826s | 0.000824s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000807s | 0.000813s | 0.000809s | byte equality observed |
| mp_contains.test | 10 | 0.000829s | 0.000849s | 0.000814s | byte equality observed |
| mp_copy_if.test | 10 | 0.000805s | 0.000818s | 0.000841s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000815s | 0.000813s | 0.000840s | byte equality observed |
| mp_count.test | 10 | 0.000812s | 0.000816s | 0.000840s | byte equality observed |
| mp_count_if.test | 10 | 0.000822s | 0.000823s | 0.000813s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000812s | 0.000821s | 0.000818s | byte equality observed |
| mp_defer.test | 10 | 0.000829s | 0.000829s | 0.000837s | byte equality observed |
| mp_drop.test | 10 | 0.000831s | 0.000821s | 0.000817s | byte equality observed |
| mp_drop_2.test | 10 | 0.000383s | 0.000371s | 0.000817s | byte equality observed |
| mp_empty.test | 10 | 0.000834s | 0.000837s | 0.000816s | byte equality observed |
| mp_empty_2.test | 10 | 0.000380s | 0.000381s | 0.000805s | byte equality observed |
| mp_erase.test | 10 | 0.000839s | 0.000850s | 0.000821s | byte equality observed |
| mp_erase_2.test | 10 | 0.000370s | 0.000375s | 0.000802s | byte equality observed |
| mp_eval_if.test | 10 | 0.000810s | 0.000859s | 0.000834s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000804s | 0.000854s | 0.000810s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000804s | 0.000822s | 0.000832s | byte equality observed |
| mp_eval_or.test | 10 | 0.000811s | 0.000832s | 0.000830s | byte equality observed |
| mp_fill.test | 10 | 0.000817s | 0.000830s | 0.000832s | byte equality observed |
| mp_fill_2.test | 10 | 0.000377s | 0.000379s | 0.000825s | byte equality observed |
| mp_filter.test | 10 | 0.000815s | 0.000831s | 0.000818s | byte equality observed |
| mp_find.test | 10 | 0.000817s | 0.000802s | 0.000805s | byte equality observed |
| mp_find_if.test | 10 | 0.000812s | 0.000822s | 0.000821s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000802s | 0.000792s | 0.000811s | byte equality observed |
| mp_flatten.test | 10 | 0.000804s | 0.000803s | 0.000814s | byte equality observed |
| mp_fold.test | 10 | 0.000832s | 0.000804s | 0.000849s | byte equality observed |
| mp_fold_q.test | 10 | 0.000818s | 0.000817s | 0.000827s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000800s | 0.000816s | 0.000809s | byte equality observed |
| mp_for_each.test | 10 | 0.000811s | 0.000784s | 0.000805s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000828s | 0.000822s | 0.000830s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000823s | 0.000821s | 0.000812s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000818s | 0.000822s | 0.000820s | byte equality observed |
| mp_front.test | 10 | 0.000818s | 0.000834s | 0.000822s | byte equality observed |
| mp_front_2.test | 10 | 0.000390s | 0.000373s | 0.000804s | byte equality observed |
| mp_identity.test | 10 | 0.000815s | 0.000854s | 0.000802s | byte equality observed |
| mp_if.test | 10 | 0.000830s | 0.000811s | 0.000805s | byte equality observed |
| mp_if_sf.test | 10 | 0.000812s | 0.000814s | 0.000801s | byte equality observed |
| mp_inherit.test | 10 | 0.000819s | 0.000837s | 0.000815s | byte equality observed |
| mp_insert.test | 10 | 0.000849s | 0.000814s | 0.000800s | byte equality observed |
| mp_insert_2.test | 10 | 0.000378s | 0.000371s | 0.000803s | byte equality observed |
| mp_intersperse.test | 10 | 0.000817s | 0.000830s | 0.000813s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000830s | 0.000831s | 0.000825s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000820s | 0.000822s | 0.000805s | byte equality observed |
| mp_iota.test | 10 | 0.000831s | 0.000844s | 0.000814s | byte equality observed |
| mp_iota_2.test | 10 | 0.000825s | 0.000824s | 0.000830s | byte equality observed |
| mp_is_list.test | 10 | 0.000821s | 0.000824s | 0.000834s | byte equality observed |
| mp_is_map.test | 10 | 0.000837s | 0.000829s | 0.000812s | byte equality observed |
| mp_is_set.test | 10 | 0.000848s | 0.000835s | 0.000818s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000835s | 0.000829s | 0.000825s | byte equality observed |
| mp_iterate.test | 10 | 0.000817s | 0.000822s | 0.000820s | byte equality observed |
| mp_join.test | 10 | 0.000823s | 0.000826s | 0.000798s | byte equality observed |
| mp_lambda.test | 10 | 0.000844s | 0.000861s | 0.000812s | byte equality observed |
| mp_less.test | 10 | 0.000833s | 0.000822s | 0.000797s | byte equality observed |
| mp_list_c.test | 10 | 0.000816s | 0.000837s | 0.000797s | byte equality observed |
| mp_list_v.test | 10 | 0.000380s | 0.000363s | 0.000797s | byte equality observed |
| mp_map_contains.test | 10 | 0.000825s | 0.000828s | 0.000823s | byte equality observed |
| mp_map_erase.test | 10 | 0.000835s | 0.000837s | 0.000804s | byte equality observed |
| mp_map_find.test | 10 | 0.000812s | 0.000814s | 0.000809s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000806s | 0.000820s | 0.000791s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000799s | 0.000822s | 0.000836s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000802s | 0.000805s | 0.000822s | byte equality observed |
| mp_map_insert.test | 10 | 0.000811s | 0.000840s | 0.000800s | byte equality observed |
| mp_map_keys.test | 10 | 0.000814s | 0.000807s | 0.000829s | byte equality observed |
| mp_map_replace.test | 10 | 0.000828s | 0.000832s | 0.000808s | byte equality observed |
| mp_map_update.test | 10 | 0.000822s | 0.000811s | 0.000818s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000834s | 0.000847s | 0.000817s | byte equality observed |
| mp_max.test | 10 | 0.000824s | 0.000814s | 0.000838s | byte equality observed |
| mp_max_element.test | 10 | 0.000813s | 0.000829s | 0.000822s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000375s | 0.000357s | 0.000811s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000828s | 0.000818s | 0.000820s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000383s | 0.000380s | 0.000797s | byte equality observed |
| mp_min.test | 10 | 0.000811s | 0.000830s | 0.000818s | byte equality observed |
| mp_min_element.test | 10 | 0.000824s | 0.000811s | 0.000834s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000378s | 0.000366s | 0.000810s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000828s | 0.000805s | 0.000831s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000376s | 0.000356s | 0.000816s | byte equality observed |
| mp_none_of.test | 10 | 0.000839s | 0.000807s | 0.000816s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000811s | 0.000792s | 0.000835s | byte equality observed |
| mp_not_fn.test | 10 | 0.000815s | 0.000817s | 0.000809s | byte equality observed |
| mp_nth_element.test | 10 | 0.000800s | 0.000811s | 0.000798s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000811s | 0.000819s | 0.000836s | byte equality observed |
| mp_or.test | 10 | 0.000816s | 0.000833s | 0.000824s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000810s | 0.000825s | 0.000796s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000817s | 0.000819s | 0.000825s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000854s | 0.000829s | 0.000818s | byte equality observed |
| mp_partition.test | 10 | 0.000823s | 0.000836s | 0.000827s | byte equality observed |
| mp_partition_q.test | 10 | 0.000815s | 0.000804s | 0.000816s | byte equality observed |
| mp_plus.test | 10 | 0.000813s | 0.000846s | 0.000816s | byte equality observed |
| mp_pop_back.test | 10 | 0.000853s | 0.000844s | 0.000827s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000375s | 0.000371s | 0.000812s | byte equality observed |
| mp_pop_front.test | 10 | 0.000826s | 0.000821s | 0.000830s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000378s | 0.000353s | 0.000788s | byte equality observed |
| mp_power_set.test | 10 | 0.000824s | 0.000807s | 0.000811s | byte equality observed |
| mp_product.test | 10 | 0.000808s | 0.000838s | 0.000841s | byte equality observed |
| mp_push_back.test | 10 | 0.000829s | 0.000822s | 0.000835s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000385s | 0.000373s | 0.000823s | byte equality observed |
| mp_push_front.test | 10 | 0.000839s | 0.000823s | 0.000832s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000383s | 0.000362s | 0.000811s | byte equality observed |
| mp_quote.test | 10 | 0.000815s | 0.000803s | 0.000819s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000792s | 0.000815s | 0.000819s | byte equality observed |
| mp_remove.test | 10 | 0.000807s | 0.000810s | 0.000800s | byte equality observed |
| mp_remove_if.test | 10 | 0.000803s | 0.000802s | 0.000820s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000816s | 0.000805s | 0.000826s | byte equality observed |
| mp_rename.test | 10 | 0.000814s | 0.000837s | 0.000824s | byte equality observed |
| mp_rename_2.test | 10 | 0.000372s | 0.000371s | 0.000806s | byte equality observed |
| mp_rename_v.test | 10 | 0.000377s | 0.000356s | 0.000786s | byte equality observed |
| mp_repeat.test | 10 | 0.000836s | 0.000850s | 0.000836s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000374s | 0.000389s | 0.000810s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000814s | 0.000824s | 0.000823s | byte equality observed |
| mp_replace.test | 10 | 0.000807s | 0.000836s | 0.000822s | byte equality observed |
| mp_replace_at.test | 10 | 0.000793s | 0.000819s | 0.000814s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000808s | 0.000823s | 0.000824s | byte equality observed |
| mp_replace_front.test | 10 | 0.000812s | 0.000817s | 0.000843s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000369s | 0.000387s | 0.000801s | byte equality observed |
| mp_replace_if.test | 10 | 0.000819s | 0.000824s | 0.000828s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000824s | 0.000833s | 0.000834s | byte equality observed |
| mp_replace_second.test | 10 | 0.000831s | 0.000842s | 0.000836s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000367s | 0.000381s | 0.000799s | byte equality observed |
| mp_replace_third.test | 10 | 0.000826s | 0.000830s | 0.000808s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000372s | 0.000379s | 0.000812s | byte equality observed |
| mp_reverse.test | 10 | 0.000836s | 0.000835s | 0.000840s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000825s | 0.000842s | 0.000848s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000804s | 0.000825s | 0.000840s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000800s | 0.000819s | 0.000845s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000802s | 0.000838s | 0.000826s | byte equality observed |
| mp_same.test | 10 | 0.000810s | 0.000827s | 0.000834s | byte equality observed |
| mp_second.test | 10 | 0.000814s | 0.000814s | 0.000838s | byte equality observed |
| mp_second_2.test | 10 | 0.000372s | 0.000368s | 0.000807s | byte equality observed |
| mp_set_contains.test | 10 | 0.000818s | 0.000790s | 0.000827s | byte equality observed |
| mp_set_difference.test | 10 | 0.000817s | 0.000819s | 0.000833s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000819s | 0.000817s | 0.000826s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000786s | 0.000809s | 0.000826s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000814s | 0.000821s | 0.000814s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000813s | 0.000840s | 0.000846s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000817s | 0.000837s | 0.000829s | byte equality observed |
| mp_set_union.test | 10 | 0.000824s | 0.000822s | 0.000855s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000815s | 0.000837s | 0.000826s | byte equality observed |
| mp_similar.test | 10 | 0.000826s | 0.000845s | 0.000831s | byte equality observed |
| mp_size.test | 10 | 0.000800s | 0.000850s | 0.000814s | byte equality observed |
| mp_size_2.test | 10 | 0.000380s | 0.000373s | 0.000815s | byte equality observed |
| mp_slice.test | 10 | 0.000851s | 0.000853s | 0.000820s | byte equality observed |
| mp_slice_2.test | 10 | 0.000378s | 0.000385s | 0.000782s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000845s | 0.000829s | 0.000797s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000831s | 0.000834s | 0.000822s | byte equality observed |
| mp_sort.test | 10 | 0.000819s | 0.000829s | 0.000824s | byte equality observed |
| mp_sort_q.test | 10 | 0.000825s | 0.000840s | 0.000833s | byte equality observed |
| mp_split.test | 10 | 0.000827s | 0.000867s | 0.000831s | byte equality observed |
| mp_starts_with.test | 10 | 0.000814s | 0.000835s | 0.000841s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000816s | 0.000823s | 0.000818s | byte equality observed |
| mp_take.test | 10 | 0.000841s | 0.000863s | 0.000823s | byte equality observed |
| mp_take_2.test | 10 | 0.000375s | 0.000375s | 0.000805s | byte equality observed |
| mp_third.test | 10 | 0.000822s | 0.000842s | 0.000826s | byte equality observed |
| mp_third_2.test | 10 | 0.000377s | 0.000368s | 0.000806s | byte equality observed |
| mp_transform.test | 10 | 0.000824s | 0.000845s | 0.000836s | byte equality observed |
| mp_transform_2.test | 10 | 0.000809s | 0.000814s | 0.000817s | byte equality observed |
| mp_transform_front.test | 10 | 0.000824s | 0.000854s | 0.000823s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000366s | 0.000376s | 0.000817s | byte equality observed |
| mp_transform_if.test | 10 | 0.000819s | 0.000832s | 0.000815s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000818s | 0.000852s | 0.000842s | byte equality observed |
| mp_transform_q.test | 10 | 0.000824s | 0.000853s | 0.000808s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000791s | 0.000858s | 0.000823s | byte equality observed |
| mp_transform_second.test | 10 | 0.000812s | 0.000850s | 0.000815s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000372s | 0.000385s | 0.000791s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000809s | 0.000851s | 0.000789s | byte equality observed |
| mp_transform_third.test | 10 | 0.000819s | 0.000818s | 0.000800s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000379s | 0.000357s | 0.000815s | byte equality observed |
| mp_unique.test | 10 | 0.000821s | 0.000822s | 0.000812s | byte equality observed |
| mp_unique_if.test | 10 | 0.000841s | 0.000849s | 0.000830s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000827s | 0.000829s | 0.000822s | byte equality observed |
| mp_valid.test | 10 | 0.000816s | 0.000829s | 0.000807s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000823s | 0.000832s | 0.000838s | byte equality observed |
| mp_value.test | 7 | 0.000371s | 0.000378s | 0.000779s | byte equality observed |
| mp_with_index.test | 10 | 0.001199s | 0.001100s | 0.001028s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000375s | 0.000383s | 0.000814s | byte equality observed |
| mpl.test | 10 | 0.000832s | 0.000820s | 0.000800s | byte equality observed |
| mpl_list.test | 10 | 0.000826s | 0.000819s | 0.000811s | byte equality observed |
| mpl_tuple.test | 10 | 0.000819s | 0.000852s | 0.000812s | byte equality observed |
| mpl_version.test | 10 | 0.000824s | 0.000817s | 0.000846s | byte equality observed |
| set_version.test | 10 | 0.000803s | 0.000845s | 0.000823s | byte equality observed |
| tuple_apply.test | 10 | 0.000833s | 0.000813s | 0.000825s | byte equality observed |
| tuple_for_each.test | 10 | 0.000814s | 0.000831s | 0.000829s | byte equality observed |
| tuple_transform.test | 10 | 0.000815s | 0.000823s | 0.000816s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000816s | 0.000810s | 0.000822s | byte equality observed |
| tuple_version.test | 10 | 0.000810s | 0.000814s | 0.000835s | byte equality observed |
| utility_version.test | 10 | 0.000806s | 0.000791s | 0.000807s | byte equality observed |
| version.test | 10 | 0.000810s | 0.000797s | 0.000822s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
