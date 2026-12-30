# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.278270 | 0.641770 | 0.808836 | 0.001061 | 0.001140 | 0.001180 |
| any.test | RUN | 0.271564 | 0.610226 | 0.767020 | 0.001176 | 0.001194 | 0.001396 |
| clear.test | RUN | 0.203232 | 0.574899 | 0.636753 | 0.001346 | 0.001335 | 0.001295 |
| copy.test | RUN | 0.171331 | 0.422737 | 0.516291 | 0.001433 | 0.001380 | 0.001204 |
| count.test | RUN | 0.190816 | 0.466706 | 0.568368 | 0.001171 | 0.001315 | 0.001231 |
| count_if.test | RUN | 0.177743 | 0.427278 | 0.519962 | 0.001121 | 0.001278 | 0.001261 |
| erase.test | RUN | 0.257635 | 0.777562 | 0.860538 | 0.001112 | 0.001427 | 0.001112 |
| erase_key.test | RUN | 0.249471 | 0.770285 | 0.812848 | 0.001236 | 0.001280 | 0.001255 |
| filter.test | RUN | 0.223760 | 0.644960 | 0.740477 | 0.001218 | 0.001584 | 0.001299 |
| filter_if.test | RUN | 0.250366 | 0.763551 | 0.868897 | 0.001231 | 0.001006 | 0.001206 |
| find.test | RUN | 0.215626 | 0.517679 | 0.654604 | 0.001138 | 0.001334 | 0.001195 |
| find_if.test | RUN | 0.206152 | 0.481205 | 0.602376 | 0.001214 | 0.001418 | 0.001272 |
| fold.test | RUN | 0.227650 | 0.595033 | 0.742330 | 0.001405 | 0.001361 | 0.001231 |
| for_each.test | RUN | 0.202672 | 0.538165 | 0.639056 | 0.001084 | 0.001476 | 0.001307 |
| insert.test | RUN | 0.298901 | 0.950867 | 1.049144 | 0.001239 | 0.001486 | 0.001204 |
| insert_range.test | RUN | 0.296039 | 0.950874 | 1.047115 | 0.001118 | 0.001294 | 0.001127 |
| iter_fold.test | RUN | 0.337542 | 0.904387 | 1.243272 | 0.001358 | 0.001448 | 0.001270 |
| move.test | RUN | 0.177929 | 0.435768 | 0.536278 | 0.001184 | 0.001421 | 0.001255 |
| none.test | RUN | 0.283073 | 0.623377 | 0.797050 | 0.001188 | 0.001384 | 0.001163 |
| pop_back.test | RUN | 0.279473 | 0.842840 | 0.923995 | 0.001385 | 0.001429 | 0.001189 |
| pop_front.test | RUN | 0.236309 | 0.682166 | 0.749307 | 0.001302 | 0.001362 | 0.001262 |
| push_back.test | RUN | 0.286885 | 0.970243 | 1.020653 | 0.001379 | 0.001447 | 0.001172 |
| push_front.test | RUN | 0.262772 | 0.803596 | 0.874109 | 0.001370 | 0.001504 | 0.001178 |
| remove.test | RUN | 0.294039 | 0.933167 | 1.009852 | 0.001190 | 0.001224 | 0.001297 |
| remove_if.test | RUN | 0.258388 | 0.761011 | 0.860812 | 0.001280 | 0.001285 | 0.001241 |
| replace.test | RUN | 0.246995 | 0.751426 | 0.804955 | 0.001257 | 0.001454 | 0.001234 |
| replace_if.test | RUN | 0.241594 | 0.749966 | 0.789011 | 0.001410 | 0.001516 | 0.001133 |
| reverse_fold.test | RUN | 0.374153 | 1.016218 | 1.348390 | 0.001188 | 0.001352 | 0.001175 |
| reverse_iter_fold.test | RUN | 0.379860 | 1.061247 | 1.425530 | 0.001248 | 0.001298 | 0.001187 |
| reverse.test | RUN | 0.242141 | 0.758086 | 0.817056 | 0.001354 | 0.001401 | 0.001209 |
| segmented_for_each.test | RUN | 0.409056 | 1.437843 | 1.654979 | 0.001223 | 0.001315 | 0.001281 |
| segmented_find.test | RUN | 0.250169 | 0.750438 | 0.939733 | 0.001146 | 0.001455 | 0.001374 |
| segmented_find_if.test | RUN | 0.261362 | 0.758723 | 0.926814 | 0.001280 | 0.001373 | 0.001269 |
| segmented_fold.test | RUN | 0.328727 | 1.002927 | 1.200545 | 0.001430 | 0.001359 | 0.001208 |
| transform.test | RUN | 0.255050 | 0.800420 | 0.867335 | 0.001414 | 0.001472 | 0.001379 |
| join.test | RUN | 0.191809 | 0.478141 | 0.598470 | 0.001166 | 0.001322 | 0.001494 |
| zip.test | RUN | 0.330032 | 0.904129 | 1.157836 | 0.001153 | 0.001495 | 0.001255 |
| zip2.test | RUN | 0.322898 | 0.868909 | 1.108739 | 0.001464 | 0.001236 | 0.001097 |
| zip_ignore.test | RUN | 0.240917 | 0.600901 | 0.731882 | 0.001329 | 0.001248 | 0.001274 |
| flatten.test | RUN | 0.213821 | 0.657302 | 0.748162 | 0.001284 | 0.001250 | 0.001423 |
| ticket-5490.test | COMPILE | 0.117191 | 0.286889 | 0.335734 | — | — | — |
| as_deque.test | RUN | 0.231056 | 0.629637 | 0.796409 | 0.001141 | 0.001476 | 0.001314 |
| as_list.test | RUN | 0.261712 | 0.790949 | 0.856976 | 0.001122 | 0.001278 | 0.001314 |
| as_map.test | RUN | 0.257286 | 0.774153 | 0.860783 | 0.001228 | 0.001346 | 0.001227 |
| as_map_assoc.test | RUN | 0.247466 | 0.715535 | 0.821563 | 0.001074 | 0.001351 | 0.001409 |
| as_set.test | RUN | 0.291390 | 0.901660 | 1.019443 | 0.001351 | 0.001228 | 0.001155 |
| as_vector.test | RUN | 0.260275 | 0.798127 | 0.876485 | 0.001227 | 0.001364 | 0.001382 |
| boost_tuple.test | RUN | 0.261982 | 0.791086 | 0.872813 | 0.001068 | 0.001197 | 0.001169 |
| boost_tuple_iterator.test | RUN | 0.175546 | 0.458219 | 0.527441 | 0.001365 | 0.001374 | 0.001381 |
| cons.test | RUN | 0.331104 | 0.902664 | 1.045755 | 0.001249 | 0.000948 | 0.001386 |
| convert_boost_tuple.test | RUN | 0.204673 | 0.688643 | 0.681913 | 0.001299 | 0.001295 | 0.001356 |
| convert_deque.test | RUN | 0.209119 | 0.670338 | 0.679711 | 0.001272 | 0.001450 | 0.001124 |
| convert_list.test | RUN | 0.208236 | 0.689867 | 0.681267 | 0.001112 | 0.001249 | 0.001081 |
| convert_std_pair.test | RUN | 0.215167 | 0.696678 | 0.703913 | 0.001339 | 0.001302 | 0.001183 |
| convert_std_tuple.test | RUN | 0.207758 | 0.674141 | 0.680882 | 0.001047 | 0.001168 | 0.001207 |
| convert_vector.test | RUN | 0.203982 | 0.685680 | 0.674336 | 0.001239 | 0.001347 | 0.001119 |
| filter_view.test | RUN | 0.252326 | 0.721390 | 0.817799 | 0.001190 | 0.001262 | 0.001235 |
| hash.test | RUN | 0.245936 | 0.643728 | 0.774419 | 0.001458 | 0.001485 | 0.001425 |
| io.test | RUN | 0.273369 | 0.938130 | 0.945299 | 0.001350 | 0.001586 | 0.001479 |
| iterator_range.test | RUN | 0.236415 | 0.685844 | 0.769781 | 0.001252 | 0.001376 | 0.001174 |
| joint_view.test | RUN | 0.324924 | 1.161991 | 1.185178 | 0.001311 | 0.001142 | 0.001300 |
| list_comparison.test | RUN | 0.176203 | 0.468715 | 0.555959 | 0.001270 | 0.001242 | 0.001086 |
| list_construction.test | RUN | 0.180323 | 0.456228 | 0.540500 | 0.001223 | 0.001326 | 0.001119 |
| list_copy.test | RUN | 0.268588 | 0.846163 | 0.958330 | 0.001344 | 0.001226 | 0.001332 |
| list_iterator.test | RUN | 0.176553 | 0.452950 | 0.529910 | 0.000950 | 0.001423 | 0.001218 |
| list_hash.test | RUN | 0.236659 | 0.944727 | 0.776520 | 0.001336 | 0.001407 | 0.001216 |
| list_make.test | RUN | 0.189024 | 0.498190 | 0.598633 | 0.001299 | 0.001222 | 0.001196 |
| list_misc.test | RUN | 0.237147 | 0.603188 | 0.730331 | 0.001103 | 0.001250 | 0.001248 |
| list_mutate.test | RUN | 0.166721 | 0.405883 | 0.477538 | 0.001102 | 0.001228 | 0.001349 |
| list_nest.test | RUN | 0.332162 | 1.158089 | 1.346182 | 0.001097 | 0.001362 | 0.001149 |
| list_tie.test | RUN | 0.174519 | 0.464321 | 0.532785 | 0.001233 | 0.001272 | 0.001179 |
| list_value_at.test | RUN | 0.174112 | 0.421295 | 0.503899 | 0.001126 | 0.001251 | 0.001353 |
| deque_comparison.test | RUN | 0.180379 | 0.469591 | 0.592653 | 0.001107 | 0.001208 | 0.001248 |
| deque_construction.test | RUN | 0.179764 | 0.451263 | 0.552603 | 0.001239 | 0.001369 | 0.001248 |
| deque_copy.test | RUN | 0.255121 | 0.777638 | 0.891816 | 0.001214 | 0.000921 | 0.001236 |
| deque_iterator.test | RUN | 0.182520 | 0.487137 | 0.542407 | 0.001129 | 0.001355 | 0.001259 |
| deque_hash.test | RUN | 0.244096 | 0.891228 | 0.771108 | 0.001121 | 0.001545 | 0.001354 |
| deque_is_constructible.test | COMPILE | 0.096384 | 0.208311 | 0.250523 | — | — | — |
| deque_make.test | RUN | 0.186826 | 0.488144 | 0.562425 | 0.001426 | 0.001260 | 0.001326 |
| deque_misc.test | RUN | 0.236214 | 0.590889 | 0.701247 | 0.001096 | 0.001277 | 0.001177 |
| deque_move.test | RUN | 0.187293 | 0.512943 | 0.549064 | 0.001142 | 0.001353 | 0.001487 |
| deque_mutate.test | RUN | 0.165524 | 0.403497 | 0.475103 | 0.001132 | 0.001325 | 0.001145 |
| deque_nest.test | RUN | 0.489828 | 1.873638 | 2.130004 | 0.001211 | 0.001449 | 0.001426 |
| deque_tie.test | RUN | 0.170752 | 0.423348 | 0.514813 | 0.001293 | 0.001324 | 0.001102 |
| deque_value_at.test | RUN | 0.166917 | 0.425776 | 0.500064 | 0.001285 | 0.001151 | 0.001162 |
| front_extended_deque.test | RUN | 0.244260 | 0.599484 | 0.738256 | 0.001182 | 0.001360 | 0.001183 |
| back_extended_deque.test | RUN | 0.241684 | 0.608501 | 0.738286 | 0.001271 | 0.001399 | 0.001149 |
| make_list.test | RUN | 0.198895 | 0.508441 | 0.601911 | 0.001157 | 0.001430 | 0.001243 |
| make_vector.test | RUN | 0.188611 | 0.489790 | 0.560909 | 0.001180 | 0.001422 | 0.001391 |
| map.test | RUN | 0.261271 | 0.780721 | 0.843154 | 0.001170 | 0.001191 | 0.001216 |
| map_comparison.test | RUN | 0.185399 | 0.485466 | 0.568367 | 0.001114 | 0.001387 | 0.001144 |
| map_construction.test | RUN | 0.182245 | 0.472419 | 0.561788 | 0.001099 | 0.001318 | 0.001365 |
| map_copy.test | RUN | 0.218350 | 0.587408 | 0.701277 | 0.001117 | 0.001309 | 0.001314 |
| map_misc.test | RUN | 0.237368 | 0.607293 | 0.701267 | 0.001146 | 0.001268 | 0.001247 |
| map_move.test | RUN | 0.186700 | 0.507725 | 0.567248 | 0.001225 | 0.001378 | 0.001158 |
| map_mutate.test | RUN | 0.165194 | 0.404487 | 0.482517 | 0.001141 | 0.001134 | 0.001489 |
| map_tie.test | RUN | 0.170837 | 0.403380 | 0.503611 | 0.001129 | 0.001288 | 0.001363 |
| nil.test | RUN | 0.116170 | 0.278458 | 0.348568 | 0.001267 | 0.001352 | 0.001409 |
| nview.test | RUN | 0.230387 | 0.590304 | 0.715092 | 0.001176 | 0.001537 | 0.001463 |
| reverse_view.test | RUN | 0.306534 | 0.992531 | 1.079615 | 0.001191 | 0.001360 | 0.001459 |
| segmented_iterator_range.test | RUN | 0.355477 | 1.183157 | 1.350307 | 0.001293 | 0.001276 | 0.001538 |
| set.test | RUN | 0.223385 | 0.672710 | 0.762533 | 0.001340 | 0.001190 | 0.001320 |
| single_view.test | RUN | 0.215095 | 0.609359 | 0.688989 | 0.001199 | 0.001596 | 0.001262 |
| std_pair.test | RUN | 0.259615 | 0.781265 | 0.862813 | 0.001162 | 0.001275 | 0.001140 |
| boost_array.test | RUN | 0.218992 | 0.543931 | 0.654996 | 0.001157 | 0.001269 | 0.001233 |
| array.test | RUN | 0.212929 | 0.525766 | 0.622437 | 0.001295 | 0.001470 | 0.001280 |
| std_array.test | RUN | 0.218892 | 0.531819 | 0.628746 | 0.001254 | 0.001459 | 0.001256 |
| tuple_comparison.test | RUN | 0.193179 | 0.503747 | 0.597022 | 0.001159 | 0.001525 | 0.001283 |
| tuple_construction.test | RUN | 0.200012 | 0.512371 | 0.594465 | 0.001221 | 0.001249 | 0.001106 |
| tuple_conversion.test | RUN | 0.413205 | 1.600819 | 1.995450 | 0.000955 | 0.001274 | 0.001222 |
| tuple_copy.test | RUN | 0.286412 | 0.914772 | 1.043935 | 0.001187 | 0.001378 | 0.001095 |
| tuple_element.test | RUN | 0.175097 | 0.440442 | 0.555861 | 0.001185 | 0.001349 | 0.001462 |
| tuple_make.test | RUN | 0.197208 | 0.525135 | 0.616943 | 0.001229 | 0.001425 | 0.001169 |
| tuple_misc.test | RUN | 0.248245 | 0.635895 | 0.796467 | 0.001113 | 0.001268 | 0.001314 |
| tuple_mutate.test | RUN | 0.174604 | 0.431366 | 0.521034 | 0.001356 | 0.001374 | 0.001193 |
| tuple_nest.test | RUN | 0.685916 | 3.329693 | 3.778882 | 0.001360 | 0.001347 | 0.001386 |
| tuple_hash.test | RUN | 0.257015 | 0.937917 | 0.802349 | 0.001387 | 0.001489 | 0.001130 |
| tuple_tie.test | RUN | 0.184542 | 0.471089 | 0.563582 | 0.001106 | 0.001464 | 0.001187 |
| tuple_traits__maybe_variadic.test | RUN | 0.201815 | 0.579432 | 0.599311 | 0.001259 | 0.001580 | 0.001128 |
| tuple_traits__no_variadic.test | RUN | 0.222263 | 0.590792 | 0.664715 | 0.001268 | 0.001505 | 0.001354 |
| transform_view.test | RUN | 0.306000 | 0.962897 | 1.045335 | 0.001320 | 0.001373 | 0.001348 |
| identity_view.test | RUN | 0.290496 | 0.910920 | 1.007660 | 0.001114 | 0.001275 | 0.001319 |
| vector_comparison.test | RUN | 0.178077 | 0.480782 | 0.565685 | 0.001381 | 0.001264 | 0.001389 |
| vector_construction.test | RUN | 0.184210 | 0.448494 | 0.597969 | 0.001127 | 0.001409 | 0.001446 |
| vector_conversion.test | RUN | 0.496651 | 2.077229 | 2.516294 | 0.001354 | 0.001425 | 0.001354 |
| vector_copy.test | RUN | 0.281175 | 0.884705 | 1.024906 | 0.001156 | 0.001152 | 0.001446 |
| vector_iterator.test | RUN | 0.176391 | 0.484362 | 0.540732 | 0.001408 | 0.001226 | 0.001151 |
| vector_make.test | RUN | 0.187461 | 0.487699 | 0.578214 | 0.001272 | 0.001262 | 0.001389 |
| vector_misc.test | RUN | 0.236351 | 0.592792 | 0.720238 | 0.001206 | 0.001261 | 0.001251 |
| vector_move.test | RUN | 0.187523 | 0.509410 | 0.559888 | 0.001330 | 0.001242 | 0.001202 |
| vector_mutate.test | RUN | 0.166039 | 0.398678 | 0.534535 | 0.001205 | 0.001311 | 0.001177 |
| vector_n.test | RUN | 0.207702 | 0.500504 | 0.633894 | 0.001300 | 0.001279 | 0.001497 |
| vector_nest.test | RUN | 0.725457 | 3.442566 | 3.827882 | 0.001331 | 0.001412 | 0.001256 |
| vector_hash.test | RUN | 0.244155 | 0.904918 | 0.752029 | 0.001226 | 0.001155 | 0.001248 |
| vector_tie.test | RUN | 0.177425 | 0.452785 | 0.534461 | 0.001245 | 0.001442 | 0.001173 |
| vector_traits__maybe_variadic.test | RUN | 0.185430 | 0.493468 | 0.564728 | 0.001196 | 0.001284 | 0.001334 |
| vector_traits__no_variadic.test | RUN | 0.201144 | 0.558051 | 0.582572 | 0.001217 | 0.001222 | 0.001322 |
| vector_value_at.test | RUN | 0.170611 | 0.412597 | 0.498927 | 0.001159 | 0.001464 | 0.001314 |
| zip_view.test | RUN | 0.352659 | 1.006366 | 1.309232 | 0.001184 | 0.001323 | 0.001176 |
| zip_view2.test | RUN | 0.281777 | 0.782917 | 0.976632 | 0.001167 | 0.001223 | 0.001179 |
| zip_view_ignore.test | RUN | 0.258331 | 0.716787 | 0.865745 | 0.001041 | 0.001248 | 0.001413 |
| repetitive_view.test | RUN | 0.434665 | 1.297654 | 1.671799 | 0.001189 | 0.001344 | 0.001142 |
| deduce_sequence.test | RUN | 0.214148 | 0.552690 | 0.657277 | 0.001286 | 0.001404 | 0.001196 |
| adapt_adt_named.test | RUN | 0.260918 | 0.782231 | 0.897875 | 0.001139 | 0.001367 | 0.001087 |
| adapt_adt_named_empty.test | RUN | 0.230182 | 0.623428 | 0.715060 | 0.001249 | 0.001341 | 0.001427 |
| adapt_adt.test | RUN | 0.297787 | 1.030148 | 1.041133 | 0.001238 | 0.001398 | 0.001255 |
| adapt_adt_empty.test | RUN | 0.225517 | 0.627827 | 0.700883 | 0.001403 | 0.001352 | 0.001307 |
| adapt_assoc_adt_named.test | RUN | 0.288955 | 0.828057 | 0.926887 | 0.001158 | 0.001312 | 0.001243 |
| adapt_assoc_adt_named_empty.test | RUN | 0.224698 | 0.616546 | 0.703430 | 0.001312 | 0.001400 | 0.001501 |
| adapt_assoc_adt.test | RUN | 0.291996 | 0.838256 | 0.970564 | 0.001277 | 0.001146 | 0.001168 |
| adapt_assoc_adt_empty.test | RUN | 0.224220 | 0.618520 | 0.711893 | 0.001267 | 0.001278 | 0.001284 |
| adapt_assoc_struct_named.test | RUN | 0.286131 | 0.806741 | 0.892433 | 0.001144 | 0.001283 | 0.001203 |
| adapt_assoc_struct_named_empty.test | RUN | 0.230588 | 0.624550 | 0.690555 | 0.001252 | 0.001393 | 0.001226 |
| adapt_assoc_struct.test | RUN | 0.263118 | 0.750446 | 0.840401 | 0.001190 | 0.001447 | 0.001289 |
| adapt_assoc_struct_empty.test | RUN | 0.222931 | 0.605247 | 0.703812 | 0.001284 | 0.001312 | 0.001530 |
| adapt_assoc_tpl_adt.test | RUN | 0.305652 | 0.870734 | 0.987337 | 0.001187 | 0.001496 | 0.001255 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.233419 | 0.631333 | 0.706018 | 0.001280 | 0.001303 | 0.001412 |
| adapt_assoc_tpl_struct.test | RUN | 0.254116 | 0.737000 | 0.815836 | 0.001482 | 0.001430 | 0.001316 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.226185 | 0.618643 | 0.705321 | 0.001181 | 0.001288 | 0.001393 |
| adapt_struct_named.test | RUN | 0.257945 | 0.776796 | 0.823238 | 0.001312 | 0.001447 | 0.001292 |
| adapt_struct_named_empty.test | RUN | 0.231850 | 0.628091 | 0.697828 | 0.001170 | 0.001272 | 0.001389 |
| adapt_struct.test | RUN | 0.283992 | 0.853445 | 0.962018 | 0.001265 | 0.001387 | 0.001307 |
| adapt_struct_empty.test | RUN | 0.222110 | 0.628233 | 0.699661 | 0.001248 | 0.001307 | 0.001342 |
| adapt_tpl_adt.test | RUN | 0.295862 | 1.014585 | 0.999606 | 0.001109 | 0.001433 | 0.001161 |
| adapt_tpl_adt_empty.test | RUN | 0.229908 | 0.631581 | 0.704167 | 0.001205 | 0.001286 | 0.001298 |
| adapt_tpl_struct.test | RUN | 0.236659 | 0.697468 | 0.766352 | 0.001307 | 0.001436 | 0.001339 |
| adapt_tpl_struct_empty.test | RUN | 0.224945 | 0.636010 | 0.717709 | 0.001192 | 0.001232 | 0.001266 |
| adt_attribute_proxy.test | RUN | 0.251718 | 0.611407 | 0.744636 | 0.001198 | 0.001431 | 0.001403 |
| define_struct.test | RUN | 0.305384 | 0.861001 | 1.001130 | 0.001302 | 0.001366 | 0.001350 |
| define_struct_empty.test | RUN | 0.273358 | 0.697524 | 0.803273 | 0.001301 | 0.001452 | 0.001196 |
| define_struct_move.test | RUN | 0.174339 | 0.400254 | 0.477946 | 0.001195 | 0.001480 | 0.001353 |
| define_struct_inline.test | RUN | 0.328815 | 1.040429 | 1.133035 | 0.001240 | 0.001312 | 0.001396 |
| define_struct_inline_empty.test | RUN | 0.264898 | 0.698497 | 0.805713 | 0.001081 | 0.001211 | 0.001356 |
| define_struct_inline_move.test | RUN | 0.174121 | 0.404183 | 0.489319 | 0.001169 | 0.001256 | 0.001438 |
| define_assoc_struct.test | RUN | 0.294036 | 0.825998 | 0.944631 | 0.001363 | 0.001319 | 0.001269 |
| define_assoc_struct_empty.test | RUN | 0.270336 | 0.704434 | 0.819159 | 0.001156 | 0.001296 | 0.001365 |
| define_assoc_struct_move.test | RUN | 0.167134 | 0.391077 | 0.485174 | 0.001240 | 0.001481 | 0.001220 |
| define_tpl_struct.test | RUN | 0.294681 | 0.816833 | 0.951358 | 0.001175 | 0.001335 | 0.001227 |
| define_tpl_struct_empty.test | RUN | 0.268884 | 0.696125 | 0.811415 | 0.001236 | 0.001416 | 0.001097 |
| define_tpl_struct_move.test | RUN | 0.171474 | 0.400698 | 0.495547 | 0.001163 | 0.001236 | 0.001425 |
| define_tpl_struct_inline.test | RUN | 0.311055 | 0.965632 | 1.042402 | 0.001234 | 0.001236 | 0.001149 |
| define_tpl_struct_inline_empty.test | RUN | 0.266103 | 0.703976 | 0.816824 | 0.001282 | 0.001311 | 0.001340 |
| define_tpl_struct_inline_move.test | RUN | 0.169474 | 0.400832 | 0.481928 | 0.001163 | 0.001345 | 0.001242 |
| define_assoc_tpl_struct.test | RUN | 0.296854 | 0.830366 | 0.961317 | 0.001270 | 0.001533 | 0.001275 |
| define_assoc_tpl_struct_empty.test | RUN | 0.264687 | 0.711194 | 0.822610 | 0.001251 | 0.001647 | 0.001347 |
| define_assoc_tpl_struct_move.test | RUN | 0.172518 | 0.401529 | 0.484313 | 0.001268 | 0.001315 | 0.001372 |
| std_tuple.test | RUN | 0.176845 | 0.450577 | 0.535408 | 0.001101 | 0.001128 | 0.001157 |
| std_tuple_iterator.test | RUN | 0.180719 | 0.473661 | 0.537439 | 0.001166 | 0.001324 | 0.001412 |
| ref_vector.test | RUN | 0.197205 | 0.481215 | 0.583547 | 0.001340 | 0.001412 | 0.001381 |
| flatten_view.test | RUN | 0.209087 | 0.603422 | 0.705803 | 0.001474 | 0.001309 | 0.001215 |
| github-159.test | COMPILE | 0.095906 | 0.216247 | 0.252010 | — | — | — |
| github-176.test | RUN | 0.203778 | 0.533387 | 0.585628 | 0.001210 | 0.001296 | 0.001297 |
| size.test | COMPILE | 0.165925 | 0.373657 | 0.454355 | — | — | — |
| fused.test | RUN | 0.230642 | 0.559788 | 0.682175 | 0.001067 | 0.001520 | 0.001282 |
| fused_function_object.test | RUN | 0.173585 | 0.433016 | 0.513807 | 0.001178 | 0.001182 | 0.001366 |
| fused_procedure.test | RUN | 0.219422 | 0.532983 | 0.642992 | 0.000996 | 0.001270 | 0.001071 |
| unfused.test | RUN | 0.184125 | 0.444480 | 0.532162 | 0.001260 | 0.001332 | 0.001194 |
| unfused_typed.test | RUN | 0.184361 | 0.473368 | 0.550207 | 0.001220 | 0.001408 | 0.001358 |
| make_fused.test | RUN | 0.231917 | 0.561733 | 0.676678 | 0.001130 | 0.001341 | 0.001137 |
| make_fused_function_object.test | RUN | 0.173932 | 0.435969 | 0.510776 | 0.001288 | 0.001250 | 0.001191 |
| make_fused_procedure.test | RUN | 0.229542 | 0.536897 | 0.651881 | 0.001271 | 0.001417 | 0.001183 |
| make_unfused.test | RUN | 0.178768 | 0.435316 | 0.531569 | 0.001319 | 0.001511 | 0.001229 |
| invoke.test | RUN | 0.453734 | 1.595186 | 1.852199 | 0.001148 | 0.001205 | 0.001237 |
| invoke_function_object.test | RUN | 0.221830 | 0.569128 | 0.676301 | 0.001207 | 0.001299 | 0.001302 |
| invoke_procedure.test | RUN | 0.363814 | 1.182852 | 1.364280 | 0.001133 | 0.001180 | 0.001446 |
| swap.test | RUN | 0.269717 | 0.701214 | 0.864223 | 0.001294 | 0.001523 | 0.001296 |
| is_sequence.test | COMPILE | 0.043912 | 0.101441 | 0.108158 | — | — | — |
| is_view.test | COMPILE | 0.044383 | 0.100367 | 0.108691 | — | — | — |
| pair_deque.test | COMPILE | 0.097915 | 0.222719 | 0.280363 | — | — | — |
| pair_list.test | COMPILE | 0.096863 | 0.218998 | 0.281054 | — | — | — |
| pair_map.test | COMPILE | 0.100910 | 0.231399 | 0.267896 | — | — | — |
| pair_set.test | COMPILE | 0.102759 | 0.232529 | 0.267543 | — | — | — |
| pair_vector.test | COMPILE | 0.098310 | 0.224790 | 0.258431 | — | — | — |
| pair_nest.test | COMPILE | 0.038953 | 0.090384 | 0.100814 | — | — | — |
| index_sequence.test | COMPILE | 0.033522 | 0.062588 | 0.075213 | — | — | — |
| and.test | COMPILE | 0.024482 | 0.048449 | 0.053458 | — | — | — |
| tag_of.test | COMPILE | 0.043931 | 0.082491 | 0.102668 | — | — | — |
| unused.test | COMPILE | 0.023647 | 0.062473 | 0.062276 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.043028 | 0.096544 | 0.102427 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.032877 | 0.078158 | 0.097459 | — | — | — |
| quick.test | RUN | 0.126446 | 0.330944 | 0.335714 | 0.000390 | 0.000928 | 0.000910 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.005×, 1.001× | 0.995× |
| clang | 1.003× | 1.004×, 1.003× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000815s | 0.000786s | 0.000803s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000789s | 0.000801s | 0.000769s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000789s | 0.000809s | 0.000801s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000795s | 0.000803s | 0.000810s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000799s | 0.000816s | 0.000834s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000806s | 0.000782s | 0.000824s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000811s | 0.000816s | 0.000839s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000799s | 0.000825s | 0.000847s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000798s | 0.000809s | 0.000806s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000818s | 0.000799s | 0.000824s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000809s | 0.000795s | 0.000820s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000810s | 0.000803s | 0.000798s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000788s | 0.000814s | 0.000820s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000800s | 0.000780s | 0.000801s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000796s | 0.000793s | 0.000782s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000805s | 0.000800s | 0.000809s | byte equality observed |
| adapt_struct.test | 10 | 0.000805s | 0.000809s | 0.000797s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000780s | 0.000804s | 0.000808s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000813s | 0.000810s | 0.000820s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000811s | 0.000807s | 0.000845s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000823s | 0.000829s | 0.000800s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000811s | 0.000811s | 0.000837s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000810s | 0.000801s | 0.000804s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000822s | 0.000772s | 0.000811s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000807s | 0.000760s | 0.000765s | byte equality observed |
| all.test | 10 | 0.000816s | 0.000764s | 0.000788s | byte equality observed |
| any.test | 10 | 0.000795s | 0.000812s | 0.000768s | byte equality observed |
| array.test | 10 | 0.000775s | 0.000795s | 0.000771s | byte equality observed |
| as_deque.test | 10 | 0.000797s | 0.000806s | 0.000775s | byte equality observed |
| as_list.test | 10 | 0.000804s | 0.000798s | 0.000796s | byte equality observed |
| as_map.test | 10 | 0.000788s | 0.000797s | 0.000816s | byte equality observed |
| as_map_assoc.test | 10 | 0.000802s | 0.000795s | 0.000789s | byte equality observed |
| as_set.test | 10 | 0.000832s | 0.000824s | 0.000816s | byte equality observed |
| as_vector.test | 10 | 0.000827s | 0.000821s | 0.000809s | byte equality observed |
| back_extended_deque.test | 10 | 0.000791s | 0.000785s | 0.000777s | byte equality observed |
| boost_array.test | 10 | 0.000801s | 0.000775s | 0.000779s | byte equality observed |
| boost_tuple.test | 10 | 0.000807s | 0.000803s | 0.000817s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000781s | 0.000793s | 0.000812s | byte equality observed |
| clear.test | 10 | 0.000791s | 0.000795s | 0.000798s | byte equality observed |
| cons.test | 10 | 0.000837s | 0.000800s | 0.000823s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000789s | 0.000808s | 0.000791s | byte equality observed |
| convert_deque.test | 10 | 0.000796s | 0.000796s | 0.000781s | byte equality observed |
| convert_list.test | 10 | 0.000783s | 0.000796s | 0.000800s | byte equality observed |
| convert_std_pair.test | 10 | 0.000796s | 0.000761s | 0.000798s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000771s | 0.000773s | 0.000779s | byte equality observed |
| convert_vector.test | 10 | 0.000793s | 0.000770s | 0.000816s | byte equality observed |
| copy.test | 10 | 0.000794s | 0.000808s | 0.000800s | byte equality observed |
| count.test | 10 | 0.000782s | 0.000767s | 0.000786s | byte equality observed |
| count_if.test | 10 | 0.000798s | 0.000787s | 0.000766s | byte equality observed |
| deduce_sequence.test | 10 | 0.000789s | 0.000765s | 0.000797s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000831s | 0.000805s | 0.000788s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000805s | 0.000799s | 0.000797s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000796s | 0.000779s | 0.000803s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000806s | 0.000795s | 0.000803s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000808s | 0.000799s | 0.000833s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000787s | 0.000767s | 0.000768s | byte equality observed |
| define_struct.test | 10 | 0.000806s | 0.000787s | 0.000776s | byte equality observed |
| define_struct_empty.test | 10 | 0.000810s | 0.000816s | 0.000781s | byte equality observed |
| define_struct_inline.test | 10 | 0.000822s | 0.000819s | 0.000790s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000810s | 0.000817s | 0.000791s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000796s | 0.000765s | 0.000821s | byte equality observed |
| define_struct_move.test | 10 | 0.000784s | 0.000792s | 0.000801s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000794s | 0.000838s | 0.000817s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000812s | 0.000834s | 0.000824s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000811s | 0.000786s | 0.000790s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000817s | 0.000799s | 0.000780s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000774s | 0.000800s | 0.000783s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000802s | 0.000788s | 0.000785s | byte equality observed |
| deque_comparison.test | 10 | 0.000790s | 0.000779s | 0.000786s | byte equality observed |
| deque_construction.test | 10 | 0.000781s | 0.000778s | 0.000771s | byte equality observed |
| deque_copy.test | 10 | 0.000773s | 0.000794s | 0.000781s | byte equality observed |
| deque_hash.test | 10 | 0.000809s | 0.000806s | 0.000784s | byte equality observed |
| deque_iterator.test | 10 | 0.000777s | 0.000822s | 0.000787s | byte equality observed |
| deque_make.test | 10 | 0.000785s | 0.000809s | 0.000783s | byte equality observed |
| deque_misc.test | 10 | 0.000780s | 0.000788s | 0.000798s | byte equality observed |
| deque_move.test | 10 | 0.000789s | 0.000784s | 0.000807s | byte equality observed |
| deque_mutate.test | 10 | 0.000782s | 0.000789s | 0.000821s | byte equality observed |
| deque_nest.test | 10 | 0.000777s | 0.000772s | 0.000798s | byte equality observed |
| deque_tie.test | 10 | 0.000779s | 0.000787s | 0.000788s | byte equality observed |
| deque_value_at.test | 10 | 0.000765s | 0.000811s | 0.000770s | byte equality observed |
| erase.test | 10 | 0.000790s | 0.000796s | 0.000786s | byte equality observed |
| erase_key.test | 10 | 0.000786s | 0.000817s | 0.000803s | byte equality observed |
| filter.test | 10 | 0.000814s | 0.000824s | 0.000812s | byte equality observed |
| filter_if.test | 10 | 0.000821s | 0.000823s | 0.000831s | byte equality observed |
| filter_view.test | 10 | 0.000826s | 0.000819s | 0.000816s | byte equality observed |
| find.test | 10 | 0.000806s | 0.000802s | 0.000807s | byte equality observed |
| find_if.test | 10 | 0.000803s | 0.000797s | 0.000778s | byte equality observed |
| flatten.test | 10 | 0.000809s | 0.000789s | 0.000795s | byte equality observed |
| flatten_view.test | 10 | 0.000807s | 0.000791s | 0.000761s | byte equality observed |
| fold.test | 10 | 0.000795s | 0.000784s | 0.000788s | byte equality observed |
| for_each.test | 10 | 0.000801s | 0.000802s | 0.000793s | byte equality observed |
| front_extended_deque.test | 10 | 0.000801s | 0.000821s | 0.000806s | byte equality observed |
| fused.test | 10 | 0.000787s | 0.000755s | 0.000794s | byte equality observed |
| fused_function_object.test | 10 | 0.000784s | 0.000782s | 0.000794s | byte equality observed |
| fused_procedure.test | 10 | 0.000784s | 0.000819s | 0.000765s | byte equality observed |
| github-176.test | 10 | 0.000783s | 0.000764s | 0.000780s | byte equality observed |
| hash.test | 10 | 0.000798s | 0.000799s | 0.000784s | byte equality observed |
| identity_view.test | 10 | 0.000813s | 0.000823s | 0.000796s | byte equality observed |
| insert.test | 10 | 0.000817s | 0.000831s | 0.000790s | byte equality observed |
| insert_range.test | 10 | 0.000808s | 0.000813s | 0.000814s | byte equality observed |
| invoke.test | 10 | 0.000774s | 0.000780s | 0.000799s | byte equality observed |
| invoke_function_object.test | 10 | 0.000800s | 0.000799s | 0.000785s | byte equality observed |
| invoke_procedure.test | 10 | 0.000768s | 0.000775s | 0.000799s | byte equality observed |
| io.test | 10 | 0.000864s | 0.000869s | 0.000878s | byte equality observed |
| iter_fold.test | 10 | 0.000799s | 0.000783s | 0.000807s | byte equality observed |
| iterator_range.test | 10 | 0.000805s | 0.000795s | 0.000801s | byte equality observed |
| join.test | 10 | 0.000800s | 0.000781s | 0.000762s | byte equality observed |
| joint_view.test | 10 | 0.000825s | 0.000810s | 0.000807s | byte equality observed |
| list_comparison.test | 10 | 0.000791s | 0.000763s | 0.000762s | byte equality observed |
| list_construction.test | 10 | 0.000787s | 0.000785s | 0.000779s | byte equality observed |
| list_copy.test | 10 | 0.000794s | 0.000830s | 0.000793s | byte equality observed |
| list_hash.test | 10 | 0.000801s | 0.000815s | 0.000810s | byte equality observed |
| list_iterator.test | 10 | 0.000785s | 0.000787s | 0.000819s | byte equality observed |
| list_make.test | 10 | 0.000790s | 0.000803s | 0.000793s | byte equality observed |
| list_misc.test | 10 | 0.000773s | 0.000772s | 0.000790s | byte equality observed |
| list_mutate.test | 10 | 0.000803s | 0.000794s | 0.000778s | byte equality observed |
| list_nest.test | 10 | 0.000787s | 0.000783s | 0.000802s | byte equality observed |
| list_tie.test | 10 | 0.000759s | 0.000793s | 0.000787s | byte equality observed |
| list_value_at.test | 10 | 0.000785s | 0.000771s | 0.000793s | byte equality observed |
| make_fused.test | 10 | 0.000792s | 0.000781s | 0.000762s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000779s | 0.000804s | 0.000786s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000783s | 0.000804s | 0.000811s | byte equality observed |
| make_list.test | 10 | 0.000796s | 0.000768s | 0.000798s | byte equality observed |
| make_unfused.test | 10 | 0.000797s | 0.000773s | 0.000780s | byte equality observed |
| make_vector.test | 10 | 0.000777s | 0.000772s | 0.000799s | byte equality observed |
| map.test | 10 | 0.000813s | 0.000817s | 0.000826s | byte equality observed |
| map_comparison.test | 10 | 0.000778s | 0.000768s | 0.000785s | byte equality observed |
| map_construction.test | 10 | 0.000782s | 0.000807s | 0.000798s | byte equality observed |
| map_copy.test | 10 | 0.000776s | 0.000766s | 0.000812s | byte equality observed |
| map_misc.test | 10 | 0.000791s | 0.000769s | 0.000824s | byte equality observed |
| map_move.test | 10 | 0.000789s | 0.000801s | 0.000817s | byte equality observed |
| map_mutate.test | 10 | 0.000793s | 0.000786s | 0.000800s | byte equality observed |
| map_tie.test | 10 | 0.000781s | 0.000781s | 0.000770s | byte equality observed |
| move.test | 10 | 0.000781s | 0.000768s | 0.000804s | byte equality observed |
| nil.test | 10 | 0.000786s | 0.000768s | 0.000797s | byte equality observed |
| none.test | 10 | 0.000764s | 0.000771s | 0.000802s | byte equality observed |
| nview.test | 10 | 0.000793s | 0.000780s | 0.000783s | byte equality observed |
| pop_back.test | 10 | 0.000818s | 0.000833s | 0.000814s | byte equality observed |
| pop_front.test | 10 | 0.000821s | 0.000855s | 0.000797s | byte equality observed |
| push_back.test | 10 | 0.000821s | 0.000825s | 0.000834s | byte equality observed |
| push_front.test | 10 | 0.000824s | 0.000822s | 0.000811s | byte equality observed |
| quick.test | 10 | 0.000362s | 0.000749s | 0.000770s | byte equality observed |
| ref_vector.test | 10 | 0.000795s | 0.000789s | 0.000781s | byte equality observed |
| remove.test | 10 | 0.000816s | 0.000816s | 0.000805s | byte equality observed |
| remove_if.test | 10 | 0.000831s | 0.000809s | 0.000839s | byte equality observed |
| repetitive_view.test | 10 | 0.000769s | 0.000767s | 0.000764s | byte equality observed |
| replace.test | 10 | 0.000788s | 0.000792s | 0.000808s | byte equality observed |
| replace_if.test | 10 | 0.000808s | 0.000786s | 0.000842s | byte equality observed |
| reverse.test | 10 | 0.000811s | 0.000809s | 0.000802s | byte equality observed |
| reverse_fold.test | 10 | 0.000793s | 0.000779s | 0.000815s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000810s | 0.000810s | 0.000799s | byte equality observed |
| reverse_view.test | 10 | 0.000819s | 0.000841s | 0.000806s | byte equality observed |
| segmented_find.test | 10 | 0.000808s | 0.000790s | 0.000795s | byte equality observed |
| segmented_find_if.test | 10 | 0.000788s | 0.000786s | 0.000795s | byte equality observed |
| segmented_fold.test | 10 | 0.000806s | 0.000792s | 0.000797s | byte equality observed |
| segmented_for_each.test | 10 | 0.000796s | 0.000802s | 0.000799s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000820s | 0.000824s | 0.000815s | byte equality observed |
| set.test | 10 | 0.000833s | 0.000802s | 0.000793s | byte equality observed |
| single_view.test | 10 | 0.000792s | 0.000782s | 0.000782s | byte equality observed |
| std_array.test | 10 | 0.000775s | 0.000759s | 0.000762s | byte equality observed |
| std_pair.test | 10 | 0.000787s | 0.000813s | 0.000782s | byte equality observed |
| std_tuple.test | 10 | 0.000780s | 0.000810s | 0.000804s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000789s | 0.000774s | 0.000836s | byte equality observed |
| swap.test | 10 | 0.000783s | 0.000819s | 0.000785s | byte equality observed |
| transform.test | 10 | 0.000811s | 0.000798s | 0.000805s | byte equality observed |
| transform_view.test | 10 | 0.000815s | 0.000820s | 0.000802s | byte equality observed |
| tuple_comparison.test | 10 | 0.000775s | 0.000748s | 0.000799s | byte equality observed |
| tuple_construction.test | 10 | 0.000800s | 0.000784s | 0.000775s | byte equality observed |
| tuple_conversion.test | 10 | 0.000787s | 0.000800s | 0.000820s | byte equality observed |
| tuple_copy.test | 10 | 0.000786s | 0.000801s | 0.000806s | byte equality observed |
| tuple_element.test | 10 | 0.000788s | 0.000775s | 0.000777s | byte equality observed |
| tuple_hash.test | 10 | 0.000800s | 0.000802s | 0.000798s | byte equality observed |
| tuple_make.test | 10 | 0.000792s | 0.000811s | 0.000779s | byte equality observed |
| tuple_misc.test | 10 | 0.000782s | 0.000779s | 0.000774s | byte equality observed |
| tuple_mutate.test | 10 | 0.000779s | 0.000775s | 0.000803s | byte equality observed |
| tuple_nest.test | 10 | 0.000795s | 0.000778s | 0.000776s | byte equality observed |
| tuple_tie.test | 10 | 0.000765s | 0.000784s | 0.000795s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000795s | 0.000794s | 0.000786s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000795s | 0.000789s | 0.000788s | byte equality observed |
| unfused.test | 10 | 0.000804s | 0.000765s | 0.000801s | byte equality observed |
| unfused_typed.test | 10 | 0.000778s | 0.000767s | 0.000790s | byte equality observed |
| vector_comparison.test | 10 | 0.000761s | 0.000794s | 0.000787s | byte equality observed |
| vector_construction.test | 10 | 0.000770s | 0.000797s | 0.000790s | byte equality observed |
| vector_conversion.test | 10 | 0.000793s | 0.000785s | 0.000822s | byte equality observed |
| vector_copy.test | 10 | 0.000807s | 0.000793s | 0.000793s | byte equality observed |
| vector_hash.test | 10 | 0.000819s | 0.000801s | 0.000812s | byte equality observed |
| vector_iterator.test | 10 | 0.000794s | 0.000752s | 0.000797s | byte equality observed |
| vector_make.test | 10 | 0.000783s | 0.000794s | 0.000804s | byte equality observed |
| vector_misc.test | 10 | 0.000783s | 0.000803s | 0.000770s | byte equality observed |
| vector_move.test | 10 | 0.000792s | 0.000789s | 0.000802s | byte equality observed |
| vector_mutate.test | 10 | 0.000772s | 0.000788s | 0.000772s | byte equality observed |
| vector_n.test | 10 | 0.000782s | 0.000809s | 0.000798s | byte equality observed |
| vector_nest.test | 10 | 0.000779s | 0.000794s | 0.000796s | byte equality observed |
| vector_tie.test | 10 | 0.000798s | 0.000808s | 0.000805s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000794s | 0.000797s | 0.000804s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000795s | 0.000780s | 0.000795s | byte equality observed |
| vector_value_at.test | 10 | 0.000772s | 0.000778s | 0.000791s | byte equality observed |
| zip.test | 10 | 0.000782s | 0.000797s | 0.000794s | byte equality observed |
| zip2.test | 10 | 0.000777s | 0.000791s | 0.000818s | byte equality observed |
| zip_ignore.test | 10 | 0.000765s | 0.000791s | 0.000775s | byte equality observed |
| zip_view.test | 10 | 0.000771s | 0.000793s | 0.000777s | byte equality observed |
| zip_view2.test | 10 | 0.000782s | 0.000800s | 0.000804s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000760s | 0.000807s | 0.000783s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
