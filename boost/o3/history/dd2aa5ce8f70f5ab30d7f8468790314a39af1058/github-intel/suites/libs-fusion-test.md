# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.306027 | 0.627961 | 0.825170 | 0.001135 | 0.001139 | 0.001254 |
| any.test | RUN | 0.292098 | 0.593333 | 0.793575 | 0.001246 | 0.001197 | 0.001298 |
| clear.test | RUN | 0.212428 | 0.558981 | 0.648469 | 0.001099 | 0.001438 | 0.001383 |
| copy.test | RUN | 0.181363 | 0.412753 | 0.518686 | 0.001281 | 0.001373 | 0.001212 |
| count.test | RUN | 0.207151 | 0.469747 | 0.590870 | 0.001243 | 0.001411 | 0.001334 |
| count_if.test | RUN | 0.190191 | 0.399573 | 0.537170 | 0.001379 | 0.001249 | 0.001381 |
| erase.test | RUN | 0.271301 | 0.768019 | 0.892462 | 0.001272 | 0.001398 | 0.001244 |
| erase_key.test | RUN | 0.268346 | 0.755635 | 0.830558 | 0.001204 | 0.001242 | 0.001396 |
| filter.test | RUN | 0.235885 | 0.650715 | 0.766364 | 0.001459 | 0.001446 | 0.001398 |
| filter_if.test | RUN | 0.260159 | 0.768101 | 0.900107 | 0.001318 | 0.001251 | 0.001474 |
| find.test | RUN | 0.232810 | 0.521437 | 0.669972 | 0.001126 | 0.001296 | 0.001332 |
| find_if.test | RUN | 0.213637 | 0.475361 | 0.613380 | 0.001298 | 0.001438 | 0.001370 |
| fold.test | RUN | 0.235276 | 0.601874 | 0.765823 | 0.001269 | 0.001448 | 0.001295 |
| for_each.test | RUN | 0.209976 | 0.537946 | 0.671447 | 0.001414 | 0.001234 | 0.001242 |
| insert.test | RUN | 0.320763 | 0.950326 | 1.080526 | 0.001259 | 0.001525 | 0.001219 |
| insert_range.test | RUN | 0.320837 | 0.955501 | 1.083090 | 0.001391 | 0.001435 | 0.001139 |
| iter_fold.test | RUN | 0.376014 | 0.895366 | 1.272218 | 0.001295 | 0.001283 | 0.001261 |
| move.test | RUN | 0.187993 | 0.433946 | 0.538094 | 0.001222 | 0.001191 | 0.001227 |
| none.test | RUN | 0.304448 | 0.617690 | 0.812872 | 0.001301 | 0.001215 | 0.001312 |
| pop_back.test | RUN | 0.303962 | 0.850884 | 0.949313 | 0.001404 | 0.001261 | 0.001289 |
| pop_front.test | RUN | 0.249018 | 0.678981 | 0.760773 | 0.001289 | 0.001244 | 0.001175 |
| push_back.test | RUN | 0.307092 | 0.956991 | 1.059394 | 0.001319 | 0.001283 | 0.001531 |
| push_front.test | RUN | 0.278268 | 0.809251 | 0.910762 | 0.001663 | 0.001293 | 0.001292 |
| remove.test | RUN | 0.306532 | 0.917216 | 1.030871 | 0.001258 | 0.001413 | 0.001185 |
| remove_if.test | RUN | 0.270625 | 0.758426 | 0.897013 | 0.001136 | 0.001410 | 0.001273 |
| replace.test | RUN | 0.260392 | 0.747920 | 0.824447 | 0.001333 | 0.001321 | 0.001240 |
| replace_if.test | RUN | 0.254349 | 0.741488 | 0.812051 | 0.001480 | 0.001534 | 0.001180 |
| reverse_fold.test | RUN | 0.390950 | 1.060764 | 1.388720 | 0.001416 | 0.001543 | 0.001303 |
| reverse_iter_fold.test | RUN | 0.411556 | 1.081122 | 1.464098 | 0.001375 | 0.001241 | 0.001236 |
| reverse.test | RUN | 0.259493 | 0.791117 | 0.828561 | 0.001393 | 0.001312 | 0.001214 |
| segmented_for_each.test | RUN | 0.431273 | 1.461943 | 1.693425 | 0.001231 | 0.001658 | 0.001283 |
| segmented_find.test | RUN | 0.276360 | 0.757462 | 0.945216 | 0.001096 | 0.001182 | 0.001205 |
| segmented_find_if.test | RUN | 0.275365 | 0.775166 | 0.943846 | 0.001371 | 0.001348 | 0.001222 |
| segmented_fold.test | RUN | 0.358306 | 0.991188 | 1.214732 | 0.001465 | 0.001343 | 0.001526 |
| transform.test | RUN | 0.272552 | 0.798014 | 0.871787 | 0.001170 | 0.001294 | 0.001277 |
| join.test | RUN | 0.203965 | 0.495038 | 0.605384 | 0.001340 | 0.001180 | 0.001280 |
| zip.test | RUN | 0.337105 | 0.917606 | 1.161989 | 0.001413 | 0.001308 | 0.001340 |
| zip2.test | RUN | 0.340525 | 0.887003 | 1.125305 | 0.001176 | 0.001212 | 0.001266 |
| zip_ignore.test | RUN | 0.251945 | 0.614642 | 0.737381 | 0.001108 | 0.001404 | 0.001237 |
| flatten.test | RUN | 0.236292 | 0.678165 | 0.759731 | 0.001277 | 0.001372 | 0.001272 |
| ticket-5490.test | COMPILE | 0.129941 | 0.293455 | 0.346623 | — | — | — |
| as_deque.test | RUN | 0.245181 | 0.640590 | 0.812649 | 0.001401 | 0.001399 | 0.001375 |
| as_list.test | RUN | 0.268899 | 0.782073 | 0.879659 | 0.001368 | 0.001285 | 0.001257 |
| as_map.test | RUN | 0.266625 | 0.758756 | 0.884503 | 0.001193 | 0.001421 | 0.001270 |
| as_map_assoc.test | RUN | 0.260799 | 0.728771 | 0.839140 | 0.001136 | 0.001399 | 0.001337 |
| as_set.test | RUN | 0.299084 | 0.937544 | 1.055011 | 0.001187 | 0.001312 | 0.001359 |
| as_vector.test | RUN | 0.270895 | 0.815593 | 0.930945 | 0.001237 | 0.001201 | 0.001407 |
| boost_tuple.test | RUN | 0.271264 | 0.803274 | 0.931724 | 0.001048 | 0.001306 | 0.001185 |
| boost_tuple_iterator.test | RUN | 0.185275 | 0.479048 | 0.552610 | 0.001221 | 0.001313 | 0.001702 |
| cons.test | RUN | 0.344559 | 0.922669 | 1.069969 | 0.001249 | 0.001219 | 0.001291 |
| convert_boost_tuple.test | RUN | 0.215026 | 0.702153 | 0.705115 | 0.001220 | 0.001252 | 0.001251 |
| convert_deque.test | RUN | 0.214983 | 0.695654 | 0.704039 | 0.001286 | 0.001213 | 0.001425 |
| convert_list.test | RUN | 0.213192 | 0.709366 | 0.713746 | 0.001136 | 0.001134 | 0.001018 |
| convert_std_pair.test | RUN | 0.231698 | 0.702565 | 0.752645 | 0.001171 | 0.001140 | 0.001172 |
| convert_std_tuple.test | RUN | 0.219806 | 0.683704 | 0.727932 | 0.001262 | 0.001331 | 0.001175 |
| convert_vector.test | RUN | 0.219873 | 0.677393 | 0.734759 | 0.001093 | 0.001191 | 0.001298 |
| filter_view.test | RUN | 0.265033 | 0.725082 | 0.861228 | 0.001349 | 0.001306 | 0.001521 |
| hash.test | RUN | 0.259041 | 0.656471 | 0.801150 | 0.001356 | 0.001339 | 0.001316 |
| io.test | RUN | 0.297300 | 0.924624 | 0.958447 | 0.001374 | 0.001418 | 0.001677 |
| iterator_range.test | RUN | 0.249469 | 0.708566 | 0.803302 | 0.001252 | 0.001312 | 0.001502 |
| joint_view.test | RUN | 0.335804 | 1.164482 | 1.222197 | 0.001399 | 0.001294 | 0.001419 |
| list_comparison.test | RUN | 0.196082 | 0.484065 | 0.571628 | 0.001208 | 0.001205 | 0.001196 |
| list_construction.test | RUN | 0.189226 | 0.452783 | 0.571110 | 0.001353 | 0.001153 | 0.001295 |
| list_copy.test | RUN | 0.295852 | 0.860597 | 0.960304 | 0.001208 | 0.001310 | 0.001280 |
| list_iterator.test | RUN | 0.188850 | 0.460491 | 0.529323 | 0.001268 | 0.001141 | 0.001422 |
| list_hash.test | RUN | 0.255782 | 0.970067 | 0.779254 | 0.001298 | 0.001384 | 0.001434 |
| list_make.test | RUN | 0.201663 | 0.515399 | 0.594449 | 0.001332 | 0.001248 | 0.001386 |
| list_misc.test | RUN | 0.259173 | 0.588773 | 0.741414 | 0.001120 | 0.001206 | 0.001358 |
| list_mutate.test | RUN | 0.175788 | 0.412005 | 0.499078 | 0.001279 | 0.001329 | 0.001236 |
| list_nest.test | RUN | 0.346636 | 1.164152 | 1.396517 | 0.001382 | 0.001274 | 0.001274 |
| list_tie.test | RUN | 0.189675 | 0.460592 | 0.562406 | 0.001335 | 0.001414 | 0.001325 |
| list_value_at.test | RUN | 0.187336 | 0.440340 | 0.535687 | 0.001175 | 0.001125 | 0.001377 |
| deque_comparison.test | RUN | 0.193894 | 0.483318 | 0.574655 | 0.001140 | 0.001144 | 0.001337 |
| deque_construction.test | RUN | 0.191840 | 0.451197 | 0.605570 | 0.001387 | 0.001398 | 0.001176 |
| deque_copy.test | RUN | 0.268421 | 0.794442 | 0.924139 | 0.001281 | 0.001156 | 0.001464 |
| deque_iterator.test | RUN | 0.189669 | 0.491618 | 0.543564 | 0.001334 | 0.001194 | 0.001325 |
| deque_hash.test | RUN | 0.264198 | 0.909981 | 0.816177 | 0.001329 | 0.001244 | 0.001251 |
| deque_is_constructible.test | COMPILE | 0.105720 | 0.212808 | 0.256399 | — | — | — |
| deque_make.test | RUN | 0.193978 | 0.486352 | 0.591676 | 0.001370 | 0.001458 | 0.001364 |
| deque_misc.test | RUN | 0.247947 | 0.587017 | 0.741117 | 0.001130 | 0.001384 | 0.001398 |
| deque_move.test | RUN | 0.198723 | 0.511487 | 0.576429 | 0.001322 | 0.001183 | 0.001227 |
| deque_mutate.test | RUN | 0.177661 | 0.407924 | 0.500590 | 0.001251 | 0.001207 | 0.001533 |
| deque_nest.test | RUN | 0.516224 | 1.850889 | 2.251324 | 0.001204 | 0.001430 | 0.001335 |
| deque_tie.test | RUN | 0.182820 | 0.434755 | 0.529168 | 0.001362 | 0.001330 | 0.001370 |
| deque_value_at.test | RUN | 0.176600 | 0.407396 | 0.508127 | 0.001249 | 0.001176 | 0.001248 |
| front_extended_deque.test | RUN | 0.255593 | 0.609488 | 0.787080 | 0.001243 | 0.001401 | 0.001351 |
| back_extended_deque.test | RUN | 0.257631 | 0.623288 | 0.754746 | 0.001223 | 0.001356 | 0.001274 |
| make_list.test | RUN | 0.202881 | 0.502164 | 0.588335 | 0.001387 | 0.001332 | 0.001350 |
| make_vector.test | RUN | 0.200939 | 0.484393 | 0.633749 | 0.001291 | 0.001297 | 0.001381 |
| map.test | RUN | 0.287264 | 0.784648 | 0.841613 | 0.001636 | 0.001255 | 0.001258 |
| map_comparison.test | RUN | 0.197796 | 0.494451 | 0.579153 | 0.001347 | 0.001378 | 0.001229 |
| map_construction.test | RUN | 0.198622 | 0.475654 | 0.571084 | 0.001231 | 0.001251 | 0.001370 |
| map_copy.test | RUN | 0.236639 | 0.588822 | 0.706463 | 0.001149 | 0.001300 | 0.001239 |
| map_misc.test | RUN | 0.249906 | 0.601093 | 0.716586 | 0.001282 | 0.001332 | 0.001228 |
| map_move.test | RUN | 0.201139 | 0.514759 | 0.571143 | 0.001244 | 0.001448 | 0.001158 |
| map_mutate.test | RUN | 0.177244 | 0.415492 | 0.498092 | 0.001285 | 0.001110 | 0.001256 |
| map_tie.test | RUN | 0.182708 | 0.414059 | 0.516225 | 0.001372 | 0.001311 | 0.001260 |
| nil.test | RUN | 0.128727 | 0.283779 | 0.354672 | 0.001396 | 0.001288 | 0.001267 |
| nview.test | RUN | 0.249684 | 0.597412 | 0.733014 | 0.001549 | 0.001466 | 0.001464 |
| reverse_view.test | RUN | 0.319095 | 1.009838 | 1.097205 | 0.001378 | 0.001580 | 0.001337 |
| segmented_iterator_range.test | RUN | 0.389023 | 1.181294 | 1.391036 | 0.001330 | 0.001283 | 0.001255 |
| set.test | RUN | 0.250394 | 0.681858 | 0.748327 | 0.001233 | 0.001315 | 0.001257 |
| single_view.test | RUN | 0.223237 | 0.613622 | 0.702288 | 0.001420 | 0.001274 | 0.001247 |
| std_pair.test | RUN | 0.284816 | 0.790867 | 0.898209 | 0.001327 | 0.001264 | 0.001130 |
| boost_array.test | RUN | 0.234862 | 0.550319 | 0.685288 | 0.001219 | 0.001325 | 0.001306 |
| array.test | RUN | 0.242090 | 0.545537 | 0.661554 | 0.001158 | 0.001310 | 0.001198 |
| std_array.test | RUN | 0.237461 | 0.541032 | 0.645069 | 0.001125 | 0.001221 | 0.001115 |
| tuple_comparison.test | RUN | 0.220613 | 0.497245 | 0.600425 | 0.001413 | 0.001264 | 0.001324 |
| tuple_construction.test | RUN | 0.211747 | 0.493380 | 0.601468 | 0.001432 | 0.001211 | 0.001343 |
| tuple_conversion.test | RUN | 0.453245 | 1.555221 | 2.034885 | 0.001123 | 0.001228 | 0.001245 |
| tuple_copy.test | RUN | 0.304969 | 0.917223 | 1.062643 | 0.001351 | 0.001188 | 0.001192 |
| tuple_element.test | RUN | 0.198510 | 0.445943 | 0.582387 | 0.001149 | 0.001455 | 0.001110 |
| tuple_make.test | RUN | 0.212178 | 0.526578 | 0.632821 | 0.001168 | 0.001337 | 0.001349 |
| tuple_misc.test | RUN | 0.264111 | 0.640347 | 0.764975 | 0.001251 | 0.001225 | 0.001412 |
| tuple_mutate.test | RUN | 0.187497 | 0.423668 | 0.529757 | 0.001380 | 0.001195 | 0.001220 |
| tuple_nest.test | RUN | 0.722583 | 3.302962 | 3.892638 | 0.001206 | 0.001264 | 0.001295 |
| tuple_hash.test | RUN | 0.269632 | 0.952346 | 0.829832 | 0.001378 | 0.001308 | 0.001055 |
| tuple_tie.test | RUN | 0.196509 | 0.465200 | 0.587881 | 0.001406 | 0.001341 | 0.001178 |
| tuple_traits__maybe_variadic.test | RUN | 0.214078 | 0.566236 | 0.619563 | 0.001242 | 0.001300 | 0.001166 |
| tuple_traits__no_variadic.test | RUN | 0.240596 | 0.611447 | 0.677820 | 0.001174 | 0.001508 | 0.001371 |
| transform_view.test | RUN | 0.326779 | 1.009451 | 1.072187 | 0.001321 | 0.001179 | 0.001275 |
| identity_view.test | RUN | 0.305545 | 0.925789 | 1.036280 | 0.001128 | 0.001176 | 0.001358 |
| vector_comparison.test | RUN | 0.196542 | 0.491339 | 0.591656 | 0.001281 | 0.001288 | 0.001456 |
| vector_construction.test | RUN | 0.200145 | 0.460438 | 0.563714 | 0.001242 | 0.001289 | 0.001467 |
| vector_conversion.test | RUN | 0.533911 | 2.155808 | 2.655273 | 0.001310 | 0.001262 | 0.001299 |
| vector_copy.test | RUN | 0.290627 | 0.925148 | 1.031722 | 0.001187 | 0.001445 | 0.001179 |
| vector_iterator.test | RUN | 0.185857 | 0.479069 | 0.578127 | 0.001063 | 0.001275 | 0.001268 |
| vector_make.test | RUN | 0.206917 | 0.533258 | 0.587465 | 0.001343 | 0.001524 | 0.001377 |
| vector_misc.test | RUN | 0.250803 | 0.630918 | 0.727764 | 0.001242 | 0.001324 | 0.001429 |
| vector_move.test | RUN | 0.194595 | 0.532223 | 0.566234 | 0.001148 | 0.001442 | 0.001237 |
| vector_mutate.test | RUN | 0.174055 | 0.400621 | 0.548019 | 0.001122 | 0.001809 | 0.001200 |
| vector_n.test | RUN | 0.223052 | 0.504889 | 0.674117 | 0.001120 | 0.001306 | 0.001267 |
| vector_nest.test | RUN | 0.752032 | 3.447941 | 3.867617 | 0.001489 | 0.001369 | 0.001175 |
| vector_hash.test | RUN | 0.278126 | 0.926492 | 0.764367 | 0.001384 | 0.001273 | 0.001195 |
| vector_tie.test | RUN | 0.188643 | 0.442584 | 0.551512 | 0.001347 | 0.001136 | 0.001482 |
| vector_traits__maybe_variadic.test | RUN | 0.195734 | 0.538555 | 0.571640 | 0.001331 | 0.001374 | 0.001198 |
| vector_traits__no_variadic.test | RUN | 0.219402 | 0.539551 | 0.596017 | 0.001288 | 0.001346 | 0.001010 |
| vector_value_at.test | RUN | 0.178090 | 0.399658 | 0.519798 | 0.001342 | 0.001216 | 0.001312 |
| zip_view.test | RUN | 0.378250 | 0.993746 | 1.353756 | 0.001363 | 0.001283 | 0.001183 |
| zip_view2.test | RUN | 0.297800 | 0.780945 | 0.985913 | 0.001382 | 0.001268 | 0.001105 |
| zip_view_ignore.test | RUN | 0.280558 | 0.717681 | 0.885661 | 0.001191 | 0.001370 | 0.001167 |
| repetitive_view.test | RUN | 0.472967 | 1.303864 | 1.700909 | 0.001172 | 0.001289 | 0.001226 |
| deduce_sequence.test | RUN | 0.230722 | 0.550702 | 0.664316 | 0.001266 | 0.001267 | 0.001207 |
| adapt_adt_named.test | RUN | 0.273040 | 0.772808 | 0.907866 | 0.001367 | 0.001173 | 0.001343 |
| adapt_adt_named_empty.test | RUN | 0.238409 | 0.642422 | 0.720985 | 0.001069 | 0.001337 | 0.001216 |
| adapt_adt.test | RUN | 0.310446 | 1.030703 | 1.031736 | 0.001344 | 0.001240 | 0.001330 |
| adapt_adt_empty.test | RUN | 0.232977 | 0.635605 | 0.707904 | 0.001165 | 0.001207 | 0.001286 |
| adapt_assoc_adt_named.test | RUN | 0.301609 | 0.803879 | 0.938292 | 0.001207 | 0.001192 | 0.001476 |
| adapt_assoc_adt_named_empty.test | RUN | 0.236100 | 0.635884 | 0.720850 | 0.001296 | 0.001296 | 0.001380 |
| adapt_assoc_adt.test | RUN | 0.321101 | 0.851613 | 0.986451 | 0.001333 | 0.001302 | 0.001240 |
| adapt_assoc_adt_empty.test | RUN | 0.246456 | 0.641180 | 0.712595 | 0.001309 | 0.001299 | 0.001234 |
| adapt_assoc_struct_named.test | RUN | 0.313784 | 0.821090 | 0.915231 | 0.001310 | 0.001412 | 0.001066 |
| adapt_assoc_struct_named_empty.test | RUN | 0.247753 | 0.659080 | 0.711556 | 0.001164 | 0.001238 | 0.001331 |
| adapt_assoc_struct.test | RUN | 0.276710 | 0.780761 | 0.855864 | 0.001329 | 0.001379 | 0.001192 |
| adapt_assoc_struct_empty.test | RUN | 0.240446 | 0.643089 | 0.712052 | 0.001324 | 0.001424 | 0.001213 |
| adapt_assoc_tpl_adt.test | RUN | 0.333557 | 0.890175 | 1.003547 | 0.001381 | 0.001477 | 0.001213 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.245788 | 0.642346 | 0.706456 | 0.001374 | 0.001500 | 0.001221 |
| adapt_assoc_tpl_struct.test | RUN | 0.276607 | 0.740158 | 0.845239 | 0.001445 | 0.001258 | 0.001291 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.242342 | 0.633876 | 0.714357 | 0.001218 | 0.001451 | 0.001243 |
| adapt_struct_named.test | RUN | 0.269457 | 0.778392 | 0.836863 | 0.001323 | 0.001247 | 0.001301 |
| adapt_struct_named_empty.test | RUN | 0.245498 | 0.638876 | 0.719631 | 0.001340 | 0.001418 | 0.001417 |
| adapt_struct.test | RUN | 0.292707 | 0.876485 | 0.958517 | 0.001266 | 0.001345 | 0.001170 |
| adapt_struct_empty.test | RUN | 0.233443 | 0.631754 | 0.726624 | 0.001549 | 0.001212 | 0.001244 |
| adapt_tpl_adt.test | RUN | 0.296801 | 1.030089 | 0.986064 | 0.001222 | 0.001385 | 0.001198 |
| adapt_tpl_adt_empty.test | RUN | 0.240402 | 0.637037 | 0.700171 | 0.001192 | 0.001287 | 0.001020 |
| adapt_tpl_struct.test | RUN | 0.249051 | 0.707510 | 0.790282 | 0.001298 | 0.001274 | 0.001301 |
| adapt_tpl_struct_empty.test | RUN | 0.231432 | 0.662059 | 0.724967 | 0.001372 | 0.001318 | 0.001224 |
| adt_attribute_proxy.test | RUN | 0.268738 | 0.645470 | 0.778761 | 0.001274 | 0.001345 | 0.001253 |
| define_struct.test | RUN | 0.329139 | 0.888786 | 1.033217 | 0.001192 | 0.001389 | 0.001168 |
| define_struct_empty.test | RUN | 0.286040 | 0.720345 | 0.851500 | 0.001373 | 0.001411 | 0.001167 |
| define_struct_move.test | RUN | 0.186142 | 0.420418 | 0.500854 | 0.001182 | 0.001227 | 0.001167 |
| define_struct_inline.test | RUN | 0.348033 | 1.066242 | 1.162201 | 0.001269 | 0.001436 | 0.001284 |
| define_struct_inline_empty.test | RUN | 0.285390 | 0.719304 | 0.834303 | 0.001179 | 0.001418 | 0.001178 |
| define_struct_inline_move.test | RUN | 0.186466 | 0.411423 | 0.505593 | 0.001512 | 0.001129 | 0.001068 |
| define_assoc_struct.test | RUN | 0.326955 | 0.830912 | 0.988826 | 0.001406 | 0.001289 | 0.001297 |
| define_assoc_struct_empty.test | RUN | 0.279650 | 0.729294 | 0.838334 | 0.001304 | 0.001379 | 0.001341 |
| define_assoc_struct_move.test | RUN | 0.183248 | 0.407018 | 0.494877 | 0.001345 | 0.001310 | 0.001342 |
| define_tpl_struct.test | RUN | 0.311047 | 0.846717 | 0.982138 | 0.001293 | 0.001444 | 0.001216 |
| define_tpl_struct_empty.test | RUN | 0.282775 | 0.749308 | 0.858792 | 0.001443 | 0.001406 | 0.001178 |
| define_tpl_struct_move.test | RUN | 0.184578 | 0.425817 | 0.501177 | 0.001285 | 0.001373 | 0.001316 |
| define_tpl_struct_inline.test | RUN | 0.337354 | 1.002726 | 1.064338 | 0.001438 | 0.001293 | 0.001172 |
| define_tpl_struct_inline_empty.test | RUN | 0.282372 | 0.731202 | 0.847874 | 0.001322 | 0.001476 | 0.001392 |
| define_tpl_struct_inline_move.test | RUN | 0.180583 | 0.426088 | 0.506266 | 0.001289 | 0.001496 | 0.001205 |
| define_assoc_tpl_struct.test | RUN | 0.322399 | 0.882647 | 1.005222 | 0.001496 | 0.001474 | 0.001271 |
| define_assoc_tpl_struct_empty.test | RUN | 0.282763 | 0.719718 | 0.844442 | 0.001206 | 0.001328 | 0.001444 |
| define_assoc_tpl_struct_move.test | RUN | 0.188746 | 0.412694 | 0.510417 | 0.001382 | 0.001298 | 0.001413 |
| std_tuple.test | RUN | 0.188104 | 0.458269 | 0.562251 | 0.001134 | 0.001140 | 0.001408 |
| std_tuple_iterator.test | RUN | 0.189574 | 0.478878 | 0.558558 | 0.001328 | 0.001271 | 0.001242 |
| ref_vector.test | RUN | 0.209301 | 0.486979 | 0.604230 | 0.001364 | 0.001268 | 0.001239 |
| flatten_view.test | RUN | 0.224467 | 0.601307 | 0.723349 | 0.001295 | 0.001217 | 0.001191 |
| github-159.test | COMPILE | 0.097968 | 0.221320 | 0.270075 | — | — | — |
| github-176.test | RUN | 0.212072 | 0.543479 | 0.592587 | 0.001244 | 0.001321 | 0.001120 |
| size.test | COMPILE | 0.181198 | 0.376738 | 0.473588 | — | — | — |
| fused.test | RUN | 0.249603 | 0.576798 | 0.706845 | 0.001152 | 0.001380 | 0.001173 |
| fused_function_object.test | RUN | 0.185560 | 0.451589 | 0.527135 | 0.001408 | 0.000993 | 0.001259 |
| fused_procedure.test | RUN | 0.239717 | 0.563918 | 0.666734 | 0.001237 | 0.001219 | 0.001397 |
| unfused.test | RUN | 0.191314 | 0.458993 | 0.545975 | 0.001277 | 0.001217 | 0.001162 |
| unfused_typed.test | RUN | 0.196465 | 0.500572 | 0.574243 | 0.001325 | 0.001384 | 0.001290 |
| make_fused.test | RUN | 0.248896 | 0.591807 | 0.700053 | 0.001275 | 0.001210 | 0.001285 |
| make_fused_function_object.test | RUN | 0.192719 | 0.450771 | 0.528163 | 0.001321 | 0.001277 | 0.001188 |
| make_fused_procedure.test | RUN | 0.247314 | 0.567412 | 0.665481 | 0.001241 | 0.001288 | 0.001427 |
| make_unfused.test | RUN | 0.187934 | 0.430428 | 0.547926 | 0.001538 | 0.001218 | 0.001270 |
| invoke.test | RUN | 0.480229 | 1.618151 | 1.889051 | 0.001279 | 0.001187 | 0.001394 |
| invoke_function_object.test | RUN | 0.246906 | 0.561453 | 0.689562 | 0.001391 | 0.001350 | 0.001215 |
| invoke_procedure.test | RUN | 0.402306 | 1.211146 | 1.391250 | 0.001233 | 0.001306 | 0.001206 |
| swap.test | RUN | 0.297370 | 0.740199 | 0.859583 | 0.001232 | 0.001386 | 0.001482 |
| is_sequence.test | COMPILE | 0.051135 | 0.099800 | 0.110589 | — | — | — |
| is_view.test | COMPILE | 0.048937 | 0.104723 | 0.112408 | — | — | — |
| pair_deque.test | COMPILE | 0.103642 | 0.238104 | 0.254022 | — | — | — |
| pair_list.test | COMPILE | 0.104303 | 0.227215 | 0.274737 | — | — | — |
| pair_map.test | COMPILE | 0.107949 | 0.237820 | 0.261551 | — | — | — |
| pair_set.test | COMPILE | 0.110616 | 0.237421 | 0.266527 | — | — | — |
| pair_vector.test | COMPILE | 0.110306 | 0.236803 | 0.265396 | — | — | — |
| pair_nest.test | COMPILE | 0.042775 | 0.094440 | 0.103907 | — | — | — |
| index_sequence.test | COMPILE | 0.037266 | 0.067757 | 0.076676 | — | — | — |
| and.test | COMPILE | 0.028435 | 0.049487 | 0.057695 | — | — | — |
| tag_of.test | COMPILE | 0.048224 | 0.101251 | 0.103717 | — | — | — |
| unused.test | COMPILE | 0.026176 | 0.065165 | 0.065909 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.048274 | 0.102656 | 0.108256 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.040443 | 0.094601 | 0.079430 | — | — | — |
| quick.test | RUN | 0.143466 | 0.324024 | 0.358111 | 0.000424 | 0.000962 | 0.000901 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.011× | 1.014×, 1.008× | 0.995× |
| clang | 1.003× | 1.027×, 0.980× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000817s | 0.000833s | 0.000817s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000808s | 0.000818s | 0.000813s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000799s | 0.000842s | 0.000836s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000795s | 0.000829s | 0.000803s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000799s | 0.000817s | 0.000834s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000812s | 0.000811s | 0.000829s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000814s | 0.000811s | 0.000808s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000814s | 0.000805s | 0.000839s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000817s | 0.000809s | 0.000797s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000807s | 0.000801s | 0.000825s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000822s | 0.000814s | 0.000823s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000811s | 0.000812s | 0.000821s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000805s | 0.000834s | 0.000828s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000819s | 0.000808s | 0.000834s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000827s | 0.000813s | 0.000845s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000840s | 0.000799s | 0.000814s | byte equality observed |
| adapt_struct.test | 10 | 0.000834s | 0.000815s | 0.000821s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000808s | 0.000814s | 0.000845s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000814s | 0.000814s | 0.000820s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000817s | 0.000802s | 0.000830s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000815s | 0.000813s | 0.000822s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000806s | 0.000814s | 0.000830s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000811s | 0.000808s | 0.000829s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000816s | 0.000819s | 0.000829s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000802s | 0.000811s | 0.000805s | byte equality observed |
| all.test | 10 | 0.000790s | 0.000803s | 0.000841s | byte equality observed |
| any.test | 10 | 0.000796s | 0.000790s | 0.000799s | byte equality observed |
| array.test | 10 | 0.000808s | 0.000782s | 0.000816s | byte equality observed |
| as_deque.test | 10 | 0.000799s | 0.000785s | 0.000815s | byte equality observed |
| as_list.test | 10 | 0.000803s | 0.000818s | 0.000843s | byte equality observed |
| as_map.test | 10 | 0.000805s | 0.000809s | 0.000801s | byte equality observed |
| as_map_assoc.test | 10 | 0.000812s | 0.000813s | 0.000799s | byte equality observed |
| as_set.test | 10 | 0.000813s | 0.000823s | 0.000805s | byte equality observed |
| as_vector.test | 10 | 0.000837s | 0.000841s | 0.000807s | byte equality observed |
| back_extended_deque.test | 10 | 0.000813s | 0.000797s | 0.000787s | byte equality observed |
| boost_array.test | 10 | 0.000814s | 0.000780s | 0.000801s | byte equality observed |
| boost_tuple.test | 10 | 0.000836s | 0.000822s | 0.000796s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000800s | 0.000820s | 0.000795s | byte equality observed |
| clear.test | 10 | 0.000816s | 0.000813s | 0.000818s | byte equality observed |
| cons.test | 10 | 0.000827s | 0.000823s | 0.000826s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000818s | 0.000813s | 0.000808s | byte equality observed |
| convert_deque.test | 10 | 0.000816s | 0.000820s | 0.000817s | byte equality observed |
| convert_list.test | 10 | 0.000821s | 0.000816s | 0.000818s | byte equality observed |
| convert_std_pair.test | 10 | 0.000799s | 0.000839s | 0.000824s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000825s | 0.000814s | 0.000833s | byte equality observed |
| convert_vector.test | 10 | 0.000806s | 0.000825s | 0.000819s | byte equality observed |
| copy.test | 10 | 0.000827s | 0.000817s | 0.000807s | byte equality observed |
| count.test | 10 | 0.000812s | 0.000810s | 0.000843s | byte equality observed |
| count_if.test | 10 | 0.000789s | 0.000808s | 0.000820s | byte equality observed |
| deduce_sequence.test | 10 | 0.000801s | 0.000830s | 0.000821s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000821s | 0.000815s | 0.000837s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000827s | 0.000826s | 0.000829s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000808s | 0.000785s | 0.000823s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000809s | 0.000807s | 0.000836s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000815s | 0.000821s | 0.000834s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000794s | 0.000805s | 0.000820s | byte equality observed |
| define_struct.test | 10 | 0.000803s | 0.000817s | 0.000839s | byte equality observed |
| define_struct_empty.test | 10 | 0.000813s | 0.000812s | 0.000824s | byte equality observed |
| define_struct_inline.test | 10 | 0.000812s | 0.000813s | 0.000835s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000823s | 0.000816s | 0.000832s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000793s | 0.000780s | 0.000810s | byte equality observed |
| define_struct_move.test | 10 | 0.000801s | 0.000811s | 0.000821s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000802s | 0.000838s | 0.000811s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000805s | 0.000830s | 0.000827s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000798s | 0.000816s | 0.000820s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000816s | 0.000826s | 0.000822s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000784s | 0.000801s | 0.000817s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000814s | 0.000803s | 0.000805s | byte equality observed |
| deque_comparison.test | 10 | 0.000800s | 0.000813s | 0.000808s | byte equality observed |
| deque_construction.test | 10 | 0.000815s | 0.000811s | 0.000812s | byte equality observed |
| deque_copy.test | 10 | 0.000815s | 0.000811s | 0.000818s | byte equality observed |
| deque_hash.test | 10 | 0.000819s | 0.000830s | 0.000810s | byte equality observed |
| deque_iterator.test | 10 | 0.000813s | 0.000828s | 0.000820s | byte equality observed |
| deque_make.test | 10 | 0.000806s | 0.000828s | 0.000809s | byte equality observed |
| deque_misc.test | 10 | 0.000815s | 0.000828s | 0.000810s | byte equality observed |
| deque_move.test | 10 | 0.000814s | 0.000842s | 0.000824s | byte equality observed |
| deque_mutate.test | 10 | 0.000811s | 0.000819s | 0.000824s | byte equality observed |
| deque_nest.test | 10 | 0.000828s | 0.000825s | 0.000798s | byte equality observed |
| deque_tie.test | 10 | 0.000806s | 0.000824s | 0.000815s | byte equality observed |
| deque_value_at.test | 10 | 0.000831s | 0.000811s | 0.000799s | byte equality observed |
| erase.test | 10 | 0.000818s | 0.000822s | 0.000807s | byte equality observed |
| erase_key.test | 10 | 0.000824s | 0.000853s | 0.000820s | byte equality observed |
| filter.test | 10 | 0.000812s | 0.000832s | 0.000825s | byte equality observed |
| filter_if.test | 10 | 0.000833s | 0.000848s | 0.000821s | byte equality observed |
| filter_view.test | 10 | 0.000819s | 0.000855s | 0.000833s | byte equality observed |
| find.test | 10 | 0.000831s | 0.000818s | 0.000814s | byte equality observed |
| find_if.test | 10 | 0.000815s | 0.000829s | 0.000833s | byte equality observed |
| flatten.test | 10 | 0.000817s | 0.000828s | 0.000798s | byte equality observed |
| flatten_view.test | 10 | 0.000820s | 0.000818s | 0.000827s | byte equality observed |
| fold.test | 10 | 0.000823s | 0.000838s | 0.000811s | byte equality observed |
| for_each.test | 10 | 0.000823s | 0.000832s | 0.000809s | byte equality observed |
| front_extended_deque.test | 10 | 0.000795s | 0.000827s | 0.000799s | byte equality observed |
| fused.test | 10 | 0.000807s | 0.000812s | 0.000826s | byte equality observed |
| fused_function_object.test | 10 | 0.000826s | 0.000805s | 0.000817s | byte equality observed |
| fused_procedure.test | 10 | 0.000821s | 0.000794s | 0.000803s | byte equality observed |
| github-176.test | 10 | 0.000819s | 0.000812s | 0.000810s | byte equality observed |
| hash.test | 10 | 0.000829s | 0.000798s | 0.000816s | byte equality observed |
| identity_view.test | 10 | 0.000839s | 0.000837s | 0.000831s | byte equality observed |
| insert.test | 10 | 0.000836s | 0.000822s | 0.000824s | byte equality observed |
| insert_range.test | 10 | 0.000836s | 0.000846s | 0.000856s | byte equality observed |
| invoke.test | 10 | 0.000816s | 0.000810s | 0.000808s | byte equality observed |
| invoke_function_object.test | 10 | 0.000819s | 0.000816s | 0.000806s | byte equality observed |
| invoke_procedure.test | 10 | 0.000824s | 0.000826s | 0.000816s | byte equality observed |
| io.test | 10 | 0.000927s | 0.000906s | 0.000891s | byte equality observed |
| iter_fold.test | 10 | 0.000811s | 0.000833s | 0.000806s | byte equality observed |
| iterator_range.test | 10 | 0.000836s | 0.000838s | 0.000823s | byte equality observed |
| join.test | 10 | 0.000810s | 0.000775s | 0.000791s | byte equality observed |
| joint_view.test | 10 | 0.000850s | 0.000853s | 0.000821s | byte equality observed |
| list_comparison.test | 10 | 0.000802s | 0.000798s | 0.000797s | byte equality observed |
| list_construction.test | 10 | 0.000806s | 0.000828s | 0.000798s | byte equality observed |
| list_copy.test | 10 | 0.000814s | 0.000839s | 0.000830s | byte equality observed |
| list_hash.test | 10 | 0.000803s | 0.000818s | 0.000818s | byte equality observed |
| list_iterator.test | 10 | 0.000797s | 0.000808s | 0.000804s | byte equality observed |
| list_make.test | 10 | 0.000804s | 0.000836s | 0.000821s | byte equality observed |
| list_misc.test | 10 | 0.000803s | 0.000821s | 0.000783s | byte equality observed |
| list_mutate.test | 10 | 0.000808s | 0.000799s | 0.000814s | byte equality observed |
| list_nest.test | 10 | 0.000783s | 0.000830s | 0.000824s | byte equality observed |
| list_tie.test | 10 | 0.000809s | 0.000805s | 0.000830s | byte equality observed |
| list_value_at.test | 10 | 0.000804s | 0.000814s | 0.000808s | byte equality observed |
| make_fused.test | 10 | 0.000796s | 0.000794s | 0.000831s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000809s | 0.000842s | 0.000820s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000805s | 0.000842s | 0.000827s | byte equality observed |
| make_list.test | 10 | 0.000815s | 0.000825s | 0.000812s | byte equality observed |
| make_unfused.test | 10 | 0.000811s | 0.000813s | 0.000825s | byte equality observed |
| make_vector.test | 10 | 0.000803s | 0.000840s | 0.000808s | byte equality observed |
| map.test | 10 | 0.000805s | 0.000846s | 0.000836s | byte equality observed |
| map_comparison.test | 10 | 0.000795s | 0.000805s | 0.000804s | byte equality observed |
| map_construction.test | 10 | 0.000813s | 0.000833s | 0.000807s | byte equality observed |
| map_copy.test | 10 | 0.000804s | 0.000822s | 0.000820s | byte equality observed |
| map_misc.test | 10 | 0.000800s | 0.000824s | 0.000805s | byte equality observed |
| map_move.test | 10 | 0.000810s | 0.000828s | 0.000820s | byte equality observed |
| map_mutate.test | 10 | 0.000817s | 0.000812s | 0.000810s | byte equality observed |
| map_tie.test | 10 | 0.000816s | 0.000819s | 0.000807s | byte equality observed |
| move.test | 10 | 0.000826s | 0.000811s | 0.000804s | byte equality observed |
| nil.test | 10 | 0.000814s | 0.000813s | 0.000792s | byte equality observed |
| none.test | 10 | 0.000781s | 0.000833s | 0.000803s | byte equality observed |
| nview.test | 10 | 0.000805s | 0.000835s | 0.000816s | byte equality observed |
| pop_back.test | 10 | 0.000825s | 0.000844s | 0.000823s | byte equality observed |
| pop_front.test | 10 | 0.000840s | 0.000862s | 0.000837s | byte equality observed |
| push_back.test | 10 | 0.000843s | 0.000844s | 0.000848s | byte equality observed |
| push_front.test | 10 | 0.000841s | 0.000827s | 0.000819s | byte equality observed |
| quick.test | 10 | 0.000372s | 0.000824s | 0.000802s | byte equality observed |
| ref_vector.test | 10 | 0.000812s | 0.000822s | 0.000842s | byte equality observed |
| remove.test | 10 | 0.000852s | 0.000861s | 0.000839s | byte equality observed |
| remove_if.test | 10 | 0.000847s | 0.000847s | 0.000821s | byte equality observed |
| repetitive_view.test | 10 | 0.000806s | 0.000828s | 0.000811s | byte equality observed |
| replace.test | 10 | 0.000823s | 0.000827s | 0.000810s | byte equality observed |
| replace_if.test | 10 | 0.000851s | 0.000839s | 0.000829s | byte equality observed |
| reverse.test | 10 | 0.000837s | 0.000829s | 0.000820s | byte equality observed |
| reverse_fold.test | 10 | 0.000839s | 0.000825s | 0.000825s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000822s | 0.000824s | 0.000823s | byte equality observed |
| reverse_view.test | 10 | 0.000830s | 0.000825s | 0.000812s | byte equality observed |
| segmented_find.test | 10 | 0.000788s | 0.000816s | 0.000799s | byte equality observed |
| segmented_find_if.test | 10 | 0.000825s | 0.000811s | 0.000832s | byte equality observed |
| segmented_fold.test | 10 | 0.000839s | 0.000844s | 0.000831s | byte equality observed |
| segmented_for_each.test | 10 | 0.000830s | 0.000824s | 0.000820s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000845s | 0.000842s | 0.000818s | byte equality observed |
| set.test | 10 | 0.000818s | 0.000820s | 0.000812s | byte equality observed |
| single_view.test | 10 | 0.000844s | 0.000834s | 0.000804s | byte equality observed |
| std_array.test | 10 | 0.000792s | 0.000806s | 0.000786s | byte equality observed |
| std_pair.test | 10 | 0.000815s | 0.000830s | 0.000821s | byte equality observed |
| std_tuple.test | 10 | 0.000812s | 0.000813s | 0.000785s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000810s | 0.000806s | 0.000788s | byte equality observed |
| swap.test | 10 | 0.000812s | 0.000799s | 0.000810s | byte equality observed |
| transform.test | 10 | 0.000816s | 0.000818s | 0.000839s | byte equality observed |
| transform_view.test | 10 | 0.000847s | 0.000834s | 0.000846s | byte equality observed |
| tuple_comparison.test | 10 | 0.000824s | 0.000813s | 0.000824s | byte equality observed |
| tuple_construction.test | 10 | 0.000834s | 0.000790s | 0.000817s | byte equality observed |
| tuple_conversion.test | 10 | 0.000816s | 0.000807s | 0.000819s | byte equality observed |
| tuple_copy.test | 10 | 0.000838s | 0.000815s | 0.000819s | byte equality observed |
| tuple_element.test | 10 | 0.000823s | 0.000817s | 0.000806s | byte equality observed |
| tuple_hash.test | 10 | 0.000833s | 0.000833s | 0.000790s | byte equality observed |
| tuple_make.test | 10 | 0.000821s | 0.000816s | 0.000815s | byte equality observed |
| tuple_misc.test | 10 | 0.000822s | 0.000839s | 0.000817s | byte equality observed |
| tuple_mutate.test | 10 | 0.000806s | 0.000804s | 0.000826s | byte equality observed |
| tuple_nest.test | 10 | 0.000814s | 0.000817s | 0.000799s | byte equality observed |
| tuple_tie.test | 10 | 0.000811s | 0.000789s | 0.000812s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000795s | 0.000817s | 0.000813s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000799s | 0.000809s | 0.000808s | byte equality observed |
| unfused.test | 10 | 0.000793s | 0.000788s | 0.000818s | byte equality observed |
| unfused_typed.test | 10 | 0.000796s | 0.000811s | 0.000791s | byte equality observed |
| vector_comparison.test | 10 | 0.000822s | 0.000820s | 0.000820s | byte equality observed |
| vector_construction.test | 10 | 0.000814s | 0.000808s | 0.000809s | byte equality observed |
| vector_conversion.test | 10 | 0.000787s | 0.000809s | 0.000842s | byte equality observed |
| vector_copy.test | 10 | 0.000806s | 0.000842s | 0.000811s | byte equality observed |
| vector_hash.test | 10 | 0.000797s | 0.000822s | 0.000802s | byte equality observed |
| vector_iterator.test | 10 | 0.000798s | 0.000824s | 0.000790s | byte equality observed |
| vector_make.test | 10 | 0.000815s | 0.000821s | 0.000795s | byte equality observed |
| vector_misc.test | 10 | 0.000794s | 0.000810s | 0.000788s | byte equality observed |
| vector_move.test | 10 | 0.000810s | 0.000802s | 0.000806s | byte equality observed |
| vector_mutate.test | 10 | 0.000794s | 0.000806s | 0.000785s | byte equality observed |
| vector_n.test | 10 | 0.000811s | 0.000817s | 0.000805s | byte equality observed |
| vector_nest.test | 10 | 0.000785s | 0.000817s | 0.000803s | byte equality observed |
| vector_tie.test | 10 | 0.000801s | 0.000811s | 0.000789s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000809s | 0.000813s | 0.000807s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000814s | 0.000814s | 0.000806s | byte equality observed |
| vector_value_at.test | 10 | 0.000815s | 0.000800s | 0.000800s | byte equality observed |
| zip.test | 10 | 0.000816s | 0.000820s | 0.000788s | byte equality observed |
| zip2.test | 10 | 0.000811s | 0.000811s | 0.000792s | byte equality observed |
| zip_ignore.test | 10 | 0.000793s | 0.000820s | 0.000803s | byte equality observed |
| zip_view.test | 10 | 0.000797s | 0.000799s | 0.000818s | byte equality observed |
| zip_view2.test | 10 | 0.000799s | 0.000792s | 0.000805s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000791s | 0.000798s | 0.000808s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
