# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.274761 | 0.624475 | 0.814699 | 0.001025 | 0.001139 | 0.001284 |
| any.test | RUN | 0.270572 | 0.594947 | 0.770968 | 0.001256 | 0.001102 | 0.001287 |
| clear.test | RUN | 0.198756 | 0.557675 | 0.647176 | 0.000994 | 0.001463 | 0.001203 |
| copy.test | RUN | 0.167489 | 0.409187 | 0.520780 | 0.001284 | 0.001246 | 0.001285 |
| count.test | RUN | 0.186680 | 0.453425 | 0.576754 | 0.001250 | 0.001367 | 0.001428 |
| count_if.test | RUN | 0.173790 | 0.418330 | 0.524754 | 0.001321 | 0.001195 | 0.001248 |
| erase.test | RUN | 0.252886 | 0.750588 | 0.876695 | 0.001263 | 0.001320 | 0.001259 |
| erase_key.test | RUN | 0.243490 | 0.742448 | 0.823198 | 0.001156 | 0.001225 | 0.001264 |
| filter.test | RUN | 0.221124 | 0.619750 | 0.754841 | 0.001282 | 0.001346 | 0.001283 |
| filter_if.test | RUN | 0.243960 | 0.731968 | 0.880334 | 0.000973 | 0.001175 | 0.001362 |
| find.test | RUN | 0.207031 | 0.512889 | 0.663666 | 0.001124 | 0.001171 | 0.001161 |
| find_if.test | RUN | 0.200044 | 0.449423 | 0.607759 | 0.001256 | 0.001219 | 0.001282 |
| fold.test | RUN | 0.219542 | 0.571110 | 0.754644 | 0.001365 | 0.001214 | 0.001282 |
| for_each.test | RUN | 0.198131 | 0.528687 | 0.644529 | 0.001473 | 0.001280 | 0.001401 |
| insert.test | RUN | 0.299598 | 0.924589 | 1.073061 | 0.001141 | 0.001386 | 0.001479 |
| insert_range.test | RUN | 0.289991 | 0.935763 | 1.068120 | 0.001230 | 0.001260 | 0.001226 |
| iter_fold.test | RUN | 0.343191 | 0.862350 | 1.236760 | 0.001315 | 0.001203 | 0.001263 |
| move.test | RUN | 0.170120 | 0.419868 | 0.527253 | 0.001398 | 0.001131 | 0.001267 |
| none.test | RUN | 0.269386 | 0.596134 | 0.788576 | 0.001151 | 0.001182 | 0.001180 |
| pop_back.test | RUN | 0.265020 | 0.806945 | 0.942139 | 0.001331 | 0.001171 | 0.001406 |
| pop_front.test | RUN | 0.228552 | 0.671308 | 0.766721 | 0.001348 | 0.001394 | 0.001257 |
| push_back.test | RUN | 0.289669 | 0.939928 | 1.023213 | 0.001359 | 0.001301 | 0.001163 |
| push_front.test | RUN | 0.254435 | 0.779332 | 0.860819 | 0.001449 | 0.001280 | 0.001166 |
| remove.test | RUN | 0.282013 | 0.887790 | 1.040579 | 0.001250 | 0.001256 | 0.001118 |
| remove_if.test | RUN | 0.248725 | 0.736642 | 0.883473 | 0.001310 | 0.001314 | 0.001222 |
| replace.test | RUN | 0.240888 | 0.724787 | 0.806123 | 0.001202 | 0.001170 | 0.001316 |
| replace_if.test | RUN | 0.237494 | 0.730227 | 0.814063 | 0.001412 | 0.001333 | 0.001345 |
| reverse_fold.test | RUN | 0.357746 | 0.997749 | 1.407315 | 0.001318 | 0.001339 | 0.001286 |
| reverse_iter_fold.test | RUN | 0.367261 | 1.040294 | 1.452544 | 0.000921 | 0.001222 | 0.001426 |
| reverse.test | RUN | 0.238474 | 0.742142 | 0.832605 | 0.001296 | 0.001327 | 0.001332 |
| segmented_for_each.test | RUN | 0.402475 | 1.409973 | 1.672564 | 0.001306 | 0.001239 | 0.001340 |
| segmented_find.test | RUN | 0.256322 | 0.726328 | 0.928435 | 0.001281 | 0.001203 | 0.001290 |
| segmented_find_if.test | RUN | 0.245707 | 0.760894 | 0.929009 | 0.001229 | 0.001285 | 0.001245 |
| segmented_fold.test | RUN | 0.313349 | 0.976698 | 1.193562 | 0.001263 | 0.001198 | 0.001287 |
| transform.test | RUN | 0.251150 | 0.781845 | 0.870581 | 0.001384 | 0.001154 | 0.001269 |
| join.test | RUN | 0.185169 | 0.484261 | 0.606968 | 0.001332 | 0.001177 | 0.001382 |
| zip.test | RUN | 0.314660 | 0.866623 | 1.142814 | 0.001138 | 0.001295 | 0.001284 |
| zip2.test | RUN | 0.313267 | 0.853837 | 1.110260 | 0.001289 | 0.001258 | 0.001180 |
| zip_ignore.test | RUN | 0.237515 | 0.581922 | 0.752834 | 0.001207 | 0.001205 | 0.001279 |
| flatten.test | RUN | 0.220773 | 0.655180 | 0.760092 | 0.001263 | 0.001164 | 0.001291 |
| ticket-5490.test | COMPILE | 0.119193 | 0.271774 | 0.336098 | — | — | — |
| as_deque.test | RUN | 0.224698 | 0.607668 | 0.811583 | 0.001349 | 0.001222 | 0.001258 |
| as_list.test | RUN | 0.252036 | 0.771716 | 0.868098 | 0.001302 | 0.001321 | 0.001398 |
| as_map.test | RUN | 0.254319 | 0.753577 | 0.864888 | 0.001370 | 0.001264 | 0.001319 |
| as_map_assoc.test | RUN | 0.247537 | 0.702070 | 0.819951 | 0.001144 | 0.001244 | 0.001299 |
| as_set.test | RUN | 0.287988 | 0.875866 | 1.025333 | 0.001298 | 0.001156 | 0.001344 |
| as_vector.test | RUN | 0.258697 | 0.785974 | 0.894159 | 0.001069 | 0.001114 | 0.001348 |
| boost_tuple.test | RUN | 0.257666 | 0.763935 | 0.887086 | 0.001163 | 0.001227 | 0.001254 |
| boost_tuple_iterator.test | RUN | 0.173042 | 0.444581 | 0.528300 | 0.001197 | 0.001197 | 0.001396 |
| cons.test | RUN | 0.323322 | 0.864246 | 1.040943 | 0.001207 | 0.001186 | 0.001222 |
| convert_boost_tuple.test | RUN | 0.205131 | 0.661584 | 0.676106 | 0.001365 | 0.001222 | 0.001145 |
| convert_deque.test | RUN | 0.203515 | 0.655337 | 0.672712 | 0.001175 | 0.001251 | 0.001047 |
| convert_list.test | RUN | 0.202789 | 0.669406 | 0.697531 | 0.001155 | 0.000828 | 0.001187 |
| convert_std_pair.test | RUN | 0.210839 | 0.665960 | 0.698536 | 0.001310 | 0.001227 | 0.001181 |
| convert_std_tuple.test | RUN | 0.202478 | 0.653044 | 0.691687 | 0.001169 | 0.001404 | 0.001258 |
| convert_vector.test | RUN | 0.204998 | 0.649323 | 0.684455 | 0.001038 | 0.001196 | 0.001424 |
| filter_view.test | RUN | 0.244568 | 0.685675 | 0.810499 | 0.001342 | 0.001071 | 0.001303 |
| hash.test | RUN | 0.240755 | 0.630479 | 0.774620 | 0.001290 | 0.001220 | 0.001235 |
| io.test | RUN | 0.269077 | 0.894424 | 0.947903 | 0.001225 | 0.001619 | 0.001772 |
| iterator_range.test | RUN | 0.231810 | 0.658671 | 0.777799 | 0.001168 | 0.001175 | 0.001462 |
| joint_view.test | RUN | 0.312047 | 1.103941 | 1.180553 | 0.001350 | 0.001151 | 0.001305 |
| list_comparison.test | RUN | 0.174243 | 0.467579 | 0.564705 | 0.001203 | 0.001280 | 0.001359 |
| list_construction.test | RUN | 0.176294 | 0.430690 | 0.553104 | 0.001217 | 0.001230 | 0.001255 |
| list_copy.test | RUN | 0.263393 | 0.813067 | 0.964935 | 0.001264 | 0.001160 | 0.001451 |
| list_iterator.test | RUN | 0.172967 | 0.449836 | 0.524324 | 0.001202 | 0.001158 | 0.001231 |
| list_hash.test | RUN | 0.234974 | 0.915152 | 0.780982 | 0.001116 | 0.001282 | 0.001278 |
| list_make.test | RUN | 0.191477 | 0.494961 | 0.610417 | 0.001115 | 0.001054 | 0.001361 |
| list_misc.test | RUN | 0.235884 | 0.576247 | 0.724095 | 0.001160 | 0.001156 | 0.001365 |
| list_mutate.test | RUN | 0.162979 | 0.394026 | 0.481242 | 0.001069 | 0.001242 | 0.001375 |
| list_nest.test | RUN | 0.326651 | 1.121850 | 1.332339 | 0.001145 | 0.001155 | 0.001125 |
| list_tie.test | RUN | 0.171866 | 0.452865 | 0.539451 | 0.001243 | 0.001164 | 0.001285 |
| list_value_at.test | RUN | 0.169284 | 0.402284 | 0.517574 | 0.001099 | 0.001024 | 0.001462 |
| deque_comparison.test | RUN | 0.177857 | 0.462411 | 0.557475 | 0.001172 | 0.001304 | 0.001197 |
| deque_construction.test | RUN | 0.176679 | 0.445520 | 0.562446 | 0.001224 | 0.001291 | 0.001279 |
| deque_copy.test | RUN | 0.256770 | 0.770779 | 0.895157 | 0.001166 | 0.001240 | 0.001246 |
| deque_iterator.test | RUN | 0.172299 | 0.469280 | 0.538858 | 0.001324 | 0.001180 | 0.001256 |
| deque_hash.test | RUN | 0.236835 | 0.890634 | 0.795318 | 0.001203 | 0.001366 | 0.001233 |
| deque_is_constructible.test | COMPILE | 0.096900 | 0.204670 | 0.253526 | — | — | — |
| deque_make.test | RUN | 0.179299 | 0.459943 | 0.575887 | 0.001323 | 0.001279 | 0.001271 |
| deque_misc.test | RUN | 0.233217 | 0.582626 | 0.709005 | 0.000944 | 0.001217 | 0.001173 |
| deque_move.test | RUN | 0.182100 | 0.496335 | 0.548755 | 0.001234 | 0.001223 | 0.001250 |
| deque_mutate.test | RUN | 0.161316 | 0.382203 | 0.479905 | 0.001207 | 0.001233 | 0.001158 |
| deque_nest.test | RUN | 0.475265 | 1.817398 | 2.182359 | 0.001191 | 0.001229 | 0.001322 |
| deque_tie.test | RUN | 0.166909 | 0.405085 | 0.509794 | 0.000963 | 0.001372 | 0.001166 |
| deque_value_at.test | RUN | 0.165087 | 0.410465 | 0.511571 | 0.001055 | 0.001192 | 0.001332 |
| front_extended_deque.test | RUN | 0.239079 | 0.582996 | 0.747967 | 0.001116 | 0.001312 | 0.001344 |
| back_extended_deque.test | RUN | 0.234470 | 0.593626 | 0.737999 | 0.001114 | 0.001096 | 0.001257 |
| make_list.test | RUN | 0.181969 | 0.498060 | 0.607051 | 0.001148 | 0.001342 | 0.001328 |
| make_vector.test | RUN | 0.184108 | 0.476452 | 0.568819 | 0.001130 | 0.001411 | 0.001313 |
| map.test | RUN | 0.253353 | 0.762815 | 0.831406 | 0.001337 | 0.001339 | 0.001187 |
| map_comparison.test | RUN | 0.178667 | 0.473345 | 0.576236 | 0.001247 | 0.001172 | 0.001394 |
| map_construction.test | RUN | 0.180242 | 0.465266 | 0.560502 | 0.001231 | 0.001202 | 0.001332 |
| map_copy.test | RUN | 0.214963 | 0.569911 | 0.710632 | 0.001126 | 0.001223 | 0.001249 |
| map_misc.test | RUN | 0.226669 | 0.592039 | 0.699266 | 0.001284 | 0.001261 | 0.001442 |
| map_move.test | RUN | 0.185094 | 0.492795 | 0.558763 | 0.001255 | 0.001234 | 0.001086 |
| map_mutate.test | RUN | 0.161745 | 0.396580 | 0.477845 | 0.001068 | 0.001382 | 0.001189 |
| map_tie.test | RUN | 0.170192 | 0.388284 | 0.498904 | 0.001202 | 0.001232 | 0.001374 |
| nil.test | RUN | 0.114373 | 0.283945 | 0.345553 | 0.001230 | 0.001223 | 0.001426 |
| nview.test | RUN | 0.226104 | 0.577313 | 0.712831 | 0.001282 | 0.001252 | 0.001419 |
| reverse_view.test | RUN | 0.294124 | 0.952272 | 1.063409 | 0.001244 | 0.001337 | 0.001288 |
| segmented_iterator_range.test | RUN | 0.350515 | 1.108828 | 1.344462 | 0.001367 | 0.001299 | 0.001275 |
| set.test | RUN | 0.226327 | 0.655369 | 0.751690 | 0.001152 | 0.001343 | 0.001389 |
| single_view.test | RUN | 0.209775 | 0.584867 | 0.686069 | 0.001178 | 0.001162 | 0.001145 |
| std_pair.test | RUN | 0.264517 | 0.749655 | 0.883897 | 0.001323 | 0.001325 | 0.001144 |
| boost_array.test | RUN | 0.213159 | 0.516525 | 0.657140 | 0.001292 | 0.001399 | 0.001218 |
| array.test | RUN | 0.213766 | 0.515818 | 0.647232 | 0.001205 | 0.001175 | 0.001142 |
| std_array.test | RUN | 0.212796 | 0.521613 | 0.633523 | 0.001146 | 0.001101 | 0.001140 |
| tuple_comparison.test | RUN | 0.189001 | 0.487611 | 0.585063 | 0.000871 | 0.001221 | 0.001250 |
| tuple_construction.test | RUN | 0.195281 | 0.484996 | 0.599158 | 0.001235 | 0.001161 | 0.001115 |
| tuple_conversion.test | RUN | 0.400952 | 1.528859 | 1.995337 | 0.001122 | 0.001263 | 0.001413 |
| tuple_copy.test | RUN | 0.278119 | 0.865047 | 1.032883 | 0.001254 | 0.001062 | 0.001101 |
| tuple_element.test | RUN | 0.175376 | 0.438322 | 0.554042 | 0.001060 | 0.001315 | 0.001199 |
| tuple_make.test | RUN | 0.198488 | 0.504847 | 0.613414 | 0.001156 | 0.001217 | 0.001032 |
| tuple_misc.test | RUN | 0.245456 | 0.624432 | 0.807085 | 0.001127 | 0.001241 | 0.001256 |
| tuple_mutate.test | RUN | 0.174313 | 0.404493 | 0.516856 | 0.001287 | 0.001201 | 0.001430 |
| tuple_nest.test | RUN | 0.669011 | 3.151156 | 3.731425 | 0.001117 | 0.001272 | 0.001300 |
| tuple_hash.test | RUN | 0.248104 | 0.918616 | 0.793805 | 0.001251 | 0.001216 | 0.001214 |
| tuple_tie.test | RUN | 0.182368 | 0.454111 | 0.572432 | 0.001467 | 0.001103 | 0.001261 |
| tuple_traits__maybe_variadic.test | RUN | 0.195301 | 0.561576 | 0.601388 | 0.001409 | 0.001202 | 0.001139 |
| tuple_traits__no_variadic.test | RUN | 0.220925 | 0.578693 | 0.647879 | 0.001157 | 0.001218 | 0.001312 |
| transform_view.test | RUN | 0.296211 | 0.936818 | 1.060025 | 0.001203 | 0.001195 | 0.001236 |
| identity_view.test | RUN | 0.278419 | 0.886651 | 1.006094 | 0.001221 | 0.001261 | 0.001317 |
| vector_comparison.test | RUN | 0.177014 | 0.473809 | 0.550222 | 0.001319 | 0.001214 | 0.001353 |
| vector_construction.test | RUN | 0.177789 | 0.438610 | 0.546592 | 0.001194 | 0.001326 | 0.001316 |
| vector_conversion.test | RUN | 0.484572 | 2.032401 | 2.570671 | 0.001405 | 0.001314 | 0.001416 |
| vector_copy.test | RUN | 0.270586 | 0.850395 | 1.017161 | 0.001130 | 0.001204 | 0.001126 |
| vector_iterator.test | RUN | 0.169185 | 0.463802 | 0.559021 | 0.001366 | 0.001286 | 0.001200 |
| vector_make.test | RUN | 0.182031 | 0.467187 | 0.587664 | 0.000888 | 0.001304 | 0.001229 |
| vector_misc.test | RUN | 0.233243 | 0.577197 | 0.713338 | 0.001179 | 0.001193 | 0.001171 |
| vector_move.test | RUN | 0.178723 | 0.495788 | 0.551480 | 0.000981 | 0.001291 | 0.001126 |
| vector_mutate.test | RUN | 0.159598 | 0.383398 | 0.516750 | 0.001163 | 0.001217 | 0.001164 |
| vector_n.test | RUN | 0.199960 | 0.490578 | 0.654363 | 0.001423 | 0.001328 | 0.001318 |
| vector_nest.test | RUN | 0.711968 | 3.253243 | 3.777222 | 0.001249 | 0.001075 | 0.001192 |
| vector_hash.test | RUN | 0.233709 | 0.913098 | 0.747425 | 0.001162 | 0.001200 | 0.001378 |
| vector_tie.test | RUN | 0.169693 | 0.427232 | 0.543009 | 0.001380 | 0.001326 | 0.001263 |
| vector_traits__maybe_variadic.test | RUN | 0.188948 | 0.506840 | 0.544462 | 0.001195 | 0.001154 | 0.001340 |
| vector_traits__no_variadic.test | RUN | 0.193854 | 0.538970 | 0.588797 | 0.001190 | 0.001200 | 0.001251 |
| vector_value_at.test | RUN | 0.165109 | 0.406637 | 0.502682 | 0.001170 | 0.001279 | 0.001205 |
| zip_view.test | RUN | 0.339899 | 0.964089 | 1.289995 | 0.001512 | 0.001291 | 0.001310 |
| zip_view2.test | RUN | 0.270732 | 0.757187 | 1.003464 | 0.001227 | 0.001233 | 0.001224 |
| zip_view_ignore.test | RUN | 0.255873 | 0.681306 | 0.856919 | 0.001100 | 0.001141 | 0.001203 |
| repetitive_view.test | RUN | 0.438680 | 1.275053 | 1.703783 | 0.001292 | 0.001342 | 0.001340 |
| deduce_sequence.test | RUN | 0.210126 | 0.532550 | 0.720221 | 0.001146 | 0.001185 | 0.001343 |
| adapt_adt_named.test | RUN | 0.250505 | 0.773477 | 0.862589 | 0.001146 | 0.001021 | 0.001293 |
| adapt_adt_named_empty.test | RUN | 0.221739 | 0.617355 | 0.696880 | 0.001122 | 0.001201 | 0.001286 |
| adapt_adt.test | RUN | 0.288022 | 1.006319 | 1.049645 | 0.001204 | 0.001210 | 0.001329 |
| adapt_adt_empty.test | RUN | 0.216575 | 0.600034 | 0.691978 | 0.001174 | 0.001213 | 0.001352 |
| adapt_assoc_adt_named.test | RUN | 0.276519 | 0.800785 | 0.925394 | 0.001179 | 0.001204 | 0.001397 |
| adapt_assoc_adt_named_empty.test | RUN | 0.216652 | 0.622373 | 0.696382 | 0.001089 | 0.001214 | 0.001344 |
| adapt_assoc_adt.test | RUN | 0.285850 | 0.805612 | 0.964511 | 0.001347 | 0.001311 | 0.001192 |
| adapt_assoc_adt_empty.test | RUN | 0.218718 | 0.605840 | 0.706423 | 0.001294 | 0.001255 | 0.001250 |
| adapt_assoc_struct_named.test | RUN | 0.274079 | 0.783236 | 0.895496 | 0.001141 | 0.001236 | 0.001139 |
| adapt_assoc_struct_named_empty.test | RUN | 0.220424 | 0.607859 | 0.688807 | 0.001239 | 0.001362 | 0.001215 |
| adapt_assoc_struct.test | RUN | 0.246066 | 0.743190 | 0.858329 | 0.001371 | 0.001209 | 0.001307 |
| adapt_assoc_struct_empty.test | RUN | 0.214284 | 0.599972 | 0.703568 | 0.001164 | 0.001306 | 0.001136 |
| adapt_assoc_tpl_adt.test | RUN | 0.296456 | 0.833647 | 0.989862 | 0.001147 | 0.001281 | 0.001387 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.219098 | 0.619029 | 0.703332 | 0.001226 | 0.001279 | 0.001419 |
| adapt_assoc_tpl_struct.test | RUN | 0.242674 | 0.723229 | 0.834221 | 0.001213 | 0.001191 | 0.001368 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.215353 | 0.607492 | 0.712854 | 0.001208 | 0.001170 | 0.001102 |
| adapt_struct_named.test | RUN | 0.243492 | 0.739575 | 0.828816 | 0.001281 | 0.001317 | 0.001205 |
| adapt_struct_named_empty.test | RUN | 0.225834 | 0.612668 | 0.697833 | 0.001167 | 0.001261 | 0.001278 |
| adapt_struct.test | RUN | 0.273985 | 0.849348 | 0.963823 | 0.001273 | 0.001237 | 0.001195 |
| adapt_struct_empty.test | RUN | 0.214476 | 0.610594 | 0.702311 | 0.001333 | 0.001366 | 0.001194 |
| adapt_tpl_adt.test | RUN | 0.282052 | 1.002091 | 0.994528 | 0.001278 | 0.001234 | 0.001202 |
| adapt_tpl_adt_empty.test | RUN | 0.226241 | 0.616866 | 0.714289 | 0.001187 | 0.001301 | 0.001307 |
| adapt_tpl_struct.test | RUN | 0.232749 | 0.697128 | 0.780785 | 0.001205 | 0.001238 | 0.001165 |
| adapt_tpl_struct_empty.test | RUN | 0.218082 | 0.606810 | 0.708738 | 0.001164 | 0.001222 | 0.001362 |
| adt_attribute_proxy.test | RUN | 0.241908 | 0.606102 | 0.739826 | 0.001284 | 0.001323 | 0.001339 |
| define_struct.test | RUN | 0.293253 | 0.848365 | 0.999438 | 0.001152 | 0.001161 | 0.001296 |
| define_struct_empty.test | RUN | 0.261412 | 0.696434 | 0.801449 | 0.001241 | 0.001064 | 0.001283 |
| define_struct_move.test | RUN | 0.162921 | 0.381877 | 0.478870 | 0.001254 | 0.001221 | 0.001225 |
| define_struct_inline.test | RUN | 0.315596 | 1.005750 | 1.112182 | 0.001338 | 0.001232 | 0.001368 |
| define_struct_inline_empty.test | RUN | 0.263702 | 0.709841 | 0.816392 | 0.001113 | 0.001282 | 0.001238 |
| define_struct_inline_move.test | RUN | 0.171060 | 0.379934 | 0.481088 | 0.001224 | 0.001377 | 0.001356 |
| define_assoc_struct.test | RUN | 0.286419 | 0.803016 | 0.952465 | 0.001312 | 0.001225 | 0.001289 |
| define_assoc_struct_empty.test | RUN | 0.262677 | 0.686339 | 0.816675 | 0.001325 | 0.001250 | 0.001382 |
| define_assoc_struct_move.test | RUN | 0.163439 | 0.386724 | 0.492449 | 0.001252 | 0.001206 | 0.001194 |
| define_tpl_struct.test | RUN | 0.288184 | 0.810510 | 0.947256 | 0.001288 | 0.001208 | 0.001214 |
| define_tpl_struct_empty.test | RUN | 0.260560 | 0.694525 | 0.821376 | 0.001102 | 0.001298 | 0.001074 |
| define_tpl_struct_move.test | RUN | 0.166349 | 0.397594 | 0.491056 | 0.001159 | 0.001211 | 0.001210 |
| define_tpl_struct_inline.test | RUN | 0.303104 | 0.943193 | 1.049124 | 0.001162 | 0.001336 | 0.001279 |
| define_tpl_struct_inline_empty.test | RUN | 0.260929 | 0.699669 | 0.825628 | 0.001306 | 0.001159 | 0.001439 |
| define_tpl_struct_inline_move.test | RUN | 0.169881 | 0.376894 | 0.495056 | 0.001200 | 0.001224 | 0.001362 |
| define_assoc_tpl_struct.test | RUN | 0.287449 | 0.813333 | 0.960057 | 0.001144 | 0.001347 | 0.001242 |
| define_assoc_tpl_struct_empty.test | RUN | 0.254530 | 0.697053 | 0.836924 | 0.001208 | 0.001218 | 0.001338 |
| define_assoc_tpl_struct_move.test | RUN | 0.168705 | 0.393191 | 0.479839 | 0.001253 | 0.001275 | 0.001325 |
| std_tuple.test | RUN | 0.169949 | 0.436374 | 0.534894 | 0.001147 | 0.001181 | 0.001385 |
| std_tuple_iterator.test | RUN | 0.174415 | 0.463016 | 0.552552 | 0.001315 | 0.001181 | 0.001322 |
| ref_vector.test | RUN | 0.192924 | 0.469992 | 0.574481 | 0.001276 | 0.001176 | 0.001362 |
| flatten_view.test | RUN | 0.212827 | 0.582217 | 0.693461 | 0.001230 | 0.001157 | 0.001270 |
| github-159.test | COMPILE | 0.091948 | 0.210908 | 0.255144 | — | — | — |
| github-176.test | RUN | 0.192184 | 0.517226 | 0.600104 | 0.001186 | 0.001201 | 0.001319 |
| size.test | COMPILE | 0.160610 | 0.364792 | 0.468013 | — | — | — |
| fused.test | RUN | 0.229414 | 0.537793 | 0.676059 | 0.001161 | 0.001250 | 0.001427 |
| fused_function_object.test | RUN | 0.172635 | 0.416162 | 0.516860 | 0.001333 | 0.001294 | 0.001437 |
| fused_procedure.test | RUN | 0.216797 | 0.522768 | 0.654715 | 0.001199 | 0.001324 | 0.001125 |
| unfused.test | RUN | 0.178229 | 0.427388 | 0.541354 | 0.001142 | 0.001236 | 0.001204 |
| unfused_typed.test | RUN | 0.179739 | 0.456468 | 0.551990 | 0.001178 | 0.001221 | 0.001326 |
| make_fused.test | RUN | 0.231381 | 0.545739 | 0.678975 | 0.001141 | 0.001224 | 0.001143 |
| make_fused_function_object.test | RUN | 0.169666 | 0.423928 | 0.522199 | 0.001186 | 0.001132 | 0.001288 |
| make_fused_procedure.test | RUN | 0.225358 | 0.529423 | 0.664877 | 0.001256 | 0.001229 | 0.001354 |
| make_unfused.test | RUN | 0.175111 | 0.417233 | 0.526185 | 0.001408 | 0.001216 | 0.001261 |
| invoke.test | RUN | 0.438164 | 1.534687 | 1.835700 | 0.001392 | 0.001247 | 0.001298 |
| invoke_function_object.test | RUN | 0.213639 | 0.548567 | 0.678981 | 0.001282 | 0.001251 | 0.001327 |
| invoke_procedure.test | RUN | 0.350350 | 1.159423 | 1.384793 | 0.001216 | 0.001245 | 0.001163 |
| swap.test | RUN | 0.269894 | 0.672488 | 0.861716 | 0.001147 | 0.001168 | 0.001302 |
| is_sequence.test | COMPILE | 0.043780 | 0.096857 | 0.108721 | — | — | — |
| is_view.test | COMPILE | 0.044715 | 0.096734 | 0.107785 | — | — | — |
| pair_deque.test | COMPILE | 0.094613 | 0.216512 | 0.279893 | — | — | — |
| pair_list.test | COMPILE | 0.095444 | 0.211876 | 0.278000 | — | — | — |
| pair_map.test | COMPILE | 0.095086 | 0.224541 | 0.266144 | — | — | — |
| pair_set.test | COMPILE | 0.099113 | 0.224403 | 0.259524 | — | — | — |
| pair_vector.test | COMPILE | 0.096854 | 0.222164 | 0.255344 | — | — | — |
| pair_nest.test | COMPILE | 0.039186 | 0.086483 | 0.102223 | — | — | — |
| index_sequence.test | COMPILE | 0.033423 | 0.060677 | 0.075208 | — | — | — |
| and.test | COMPILE | 0.025934 | 0.039091 | 0.055995 | — | — | — |
| tag_of.test | COMPILE | 0.044216 | 0.092570 | 0.101772 | — | — | — |
| unused.test | COMPILE | 0.022330 | 0.057535 | 0.062367 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.039421 | 0.094033 | 0.084181 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.026537 | 0.086196 | 0.084676 | — | — | — |
| quick.test | RUN | 0.125811 | 0.299917 | 0.336616 | 0.000393 | 0.000853 | 0.000893 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.004×, 1.010× | 1.003× |
| clang | 1.001× | 1.004×, 0.998× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000832s | 0.000805s | 0.000812s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000825s | 0.000816s | 0.000804s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000820s | 0.000828s | 0.000828s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000788s | 0.000823s | 0.000776s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000815s | 0.000816s | 0.000819s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000831s | 0.000839s | 0.000797s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000815s | 0.000840s | 0.000795s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000816s | 0.000848s | 0.000828s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000804s | 0.000817s | 0.000824s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000797s | 0.000828s | 0.000820s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000816s | 0.000815s | 0.000822s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000806s | 0.000814s | 0.000805s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000815s | 0.000817s | 0.000793s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000804s | 0.000798s | 0.000776s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000836s | 0.000808s | 0.000821s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000817s | 0.000858s | 0.000791s | byte equality observed |
| adapt_struct.test | 10 | 0.000819s | 0.000835s | 0.000798s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000804s | 0.000787s | 0.000818s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000819s | 0.000830s | 0.000812s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000811s | 0.000828s | 0.000795s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000829s | 0.000820s | 0.000801s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000828s | 0.000838s | 0.000814s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000792s | 0.000822s | 0.000825s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000819s | 0.000832s | 0.000783s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000795s | 0.000832s | 0.000798s | byte equality observed |
| all.test | 10 | 0.000809s | 0.000818s | 0.000790s | byte equality observed |
| any.test | 10 | 0.000817s | 0.000847s | 0.000805s | byte equality observed |
| array.test | 10 | 0.000787s | 0.000777s | 0.000841s | byte equality observed |
| as_deque.test | 10 | 0.000811s | 0.000784s | 0.000829s | byte equality observed |
| as_list.test | 10 | 0.000832s | 0.000824s | 0.000817s | byte equality observed |
| as_map.test | 10 | 0.000829s | 0.000794s | 0.000794s | byte equality observed |
| as_map_assoc.test | 10 | 0.000844s | 0.000797s | 0.000812s | byte equality observed |
| as_set.test | 10 | 0.000819s | 0.000811s | 0.000846s | byte equality observed |
| as_vector.test | 10 | 0.000834s | 0.000859s | 0.000824s | byte equality observed |
| back_extended_deque.test | 10 | 0.000829s | 0.000821s | 0.000798s | byte equality observed |
| boost_array.test | 10 | 0.000789s | 0.000810s | 0.000791s | byte equality observed |
| boost_tuple.test | 10 | 0.000826s | 0.000835s | 0.000808s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000792s | 0.000819s | 0.000804s | byte equality observed |
| clear.test | 10 | 0.000818s | 0.000813s | 0.000783s | byte equality observed |
| cons.test | 10 | 0.000809s | 0.000821s | 0.000820s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000787s | 0.000808s | 0.000779s | byte equality observed |
| convert_deque.test | 10 | 0.000785s | 0.000809s | 0.000798s | byte equality observed |
| convert_list.test | 10 | 0.000780s | 0.000786s | 0.000812s | byte equality observed |
| convert_std_pair.test | 10 | 0.000772s | 0.000789s | 0.000796s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000791s | 0.000807s | 0.000807s | byte equality observed |
| convert_vector.test | 10 | 0.000788s | 0.000813s | 0.000807s | byte equality observed |
| copy.test | 10 | 0.000782s | 0.000807s | 0.000801s | byte equality observed |
| count.test | 10 | 0.000779s | 0.000809s | 0.000789s | byte equality observed |
| count_if.test | 10 | 0.000781s | 0.000791s | 0.000792s | byte equality observed |
| deduce_sequence.test | 10 | 0.000786s | 0.000805s | 0.000801s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000817s | 0.000818s | 0.000797s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000793s | 0.000831s | 0.000795s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000775s | 0.000821s | 0.000785s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000823s | 0.000844s | 0.000795s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000801s | 0.000828s | 0.000801s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000781s | 0.000798s | 0.000815s | byte equality observed |
| define_struct.test | 10 | 0.000809s | 0.000815s | 0.000793s | byte equality observed |
| define_struct_empty.test | 10 | 0.000806s | 0.000821s | 0.000821s | byte equality observed |
| define_struct_inline.test | 10 | 0.000827s | 0.000833s | 0.000827s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000824s | 0.000827s | 0.000807s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000801s | 0.000804s | 0.000803s | byte equality observed |
| define_struct_move.test | 10 | 0.000825s | 0.000785s | 0.000775s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000832s | 0.000805s | 0.000798s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000803s | 0.000835s | 0.000806s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000847s | 0.000833s | 0.000832s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000829s | 0.000840s | 0.000831s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000813s | 0.000782s | 0.000813s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000799s | 0.000801s | 0.000785s | byte equality observed |
| deque_comparison.test | 10 | 0.000779s | 0.000777s | 0.000832s | byte equality observed |
| deque_construction.test | 10 | 0.000809s | 0.000786s | 0.000768s | byte equality observed |
| deque_copy.test | 10 | 0.000810s | 0.000811s | 0.000800s | byte equality observed |
| deque_hash.test | 10 | 0.000812s | 0.000816s | 0.000810s | byte equality observed |
| deque_iterator.test | 10 | 0.000788s | 0.000838s | 0.000801s | byte equality observed |
| deque_make.test | 10 | 0.000793s | 0.000780s | 0.000812s | byte equality observed |
| deque_misc.test | 10 | 0.000807s | 0.000780s | 0.000813s | byte equality observed |
| deque_move.test | 10 | 0.000794s | 0.000796s | 0.000836s | byte equality observed |
| deque_mutate.test | 10 | 0.000807s | 0.000786s | 0.000827s | byte equality observed |
| deque_nest.test | 10 | 0.000801s | 0.000797s | 0.000810s | byte equality observed |
| deque_tie.test | 10 | 0.000798s | 0.000817s | 0.000811s | byte equality observed |
| deque_value_at.test | 10 | 0.000777s | 0.000836s | 0.000818s | byte equality observed |
| erase.test | 10 | 0.000800s | 0.000841s | 0.000820s | byte equality observed |
| erase_key.test | 10 | 0.000819s | 0.000831s | 0.000780s | byte equality observed |
| filter.test | 10 | 0.000812s | 0.000792s | 0.000812s | byte equality observed |
| filter_if.test | 10 | 0.000850s | 0.000823s | 0.000829s | byte equality observed |
| filter_view.test | 10 | 0.000827s | 0.000819s | 0.000812s | byte equality observed |
| find.test | 10 | 0.000813s | 0.000855s | 0.000799s | byte equality observed |
| find_if.test | 10 | 0.000799s | 0.000851s | 0.000841s | byte equality observed |
| flatten.test | 10 | 0.000828s | 0.000802s | 0.000799s | byte equality observed |
| flatten_view.test | 10 | 0.000832s | 0.000791s | 0.000817s | byte equality observed |
| fold.test | 10 | 0.000838s | 0.000821s | 0.000822s | byte equality observed |
| for_each.test | 10 | 0.000847s | 0.000851s | 0.000807s | byte equality observed |
| front_extended_deque.test | 10 | 0.000796s | 0.000797s | 0.000784s | byte equality observed |
| fused.test | 10 | 0.000807s | 0.000775s | 0.000797s | byte equality observed |
| fused_function_object.test | 10 | 0.000806s | 0.000784s | 0.000793s | byte equality observed |
| fused_procedure.test | 10 | 0.000812s | 0.000776s | 0.000837s | byte equality observed |
| github-176.test | 10 | 0.000803s | 0.000777s | 0.000806s | byte equality observed |
| hash.test | 10 | 0.000799s | 0.000791s | 0.000813s | byte equality observed |
| identity_view.test | 10 | 0.000810s | 0.000820s | 0.000829s | byte equality observed |
| insert.test | 10 | 0.000817s | 0.000848s | 0.000869s | byte equality observed |
| insert_range.test | 10 | 0.000836s | 0.000838s | 0.000846s | byte equality observed |
| invoke.test | 10 | 0.000796s | 0.000809s | 0.000798s | byte equality observed |
| invoke_function_object.test | 10 | 0.000794s | 0.000803s | 0.000793s | byte equality observed |
| invoke_procedure.test | 10 | 0.000778s | 0.000799s | 0.000768s | byte equality observed |
| io.test | 10 | 0.000873s | 0.000908s | 0.000874s | byte equality observed |
| iter_fold.test | 10 | 0.000781s | 0.000819s | 0.000781s | byte equality observed |
| iterator_range.test | 10 | 0.000817s | 0.000841s | 0.000807s | byte equality observed |
| join.test | 10 | 0.000773s | 0.000781s | 0.000788s | byte equality observed |
| joint_view.test | 10 | 0.000815s | 0.000825s | 0.000860s | byte equality observed |
| list_comparison.test | 10 | 0.000793s | 0.000776s | 0.000811s | byte equality observed |
| list_construction.test | 10 | 0.000787s | 0.000789s | 0.000797s | byte equality observed |
| list_copy.test | 10 | 0.000823s | 0.000820s | 0.000816s | byte equality observed |
| list_hash.test | 10 | 0.000810s | 0.000785s | 0.000783s | byte equality observed |
| list_iterator.test | 10 | 0.000787s | 0.000775s | 0.000762s | byte equality observed |
| list_make.test | 10 | 0.000803s | 0.000806s | 0.000805s | byte equality observed |
| list_misc.test | 10 | 0.000821s | 0.000808s | 0.000789s | byte equality observed |
| list_mutate.test | 10 | 0.000815s | 0.000822s | 0.000791s | byte equality observed |
| list_nest.test | 10 | 0.000818s | 0.000826s | 0.000805s | byte equality observed |
| list_tie.test | 10 | 0.000800s | 0.000841s | 0.000828s | byte equality observed |
| list_value_at.test | 10 | 0.000798s | 0.000790s | 0.000821s | byte equality observed |
| make_fused.test | 10 | 0.000786s | 0.000784s | 0.000828s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000811s | 0.000795s | 0.000835s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000781s | 0.000796s | 0.000796s | byte equality observed |
| make_list.test | 10 | 0.000803s | 0.000814s | 0.000779s | byte equality observed |
| make_unfused.test | 10 | 0.000803s | 0.000832s | 0.000782s | byte equality observed |
| make_vector.test | 10 | 0.000802s | 0.000803s | 0.000783s | byte equality observed |
| map.test | 10 | 0.000829s | 0.000825s | 0.000807s | byte equality observed |
| map_comparison.test | 10 | 0.000794s | 0.000806s | 0.000760s | byte equality observed |
| map_construction.test | 10 | 0.000776s | 0.000780s | 0.000786s | byte equality observed |
| map_copy.test | 10 | 0.000795s | 0.000809s | 0.000773s | byte equality observed |
| map_misc.test | 10 | 0.000831s | 0.000829s | 0.000792s | byte equality observed |
| map_move.test | 10 | 0.000806s | 0.000807s | 0.000784s | byte equality observed |
| map_mutate.test | 10 | 0.000772s | 0.000789s | 0.000803s | byte equality observed |
| map_tie.test | 10 | 0.000785s | 0.000778s | 0.000759s | byte equality observed |
| move.test | 10 | 0.000789s | 0.000795s | 0.000818s | byte equality observed |
| nil.test | 10 | 0.000785s | 0.000800s | 0.000810s | byte equality observed |
| none.test | 10 | 0.000809s | 0.000779s | 0.000820s | byte equality observed |
| nview.test | 10 | 0.000807s | 0.000811s | 0.000793s | byte equality observed |
| pop_back.test | 10 | 0.000845s | 0.000843s | 0.000829s | byte equality observed |
| pop_front.test | 10 | 0.000822s | 0.000857s | 0.000793s | byte equality observed |
| push_back.test | 10 | 0.000822s | 0.000804s | 0.000822s | byte equality observed |
| push_front.test | 10 | 0.000808s | 0.000829s | 0.000820s | byte equality observed |
| quick.test | 10 | 0.000366s | 0.000774s | 0.000755s | byte equality observed |
| ref_vector.test | 10 | 0.000812s | 0.000813s | 0.000832s | byte equality observed |
| remove.test | 10 | 0.000856s | 0.000821s | 0.000838s | byte equality observed |
| remove_if.test | 10 | 0.000861s | 0.000835s | 0.000829s | byte equality observed |
| repetitive_view.test | 10 | 0.000812s | 0.000781s | 0.000848s | byte equality observed |
| replace.test | 10 | 0.000847s | 0.000815s | 0.000805s | byte equality observed |
| replace_if.test | 10 | 0.000845s | 0.000855s | 0.000830s | byte equality observed |
| reverse.test | 10 | 0.000821s | 0.000842s | 0.000810s | byte equality observed |
| reverse_fold.test | 10 | 0.000800s | 0.000816s | 0.000827s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000811s | 0.000811s | 0.000805s | byte equality observed |
| reverse_view.test | 10 | 0.000838s | 0.000808s | 0.000819s | byte equality observed |
| segmented_find.test | 10 | 0.000808s | 0.000810s | 0.000782s | byte equality observed |
| segmented_find_if.test | 10 | 0.000796s | 0.000796s | 0.000800s | byte equality observed |
| segmented_fold.test | 10 | 0.000824s | 0.000821s | 0.000810s | byte equality observed |
| segmented_for_each.test | 10 | 0.000826s | 0.000809s | 0.000834s | byte equality observed |
| segmented_iterator_range.test | 9 | 0.000835s | 0.000860s | 0.000813s | byte equality observed |
| set.test | 10 | 0.000839s | 0.000883s | 0.000819s | byte equality observed |
| single_view.test | 10 | 0.000814s | 0.000849s | 0.000823s | byte equality observed |
| std_array.test | 10 | 0.000776s | 0.000800s | 0.000822s | byte equality observed |
| std_pair.test | 10 | 0.000797s | 0.000825s | 0.000835s | byte equality observed |
| std_tuple.test | 10 | 0.000814s | 0.000786s | 0.000834s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000800s | 0.000784s | 0.000799s | byte equality observed |
| swap.test | 10 | 0.000810s | 0.000802s | 0.000787s | byte equality observed |
| transform.test | 10 | 0.000810s | 0.000824s | 0.000814s | byte equality observed |
| transform_view.test | 10 | 0.000821s | 0.000811s | 0.000825s | byte equality observed |
| tuple_comparison.test | 10 | 0.000804s | 0.000814s | 0.000829s | byte equality observed |
| tuple_construction.test | 10 | 0.000801s | 0.000827s | 0.000825s | byte equality observed |
| tuple_conversion.test | 10 | 0.000817s | 0.000777s | 0.000796s | byte equality observed |
| tuple_copy.test | 10 | 0.000796s | 0.000800s | 0.000794s | byte equality observed |
| tuple_element.test | 10 | 0.000804s | 0.000790s | 0.000806s | byte equality observed |
| tuple_hash.test | 10 | 0.000820s | 0.000815s | 0.000822s | byte equality observed |
| tuple_make.test | 10 | 0.000819s | 0.000818s | 0.000800s | byte equality observed |
| tuple_misc.test | 10 | 0.000767s | 0.000783s | 0.000797s | byte equality observed |
| tuple_mutate.test | 10 | 0.000783s | 0.000810s | 0.000818s | byte equality observed |
| tuple_nest.test | 10 | 0.000765s | 0.000836s | 0.000827s | byte equality observed |
| tuple_tie.test | 10 | 0.000800s | 0.000812s | 0.000785s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000803s | 0.000826s | 0.000779s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000795s | 0.000791s | 0.000781s | byte equality observed |
| unfused.test | 10 | 0.000806s | 0.000792s | 0.000795s | byte equality observed |
| unfused_typed.test | 10 | 0.000820s | 0.000821s | 0.000800s | byte equality observed |
| vector_comparison.test | 10 | 0.000790s | 0.000786s | 0.000799s | byte equality observed |
| vector_construction.test | 10 | 0.000796s | 0.000814s | 0.000780s | byte equality observed |
| vector_conversion.test | 10 | 0.000814s | 0.000825s | 0.000838s | byte equality observed |
| vector_copy.test | 10 | 0.000801s | 0.000807s | 0.000818s | byte equality observed |
| vector_hash.test | 10 | 0.000816s | 0.000795s | 0.000808s | byte equality observed |
| vector_iterator.test | 10 | 0.000798s | 0.000820s | 0.000807s | byte equality observed |
| vector_make.test | 10 | 0.000779s | 0.000816s | 0.000785s | byte equality observed |
| vector_misc.test | 10 | 0.000793s | 0.000826s | 0.000824s | byte equality observed |
| vector_move.test | 10 | 0.000793s | 0.000823s | 0.000794s | byte equality observed |
| vector_mutate.test | 10 | 0.000787s | 0.000818s | 0.000811s | byte equality observed |
| vector_n.test | 10 | 0.000794s | 0.000833s | 0.000835s | byte equality observed |
| vector_nest.test | 10 | 0.000792s | 0.000800s | 0.000808s | byte equality observed |
| vector_tie.test | 10 | 0.000802s | 0.000814s | 0.000808s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000793s | 0.000801s | 0.000812s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000789s | 0.000816s | 0.000800s | byte equality observed |
| vector_value_at.test | 10 | 0.000814s | 0.000807s | 0.000808s | byte equality observed |
| zip.test | 10 | 0.000818s | 0.000795s | 0.000792s | byte equality observed |
| zip2.test | 10 | 0.000825s | 0.000808s | 0.000771s | byte equality observed |
| zip_ignore.test | 10 | 0.000813s | 0.000782s | 0.000801s | byte equality observed |
| zip_view.test | 10 | 0.000816s | 0.000800s | 0.000783s | byte equality observed |
| zip_view2.test | 10 | 0.000802s | 0.000799s | 0.000829s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000776s | 0.000782s | 0.000799s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
