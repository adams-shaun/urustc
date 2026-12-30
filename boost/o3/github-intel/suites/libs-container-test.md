# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.024660 | 29.736008 | 24.895396 | 0.004643 | 0.004433 | 0.006033 |
| vector_options_test.test | RUN | 0.275362 | 1.272854 | 1.003842 | 0.001346 | 0.001304 | 0.001597 |
| uses_allocator_test.test | RUN | 0.044769 | 0.099766 | 0.129873 | 0.000520 | 0.000539 | 0.001355 |
| uses_allocator_construction_test.test | RUN | 0.137522 | 0.382130 | 0.426977 | 0.001296 | 0.001246 | 0.001237 |
| unsynchronized_pool_resource_test.test | RUN | 0.184998 | 1.202243 | 0.578166 | 0.001389 | 0.001284 | 0.001432 |
| tree_test.test | RUN | 0.832525 | 4.442822 | 3.447939 | 0.001117 | 0.001274 | 0.001177 |
| throw_exception_test.test | RUN | 0.097747 | 0.248866 | 0.291422 | 0.001162 | 0.001190 | 0.001354 |
| synchronized_pool_resource_test.test | RUN | 0.185797 | 1.182119 | 0.575832 | 0.001266 | 0.001312 | 0.001326 |
| string_view_compat_test.test | RUN | 0.322688 | 2.367413 | 1.121487 | 0.001264 | 0.001234 | 0.001384 |
| string_test.test | RUN | 1.594750 | 9.280941 | 6.460655 | 0.012877 | 0.012583 | 0.013193 |
| string_options_test.test | RUN | 0.262107 | 1.926794 | 0.914488 | 0.001276 | 0.001311 | 0.001430 |
| static_vector_test.test | RUN | 1.539151 | 7.753937 | 6.492681 | 0.001738 | 0.001686 | 0.001727 |
| static_vector_options_test.test | RUN | 0.175032 | 0.492016 | 0.557247 | 0.001371 | 0.001268 | 0.001440 |
| stable_vector_test.test | RUN | 3.679872 | 16.297156 | 12.787356 | 0.031195 | 0.032541 | 0.033342 |
| small_vector_test.test | RUN | 2.430248 | 11.414052 | 9.100936 | 0.002719 | 0.002571 | 0.005335 |
| small_vector_options_test.test | RUN | 0.309923 | 1.320073 | 1.160520 | 0.001380 | 0.001377 | 0.001555 |
| slist_test.test | RUN | 2.064730 | 10.263125 | 8.042993 | 0.022606 | 0.022965 | 0.022853 |
| set_test.test | RUN | 3.005287 | 19.059056 | 14.760976 | 0.014277 | 0.013025 | 0.013664 |
| segtor_test.test | RUN | 4.303397 | 20.722268 | 16.310148 | 0.747524 | 0.750788 | 0.716055 |
| segtor_options_test.test | RUN | 0.210966 | 0.587502 | 0.687423 | 0.001288 | 0.001427 | 0.001315 |
| scoped_allocator_usage_test.test | RUN | 0.725658 | 3.031535 | 2.664053 | 0.001401 | 0.001416 | 0.001407 |
| scoped_allocator_adaptor_test.test | RUN | 0.339139 | 0.848201 | 1.126249 | 0.001444 | 0.001374 | 0.001350 |
| resource_adaptor_test.test | RUN | 0.164192 | 0.495262 | 0.500408 | 0.001344 | 0.001209 | 0.001310 |
| polymorphic_allocator_test.test | RUN | 0.136153 | 0.389158 | 0.413243 | 0.001346 | 0.001279 | 0.001430 |
| pmr_vector_test.test | RUN | 0.075873 | 0.147380 | 0.217015 | 0.000491 | 0.000530 | 0.001139 |
| pmr_string_test.test | RUN | 0.147547 | 0.301333 | 0.420663 | 0.000544 | 0.000528 | 0.001232 |
| pmr_stable_vector_test.test | RUN | 0.176852 | 0.515776 | 0.605490 | 0.001331 | 0.001194 | 0.001249 |
| pmr_small_vector_test.test | RUN | 0.091192 | 0.205824 | 0.264641 | 0.001272 | 0.001202 | 0.001278 |
| pmr_slist_test.test | RUN | 0.136610 | 0.701062 | 0.607827 | 0.001220 | 0.001314 | 0.001312 |
| pmr_set_test.test | RUN | 0.141945 | 0.347747 | 0.450450 | 0.001211 | 0.001187 | 0.001360 |
| pmr_nest_test.test | RUN | 0.109378 | 0.236206 | 0.300842 | 0.001308 | 0.001258 | 0.001416 |
| pmr_map_test.test | RUN | 0.144338 | 0.360080 | 0.447109 | 0.001126 | 0.001260 | 0.001252 |
| pmr_list_test.test | RUN | 0.096870 | 0.217150 | 0.285263 | 0.001194 | 0.001027 | 0.001314 |
| pmr_hub_test.test | RUN | 0.138019 | 0.303306 | 0.367346 | 0.001172 | 0.001301 | 0.001340 |
| pmr_flat_set_test.test | RUN | 0.106688 | 0.238827 | 0.318074 | 0.001238 | 0.001237 | 0.001330 |
| pmr_flat_map_test.test | RUN | 0.128465 | 0.274559 | 0.372211 | 0.001125 | 0.001319 | 0.001302 |
| pmr_devector_test.test | RUN | 0.086836 | 0.244646 | 0.281967 | 0.001099 | 0.001317 | 0.001234 |
| pmr_deque_test.test | RUN | 0.086479 | 0.200879 | 0.283611 | 0.001261 | 0.001400 | 0.001291 |
| pair_test.test | RUN | 0.210820 | 0.475531 | 0.627950 | 0.001210 | 0.001383 | 0.001410 |
| null_iterators_test.test | RUN | 0.334962 | 0.940512 | 1.053948 | 0.001219 | 0.001401 | 0.001215 |
| node_handle_test.test | RUN | 0.148003 | 1.213192 | 0.430108 | 0.001476 | 0.001447 | 0.001306 |
| node_allocator_test.test | RUN | 2.294757 | 12.670949 | 10.229321 | 0.010230 | 0.008766 | 0.009556 |
| new_delete_resource_test.test | RUN | 0.181713 | 0.720262 | 0.593687 | 0.001808 | 0.001779 | 0.001703 |
| nest_test.test | RUN | 0.486402 | 3.431585 | 2.106970 | 0.001459 | 0.001262 | 0.001442 |
| nest_api_test.test | RUN | 0.879837 | 6.578102 | 4.075031 | 0.002201 | 0.002419 | 0.002575 |
| monotonic_buffer_resource_test.test | RUN | 0.190108 | 1.317711 | 0.608642 | 0.001250 | 0.001317 | 0.001373 |
| memory_resource_test.test | RUN | 0.107435 | 0.363854 | 0.348891 | 0.001354 | 0.001338 | 0.001310 |
| map_test.test | RUN | 4.273882 | 21.808599 | 21.220287 | 0.010890 | 0.010151 | 0.010068 |
| list_test.test | RUN | 2.256705 | 11.133638 | 8.936744 | 0.020760 | 0.022247 | 0.022256 |
| is_constructible_test.test | RUN | 0.065550 | 0.127493 | 0.188947 | 0.000549 | 0.000552 | 0.001437 |
| insert_vs_emplace_test.test | RUN | 0.226328 | 0.853719 | 1.167739 | 0.001276 | 0.001368 | 0.001449 |
| hub_uses_allocator_test.test | RUN | 0.242614 | 0.726350 | 0.745496 | 0.001360 | 0.001412 | 0.001468 |
| hub_stability_test.test | RUN | 0.520167 | 3.462369 | 2.914490 | 0.001994 | 0.001705 | 0.001786 |
| hub_sort_test.test | RUN | 0.318021 | 1.552373 | 1.408375 | 0.546619 | 0.549005 | 0.515361 |
| hub_pocxx_test.test | RUN | 0.304648 | 1.841967 | 1.000989 | 0.001326 | 0.001433 | 0.001522 |
| hub_new_extended_alignment_test.test | RUN | 0.155760 | 0.550594 | 0.536742 | 0.001203 | 0.001400 | 0.001350 |
| hub_exception_safety_test.test | RUN | 0.731582 | 4.406448 | 2.971552 | 0.065161 | 0.071715 | 0.072746 |
| hub_empty_sort_test.test | RUN | 0.181082 | 0.494832 | 0.615671 | 0.001182 | 0.001326 | 0.001397 |
| hub_api_test.test | RUN | 2.341647 | 17.375425 | 9.744832 | 0.003549 | 0.003405 | 0.003358 |
| global_resource_test.test | RUN | 0.106456 | 0.335746 | 0.314591 | 0.001403 | 0.001442 | 0.001411 |
| flat_tree_test.test | RUN | 4.169920 | 27.479392 | 18.028414 | 0.001294 | 0.001375 | 0.001244 |
| flat_set_test.test | RUN | 5.022642 | 34.288306 | 23.613973 | 0.007196 | 0.006682 | 0.007256 |
| flat_set_adaptor_test.test | RUN | 3.864406 | 30.235900 | 18.365093 | 0.007571 | 0.006527 | 0.007519 |
| flat_map_test.test | RUN | 7.999056 | 51.934744 | 37.972812 | 0.008787 | 0.008378 | 0.007714 |
| flat_map_adaptor_test.test | RUN | 5.283929 | 37.593756 | 26.655561 | 0.007735 | 0.007652 | 0.007688 |
| explicit_inst_vector_test.test | RUN | 0.782513 | 5.072083 | 4.034184 | 0.001278 | 0.001169 | 0.001210 |
| explicit_inst_string_test.test | RUN | 1.143009 | 9.034020 | 5.749755 | 0.001194 | 0.001420 | 0.001411 |
| explicit_inst_static_vector_test.test | RUN | 0.096797 | 0.323819 | 0.388792 | 0.001206 | 0.001314 | 0.001197 |
| explicit_inst_stable_vector_test.test | RUN | 0.654289 | 3.249789 | 2.643423 | 0.000838 | 0.001287 | 0.001303 |
| explicit_inst_small_vector_test.test | RUN | 0.531263 | 2.898227 | 2.330518 | 0.001348 | 0.001430 | 0.001256 |
| explicit_inst_slist_test.test | RUN | 0.407020 | 2.651301 | 1.825104 | 0.001221 | 0.001416 | 0.001099 |
| explicit_inst_set_test.test | RUN | 0.560141 | 3.034527 | 2.087377 | 0.001218 | 0.001374 | 0.001332 |
| explicit_inst_map_test.test | RUN | 0.602675 | 3.183235 | 2.293629 | 0.001500 | 0.001330 | 0.001268 |
| explicit_inst_list_test.test | RUN | 0.136316 | 0.719986 | 0.569767 | 0.001212 | 0.001370 | 0.001309 |
| explicit_inst_flat_set_test.test | RUN | 3.321684 | 23.351527 | 13.791034 | 0.001423 | 0.001420 | 0.001310 |
| explicit_inst_flat_map_test.test | RUN | 3.726925 | 24.405603 | 15.269736 | 0.001040 | 0.001254 | 0.001189 |
| explicit_inst_devector_test.test | RUN | 0.439157 | 2.839737 | 1.920930 | 0.001158 | 0.001355 | 0.001224 |
| explicit_inst_deque_test.test | RUN | 0.445723 | 3.097470 | 2.046292 | 0.001276 | 0.001286 | 0.001168 |
| devector_test.test | RUN | 6.841168 | 34.912864 | 27.783711 | 0.003232 | 0.003325 | 0.003894 |
| devector_options_test.test | RUN | 0.279637 | 1.706181 | 1.047227 | 0.001420 | 0.001556 | 0.001489 |
| deque_test.test | RUN | 4.437271 | 23.981942 | 17.193060 | 0.360383 | 0.365530 | 0.437016 |
| deque_options_test.test | RUN | 0.220210 | 0.622177 | 0.755930 | 0.001360 | 0.001392 | 0.001443 |
| copy_move_algo_test.test | RUN | 0.195072 | 0.714272 | 0.698446 | 0.001611 | 0.001589 | 0.001581 |
| common_iterator_test.test | RUN | 0.014166 | 0.035963 | 0.034040 | 0.000489 | 0.000530 | 0.001098 |
| boost_iterator_comp_test.test | RUN | 0.281878 | 0.852041 | 1.018022 | 0.001194 | 0.001369 | 0.001202 |
| allocator_traits_test.test | RUN | 0.161567 | 0.382039 | 0.472914 | 0.001217 | 0.001241 | 0.001374 |
| alloc_full_test.test | RUN | 0.181472 | 0.805164 | 0.710299 | 0.003962 | 0.004121 | 0.004045 |
| alloc_basic_test.test | RUN | 0.157229 | 0.573284 | 0.508671 | 0.001382 | 0.001352 | 0.001434 |
| adaptive_pool_test.test | RUN | 1.766610 | 13.775954 | 6.819975 | 0.008452 | 0.012051 | 0.009563 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.008×, 1.016× | 0.998× |
| clang | 1.069× | 1.071×, 1.067× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008830s | 0.008237s | 0.008900s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000802s | 0.000809s | 0.000804s | byte equality observed |
| alloc_full_test.test | 8 | 0.002718s | 0.002690s | 0.002841s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000740s | 0.000747s | 0.000747s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000772s | 0.000764s | 0.000764s | byte equality observed |
| common_iterator_test.test | 10 | 0.000360s | 0.000374s | 0.000758s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001155s | 0.000891s | 0.000969s | byte equality observed |
| deque_options_test.test | 10 | 0.000820s | 0.000806s | 0.000812s | byte equality observed |
| deque_test.test | 1 | 0.368958s | 0.371559s | 0.445335s | byte equality observed |
| devector_options_test.test | 10 | 0.000868s | 0.000824s | 0.000810s | byte equality observed |
| devector_test.test | 6 | 0.002837s | 0.002754s | 0.003569s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000707s | 0.000707s | 0.000694s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000693s | 0.000698s | 0.000682s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000709s | 0.000699s | 0.000704s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000713s | 0.000708s | 0.000711s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000695s | 0.000699s | 0.000696s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000707s | 0.000705s | 0.000709s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000709s | 0.000701s | 0.000717s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000698s | 0.000690s | 0.000713s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000707s | 0.000694s | 0.000706s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000707s | 0.000692s | 0.000714s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000693s | 0.000685s | 0.000706s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000701s | 0.000700s | 0.000705s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000698s | 0.000721s | 0.000697s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005658s | 0.005341s | 0.005384s | byte equality observed |
| flat_map_test.test | 4 | 0.006131s | 0.005685s | 0.005494s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005483s | 0.004982s | 0.005312s | byte equality observed |
| flat_set_test.test | 4 | 0.005420s | 0.004814s | 0.005184s | byte equality observed |
| flat_tree_test.test | 10 | 0.000716s | 0.000702s | 0.000710s | byte equality observed |
| global_resource_test.test | 10 | 0.000743s | 0.000730s | 0.000727s | byte equality observed |
| hub_api_test.test | 8 | 0.002366s | 0.002219s | 0.002151s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000712s | 0.000718s | 0.000711s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.049347s | 0.054611s | 0.051351s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000748s | 0.000763s | 0.000752s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000756s | 0.000751s | 0.000740s | byte equality observed |
| hub_sort_test.test | 1 | 0.429964s | 0.438928s | 0.413329s | byte equality observed |
| hub_stability_test.test | 10 | 0.000951s | 0.000960s | 0.000997s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000744s | 0.000746s | 0.000748s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000750s | 0.000746s | 0.000759s | byte equality observed |
| is_constructible_test.test | 10 | 0.000344s | 0.000346s | 0.000714s | byte equality observed |
| list_test.test | 2 | 0.015303s | 0.015544s | 0.015874s | byte equality observed |
| map_test.test | 3 | 0.007525s | 0.007315s | 0.007197s | byte equality observed |
| memory_resource_test.test | 10 | 0.000746s | 0.000743s | 0.000735s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000743s | 0.000743s | 0.000766s | byte equality observed |
| nest_api_test.test | 10 | 0.001629s | 0.001628s | 0.001645s | byte equality observed |
| nest_test.test | 10 | 0.000767s | 0.000757s | 0.000765s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001095s | 0.001103s | 0.001106s | byte equality observed |
| node_allocator_test.test | 3 | 0.006480s | 0.006548s | 0.006628s | byte equality observed |
| node_handle_test.test | 10 | 0.000741s | 0.000725s | 0.000740s | byte equality observed |
| null_iterators_test.test | 10 | 0.000735s | 0.000732s | 0.000741s | byte equality observed |
| pair_test.test | 10 | 0.000730s | 0.000749s | 0.000742s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000725s | 0.000713s | 0.000713s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000696s | 0.000739s | 0.000729s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000701s | 0.000720s | 0.000713s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000693s | 0.000709s | 0.000724s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000704s | 0.000721s | 0.000729s | byte equality observed |
| pmr_list_test.test | 10 | 0.000718s | 0.000733s | 0.000724s | byte equality observed |
| pmr_map_test.test | 10 | 0.000708s | 0.000723s | 0.000714s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000710s | 0.000724s | 0.000722s | byte equality observed |
| pmr_set_test.test | 10 | 0.000722s | 0.000717s | 0.000713s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000723s | 0.000712s | 0.000722s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000712s | 0.000712s | 0.000739s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000709s | 0.000720s | 0.000731s | byte equality observed |
| pmr_string_test.test | 10 | 0.000342s | 0.000336s | 0.000756s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000337s | 0.000349s | 0.000770s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000745s | 0.000756s | 0.000810s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000718s | 0.000748s | 0.000809s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000749s | 0.000743s | 0.000801s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000756s | 0.000745s | 0.000781s | byte equality observed |
| segtor_options_test.test | 10 | 0.000791s | 0.000786s | 0.000773s | byte equality observed |
| segtor_test.test | 1 | 0.456495s | 0.462364s | 0.495793s | byte equality observed |
| set_test.test | 2 | 0.010677s | 0.009491s | 0.010314s | byte equality observed |
| slist_test.test | 2 | 0.016113s | 0.015976s | 0.015944s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000818s | 0.000808s | 0.000819s | byte equality observed |
| small_vector_test.test | 7 | 0.001656s | 0.001571s | 0.002732s | byte equality observed |
| stable_vector_test.test | 1 | 0.027546s | 0.027896s | 0.028575s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000788s | 0.000761s | 0.000814s | byte equality observed |
| static_vector_test.test | 10 | 0.001024s | 0.000969s | 0.001019s | byte equality observed |
| string_options_test.test | 10 | 0.000766s | 0.000778s | 0.000759s | byte equality observed |
| string_test.test | 3 | 0.009042s | 0.008914s | 0.009286s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000717s | 0.000745s | 0.000727s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000759s | 0.000769s | 0.000774s | byte equality observed |
| throw_exception_test.test | 10 | 0.000720s | 0.000719s | 0.000710s | byte equality observed |
| tree_test.test | 10 | 0.000717s | 0.000718s | 0.000714s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000757s | 0.000743s | 0.000760s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000718s | 0.000710s | 0.000727s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000347s | 0.000340s | 0.000700s | byte equality observed |
| vector_options_test.test | 10 | 0.000836s | 0.000826s | 0.000835s | byte equality observed |
| vector_test.test | 5 | 0.002871s | 0.002945s | 0.003906s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
