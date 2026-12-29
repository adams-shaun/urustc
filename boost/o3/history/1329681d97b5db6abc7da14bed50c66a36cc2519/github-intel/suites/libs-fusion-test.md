# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.283808 | 0.630679 | 0.797849 | 0.001109 | 0.001226 | 0.001006 |
| any.test | RUN | 0.278022 | 0.596798 | 0.753789 | 0.001254 | 0.001354 | 0.001066 |
| clear.test | RUN | 0.203363 | 0.557287 | 0.630591 | 0.000989 | 0.001189 | 0.001141 |
| copy.test | RUN | 0.173163 | 0.416693 | 0.524539 | 0.001257 | 0.001095 | 0.001213 |
| count.test | RUN | 0.190238 | 0.463674 | 0.559013 | 0.001241 | 0.001235 | 0.001142 |
| count_if.test | RUN | 0.176133 | 0.429739 | 0.507149 | 0.001213 | 0.001157 | 0.001072 |
| erase.test | RUN | 0.254095 | 0.767280 | 0.853284 | 0.001354 | 0.001154 | 0.001041 |
| erase_key.test | RUN | 0.246279 | 0.753577 | 0.804940 | 0.001386 | 0.001291 | 0.001068 |
| filter.test | RUN | 0.227977 | 0.639390 | 0.727948 | 0.001456 | 0.001254 | 0.001135 |
| filter_if.test | RUN | 0.254111 | 0.759870 | 0.848018 | 0.001311 | 0.001323 | 0.001127 |
| find.test | RUN | 0.213145 | 0.515716 | 0.648340 | 0.001147 | 0.001338 | 0.001051 |
| find_if.test | RUN | 0.202283 | 0.476887 | 0.590855 | 0.001213 | 0.001337 | 0.001112 |
| fold.test | RUN | 0.228571 | 0.589467 | 0.729775 | 0.001380 | 0.001406 | 0.001080 |
| for_each.test | RUN | 0.201640 | 0.535833 | 0.633731 | 0.001251 | 0.001414 | 0.001131 |
| insert.test | RUN | 0.295170 | 0.944381 | 1.031168 | 0.001140 | 0.001312 | 0.001190 |
| insert_range.test | RUN | 0.291463 | 0.960227 | 1.039312 | 0.001169 | 0.001355 | 0.001070 |
| iter_fold.test | RUN | 0.344932 | 0.900674 | 1.223707 | 0.001198 | 0.001270 | 0.001125 |
| move.test | RUN | 0.173040 | 0.422733 | 0.537449 | 0.001331 | 0.001252 | 0.001093 |
| none.test | RUN | 0.278526 | 0.608948 | 0.788639 | 0.001168 | 0.001338 | 0.001104 |
| pop_back.test | RUN | 0.275977 | 0.836000 | 0.917682 | 0.001176 | 0.001223 | 0.001145 |
| pop_front.test | RUN | 0.233499 | 0.678435 | 0.741162 | 0.001312 | 0.001366 | 0.001061 |
| push_back.test | RUN | 0.281251 | 0.975132 | 1.009830 | 0.001214 | 0.001330 | 0.001098 |
| push_front.test | RUN | 0.262409 | 0.802012 | 0.852132 | 0.001477 | 0.001387 | 0.001071 |
| remove.test | RUN | 0.284903 | 0.906025 | 0.987498 | 0.001154 | 0.001437 | 0.001134 |
| remove_if.test | RUN | 0.251768 | 0.750245 | 0.844043 | 0.001371 | 0.001261 | 0.001187 |
| replace.test | RUN | 0.248908 | 0.731703 | 0.795542 | 0.001239 | 0.001436 | 0.001147 |
| replace_if.test | RUN | 0.243433 | 0.720241 | 0.783954 | 0.001362 | 0.001289 | 0.001199 |
| reverse_fold.test | RUN | 0.369140 | 1.012547 | 1.334383 | 0.001215 | 0.001365 | 0.001150 |
| reverse_iter_fold.test | RUN | 0.383216 | 1.042388 | 1.406265 | 0.001294 | 0.001420 | 0.001119 |
| reverse.test | RUN | 0.244476 | 0.759518 | 0.812717 | 0.001089 | 0.001450 | 0.001080 |
| segmented_for_each.test | RUN | 0.405961 | 1.413797 | 1.648023 | 0.001402 | 0.001250 | 0.001096 |
| segmented_find.test | RUN | 0.251786 | 0.736992 | 0.927742 | 0.001078 | 0.001210 | 0.001112 |
| segmented_find_if.test | RUN | 0.261985 | 0.739063 | 0.912512 | 0.001295 | 0.001140 | 0.000948 |
| segmented_fold.test | RUN | 0.321997 | 0.991936 | 1.174863 | 0.001248 | 0.001385 | 0.001100 |
| transform.test | RUN | 0.257812 | 0.790984 | 0.872291 | 0.001322 | 0.001339 | 0.001132 |
| join.test | RUN | 0.194468 | 0.477430 | 0.589533 | 0.001174 | 0.001173 | 0.001200 |
| zip.test | RUN | 0.328762 | 0.892001 | 1.111207 | 0.001243 | 0.001387 | 0.001099 |
| zip2.test | RUN | 0.319496 | 0.860663 | 1.071277 | 0.001179 | 0.001380 | 0.001053 |
| zip_ignore.test | RUN | 0.248810 | 0.586661 | 0.728580 | 0.001150 | 0.001392 | 0.001110 |
| flatten.test | RUN | 0.225524 | 0.660040 | 0.751271 | 0.001229 | 0.001303 | 0.001125 |
| ticket-5490.test | COMPILE | 0.121438 | 0.281498 | 0.324609 | — | — | — |
| as_deque.test | RUN | 0.225527 | 0.622634 | 0.779091 | 0.001317 | 0.001305 | 0.001206 |
| as_list.test | RUN | 0.258922 | 0.785465 | 0.842493 | 0.001181 | 0.001376 | 0.001160 |
| as_map.test | RUN | 0.252953 | 0.746547 | 0.846232 | 0.001172 | 0.001100 | 0.001065 |
| as_map_assoc.test | RUN | 0.254123 | 0.718105 | 0.804952 | 0.001127 | 0.001217 | 0.001043 |
| as_set.test | RUN | 0.296634 | 0.890629 | 1.003765 | 0.001254 | 0.001097 | 0.001139 |
| as_vector.test | RUN | 0.266918 | 0.792265 | 0.863164 | 0.001216 | 0.001161 | 0.001290 |
| boost_tuple.test | RUN | 0.268101 | 0.797554 | 0.868660 | 0.001301 | 0.001303 | 0.001047 |
| boost_tuple_iterator.test | RUN | 0.177991 | 0.446686 | 0.517659 | 0.001424 | 0.001278 | 0.001084 |
| cons.test | RUN | 0.332878 | 0.873958 | 1.019433 | 0.001291 | 0.001196 | 0.001158 |
| convert_boost_tuple.test | RUN | 0.210156 | 0.675911 | 0.676004 | 0.001443 | 0.001184 | 0.001146 |
| convert_deque.test | RUN | 0.210549 | 0.667965 | 0.666204 | 0.000924 | 0.001288 | 0.001371 |
| convert_list.test | RUN | 0.208816 | 0.687009 | 0.674201 | 0.000890 | 0.001117 | 0.001111 |
| convert_std_pair.test | RUN | 0.213444 | 0.690189 | 0.686672 | 0.001272 | 0.001397 | 0.001112 |
| convert_std_tuple.test | RUN | 0.207118 | 0.667734 | 0.668983 | 0.001286 | 0.001226 | 0.001047 |
| convert_vector.test | RUN | 0.207397 | 0.666792 | 0.661880 | 0.001156 | 0.001098 | 0.001012 |
| filter_view.test | RUN | 0.247079 | 0.699965 | 0.805619 | 0.001310 | 0.001114 | 0.001091 |
| hash.test | RUN | 0.251218 | 0.630900 | 0.752015 | 0.001475 | 0.001304 | 0.001218 |
| io.test | RUN | 0.280943 | 0.915912 | 0.926578 | 0.001364 | 0.001549 | 0.001285 |
| iterator_range.test | RUN | 0.241505 | 0.686402 | 0.754942 | 0.001251 | 0.001239 | 0.001089 |
| joint_view.test | RUN | 0.324757 | 1.127067 | 1.150056 | 0.001437 | 0.001281 | 0.001123 |
| list_comparison.test | RUN | 0.183455 | 0.472689 | 0.563196 | 0.001203 | 0.001227 | 0.000992 |
| list_construction.test | RUN | 0.177068 | 0.456484 | 0.529391 | 0.001103 | 0.001230 | 0.001219 |
| list_copy.test | RUN | 0.272619 | 0.828264 | 0.927497 | 0.001203 | 0.001186 | 0.001210 |
| list_iterator.test | RUN | 0.178047 | 0.441004 | 0.507711 | 0.001193 | 0.001445 | 0.000841 |
| list_hash.test | RUN | 0.241827 | 0.941677 | 0.765421 | 0.001125 | 0.001229 | 0.001076 |
| list_make.test | RUN | 0.191029 | 0.498844 | 0.570853 | 0.001178 | 0.001240 | 0.001080 |
| list_misc.test | RUN | 0.242980 | 0.572464 | 0.701774 | 0.001280 | 0.001203 | 0.001139 |
| list_mutate.test | RUN | 0.171169 | 0.399405 | 0.474533 | 0.001213 | 0.001159 | 0.001168 |
| list_nest.test | RUN | 0.336590 | 1.145447 | 1.327070 | 0.001308 | 0.001218 | 0.001058 |
| list_tie.test | RUN | 0.176970 | 0.440985 | 0.529679 | 0.001279 | 0.001315 | 0.001079 |
| list_value_at.test | RUN | 0.176754 | 0.431024 | 0.498127 | 0.001252 | 0.001410 | 0.001168 |
| deque_comparison.test | RUN | 0.184529 | 0.471011 | 0.576146 | 0.001256 | 0.001250 | 0.001051 |
| deque_construction.test | RUN | 0.184542 | 0.450677 | 0.534674 | 0.001210 | 0.001207 | 0.001028 |
| deque_copy.test | RUN | 0.261134 | 0.771772 | 0.857585 | 0.001309 | 0.001237 | 0.001096 |
| deque_iterator.test | RUN | 0.178071 | 0.476889 | 0.534827 | 0.001182 | 0.001210 | 0.001188 |
| deque_hash.test | RUN | 0.243744 | 0.889186 | 0.755427 | 0.001279 | 0.001224 | 0.001092 |
| deque_is_constructible.test | COMPILE | 0.095270 | 0.205943 | 0.245601 | — | — | — |
| deque_make.test | RUN | 0.184179 | 0.476693 | 0.570761 | 0.001288 | 0.001333 | 0.001070 |
| deque_misc.test | RUN | 0.233010 | 0.580451 | 0.683909 | 0.001211 | 0.001208 | 0.001026 |
| deque_move.test | RUN | 0.181812 | 0.487197 | 0.547596 | 0.001378 | 0.001195 | 0.001109 |
| deque_mutate.test | RUN | 0.165889 | 0.393071 | 0.467627 | 0.001214 | 0.001363 | 0.001013 |
| deque_nest.test | RUN | 0.502162 | 1.850229 | 2.110405 | 0.001322 | 0.001180 | 0.001112 |
| deque_tie.test | RUN | 0.171864 | 0.417758 | 0.502030 | 0.001324 | 0.001185 | 0.001125 |
| deque_value_at.test | RUN | 0.170980 | 0.410806 | 0.504821 | 0.001366 | 0.001240 | 0.001075 |
| front_extended_deque.test | RUN | 0.244468 | 0.613290 | 0.734012 | 0.001333 | 0.001377 | 0.001006 |
| back_extended_deque.test | RUN | 0.243844 | 0.601078 | 0.726952 | 0.001198 | 0.001144 | 0.001051 |
| make_list.test | RUN | 0.191420 | 0.502023 | 0.601529 | 0.001496 | 0.001305 | 0.001164 |
| make_vector.test | RUN | 0.190940 | 0.494265 | 0.550678 | 0.001202 | 0.001295 | 0.001108 |
| map.test | RUN | 0.262900 | 0.761470 | 0.829833 | 0.001452 | 0.001208 | 0.001151 |
| map_comparison.test | RUN | 0.185202 | 0.482574 | 0.558687 | 0.001293 | 0.001248 | 0.001103 |
| map_construction.test | RUN | 0.187214 | 0.461701 | 0.549926 | 0.001307 | 0.001183 | 0.001141 |
| map_copy.test | RUN | 0.221321 | 0.594119 | 0.681083 | 0.001276 | 0.001228 | 0.001120 |
| map_misc.test | RUN | 0.233935 | 0.585665 | 0.681037 | 0.001092 | 0.001189 | 0.001117 |
| map_move.test | RUN | 0.188604 | 0.511493 | 0.549151 | 0.001197 | 0.001320 | 0.000921 |
| map_mutate.test | RUN | 0.166940 | 0.397494 | 0.469723 | 0.001189 | 0.001307 | 0.001018 |
| map_tie.test | RUN | 0.176433 | 0.398893 | 0.487194 | 0.001225 | 0.001437 | 0.001095 |
| nil.test | RUN | 0.116546 | 0.279815 | 0.337382 | 0.001317 | 0.001164 | 0.001111 |
| nview.test | RUN | 0.232764 | 0.588193 | 0.701065 | 0.001346 | 0.001291 | 0.001215 |
| reverse_view.test | RUN | 0.296429 | 0.970692 | 1.049462 | 0.001221 | 0.001238 | 0.001125 |
| segmented_iterator_range.test | RUN | 0.363138 | 1.143400 | 1.314055 | 0.001435 | 0.001240 | 0.001139 |
| set.test | RUN | 0.230954 | 0.665623 | 0.740657 | 0.001241 | 0.001362 | 0.001223 |
| single_view.test | RUN | 0.216650 | 0.594341 | 0.676024 | 0.001281 | 0.001268 | 0.001137 |
| std_pair.test | RUN | 0.270533 | 0.762902 | 0.846504 | 0.001197 | 0.001254 | 0.001120 |
| boost_array.test | RUN | 0.222213 | 0.519604 | 0.640474 | 0.001332 | 0.001347 | 0.001058 |
| array.test | RUN | 0.224431 | 0.528957 | 0.619650 | 0.001158 | 0.001179 | 0.000994 |
| std_array.test | RUN | 0.212875 | 0.519204 | 0.615524 | 0.001192 | 0.001229 | 0.001003 |
| tuple_comparison.test | RUN | 0.202453 | 0.490682 | 0.583705 | 0.001162 | 0.001217 | 0.001155 |
| tuple_construction.test | RUN | 0.200715 | 0.484501 | 0.587970 | 0.001393 | 0.001320 | 0.001125 |
| tuple_conversion.test | RUN | 0.423276 | 1.544433 | 1.929512 | 0.001140 | 0.001278 | 0.001017 |
| tuple_copy.test | RUN | 0.283361 | 0.889634 | 1.017101 | 0.001382 | 0.001178 | 0.001163 |
| tuple_element.test | RUN | 0.183584 | 0.446397 | 0.546755 | 0.001214 | 0.001337 | 0.001118 |
| tuple_make.test | RUN | 0.201094 | 0.513093 | 0.606329 | 0.001129 | 0.001248 | 0.001094 |
| tuple_misc.test | RUN | 0.250493 | 0.629823 | 0.730746 | 0.001287 | 0.001172 | 0.001012 |
| tuple_mutate.test | RUN | 0.175913 | 0.413688 | 0.557573 | 0.001247 | 0.001171 | 0.001207 |
| tuple_nest.test | RUN | 0.687812 | 3.209445 | 3.617875 | 0.001236 | 0.001294 | 0.001077 |
| tuple_hash.test | RUN | 0.252673 | 0.935279 | 0.764283 | 0.001293 | 0.001339 | 0.001090 |
| tuple_tie.test | RUN | 0.191424 | 0.455244 | 0.568533 | 0.001394 | 0.001320 | 0.001100 |
| tuple_traits__maybe_variadic.test | RUN | 0.202015 | 0.558370 | 0.588391 | 0.001323 | 0.001407 | 0.001059 |
| tuple_traits__no_variadic.test | RUN | 0.226112 | 0.593778 | 0.632598 | 0.001128 | 0.001365 | 0.001133 |
| transform_view.test | RUN | 0.311385 | 0.969826 | 1.064541 | 0.001425 | 0.001553 | 0.001164 |
| identity_view.test | RUN | 0.293329 | 0.878893 | 0.978653 | 0.001077 | 0.001180 | 0.001240 |
| vector_comparison.test | RUN | 0.185493 | 0.483679 | 0.551429 | 0.001170 | 0.001274 | 0.001064 |
| vector_construction.test | RUN | 0.182767 | 0.444555 | 0.532567 | 0.001025 | 0.001257 | 0.001198 |
| vector_conversion.test | RUN | 0.495217 | 2.058352 | 2.507310 | 0.001283 | 0.001416 | 0.001170 |
| vector_copy.test | RUN | 0.271840 | 0.869808 | 0.993503 | 0.001160 | 0.001287 | 0.001174 |
| vector_iterator.test | RUN | 0.172230 | 0.467585 | 0.550753 | 0.001420 | 0.001259 | 0.001230 |
| vector_make.test | RUN | 0.185225 | 0.495592 | 0.573591 | 0.001394 | 0.001335 | 0.001051 |
| vector_misc.test | RUN | 0.239855 | 0.594000 | 0.698148 | 0.001145 | 0.001342 | 0.001075 |
| vector_move.test | RUN | 0.189029 | 0.489284 | 0.545192 | 0.001328 | 0.001158 | 0.001048 |
| vector_mutate.test | RUN | 0.170093 | 0.400887 | 0.518343 | 0.001112 | 0.001233 | 0.001106 |
| vector_n.test | RUN | 0.207083 | 0.501754 | 0.632893 | 0.001346 | 0.001301 | 0.001115 |
| vector_nest.test | RUN | 0.723174 | 3.430745 | 3.695979 | 0.001200 | 0.001218 | 0.001103 |
| vector_hash.test | RUN | 0.247498 | 0.910561 | 0.739773 | 0.001357 | 0.001388 | 0.001104 |
| vector_tie.test | RUN | 0.182289 | 0.452563 | 0.521058 | 0.001252 | 0.001331 | 0.001093 |
| vector_traits__maybe_variadic.test | RUN | 0.189798 | 0.497936 | 0.553316 | 0.001346 | 0.001237 | 0.000939 |
| vector_traits__no_variadic.test | RUN | 0.203883 | 0.553329 | 0.570639 | 0.001320 | 0.001620 | 0.001080 |
| vector_value_at.test | RUN | 0.171902 | 0.400175 | 0.488307 | 0.001212 | 0.001269 | 0.001014 |
| zip_view.test | RUN | 0.350740 | 0.985581 | 1.287344 | 0.001292 | 0.001321 | 0.001213 |
| zip_view2.test | RUN | 0.285565 | 0.778688 | 0.948014 | 0.001223 | 0.001133 | 0.001065 |
| zip_view_ignore.test | RUN | 0.258333 | 0.698869 | 0.847395 | 0.001340 | 0.001204 | 0.001079 |
| repetitive_view.test | RUN | 0.439413 | 1.304324 | 1.636459 | 0.001396 | 0.001365 | 0.001143 |
| deduce_sequence.test | RUN | 0.214982 | 0.553147 | 0.712241 | 0.001142 | 0.001171 | 0.001284 |
| adapt_adt_named.test | RUN | 0.261279 | 0.792360 | 0.825452 | 0.001205 | 0.001292 | 0.001085 |
| adapt_adt_named_empty.test | RUN | 0.227236 | 0.634027 | 0.691863 | 0.001217 | 0.001414 | 0.001032 |
| adapt_adt.test | RUN | 0.300092 | 1.037055 | 1.012962 | 0.001304 | 0.001290 | 0.001152 |
| adapt_adt_empty.test | RUN | 0.225304 | 0.611676 | 0.703943 | 0.001224 | 0.001403 | 0.001034 |
| adapt_assoc_adt_named.test | RUN | 0.289701 | 0.799785 | 0.912719 | 0.001138 | 0.001234 | 0.001156 |
| adapt_assoc_adt_named_empty.test | RUN | 0.228538 | 0.629872 | 0.691463 | 0.001324 | 0.001284 | 0.001240 |
| adapt_assoc_adt.test | RUN | 0.293195 | 0.841511 | 0.947762 | 0.001338 | 0.001249 | 0.001075 |
| adapt_assoc_adt_empty.test | RUN | 0.223359 | 0.628136 | 0.696296 | 0.001354 | 0.001294 | 0.001085 |
| adapt_assoc_struct_named.test | RUN | 0.281460 | 0.794431 | 0.893761 | 0.001149 | 0.001129 | 0.001154 |
| adapt_assoc_struct_named_empty.test | RUN | 0.221014 | 0.623763 | 0.685125 | 0.001139 | 0.001222 | 0.001095 |
| adapt_assoc_struct.test | RUN | 0.258308 | 0.750489 | 0.825031 | 0.001365 | 0.001250 | 0.001085 |
| adapt_assoc_struct_empty.test | RUN | 0.221437 | 0.618534 | 0.689016 | 0.001225 | 0.001466 | 0.001163 |
| adapt_assoc_tpl_adt.test | RUN | 0.310680 | 0.862583 | 0.964232 | 0.001244 | 0.001242 | 0.001270 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.230094 | 0.634514 | 0.696230 | 0.001486 | 0.001257 | 0.001129 |
| adapt_assoc_tpl_struct.test | RUN | 0.250639 | 0.728375 | 0.805912 | 0.001258 | 0.001292 | 0.001187 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.224028 | 0.628877 | 0.697247 | 0.001222 | 0.001382 | 0.001057 |
| adapt_struct_named.test | RUN | 0.250897 | 0.761604 | 0.816750 | 0.001182 | 0.001235 | 0.001232 |
| adapt_struct_named_empty.test | RUN | 0.222964 | 0.631035 | 0.692638 | 0.001161 | 0.001180 | 0.001186 |
| adapt_struct.test | RUN | 0.284750 | 0.864994 | 0.950365 | 0.001166 | 0.001205 | 0.001054 |
| adapt_struct_empty.test | RUN | 0.223718 | 0.627180 | 0.689769 | 0.001132 | 0.001248 | 0.001057 |
| adapt_tpl_adt.test | RUN | 0.296495 | 0.987441 | 0.984765 | 0.001151 | 0.001316 | 0.001042 |
| adapt_tpl_adt_empty.test | RUN | 0.228196 | 0.626371 | 0.694360 | 0.001178 | 0.001294 | 0.001141 |
| adapt_tpl_struct.test | RUN | 0.237999 | 0.699147 | 0.759513 | 0.001316 | 0.001392 | 0.001048 |
| adapt_tpl_struct_empty.test | RUN | 0.223234 | 0.635058 | 0.701290 | 0.001220 | 0.001206 | 0.001059 |
| adt_attribute_proxy.test | RUN | 0.249813 | 0.611250 | 0.722392 | 0.001289 | 0.001226 | 0.001189 |
| define_struct.test | RUN | 0.300073 | 0.857044 | 0.967785 | 0.001298 | 0.001250 | 0.001077 |
| define_struct_empty.test | RUN | 0.263319 | 0.692133 | 0.791763 | 0.001400 | 0.001262 | 0.001174 |
| define_struct_move.test | RUN | 0.170811 | 0.403438 | 0.470695 | 0.001168 | 0.001254 | 0.001139 |
| define_struct_inline.test | RUN | 0.326974 | 1.035182 | 1.090188 | 0.001240 | 0.001163 | 0.001081 |
| define_struct_inline_empty.test | RUN | 0.266380 | 0.700775 | 0.780260 | 0.001302 | 0.001287 | 0.001056 |
| define_struct_inline_move.test | RUN | 0.176116 | 0.403994 | 0.477239 | 0.001408 | 0.001356 | 0.001135 |
| define_assoc_struct.test | RUN | 0.296847 | 0.812585 | 0.927589 | 0.001198 | 0.001294 | 0.001146 |
| define_assoc_struct_empty.test | RUN | 0.264300 | 0.705984 | 0.793980 | 0.001201 | 0.001404 | 0.001099 |
| define_assoc_struct_move.test | RUN | 0.168080 | 0.389587 | 0.463571 | 0.001252 | 0.001271 | 0.001053 |
| define_tpl_struct.test | RUN | 0.298810 | 0.819622 | 0.919249 | 0.001383 | 0.001365 | 0.001249 |
| define_tpl_struct_empty.test | RUN | 0.267912 | 0.718298 | 0.801509 | 0.001008 | 0.001265 | 0.001031 |
| define_tpl_struct_move.test | RUN | 0.174087 | 0.389993 | 0.473094 | 0.001102 | 0.001336 | 0.001068 |
| define_tpl_struct_inline.test | RUN | 0.304201 | 0.955259 | 1.011631 | 0.001178 | 0.001168 | 0.001267 |
| define_tpl_struct_inline_empty.test | RUN | 0.269764 | 0.718926 | 0.823166 | 0.001425 | 0.001351 | 0.001190 |
| define_tpl_struct_inline_move.test | RUN | 0.167705 | 0.385389 | 0.477237 | 0.001273 | 0.001260 | 0.001138 |
| define_assoc_tpl_struct.test | RUN | 0.293330 | 0.820885 | 0.939832 | 0.001417 | 0.001285 | 0.001104 |
| define_assoc_tpl_struct_empty.test | RUN | 0.273330 | 0.701890 | 0.824700 | 0.001417 | 0.001187 | 0.001066 |
| define_assoc_tpl_struct_move.test | RUN | 0.171618 | 0.388666 | 0.472245 | 0.001167 | 0.001219 | 0.001033 |
| std_tuple.test | RUN | 0.179398 | 0.432979 | 0.530015 | 0.001322 | 0.001247 | 0.001145 |
| std_tuple_iterator.test | RUN | 0.181789 | 0.464860 | 0.531801 | 0.001284 | 0.001198 | 0.001024 |
| ref_vector.test | RUN | 0.199769 | 0.473231 | 0.567357 | 0.001288 | 0.001412 | 0.000998 |
| flatten_view.test | RUN | 0.213898 | 0.586778 | 0.687215 | 0.001339 | 0.001294 | 0.001123 |
| github-159.test | COMPILE | 0.098510 | 0.214022 | 0.247964 | — | — | — |
| github-176.test | RUN | 0.202515 | 0.529035 | 0.572147 | 0.001273 | 0.001341 | 0.001103 |
| size.test | COMPILE | 0.166786 | 0.373611 | 0.442392 | — | — | — |
| fused.test | RUN | 0.233168 | 0.550114 | 0.651649 | 0.001303 | 0.000955 | 0.001147 |
| fused_function_object.test | RUN | 0.177930 | 0.417580 | 0.506748 | 0.001351 | 0.001253 | 0.001104 |
| fused_procedure.test | RUN | 0.227126 | 0.535714 | 0.643580 | 0.001194 | 0.001238 | 0.001050 |
| unfused.test | RUN | 0.184065 | 0.436395 | 0.517048 | 0.001354 | 0.001454 | 0.001134 |
| unfused_typed.test | RUN | 0.184387 | 0.468610 | 0.549120 | 0.001326 | 0.001242 | 0.001040 |
| make_fused.test | RUN | 0.232572 | 0.553387 | 0.672386 | 0.001336 | 0.001132 | 0.001055 |
| make_fused_function_object.test | RUN | 0.179083 | 0.423075 | 0.509151 | 0.001144 | 0.001155 | 0.001044 |
| make_fused_procedure.test | RUN | 0.231926 | 0.531747 | 0.629525 | 0.001230 | 0.001276 | 0.001050 |
| make_unfused.test | RUN | 0.180279 | 0.426896 | 0.517102 | 0.001220 | 0.001414 | 0.001124 |
| invoke.test | RUN | 0.450490 | 1.589655 | 1.769695 | 0.001419 | 0.001235 | 0.001104 |
| invoke_function_object.test | RUN | 0.223590 | 0.537500 | 0.663069 | 0.001357 | 0.001329 | 0.001161 |
| invoke_procedure.test | RUN | 0.352492 | 1.146905 | 1.340539 | 0.001364 | 0.001392 | 0.001109 |
| swap.test | RUN | 0.274221 | 0.709941 | 0.834808 | 0.001286 | 0.001227 | 0.001130 |
| is_sequence.test | COMPILE | 0.044426 | 0.099302 | 0.103639 | — | — | — |
| is_view.test | COMPILE | 0.045666 | 0.099598 | 0.105652 | — | — | — |
| pair_deque.test | COMPILE | 0.098606 | 0.226150 | 0.250150 | — | — | — |
| pair_list.test | COMPILE | 0.098364 | 0.219458 | 0.245975 | — | — | — |
| pair_map.test | COMPILE | 0.101122 | 0.222062 | 0.258099 | — | — | — |
| pair_set.test | COMPILE | 0.101194 | 0.228897 | 0.258596 | — | — | — |
| pair_vector.test | COMPILE | 0.099054 | 0.223560 | 0.253669 | — | — | — |
| pair_nest.test | COMPILE | 0.038834 | 0.090588 | 0.096501 | — | — | — |
| index_sequence.test | COMPILE | 0.033762 | 0.061759 | 0.072427 | — | — | — |
| and.test | COMPILE | 0.026032 | 0.046452 | 0.051424 | — | — | — |
| tag_of.test | COMPILE | 0.044665 | 0.093769 | 0.096819 | — | — | — |
| unused.test | COMPILE | 0.023084 | 0.058363 | 0.058958 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.040538 | 0.076532 | 0.096956 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.026947 | 0.081279 | 0.088875 | — | — | — |
| quick.test | RUN | 0.128911 | 0.317103 | 0.324907 | 0.000391 | 0.000892 | 0.000777 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.999×, 1.002× | 0.989× |
| clang | 1.007× | 1.004×, 1.010× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000820s | 0.000826s | 0.000818s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000810s | 0.000852s | 0.000830s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000821s | 0.000847s | 0.000825s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000801s | 0.000804s | 0.000810s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000810s | 0.000795s | 0.000786s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000806s | 0.000833s | 0.000805s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000821s | 0.000829s | 0.000855s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000831s | 0.000816s | 0.000800s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000837s | 0.000829s | 0.000808s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000816s | 0.000801s | 0.000818s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000808s | 0.000804s | 0.000839s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000801s | 0.000797s | 0.000796s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000816s | 0.000818s | 0.000810s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000830s | 0.000804s | 0.000824s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000823s | 0.000823s | 0.000830s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000808s | 0.000816s | 0.000801s | byte equality observed |
| adapt_struct.test | 10 | 0.000816s | 0.000819s | 0.000826s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000811s | 0.000801s | 0.000817s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000830s | 0.000816s | 0.000817s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000841s | 0.000796s | 0.000814s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000825s | 0.000827s | 0.000822s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000833s | 0.000812s | 0.000800s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000841s | 0.000817s | 0.000813s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000831s | 0.000795s | 0.000825s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000793s | 0.000798s | 0.000813s | byte equality observed |
| all.test | 10 | 0.000794s | 0.000807s | 0.000767s | byte equality observed |
| any.test | 10 | 0.000771s | 0.000785s | 0.000823s | byte equality observed |
| array.test | 10 | 0.000795s | 0.000805s | 0.000784s | byte equality observed |
| as_deque.test | 10 | 0.000795s | 0.000807s | 0.000784s | byte equality observed |
| as_list.test | 10 | 0.000819s | 0.000870s | 0.000819s | byte equality observed |
| as_map.test | 10 | 0.000815s | 0.000829s | 0.000818s | byte equality observed |
| as_map_assoc.test | 10 | 0.000832s | 0.000847s | 0.000793s | byte equality observed |
| as_set.test | 10 | 0.000830s | 0.000863s | 0.000807s | byte equality observed |
| as_vector.test | 10 | 0.000826s | 0.000856s | 0.000814s | byte equality observed |
| back_extended_deque.test | 10 | 0.000805s | 0.000805s | 0.000810s | byte equality observed |
| boost_array.test | 10 | 0.000802s | 0.000795s | 0.000794s | byte equality observed |
| boost_tuple.test | 10 | 0.000840s | 0.000825s | 0.000809s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000818s | 0.000806s | 0.000798s | byte equality observed |
| clear.test | 10 | 0.000804s | 0.000816s | 0.000820s | byte equality observed |
| cons.test | 10 | 0.000818s | 0.000827s | 0.000812s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000816s | 0.000799s | 0.000815s | byte equality observed |
| convert_deque.test | 10 | 0.000794s | 0.000807s | 0.000781s | byte equality observed |
| convert_list.test | 10 | 0.000815s | 0.000824s | 0.000814s | byte equality observed |
| convert_std_pair.test | 10 | 0.000825s | 0.000822s | 0.000807s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000828s | 0.000798s | 0.000788s | byte equality observed |
| convert_vector.test | 10 | 0.000843s | 0.000797s | 0.000813s | byte equality observed |
| copy.test | 10 | 0.000815s | 0.000780s | 0.000801s | byte equality observed |
| count.test | 10 | 0.000816s | 0.000786s | 0.000819s | byte equality observed |
| count_if.test | 10 | 0.000826s | 0.000795s | 0.000812s | byte equality observed |
| deduce_sequence.test | 10 | 0.000780s | 0.000816s | 0.000813s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000823s | 0.000830s | 0.000816s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000829s | 0.000828s | 0.000832s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000807s | 0.000796s | 0.000834s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000810s | 0.000829s | 0.000838s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000817s | 0.000831s | 0.000817s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000780s | 0.000776s | 0.000814s | byte equality observed |
| define_struct.test | 10 | 0.000810s | 0.000843s | 0.000814s | byte equality observed |
| define_struct_empty.test | 10 | 0.000797s | 0.000817s | 0.000804s | byte equality observed |
| define_struct_inline.test | 10 | 0.000836s | 0.000842s | 0.000821s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000828s | 0.000838s | 0.000804s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000813s | 0.000780s | 0.000785s | byte equality observed |
| define_struct_move.test | 10 | 0.000830s | 0.000789s | 0.000803s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000834s | 0.000824s | 0.000823s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000805s | 0.000797s | 0.000861s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000802s | 0.000802s | 0.000845s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000826s | 0.000807s | 0.000835s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000782s | 0.000818s | 0.000803s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000796s | 0.000801s | 0.000802s | byte equality observed |
| deque_comparison.test | 10 | 0.000797s | 0.000839s | 0.000816s | byte equality observed |
| deque_construction.test | 10 | 0.000806s | 0.000792s | 0.000808s | byte equality observed |
| deque_copy.test | 10 | 0.000791s | 0.000815s | 0.000832s | byte equality observed |
| deque_hash.test | 10 | 0.000823s | 0.000802s | 0.000805s | byte equality observed |
| deque_iterator.test | 10 | 0.000791s | 0.000789s | 0.000803s | byte equality observed |
| deque_make.test | 10 | 0.000812s | 0.000796s | 0.000825s | byte equality observed |
| deque_misc.test | 10 | 0.000838s | 0.000800s | 0.000799s | byte equality observed |
| deque_move.test | 10 | 0.000832s | 0.000806s | 0.000807s | byte equality observed |
| deque_mutate.test | 10 | 0.000816s | 0.000792s | 0.000800s | byte equality observed |
| deque_nest.test | 10 | 0.000797s | 0.000802s | 0.000814s | byte equality observed |
| deque_tie.test | 10 | 0.000791s | 0.000785s | 0.000820s | byte equality observed |
| deque_value_at.test | 10 | 0.000822s | 0.000809s | 0.000798s | byte equality observed |
| erase.test | 10 | 0.000810s | 0.000824s | 0.000835s | byte equality observed |
| erase_key.test | 10 | 0.000832s | 0.000857s | 0.000802s | byte equality observed |
| filter.test | 10 | 0.000833s | 0.000807s | 0.000809s | byte equality observed |
| filter_if.test | 10 | 0.000836s | 0.000843s | 0.000811s | byte equality observed |
| filter_view.test | 10 | 0.000842s | 0.000833s | 0.000847s | byte equality observed |
| find.test | 10 | 0.000796s | 0.000811s | 0.000869s | byte equality observed |
| find_if.test | 10 | 0.000817s | 0.000808s | 0.000856s | byte equality observed |
| flatten.test | 10 | 0.000807s | 0.000822s | 0.000822s | byte equality observed |
| flatten_view.test | 10 | 0.000802s | 0.000801s | 0.000830s | byte equality observed |
| fold.test | 10 | 0.000831s | 0.000849s | 0.000847s | byte equality observed |
| for_each.test | 10 | 0.000839s | 0.000869s | 0.000817s | byte equality observed |
| front_extended_deque.test | 10 | 0.000811s | 0.000807s | 0.000813s | byte equality observed |
| fused.test | 10 | 0.000796s | 0.000807s | 0.000819s | byte equality observed |
| fused_function_object.test | 10 | 0.000799s | 0.000830s | 0.000824s | byte equality observed |
| fused_procedure.test | 10 | 0.000792s | 0.000797s | 0.000798s | byte equality observed |
| github-176.test | 10 | 0.000792s | 0.000809s | 0.000803s | byte equality observed |
| hash.test | 10 | 0.000812s | 0.000782s | 0.000829s | byte equality observed |
| identity_view.test | 10 | 0.000817s | 0.000807s | 0.000815s | byte equality observed |
| insert.test | 10 | 0.000814s | 0.000830s | 0.000838s | byte equality observed |
| insert_range.test | 10 | 0.000814s | 0.000840s | 0.000832s | byte equality observed |
| invoke.test | 10 | 0.000784s | 0.000832s | 0.000829s | byte equality observed |
| invoke_function_object.test | 10 | 0.000781s | 0.000805s | 0.000784s | byte equality observed |
| invoke_procedure.test | 10 | 0.000795s | 0.000818s | 0.000800s | byte equality observed |
| io.test | 10 | 0.000923s | 0.000901s | 0.000886s | byte equality observed |
| iter_fold.test | 10 | 0.000812s | 0.000793s | 0.000793s | byte equality observed |
| iterator_range.test | 10 | 0.000826s | 0.000819s | 0.000812s | byte equality observed |
| join.test | 10 | 0.000800s | 0.000778s | 0.000799s | byte equality observed |
| joint_view.test | 10 | 0.000821s | 0.000836s | 0.000832s | byte equality observed |
| list_comparison.test | 10 | 0.000805s | 0.000783s | 0.000811s | byte equality observed |
| list_construction.test | 10 | 0.000799s | 0.000817s | 0.000800s | byte equality observed |
| list_copy.test | 10 | 0.000823s | 0.000842s | 0.000806s | byte equality observed |
| list_hash.test | 10 | 0.000801s | 0.000813s | 0.000809s | byte equality observed |
| list_iterator.test | 10 | 0.000845s | 0.000785s | 0.000793s | byte equality observed |
| list_make.test | 10 | 0.000825s | 0.000806s | 0.000827s | byte equality observed |
| list_misc.test | 10 | 0.000822s | 0.000812s | 0.000815s | byte equality observed |
| list_mutate.test | 10 | 0.000806s | 0.000825s | 0.000803s | byte equality observed |
| list_nest.test | 10 | 0.000786s | 0.000810s | 0.000791s | byte equality observed |
| list_tie.test | 10 | 0.000823s | 0.000791s | 0.000794s | byte equality observed |
| list_value_at.test | 10 | 0.000829s | 0.000820s | 0.000800s | byte equality observed |
| make_fused.test | 10 | 0.000803s | 0.000794s | 0.000826s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000820s | 0.000795s | 0.000824s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000791s | 0.000794s | 0.000811s | byte equality observed |
| make_list.test | 10 | 0.000810s | 0.000829s | 0.000806s | byte equality observed |
| make_unfused.test | 10 | 0.000803s | 0.000826s | 0.000811s | byte equality observed |
| make_vector.test | 10 | 0.000834s | 0.000793s | 0.000827s | byte equality observed |
| map.test | 10 | 0.000823s | 0.000799s | 0.000815s | byte equality observed |
| map_comparison.test | 10 | 0.000795s | 0.000787s | 0.000798s | byte equality observed |
| map_construction.test | 10 | 0.000791s | 0.000826s | 0.000795s | byte equality observed |
| map_copy.test | 10 | 0.000794s | 0.000814s | 0.000800s | byte equality observed |
| map_misc.test | 10 | 0.000797s | 0.000773s | 0.000811s | byte equality observed |
| map_move.test | 10 | 0.000826s | 0.000819s | 0.000813s | byte equality observed |
| map_mutate.test | 10 | 0.000802s | 0.000776s | 0.000795s | byte equality observed |
| map_tie.test | 10 | 0.000795s | 0.000798s | 0.000802s | byte equality observed |
| move.test | 10 | 0.000807s | 0.000796s | 0.000819s | byte equality observed |
| nil.test | 10 | 0.000805s | 0.000826s | 0.000837s | byte equality observed |
| none.test | 10 | 0.000779s | 0.000823s | 0.000831s | byte equality observed |
| nview.test | 10 | 0.000810s | 0.000801s | 0.000825s | byte equality observed |
| pop_back.test | 10 | 0.000870s | 0.000868s | 0.000825s | byte equality observed |
| pop_front.test | 10 | 0.000825s | 0.000878s | 0.000852s | byte equality observed |
| push_back.test | 10 | 0.000826s | 0.000819s | 0.000838s | byte equality observed |
| push_front.test | 10 | 0.000838s | 0.000825s | 0.000834s | byte equality observed |
| quick.test | 10 | 0.000369s | 0.000775s | 0.000800s | byte equality observed |
| ref_vector.test | 10 | 0.000810s | 0.000810s | 0.000804s | byte equality observed |
| remove.test | 10 | 0.000814s | 0.000832s | 0.000852s | byte equality observed |
| remove_if.test | 10 | 0.000816s | 0.000840s | 0.000823s | byte equality observed |
| repetitive_view.test | 10 | 0.000813s | 0.000783s | 0.000801s | byte equality observed |
| replace.test | 10 | 0.000795s | 0.000817s | 0.000832s | byte equality observed |
| replace_if.test | 10 | 0.000815s | 0.000830s | 0.000849s | byte equality observed |
| reverse.test | 10 | 0.000842s | 0.000822s | 0.000877s | byte equality observed |
| reverse_fold.test | 10 | 0.000813s | 0.000807s | 0.000842s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000805s | 0.000812s | 0.000817s | byte equality observed |
| reverse_view.test | 10 | 0.000813s | 0.000830s | 0.000821s | byte equality observed |
| segmented_find.test | 10 | 0.000785s | 0.000848s | 0.000805s | byte equality observed |
| segmented_find_if.test | 10 | 0.000798s | 0.000806s | 0.000791s | byte equality observed |
| segmented_fold.test | 10 | 0.000808s | 0.000846s | 0.000822s | byte equality observed |
| segmented_for_each.test | 10 | 0.000826s | 0.000839s | 0.000844s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000810s | 0.000825s | 0.000802s | byte equality observed |
| set.test | 10 | 0.000831s | 0.000799s | 0.000827s | byte equality observed |
| single_view.test | 10 | 0.000815s | 0.000819s | 0.000833s | byte equality observed |
| std_array.test | 10 | 0.000797s | 0.000814s | 0.000843s | byte equality observed |
| std_pair.test | 10 | 0.000824s | 0.000815s | 0.000845s | byte equality observed |
| std_tuple.test | 10 | 0.000794s | 0.000830s | 0.000811s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000808s | 0.000802s | 0.000770s | byte equality observed |
| swap.test | 10 | 0.000823s | 0.000793s | 0.000778s | byte equality observed |
| transform.test | 10 | 0.000829s | 0.000833s | 0.000826s | byte equality observed |
| transform_view.test | 10 | 0.000830s | 0.000825s | 0.000830s | byte equality observed |
| tuple_comparison.test | 10 | 0.000819s | 0.000802s | 0.000781s | byte equality observed |
| tuple_construction.test | 10 | 0.000824s | 0.000768s | 0.000811s | byte equality observed |
| tuple_conversion.test | 10 | 0.000826s | 0.000798s | 0.000819s | byte equality observed |
| tuple_copy.test | 10 | 0.000837s | 0.000796s | 0.000809s | byte equality observed |
| tuple_element.test | 10 | 0.000818s | 0.000797s | 0.000827s | byte equality observed |
| tuple_hash.test | 10 | 0.000794s | 0.000812s | 0.000814s | byte equality observed |
| tuple_make.test | 10 | 0.000815s | 0.000821s | 0.000798s | byte equality observed |
| tuple_misc.test | 10 | 0.000812s | 0.000800s | 0.000828s | byte equality observed |
| tuple_mutate.test | 10 | 0.000806s | 0.000799s | 0.000848s | byte equality observed |
| tuple_nest.test | 10 | 0.000799s | 0.000790s | 0.000816s | byte equality observed |
| tuple_tie.test | 10 | 0.000798s | 0.000828s | 0.000848s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000792s | 0.000834s | 0.000821s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000794s | 0.000847s | 0.000789s | byte equality observed |
| unfused.test | 10 | 0.000796s | 0.000829s | 0.000806s | byte equality observed |
| unfused_typed.test | 10 | 0.000805s | 0.000826s | 0.000833s | byte equality observed |
| vector_comparison.test | 10 | 0.000812s | 0.000819s | 0.000813s | byte equality observed |
| vector_construction.test | 10 | 0.000788s | 0.000803s | 0.000835s | byte equality observed |
| vector_conversion.test | 10 | 0.000806s | 0.000785s | 0.000832s | byte equality observed |
| vector_copy.test | 10 | 0.000782s | 0.000791s | 0.000822s | byte equality observed |
| vector_hash.test | 10 | 0.000809s | 0.000807s | 0.000824s | byte equality observed |
| vector_iterator.test | 10 | 0.000794s | 0.000798s | 0.000808s | byte equality observed |
| vector_make.test | 10 | 0.000810s | 0.000836s | 0.000783s | byte equality observed |
| vector_misc.test | 10 | 0.000816s | 0.000766s | 0.000836s | byte equality observed |
| vector_move.test | 10 | 0.000810s | 0.000785s | 0.000843s | byte equality observed |
| vector_mutate.test | 10 | 0.000799s | 0.000805s | 0.000816s | byte equality observed |
| vector_n.test | 10 | 0.000817s | 0.000813s | 0.000835s | byte equality observed |
| vector_nest.test | 10 | 0.000813s | 0.000776s | 0.000820s | byte equality observed |
| vector_tie.test | 10 | 0.000801s | 0.000776s | 0.000803s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000799s | 0.000805s | 0.000803s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000824s | 0.000787s | 0.000799s | byte equality observed |
| vector_value_at.test | 10 | 0.000803s | 0.000794s | 0.000812s | byte equality observed |
| zip.test | 10 | 0.000806s | 0.000818s | 0.000800s | byte equality observed |
| zip2.test | 10 | 0.000827s | 0.000810s | 0.000810s | byte equality observed |
| zip_ignore.test | 10 | 0.000788s | 0.000807s | 0.000803s | byte equality observed |
| zip_view.test | 10 | 0.000809s | 0.000825s | 0.000794s | byte equality observed |
| zip_view2.test | 10 | 0.000817s | 0.000778s | 0.000806s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000787s | 0.000803s | 0.000798s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
