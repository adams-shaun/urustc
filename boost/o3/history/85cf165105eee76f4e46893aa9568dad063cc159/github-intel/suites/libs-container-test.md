# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.818736 | 29.457481 | 24.664049 | 0.004508 | 0.004298 | 0.006162 |
| vector_options_test.test | RUN | 0.266262 | 1.295788 | 0.988607 | 0.001366 | 0.001485 | 0.001546 |
| uses_allocator_test.test | RUN | 0.042814 | 0.095728 | 0.125473 | 0.000496 | 0.000485 | 0.001348 |
| uses_allocator_construction_test.test | RUN | 0.128562 | 0.370103 | 0.449689 | 0.000907 | 0.001266 | 0.001253 |
| unsynchronized_pool_resource_test.test | RUN | 0.174752 | 1.181580 | 0.586361 | 0.001207 | 0.001193 | 0.001301 |
| tree_test.test | RUN | 0.783458 | 4.352684 | 3.467089 | 0.001278 | 0.001208 | 0.001268 |
| throw_exception_test.test | RUN | 0.096104 | 0.244080 | 0.299514 | 0.001199 | 0.001243 | 0.001340 |
| synchronized_pool_resource_test.test | RUN | 0.173958 | 1.183947 | 0.587939 | 0.001297 | 0.001315 | 0.001416 |
| string_view_compat_test.test | RUN | 0.309611 | 2.394063 | 1.129892 | 0.001173 | 0.001276 | 0.001285 |
| string_test.test | RUN | 1.535943 | 9.176808 | 6.214107 | 0.013641 | 0.012555 | 0.013492 |
| string_options_test.test | RUN | 0.253662 | 1.922638 | 1.012003 | 0.001282 | 0.001343 | 0.001487 |
| static_vector_test.test | RUN | 1.468571 | 7.596388 | 6.533853 | 0.001711 | 0.001672 | 0.001977 |
| static_vector_options_test.test | RUN | 0.173302 | 0.486117 | 0.548173 | 0.001533 | 0.001257 | 0.001365 |
| stable_vector_test.test | RUN | 3.433387 | 16.115162 | 12.896362 | 0.031553 | 0.032171 | 0.033304 |
| small_vector_test.test | RUN | 2.333130 | 11.136450 | 8.984305 | 0.002668 | 0.002515 | 0.004321 |
| small_vector_options_test.test | RUN | 0.295131 | 1.324720 | 1.172245 | 0.001394 | 0.001397 | 0.001462 |
| slist_test.test | RUN | 1.985232 | 10.228203 | 8.119309 | 0.022403 | 0.022941 | 0.022337 |
| set_test.test | RUN | 2.899209 | 18.452971 | 14.475122 | 0.013525 | 0.012668 | 0.013654 |
| segtor_test.test | RUN | 4.042483 | 20.460778 | 16.124511 | 0.722586 | 0.750992 | 0.722330 |
| segtor_options_test.test | RUN | 0.203503 | 0.580402 | 0.694631 | 0.001396 | 0.001391 | 0.001262 |
| scoped_allocator_usage_test.test | RUN | 0.684634 | 2.965938 | 2.672947 | 0.001222 | 0.001206 | 0.001401 |
| scoped_allocator_adaptor_test.test | RUN | 0.326036 | 0.825973 | 1.152083 | 0.001810 | 0.001251 | 0.001415 |
| resource_adaptor_test.test | RUN | 0.156213 | 0.492958 | 0.510482 | 0.001191 | 0.001330 | 0.001403 |
| polymorphic_allocator_test.test | RUN | 0.131557 | 0.395725 | 0.419218 | 0.001332 | 0.001276 | 0.001234 |
| pmr_vector_test.test | RUN | 0.070737 | 0.143623 | 0.220318 | 0.000490 | 0.000462 | 0.001440 |
| pmr_string_test.test | RUN | 0.142381 | 0.307220 | 0.407063 | 0.000467 | 0.000535 | 0.001385 |
| pmr_stable_vector_test.test | RUN | 0.165223 | 0.518468 | 0.608091 | 0.001239 | 0.001361 | 0.001101 |
| pmr_small_vector_test.test | RUN | 0.086340 | 0.200543 | 0.286480 | 0.001135 | 0.001171 | 0.001135 |
| pmr_slist_test.test | RUN | 0.131070 | 0.694548 | 0.611979 | 0.001210 | 0.001179 | 0.001140 |
| pmr_set_test.test | RUN | 0.135630 | 0.345215 | 0.444843 | 0.001203 | 0.001158 | 0.001222 |
| pmr_nest_test.test | RUN | 0.106102 | 0.232149 | 0.299921 | 0.001185 | 0.001151 | 0.001350 |
| pmr_map_test.test | RUN | 0.142263 | 0.350577 | 0.445059 | 0.001137 | 0.001133 | 0.001348 |
| pmr_list_test.test | RUN | 0.096001 | 0.216693 | 0.288405 | 0.000925 | 0.001219 | 0.001354 |
| pmr_hub_test.test | RUN | 0.128296 | 0.299763 | 0.363156 | 0.001224 | 0.001253 | 0.001406 |
| pmr_flat_set_test.test | RUN | 0.100089 | 0.233949 | 0.315726 | 0.001268 | 0.001300 | 0.001239 |
| pmr_flat_map_test.test | RUN | 0.122119 | 0.273901 | 0.371407 | 0.001191 | 0.001241 | 0.001180 |
| pmr_devector_test.test | RUN | 0.084065 | 0.243485 | 0.282448 | 0.001168 | 0.001241 | 0.001210 |
| pmr_deque_test.test | RUN | 0.082099 | 0.192658 | 0.284174 | 0.001253 | 0.001129 | 0.001293 |
| pair_test.test | RUN | 0.205130 | 0.462625 | 0.625007 | 0.001410 | 0.001207 | 0.001360 |
| null_iterators_test.test | RUN | 0.309221 | 0.902738 | 1.060635 | 0.001200 | 0.001330 | 0.001239 |
| node_handle_test.test | RUN | 0.138305 | 1.212062 | 0.437843 | 0.001253 | 0.001267 | 0.001478 |
| node_allocator_test.test | RUN | 2.417113 | 12.373208 | 10.205743 | 0.009284 | 0.008718 | 0.009672 |
| new_delete_resource_test.test | RUN | 0.171598 | 0.708260 | 0.599822 | 0.001635 | 0.001614 | 0.001944 |
| nest_test.test | RUN | 0.472069 | 3.387322 | 2.130534 | 0.001232 | 0.001332 | 0.001314 |
| nest_api_test.test | RUN | 0.731629 | 6.578772 | 3.972796 | 0.002237 | 0.002398 | 0.002384 |
| monotonic_buffer_resource_test.test | RUN | 0.176933 | 1.302755 | 0.606046 | 0.001151 | 0.001234 | 0.001319 |
| memory_resource_test.test | RUN | 0.105757 | 0.354529 | 0.345837 | 0.001180 | 0.001300 | 0.001256 |
| map_test.test | RUN | 4.135643 | 21.412051 | 20.981512 | 0.010776 | 0.010102 | 0.010159 |
| list_test.test | RUN | 2.165923 | 10.861350 | 8.874188 | 0.022756 | 0.022549 | 0.021864 |
| is_constructible_test.test | RUN | 0.063607 | 0.122028 | 0.188155 | 0.000540 | 0.000498 | 0.001303 |
| insert_vs_emplace_test.test | RUN | 0.217475 | 0.851321 | 1.149233 | 0.001550 | 0.001321 | 0.001373 |
| hub_uses_allocator_test.test | RUN | 0.228860 | 0.710077 | 0.808332 | 0.001391 | 0.001165 | 0.001472 |
| hub_stability_test.test | RUN | 0.502994 | 3.427469 | 2.836072 | 0.001490 | 0.001546 | 0.001529 |
| hub_sort_test.test | RUN | 0.312548 | 1.531232 | 1.420775 | 0.526179 | 0.539947 | 0.510911 |
| hub_pocxx_test.test | RUN | 0.282085 | 1.805342 | 1.003716 | 0.001370 | 0.001246 | 0.001264 |
| hub_new_extended_alignment_test.test | RUN | 0.160662 | 0.538247 | 0.547568 | 0.001430 | 0.001338 | 0.001314 |
| hub_exception_safety_test.test | RUN | 0.728160 | 4.318875 | 2.828378 | 0.070130 | 0.064263 | 0.068591 |
| hub_empty_sort_test.test | RUN | 0.182096 | 0.486864 | 0.621125 | 0.001151 | 0.001161 | 0.001275 |
| hub_api_test.test | RUN | 2.217926 | 16.972634 | 9.608938 | 0.003915 | 0.003150 | 0.003372 |
| global_resource_test.test | RUN | 0.098296 | 0.329211 | 0.322091 | 0.001316 | 0.001283 | 0.001556 |
| flat_tree_test.test | RUN | 3.945541 | 27.065246 | 18.288074 | 0.001131 | 0.001270 | 0.001341 |
| flat_set_test.test | RUN | 4.895618 | 33.855675 | 23.366851 | 0.007448 | 0.006673 | 0.007009 |
| flat_set_adaptor_test.test | RUN | 3.612913 | 29.720072 | 18.366695 | 0.007558 | 0.006808 | 0.007121 |
| flat_map_test.test | RUN | 7.731082 | 51.049746 | 38.215221 | 0.008580 | 0.007962 | 0.007769 |
| flat_map_adaptor_test.test | RUN | 5.079473 | 37.026456 | 27.053169 | 0.007805 | 0.007361 | 0.007636 |
| explicit_inst_vector_test.test | RUN | 0.747128 | 4.951506 | 3.997762 | 0.001188 | 0.001165 | 0.001414 |
| explicit_inst_string_test.test | RUN | 1.100754 | 8.777187 | 5.720687 | 0.001292 | 0.001115 | 0.001331 |
| explicit_inst_static_vector_test.test | RUN | 0.093256 | 0.312305 | 0.390664 | 0.001269 | 0.001240 | 0.001218 |
| explicit_inst_stable_vector_test.test | RUN | 0.628305 | 3.136457 | 2.644033 | 0.001274 | 0.001272 | 0.001428 |
| explicit_inst_small_vector_test.test | RUN | 0.515700 | 2.828399 | 2.357468 | 0.001164 | 0.001113 | 0.001462 |
| explicit_inst_slist_test.test | RUN | 0.391844 | 2.578721 | 1.862499 | 0.001150 | 0.001273 | 0.001258 |
| explicit_inst_set_test.test | RUN | 0.541920 | 2.965551 | 2.131526 | 0.001219 | 0.001197 | 0.001421 |
| explicit_inst_map_test.test | RUN | 0.583597 | 3.100518 | 2.350610 | 0.001158 | 0.001296 | 0.001239 |
| explicit_inst_list_test.test | RUN | 0.139105 | 0.709800 | 0.598925 | 0.001155 | 0.001168 | 0.000892 |
| explicit_inst_flat_set_test.test | RUN | 3.148226 | 22.657176 | 13.822669 | 0.001303 | 0.001316 | 0.001423 |
| explicit_inst_flat_map_test.test | RUN | 3.542017 | 23.759674 | 15.712162 | 0.001206 | 0.001187 | 0.001377 |
| explicit_inst_devector_test.test | RUN | 0.430717 | 2.836361 | 1.939385 | 0.001192 | 0.001267 | 0.001384 |
| explicit_inst_deque_test.test | RUN | 0.430341 | 3.028979 | 2.108132 | 0.001154 | 0.001208 | 0.001222 |
| devector_test.test | RUN | 6.659240 | 33.968838 | 28.649559 | 0.003040 | 0.002938 | 0.003941 |
| devector_options_test.test | RUN | 0.273662 | 1.657741 | 1.075529 | 0.001467 | 0.001398 | 0.001443 |
| deque_test.test | RUN | 3.664390 | 23.525955 | 14.845892 | 0.360274 | 0.361358 | 0.440955 |
| deque_options_test.test | RUN | 0.209514 | 0.608011 | 0.764491 | 0.001201 | 0.001480 | 0.001300 |
| copy_move_algo_test.test | RUN | 0.185230 | 0.727853 | 0.667215 | 0.001551 | 0.001414 | 0.001578 |
| common_iterator_test.test | RUN | 0.013089 | 0.034735 | 0.037075 | 0.000470 | 0.000470 | 0.001168 |
| boost_iterator_comp_test.test | RUN | 0.270903 | 0.820057 | 1.030816 | 0.001191 | 0.001211 | 0.001368 |
| allocator_traits_test.test | RUN | 0.154785 | 0.375785 | 0.475021 | 0.001141 | 0.001288 | 0.001469 |
| alloc_full_test.test | RUN | 0.170463 | 0.794349 | 0.717034 | 0.003955 | 0.003878 | 0.004053 |
| alloc_basic_test.test | RUN | 0.147673 | 0.564673 | 0.513497 | 0.001362 | 0.001304 | 0.001516 |
| adaptive_pool_test.test | RUN | 2.309355 | 13.397277 | 9.616770 | 0.008494 | 0.011585 | 0.012542 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.013× | 1.003×, 1.022× | 0.992× |
| clang | 1.072× | 1.072×, 1.071× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008818s | 0.008161s | 0.009028s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000791s | 0.000815s | 0.000798s | byte equality observed |
| alloc_full_test.test | 7 | 0.002699s | 0.002769s | 0.002853s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000756s | 0.000730s | 0.000752s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000787s | 0.000780s | 0.000774s | byte equality observed |
| common_iterator_test.test | 10 | 0.000366s | 0.000372s | 0.000761s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001163s | 0.000911s | 0.000979s | byte equality observed |
| deque_options_test.test | 10 | 0.000825s | 0.000843s | 0.000833s | byte equality observed |
| deque_test.test | 1 | 0.371845s | 0.371124s | 0.446308s | byte equality observed |
| devector_options_test.test | 10 | 0.000882s | 0.000861s | 0.000827s | byte equality observed |
| devector_test.test | 5 | 0.002897s | 0.002813s | 0.003610s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000710s | 0.000718s | 0.000684s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000693s | 0.000705s | 0.000693s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000708s | 0.000715s | 0.000697s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000709s | 0.000717s | 0.000682s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000702s | 0.000705s | 0.000696s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000715s | 0.000710s | 0.000697s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000711s | 0.000714s | 0.000712s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000708s | 0.000723s | 0.000706s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000714s | 0.000713s | 0.000716s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000724s | 0.000720s | 0.000710s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000709s | 0.000720s | 0.000709s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000725s | 0.000709s | 0.000712s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000715s | 0.000702s | 0.000714s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005736s | 0.005353s | 0.005409s | byte equality observed |
| flat_map_test.test | 4 | 0.006177s | 0.005701s | 0.005530s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005513s | 0.005012s | 0.005326s | byte equality observed |
| flat_set_test.test | 4 | 0.005449s | 0.004863s | 0.005185s | byte equality observed |
| flat_tree_test.test | 10 | 0.000719s | 0.000728s | 0.000726s | byte equality observed |
| global_resource_test.test | 10 | 0.000741s | 0.000756s | 0.000739s | byte equality observed |
| hub_api_test.test | 8 | 0.002372s | 0.002241s | 0.002159s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000733s | 0.000746s | 0.000735s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.051862s | 0.055691s | 0.052225s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000777s | 0.000801s | 0.000759s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000758s | 0.000763s | 0.000735s | byte equality observed |
| hub_sort_test.test | 1 | 0.428014s | 0.445278s | 0.416040s | byte equality observed |
| hub_stability_test.test | 10 | 0.000944s | 0.000956s | 0.000986s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000727s | 0.000741s | 0.000759s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000761s | 0.000757s | 0.000757s | byte equality observed |
| is_constructible_test.test | 10 | 0.000349s | 0.000348s | 0.000735s | byte equality observed |
| list_test.test | 2 | 0.015405s | 0.015656s | 0.015974s | byte equality observed |
| map_test.test | 3 | 0.007590s | 0.007412s | 0.007260s | byte equality observed |
| memory_resource_test.test | 10 | 0.000754s | 0.000738s | 0.000738s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000751s | 0.000759s | 0.000769s | byte equality observed |
| nest_api_test.test | 10 | 0.001641s | 0.001634s | 0.001641s | byte equality observed |
| nest_test.test | 10 | 0.000768s | 0.000788s | 0.000768s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001113s | 0.001136s | 0.001108s | byte equality observed |
| node_allocator_test.test | 3 | 0.006579s | 0.006613s | 0.006713s | byte equality observed |
| node_handle_test.test | 10 | 0.000761s | 0.000757s | 0.000737s | byte equality observed |
| null_iterators_test.test | 10 | 0.000753s | 0.000751s | 0.000738s | byte equality observed |
| pair_test.test | 10 | 0.000736s | 0.000746s | 0.000701s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000730s | 0.000733s | 0.000706s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000720s | 0.000746s | 0.000707s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000723s | 0.000731s | 0.000694s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000724s | 0.000726s | 0.000711s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000732s | 0.000742s | 0.000710s | byte equality observed |
| pmr_list_test.test | 10 | 0.000731s | 0.000747s | 0.000730s | byte equality observed |
| pmr_map_test.test | 10 | 0.000723s | 0.000729s | 0.000720s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000730s | 0.000746s | 0.000733s | byte equality observed |
| pmr_set_test.test | 10 | 0.000724s | 0.000731s | 0.000737s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000707s | 0.000729s | 0.000729s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000715s | 0.000718s | 0.000739s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000724s | 0.000729s | 0.000744s | byte equality observed |
| pmr_string_test.test | 10 | 0.000351s | 0.000350s | 0.000760s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000350s | 0.000352s | 0.000817s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000758s | 0.000759s | 0.000824s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000748s | 0.000760s | 0.000825s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000752s | 0.000747s | 0.000814s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000735s | 0.000759s | 0.000763s | byte equality observed |
| segtor_options_test.test | 10 | 0.000792s | 0.000803s | 0.000818s | byte equality observed |
| segtor_test.test | 1 | 0.460842s | 0.470376s | 0.498771s | byte equality observed |
| set_test.test | 2 | 0.010713s | 0.009693s | 0.010380s | byte equality observed |
| slist_test.test | 2 | 0.016177s | 0.016224s | 0.016143s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000837s | 0.000828s | 0.000822s | byte equality observed |
| small_vector_test.test | 7 | 0.001639s | 0.001582s | 0.002754s | byte equality observed |
| stable_vector_test.test | 1 | 0.027592s | 0.028062s | 0.028715s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000794s | 0.000787s | 0.000813s | byte equality observed |
| static_vector_test.test | 10 | 0.001030s | 0.000998s | 0.001023s | byte equality observed |
| string_options_test.test | 10 | 0.000775s | 0.000767s | 0.000764s | byte equality observed |
| string_test.test | 3 | 0.009097s | 0.008986s | 0.009312s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000752s | 0.000759s | 0.000732s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000772s | 0.000764s | 0.000771s | byte equality observed |
| throw_exception_test.test | 10 | 0.000731s | 0.000718s | 0.000709s | byte equality observed |
| tree_test.test | 10 | 0.000721s | 0.000724s | 0.000700s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000757s | 0.000764s | 0.000779s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000714s | 0.000713s | 0.000738s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000348s | 0.000337s | 0.000717s | byte equality observed |
| vector_options_test.test | 10 | 0.000837s | 0.000842s | 0.000835s | byte equality observed |
| vector_test.test | 5 | 0.002837s | 0.002961s | 0.003930s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
