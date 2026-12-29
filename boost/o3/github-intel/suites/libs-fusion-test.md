# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.290368 | 0.631307 | 0.795759 | 0.001196 | 0.001137 | 0.001008 |
| any.test | RUN | 0.280204 | 0.608633 | 0.751640 | 0.001319 | 0.001276 | 0.001187 |
| clear.test | RUN | 0.208673 | 0.563616 | 0.627012 | 0.001307 | 0.001586 | 0.001189 |
| copy.test | RUN | 0.176595 | 0.414626 | 0.504300 | 0.001387 | 0.001308 | 0.001286 |
| count.test | RUN | 0.194327 | 0.458715 | 0.560823 | 0.001276 | 0.001440 | 0.001167 |
| count_if.test | RUN | 0.180715 | 0.424214 | 0.508195 | 0.001110 | 0.001199 | 0.001218 |
| erase.test | RUN | 0.259966 | 0.761198 | 0.843589 | 0.001257 | 0.001402 | 0.001149 |
| erase_key.test | RUN | 0.252236 | 0.751773 | 0.799055 | 0.001188 | 0.001476 | 0.000979 |
| filter.test | RUN | 0.232145 | 0.635757 | 0.713678 | 0.001392 | 0.001332 | 0.001240 |
| filter_if.test | RUN | 0.259979 | 0.737336 | 0.814756 | 0.001326 | 0.001269 | 0.001258 |
| find.test | RUN | 0.224436 | 0.512601 | 0.645494 | 0.001122 | 0.001319 | 0.001129 |
| find_if.test | RUN | 0.207046 | 0.472553 | 0.591618 | 0.001287 | 0.001196 | 0.001115 |
| fold.test | RUN | 0.236489 | 0.598065 | 0.721440 | 0.001312 | 0.001422 | 0.001268 |
| for_each.test | RUN | 0.206744 | 0.540098 | 0.622672 | 0.001337 | 0.001267 | 0.001001 |
| insert.test | RUN | 0.307858 | 0.955653 | 1.026966 | 0.001434 | 0.001316 | 0.001325 |
| insert_range.test | RUN | 0.307172 | 0.926580 | 1.024440 | 0.001341 | 0.001213 | 0.001195 |
| iter_fold.test | RUN | 0.356479 | 0.880321 | 1.245384 | 0.001382 | 0.001328 | 0.001193 |
| move.test | RUN | 0.183512 | 0.419108 | 0.538734 | 0.001206 | 0.001251 | 0.001208 |
| none.test | RUN | 0.276398 | 0.616506 | 0.783645 | 0.001179 | 0.001415 | 0.001175 |
| pop_back.test | RUN | 0.287769 | 0.830771 | 0.946346 | 0.001176 | 0.001214 | 0.001167 |
| pop_front.test | RUN | 0.234908 | 0.670163 | 0.730064 | 0.001314 | 0.001198 | 0.001114 |
| push_back.test | RUN | 0.290930 | 0.940001 | 1.008372 | 0.001284 | 0.001521 | 0.001199 |
| push_front.test | RUN | 0.261530 | 0.793497 | 0.830304 | 0.001351 | 0.001284 | 0.001128 |
| remove.test | RUN | 0.291218 | 0.900725 | 0.969606 | 0.001435 | 0.001237 | 0.001191 |
| remove_if.test | RUN | 0.251128 | 0.741436 | 0.865605 | 0.001156 | 0.001496 | 0.001159 |
| replace.test | RUN | 0.250205 | 0.715838 | 0.799154 | 0.001371 | 0.001353 | 0.001334 |
| replace_if.test | RUN | 0.235743 | 0.731459 | 0.774706 | 0.001448 | 0.001590 | 0.001171 |
| reverse_fold.test | RUN | 0.366616 | 1.005706 | 1.326340 | 0.000975 | 0.001212 | 0.001419 |
| reverse_iter_fold.test | RUN | 0.388045 | 1.043010 | 1.416077 | 0.001378 | 0.001252 | 0.001213 |
| reverse.test | RUN | 0.240068 | 0.754980 | 0.813715 | 0.001176 | 0.001441 | 0.001137 |
| segmented_for_each.test | RUN | 0.405798 | 1.404771 | 1.620439 | 0.001242 | 0.001264 | 0.001119 |
| segmented_find.test | RUN | 0.264490 | 0.725643 | 0.903552 | 0.000971 | 0.001250 | 0.001028 |
| segmented_find_if.test | RUN | 0.260385 | 0.758514 | 0.910942 | 0.001212 | 0.001266 | 0.001186 |
| segmented_fold.test | RUN | 0.324271 | 0.980865 | 1.157239 | 0.001290 | 0.001277 | 0.001178 |
| transform.test | RUN | 0.254107 | 0.796559 | 0.842551 | 0.001292 | 0.001363 | 0.001289 |
| join.test | RUN | 0.187904 | 0.471648 | 0.583756 | 0.001483 | 0.001373 | 0.001188 |
| zip.test | RUN | 0.321336 | 0.903431 | 1.128597 | 0.001308 | 0.001398 | 0.001226 |
| zip2.test | RUN | 0.324337 | 0.859492 | 1.054619 | 0.001317 | 0.001142 | 0.001113 |
| zip_ignore.test | RUN | 0.243361 | 0.596569 | 0.719051 | 0.001227 | 0.001056 | 0.001077 |
| flatten.test | RUN | 0.223126 | 0.650838 | 0.730446 | 0.001224 | 0.001218 | 0.001208 |
| ticket-5490.test | COMPILE | 0.126741 | 0.284984 | 0.335491 | — | — | — |
| as_deque.test | RUN | 0.231015 | 0.606558 | 0.772650 | 0.001444 | 0.001315 | 0.001274 |
| as_list.test | RUN | 0.257131 | 0.765237 | 0.839095 | 0.001235 | 0.001286 | 0.001118 |
| as_map.test | RUN | 0.255230 | 0.760503 | 0.831187 | 0.001128 | 0.001490 | 0.000929 |
| as_map_assoc.test | RUN | 0.246851 | 0.711686 | 0.780224 | 0.001109 | 0.001328 | 0.001063 |
| as_set.test | RUN | 0.289066 | 0.874417 | 0.984141 | 0.001468 | 0.001279 | 0.001025 |
| as_vector.test | RUN | 0.258559 | 0.798098 | 0.867545 | 0.001274 | 0.001216 | 0.001152 |
| boost_tuple.test | RUN | 0.256493 | 0.768893 | 0.847503 | 0.001097 | 0.001302 | 0.001096 |
| boost_tuple_iterator.test | RUN | 0.170530 | 0.447495 | 0.497941 | 0.001289 | 0.001213 | 0.001296 |
| cons.test | RUN | 0.328919 | 0.866235 | 1.011716 | 0.001168 | 0.001146 | 0.001096 |
| convert_boost_tuple.test | RUN | 0.209521 | 0.665440 | 0.663020 | 0.001397 | 0.001323 | 0.001189 |
| convert_deque.test | RUN | 0.207986 | 0.660987 | 0.658149 | 0.001131 | 0.001280 | 0.000924 |
| convert_list.test | RUN | 0.207253 | 0.677053 | 0.670354 | 0.001065 | 0.001179 | 0.000964 |
| convert_std_pair.test | RUN | 0.219302 | 0.673786 | 0.672263 | 0.001254 | 0.001387 | 0.000966 |
| convert_std_tuple.test | RUN | 0.210324 | 0.653420 | 0.658429 | 0.001404 | 0.001201 | 0.001139 |
| convert_vector.test | RUN | 0.208081 | 0.658786 | 0.654424 | 0.001129 | 0.001209 | 0.001043 |
| filter_view.test | RUN | 0.254423 | 0.699935 | 0.780308 | 0.001298 | 0.001170 | 0.001131 |
| hash.test | RUN | 0.250953 | 0.632543 | 0.762114 | 0.001514 | 0.001387 | 0.001131 |
| io.test | RUN | 0.287900 | 0.910244 | 0.913542 | 0.001126 | 0.001418 | 0.001270 |
| iterator_range.test | RUN | 0.247091 | 0.685021 | 0.753679 | 0.001060 | 0.001416 | 0.001137 |
| joint_view.test | RUN | 0.321188 | 1.106228 | 1.124629 | 0.001330 | 0.001165 | 0.001356 |
| list_comparison.test | RUN | 0.185055 | 0.470594 | 0.543290 | 0.001214 | 0.001090 | 0.001251 |
| list_construction.test | RUN | 0.175642 | 0.441045 | 0.530101 | 0.001223 | 0.001192 | 0.001096 |
| list_copy.test | RUN | 0.265623 | 0.833829 | 0.922293 | 0.001193 | 0.001020 | 0.001138 |
| list_iterator.test | RUN | 0.175053 | 0.446449 | 0.498403 | 0.001327 | 0.001350 | 0.001117 |
| list_hash.test | RUN | 0.241478 | 0.935649 | 0.742486 | 0.001229 | 0.001122 | 0.001143 |
| list_make.test | RUN | 0.195066 | 0.498784 | 0.578656 | 0.001140 | 0.001248 | 0.001090 |
| list_misc.test | RUN | 0.242895 | 0.589835 | 0.719680 | 0.001072 | 0.001315 | 0.001209 |
| list_mutate.test | RUN | 0.174080 | 0.388791 | 0.472087 | 0.001270 | 0.001262 | 0.001460 |
| list_nest.test | RUN | 0.333099 | 1.134724 | 1.372109 | 0.001161 | 0.001208 | 0.001205 |
| list_tie.test | RUN | 0.181294 | 0.450299 | 0.561765 | 0.001362 | 0.001192 | 0.001245 |
| list_value_at.test | RUN | 0.184286 | 0.421540 | 0.542024 | 0.000957 | 0.001264 | 0.001395 |
| deque_comparison.test | RUN | 0.182581 | 0.472019 | 0.564028 | 0.001272 | 0.001221 | 0.001355 |
| deque_construction.test | RUN | 0.184657 | 0.448909 | 0.568352 | 0.001274 | 0.001392 | 0.001129 |
| deque_copy.test | RUN | 0.254369 | 0.775496 | 0.947488 | 0.001248 | 0.001174 | 0.001306 |
| deque_iterator.test | RUN | 0.178701 | 0.468496 | 0.556972 | 0.001386 | 0.001359 | 0.001275 |
| deque_hash.test | RUN | 0.247972 | 0.878925 | 0.847420 | 0.001380 | 0.001300 | 0.001183 |
| deque_is_constructible.test | COMPILE | 0.100073 | 0.206438 | 0.272744 | — | — | — |
| deque_make.test | RUN | 0.183203 | 0.482056 | 0.592405 | 0.001440 | 0.001270 | 0.001316 |
| deque_misc.test | RUN | 0.234384 | 0.600127 | 0.722479 | 0.001229 | 0.001293 | 0.001167 |
| deque_move.test | RUN | 0.186977 | 0.485253 | 0.565724 | 0.001179 | 0.001299 | 0.001216 |
| deque_mutate.test | RUN | 0.164231 | 0.401601 | 0.486704 | 0.001214 | 0.001266 | 0.001245 |
| deque_nest.test | RUN | 0.511843 | 1.861875 | 2.246212 | 0.001314 | 0.001353 | 0.001392 |
| deque_tie.test | RUN | 0.172507 | 0.424663 | 0.521138 | 0.001125 | 0.001236 | 0.001122 |
| deque_value_at.test | RUN | 0.172447 | 0.398366 | 0.523192 | 0.001139 | 0.001232 | 0.001208 |
| front_extended_deque.test | RUN | 0.252177 | 0.597176 | 0.770390 | 0.001398 | 0.001424 | 0.001304 |
| back_extended_deque.test | RUN | 0.262535 | 0.602840 | 0.765221 | 0.001768 | 0.001315 | 0.001150 |
| make_list.test | RUN | 0.196376 | 0.502958 | 0.620547 | 0.001350 | 0.001310 | 0.001229 |
| make_vector.test | RUN | 0.195326 | 0.477268 | 0.584229 | 0.001203 | 0.001424 | 0.001272 |
| map.test | RUN | 0.275631 | 0.766442 | 0.889639 | 0.001301 | 0.001248 | 0.001303 |
| map_comparison.test | RUN | 0.192644 | 0.477198 | 0.585502 | 0.001553 | 0.001212 | 0.001206 |
| map_construction.test | RUN | 0.191343 | 0.461863 | 0.557285 | 0.001243 | 0.001424 | 0.001054 |
| map_copy.test | RUN | 0.224302 | 0.589961 | 0.694730 | 0.001383 | 0.001279 | 0.001226 |
| map_misc.test | RUN | 0.242816 | 0.585727 | 0.691338 | 0.001215 | 0.001368 | 0.001179 |
| map_move.test | RUN | 0.192376 | 0.499600 | 0.540314 | 0.001385 | 0.001193 | 0.001018 |
| map_mutate.test | RUN | 0.171725 | 0.394808 | 0.468955 | 0.001149 | 0.001124 | 0.001124 |
| map_tie.test | RUN | 0.182280 | 0.397111 | 0.486146 | 0.001224 | 0.001198 | 0.001182 |
| nil.test | RUN | 0.121532 | 0.275127 | 0.338106 | 0.001261 | 0.001111 | 0.001152 |
| nview.test | RUN | 0.240019 | 0.578133 | 0.722665 | 0.001413 | 0.001185 | 0.001243 |
| reverse_view.test | RUN | 0.316259 | 0.956580 | 1.058006 | 0.001326 | 0.001214 | 0.001379 |
| segmented_iterator_range.test | RUN | 0.373667 | 1.151612 | 1.312180 | 0.001502 | 0.001338 | 0.001263 |
| set.test | RUN | 0.227525 | 0.652463 | 0.720816 | 0.001303 | 0.001263 | 0.001136 |
| single_view.test | RUN | 0.219124 | 0.588018 | 0.666735 | 0.001308 | 0.001289 | 0.001131 |
| std_pair.test | RUN | 0.279540 | 0.754936 | 0.857530 | 0.001293 | 0.001214 | 0.001127 |
| boost_array.test | RUN | 0.225524 | 0.530703 | 0.625970 | 0.001426 | 0.001289 | 0.001264 |
| array.test | RUN | 0.225577 | 0.531689 | 0.640264 | 0.001219 | 0.001191 | 0.001250 |
| std_array.test | RUN | 0.222750 | 0.536147 | 0.613022 | 0.001395 | 0.001313 | 0.001151 |
| tuple_comparison.test | RUN | 0.199987 | 0.527517 | 0.584775 | 0.001258 | 0.001387 | 0.001154 |
| tuple_construction.test | RUN | 0.197763 | 0.564946 | 0.574486 | 0.001348 | 0.001420 | 0.001218 |
| tuple_conversion.test | RUN | 0.415132 | 1.611299 | 1.941115 | 0.001270 | 0.001463 | 0.001268 |
| tuple_copy.test | RUN | 0.282019 | 0.945004 | 1.014198 | 0.001445 | 0.001332 | 0.001083 |
| tuple_element.test | RUN | 0.184555 | 0.454107 | 0.521514 | 0.001140 | 0.001498 | 0.001189 |
| tuple_make.test | RUN | 0.204407 | 0.536828 | 0.567684 | 0.001219 | 0.001220 | 0.001238 |
| tuple_misc.test | RUN | 0.257409 | 0.645462 | 0.728709 | 0.001423 | 0.001174 | 0.001138 |
| tuple_mutate.test | RUN | 0.177848 | 0.431804 | 0.548231 | 0.001440 | 0.001348 | 0.001351 |
| tuple_nest.test | RUN | 0.725239 | 3.276814 | 3.622500 | 0.001227 | 0.001453 | 0.001214 |
| tuple_hash.test | RUN | 0.258245 | 0.940317 | 0.772348 | 0.001289 | 0.001365 | 0.001121 |
| tuple_tie.test | RUN | 0.187662 | 0.473732 | 0.564672 | 0.001351 | 0.001167 | 0.001238 |
| tuple_traits__maybe_variadic.test | RUN | 0.200027 | 0.589005 | 0.594831 | 0.001579 | 0.001215 | 0.001119 |
| tuple_traits__no_variadic.test | RUN | 0.230704 | 0.597452 | 0.641280 | 0.001236 | 0.001242 | 0.001367 |
| transform_view.test | RUN | 0.307493 | 0.958900 | 1.066140 | 0.001365 | 0.001402 | 0.001224 |
| identity_view.test | RUN | 0.290737 | 0.891502 | 1.008569 | 0.001468 | 0.001276 | 0.001394 |
| vector_comparison.test | RUN | 0.185027 | 0.483988 | 0.597730 | 0.001435 | 0.001231 | 0.001277 |
| vector_construction.test | RUN | 0.183478 | 0.461082 | 0.534836 | 0.001096 | 0.001226 | 0.001300 |
| vector_conversion.test | RUN | 0.504840 | 2.134627 | 2.448029 | 0.001306 | 0.001491 | 0.001302 |
| vector_copy.test | RUN | 0.282410 | 0.902701 | 1.008592 | 0.001559 | 0.001529 | 0.001147 |
| vector_iterator.test | RUN | 0.181851 | 0.466836 | 0.532730 | 0.001400 | 0.001471 | 0.001077 |
| vector_make.test | RUN | 0.197074 | 0.515646 | 0.568742 | 0.001165 | 0.001452 | 0.001160 |
| vector_misc.test | RUN | 0.241483 | 0.642095 | 0.675842 | 0.001372 | 0.001243 | 0.001165 |
| vector_move.test | RUN | 0.189405 | 0.511771 | 0.565115 | 0.001322 | 0.001468 | 0.001152 |
| vector_mutate.test | RUN | 0.171425 | 0.412922 | 0.467151 | 0.001240 | 0.001360 | 0.001150 |
| vector_n.test | RUN | 0.208589 | 0.513981 | 0.623715 | 0.001273 | 0.001304 | 0.001269 |
| vector_nest.test | RUN | 0.725991 | 3.462323 | 3.872236 | 0.001283 | 0.001268 | 0.001203 |
| vector_hash.test | RUN | 0.253174 | 0.906471 | 0.728151 | 0.001224 | 0.001295 | 0.001148 |
| vector_tie.test | RUN | 0.185388 | 0.450768 | 0.541592 | 0.001320 | 0.001416 | 0.001073 |
| vector_traits__maybe_variadic.test | RUN | 0.197434 | 0.493671 | 0.527687 | 0.001198 | 0.001217 | 0.001383 |
| vector_traits__no_variadic.test | RUN | 0.204423 | 0.551820 | 0.610136 | 0.001134 | 0.001440 | 0.001344 |
| vector_value_at.test | RUN | 0.176139 | 0.401972 | 0.514507 | 0.001228 | 0.001424 | 0.001301 |
| zip_view.test | RUN | 0.360181 | 0.983384 | 1.295685 | 0.001360 | 0.001405 | 0.001198 |
| zip_view2.test | RUN | 0.280098 | 0.782511 | 1.044295 | 0.001164 | 0.001362 | 0.001127 |
| zip_view_ignore.test | RUN | 0.260510 | 0.695995 | 0.875386 | 0.001160 | 0.001166 | 0.001217 |
| repetitive_view.test | RUN | 0.446056 | 1.295054 | 1.711654 | 0.001587 | 0.001253 | 0.001171 |
| deduce_sequence.test | RUN | 0.223244 | 0.554032 | 0.687244 | 0.001223 | 0.001224 | 0.001324 |
| adapt_adt_named.test | RUN | 0.260824 | 0.781818 | 0.934371 | 0.001215 | 0.001307 | 0.001191 |
| adapt_adt_named_empty.test | RUN | 0.230224 | 0.626673 | 0.730129 | 0.001502 | 0.001446 | 0.001133 |
| adapt_adt.test | RUN | 0.310036 | 1.040448 | 1.056166 | 0.001227 | 0.001257 | 0.001374 |
| adapt_adt_empty.test | RUN | 0.236040 | 0.607380 | 0.723095 | 0.001365 | 0.001449 | 0.001196 |
| adapt_assoc_adt_named.test | RUN | 0.309722 | 0.819214 | 0.948806 | 0.001236 | 0.001250 | 0.001207 |
| adapt_assoc_adt_named_empty.test | RUN | 0.233040 | 0.634221 | 0.727111 | 0.001292 | 0.001390 | 0.001369 |
| adapt_assoc_adt.test | RUN | 0.308904 | 0.828743 | 0.997079 | 0.001269 | 0.001426 | 0.001206 |
| adapt_assoc_adt_empty.test | RUN | 0.231610 | 0.608809 | 0.729358 | 0.001274 | 0.001477 | 0.001102 |
| adapt_assoc_struct_named.test | RUN | 0.297105 | 0.800157 | 0.912299 | 0.001307 | 0.001325 | 0.001022 |
| adapt_assoc_struct_named_empty.test | RUN | 0.237084 | 0.618643 | 0.703703 | 0.001244 | 0.001318 | 0.001167 |
| adapt_assoc_struct.test | RUN | 0.265586 | 0.737111 | 0.840374 | 0.001486 | 0.001228 | 0.001155 |
| adapt_assoc_struct_empty.test | RUN | 0.225818 | 0.611395 | 0.694224 | 0.001334 | 0.001279 | 0.001193 |
| adapt_assoc_tpl_adt.test | RUN | 0.312985 | 0.857035 | 0.950290 | 0.001278 | 0.001136 | 0.001275 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.237436 | 0.627038 | 0.694460 | 0.001352 | 0.001364 | 0.001325 |
| adapt_assoc_tpl_struct.test | RUN | 0.255830 | 0.736089 | 0.793134 | 0.001508 | 0.001207 | 0.001073 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.240475 | 0.639571 | 0.692876 | 0.001289 | 0.001284 | 0.001147 |
| adapt_struct_named.test | RUN | 0.258980 | 0.769795 | 0.802713 | 0.001011 | 0.001104 | 0.001119 |
| adapt_struct_named_empty.test | RUN | 0.228703 | 0.628460 | 0.683883 | 0.001371 | 0.001207 | 0.001082 |
| adapt_struct.test | RUN | 0.283696 | 0.862695 | 0.935905 | 0.001296 | 0.001346 | 0.001203 |
| adapt_struct_empty.test | RUN | 0.221590 | 0.631637 | 0.696976 | 0.001251 | 0.001354 | 0.001253 |
| adapt_tpl_adt.test | RUN | 0.297485 | 0.979815 | 0.937039 | 0.001210 | 0.001200 | 0.001203 |
| adapt_tpl_adt_empty.test | RUN | 0.237278 | 0.626462 | 0.679120 | 0.001550 | 0.001327 | 0.001080 |
| adapt_tpl_struct.test | RUN | 0.239017 | 0.691742 | 0.755984 | 0.001119 | 0.001269 | 0.001124 |
| adapt_tpl_struct_empty.test | RUN | 0.224846 | 0.633651 | 0.697377 | 0.001049 | 0.001244 | 0.001152 |
| adt_attribute_proxy.test | RUN | 0.253664 | 0.606721 | 0.717695 | 0.001277 | 0.001254 | 0.001169 |
| define_struct.test | RUN | 0.320644 | 0.858783 | 0.962244 | 0.001319 | 0.001224 | 0.001119 |
| define_struct_empty.test | RUN | 0.273304 | 0.707745 | 0.779501 | 0.001176 | 0.001280 | 0.001176 |
| define_struct_move.test | RUN | 0.169855 | 0.397556 | 0.467622 | 0.001306 | 0.001296 | 0.001003 |
| define_struct_inline.test | RUN | 0.332323 | 1.014161 | 1.078392 | 0.001486 | 0.001270 | 0.001080 |
| define_struct_inline_empty.test | RUN | 0.274487 | 0.702325 | 0.788891 | 0.001285 | 0.001194 | 0.001094 |
| define_struct_inline_move.test | RUN | 0.171879 | 0.397143 | 0.478529 | 0.001206 | 0.001188 | 0.001300 |
| define_assoc_struct.test | RUN | 0.308361 | 0.823535 | 0.906939 | 0.001356 | 0.001434 | 0.001291 |
| define_assoc_struct_empty.test | RUN | 0.279507 | 0.705409 | 0.773976 | 0.001261 | 0.001350 | 0.001195 |
| define_assoc_struct_move.test | RUN | 0.177296 | 0.395885 | 0.461687 | 0.001568 | 0.001190 | 0.001349 |
| define_tpl_struct.test | RUN | 0.311995 | 0.818893 | 0.911242 | 0.001227 | 0.001218 | 0.001260 |
| define_tpl_struct_empty.test | RUN | 0.273991 | 0.700345 | 0.798564 | 0.001265 | 0.001437 | 0.001212 |
| define_tpl_struct_move.test | RUN | 0.175911 | 0.405209 | 0.474097 | 0.001378 | 0.001265 | 0.001100 |
| define_tpl_struct_inline.test | RUN | 0.317100 | 0.951972 | 0.997658 | 0.001274 | 0.001412 | 0.001248 |
| define_tpl_struct_inline_empty.test | RUN | 0.265035 | 0.704132 | 0.790412 | 0.001282 | 0.001239 | 0.001106 |
| define_tpl_struct_inline_move.test | RUN | 0.170386 | 0.394863 | 0.475542 | 0.001103 | 0.001263 | 0.001449 |
| define_assoc_tpl_struct.test | RUN | 0.317154 | 0.820467 | 0.949979 | 0.001366 | 0.001254 | 0.001237 |
| define_assoc_tpl_struct_empty.test | RUN | 0.280076 | 0.698150 | 0.799761 | 0.001193 | 0.001193 | 0.001179 |
| define_assoc_tpl_struct_move.test | RUN | 0.172043 | 0.397846 | 0.462368 | 0.001150 | 0.001296 | 0.001222 |
| std_tuple.test | RUN | 0.177679 | 0.450816 | 0.526448 | 0.001130 | 0.001194 | 0.001038 |
| std_tuple_iterator.test | RUN | 0.179508 | 0.466319 | 0.521415 | 0.001424 | 0.001356 | 0.001146 |
| ref_vector.test | RUN | 0.204128 | 0.478034 | 0.565840 | 0.001295 | 0.001306 | 0.001144 |
| flatten_view.test | RUN | 0.214013 | 0.600380 | 0.675524 | 0.001134 | 0.001186 | 0.001184 |
| github-159.test | COMPILE | 0.095770 | 0.215883 | 0.249184 | — | — | — |
| github-176.test | RUN | 0.196335 | 0.526564 | 0.558259 | 0.001401 | 0.001271 | 0.001114 |
| size.test | COMPILE | 0.168529 | 0.366564 | 0.449489 | — | — | — |
| fused.test | RUN | 0.236436 | 0.560268 | 0.656198 | 0.001295 | 0.001362 | 0.001161 |
| fused_function_object.test | RUN | 0.183813 | 0.418845 | 0.501589 | 0.001419 | 0.001325 | 0.001158 |
| fused_procedure.test | RUN | 0.238676 | 0.546315 | 0.633322 | 0.001244 | 0.001316 | 0.001247 |
| unfused.test | RUN | 0.191958 | 0.429141 | 0.511793 | 0.001490 | 0.001245 | 0.001285 |
| unfused_typed.test | RUN | 0.199216 | 0.466337 | 0.539730 | 0.001286 | 0.001193 | 0.001109 |
| make_fused.test | RUN | 0.236016 | 0.556950 | 0.669114 | 0.001507 | 0.001190 | 0.001176 |
| make_fused_function_object.test | RUN | 0.177771 | 0.424668 | 0.498550 | 0.001234 | 0.001126 | 0.001027 |
| make_fused_procedure.test | RUN | 0.238386 | 0.525389 | 0.646254 | 0.001443 | 0.001198 | 0.001396 |
| make_unfused.test | RUN | 0.195507 | 0.436221 | 0.515514 | 0.001323 | 0.001185 | 0.001156 |
| invoke.test | RUN | 0.457117 | 1.550876 | 1.783564 | 0.001332 | 0.001276 | 0.001387 |
| invoke_function_object.test | RUN | 0.227234 | 0.555852 | 0.658392 | 0.001202 | 0.001271 | 0.001181 |
| invoke_procedure.test | RUN | 0.358824 | 1.143472 | 1.321179 | 0.001247 | 0.001345 | 0.001330 |
| swap.test | RUN | 0.277924 | 0.708161 | 0.811602 | 0.001297 | 0.001381 | 0.001167 |
| is_sequence.test | COMPILE | 0.046406 | 0.101006 | 0.104589 | — | — | — |
| is_view.test | COMPILE | 0.045969 | 0.096666 | 0.108028 | — | — | — |
| pair_deque.test | COMPILE | 0.104374 | 0.227296 | 0.248425 | — | — | — |
| pair_list.test | COMPILE | 0.099712 | 0.222586 | 0.242017 | — | — | — |
| pair_map.test | COMPILE | 0.101423 | 0.229464 | 0.253165 | — | — | — |
| pair_set.test | COMPILE | 0.100710 | 0.224850 | 0.260662 | — | — | — |
| pair_vector.test | COMPILE | 0.100260 | 0.225416 | 0.253639 | — | — | — |
| pair_nest.test | COMPILE | 0.040298 | 0.089324 | 0.100752 | — | — | — |
| index_sequence.test | COMPILE | 0.033076 | 0.062285 | 0.077090 | — | — | — |
| and.test | COMPILE | 0.026166 | 0.047125 | 0.053804 | — | — | — |
| tag_of.test | COMPILE | 0.044196 | 0.094111 | 0.098051 | — | — | — |
| unused.test | COMPILE | 0.024673 | 0.059390 | 0.059125 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.044960 | 0.068352 | 0.093545 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.033447 | 0.084559 | 0.073076 | — | — | — |
| quick.test | RUN | 0.131365 | 0.311941 | 0.324254 | 0.000416 | 0.000893 | 0.000895 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.007×, 1.004× | 1.005× |
| clang | 1.010× | 1.017×, 1.003× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000836s | 0.000837s | 0.000849s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000816s | 0.000828s | 0.000856s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000827s | 0.000825s | 0.000843s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000827s | 0.000845s | 0.000828s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000833s | 0.000845s | 0.000866s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000826s | 0.000852s | 0.000842s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000830s | 0.000831s | 0.000858s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000826s | 0.000825s | 0.000855s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000836s | 0.000850s | 0.000855s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000826s | 0.000858s | 0.000843s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000848s | 0.000844s | 0.000840s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000815s | 0.000811s | 0.000835s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000839s | 0.000831s | 0.000858s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000840s | 0.000840s | 0.000840s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000842s | 0.000855s | 0.000862s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000827s | 0.000864s | 0.000829s | byte equality observed |
| adapt_struct.test | 10 | 0.000848s | 0.000834s | 0.000865s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000816s | 0.000850s | 0.000844s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000826s | 0.000845s | 0.000850s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000819s | 0.000845s | 0.000855s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000830s | 0.000830s | 0.000835s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000819s | 0.000828s | 0.000855s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000835s | 0.000816s | 0.000835s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000809s | 0.000838s | 0.000830s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000803s | 0.000826s | 0.000835s | byte equality observed |
| all.test | 10 | 0.000802s | 0.000830s | 0.000834s | byte equality observed |
| any.test | 10 | 0.000810s | 0.000832s | 0.000835s | byte equality observed |
| array.test | 10 | 0.000820s | 0.000835s | 0.000828s | byte equality observed |
| as_deque.test | 10 | 0.000801s | 0.000842s | 0.000795s | byte equality observed |
| as_list.test | 10 | 0.000842s | 0.000873s | 0.000860s | byte equality observed |
| as_map.test | 10 | 0.000830s | 0.000838s | 0.000823s | byte equality observed |
| as_map_assoc.test | 10 | 0.000817s | 0.000833s | 0.000822s | byte equality observed |
| as_set.test | 10 | 0.000849s | 0.000848s | 0.000825s | byte equality observed |
| as_vector.test | 10 | 0.000855s | 0.000869s | 0.000818s | byte equality observed |
| back_extended_deque.test | 10 | 0.000823s | 0.000822s | 0.000821s | byte equality observed |
| boost_array.test | 10 | 0.000818s | 0.000827s | 0.000802s | byte equality observed |
| boost_tuple.test | 10 | 0.000850s | 0.000835s | 0.000822s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000831s | 0.000840s | 0.000804s | byte equality observed |
| clear.test | 10 | 0.000830s | 0.000838s | 0.000821s | byte equality observed |
| cons.test | 10 | 0.000851s | 0.000871s | 0.000843s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000835s | 0.000843s | 0.000820s | byte equality observed |
| convert_deque.test | 10 | 0.000840s | 0.000825s | 0.000856s | byte equality observed |
| convert_list.test | 10 | 0.000824s | 0.000818s | 0.000820s | byte equality observed |
| convert_std_pair.test | 10 | 0.000856s | 0.000830s | 0.000851s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000833s | 0.000834s | 0.000846s | byte equality observed |
| convert_vector.test | 10 | 0.000831s | 0.000832s | 0.000844s | byte equality observed |
| copy.test | 10 | 0.000831s | 0.000835s | 0.000845s | byte equality observed |
| count.test | 10 | 0.000821s | 0.000846s | 0.000815s | byte equality observed |
| count_if.test | 10 | 0.000817s | 0.000826s | 0.000878s | byte equality observed |
| deduce_sequence.test | 10 | 0.000827s | 0.000829s | 0.000814s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000837s | 0.000865s | 0.000842s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000827s | 0.000844s | 0.000823s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000819s | 0.000807s | 0.000806s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000858s | 0.000864s | 0.000830s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000843s | 0.000848s | 0.000858s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000830s | 0.000808s | 0.000822s | byte equality observed |
| define_struct.test | 10 | 0.000838s | 0.000832s | 0.000842s | byte equality observed |
| define_struct_empty.test | 10 | 0.000820s | 0.000833s | 0.000834s | byte equality observed |
| define_struct_inline.test | 10 | 0.000834s | 0.000853s | 0.000841s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000827s | 0.000857s | 0.000868s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000807s | 0.000827s | 0.000836s | byte equality observed |
| define_struct_move.test | 10 | 0.000834s | 0.000831s | 0.000823s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000849s | 0.000845s | 0.000839s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000853s | 0.000836s | 0.000859s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000833s | 0.000863s | 0.000838s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000831s | 0.000834s | 0.000851s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000814s | 0.000816s | 0.000823s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000818s | 0.000855s | 0.000838s | byte equality observed |
| deque_comparison.test | 10 | 0.000819s | 0.000833s | 0.000834s | byte equality observed |
| deque_construction.test | 10 | 0.000849s | 0.000846s | 0.000848s | byte equality observed |
| deque_copy.test | 10 | 0.000824s | 0.000839s | 0.000861s | byte equality observed |
| deque_hash.test | 10 | 0.000853s | 0.000819s | 0.000822s | byte equality observed |
| deque_iterator.test | 10 | 0.000820s | 0.000783s | 0.000826s | byte equality observed |
| deque_make.test | 10 | 0.000836s | 0.000828s | 0.000835s | byte equality observed |
| deque_misc.test | 10 | 0.000838s | 0.000826s | 0.000824s | byte equality observed |
| deque_move.test | 10 | 0.000852s | 0.000846s | 0.000853s | byte equality observed |
| deque_mutate.test | 10 | 0.000825s | 0.000808s | 0.000826s | byte equality observed |
| deque_nest.test | 10 | 0.000818s | 0.000826s | 0.000833s | byte equality observed |
| deque_tie.test | 10 | 0.000824s | 0.000810s | 0.000821s | byte equality observed |
| deque_value_at.test | 10 | 0.000815s | 0.000803s | 0.000825s | byte equality observed |
| erase.test | 10 | 0.000831s | 0.000834s | 0.000866s | byte equality observed |
| erase_key.test | 10 | 0.000851s | 0.000830s | 0.000853s | byte equality observed |
| filter.test | 10 | 0.000849s | 0.000826s | 0.000867s | byte equality observed |
| filter_if.test | 10 | 0.000833s | 0.000856s | 0.000872s | byte equality observed |
| filter_view.test | 10 | 0.000829s | 0.000844s | 0.000851s | byte equality observed |
| find.test | 10 | 0.000846s | 0.000829s | 0.000846s | byte equality observed |
| find_if.test | 10 | 0.000862s | 0.000819s | 0.000853s | byte equality observed |
| flatten.test | 10 | 0.000842s | 0.000805s | 0.000844s | byte equality observed |
| flatten_view.test | 10 | 0.000835s | 0.000826s | 0.000842s | byte equality observed |
| fold.test | 10 | 0.000835s | 0.000824s | 0.000855s | byte equality observed |
| for_each.test | 10 | 0.000835s | 0.000825s | 0.000834s | byte equality observed |
| front_extended_deque.test | 10 | 0.000814s | 0.000813s | 0.000830s | byte equality observed |
| fused.test | 10 | 0.000835s | 0.000805s | 0.000827s | byte equality observed |
| fused_function_object.test | 10 | 0.000822s | 0.000794s | 0.000833s | byte equality observed |
| fused_procedure.test | 10 | 0.000825s | 0.000825s | 0.000831s | byte equality observed |
| github-176.test | 10 | 0.000812s | 0.000801s | 0.000868s | byte equality observed |
| hash.test | 10 | 0.000844s | 0.000825s | 0.000844s | byte equality observed |
| identity_view.test | 10 | 0.000836s | 0.000841s | 0.000867s | byte equality observed |
| insert.test | 10 | 0.000847s | 0.000857s | 0.000864s | byte equality observed |
| insert_range.test | 10 | 0.000862s | 0.000855s | 0.000850s | byte equality observed |
| invoke.test | 10 | 0.000833s | 0.000814s | 0.000807s | byte equality observed |
| invoke_function_object.test | 10 | 0.000829s | 0.000830s | 0.000852s | byte equality observed |
| invoke_procedure.test | 10 | 0.000826s | 0.000821s | 0.000830s | byte equality observed |
| io.test | 10 | 0.000944s | 0.000961s | 0.000925s | byte equality observed |
| iter_fold.test | 10 | 0.000833s | 0.000862s | 0.000851s | byte equality observed |
| iterator_range.test | 10 | 0.000841s | 0.000848s | 0.000837s | byte equality observed |
| join.test | 10 | 0.000807s | 0.000826s | 0.000815s | byte equality observed |
| joint_view.test | 10 | 0.000846s | 0.000870s | 0.000852s | byte equality observed |
| list_comparison.test | 10 | 0.000807s | 0.000823s | 0.000781s | byte equality observed |
| list_construction.test | 10 | 0.000818s | 0.000827s | 0.000800s | byte equality observed |
| list_copy.test | 10 | 0.000828s | 0.000847s | 0.000803s | byte equality observed |
| list_hash.test | 10 | 0.000806s | 0.000832s | 0.000824s | byte equality observed |
| list_iterator.test | 10 | 0.000812s | 0.000818s | 0.000823s | byte equality observed |
| list_make.test | 10 | 0.000818s | 0.000831s | 0.000814s | byte equality observed |
| list_misc.test | 10 | 0.000821s | 0.000807s | 0.000831s | byte equality observed |
| list_mutate.test | 10 | 0.000832s | 0.000824s | 0.000833s | byte equality observed |
| list_nest.test | 10 | 0.000817s | 0.000823s | 0.000862s | byte equality observed |
| list_tie.test | 10 | 0.000824s | 0.000824s | 0.000810s | byte equality observed |
| list_value_at.test | 10 | 0.000839s | 0.000835s | 0.000826s | byte equality observed |
| make_fused.test | 10 | 0.000819s | 0.000804s | 0.000857s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000838s | 0.000830s | 0.000827s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000821s | 0.000809s | 0.000835s | byte equality observed |
| make_list.test | 10 | 0.000825s | 0.000855s | 0.000842s | byte equality observed |
| make_unfused.test | 10 | 0.000808s | 0.000839s | 0.000837s | byte equality observed |
| make_vector.test | 10 | 0.000835s | 0.000854s | 0.000850s | byte equality observed |
| map.test | 10 | 0.000833s | 0.000832s | 0.000842s | byte equality observed |
| map_comparison.test | 10 | 0.000811s | 0.000815s | 0.000835s | byte equality observed |
| map_construction.test | 10 | 0.000816s | 0.000817s | 0.000831s | byte equality observed |
| map_copy.test | 10 | 0.000825s | 0.000801s | 0.000835s | byte equality observed |
| map_misc.test | 10 | 0.000817s | 0.000812s | 0.000818s | byte equality observed |
| map_move.test | 10 | 0.000841s | 0.000853s | 0.000826s | byte equality observed |
| map_mutate.test | 10 | 0.000818s | 0.000832s | 0.000820s | byte equality observed |
| map_tie.test | 10 | 0.000807s | 0.000829s | 0.000837s | byte equality observed |
| move.test | 10 | 0.000810s | 0.000826s | 0.000873s | byte equality observed |
| nil.test | 10 | 0.000814s | 0.000815s | 0.000845s | byte equality observed |
| none.test | 10 | 0.000814s | 0.000813s | 0.000840s | byte equality observed |
| nview.test | 10 | 0.000828s | 0.000833s | 0.000837s | byte equality observed |
| pop_back.test | 10 | 0.000845s | 0.000848s | 0.000856s | byte equality observed |
| pop_front.test | 10 | 0.000848s | 0.000846s | 0.000849s | byte equality observed |
| push_back.test | 10 | 0.000856s | 0.000831s | 0.000837s | byte equality observed |
| push_front.test | 10 | 0.000847s | 0.000847s | 0.000867s | byte equality observed |
| quick.test | 10 | 0.000377s | 0.000815s | 0.000815s | byte equality observed |
| ref_vector.test | 10 | 0.000836s | 0.000822s | 0.000845s | byte equality observed |
| remove.test | 10 | 0.000851s | 0.000862s | 0.000865s | byte equality observed |
| remove_if.test | 10 | 0.000847s | 0.000852s | 0.000852s | byte equality observed |
| repetitive_view.test | 10 | 0.000810s | 0.000808s | 0.000831s | byte equality observed |
| replace.test | 10 | 0.000851s | 0.000834s | 0.000855s | byte equality observed |
| replace_if.test | 10 | 0.000842s | 0.000832s | 0.000834s | byte equality observed |
| reverse.test | 10 | 0.000835s | 0.000858s | 0.000861s | byte equality observed |
| reverse_fold.test | 10 | 0.000836s | 0.000853s | 0.000844s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000820s | 0.000823s | 0.000831s | byte equality observed |
| reverse_view.test | 10 | 0.000864s | 0.000861s | 0.000850s | byte equality observed |
| segmented_find.test | 10 | 0.000814s | 0.000840s | 0.000828s | byte equality observed |
| segmented_find_if.test | 10 | 0.000841s | 0.000836s | 0.000811s | byte equality observed |
| segmented_fold.test | 10 | 0.000846s | 0.000844s | 0.000851s | byte equality observed |
| segmented_for_each.test | 10 | 0.000852s | 0.000835s | 0.000838s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000873s | 0.000860s | 0.000848s | byte equality observed |
| set.test | 10 | 0.000857s | 0.000833s | 0.000844s | byte equality observed |
| single_view.test | 10 | 0.000854s | 0.000811s | 0.000842s | byte equality observed |
| std_array.test | 10 | 0.000822s | 0.000806s | 0.000840s | byte equality observed |
| std_pair.test | 10 | 0.000842s | 0.000849s | 0.000849s | byte equality observed |
| std_tuple.test | 10 | 0.000843s | 0.000823s | 0.000834s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000810s | 0.000819s | 0.000841s | byte equality observed |
| swap.test | 10 | 0.000825s | 0.000819s | 0.000826s | byte equality observed |
| transform.test | 10 | 0.000862s | 0.000832s | 0.000833s | byte equality observed |
| transform_view.test | 10 | 0.000863s | 0.000834s | 0.000838s | byte equality observed |
| tuple_comparison.test | 10 | 0.000831s | 0.000826s | 0.000812s | byte equality observed |
| tuple_construction.test | 10 | 0.000805s | 0.000830s | 0.000814s | byte equality observed |
| tuple_conversion.test | 10 | 0.000829s | 0.000836s | 0.000834s | byte equality observed |
| tuple_copy.test | 10 | 0.000842s | 0.000842s | 0.000849s | byte equality observed |
| tuple_element.test | 10 | 0.000828s | 0.000846s | 0.000824s | byte equality observed |
| tuple_hash.test | 10 | 0.000841s | 0.000841s | 0.000823s | byte equality observed |
| tuple_make.test | 10 | 0.000842s | 0.000823s | 0.000838s | byte equality observed |
| tuple_misc.test | 10 | 0.000822s | 0.000803s | 0.000847s | byte equality observed |
| tuple_mutate.test | 10 | 0.000814s | 0.000850s | 0.000811s | byte equality observed |
| tuple_nest.test | 10 | 0.000801s | 0.000821s | 0.000807s | byte equality observed |
| tuple_tie.test | 10 | 0.000844s | 0.000824s | 0.000840s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000829s | 0.000804s | 0.000825s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000838s | 0.000849s | 0.000839s | byte equality observed |
| unfused.test | 10 | 0.000823s | 0.000810s | 0.000839s | byte equality observed |
| unfused_typed.test | 10 | 0.000853s | 0.000810s | 0.000831s | byte equality observed |
| vector_comparison.test | 10 | 0.000836s | 0.000832s | 0.000812s | byte equality observed |
| vector_construction.test | 10 | 0.000840s | 0.000812s | 0.000838s | byte equality observed |
| vector_conversion.test | 10 | 0.000839s | 0.000804s | 0.000830s | byte equality observed |
| vector_copy.test | 10 | 0.000841s | 0.000843s | 0.000816s | byte equality observed |
| vector_hash.test | 10 | 0.000870s | 0.000841s | 0.000821s | byte equality observed |
| vector_iterator.test | 10 | 0.000826s | 0.000817s | 0.000829s | byte equality observed |
| vector_make.test | 10 | 0.000828s | 0.000825s | 0.000814s | byte equality observed |
| vector_misc.test | 10 | 0.000837s | 0.000841s | 0.000832s | byte equality observed |
| vector_move.test | 10 | 0.000837s | 0.000825s | 0.000842s | byte equality observed |
| vector_mutate.test | 10 | 0.000813s | 0.000831s | 0.000828s | byte equality observed |
| vector_n.test | 10 | 0.000836s | 0.000862s | 0.000845s | byte equality observed |
| vector_nest.test | 10 | 0.000810s | 0.000823s | 0.000838s | byte equality observed |
| vector_tie.test | 10 | 0.000795s | 0.000836s | 0.000831s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000831s | 0.000825s | 0.000834s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000810s | 0.000823s | 0.000827s | byte equality observed |
| vector_value_at.test | 10 | 0.000828s | 0.000827s | 0.000850s | byte equality observed |
| zip.test | 10 | 0.000814s | 0.000817s | 0.000837s | byte equality observed |
| zip2.test | 10 | 0.000826s | 0.000822s | 0.000835s | byte equality observed |
| zip_ignore.test | 10 | 0.000849s | 0.000811s | 0.000843s | byte equality observed |
| zip_view.test | 10 | 0.000818s | 0.000828s | 0.000818s | byte equality observed |
| zip_view2.test | 10 | 0.000817s | 0.000809s | 0.000847s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000812s | 0.000799s | 0.000823s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
