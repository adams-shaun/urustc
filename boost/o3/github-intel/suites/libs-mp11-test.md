# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.030963 | 0.059373 | 0.093965 | — | — | — |
| complex_h.test | COMPILE | 0.120661 | 0.258674 | 0.345973 | — | — | — |
| mp_size.test | RUN | 0.142215 | 0.866035 | 0.486218 | 0.001147 | 0.001331 | 0.001341 |
| mp_size_2.test | RUN | 0.012308 | 0.029707 | 0.041977 | 0.000489 | 0.000570 | 0.001204 |
| mp_empty.test | RUN | 0.130650 | 0.537508 | 0.458942 | 0.001171 | 0.001426 | 0.001280 |
| mp_empty_2.test | RUN | 0.010588 | 0.031297 | 0.044872 | 0.000402 | 0.000508 | 0.001323 |
| mp_assign.test | RUN | 0.159942 | 1.153457 | 0.606310 | 0.001169 | 0.001451 | 0.001203 |
| mp_assign_2.test | RUN | 0.012682 | 0.031039 | 0.045452 | 0.000483 | 0.000657 | 0.001242 |
| mp_clear.test | RUN | 0.134281 | 0.489015 | 0.445013 | 0.001210 | 0.001281 | 0.001244 |
| mp_clear_2.test | RUN | 0.013321 | 0.030130 | 0.045900 | 0.000376 | 0.000544 | 0.001210 |
| mp_front.test | RUN | 0.146160 | 0.784949 | 0.517491 | 0.001111 | 0.001331 | 0.001196 |
| mp_front_2.test | RUN | 0.010617 | 0.028526 | 0.043350 | 0.000464 | 0.000483 | 0.001154 |
| mp_pop_front.test | RUN | 0.140334 | 0.816286 | 0.513766 | 0.001128 | 0.001292 | 0.001038 |
| mp_pop_front_2.test | RUN | 0.011698 | 0.030544 | 0.043832 | 0.000441 | 0.000656 | 0.001217 |
| mp_second.test | RUN | 0.142451 | 0.512319 | 0.473267 | 0.001150 | 0.001401 | 0.001179 |
| mp_second_2.test | RUN | 0.012744 | 0.030952 | 0.043093 | 0.000479 | 0.000591 | 0.001230 |
| mp_third.test | RUN | 0.130355 | 0.482672 | 0.453055 | 0.001156 | 0.001309 | 0.001239 |
| mp_third_2.test | RUN | 0.011461 | 0.029424 | 0.043039 | 0.000490 | 0.000498 | 0.001195 |
| mp_push_front.test | RUN | 0.181559 | 1.763466 | 0.851454 | 0.001225 | 0.001469 | 0.001338 |
| mp_push_front_2.test | RUN | 0.011856 | 0.030072 | 0.043290 | 0.000471 | 0.000620 | 0.001119 |
| mp_push_back.test | RUN | 0.180733 | 1.750092 | 0.845337 | 0.001207 | 0.001301 | 0.001033 |
| mp_push_back_2.test | RUN | 0.012507 | 0.031797 | 0.045028 | 0.000494 | 0.000575 | 0.001324 |
| mp_rename.test | RUN | 0.173238 | 1.613472 | 0.717822 | 0.001299 | 0.001330 | 0.001197 |
| mp_rename_2.test | RUN | 0.011512 | 0.030988 | 0.045212 | 0.000475 | 0.000588 | 0.001063 |
| mp_append.test | RUN | 0.176487 | 1.820922 | 0.798221 | 0.001168 | 0.001459 | 0.001121 |
| mp_append_2.test | RUN | 0.430696 | 4.090728 | 1.080145 | 0.001165 | 0.001260 | 0.001153 |
| mp_append_3.test | RUN | 0.012300 | 0.030725 | 0.044709 | 0.000515 | 0.000554 | 0.001143 |
| mp_append_sf.test | RUN | 0.131457 | 0.434392 | 0.432133 | 0.001155 | 0.001311 | 0.001134 |
| mp_replace_front.test | RUN | 0.165598 | 1.287285 | 0.655987 | 0.001322 | 0.001324 | 0.001196 |
| mp_replace_front_2.test | RUN | 0.012720 | 0.029842 | 0.044559 | 0.000465 | 0.000490 | 0.001122 |
| mp_replace_second.test | RUN | 0.159827 | 0.826236 | 0.593668 | 0.001162 | 0.001354 | 0.001301 |
| mp_replace_second_2.test | RUN | 0.012534 | 0.030023 | 0.044445 | 0.000513 | 0.000586 | 0.001216 |
| mp_replace_third.test | RUN | 0.151709 | 0.682471 | 0.550713 | 0.001423 | 0.001191 | 0.001209 |
| mp_replace_third_2.test | RUN | 0.011624 | 0.030487 | 0.043749 | 0.000476 | 0.000520 | 0.001216 |
| mp_apply_q.test | RUN | 0.151398 | 1.606961 | 0.699890 | 0.001143 | 0.001308 | 0.001136 |
| mp_apply_q_sf.test | RUN | 0.136028 | 0.450807 | 0.445299 | 0.001284 | 0.001456 | 0.001120 |
| mp_is_list.test | RUN | 0.135372 | 0.536587 | 0.460998 | 0.001089 | 0.001390 | 0.001123 |
| mp_list_c.test | RUN | 0.142365 | 0.650566 | 0.511716 | 0.001298 | 0.001434 | 0.001227 |
| mp_transform_front.test | RUN | 0.155235 | 1.289429 | 0.641967 | 0.001242 | 0.001353 | 0.001169 |
| mp_transform_front_2.test | RUN | 0.012561 | 0.032095 | 0.044508 | 0.000497 | 0.000677 | 0.001271 |
| mp_transform_second.test | RUN | 0.151745 | 1.107416 | 0.581583 | 0.001210 | 0.001368 | 0.000872 |
| mp_transform_second_2.test | RUN | 0.012219 | 0.031282 | 0.043127 | 0.000485 | 0.000565 | 0.001092 |
| mp_transform_third.test | RUN | 0.144157 | 0.833609 | 0.500642 | 0.001270 | 0.001381 | 0.001241 |
| mp_transform_third_2.test | RUN | 0.012530 | 0.030917 | 0.042019 | 0.000504 | 0.000517 | 0.001187 |
| mp_list_v.test | RUN | 0.011143 | 0.030746 | 0.042047 | 0.000506 | 0.000487 | 0.000999 |
| mp_rename_v.test | RUN | 0.012018 | 0.030855 | 0.044976 | 0.000459 | 0.000596 | 0.001085 |
| mp_is_value_list.test | RUN | 0.133726 | 0.328176 | 0.426331 | 0.001394 | 0.001358 | 0.001126 |
| mp_transform.test | RUN | 0.362032 | 2.757458 | 1.361626 | 0.001290 | 0.001195 | 0.001270 |
| mp_transform_2.test | RUN | 0.126238 | 0.293879 | 0.385182 | 0.001130 | 0.001530 | 0.001245 |
| mp_transform_q.test | RUN | 0.340894 | 2.642772 | 1.311180 | 0.001223 | 0.001440 | 0.001225 |
| mp_transform_q_2.test | RUN | 0.330018 | 0.812067 | 1.689239 | 0.001157 | 0.001356 | 0.001171 |
| mp_transform_sf.test | RUN | 0.143500 | 0.453367 | 0.464241 | 0.001204 | 0.001360 | 0.001230 |
| mp_transform_if.test | RUN | 0.176250 | 1.308305 | 0.692861 | 0.001211 | 0.001381 | 0.001537 |
| mp_transform_if_q.test | RUN | 0.175570 | 1.313991 | 0.703832 | 0.001389 | 0.001233 | 0.001124 |
| mp_filter.test | RUN | 0.158468 | 0.760163 | 0.517293 | 0.001188 | 0.001355 | 0.001188 |
| mp_fill.test | RUN | 0.150016 | 0.573191 | 0.489632 | 0.001143 | 0.001360 | 0.001342 |
| mp_fill_2.test | RUN | 0.023891 | 0.047140 | 0.072990 | 0.000489 | 0.000558 | 0.001156 |
| mp_count.test | RUN | 0.302459 | 1.400292 | 0.774698 | 0.001025 | 0.001247 | 0.001178 |
| mp_count_if.test | RUN | 0.314581 | 1.428758 | 0.839740 | 0.001222 | 0.001094 | 0.001112 |
| mp_count_if_q.test | RUN | 0.146943 | 0.909987 | 0.511568 | 0.001400 | 0.001201 | 0.001061 |
| mp_contains.test | RUN | 0.142623 | 0.553800 | 0.479510 | 0.001188 | 0.001332 | 0.001268 |
| mp_starts_with.test | RUN | 0.146405 | 0.557959 | 0.482234 | 0.001311 | 0.001664 | 0.001285 |
| mp_starts_with_sf.test | RUN | 0.139949 | 0.457740 | 0.440518 | 0.001093 | 0.001185 | 0.001320 |
| mp_repeat.test | RUN | 0.194592 | 2.328806 | 0.909922 | 0.001176 | 0.001360 | 0.001190 |
| mp_repeat_2.test | RUN | 0.021961 | 0.046520 | 0.072816 | 0.000501 | 0.000578 | 0.001193 |
| mp_repeat_3.test | RUN | 0.181791 | 0.295382 | 0.435938 | 0.001336 | 0.001383 | 0.001285 |
| mp_product.test | RUN | 0.166235 | 1.390960 | 0.642276 | 0.001151 | 0.001416 | 0.001288 |
| mp_drop.test | RUN | 0.172545 | 1.743280 | 0.752243 | 0.001179 | 0.001397 | 0.001167 |
| mp_drop_2.test | RUN | 0.021693 | 0.048663 | 0.074163 | 0.000451 | 0.000577 | 0.001084 |
| mp_iota.test | RUN | 0.171730 | 1.462716 | 0.675874 | 0.001347 | 0.001211 | 0.001170 |
| mp_iota_2.test | RUN | 0.184324 | 1.783166 | 0.741734 | 0.001127 | 0.001349 | 0.001325 |
| mp_at.test | RUN | 0.148966 | 0.763783 | 0.537397 | 0.001147 | 0.001418 | 0.001163 |
| mp_at_2.test | RUN | 0.022472 | 0.048191 | 0.072540 | 0.000492 | 0.000567 | 0.001122 |
| mp_at_sf.test | RUN | 0.144136 | 0.467069 | 0.456839 | 0.001190 | 0.001441 | 0.001224 |
| mp_take.test | RUN | 0.232674 | 2.311303 | 0.906072 | 0.001319 | 0.001390 | 0.001310 |
| mp_take_2.test | RUN | 0.023560 | 0.046031 | 0.070187 | 0.000474 | 0.000513 | 0.001060 |
| mp_slice.test | RUN | 0.305862 | 2.357931 | 1.160698 | 0.001352 | 0.001419 | 0.001151 |
| mp_slice_2.test | RUN | 0.021844 | 0.046558 | 0.072479 | 0.000484 | 0.000661 | 0.001183 |
| mp_replace.test | RUN | 0.175828 | 1.178806 | 0.728609 | 0.001203 | 0.001369 | 0.001311 |
| mp_replace_if.test | RUN | 0.169310 | 1.039934 | 0.677987 | 0.001104 | 0.001314 | 0.001153 |
| mp_replace_if_q.test | RUN | 0.170202 | 1.032017 | 0.668239 | 0.001198 | 0.001417 | 0.001170 |
| mp_copy_if.test | RUN | 0.170556 | 1.461743 | 0.640328 | 0.001389 | 0.001254 | 0.001317 |
| mp_copy_if_q.test | RUN | 0.166974 | 1.467759 | 0.639390 | 0.001203 | 0.001255 | 0.001173 |
| mp_remove.test | RUN | 0.168817 | 0.979050 | 0.659577 | 0.001303 | 0.001388 | 0.001070 |
| mp_remove_if.test | RUN | 0.175364 | 1.554789 | 0.699374 | 0.001174 | 0.001435 | 0.001220 |
| mp_remove_if_q.test | RUN | 0.178651 | 1.547862 | 0.692918 | 0.001263 | 0.001337 | 0.001340 |
| mp_partition.test | RUN | 0.167810 | 1.452235 | 0.735350 | 0.001091 | 0.001368 | 0.001147 |
| mp_partition_q.test | RUN | 0.176132 | 1.461687 | 0.739639 | 0.001105 | 0.001315 | 0.001091 |
| mp_sort.test | RUN | 0.166645 | 1.050711 | 0.647985 | 0.001229 | 0.001487 | 0.001236 |
| mp_sort_q.test | RUN | 0.167356 | 1.033342 | 0.641713 | 0.001449 | 0.001428 | 0.001266 |
| mp_find.test | RUN | 0.161271 | 1.105956 | 0.549680 | 0.001205 | 0.001428 | 0.001062 |
| mp_find_if.test | RUN | 0.150131 | 1.022108 | 0.522942 | 0.001261 | 0.001295 | 0.001082 |
| mp_find_if_q.test | RUN | 0.167029 | 1.137790 | 0.637134 | 0.001202 | 0.001440 | 0.001168 |
| mp_reverse.test | RUN | 0.354770 | 3.087256 | 1.283607 | 0.001060 | 0.001367 | 0.001135 |
| mp_fold.test | RUN | 0.616550 | 2.418682 | 3.247355 | 0.001310 | 0.001271 | 0.001179 |
| mp_fold_q.test | RUN | 0.159326 | 1.024047 | 0.604109 | 0.001141 | 0.001417 | 0.001190 |
| mp_fold_q_sf.test | RUN | 0.141393 | 0.463051 | 0.455918 | 0.001166 | 0.001256 | 0.001217 |
| mp_reverse_fold.test | RUN | 0.313355 | 2.274082 | 0.900344 | 0.001204 | 0.001425 | 0.001239 |
| mp_reverse_fold_q.test | RUN | 0.164451 | 1.228808 | 0.650457 | 0.001185 | 0.001365 | 0.001191 |
| mp_unique.test | RUN | 0.160293 | 1.126291 | 0.633391 | 0.001125 | 0.001399 | 0.001226 |
| mp_unique_if.test | RUN | 0.332937 | 2.394545 | 1.025907 | 0.001049 | 0.001343 | 0.001356 |
| mp_unique_if_q.test | RUN | 0.281084 | 2.337717 | 0.820791 | 0.001293 | 0.001502 | 0.001299 |
| mp_all_of.test | RUN | 0.447098 | 1.294130 | 1.051986 | 0.001253 | 0.001513 | 0.001098 |
| mp_all_of_q.test | RUN | 0.137811 | 0.546205 | 0.480494 | 0.001063 | 0.001486 | 0.001196 |
| mp_any_of.test | RUN | 0.444846 | 1.345246 | 1.061480 | 0.001287 | 0.001393 | 0.000959 |
| mp_any_of_q.test | RUN | 0.141589 | 0.555236 | 0.477676 | 0.001338 | 0.001560 | 0.001288 |
| mp_none_of.test | RUN | 0.441377 | 1.314530 | 1.068963 | 0.001280 | 0.001498 | 0.001332 |
| mp_none_of_q.test | RUN | 0.140039 | 0.558427 | 0.447174 | 0.001313 | 0.001478 | 0.001375 |
| mp_replace_at.test | RUN | 0.163501 | 1.137048 | 0.707861 | 0.001120 | 0.001431 | 0.001248 |
| mp_replace_at_c.test | RUN | 0.174516 | 1.139569 | 0.717487 | 0.001296 | 0.001373 | 0.001234 |
| mp_for_each.test | RUN | 0.169090 | 0.744971 | 0.731045 | 0.001292 | 0.001169 | 0.001142 |
| mp_insert.test | RUN | 0.288585 | 2.323681 | 1.037924 | 0.001191 | 0.001469 | 0.001299 |
| mp_insert_2.test | RUN | 0.022886 | 0.046133 | 0.065587 | 0.000416 | 0.000507 | 0.001227 |
| mp_erase.test | RUN | 0.318399 | 2.445148 | 1.234317 | 0.001361 | 0.001437 | 0.000897 |
| mp_erase_2.test | RUN | 0.022398 | 0.047341 | 0.073375 | 0.000511 | 0.000519 | 0.001120 |
| mp_with_index.test | RUN | 0.416227 | 4.980861 | 2.652511 | 0.001628 | 0.001811 | 0.001544 |
| mp_with_index_cx.test | RUN | 0.002704 | 0.014767 | 0.022438 | 0.000512 | 0.000553 | 0.001254 |
| mp_from_sequence.test | RUN | 0.173340 | 1.293855 | 0.680276 | 0.001171 | 0.001286 | 0.001225 |
| mp_from_sequence_2.test | RUN | 0.182238 | 1.516236 | 0.763147 | 0.001224 | 0.001290 | 0.001291 |
| mp_from_sequence_3.test | RUN | 0.157207 | 0.673615 | 0.531684 | 0.001223 | 0.001288 | 0.001168 |
| mp_min_element.test | RUN | 0.142819 | 0.597470 | 0.473132 | 0.001309 | 0.001516 | 0.001220 |
| mp_min_element_2.test | RUN | 0.023280 | 0.048341 | 0.072562 | 0.000476 | 0.000561 | 0.001174 |
| mp_min_element_q.test | RUN | 0.149163 | 0.601748 | 0.493238 | 0.001179 | 0.001302 | 0.001167 |
| mp_min_element_q_2.test | RUN | 0.022188 | 0.048571 | 0.070089 | 0.000513 | 0.000549 | 0.001129 |
| mp_max_element.test | RUN | 0.149098 | 0.595010 | 0.491857 | 0.001321 | 0.001522 | 0.001181 |
| mp_max_element_2.test | RUN | 0.022181 | 0.047787 | 0.070520 | 0.000423 | 0.000612 | 0.001080 |
| mp_max_element_q.test | RUN | 0.145448 | 0.596456 | 0.494074 | 0.001246 | 0.001361 | 0.001357 |
| mp_max_element_q_2.test | RUN | 0.021645 | 0.047245 | 0.070546 | 0.000489 | 0.000519 | 0.001125 |
| mp_nth_element.test | RUN | 0.160963 | 0.856110 | 0.615468 | 0.001389 | 0.001306 | 0.001146 |
| mp_nth_element_q.test | RUN | 0.162945 | 0.847217 | 0.605471 | 0.001296 | 0.001135 | 0.001227 |
| mp_back.test | RUN | 0.159716 | 0.715826 | 0.562857 | 0.000906 | 0.001331 | 0.001207 |
| mp_back_2.test | RUN | 0.022241 | 0.047321 | 0.075342 | 0.000409 | 0.000531 | 0.001044 |
| mp_pop_back.test | RUN | 0.500008 | 4.757177 | 1.225671 | 0.001258 | 0.001379 | 0.001129 |
| mp_pop_back_2.test | RUN | 0.022522 | 0.048553 | 0.070434 | 0.000495 | 0.000555 | 0.001182 |
| mp_flatten.test | RUN | 0.184443 | 1.666479 | 0.812798 | 0.001270 | 0.001541 | 0.001155 |
| mp_rotate_left.test | RUN | 0.184357 | 1.785795 | 0.798391 | 0.001143 | 0.001294 | 0.001087 |
| mp_rotate_right.test | RUN | 0.187194 | 1.805961 | 0.804035 | 0.001184 | 0.001301 | 0.001140 |
| mp_power_set.test | RUN | 0.180502 | 1.711789 | 0.815801 | 0.001158 | 0.001340 | 0.001242 |
| mp_partial_sum.test | RUN | 0.273410 | 2.288927 | 0.931586 | 0.001101 | 0.001472 | 0.001207 |
| mp_iterate.test | RUN | 0.163000 | 0.681521 | 0.634225 | 0.001290 | 0.001440 | 0.001080 |
| mp_pairwise_fold.test | RUN | 0.187838 | 1.588658 | 0.827285 | 0.001134 | 0.001359 | 0.001371 |
| mp_pairwise_fold_q.test | RUN | 0.136816 | 0.451961 | 0.464014 | 0.001179 | 0.001500 | 0.001297 |
| mp_sliding_fold.test | RUN | 0.395940 | 3.078159 | 1.546299 | 0.001258 | 0.001380 | 0.001248 |
| mp_sliding_fold_q.test | RUN | 0.395675 | 3.089601 | 1.543239 | 0.001229 | 0.001326 | 0.001137 |
| mp_intersperse.test | RUN | 0.167734 | 1.121849 | 0.711045 | 0.001171 | 0.001445 | 0.001424 |
| mp_split.test | RUN | 0.271602 | 2.184384 | 0.996017 | 0.001139 | 0.001423 | 0.001104 |
| mp_join.test | RUN | 0.192310 | 1.819967 | 0.887296 | 0.001329 | 0.001419 | 0.001453 |
| integral.test | RUN | 0.139541 | 0.802315 | 0.535882 | 0.001226 | 0.001200 | 0.001199 |
| mp_value.test | RUN | 0.009543 | 0.026157 | 0.036805 | 0.000497 | 0.000508 | 0.001271 |
| mp_identity.test | RUN | 0.141944 | 0.736003 | 0.512761 | 0.001397 | 0.001544 | 0.001192 |
| mp_inherit.test | RUN | 0.135965 | 0.522587 | 0.470400 | 0.001157 | 0.001450 | 0.001285 |
| mp_if.test | RUN | 0.137557 | 0.594279 | 0.468366 | 0.001281 | 0.001343 | 0.001170 |
| mp_if_sf.test | RUN | 0.131195 | 0.439576 | 0.429913 | 0.001273 | 0.001219 | 0.001131 |
| mp_eval_if.test | RUN | 0.137464 | 0.642388 | 0.488802 | 0.001248 | 0.001387 | 0.001317 |
| mp_eval_if_sf.test | RUN | 0.128914 | 0.450518 | 0.427495 | 0.001186 | 0.001211 | 0.001212 |
| mp_valid.test | RUN | 0.138837 | 0.451198 | 0.440714 | 0.001250 | 0.001270 | 0.001184 |
| mp_defer.test | RUN | 0.146027 | 0.773958 | 0.533285 | 0.001186 | 0.001388 | 0.001223 |
| mp_quote.test | RUN | 0.149227 | 0.785990 | 0.546532 | 0.001242 | 0.001526 | 0.001153 |
| mp_invoke_q.test | RUN | 0.159417 | 1.022360 | 0.603467 | 0.001306 | 0.001576 | 0.001138 |
| mp_invoke_q_sf.test | RUN | 0.134224 | 0.445586 | 0.431470 | 0.001166 | 0.001308 | 0.001075 |
| mp_quote_trait.test | RUN | 0.145979 | 0.874323 | 0.526344 | 0.001224 | 0.001285 | 0.001156 |
| mp_cond.test | RUN | 0.133500 | 0.525509 | 0.459529 | 0.001120 | 0.001318 | 0.001160 |
| mp_cond_sf.test | RUN | 0.133596 | 0.457219 | 0.434762 | 0.001189 | 0.001389 | 0.001104 |
| mp_not_fn.test | RUN | 0.134781 | 0.452572 | 0.431427 | 0.001264 | 0.001465 | 0.001172 |
| mp_eval_if_not.test | RUN | 0.140957 | 0.639706 | 0.480855 | 0.001503 | 0.001278 | 0.001248 |
| mp_eval_or.test | RUN | 0.134699 | 0.337918 | 0.439810 | 0.001227 | 0.001468 | 0.001248 |
| mp_compose.test | RUN | 0.151535 | 1.063717 | 0.577060 | 0.001238 | 0.001265 | 0.001172 |
| mp_valid_and_true.test | RUN | 0.133961 | 0.535581 | 0.449267 | 0.001169 | 0.001423 | 0.001214 |
| mp_compose_sf.test | COMPILE | 0.031951 | 0.062647 | 0.102801 | — | — | — |
| integer_sequence.test | RUN | 0.163542 | 1.050746 | 0.649294 | 0.001284 | 0.001470 | 0.001208 |
| tuple_for_each.test | RUN | 0.137193 | 0.380573 | 0.459742 | 0.001241 | 0.000897 | 0.001146 |
| tuple_for_each_cx.test | COMPILE | 0.025778 | 0.055302 | 0.080196 | — | — | — |
| tuple_apply.test | RUN | 0.140225 | 0.378986 | 0.466967 | 0.001265 | 0.001266 | 0.001130 |
| tuple_apply_cx.test | COMPILE | 0.036157 | 0.076168 | 0.112019 | — | — | — |
| construct_from_tuple.test | RUN | 0.119427 | 0.406056 | 0.463918 | 0.001306 | 0.001355 | 0.001128 |
| construct_from_tuple_cx.test | COMPILE | 0.037427 | 0.076674 | 0.104280 | — | — | — |
| tuple_transform.test | RUN | 0.222984 | 0.826236 | 0.912335 | 0.001356 | 0.001235 | 0.001150 |
| tuple_transform_2.test | RUN | 0.195209 | 0.605517 | 0.813126 | 0.001205 | 0.001086 | 0.001168 |
| tuple_transform_cx.test | COMPILE | 0.032646 | 0.074071 | 0.106360 | — | — | — |
| mp_set_contains.test | RUN | 0.142368 | 0.543786 | 0.463804 | 0.001115 | 0.001374 | 0.001234 |
| mp_set_push_back.test | RUN | 0.183298 | 1.712031 | 0.817370 | 0.001180 | 0.001285 | 0.001199 |
| mp_set_push_front.test | RUN | 0.264891 | 2.066043 | 0.938788 | 0.001326 | 0.001248 | 0.001052 |
| mp_is_set.test | RUN | 0.140453 | 0.549046 | 0.483446 | 0.001230 | 0.001504 | 0.001158 |
| mp_set_union.test | RUN | 0.175630 | 1.446753 | 0.765934 | 0.001134 | 0.001280 | 0.001097 |
| mp_set_union_sf.test | RUN | 0.134430 | 0.436537 | 0.440525 | 0.001197 | 0.001281 | 0.001246 |
| mp_set_difference.test | RUN | 0.165249 | 1.135598 | 0.651864 | 0.001268 | 0.001219 | 0.001020 |
| mp_set_difference_sf.test | RUN | 0.134318 | 0.433171 | 0.430836 | 0.001327 | 0.001368 | 0.001222 |
| mp_set_intersection.test | RUN | 0.157835 | 1.120180 | 0.632503 | 0.001060 | 0.001323 | 0.001270 |
| mp_set_intersection_sf.test | RUN | 0.135951 | 0.438909 | 0.426097 | 0.001081 | 0.001380 | 0.001025 |
| mp_all.test | RUN | 0.139740 | 0.547603 | 0.465003 | 0.001261 | 0.001109 | 0.001114 |
| mp_all_2.test | RUN | 0.447463 | 1.201300 | 1.046292 | 0.001285 | 0.001264 | 0.001187 |
| mp_and.test | RUN | 0.137915 | 0.538205 | 0.462400 | 0.001333 | 0.001474 | 0.001022 |
| mp_any.test | RUN | 0.137649 | 0.546629 | 0.443343 | 0.001171 | 0.001428 | 0.001208 |
| mp_any_2.test | RUN | 0.442382 | 1.188398 | 1.058390 | 0.001358 | 0.001521 | 0.001296 |
| mp_or.test | RUN | 0.138988 | 0.534861 | 0.462732 | 0.001267 | 0.001373 | 0.001110 |
| mp_same.test | RUN | 0.295770 | 0.918840 | 0.733552 | 0.001200 | 0.001358 | 0.001164 |
| mp_plus.test | RUN | 0.146364 | 0.650031 | 0.510372 | 0.001262 | 0.001299 | 0.001106 |
| mp_less.test | RUN | 0.137043 | 0.548161 | 0.433875 | 0.001235 | 0.001268 | 0.001051 |
| mp_min.test | RUN | 0.139738 | 0.498733 | 0.450535 | 0.001240 | 0.001647 | 0.001262 |
| mp_max.test | RUN | 0.142440 | 0.556024 | 0.474734 | 0.001148 | 0.001282 | 0.001161 |
| mp_similar.test | RUN | 0.137341 | 0.543540 | 0.468932 | 0.001342 | 0.001311 | 0.001234 |
| mp_map_find.test | RUN | 0.156857 | 1.012954 | 0.609949 | 0.001306 | 0.001654 | 0.001219 |
| mp_map_find_2.test | RUN | 0.153676 | 0.384374 | 0.529883 | 0.001398 | 0.001250 | 0.001097 |
| mp_map_find_3.test | RUN | 0.153269 | 0.380594 | 0.527326 | 0.001101 | 0.000924 | 0.001077 |
| mp_map_find_4.test | RUN | 0.140733 | 0.352493 | 0.472112 | 0.001228 | 0.001159 | 0.001206 |
| mp_map_contains.test | RUN | 0.145811 | 0.558228 | 0.480462 | 0.001154 | 0.001347 | 0.001192 |
| mp_map_insert.test | RUN | 0.190709 | 1.942816 | 0.884409 | 0.001285 | 0.001312 | 0.001225 |
| mp_map_replace.test | RUN | 0.283152 | 2.181212 | 1.025749 | 0.001245 | 0.001400 | 0.001299 |
| mp_map_erase.test | RUN | 0.185699 | 1.618482 | 0.842581 | 0.001376 | 0.001552 | 0.001059 |
| mp_map_update.test | RUN | 0.162301 | 1.045087 | 0.646304 | 0.001201 | 0.001414 | 0.001128 |
| mp_map_update_q.test | RUN | 0.160606 | 1.042923 | 0.645048 | 0.001290 | 0.001364 | 0.001219 |
| mp_map_keys.test | RUN | 0.161310 | 0.925378 | 0.626573 | 0.001245 | 0.001312 | 0.001075 |
| mp_is_map.test | RUN | 0.145586 | 0.561593 | 0.492008 | 0.001069 | 0.001265 | 0.001261 |
| mp_bind.test | RUN | 0.183368 | 1.688535 | 0.758130 | 0.001159 | 0.001470 | 0.001193 |
| mp_bind_q.test | RUN | 0.162489 | 1.028556 | 0.603625 | 0.001185 | 0.001385 | 0.001299 |
| mp_bind_front.test | RUN | 0.159339 | 1.144423 | 0.589628 | 0.001174 | 0.001208 | 0.001100 |
| mp_bind_back.test | RUN | 0.159431 | 1.155322 | 0.589100 | 0.001134 | 0.001244 | 0.001104 |
| mp_lambda.test | RUN | 0.406787 | 3.426337 | 1.586160 | 0.001260 | 0.000941 | 0.001085 |
| mpl.test | RUN | 0.332958 | 0.883406 | 1.252818 | 0.001189 | 0.001271 | 0.000974 |
| mpl_list.test | RUN | 0.175551 | 0.667304 | 0.571307 | 0.001083 | 0.001215 | 0.001251 |
| mpl_tuple.test | RUN | 0.177414 | 0.662953 | 0.581386 | 0.001041 | 0.001312 | 0.001240 |
| version.test | RUN | 0.089892 | 0.237752 | 0.297128 | 0.001165 | 0.001406 | 0.001149 |
| mp11_version.test | RUN | 0.109459 | 0.273412 | 0.345427 | 0.001064 | 0.001109 | 0.001231 |
| list_version.test | RUN | 0.093843 | 0.244618 | 0.299987 | 0.001100 | 0.001303 | 0.001237 |
| algorithm_version.test | RUN | 0.107580 | 0.260090 | 0.321132 | 0.001292 | 0.001163 | 0.001121 |
| integral_version.test | RUN | 0.090498 | 0.237814 | 0.288481 | 0.001156 | 0.001184 | 0.001143 |
| utility_version.test | RUN | 0.091566 | 0.240715 | 0.295130 | 0.001211 | 0.001244 | 0.001071 |
| function_version.test | RUN | 0.090805 | 0.244236 | 0.303834 | 0.001049 | 0.001220 | 0.001192 |
| map_version.test | RUN | 0.106013 | 0.256970 | 0.322868 | 0.001320 | 0.001262 | 0.001160 |
| set_version.test | RUN | 0.097456 | 0.247175 | 0.299239 | 0.001379 | 0.001213 | 0.001138 |
| bind_version.test | RUN | 0.101860 | 0.257854 | 0.318381 | 0.000923 | 0.001214 | 0.000875 |
| integer_sequence_version.test | RUN | 0.088940 | 0.236405 | 0.275360 | 0.001127 | 0.001035 | 0.000824 |
| tuple_version.test | RUN | 0.102191 | 0.256626 | 0.297257 | 0.000854 | 0.001328 | 0.000887 |
| mpl_version.test | RUN | 0.071415 | 0.190436 | 0.206798 | 0.000858 | 0.001007 | 0.000925 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.005×, 1.008× | 1.003× |
| clang | 1.103× | 1.103×, 1.103× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000718s | 0.000733s | 0.000717s | byte equality observed |
| bind_version.test | 10 | 0.000715s | 0.000728s | 0.000733s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000725s | 0.000732s | 0.000724s | byte equality observed |
| function_version.test | 10 | 0.000721s | 0.000716s | 0.000717s | byte equality observed |
| integer_sequence.test | 10 | 0.000721s | 0.000729s | 0.000726s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000718s | 0.000717s | 0.000716s | byte equality observed |
| integral.test | 10 | 0.000720s | 0.000724s | 0.000716s | byte equality observed |
| integral_version.test | 10 | 0.000716s | 0.000733s | 0.000722s | byte equality observed |
| list_version.test | 10 | 0.000717s | 0.000733s | 0.000730s | byte equality observed |
| map_version.test | 10 | 0.000718s | 0.000726s | 0.000717s | byte equality observed |
| mp11_version.test | 10 | 0.000724s | 0.000714s | 0.000739s | byte equality observed |
| mp_all.test | 10 | 0.000712s | 0.000721s | 0.000773s | byte equality observed |
| mp_all_2.test | 10 | 0.000714s | 0.000722s | 0.000803s | byte equality observed |
| mp_all_of.test | 10 | 0.000707s | 0.000735s | 0.000808s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000704s | 0.000732s | 0.000797s | byte equality observed |
| mp_and.test | 10 | 0.000717s | 0.000731s | 0.000802s | byte equality observed |
| mp_any.test | 10 | 0.000729s | 0.000734s | 0.000806s | byte equality observed |
| mp_any_2.test | 10 | 0.000727s | 0.000728s | 0.000819s | byte equality observed |
| mp_any_of.test | 10 | 0.000708s | 0.000727s | 0.000780s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000702s | 0.000737s | 0.000771s | byte equality observed |
| mp_append.test | 10 | 0.000714s | 0.000738s | 0.000770s | byte equality observed |
| mp_append_2.test | 10 | 0.000724s | 0.000736s | 0.000770s | byte equality observed |
| mp_append_3.test | 10 | 0.000337s | 0.000345s | 0.000780s | byte equality observed |
| mp_append_sf.test | 10 | 0.000737s | 0.000737s | 0.000801s | byte equality observed |
| mp_apply_q.test | 10 | 0.000736s | 0.000740s | 0.000764s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000723s | 0.000722s | 0.000762s | byte equality observed |
| mp_assign.test | 10 | 0.000717s | 0.000727s | 0.000806s | byte equality observed |
| mp_assign_2.test | 10 | 0.000345s | 0.000346s | 0.000750s | byte equality observed |
| mp_at.test | 10 | 0.000739s | 0.000755s | 0.000772s | byte equality observed |
| mp_at_2.test | 10 | 0.000349s | 0.000347s | 0.000778s | byte equality observed |
| mp_at_sf.test | 10 | 0.000733s | 0.000755s | 0.000756s | byte equality observed |
| mp_back.test | 10 | 0.000738s | 0.000770s | 0.000762s | byte equality observed |
| mp_back_2.test | 10 | 0.000355s | 0.000364s | 0.000765s | byte equality observed |
| mp_bind.test | 10 | 0.000805s | 0.000763s | 0.000777s | byte equality observed |
| mp_bind_back.test | 10 | 0.000774s | 0.000768s | 0.000794s | byte equality observed |
| mp_bind_front.test | 10 | 0.000775s | 0.000780s | 0.000772s | byte equality observed |
| mp_bind_q.test | 10 | 0.000771s | 0.000794s | 0.000786s | byte equality observed |
| mp_clear.test | 10 | 0.000786s | 0.000779s | 0.000763s | byte equality observed |
| mp_clear_2.test | 10 | 0.000366s | 0.000359s | 0.000753s | byte equality observed |
| mp_compose.test | 10 | 0.000767s | 0.000798s | 0.000789s | byte equality observed |
| mp_cond.test | 10 | 0.000778s | 0.000796s | 0.000784s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000775s | 0.000794s | 0.000789s | byte equality observed |
| mp_contains.test | 10 | 0.000786s | 0.000800s | 0.000803s | byte equality observed |
| mp_copy_if.test | 10 | 0.000806s | 0.000821s | 0.000780s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000791s | 0.000820s | 0.000804s | byte equality observed |
| mp_count.test | 10 | 0.000803s | 0.000803s | 0.000762s | byte equality observed |
| mp_count_if.test | 10 | 0.000790s | 0.000791s | 0.000778s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000782s | 0.000803s | 0.000780s | byte equality observed |
| mp_defer.test | 10 | 0.000774s | 0.000805s | 0.000808s | byte equality observed |
| mp_drop.test | 10 | 0.000767s | 0.000786s | 0.000778s | byte equality observed |
| mp_drop_2.test | 10 | 0.000363s | 0.000362s | 0.000770s | byte equality observed |
| mp_empty.test | 10 | 0.000776s | 0.000786s | 0.000788s | byte equality observed |
| mp_empty_2.test | 10 | 0.000365s | 0.000354s | 0.000777s | byte equality observed |
| mp_erase.test | 10 | 0.000790s | 0.000805s | 0.000770s | byte equality observed |
| mp_erase_2.test | 10 | 0.000360s | 0.000356s | 0.000753s | byte equality observed |
| mp_eval_if.test | 10 | 0.000789s | 0.000777s | 0.000756s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000767s | 0.000759s | 0.000789s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000783s | 0.000766s | 0.000802s | byte equality observed |
| mp_eval_or.test | 10 | 0.000783s | 0.000800s | 0.000787s | byte equality observed |
| mp_fill.test | 10 | 0.000789s | 0.000801s | 0.000763s | byte equality observed |
| mp_fill_2.test | 10 | 0.000359s | 0.000362s | 0.000800s | byte equality observed |
| mp_filter.test | 10 | 0.000769s | 0.000798s | 0.000799s | byte equality observed |
| mp_find.test | 10 | 0.000764s | 0.000797s | 0.000803s | byte equality observed |
| mp_find_if.test | 10 | 0.000781s | 0.000782s | 0.000794s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000794s | 0.000799s | 0.000765s | byte equality observed |
| mp_flatten.test | 10 | 0.000784s | 0.000794s | 0.000798s | byte equality observed |
| mp_fold.test | 10 | 0.000800s | 0.000794s | 0.000808s | byte equality observed |
| mp_fold_q.test | 10 | 0.000762s | 0.000793s | 0.000794s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000780s | 0.000790s | 0.000759s | byte equality observed |
| mp_for_each.test | 10 | 0.000766s | 0.000788s | 0.000791s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000777s | 0.000777s | 0.000803s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000769s | 0.000790s | 0.000788s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000776s | 0.000786s | 0.000785s | byte equality observed |
| mp_front.test | 10 | 0.000768s | 0.000775s | 0.000775s | byte equality observed |
| mp_front_2.test | 10 | 0.000361s | 0.000357s | 0.000762s | byte equality observed |
| mp_identity.test | 10 | 0.000780s | 0.000775s | 0.000782s | byte equality observed |
| mp_if.test | 10 | 0.000776s | 0.000764s | 0.000797s | byte equality observed |
| mp_if_sf.test | 10 | 0.000795s | 0.000790s | 0.000793s | byte equality observed |
| mp_inherit.test | 10 | 0.000786s | 0.000789s | 0.000787s | byte equality observed |
| mp_insert.test | 10 | 0.000799s | 0.000797s | 0.000800s | byte equality observed |
| mp_insert_2.test | 10 | 0.000356s | 0.000358s | 0.000759s | byte equality observed |
| mp_intersperse.test | 10 | 0.000780s | 0.000792s | 0.000778s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000794s | 0.000791s | 0.000774s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000783s | 0.000793s | 0.000799s | byte equality observed |
| mp_iota.test | 10 | 0.000765s | 0.000790s | 0.000775s | byte equality observed |
| mp_iota_2.test | 10 | 0.000780s | 0.000813s | 0.000782s | byte equality observed |
| mp_is_list.test | 10 | 0.000769s | 0.000798s | 0.000784s | byte equality observed |
| mp_is_map.test | 10 | 0.000799s | 0.000849s | 0.000771s | byte equality observed |
| mp_is_set.test | 10 | 0.000788s | 0.000805s | 0.000776s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000767s | 0.000777s | 0.000766s | byte equality observed |
| mp_iterate.test | 10 | 0.000772s | 0.000786s | 0.000791s | byte equality observed |
| mp_join.test | 10 | 0.000800s | 0.000804s | 0.000808s | byte equality observed |
| mp_lambda.test | 10 | 0.000790s | 0.000796s | 0.000788s | byte equality observed |
| mp_less.test | 10 | 0.000784s | 0.000788s | 0.000759s | byte equality observed |
| mp_list_c.test | 10 | 0.000777s | 0.000793s | 0.000800s | byte equality observed |
| mp_list_v.test | 10 | 0.000360s | 0.000361s | 0.000794s | byte equality observed |
| mp_map_contains.test | 10 | 0.000775s | 0.000781s | 0.000798s | byte equality observed |
| mp_map_erase.test | 10 | 0.000765s | 0.000802s | 0.000821s | byte equality observed |
| mp_map_find.test | 10 | 0.000782s | 0.000791s | 0.000798s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000772s | 0.000797s | 0.000798s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000777s | 0.000790s | 0.000799s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000791s | 0.000767s | 0.000817s | byte equality observed |
| mp_map_insert.test | 10 | 0.000767s | 0.000761s | 0.000820s | byte equality observed |
| mp_map_keys.test | 10 | 0.000768s | 0.000779s | 0.000783s | byte equality observed |
| mp_map_replace.test | 10 | 0.000809s | 0.000777s | 0.000754s | byte equality observed |
| mp_map_update.test | 10 | 0.000766s | 0.000769s | 0.000786s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000785s | 0.000779s | 0.000797s | byte equality observed |
| mp_max.test | 10 | 0.000793s | 0.000805s | 0.000794s | byte equality observed |
| mp_max_element.test | 10 | 0.000792s | 0.000768s | 0.000796s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000358s | 0.000361s | 0.000789s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000767s | 0.000784s | 0.000774s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000361s | 0.000365s | 0.000764s | byte equality observed |
| mp_min.test | 10 | 0.000778s | 0.000809s | 0.000785s | byte equality observed |
| mp_min_element.test | 10 | 0.000772s | 0.000774s | 0.000779s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000359s | 0.000361s | 0.000764s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000777s | 0.000774s | 0.000791s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000356s | 0.000358s | 0.000802s | byte equality observed |
| mp_none_of.test | 10 | 0.000814s | 0.000795s | 0.000773s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000803s | 0.000770s | 0.000784s | byte equality observed |
| mp_not_fn.test | 10 | 0.000798s | 0.000783s | 0.000792s | byte equality observed |
| mp_nth_element.test | 10 | 0.000797s | 0.000785s | 0.000778s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000791s | 0.000782s | 0.000810s | byte equality observed |
| mp_or.test | 10 | 0.000748s | 0.000813s | 0.000786s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000773s | 0.000816s | 0.000808s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000798s | 0.000806s | 0.000798s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000772s | 0.000790s | 0.000788s | byte equality observed |
| mp_partition.test | 10 | 0.000790s | 0.000789s | 0.000789s | byte equality observed |
| mp_partition_q.test | 10 | 0.000770s | 0.000791s | 0.000777s | byte equality observed |
| mp_plus.test | 10 | 0.000768s | 0.000796s | 0.000799s | byte equality observed |
| mp_pop_back.test | 10 | 0.000794s | 0.000796s | 0.000758s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000364s | 0.000356s | 0.000767s | byte equality observed |
| mp_pop_front.test | 10 | 0.000781s | 0.000783s | 0.000766s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000362s | 0.000364s | 0.000750s | byte equality observed |
| mp_power_set.test | 10 | 0.000776s | 0.000803s | 0.000805s | byte equality observed |
| mp_product.test | 10 | 0.000787s | 0.000778s | 0.000783s | byte equality observed |
| mp_push_back.test | 10 | 0.000770s | 0.000797s | 0.000771s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000363s | 0.000373s | 0.000760s | byte equality observed |
| mp_push_front.test | 10 | 0.000782s | 0.000794s | 0.000755s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000356s | 0.000367s | 0.000779s | byte equality observed |
| mp_quote.test | 10 | 0.000771s | 0.000777s | 0.000790s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000790s | 0.000765s | 0.000810s | byte equality observed |
| mp_remove.test | 10 | 0.000775s | 0.000790s | 0.000815s | byte equality observed |
| mp_remove_if.test | 10 | 0.000780s | 0.000784s | 0.000821s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000789s | 0.000807s | 0.000804s | byte equality observed |
| mp_rename.test | 10 | 0.000789s | 0.000791s | 0.000775s | byte equality observed |
| mp_rename_2.test | 10 | 0.000370s | 0.000360s | 0.000770s | byte equality observed |
| mp_rename_v.test | 10 | 0.000351s | 0.000361s | 0.000744s | byte equality observed |
| mp_repeat.test | 10 | 0.000772s | 0.000793s | 0.000773s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000364s | 0.000363s | 0.000748s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000776s | 0.000770s | 0.000770s | byte equality observed |
| mp_replace.test | 10 | 0.000772s | 0.000793s | 0.000793s | byte equality observed |
| mp_replace_at.test | 10 | 0.000781s | 0.000808s | 0.000782s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000775s | 0.000814s | 0.000792s | byte equality observed |
| mp_replace_front.test | 10 | 0.000783s | 0.000771s | 0.000790s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000364s | 0.000374s | 0.000774s | byte equality observed |
| mp_replace_if.test | 10 | 0.000762s | 0.000783s | 0.000787s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000797s | 0.000768s | 0.000810s | byte equality observed |
| mp_replace_second.test | 10 | 0.000791s | 0.000787s | 0.000783s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000364s | 0.000360s | 0.000762s | byte equality observed |
| mp_replace_third.test | 10 | 0.000783s | 0.000789s | 0.000770s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000364s | 0.000358s | 0.000769s | byte equality observed |
| mp_reverse.test | 10 | 0.000787s | 0.000791s | 0.000777s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000789s | 0.000819s | 0.000783s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000784s | 0.000780s | 0.000765s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000783s | 0.000787s | 0.000799s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000785s | 0.000788s | 0.000804s | byte equality observed |
| mp_same.test | 10 | 0.000795s | 0.000783s | 0.000816s | byte equality observed |
| mp_second.test | 10 | 0.000784s | 0.000778s | 0.000786s | byte equality observed |
| mp_second_2.test | 10 | 0.000360s | 0.000360s | 0.000751s | byte equality observed |
| mp_set_contains.test | 10 | 0.000763s | 0.000760s | 0.000795s | byte equality observed |
| mp_set_difference.test | 10 | 0.000798s | 0.000791s | 0.000821s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000801s | 0.000773s | 0.000800s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000783s | 0.000812s | 0.000795s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000778s | 0.000772s | 0.000792s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000762s | 0.000775s | 0.000795s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000780s | 0.000781s | 0.000802s | byte equality observed |
| mp_set_union.test | 10 | 0.000784s | 0.000769s | 0.000809s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000768s | 0.000791s | 0.000789s | byte equality observed |
| mp_similar.test | 10 | 0.000766s | 0.000757s | 0.000803s | byte equality observed |
| mp_size.test | 10 | 0.000777s | 0.000794s | 0.000784s | byte equality observed |
| mp_size_2.test | 10 | 0.000358s | 0.000357s | 0.000765s | byte equality observed |
| mp_slice.test | 10 | 0.000797s | 0.000799s | 0.000780s | byte equality observed |
| mp_slice_2.test | 10 | 0.000363s | 0.000361s | 0.000788s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000810s | 0.000776s | 0.000776s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000770s | 0.000804s | 0.000801s | byte equality observed |
| mp_sort.test | 10 | 0.000799s | 0.000786s | 0.000769s | byte equality observed |
| mp_sort_q.test | 10 | 0.000772s | 0.000779s | 0.000780s | byte equality observed |
| mp_split.test | 10 | 0.000792s | 0.000788s | 0.000812s | byte equality observed |
| mp_starts_with.test | 10 | 0.000785s | 0.000776s | 0.000792s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000778s | 0.000777s | 0.000794s | byte equality observed |
| mp_take.test | 10 | 0.000792s | 0.000774s | 0.000777s | byte equality observed |
| mp_take_2.test | 10 | 0.000358s | 0.000348s | 0.000773s | byte equality observed |
| mp_third.test | 10 | 0.000778s | 0.000799s | 0.000772s | byte equality observed |
| mp_third_2.test | 10 | 0.000358s | 0.000358s | 0.000773s | byte equality observed |
| mp_transform.test | 10 | 0.000780s | 0.000776s | 0.000787s | byte equality observed |
| mp_transform_2.test | 10 | 0.000747s | 0.000751s | 0.000796s | byte equality observed |
| mp_transform_front.test | 10 | 0.000775s | 0.000779s | 0.000760s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000365s | 0.000365s | 0.000750s | byte equality observed |
| mp_transform_if.test | 10 | 0.000785s | 0.000770s | 0.000779s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000768s | 0.000778s | 0.000778s | byte equality observed |
| mp_transform_q.test | 10 | 0.000784s | 0.000795s | 0.000801s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000801s | 0.000770s | 0.000797s | byte equality observed |
| mp_transform_second.test | 10 | 0.000778s | 0.000783s | 0.000775s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000361s | 0.000363s | 0.000778s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000774s | 0.000771s | 0.000793s | byte equality observed |
| mp_transform_third.test | 10 | 0.000786s | 0.000781s | 0.000783s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000363s | 0.000356s | 0.000778s | byte equality observed |
| mp_unique.test | 10 | 0.000787s | 0.000803s | 0.000774s | byte equality observed |
| mp_unique_if.test | 10 | 0.000806s | 0.000795s | 0.000780s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000803s | 0.000804s | 0.000775s | byte equality observed |
| mp_valid.test | 10 | 0.000781s | 0.000784s | 0.000812s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000783s | 0.000784s | 0.000770s | byte equality observed |
| mp_value.test | 10 | 0.000357s | 0.000370s | 0.000763s | byte equality observed |
| mp_with_index.test | 10 | 0.001101s | 0.001051s | 0.000996s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000357s | 0.000360s | 0.000771s | byte equality observed |
| mpl.test | 10 | 0.000780s | 0.000786s | 0.000780s | byte equality observed |
| mpl_list.test | 10 | 0.000773s | 0.000824s | 0.000770s | byte equality observed |
| mpl_tuple.test | 10 | 0.000790s | 0.000775s | 0.000798s | byte equality observed |
| mpl_version.test | 10 | 0.000801s | 0.000784s | 0.000787s | byte equality observed |
| set_version.test | 10 | 0.000788s | 0.000775s | 0.000785s | byte equality observed |
| tuple_apply.test | 10 | 0.000791s | 0.000810s | 0.000797s | byte equality observed |
| tuple_for_each.test | 10 | 0.000802s | 0.000791s | 0.000764s | byte equality observed |
| tuple_transform.test | 10 | 0.000798s | 0.000815s | 0.000784s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000780s | 0.000807s | 0.000809s | byte equality observed |
| tuple_version.test | 10 | 0.000790s | 0.000780s | 0.000801s | byte equality observed |
| utility_version.test | 10 | 0.000779s | 0.000810s | 0.000793s | byte equality observed |
| version.test | 10 | 0.000790s | 0.000797s | 0.000776s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
