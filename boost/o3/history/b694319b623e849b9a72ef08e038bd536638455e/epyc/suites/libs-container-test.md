# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.003379 | 40.436440 | 33.317150 | 0.007518 | 0.006745 | 0.009357 |
| vector_options_test.test | RUN | 0.444846 | 1.804232 | 1.477110 | 0.002762 | 0.002722 | 0.002790 |
| uses_allocator_test.test | RUN | 0.073463 | 0.159659 | 0.207153 | 0.000884 | 0.000785 | 0.002401 |
| uses_allocator_construction_test.test | RUN | 0.241679 | 0.571857 | 0.746887 | 0.002584 | 0.002191 | 0.002476 |
| unsynchronized_pool_resource_test.test | RUN | 0.301062 | 1.658244 | 0.939886 | 0.002574 | 0.002415 | 0.002428 |
| tree_test.test | RUN | 1.256988 | 6.270600 | 4.650664 | 0.002504 | 0.002496 | 0.002110 |
| throw_exception_test.test | RUN | 0.151229 | 0.377767 | 0.478010 | 0.002355 | 0.002369 | 0.002286 |
| synchronized_pool_resource_test.test | RUN | 0.304204 | 1.714461 | 0.918604 | 0.002505 | 0.002842 | 0.002296 |
| string_view_compat_test.test | RUN | 0.522110 | 3.452449 | 1.745005 | 0.002344 | 0.002722 | 0.002362 |
| string_test.test | RUN | 2.245172 | 12.874821 | 8.620110 | 0.017665 | 0.018185 | 0.018285 |
| string_options_test.test | RUN | 0.422645 | 2.670454 | 1.415781 | 0.002518 | 0.002640 | 0.002240 |
| static_vector_test.test | RUN | 2.189750 | 10.595089 | 8.993275 | 0.003319 | 0.002885 | 0.002970 |
| static_vector_options_test.test | RUN | 0.294799 | 0.733657 | 0.840482 | 0.002467 | 0.002731 | 0.002715 |
| stable_vector_test.test | RUN | 4.920576 | 22.070243 | 17.364292 | 0.042820 | 0.037505 | 0.039638 |
| small_vector_test.test | RUN | 3.410884 | 15.445097 | 12.483263 | 0.004868 | 0.004262 | 0.006410 |
| small_vector_options_test.test | RUN | 0.488240 | 1.871740 | 1.658548 | 0.002760 | 0.002264 | 0.002662 |
| slist_test.test | RUN | 2.862357 | 13.886211 | 11.260792 | 0.030907 | 0.029582 | 0.029503 |
| set_test.test | RUN | 4.299793 | 26.436007 | 20.201310 | 0.016852 | 0.016777 | 0.019571 |
| segtor_test.test | RUN | 6.047958 | 27.841836 | 22.469243 | 0.848517 | 0.782564 | 0.772028 |
| segtor_options_test.test | RUN | 0.344587 | 0.829733 | 1.025302 | 0.002776 | 0.002686 | 0.002096 |
| scoped_allocator_usage_test.test | RUN | 1.093773 | 4.165140 | 3.870624 | 0.002394 | 0.002016 | 0.002188 |
| scoped_allocator_adaptor_test.test | RUN | 0.592079 | 1.250277 | 1.755206 | 0.002518 | 0.002130 | 0.002304 |
| resource_adaptor_test.test | RUN | 0.286316 | 0.715939 | 0.795821 | 0.002686 | 0.002100 | 0.002238 |
| polymorphic_allocator_test.test | RUN | 0.240084 | 0.594634 | 0.634395 | 0.002532 | 0.002142 | 0.002044 |
| pmr_vector_test.test | RUN | 0.133313 | 0.220128 | 0.337270 | 0.001056 | 0.000991 | 0.002080 |
| pmr_string_test.test | RUN | 0.259781 | 0.474515 | 0.633309 | 0.001018 | 0.001022 | 0.002200 |
| pmr_stable_vector_test.test | RUN | 0.281267 | 0.739492 | 0.888708 | 0.002204 | 0.002257 | 0.002150 |
| pmr_small_vector_test.test | RUN | 0.155472 | 0.315240 | 0.416318 | 0.002540 | 0.002300 | 0.002078 |
| pmr_slist_test.test | RUN | 0.212103 | 0.955905 | 0.855595 | 0.002350 | 0.002519 | 0.002054 |
| pmr_set_test.test | RUN | 0.241644 | 0.537132 | 0.677641 | 0.001836 | 0.002349 | 0.002030 |
| pmr_nest_test.test | RUN | 0.194713 | 0.342141 | 0.392895 | 0.001991 | 0.002186 | 0.002286 |
| pmr_map_test.test | RUN | 0.251052 | 0.525077 | 0.638928 | 0.002558 | 0.002164 | 0.002175 |
| pmr_list_test.test | RUN | 0.163417 | 0.345296 | 0.442215 | 0.001760 | 0.002230 | 0.002187 |
| pmr_hub_test.test | RUN | 0.231949 | 0.468102 | 0.587807 | 0.002262 | 0.002390 | 0.002136 |
| pmr_flat_set_test.test | RUN | 0.181517 | 0.360239 | 0.479297 | 0.002658 | 0.002340 | 0.002051 |
| pmr_flat_map_test.test | RUN | 0.223006 | 0.424791 | 0.603838 | 0.001942 | 0.002186 | 0.002019 |
| pmr_devector_test.test | RUN | 0.137128 | 0.356411 | 0.392101 | 0.002250 | 0.002094 | 0.001851 |
| pmr_deque_test.test | RUN | 0.134426 | 0.291108 | 0.399844 | 0.002486 | 0.002086 | 0.002089 |
| pair_test.test | RUN | 0.357100 | 0.738839 | 0.847285 | 0.002432 | 0.002404 | 0.002082 |
| null_iterators_test.test | RUN | 0.550745 | 1.357067 | 1.499074 | 0.002108 | 0.002451 | 0.002150 |
| node_handle_test.test | RUN | 0.224363 | 1.684791 | 0.597387 | 0.001960 | 0.002504 | 0.002335 |
| node_allocator_test.test | RUN | 3.325939 | 16.814574 | 13.422232 | 0.013542 | 0.013645 | 0.011898 |
| new_delete_resource_test.test | RUN | 0.298694 | 1.011652 | 0.880570 | 0.003462 | 0.003459 | 0.002862 |
| nest_test.test | RUN | 0.719474 | 4.603925 | 2.746340 | 0.002506 | 0.002472 | 0.002206 |
| nest_api_test.test | RUN | 1.247816 | 8.710514 | 5.564358 | 0.003625 | 0.003097 | 0.002705 |
| monotonic_buffer_resource_test.test | RUN | 0.326758 | 1.796386 | 0.872652 | 0.002404 | 0.002157 | 0.002182 |
| memory_resource_test.test | RUN | 0.197339 | 0.491135 | 0.523788 | 0.002329 | 0.002200 | 0.002194 |
| map_test.test | RUN | 5.943818 | 28.894701 | 28.737698 | 0.012704 | 0.013061 | 0.012786 |
| list_test.test | RUN | 3.191879 | 14.874881 | 11.792397 | 0.030912 | 0.025908 | 0.029715 |
| is_constructible_test.test | RUN | 0.120598 | 0.209578 | 0.297004 | 0.001155 | 0.000951 | 0.002282 |
| insert_vs_emplace_test.test | RUN | 0.363548 | 1.202137 | 1.547831 | 0.002688 | 0.002632 | 0.002400 |
| hub_uses_allocator_test.test | RUN | 0.421562 | 1.037833 | 1.198164 | 0.002794 | 0.002064 | 0.002323 |
| hub_stability_test.test | RUN | 0.792618 | 4.604943 | 3.872205 | 0.003028 | 0.002680 | 0.002466 |
| hub_sort_test.test | RUN | 0.503918 | 2.129922 | 1.824240 | 0.695929 | 0.631451 | 0.591987 |
| hub_pocxx_test.test | RUN | 0.479111 | 2.505520 | 1.393749 | 0.002712 | 0.002358 | 0.001849 |
| hub_new_extended_alignment_test.test | RUN | 0.285561 | 0.747057 | 0.766845 | 0.002499 | 0.002285 | 0.001854 |
| hub_exception_safety_test.test | RUN | 1.076381 | 5.724309 | 4.146535 | 0.132492 | 0.120296 | 0.135178 |
| hub_empty_sort_test.test | RUN | 0.298395 | 0.711057 | 0.905163 | 0.002544 | 0.002126 | 0.002303 |
| hub_api_test.test | RUN | 3.334032 | 24.960983 | 12.699715 | 0.005396 | 0.004571 | 0.004366 |
| global_resource_test.test | RUN | 0.183394 | 0.429630 | 0.493637 | 0.002638 | 0.002403 | 0.002450 |
| flat_tree_test.test | RUN | 5.372248 | 35.861620 | 23.735278 | 0.002282 | 0.002248 | 0.002146 |
| flat_set_test.test | RUN | 6.649840 | 45.438337 | 31.223714 | 0.010418 | 0.008094 | 0.009875 |
| flat_set_adaptor_test.test | RUN | 5.083681 | 40.641668 | 23.962880 | 0.010882 | 0.008675 | 0.009784 |
| flat_map_test.test | RUN | 10.489609 | 68.321028 | 51.002897 | 0.012170 | 0.010817 | 0.010338 |
| flat_map_adaptor_test.test | RUN | 6.977767 | 49.909181 | 36.338429 | 0.009759 | 0.010072 | 0.009789 |
| explicit_inst_vector_test.test | RUN | 1.072757 | 6.376376 | 5.252755 | 0.002499 | 0.002146 | 0.002067 |
| explicit_inst_string_test.test | RUN | 1.550860 | 11.400457 | 7.207179 | 0.002569 | 0.002262 | 0.002200 |
| explicit_inst_static_vector_test.test | RUN | 0.167309 | 0.449211 | 0.515479 | 0.002456 | 0.002556 | 0.002008 |
| explicit_inst_stable_vector_test.test | RUN | 0.946171 | 4.176671 | 3.209435 | 0.002538 | 0.002410 | 0.001667 |
| explicit_inst_small_vector_test.test | RUN | 0.799161 | 3.748925 | 3.190543 | 0.002293 | 0.002292 | 0.002087 |
| explicit_inst_slist_test.test | RUN | 0.638833 | 3.508482 | 2.345696 | 0.002508 | 0.002038 | 0.002180 |
| explicit_inst_set_test.test | RUN | 0.834033 | 4.075842 | 2.982843 | 0.002466 | 0.002374 | 0.002102 |
| explicit_inst_map_test.test | RUN | 0.938097 | 4.259030 | 3.179179 | 0.002258 | 0.002582 | 0.002164 |
| explicit_inst_list_test.test | RUN | 0.226828 | 0.976196 | 0.801687 | 0.001440 | 0.002418 | 0.002559 |
| explicit_inst_flat_set_test.test | RUN | 4.332507 | 30.669527 | 18.031552 | 0.002470 | 0.002220 | 0.002238 |
| explicit_inst_flat_map_test.test | RUN | 4.896763 | 32.505339 | 19.964094 | 0.002326 | 0.002193 | 0.002332 |
| explicit_inst_devector_test.test | RUN | 0.643390 | 3.773119 | 2.573326 | 0.002458 | 0.002513 | 0.002327 |
| explicit_inst_deque_test.test | RUN | 0.675649 | 4.084819 | 2.670831 | 0.002562 | 0.002240 | 0.002181 |
| devector_test.test | RUN | 9.282661 | 51.564188 | 36.880226 | 0.004631 | 0.004431 | 0.005526 |
| devector_options_test.test | RUN | 0.444760 | 2.321846 | 1.565221 | 0.002923 | 0.002604 | 0.002258 |
| deque_test.test | RUN | 5.974224 | 28.407424 | 19.076242 | 0.445041 | 0.426181 | 0.523129 |
| deque_options_test.test | RUN | 0.356688 | 0.931514 | 1.139893 | 0.002487 | 0.002661 | 0.002414 |
| copy_move_algo_test.test | RUN | 0.311001 | 0.970579 | 0.933483 | 0.002639 | 0.002489 | 0.002511 |
| common_iterator_test.test | RUN | 0.024752 | 0.058464 | 0.062439 | 0.001114 | 0.000879 | 0.002092 |
| boost_iterator_comp_test.test | RUN | 0.461188 | 1.192501 | 1.433010 | 0.002469 | 0.002438 | 0.002258 |
| allocator_traits_test.test | RUN | 0.275454 | 0.591215 | 0.725828 | 0.001912 | 0.002394 | 0.002136 |
| alloc_full_test.test | RUN | 0.283859 | 1.188113 | 0.996504 | 0.005728 | 0.006082 | 0.005602 |
| alloc_basic_test.test | RUN | 0.248970 | 0.821453 | 0.758200 | 0.002482 | 0.002208 | 0.002063 |
| adaptive_pool_test.test | RUN | 2.426748 | 14.993687 | 13.673575 | 0.012772 | 0.012294 | 0.017318 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.963×, 0.978× | 1.012× |
| clang | 0.999× | 0.985×, 1.012× | 0.973× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.012025s | 0.011517s | 0.012788s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001206s | 0.001201s | 0.001214s | byte equality observed |
| alloc_full_test.test | 6 | 0.003510s | 0.003430s | 0.003616s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001121s | 0.001097s | 0.001107s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001176s | 0.001197s | 0.001140s | byte equality observed |
| common_iterator_test.test | 10 | 0.000544s | 0.000549s | 0.001139s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001431s | 0.001271s | 0.001276s | byte equality observed |
| deque_options_test.test | 10 | 0.001192s | 0.001246s | 0.001206s | byte equality observed |
| deque_test.test | 1 | 0.475501s | 0.467633s | 0.528181s | byte equality observed |
| devector_options_test.test | 9 | 0.001322s | 0.001376s | 0.001272s | byte equality observed |
| devector_test.test | 4 | 0.003771s | 0.003807s | 0.005119s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001106s | 0.001131s | 0.001099s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001065s | 0.001139s | 0.001073s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001061s | 0.001131s | 0.001070s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001073s | 0.001113s | 0.001088s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001065s | 0.001154s | 0.001065s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001091s | 0.001150s | 0.001060s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001066s | 0.001131s | 0.001061s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001077s | 0.001142s | 0.001079s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001059s | 0.001129s | 0.001036s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001068s | 0.001120s | 0.001039s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001081s | 0.001106s | 0.001064s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001090s | 0.001124s | 0.001063s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001119s | 0.001143s | 0.001052s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006916s | 0.006718s | 0.006684s | byte equality observed |
| flat_map_test.test | 3 | 0.007487s | 0.006940s | 0.006852s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.006857s | 0.006284s | 0.007098s | byte equality observed |
| flat_set_test.test | 3 | 0.006820s | 0.006256s | 0.006751s | byte equality observed |
| flat_tree_test.test | 10 | 0.001160s | 0.001153s | 0.001104s | byte equality observed |
| global_resource_test.test | 10 | 0.001181s | 0.001148s | 0.001123s | byte equality observed |
| hub_api_test.test | 6 | 0.002977s | 0.002574s | 0.002524s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001112s | 0.001130s | 0.001089s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.082604s | 0.080312s | 0.084961s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001215s | 0.001211s | 0.001177s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001229s | 0.001208s | 0.001100s | byte equality observed |
| hub_sort_test.test | 1 | 0.514304s | 0.503457s | 0.498576s | byte equality observed |
| hub_stability_test.test | 9 | 0.001423s | 0.001384s | 0.001374s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001130s | 0.001086s | 0.001087s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001132s | 0.001108s | 0.001113s | byte equality observed |
| is_constructible_test.test | 10 | 0.000524s | 0.000493s | 0.001038s | byte equality observed |
| list_test.test | 1 | 0.020444s | 0.019804s | 0.019910s | byte equality observed |
| map_test.test | 2 | 0.009049s | 0.008943s | 0.008763s | byte equality observed |
| memory_resource_test.test | 10 | 0.001143s | 0.001153s | 0.001066s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001122s | 0.001107s | 0.001104s | byte equality observed |
| nest_api_test.test | 9 | 0.001802s | 0.001843s | 0.001808s | byte equality observed |
| nest_test.test | 10 | 0.001130s | 0.001162s | 0.001101s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001635s | 0.001666s | 0.001631s | byte equality observed |
| node_allocator_test.test | 3 | 0.008261s | 0.008195s | 0.008395s | byte equality observed |
| node_handle_test.test | 10 | 0.001135s | 0.001130s | 0.001107s | byte equality observed |
| null_iterators_test.test | 10 | 0.001094s | 0.001066s | 0.001103s | byte equality observed |
| pair_test.test | 10 | 0.001106s | 0.001104s | 0.001108s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001074s | 0.001063s | 0.001068s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001068s | 0.001066s | 0.001081s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001090s | 0.001046s | 0.001091s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001065s | 0.001055s | 0.001053s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001099s | 0.001082s | 0.001084s | byte equality observed |
| pmr_list_test.test | 10 | 0.001099s | 0.001109s | 0.001090s | byte equality observed |
| pmr_map_test.test | 10 | 0.001086s | 0.001157s | 0.001080s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001084s | 0.001094s | 0.001102s | byte equality observed |
| pmr_set_test.test | 10 | 0.001082s | 0.001119s | 0.001082s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001083s | 0.001117s | 0.001093s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001102s | 0.001125s | 0.001092s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001102s | 0.001122s | 0.001090s | byte equality observed |
| pmr_string_test.test | 10 | 0.000524s | 0.000538s | 0.001115s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000540s | 0.000542s | 0.001114s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001159s | 0.001147s | 0.001164s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001111s | 0.001175s | 0.001169s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001126s | 0.001115s | 0.001175s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001191s | 0.001177s | 0.001161s | byte equality observed |
| segtor_options_test.test | 10 | 0.001191s | 0.001185s | 0.001139s | byte equality observed |
| segtor_test.test | 1 | 0.475276s | 0.437748s | 0.443516s | byte equality observed |
| set_test.test | 2 | 0.012665s | 0.011473s | 0.012576s | byte equality observed |
| slist_test.test | 1 | 0.019915s | 0.020374s | 0.019683s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001212s | 0.001284s | 0.001198s | byte equality observed |
| small_vector_test.test | 4 | 0.002590s | 0.002364s | 0.004113s | byte equality observed |
| stable_vector_test.test | 1 | 0.029789s | 0.029770s | 0.029867s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001246s | 0.001266s | 0.001177s | byte equality observed |
| static_vector_test.test | 10 | 0.001547s | 0.001440s | 0.001460s | byte equality observed |
| string_options_test.test | 10 | 0.001183s | 0.001191s | 0.001154s | byte equality observed |
| string_test.test | 2 | 0.013694s | 0.013675s | 0.013078s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001148s | 0.001140s | 0.001109s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001183s | 0.001171s | 0.001170s | byte equality observed |
| throw_exception_test.test | 10 | 0.001126s | 0.001106s | 0.001061s | byte equality observed |
| tree_test.test | 10 | 0.001110s | 0.001103s | 0.001077s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001159s | 0.001161s | 0.001156s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001111s | 0.001078s | 0.001080s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000526s | 0.000512s | 0.001061s | byte equality observed |
| vector_options_test.test | 10 | 0.001280s | 0.001229s | 0.001246s | byte equality observed |
| vector_test.test | 4 | 0.004124s | 0.003961s | 0.005786s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
