# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.245795 | 30.336756 | 24.135310 | 0.004666 | 0.004533 | 0.006306 |
| vector_options_test.test | RUN | 0.281459 | 1.300266 | 0.984551 | 0.001319 | 0.001680 | 0.001268 |
| uses_allocator_test.test | RUN | 0.045284 | 0.099930 | 0.126528 | 0.000500 | 0.000628 | 0.001165 |
| uses_allocator_construction_test.test | RUN | 0.138185 | 0.382111 | 0.421828 | 0.001243 | 0.001396 | 0.001208 |
| unsynchronized_pool_resource_test.test | RUN | 0.189110 | 1.219072 | 0.568771 | 0.001024 | 0.001380 | 0.001178 |
| tree_test.test | RUN | 0.832613 | 4.561429 | 3.440004 | 0.001230 | 0.001487 | 0.001228 |
| throw_exception_test.test | RUN | 0.104170 | 0.250876 | 0.297314 | 0.001198 | 0.001296 | 0.001211 |
| synchronized_pool_resource_test.test | RUN | 0.182980 | 1.217465 | 0.581274 | 0.001494 | 0.001569 | 0.001165 |
| string_view_compat_test.test | RUN | 0.296249 | 2.444227 | 1.128512 | 0.001280 | 0.001472 | 0.001247 |
| string_test.test | RUN | 1.577421 | 9.473598 | 6.317013 | 0.013790 | 0.012890 | 0.013107 |
| string_options_test.test | RUN | 0.267644 | 1.958282 | 0.905411 | 0.001212 | 0.001563 | 0.001194 |
| static_vector_test.test | RUN | 1.542550 | 7.838638 | 6.283109 | 0.001814 | 0.001734 | 0.001754 |
| static_vector_options_test.test | RUN | 0.177898 | 0.475160 | 0.544628 | 0.001564 | 0.001546 | 0.001327 |
| stable_vector_test.test | RUN | 3.770727 | 16.664773 | 12.459063 | 0.032375 | 0.032487 | 0.033039 |
| small_vector_test.test | RUN | 2.489655 | 11.658215 | 8.865750 | 0.002649 | 0.002567 | 0.004039 |
| small_vector_options_test.test | RUN | 0.314738 | 1.346096 | 1.140218 | 0.001445 | 0.001469 | 0.001498 |
| slist_test.test | RUN | 2.161433 | 10.446070 | 7.763286 | 0.024037 | 0.022978 | 0.023149 |
| set_test.test | RUN | 3.134270 | 19.484140 | 14.457831 | 0.014471 | 0.013183 | 0.013535 |
| segtor_test.test | RUN | 4.554816 | 21.175828 | 16.332472 | 0.728274 | 0.748483 | 0.723429 |
| segtor_options_test.test | RUN | 0.214854 | 0.582957 | 0.680689 | 0.001408 | 0.001314 | 0.001359 |
| scoped_allocator_usage_test.test | RUN | 0.737116 | 3.100240 | 2.666855 | 0.001299 | 0.001460 | 0.001193 |
| scoped_allocator_adaptor_test.test | RUN | 0.338899 | 0.853083 | 1.158354 | 0.001427 | 0.001148 | 0.001228 |
| resource_adaptor_test.test | RUN | 0.162607 | 0.510307 | 0.502408 | 0.001327 | 0.001179 | 0.001231 |
| polymorphic_allocator_test.test | RUN | 0.139971 | 0.390166 | 0.432223 | 0.001274 | 0.001368 | 0.001129 |
| pmr_vector_test.test | RUN | 0.074431 | 0.150834 | 0.221687 | 0.000484 | 0.000545 | 0.001192 |
| pmr_string_test.test | RUN | 0.146568 | 0.309994 | 0.420600 | 0.000573 | 0.000519 | 0.001212 |
| pmr_stable_vector_test.test | RUN | 0.175748 | 0.526918 | 0.609618 | 0.001256 | 0.001174 | 0.001280 |
| pmr_small_vector_test.test | RUN | 0.091488 | 0.204272 | 0.278373 | 0.001368 | 0.001410 | 0.001231 |
| pmr_slist_test.test | RUN | 0.135689 | 0.716152 | 0.611131 | 0.001396 | 0.001197 | 0.001226 |
| pmr_set_test.test | RUN | 0.144920 | 0.349328 | 0.437942 | 0.001366 | 0.001288 | 0.001174 |
| pmr_nest_test.test | RUN | 0.111258 | 0.238319 | 0.273351 | 0.001181 | 0.001204 | 0.001288 |
| pmr_map_test.test | RUN | 0.151015 | 0.354936 | 0.438836 | 0.001322 | 0.001250 | 0.001083 |
| pmr_list_test.test | RUN | 0.098674 | 0.220817 | 0.281160 | 0.001171 | 0.001327 | 0.001156 |
| pmr_hub_test.test | RUN | 0.138090 | 0.305275 | 0.378204 | 0.001140 | 0.001201 | 0.001136 |
| pmr_flat_set_test.test | RUN | 0.108213 | 0.243273 | 0.332386 | 0.001489 | 0.001294 | 0.001205 |
| pmr_flat_map_test.test | RUN | 0.129806 | 0.276442 | 0.382740 | 0.001128 | 0.001092 | 0.001191 |
| pmr_devector_test.test | RUN | 0.085408 | 0.245529 | 0.264219 | 0.001204 | 0.001218 | 0.001179 |
| pmr_deque_test.test | RUN | 0.086826 | 0.202626 | 0.287919 | 0.001460 | 0.001492 | 0.001218 |
| pair_test.test | RUN | 0.221473 | 0.483577 | 0.572873 | 0.001221 | 0.001479 | 0.001313 |
| null_iterators_test.test | RUN | 0.336897 | 0.950599 | 1.030947 | 0.001385 | 0.001526 | 0.001220 |
| node_handle_test.test | RUN | 0.151587 | 1.226433 | 0.401811 | 0.001194 | 0.001394 | 0.001138 |
| node_allocator_test.test | RUN | 2.615907 | 12.835591 | 9.799249 | 0.009583 | 0.009388 | 0.009418 |
| new_delete_resource_test.test | RUN | 0.182556 | 0.723707 | 0.574237 | 0.001864 | 0.001975 | 0.001622 |
| nest_test.test | RUN | 0.501791 | 3.421968 | 2.063432 | 0.001408 | 0.001547 | 0.001376 |
| nest_api_test.test | RUN | 0.788986 | 6.711940 | 4.069967 | 0.002444 | 0.002491 | 0.002248 |
| monotonic_buffer_resource_test.test | RUN | 0.190428 | 1.342611 | 0.577089 | 0.001442 | 0.001400 | 0.000892 |
| memory_resource_test.test | RUN | 0.110978 | 0.368904 | 0.264494 | 0.001314 | 0.001431 | 0.001092 |
| map_test.test | RUN | 4.543399 | 22.070641 | 20.451032 | 0.010870 | 0.010511 | 0.010008 |
| list_test.test | RUN | 2.330134 | 11.372544 | 8.463070 | 0.022425 | 0.023007 | 0.022006 |
| is_constructible_test.test | RUN | 0.067116 | 0.128526 | 0.187659 | 0.000595 | 0.000575 | 0.001076 |
| insert_vs_emplace_test.test | RUN | 0.234008 | 0.865174 | 1.109240 | 0.001404 | 0.001560 | 0.001421 |
| hub_uses_allocator_test.test | RUN | 0.242752 | 0.733265 | 0.780728 | 0.001372 | 0.001376 | 0.001288 |
| hub_stability_test.test | RUN | 0.520893 | 3.565053 | 2.855387 | 0.001582 | 0.001596 | 0.001458 |
| hub_sort_test.test | RUN | 0.325349 | 1.589129 | 1.355161 | 0.546932 | 0.550007 | 0.507111 |
| hub_pocxx_test.test | RUN | 0.314607 | 1.882860 | 0.993778 | 0.001428 | 0.001430 | 0.001264 |
| hub_new_extended_alignment_test.test | RUN | 0.166205 | 0.535855 | 0.520206 | 0.001500 | 0.001409 | 0.001161 |
| hub_exception_safety_test.test | RUN | 0.753187 | 4.471592 | 2.769133 | 0.070190 | 0.073205 | 0.060271 |
| hub_empty_sort_test.test | RUN | 0.192644 | 0.509977 | 0.614160 | 0.001260 | 0.001485 | 0.001239 |
| hub_api_test.test | RUN | 2.343485 | 18.140423 | 9.221464 | 0.003484 | 0.003448 | 0.003298 |
| global_resource_test.test | RUN | 0.104179 | 0.338533 | 0.322812 | 0.001275 | 0.001419 | 0.001264 |
| flat_tree_test.test | RUN | 4.292249 | 27.909770 | 17.788003 | 0.001259 | 0.001171 | 0.001285 |
| flat_set_test.test | RUN | 5.221536 | 35.171894 | 22.956975 | 0.007698 | 0.006927 | 0.006817 |
| flat_set_adaptor_test.test | RUN | 4.054037 | 30.968778 | 17.875508 | 0.007677 | 0.006921 | 0.007117 |
| flat_map_test.test | RUN | 8.428653 | 52.666393 | 37.916154 | 0.008833 | 0.008132 | 0.007822 |
| flat_map_adaptor_test.test | RUN | 5.624581 | 37.977635 | 26.692529 | 0.008119 | 0.007610 | 0.007292 |
| explicit_inst_vector_test.test | RUN | 0.790769 | 5.133321 | 3.986811 | 0.001313 | 0.001331 | 0.001101 |
| explicit_inst_string_test.test | RUN | 1.118748 | 9.146141 | 5.521189 | 0.001310 | 0.001368 | 0.001030 |
| explicit_inst_static_vector_test.test | RUN | 0.097711 | 0.328680 | 0.360172 | 0.001177 | 0.001493 | 0.001052 |
| explicit_inst_stable_vector_test.test | RUN | 0.660911 | 3.308785 | 2.484296 | 0.001307 | 0.001365 | 0.001224 |
| explicit_inst_small_vector_test.test | RUN | 0.531677 | 2.933431 | 2.328914 | 0.001133 | 0.001495 | 0.001155 |
| explicit_inst_slist_test.test | RUN | 0.410080 | 2.673362 | 1.824830 | 0.001338 | 0.001406 | 0.001176 |
| explicit_inst_set_test.test | RUN | 0.564069 | 3.091621 | 2.101228 | 0.001328 | 0.001419 | 0.001276 |
| explicit_inst_map_test.test | RUN | 0.609978 | 3.212403 | 2.292091 | 0.001299 | 0.001307 | 0.001246 |
| explicit_inst_list_test.test | RUN | 0.137923 | 0.735030 | 0.575846 | 0.001293 | 0.001490 | 0.001116 |
| explicit_inst_flat_set_test.test | RUN | 3.489690 | 23.468055 | 13.680790 | 0.001382 | 0.001274 | 0.001305 |
| explicit_inst_flat_map_test.test | RUN | 3.884518 | 24.616089 | 15.371845 | 0.001196 | 0.001283 | 0.001077 |
| explicit_inst_devector_test.test | RUN | 0.457685 | 2.885541 | 1.927017 | 0.001367 | 0.001518 | 0.001202 |
| explicit_inst_deque_test.test | RUN | 0.448132 | 3.118563 | 2.070660 | 0.001292 | 0.001416 | 0.001387 |
| devector_test.test | RUN | 7.163760 | 38.120815 | 26.866720 | 0.003189 | 0.003036 | 0.003697 |
| devector_options_test.test | RUN | 0.281177 | 1.713101 | 1.051206 | 0.001580 | 0.001569 | 0.001319 |
| deque_test.test | RUN | 4.110608 | 22.643464 | 16.247425 | 0.363077 | 0.362458 | 0.438037 |
| deque_options_test.test | RUN | 0.221882 | 0.579972 | 0.754510 | 0.001449 | 0.001642 | 0.001434 |
| copy_move_algo_test.test | RUN | 0.202962 | 0.750943 | 0.693352 | 0.001631 | 0.001420 | 0.001413 |
| common_iterator_test.test | RUN | 0.013715 | 0.035339 | 0.038483 | 0.000590 | 0.000559 | 0.001244 |
| boost_iterator_comp_test.test | RUN | 0.280748 | 0.885111 | 0.921927 | 0.001209 | 0.001356 | 0.001176 |
| allocator_traits_test.test | RUN | 0.161514 | 0.377208 | 0.483682 | 0.001315 | 0.001337 | 0.001168 |
| alloc_full_test.test | RUN | 0.180921 | 0.819972 | 0.666679 | 0.003981 | 0.004052 | 0.004194 |
| alloc_basic_test.test | RUN | 0.155213 | 0.557680 | 0.519788 | 0.001376 | 0.001416 | 0.001215 |
| adaptive_pool_test.test | RUN | 2.544273 | 9.547684 | 6.489219 | 0.008745 | 0.008166 | 0.008480 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.005×, 1.008× | 0.992× |
| clang | 1.072× | 1.074×, 1.070× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008894s | 0.008191s | 0.009107s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000783s | 0.000791s | 0.000793s | byte equality observed |
| alloc_full_test.test | 7 | 0.002709s | 0.002718s | 0.002829s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000745s | 0.000738s | 0.000763s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000780s | 0.000758s | 0.000789s | byte equality observed |
| common_iterator_test.test | 10 | 0.000364s | 0.000367s | 0.000790s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001146s | 0.000891s | 0.001016s | byte equality observed |
| deque_options_test.test | 10 | 0.000819s | 0.000819s | 0.000834s | byte equality observed |
| deque_test.test | 1 | 0.370699s | 0.369934s | 0.444662s | byte equality observed |
| devector_options_test.test | 10 | 0.000873s | 0.000828s | 0.000829s | byte equality observed |
| devector_test.test | 6 | 0.002855s | 0.002740s | 0.003616s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000706s | 0.000696s | 0.000708s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000699s | 0.000695s | 0.000702s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000702s | 0.000702s | 0.000708s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000689s | 0.000708s | 0.000715s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000697s | 0.000697s | 0.000701s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000706s | 0.000700s | 0.000709s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000710s | 0.000710s | 0.000708s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000696s | 0.000694s | 0.000713s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000700s | 0.000694s | 0.000694s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000697s | 0.000698s | 0.000706s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000704s | 0.000694s | 0.000704s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000704s | 0.000705s | 0.000721s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000708s | 0.000692s | 0.000714s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005669s | 0.005310s | 0.005388s | byte equality observed |
| flat_map_test.test | 4 | 0.006137s | 0.005659s | 0.005514s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005531s | 0.004955s | 0.005319s | byte equality observed |
| flat_set_test.test | 4 | 0.005427s | 0.004796s | 0.005194s | byte equality observed |
| flat_tree_test.test | 10 | 0.000704s | 0.000703s | 0.000730s | byte equality observed |
| global_resource_test.test | 10 | 0.000729s | 0.000741s | 0.000766s | byte equality observed |
| hub_api_test.test | 8 | 0.002369s | 0.002198s | 0.002162s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000713s | 0.000712s | 0.000723s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.052192s | 0.053264s | 0.054657s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000796s | 0.000733s | 0.000802s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000752s | 0.000750s | 0.000758s | byte equality observed |
| hub_sort_test.test | 1 | 0.426775s | 0.439232s | 0.415127s | byte equality observed |
| hub_stability_test.test | 10 | 0.000946s | 0.000933s | 0.000991s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000749s | 0.000718s | 0.000720s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000751s | 0.000738s | 0.000757s | byte equality observed |
| is_constructible_test.test | 10 | 0.000346s | 0.000345s | 0.000711s | byte equality observed |
| list_test.test | 1 | 0.015453s | 0.015445s | 0.015947s | byte equality observed |
| map_test.test | 3 | 0.007565s | 0.007286s | 0.007223s | byte equality observed |
| memory_resource_test.test | 10 | 0.000739s | 0.000719s | 0.000764s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000739s | 0.000745s | 0.000738s | byte equality observed |
| nest_api_test.test | 10 | 0.001632s | 0.001620s | 0.001639s | byte equality observed |
| nest_test.test | 10 | 0.000770s | 0.000765s | 0.000777s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001127s | 0.001090s | 0.001121s | byte equality observed |
| node_allocator_test.test | 3 | 0.006589s | 0.006504s | 0.006703s | byte equality observed |
| node_handle_test.test | 10 | 0.000745s | 0.000739s | 0.000743s | byte equality observed |
| null_iterators_test.test | 10 | 0.000745s | 0.000706s | 0.000725s | byte equality observed |
| pair_test.test | 10 | 0.000739s | 0.000697s | 0.000760s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000722s | 0.000699s | 0.000731s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000718s | 0.000690s | 0.000731s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000715s | 0.000706s | 0.000724s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000710s | 0.000702s | 0.000721s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000715s | 0.000690s | 0.000713s | byte equality observed |
| pmr_list_test.test | 10 | 0.000720s | 0.000699s | 0.000705s | byte equality observed |
| pmr_map_test.test | 10 | 0.000731s | 0.000690s | 0.000718s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000719s | 0.000710s | 0.000732s | byte equality observed |
| pmr_set_test.test | 10 | 0.000726s | 0.000718s | 0.000716s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000721s | 0.000701s | 0.000716s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000713s | 0.000684s | 0.000732s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000705s | 0.000698s | 0.000741s | byte equality observed |
| pmr_string_test.test | 10 | 0.000348s | 0.000321s | 0.000728s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000353s | 0.000311s | 0.000729s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000747s | 0.000721s | 0.000762s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000748s | 0.000722s | 0.000824s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000744s | 0.000723s | 0.000834s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000750s | 0.000741s | 0.000793s | byte equality observed |
| segtor_options_test.test | 10 | 0.000793s | 0.000767s | 0.000788s | byte equality observed |
| segtor_test.test | 1 | 0.459239s | 0.462500s | 0.501444s | byte equality observed |
| set_test.test | 2 | 0.010706s | 0.009443s | 0.010311s | byte equality observed |
| slist_test.test | 2 | 0.016172s | 0.015884s | 0.015955s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000860s | 0.000795s | 0.000803s | byte equality observed |
| small_vector_test.test | 7 | 0.001627s | 0.001565s | 0.002721s | byte equality observed |
| stable_vector_test.test | 1 | 0.027461s | 0.027844s | 0.028444s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000785s | 0.000731s | 0.000779s | byte equality observed |
| static_vector_test.test | 10 | 0.001029s | 0.000953s | 0.001008s | byte equality observed |
| string_options_test.test | 10 | 0.000759s | 0.000763s | 0.000771s | byte equality observed |
| string_test.test | 3 | 0.009114s | 0.008877s | 0.009295s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000737s | 0.000740s | 0.000724s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000773s | 0.000755s | 0.000760s | byte equality observed |
| throw_exception_test.test | 10 | 0.000722s | 0.000705s | 0.000715s | byte equality observed |
| tree_test.test | 10 | 0.000711s | 0.000715s | 0.000694s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000754s | 0.000771s | 0.000744s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000716s | 0.000715s | 0.000696s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000344s | 0.000345s | 0.000672s | byte equality observed |
| vector_options_test.test | 10 | 0.000837s | 0.000823s | 0.000815s | byte equality observed |
| vector_test.test | 5 | 0.002840s | 0.002926s | 0.003923s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
