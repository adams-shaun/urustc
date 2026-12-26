# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.283875 | 0.631622 | 0.810269 | 0.001207 | 0.001204 | 0.001134 |
| any.test | RUN | 0.278363 | 0.601878 | 0.772533 | 0.001371 | 0.001179 | 0.001330 |
| clear.test | RUN | 0.206712 | 0.565901 | 0.636961 | 0.001289 | 0.001417 | 0.001122 |
| copy.test | RUN | 0.174189 | 0.415155 | 0.517873 | 0.001182 | 0.001448 | 0.001140 |
| count.test | RUN | 0.193774 | 0.460121 | 0.578474 | 0.001276 | 0.001387 | 0.001202 |
| count_if.test | RUN | 0.182618 | 0.427520 | 0.521225 | 0.001245 | 0.001309 | 0.001188 |
| erase.test | RUN | 0.263892 | 0.763120 | 0.855869 | 0.001285 | 0.001276 | 0.000993 |
| erase_key.test | RUN | 0.257525 | 0.764804 | 0.805501 | 0.001285 | 0.001245 | 0.001153 |
| filter.test | RUN | 0.216549 | 0.637378 | 0.723998 | 0.001372 | 0.001342 | 0.001347 |
| filter_if.test | RUN | 0.250357 | 0.747018 | 0.852972 | 0.001348 | 0.001199 | 0.001286 |
| find.test | RUN | 0.215112 | 0.508750 | 0.655441 | 0.001225 | 0.001098 | 0.001145 |
| find_if.test | RUN | 0.209216 | 0.476151 | 0.589828 | 0.001276 | 0.001295 | 0.001234 |
| fold.test | RUN | 0.236624 | 0.588166 | 0.735045 | 0.001342 | 0.001471 | 0.001226 |
| for_each.test | RUN | 0.208529 | 0.528783 | 0.638672 | 0.001301 | 0.001461 | 0.001156 |
| insert.test | RUN | 0.305379 | 0.954884 | 1.034523 | 0.001482 | 0.001218 | 0.001294 |
| insert_range.test | RUN | 0.306681 | 0.946503 | 1.044178 | 0.001310 | 0.001238 | 0.001332 |
| iter_fold.test | RUN | 0.350285 | 0.888240 | 1.225884 | 0.001453 | 0.001293 | 0.001359 |
| move.test | RUN | 0.182228 | 0.423251 | 0.533872 | 0.001282 | 0.001075 | 0.001091 |
| none.test | RUN | 0.286606 | 0.600376 | 0.779421 | 0.001234 | 0.001259 | 0.001261 |
| pop_back.test | RUN | 0.285399 | 0.828814 | 0.933984 | 0.001390 | 0.001324 | 0.001218 |
| pop_front.test | RUN | 0.238101 | 0.669348 | 0.742093 | 0.001352 | 0.001334 | 0.001111 |
| push_back.test | RUN | 0.294560 | 0.964501 | 1.001501 | 0.001583 | 0.001258 | 0.001222 |
| push_front.test | RUN | 0.267269 | 0.800880 | 0.865352 | 0.001171 | 0.001222 | 0.001133 |
| remove.test | RUN | 0.289771 | 0.886688 | 1.018652 | 0.001194 | 0.001266 | 0.000943 |
| remove_if.test | RUN | 0.263320 | 0.749498 | 0.866386 | 0.001304 | 0.001303 | 0.001160 |
| replace.test | RUN | 0.249317 | 0.721964 | 0.814177 | 0.001518 | 0.001393 | 0.001145 |
| replace_if.test | RUN | 0.252325 | 0.721831 | 0.805054 | 0.001362 | 0.001533 | 0.001138 |
| reverse_fold.test | RUN | 0.378934 | 1.010658 | 1.332464 | 0.001233 | 0.001331 | 0.001331 |
| reverse_iter_fold.test | RUN | 0.389652 | 1.044143 | 1.395992 | 0.001528 | 0.001277 | 0.001118 |
| reverse.test | RUN | 0.244942 | 0.762996 | 0.811527 | 0.001307 | 0.001281 | 0.001122 |
| segmented_for_each.test | RUN | 0.423373 | 1.413158 | 1.663113 | 0.001364 | 0.001342 | 0.001131 |
| segmented_find.test | RUN | 0.265375 | 0.744288 | 0.901031 | 0.001328 | 0.001368 | 0.001274 |
| segmented_find_if.test | RUN | 0.263220 | 0.754481 | 0.904928 | 0.001328 | 0.001371 | 0.001090 |
| segmented_fold.test | RUN | 0.331354 | 0.985948 | 1.203928 | 0.001520 | 0.001336 | 0.001204 |
| transform.test | RUN | 0.263755 | 0.801523 | 0.876042 | 0.001279 | 0.001348 | 0.001225 |
| join.test | RUN | 0.195940 | 0.477403 | 0.605360 | 0.001664 | 0.001292 | 0.001140 |
| zip.test | RUN | 0.334570 | 0.904687 | 1.148262 | 0.001241 | 0.001282 | 0.001135 |
| zip2.test | RUN | 0.327525 | 0.854970 | 1.071764 | 0.001213 | 0.001268 | 0.001160 |
| zip_ignore.test | RUN | 0.247022 | 0.603641 | 0.724120 | 0.001224 | 0.001187 | 0.001126 |
| flatten.test | RUN | 0.232058 | 0.654346 | 0.739178 | 0.001217 | 0.001316 | 0.001361 |
| ticket-5490.test | COMPILE | 0.123724 | 0.281916 | 0.328551 | — | — | — |
| as_deque.test | RUN | 0.237493 | 0.623140 | 0.783272 | 0.001562 | 0.001268 | 0.001249 |
| as_list.test | RUN | 0.271045 | 0.784994 | 0.843325 | 0.001390 | 0.001392 | 0.001262 |
| as_map.test | RUN | 0.262836 | 0.767078 | 0.852623 | 0.001253 | 0.001266 | 0.001176 |
| as_map_assoc.test | RUN | 0.263475 | 0.707380 | 0.810268 | 0.001223 | 0.001211 | 0.001180 |
| as_set.test | RUN | 0.302406 | 0.900847 | 0.993558 | 0.001250 | 0.001009 | 0.001221 |
| as_vector.test | RUN | 0.270193 | 0.809426 | 0.873270 | 0.001334 | 0.001417 | 0.001382 |
| boost_tuple.test | RUN | 0.271165 | 0.772795 | 0.864741 | 0.001188 | 0.001204 | 0.001158 |
| boost_tuple_iterator.test | RUN | 0.181311 | 0.445832 | 0.517599 | 0.001343 | 0.001303 | 0.001255 |
| cons.test | RUN | 0.342473 | 0.895678 | 1.029685 | 0.001193 | 0.001277 | 0.001162 |
| convert_boost_tuple.test | RUN | 0.215217 | 0.687313 | 0.670260 | 0.001474 | 0.001436 | 0.001336 |
| convert_deque.test | RUN | 0.215163 | 0.671475 | 0.672768 | 0.001257 | 0.001273 | 0.001106 |
| convert_list.test | RUN | 0.211047 | 0.680335 | 0.680000 | 0.001186 | 0.001282 | 0.001101 |
| convert_std_pair.test | RUN | 0.222800 | 0.690056 | 0.699517 | 0.001366 | 0.001280 | 0.001139 |
| convert_std_tuple.test | RUN | 0.209944 | 0.671839 | 0.680771 | 0.001137 | 0.001349 | 0.000992 |
| convert_vector.test | RUN | 0.211696 | 0.667888 | 0.669309 | 0.001387 | 0.001205 | 0.001087 |
| filter_view.test | RUN | 0.254087 | 0.712515 | 0.801811 | 0.001364 | 0.001253 | 0.001250 |
| hash.test | RUN | 0.254913 | 0.637735 | 0.755389 | 0.001362 | 0.001155 | 0.001225 |
| io.test | RUN | 0.281701 | 0.923715 | 0.919681 | 0.001378 | 0.001575 | 0.001382 |
| iterator_range.test | RUN | 0.243854 | 0.676777 | 0.758402 | 0.001408 | 0.001310 | 0.001144 |
| joint_view.test | RUN | 0.328817 | 1.117817 | 1.148690 | 0.001318 | 0.001345 | 0.001108 |
| list_comparison.test | RUN | 0.184749 | 0.469576 | 0.543250 | 0.001192 | 0.001081 | 0.000999 |
| list_construction.test | RUN | 0.184782 | 0.450458 | 0.528250 | 0.001380 | 0.001371 | 0.001143 |
| list_copy.test | RUN | 0.272426 | 0.830841 | 0.953938 | 0.001309 | 0.001194 | 0.001117 |
| list_iterator.test | RUN | 0.182742 | 0.446759 | 0.533540 | 0.001184 | 0.001343 | 0.001132 |
| list_hash.test | RUN | 0.249447 | 0.933741 | 0.766157 | 0.001203 | 0.001391 | 0.001203 |
| list_make.test | RUN | 0.194741 | 0.507989 | 0.582717 | 0.001272 | 0.001262 | 0.001146 |
| list_misc.test | RUN | 0.246247 | 0.578634 | 0.710896 | 0.001277 | 0.001270 | 0.001086 |
| list_mutate.test | RUN | 0.171701 | 0.401074 | 0.473042 | 0.001192 | 0.001352 | 0.001148 |
| list_nest.test | RUN | 0.337912 | 1.147155 | 1.330129 | 0.001216 | 0.001279 | 0.001109 |
| list_tie.test | RUN | 0.181643 | 0.441814 | 0.528304 | 0.001519 | 0.001204 | 0.001185 |
| list_value_at.test | RUN | 0.176761 | 0.422276 | 0.495466 | 0.001295 | 0.001297 | 0.001163 |
| deque_comparison.test | RUN | 0.183712 | 0.470014 | 0.580431 | 0.001043 | 0.001376 | 0.001248 |
| deque_construction.test | RUN | 0.184582 | 0.447601 | 0.542245 | 0.001296 | 0.001476 | 0.001100 |
| deque_copy.test | RUN | 0.267713 | 0.777355 | 0.865524 | 0.001117 | 0.001194 | 0.001049 |
| deque_iterator.test | RUN | 0.179723 | 0.479940 | 0.525778 | 0.001308 | 0.001289 | 0.001143 |
| deque_hash.test | RUN | 0.246726 | 0.888635 | 0.759925 | 0.001239 | 0.001330 | 0.001115 |
| deque_is_constructible.test | COMPILE | 0.095829 | 0.207461 | 0.243461 | — | — | — |
| deque_make.test | RUN | 0.186611 | 0.464705 | 0.573328 | 0.001571 | 0.001334 | 0.001128 |
| deque_misc.test | RUN | 0.236963 | 0.594460 | 0.686071 | 0.001099 | 0.001536 | 0.001026 |
| deque_move.test | RUN | 0.187096 | 0.499052 | 0.544563 | 0.001328 | 0.001212 | 0.001159 |
| deque_mutate.test | RUN | 0.168420 | 0.392806 | 0.472943 | 0.001378 | 0.001408 | 0.001061 |
| deque_nest.test | RUN | 0.505505 | 1.864919 | 2.121847 | 0.001316 | 0.001187 | 0.001057 |
| deque_tie.test | RUN | 0.173596 | 0.423940 | 0.494909 | 0.000961 | 0.001337 | 0.001140 |
| deque_value_at.test | RUN | 0.170819 | 0.414943 | 0.494268 | 0.001166 | 0.001176 | 0.001157 |
| front_extended_deque.test | RUN | 0.248447 | 0.610107 | 0.731408 | 0.001286 | 0.001390 | 0.001160 |
| back_extended_deque.test | RUN | 0.242121 | 0.609915 | 0.728060 | 0.001278 | 0.001206 | 0.001300 |
| make_list.test | RUN | 0.193182 | 0.500659 | 0.574001 | 0.001450 | 0.001300 | 0.001192 |
| make_vector.test | RUN | 0.195209 | 0.494281 | 0.614309 | 0.000898 | 0.001240 | 0.001168 |
| map.test | RUN | 0.270261 | 0.761468 | 0.815960 | 0.001314 | 0.001323 | 0.001096 |
| map_comparison.test | RUN | 0.192484 | 0.486605 | 0.554196 | 0.001308 | 0.001372 | 0.001192 |
| map_construction.test | RUN | 0.192648 | 0.458704 | 0.549356 | 0.001168 | 0.001243 | 0.001203 |
| map_copy.test | RUN | 0.225118 | 0.592715 | 0.687433 | 0.001191 | 0.001339 | 0.001139 |
| map_misc.test | RUN | 0.240727 | 0.590682 | 0.682154 | 0.001486 | 0.001238 | 0.001075 |
| map_move.test | RUN | 0.195392 | 0.497851 | 0.550104 | 0.001280 | 0.001293 | 0.001066 |
| map_mutate.test | RUN | 0.171838 | 0.401962 | 0.472320 | 0.001172 | 0.001181 | 0.001206 |
| map_tie.test | RUN | 0.177906 | 0.398020 | 0.488276 | 0.001298 | 0.001327 | 0.001113 |
| nil.test | RUN | 0.121958 | 0.279910 | 0.338800 | 0.001528 | 0.001414 | 0.001103 |
| nview.test | RUN | 0.234801 | 0.578012 | 0.701296 | 0.001320 | 0.001326 | 0.001105 |
| reverse_view.test | RUN | 0.326365 | 0.990386 | 1.046483 | 0.001283 | 0.001504 | 0.001181 |
| segmented_iterator_range.test | RUN | 0.360786 | 1.160967 | 1.322552 | 0.001506 | 0.001212 | 0.001115 |
| set.test | RUN | 0.234896 | 0.663545 | 0.723389 | 0.001327 | 0.001191 | 0.001112 |
| single_view.test | RUN | 0.219230 | 0.609592 | 0.662021 | 0.001376 | 0.001450 | 0.001121 |
| std_pair.test | RUN | 0.271330 | 0.771121 | 0.876011 | 0.001347 | 0.001277 | 0.001236 |
| boost_array.test | RUN | 0.222029 | 0.530250 | 0.632494 | 0.001230 | 0.001274 | 0.001195 |
| array.test | RUN | 0.224255 | 0.521958 | 0.631936 | 0.001273 | 0.001173 | 0.001150 |
| std_array.test | RUN | 0.223742 | 0.521062 | 0.609638 | 0.001409 | 0.001268 | 0.001241 |
| tuple_comparison.test | RUN | 0.199808 | 0.487732 | 0.590925 | 0.001294 | 0.001340 | 0.001136 |
| tuple_construction.test | RUN | 0.199035 | 0.493743 | 0.591475 | 0.001243 | 0.001368 | 0.001134 |
| tuple_conversion.test | RUN | 0.437568 | 1.553972 | 1.954122 | 0.001494 | 0.001290 | 0.001126 |
| tuple_copy.test | RUN | 0.288715 | 0.888439 | 1.022672 | 0.001374 | 0.001216 | 0.001069 |
| tuple_element.test | RUN | 0.190250 | 0.446116 | 0.523121 | 0.001177 | 0.001403 | 0.001131 |
| tuple_make.test | RUN | 0.205492 | 0.516465 | 0.582050 | 0.001155 | 0.001380 | 0.001166 |
| tuple_misc.test | RUN | 0.257568 | 0.625070 | 0.737354 | 0.001351 | 0.001193 | 0.001095 |
| tuple_mutate.test | RUN | 0.181451 | 0.423740 | 0.540496 | 0.001402 | 0.001251 | 0.001218 |
| tuple_nest.test | RUN | 0.705502 | 3.199841 | 3.691166 | 0.001426 | 0.001254 | 0.001124 |
| tuple_hash.test | RUN | 0.262056 | 0.926109 | 0.761840 | 0.001392 | 0.001386 | 0.001020 |
| tuple_tie.test | RUN | 0.193791 | 0.459397 | 0.552610 | 0.001275 | 0.001366 | 0.001166 |
| tuple_traits__maybe_variadic.test | RUN | 0.204658 | 0.561389 | 0.594732 | 0.001276 | 0.001172 | 0.000989 |
| tuple_traits__no_variadic.test | RUN | 0.231668 | 0.577496 | 0.649761 | 0.001165 | 0.001439 | 0.001215 |
| transform_view.test | RUN | 0.318315 | 0.982685 | 1.026691 | 0.001238 | 0.001293 | 0.001107 |
| identity_view.test | RUN | 0.295736 | 0.908330 | 0.970668 | 0.001406 | 0.001433 | 0.001309 |
| vector_comparison.test | RUN | 0.187204 | 0.484746 | 0.603295 | 0.001130 | 0.001328 | 0.001233 |
| vector_construction.test | RUN | 0.181803 | 0.441249 | 0.532261 | 0.001165 | 0.001452 | 0.001223 |
| vector_conversion.test | RUN | 0.495239 | 2.065126 | 2.439532 | 0.001413 | 0.001270 | 0.001088 |
| vector_copy.test | RUN | 0.263273 | 0.878387 | 1.011186 | 0.001294 | 0.001270 | 0.001241 |
| vector_iterator.test | RUN | 0.183421 | 0.480449 | 0.533183 | 0.001296 | 0.001364 | 0.001240 |
| vector_make.test | RUN | 0.193150 | 0.494090 | 0.574526 | 0.001202 | 0.001197 | 0.001144 |
| vector_misc.test | RUN | 0.242619 | 0.603455 | 0.738869 | 0.001248 | 0.001252 | 0.001085 |
| vector_move.test | RUN | 0.188075 | 0.494023 | 0.544299 | 0.001038 | 0.001328 | 0.001224 |
| vector_mutate.test | RUN | 0.170520 | 0.400800 | 0.478309 | 0.001314 | 0.001409 | 0.001082 |
| vector_n.test | RUN | 0.210367 | 0.505041 | 0.639474 | 0.001360 | 0.001275 | 0.001285 |
| vector_nest.test | RUN | 0.738799 | 3.390468 | 3.659921 | 0.001522 | 0.001216 | 0.001140 |
| vector_hash.test | RUN | 0.243969 | 0.892693 | 0.727236 | 0.001058 | 0.001392 | 0.001142 |
| vector_tie.test | RUN | 0.179810 | 0.437897 | 0.534712 | 0.001360 | 0.001125 | 0.001172 |
| vector_traits__maybe_variadic.test | RUN | 0.194547 | 0.532997 | 0.535284 | 0.001447 | 0.001455 | 0.001173 |
| vector_traits__no_variadic.test | RUN | 0.206860 | 0.546702 | 0.582954 | 0.001293 | 0.001234 | 0.001083 |
| vector_value_at.test | RUN | 0.172480 | 0.398459 | 0.484433 | 0.001398 | 0.001259 | 0.001118 |
| zip_view.test | RUN | 0.360645 | 0.979438 | 1.279272 | 0.001345 | 0.001388 | 0.001036 |
| zip_view2.test | RUN | 0.285802 | 0.773560 | 0.987250 | 0.001313 | 0.001236 | 0.001179 |
| zip_view_ignore.test | RUN | 0.267467 | 0.702351 | 0.836943 | 0.001106 | 0.001173 | 0.001284 |
| repetitive_view.test | RUN | 0.454308 | 1.283032 | 1.643342 | 0.001471 | 0.001326 | 0.001176 |
| deduce_sequence.test | RUN | 0.223392 | 0.545525 | 0.703556 | 0.001177 | 0.001432 | 0.001203 |
| adapt_adt_named.test | RUN | 0.260159 | 0.787440 | 0.845548 | 0.001305 | 0.001282 | 0.001198 |
| adapt_adt_named_empty.test | RUN | 0.226926 | 0.613899 | 0.679732 | 0.001194 | 0.001330 | 0.001221 |
| adapt_adt.test | RUN | 0.305386 | 1.032456 | 1.007922 | 0.001427 | 0.001217 | 0.001161 |
| adapt_adt_empty.test | RUN | 0.230083 | 0.607019 | 0.703353 | 0.001288 | 0.001276 | 0.001102 |
| adapt_assoc_adt_named.test | RUN | 0.300836 | 0.799416 | 0.912128 | 0.001225 | 0.001386 | 0.001318 |
| adapt_assoc_adt_named_empty.test | RUN | 0.230836 | 0.623152 | 0.694586 | 0.001303 | 0.001169 | 0.001168 |
| adapt_assoc_adt.test | RUN | 0.303941 | 0.832755 | 0.970317 | 0.001295 | 0.001289 | 0.001108 |
| adapt_assoc_adt_empty.test | RUN | 0.229634 | 0.618411 | 0.689687 | 0.001360 | 0.001416 | 0.001233 |
| adapt_assoc_struct_named.test | RUN | 0.292372 | 0.798613 | 0.897478 | 0.001223 | 0.001344 | 0.001094 |
| adapt_assoc_struct_named_empty.test | RUN | 0.231472 | 0.616601 | 0.687305 | 0.001258 | 0.001284 | 0.001180 |
| adapt_assoc_struct.test | RUN | 0.266032 | 0.740014 | 0.834426 | 0.001212 | 0.001248 | 0.001159 |
| adapt_assoc_struct_empty.test | RUN | 0.225675 | 0.607569 | 0.713939 | 0.001221 | 0.001452 | 0.001103 |
| adapt_assoc_tpl_adt.test | RUN | 0.312642 | 0.850092 | 0.972990 | 0.001272 | 0.001215 | 0.001190 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.232551 | 0.620354 | 0.681284 | 0.001215 | 0.001238 | 0.001161 |
| adapt_assoc_tpl_struct.test | RUN | 0.255928 | 0.719514 | 0.814156 | 0.001352 | 0.001345 | 0.001242 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.226969 | 0.608855 | 0.736483 | 0.001159 | 0.001335 | 0.001100 |
| adapt_struct_named.test | RUN | 0.262441 | 0.748494 | 0.821741 | 0.001357 | 0.001235 | 0.001144 |
| adapt_struct_named_empty.test | RUN | 0.233325 | 0.621208 | 0.702318 | 0.001229 | 0.001280 | 0.001234 |
| adapt_struct.test | RUN | 0.286263 | 0.851498 | 0.926481 | 0.001481 | 0.001270 | 0.001156 |
| adapt_struct_empty.test | RUN | 0.227556 | 0.615250 | 0.679217 | 0.001298 | 0.001264 | 0.001138 |
| adapt_tpl_adt.test | RUN | 0.302403 | 1.002565 | 0.968110 | 0.001288 | 0.001295 | 0.001181 |
| adapt_tpl_adt_empty.test | RUN | 0.230919 | 0.631325 | 0.683926 | 0.001468 | 0.001277 | 0.001123 |
| adapt_tpl_struct.test | RUN | 0.242004 | 0.707412 | 0.752149 | 0.001571 | 0.001248 | 0.001177 |
| adapt_tpl_struct_empty.test | RUN | 0.229963 | 0.618464 | 0.693753 | 0.001292 | 0.001215 | 0.001130 |
| adt_attribute_proxy.test | RUN | 0.255653 | 0.614150 | 0.728122 | 0.001222 | 0.001324 | 0.001116 |
| define_struct.test | RUN | 0.310272 | 0.861589 | 0.981393 | 0.001416 | 0.001305 | 0.001069 |
| define_struct_empty.test | RUN | 0.275899 | 0.698476 | 0.791473 | 0.001437 | 0.001140 | 0.001363 |
| define_struct_move.test | RUN | 0.170583 | 0.381625 | 0.463304 | 0.001347 | 0.001236 | 0.001220 |
| define_struct_inline.test | RUN | 0.335545 | 1.017500 | 1.103302 | 0.001319 | 0.001584 | 0.001140 |
| define_struct_inline_empty.test | RUN | 0.268770 | 0.711038 | 0.782320 | 0.001238 | 0.001166 | 0.001102 |
| define_struct_inline_move.test | RUN | 0.176404 | 0.387081 | 0.475919 | 0.001302 | 0.001336 | 0.001088 |
| define_assoc_struct.test | RUN | 0.304242 | 0.801357 | 0.940056 | 0.001269 | 0.001202 | 0.001143 |
| define_assoc_struct_empty.test | RUN | 0.270139 | 0.685790 | 0.807393 | 0.001262 | 0.001266 | 0.001111 |
| define_assoc_struct_move.test | RUN | 0.178718 | 0.383076 | 0.468823 | 0.001311 | 0.001208 | 0.001063 |
| define_tpl_struct.test | RUN | 0.305980 | 0.819501 | 0.910670 | 0.001310 | 0.001112 | 0.001252 |
| define_tpl_struct_empty.test | RUN | 0.273404 | 0.691350 | 0.814657 | 0.001273 | 0.001286 | 0.001119 |
| define_tpl_struct_move.test | RUN | 0.174416 | 0.390324 | 0.469501 | 0.001138 | 0.001220 | 0.001097 |
| define_tpl_struct_inline.test | RUN | 0.312847 | 0.946731 | 1.021077 | 0.001494 | 0.001291 | 0.001146 |
| define_tpl_struct_inline_empty.test | RUN | 0.273735 | 0.695918 | 0.794650 | 0.001421 | 0.001143 | 0.001168 |
| define_tpl_struct_inline_move.test | RUN | 0.173849 | 0.391604 | 0.475187 | 0.001189 | 0.001157 | 0.001233 |
| define_assoc_tpl_struct.test | RUN | 0.295438 | 0.820942 | 0.939240 | 0.001300 | 0.001351 | 0.001099 |
| define_assoc_tpl_struct_empty.test | RUN | 0.268684 | 0.686101 | 0.805654 | 0.001233 | 0.001136 | 0.001080 |
| define_assoc_tpl_struct_move.test | RUN | 0.177125 | 0.392071 | 0.474713 | 0.001142 | 0.001188 | 0.001211 |
| std_tuple.test | RUN | 0.184314 | 0.443035 | 0.525954 | 0.001321 | 0.001317 | 0.001263 |
| std_tuple_iterator.test | RUN | 0.185614 | 0.458869 | 0.529352 | 0.001404 | 0.001416 | 0.001140 |
| ref_vector.test | RUN | 0.201505 | 0.465134 | 0.558823 | 0.001202 | 0.001354 | 0.001140 |
| flatten_view.test | RUN | 0.223243 | 0.584344 | 0.677818 | 0.001374 | 0.001198 | 0.001216 |
| github-159.test | COMPILE | 0.096787 | 0.212016 | 0.250663 | — | — | — |
| github-176.test | RUN | 0.206975 | 0.525420 | 0.571899 | 0.001389 | 0.001218 | 0.001127 |
| size.test | COMPILE | 0.173468 | 0.364023 | 0.446993 | — | — | — |
| fused.test | RUN | 0.235984 | 0.555722 | 0.655808 | 0.001238 | 0.001163 | 0.001129 |
| fused_function_object.test | RUN | 0.175511 | 0.416824 | 0.501639 | 0.001417 | 0.001158 | 0.001189 |
| fused_procedure.test | RUN | 0.229702 | 0.531273 | 0.629380 | 0.001331 | 0.001149 | 0.001189 |
| unfused.test | RUN | 0.187412 | 0.435414 | 0.524673 | 0.001356 | 0.001174 | 0.001177 |
| unfused_typed.test | RUN | 0.189769 | 0.474468 | 0.538299 | 0.001296 | 0.001233 | 0.001156 |
| make_fused.test | RUN | 0.245244 | 0.555784 | 0.662811 | 0.001304 | 0.001162 | 0.001130 |
| make_fused_function_object.test | RUN | 0.179883 | 0.412299 | 0.508003 | 0.001311 | 0.001115 | 0.001135 |
| make_fused_procedure.test | RUN | 0.231344 | 0.527795 | 0.639416 | 0.001502 | 0.001306 | 0.001239 |
| make_unfused.test | RUN | 0.182296 | 0.429900 | 0.518957 | 0.001478 | 0.001232 | 0.001137 |
| invoke.test | RUN | 0.465543 | 1.552482 | 1.780041 | 0.001278 | 0.001192 | 0.001240 |
| invoke_function_object.test | RUN | 0.234378 | 0.556309 | 0.662345 | 0.001317 | 0.001280 | 0.001223 |
| invoke_procedure.test | RUN | 0.367946 | 1.152727 | 1.377732 | 0.001133 | 0.001376 | 0.001053 |
| swap.test | RUN | 0.276588 | 0.710322 | 0.821712 | 0.001163 | 0.001302 | 0.001241 |
| is_sequence.test | COMPILE | 0.045476 | 0.099002 | 0.104581 | — | — | — |
| is_view.test | COMPILE | 0.047276 | 0.095690 | 0.106722 | — | — | — |
| pair_deque.test | COMPILE | 0.100261 | 0.225403 | 0.250160 | — | — | — |
| pair_list.test | COMPILE | 0.097656 | 0.216640 | 0.251117 | — | — | — |
| pair_map.test | COMPILE | 0.102246 | 0.228086 | 0.264465 | — | — | — |
| pair_set.test | COMPILE | 0.104587 | 0.223638 | 0.257165 | — | — | — |
| pair_vector.test | COMPILE | 0.101730 | 0.223630 | 0.250445 | — | — | — |
| pair_nest.test | COMPILE | 0.041522 | 0.089062 | 0.098183 | — | — | — |
| index_sequence.test | COMPILE | 0.034654 | 0.062793 | 0.074706 | — | — | — |
| and.test | COMPILE | 0.026026 | 0.046467 | 0.052692 | — | — | — |
| tag_of.test | COMPILE | 0.045795 | 0.092653 | 0.100441 | — | — | — |
| unused.test | COMPILE | 0.024195 | 0.060173 | 0.063301 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.045335 | 0.096585 | 0.098924 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.039357 | 0.083568 | 0.083529 | — | — | — |
| quick.test | RUN | 0.134073 | 0.307476 | 0.323839 | 0.000422 | 0.000855 | 0.000867 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.995×, 0.993× | 0.988× |
| clang | 1.006× | 1.009×, 1.004× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000795s | 0.000794s | 0.000803s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000825s | 0.000770s | 0.000823s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000814s | 0.000791s | 0.000839s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000792s | 0.000806s | 0.000834s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000792s | 0.000833s | 0.000835s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000807s | 0.000792s | 0.000803s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000777s | 0.000792s | 0.000829s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000806s | 0.000824s | 0.000823s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000802s | 0.000833s | 0.000801s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000795s | 0.000801s | 0.000827s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000794s | 0.000800s | 0.000829s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000820s | 0.000789s | 0.000831s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000796s | 0.000801s | 0.000822s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000817s | 0.000800s | 0.000828s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000809s | 0.000834s | 0.000826s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000824s | 0.000794s | 0.000818s | byte equality observed |
| adapt_struct.test | 10 | 0.000803s | 0.000804s | 0.000834s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000802s | 0.000795s | 0.000840s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000798s | 0.000803s | 0.000811s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000805s | 0.000793s | 0.000792s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000833s | 0.000783s | 0.000820s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000795s | 0.000794s | 0.000808s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000798s | 0.000807s | 0.000788s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000811s | 0.000809s | 0.000806s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000805s | 0.000768s | 0.000772s | byte equality observed |
| all.test | 10 | 0.000787s | 0.000775s | 0.000816s | byte equality observed |
| any.test | 10 | 0.000789s | 0.000774s | 0.000799s | byte equality observed |
| array.test | 10 | 0.000788s | 0.000777s | 0.000792s | byte equality observed |
| as_deque.test | 10 | 0.000796s | 0.000779s | 0.000777s | byte equality observed |
| as_list.test | 10 | 0.000822s | 0.000807s | 0.000799s | byte equality observed |
| as_map.test | 10 | 0.000818s | 0.000802s | 0.000835s | byte equality observed |
| as_map_assoc.test | 10 | 0.000809s | 0.000795s | 0.000834s | byte equality observed |
| as_set.test | 10 | 0.000825s | 0.000815s | 0.000834s | byte equality observed |
| as_vector.test | 10 | 0.000824s | 0.000803s | 0.000835s | byte equality observed |
| back_extended_deque.test | 10 | 0.000757s | 0.000767s | 0.000814s | byte equality observed |
| boost_array.test | 10 | 0.000792s | 0.000760s | 0.000777s | byte equality observed |
| boost_tuple.test | 10 | 0.000833s | 0.000789s | 0.000824s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000788s | 0.000778s | 0.000808s | byte equality observed |
| clear.test | 10 | 0.000797s | 0.000797s | 0.000800s | byte equality observed |
| cons.test | 10 | 0.000803s | 0.000799s | 0.000819s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000808s | 0.000792s | 0.000836s | byte equality observed |
| convert_deque.test | 10 | 0.000800s | 0.000797s | 0.000806s | byte equality observed |
| convert_list.test | 10 | 0.000810s | 0.000775s | 0.000809s | byte equality observed |
| convert_std_pair.test | 10 | 0.000793s | 0.000771s | 0.000809s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000772s | 0.000786s | 0.000805s | byte equality observed |
| convert_vector.test | 10 | 0.000774s | 0.000762s | 0.000813s | byte equality observed |
| copy.test | 10 | 0.000770s | 0.000783s | 0.000814s | byte equality observed |
| count.test | 10 | 0.000804s | 0.000764s | 0.000812s | byte equality observed |
| count_if.test | 10 | 0.000799s | 0.000786s | 0.000793s | byte equality observed |
| deduce_sequence.test | 10 | 0.000795s | 0.000794s | 0.000811s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000801s | 0.000789s | 0.000824s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000780s | 0.000827s | 0.000822s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000786s | 0.000833s | 0.000796s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000798s | 0.000817s | 0.000793s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000800s | 0.000800s | 0.000757s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000778s | 0.000803s | 0.000801s | byte equality observed |
| define_struct.test | 10 | 0.000805s | 0.000825s | 0.000809s | byte equality observed |
| define_struct_empty.test | 10 | 0.000801s | 0.000836s | 0.000779s | byte equality observed |
| define_struct_inline.test | 10 | 0.000810s | 0.000795s | 0.000818s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000825s | 0.000792s | 0.000819s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000780s | 0.000774s | 0.000785s | byte equality observed |
| define_struct_move.test | 10 | 0.000794s | 0.000791s | 0.000762s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000808s | 0.000828s | 0.000837s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000785s | 0.000794s | 0.000807s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000814s | 0.000809s | 0.000813s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000807s | 0.000820s | 0.000806s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000807s | 0.000764s | 0.000772s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000796s | 0.000763s | 0.000799s | byte equality observed |
| deque_comparison.test | 10 | 0.000773s | 0.000793s | 0.000757s | byte equality observed |
| deque_construction.test | 10 | 0.000777s | 0.000810s | 0.000787s | byte equality observed |
| deque_copy.test | 10 | 0.000793s | 0.000788s | 0.000777s | byte equality observed |
| deque_hash.test | 10 | 0.000777s | 0.000791s | 0.000802s | byte equality observed |
| deque_iterator.test | 10 | 0.000792s | 0.000762s | 0.000828s | byte equality observed |
| deque_make.test | 10 | 0.000801s | 0.000760s | 0.000784s | byte equality observed |
| deque_misc.test | 10 | 0.000800s | 0.000794s | 0.000808s | byte equality observed |
| deque_move.test | 10 | 0.000804s | 0.000772s | 0.000814s | byte equality observed |
| deque_mutate.test | 10 | 0.000785s | 0.000823s | 0.000802s | byte equality observed |
| deque_nest.test | 10 | 0.000786s | 0.000797s | 0.000783s | byte equality observed |
| deque_tie.test | 10 | 0.000796s | 0.000785s | 0.000784s | byte equality observed |
| deque_value_at.test | 10 | 0.000810s | 0.000810s | 0.000788s | byte equality observed |
| erase.test | 10 | 0.000826s | 0.000816s | 0.000814s | byte equality observed |
| erase_key.test | 10 | 0.000841s | 0.000857s | 0.000832s | byte equality observed |
| filter.test | 10 | 0.000814s | 0.000809s | 0.000791s | byte equality observed |
| filter_if.test | 10 | 0.000832s | 0.000796s | 0.000828s | byte equality observed |
| filter_view.test | 10 | 0.000804s | 0.000814s | 0.000831s | byte equality observed |
| find.test | 10 | 0.000813s | 0.000778s | 0.000814s | byte equality observed |
| find_if.test | 10 | 0.000801s | 0.000793s | 0.000822s | byte equality observed |
| flatten.test | 10 | 0.000802s | 0.000800s | 0.000790s | byte equality observed |
| flatten_view.test | 10 | 0.000813s | 0.000809s | 0.000803s | byte equality observed |
| fold.test | 10 | 0.000835s | 0.000807s | 0.000821s | byte equality observed |
| for_each.test | 10 | 0.000816s | 0.000810s | 0.000827s | byte equality observed |
| front_extended_deque.test | 10 | 0.000811s | 0.000780s | 0.000818s | byte equality observed |
| fused.test | 10 | 0.000779s | 0.000759s | 0.000800s | byte equality observed |
| fused_function_object.test | 10 | 0.000801s | 0.000796s | 0.000792s | byte equality observed |
| fused_procedure.test | 10 | 0.000796s | 0.000778s | 0.000784s | byte equality observed |
| github-176.test | 10 | 0.000778s | 0.000768s | 0.000767s | byte equality observed |
| hash.test | 10 | 0.000775s | 0.000782s | 0.000796s | byte equality observed |
| identity_view.test | 10 | 0.000795s | 0.000824s | 0.000793s | byte equality observed |
| insert.test | 10 | 0.000826s | 0.000847s | 0.000810s | byte equality observed |
| insert_range.test | 10 | 0.000830s | 0.000836s | 0.000809s | byte equality observed |
| invoke.test | 10 | 0.000781s | 0.000807s | 0.000787s | byte equality observed |
| invoke_function_object.test | 10 | 0.000784s | 0.000789s | 0.000789s | byte equality observed |
| invoke_procedure.test | 10 | 0.000790s | 0.000772s | 0.000772s | byte equality observed |
| io.test | 10 | 0.000876s | 0.000867s | 0.000892s | byte equality observed |
| iter_fold.test | 10 | 0.000785s | 0.000787s | 0.000778s | byte equality observed |
| iterator_range.test | 10 | 0.000796s | 0.000830s | 0.000807s | byte equality observed |
| join.test | 10 | 0.000791s | 0.000760s | 0.000807s | byte equality observed |
| joint_view.test | 10 | 0.000838s | 0.000815s | 0.000816s | byte equality observed |
| list_comparison.test | 10 | 0.000784s | 0.000771s | 0.000784s | byte equality observed |
| list_construction.test | 10 | 0.000774s | 0.000788s | 0.000777s | byte equality observed |
| list_copy.test | 10 | 0.000793s | 0.000802s | 0.000792s | byte equality observed |
| list_hash.test | 10 | 0.000795s | 0.000774s | 0.000775s | byte equality observed |
| list_iterator.test | 10 | 0.000783s | 0.000776s | 0.000800s | byte equality observed |
| list_make.test | 10 | 0.000800s | 0.000788s | 0.000783s | byte equality observed |
| list_misc.test | 10 | 0.000787s | 0.000767s | 0.000791s | byte equality observed |
| list_mutate.test | 10 | 0.000779s | 0.000788s | 0.000759s | byte equality observed |
| list_nest.test | 10 | 0.000793s | 0.000800s | 0.000768s | byte equality observed |
| list_tie.test | 10 | 0.000782s | 0.000779s | 0.000780s | byte equality observed |
| list_value_at.test | 10 | 0.000787s | 0.000782s | 0.000796s | byte equality observed |
| make_fused.test | 10 | 0.000786s | 0.000782s | 0.000800s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000796s | 0.000757s | 0.000795s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000754s | 0.000781s | 0.000799s | byte equality observed |
| make_list.test | 10 | 0.000799s | 0.000792s | 0.000789s | byte equality observed |
| make_unfused.test | 10 | 0.000785s | 0.000771s | 0.000801s | byte equality observed |
| make_vector.test | 10 | 0.000807s | 0.000798s | 0.000804s | byte equality observed |
| map.test | 10 | 0.000813s | 0.000795s | 0.000800s | byte equality observed |
| map_comparison.test | 10 | 0.000786s | 0.000758s | 0.000760s | byte equality observed |
| map_construction.test | 10 | 0.000788s | 0.000777s | 0.000784s | byte equality observed |
| map_copy.test | 10 | 0.000782s | 0.000812s | 0.000806s | byte equality observed |
| map_misc.test | 10 | 0.000805s | 0.000768s | 0.000785s | byte equality observed |
| map_move.test | 10 | 0.000799s | 0.000805s | 0.000812s | byte equality observed |
| map_mutate.test | 10 | 0.000787s | 0.000793s | 0.000815s | byte equality observed |
| map_tie.test | 10 | 0.000801s | 0.000788s | 0.000798s | byte equality observed |
| move.test | 10 | 0.000815s | 0.000806s | 0.000778s | byte equality observed |
| nil.test | 10 | 0.000807s | 0.000805s | 0.000790s | byte equality observed |
| none.test | 10 | 0.000798s | 0.000782s | 0.000802s | byte equality observed |
| nview.test | 10 | 0.000800s | 0.000793s | 0.000777s | byte equality observed |
| pop_back.test | 10 | 0.000819s | 0.000813s | 0.000806s | byte equality observed |
| pop_front.test | 10 | 0.000825s | 0.000822s | 0.000815s | byte equality observed |
| push_back.test | 10 | 0.000816s | 0.000807s | 0.000814s | byte equality observed |
| push_front.test | 10 | 0.000832s | 0.000815s | 0.000822s | byte equality observed |
| quick.test | 10 | 0.000363s | 0.000765s | 0.000792s | byte equality observed |
| ref_vector.test | 10 | 0.000778s | 0.000791s | 0.000793s | byte equality observed |
| remove.test | 10 | 0.000811s | 0.000800s | 0.000806s | byte equality observed |
| remove_if.test | 10 | 0.000803s | 0.000795s | 0.000809s | byte equality observed |
| repetitive_view.test | 10 | 0.000803s | 0.000776s | 0.000787s | byte equality observed |
| replace.test | 10 | 0.000810s | 0.000811s | 0.000791s | byte equality observed |
| replace_if.test | 10 | 0.000826s | 0.000819s | 0.000837s | byte equality observed |
| reverse.test | 10 | 0.000839s | 0.000804s | 0.000828s | byte equality observed |
| reverse_fold.test | 10 | 0.000835s | 0.000786s | 0.000813s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000828s | 0.000783s | 0.000813s | byte equality observed |
| reverse_view.test | 10 | 0.000837s | 0.000815s | 0.000798s | byte equality observed |
| segmented_find.test | 10 | 0.000802s | 0.000787s | 0.000772s | byte equality observed |
| segmented_find_if.test | 10 | 0.000802s | 0.000762s | 0.000791s | byte equality observed |
| segmented_fold.test | 10 | 0.000814s | 0.000779s | 0.000781s | byte equality observed |
| segmented_for_each.test | 10 | 0.000825s | 0.000800s | 0.000820s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000819s | 0.000815s | 0.000806s | byte equality observed |
| set.test | 10 | 0.000824s | 0.000792s | 0.000824s | byte equality observed |
| single_view.test | 10 | 0.000803s | 0.000790s | 0.000824s | byte equality observed |
| std_array.test | 10 | 0.000780s | 0.000774s | 0.000804s | byte equality observed |
| std_pair.test | 10 | 0.000791s | 0.000799s | 0.000814s | byte equality observed |
| std_tuple.test | 10 | 0.000791s | 0.000788s | 0.000803s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000782s | 0.000783s | 0.000793s | byte equality observed |
| swap.test | 10 | 0.000804s | 0.000772s | 0.000811s | byte equality observed |
| transform.test | 10 | 0.000810s | 0.000765s | 0.000832s | byte equality observed |
| transform_view.test | 10 | 0.000828s | 0.000803s | 0.000813s | byte equality observed |
| tuple_comparison.test | 10 | 0.000804s | 0.000789s | 0.000776s | byte equality observed |
| tuple_construction.test | 10 | 0.000793s | 0.000807s | 0.000775s | byte equality observed |
| tuple_conversion.test | 10 | 0.000815s | 0.000836s | 0.000804s | byte equality observed |
| tuple_copy.test | 10 | 0.000804s | 0.000828s | 0.000798s | byte equality observed |
| tuple_element.test | 10 | 0.000778s | 0.000816s | 0.000777s | byte equality observed |
| tuple_hash.test | 10 | 0.000801s | 0.000783s | 0.000771s | byte equality observed |
| tuple_make.test | 10 | 0.000792s | 0.000805s | 0.000777s | byte equality observed |
| tuple_misc.test | 10 | 0.000784s | 0.000781s | 0.000776s | byte equality observed |
| tuple_mutate.test | 10 | 0.000803s | 0.000774s | 0.000791s | byte equality observed |
| tuple_nest.test | 10 | 0.000771s | 0.000790s | 0.000769s | byte equality observed |
| tuple_tie.test | 10 | 0.000786s | 0.000787s | 0.000793s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000779s | 0.000790s | 0.000798s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000805s | 0.000794s | 0.000810s | byte equality observed |
| unfused.test | 10 | 0.000818s | 0.000783s | 0.000808s | byte equality observed |
| unfused_typed.test | 10 | 0.000808s | 0.000790s | 0.000807s | byte equality observed |
| vector_comparison.test | 10 | 0.000803s | 0.000787s | 0.000821s | byte equality observed |
| vector_construction.test | 10 | 0.000800s | 0.000811s | 0.000808s | byte equality observed |
| vector_conversion.test | 10 | 0.000785s | 0.000808s | 0.000815s | byte equality observed |
| vector_copy.test | 10 | 0.000775s | 0.000771s | 0.000812s | byte equality observed |
| vector_hash.test | 10 | 0.000788s | 0.000782s | 0.000797s | byte equality observed |
| vector_iterator.test | 10 | 0.000794s | 0.000778s | 0.000788s | byte equality observed |
| vector_make.test | 10 | 0.000781s | 0.000802s | 0.000824s | byte equality observed |
| vector_misc.test | 10 | 0.000771s | 0.000795s | 0.000817s | byte equality observed |
| vector_move.test | 10 | 0.000806s | 0.000785s | 0.000810s | byte equality observed |
| vector_mutate.test | 10 | 0.000781s | 0.000782s | 0.000788s | byte equality observed |
| vector_n.test | 10 | 0.000787s | 0.000808s | 0.000793s | byte equality observed |
| vector_nest.test | 10 | 0.000812s | 0.000780s | 0.000814s | byte equality observed |
| vector_tie.test | 10 | 0.000802s | 0.000782s | 0.000779s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000783s | 0.000775s | 0.000791s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000783s | 0.000786s | 0.000794s | byte equality observed |
| vector_value_at.test | 10 | 0.000783s | 0.000767s | 0.000819s | byte equality observed |
| zip.test | 10 | 0.000774s | 0.000777s | 0.000800s | byte equality observed |
| zip2.test | 10 | 0.000773s | 0.000756s | 0.000790s | byte equality observed |
| zip_ignore.test | 10 | 0.000802s | 0.000779s | 0.000822s | byte equality observed |
| zip_view.test | 10 | 0.000800s | 0.000789s | 0.000779s | byte equality observed |
| zip_view2.test | 10 | 0.000809s | 0.000814s | 0.000809s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000776s | 0.000793s | 0.000772s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
