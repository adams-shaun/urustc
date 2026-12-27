# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 7.712136 | 41.564839 | 37.822804 | 0.007449 | 0.006364 | 0.009616 |
| vector_options_test.test | RUN | 0.452205 | 2.009785 | 1.701867 | 0.002352 | 0.001993 | 0.002232 |
| uses_allocator_test.test | RUN | 0.086039 | 0.171106 | 0.246421 | 0.000789 | 0.000769 | 0.001934 |
| uses_allocator_construction_test.test | RUN | 0.262305 | 0.623996 | 0.863983 | 0.001902 | 0.001779 | 0.001882 |
| unsynchronized_pool_resource_test.test | RUN | 0.317436 | 1.825041 | 1.124749 | 0.002144 | 0.001982 | 0.001992 |
| tree_test.test | RUN | 1.172809 | 6.294641 | 5.509264 | 0.001851 | 0.001960 | 0.001792 |
| throw_exception_test.test | RUN | 0.176369 | 0.383224 | 0.595609 | 0.002050 | 0.001765 | 0.002046 |
| synchronized_pool_resource_test.test | RUN | 0.317402 | 1.812779 | 1.118387 | 0.002114 | 0.002134 | 0.002114 |
| string_view_compat_test.test | RUN | 0.539338 | 3.609826 | 2.078544 | 0.001940 | 0.002112 | 0.001963 |
| string_test.test | RUN | 2.144754 | 13.410132 | 10.473408 | 0.021949 | 0.021116 | 0.022473 |
| string_options_test.test | RUN | 0.399313 | 3.028176 | 1.770304 | 0.001764 | 0.002584 | 0.002042 |
| static_vector_test.test | RUN | 2.051646 | 11.095604 | 10.123779 | 0.002714 | 0.002691 | 0.002656 |
| static_vector_options_test.test | RUN | 0.284853 | 0.789858 | 1.049079 | 0.002155 | 0.002152 | 0.002106 |
| stable_vector_test.test | RUN | 4.579573 | 22.335660 | 19.316126 | 0.036674 | 0.037186 | 0.038715 |
| small_vector_test.test | RUN | 3.196330 | 15.746500 | 14.427377 | 0.004498 | 0.004030 | 0.007051 |
| small_vector_options_test.test | RUN | 0.475114 | 1.966408 | 2.006193 | 0.002133 | 0.002291 | 0.002340 |
| slist_test.test | RUN | 2.759271 | 14.105899 | 12.808604 | 0.034053 | 0.033914 | 0.034446 |
| set_test.test | RUN | 4.053024 | 26.456552 | 22.341523 | 0.020087 | 0.017499 | 0.019597 |
| segtor_test.test | RUN | 5.427568 | 28.571697 | 25.385924 | 1.072422 | 0.911668 | 0.925087 |
| segtor_options_test.test | RUN | 0.332554 | 0.830539 | 1.318869 | 0.002102 | 0.002104 | 0.001884 |
| scoped_allocator_usage_test.test | RUN | 1.018372 | 4.413375 | 4.453788 | 0.002008 | 0.002032 | 0.001851 |
| scoped_allocator_adaptor_test.test | RUN | 0.563569 | 1.291193 | 2.137995 | 0.002030 | 0.001968 | 0.001881 |
| resource_adaptor_test.test | RUN | 0.278560 | 0.797616 | 0.952148 | 0.001978 | 0.001792 | 0.002128 |
| polymorphic_allocator_test.test | RUN | 0.220516 | 0.624349 | 0.751560 | 0.001681 | 0.001920 | 0.001654 |
| pmr_vector_test.test | RUN | 0.128090 | 0.245904 | 0.421005 | 0.000727 | 0.000843 | 0.001899 |
| pmr_string_test.test | RUN | 0.241097 | 0.517273 | 0.774019 | 0.000895 | 0.000850 | 0.001966 |
| pmr_stable_vector_test.test | RUN | 0.260264 | 0.795805 | 1.076551 | 0.001936 | 0.002054 | 0.001878 |
| pmr_small_vector_test.test | RUN | 0.148020 | 0.327479 | 0.524940 | 0.001844 | 0.001992 | 0.001829 |
| pmr_slist_test.test | RUN | 0.209131 | 1.022796 | 0.903550 | 0.001883 | 0.002038 | 0.002012 |
| pmr_set_test.test | RUN | 0.242407 | 0.560000 | 0.839110 | 0.001896 | 0.001753 | 0.001828 |
| pmr_nest_test.test | RUN | 0.194117 | 0.382342 | 0.617594 | 0.001748 | 0.001882 | 0.001948 |
| pmr_map_test.test | RUN | 0.242172 | 0.582751 | 0.778329 | 0.001911 | 0.001769 | 0.001958 |
| pmr_list_test.test | RUN | 0.168106 | 0.354659 | 0.507978 | 0.001928 | 0.001740 | 0.001892 |
| pmr_hub_test.test | RUN | 0.222207 | 0.476399 | 0.751033 | 0.001754 | 0.001914 | 0.002042 |
| pmr_flat_set_test.test | RUN | 0.175160 | 0.377939 | 0.545392 | 0.001850 | 0.001468 | 0.001712 |
| pmr_flat_map_test.test | RUN | 0.218342 | 0.450571 | 0.747020 | 0.001788 | 0.001815 | 0.001611 |
| pmr_devector_test.test | RUN | 0.145900 | 0.381171 | 0.456881 | 0.001687 | 0.001984 | 0.001931 |
| pmr_deque_test.test | RUN | 0.140558 | 0.318232 | 0.515040 | 0.001685 | 0.001998 | 0.002021 |
| pair_test.test | RUN | 0.355109 | 0.745238 | 1.072970 | 0.001761 | 0.002099 | 0.001920 |
| null_iterators_test.test | RUN | 0.545143 | 1.442885 | 1.931082 | 0.001966 | 0.001930 | 0.001839 |
| node_handle_test.test | RUN | 0.205882 | 1.816629 | 0.776131 | 0.001690 | 0.001906 | 0.002058 |
| node_allocator_test.test | RUN | 3.294564 | 17.832075 | 15.931089 | 0.013438 | 0.011558 | 0.013014 |
| new_delete_resource_test.test | RUN | 0.261329 | 1.126663 | 1.101536 | 0.002513 | 0.002959 | 0.002742 |
| nest_test.test | RUN | 0.723085 | 4.980609 | 3.522157 | 0.002284 | 0.001974 | 0.001859 |
| nest_api_test.test | RUN | 1.198763 | 9.374597 | 6.502267 | 0.003165 | 0.003232 | 0.003170 |
| monotonic_buffer_resource_test.test | RUN | 0.308533 | 1.938735 | 1.079652 | 0.002040 | 0.002017 | 0.001938 |
| memory_resource_test.test | RUN | 0.190799 | 0.550172 | 0.634868 | 0.001976 | 0.002056 | 0.001916 |
| map_test.test | RUN | 5.566666 | 29.809073 | 33.418681 | 0.014888 | 0.014372 | 0.013857 |
| list_test.test | RUN | 3.004041 | 15.344168 | 13.753996 | 0.034498 | 0.034470 | 0.034277 |
| is_constructible_test.test | RUN | 0.123498 | 0.219827 | 0.398089 | 0.000945 | 0.000839 | 0.002083 |
| insert_vs_emplace_test.test | RUN | 0.355499 | 1.294420 | 1.973748 | 0.002014 | 0.002054 | 0.001960 |
| hub_uses_allocator_test.test | RUN | 0.389715 | 1.083307 | 1.476023 | 0.001868 | 0.002008 | 0.001962 |
| hub_stability_test.test | RUN | 0.747087 | 4.968882 | 4.678015 | 0.002437 | 0.002332 | 0.002276 |
| hub_sort_test.test | RUN | 0.482594 | 2.280868 | 2.248161 | 0.639858 | 0.598332 | 0.616851 |
| hub_pocxx_test.test | RUN | 0.478661 | 2.708813 | 1.728285 | 0.001955 | 0.001935 | 0.001991 |
| hub_new_extended_alignment_test.test | RUN | 0.273648 | 0.823409 | 0.954138 | 0.001962 | 0.001686 | 0.001806 |
| hub_exception_safety_test.test | RUN | 1.012720 | 6.163180 | 4.869752 | 0.104122 | 0.112972 | 0.103751 |
| hub_empty_sort_test.test | RUN | 0.305143 | 0.753644 | 1.085949 | 0.002116 | 0.002066 | 0.001984 |
| hub_api_test.test | RUN | 3.083765 | 24.987839 | 15.305143 | 0.004786 | 0.004621 | 0.003976 |
| global_resource_test.test | RUN | 0.196969 | 0.531555 | 0.568756 | 0.002136 | 0.002256 | 0.001956 |
| flat_tree_test.test | RUN | 5.235774 | 37.630869 | 26.707742 | 0.001904 | 0.001925 | 0.001956 |
| flat_set_test.test | RUN | 6.470582 | 48.106929 | 35.841655 | 0.010557 | 0.009546 | 0.010339 |
| flat_set_adaptor_test.test | RUN | 4.858781 | 42.743852 | 27.629835 | 0.010638 | 0.010047 | 0.010834 |
| flat_map_test.test | RUN | 10.028429 | 71.319291 | 57.052398 | 0.011684 | 0.011223 | 0.011017 |
| flat_map_adaptor_test.test | RUN | 6.643582 | 52.268635 | 40.199788 | 0.010683 | 0.010772 | 0.010291 |
| explicit_inst_vector_test.test | RUN | 1.060807 | 6.979940 | 6.365591 | 0.002071 | 0.001938 | 0.002060 |
| explicit_inst_string_test.test | RUN | 1.572336 | 12.462895 | 8.781096 | 0.001950 | 0.001980 | 0.001882 |
| explicit_inst_static_vector_test.test | RUN | 0.163555 | 0.481315 | 0.674278 | 0.001848 | 0.001998 | 0.001976 |
| explicit_inst_stable_vector_test.test | RUN | 0.918936 | 4.467192 | 4.153882 | 0.002090 | 0.002002 | 0.002120 |
| explicit_inst_small_vector_test.test | RUN | 0.831544 | 4.046355 | 3.774317 | 0.001860 | 0.001930 | 0.001895 |
| explicit_inst_slist_test.test | RUN | 0.660315 | 3.675178 | 3.022235 | 0.002008 | 0.002078 | 0.001959 |
| explicit_inst_set_test.test | RUN | 0.857210 | 4.339288 | 3.567109 | 0.001870 | 0.001946 | 0.001892 |
| explicit_inst_map_test.test | RUN | 0.924973 | 4.480520 | 3.871095 | 0.001938 | 0.002052 | 0.002014 |
| explicit_inst_list_test.test | RUN | 0.223817 | 1.023695 | 0.995238 | 0.001907 | 0.001864 | 0.002042 |
| explicit_inst_flat_set_test.test | RUN | 4.212010 | 32.395976 | 22.234465 | 0.001933 | 0.002014 | 0.002070 |
| explicit_inst_flat_map_test.test | RUN | 4.650404 | 33.607884 | 24.298108 | 0.001932 | 0.002006 | 0.001863 |
| explicit_inst_devector_test.test | RUN | 0.625223 | 4.096858 | 3.017109 | 0.002099 | 0.002026 | 0.001932 |
| explicit_inst_deque_test.test | RUN | 0.669548 | 4.416865 | 3.305291 | 0.002083 | 0.002039 | 0.001882 |
| devector_test.test | RUN | 8.671384 | 52.034901 | 42.523643 | 0.004178 | 0.003848 | 0.005180 |
| devector_options_test.test | RUN | 0.482033 | 2.467341 | 1.902922 | 0.002734 | 0.002306 | 0.002363 |
| deque_test.test | RUN | 4.982801 | 30.791983 | 23.149059 | 0.449113 | 0.429563 | 0.546483 |
| deque_options_test.test | RUN | 0.331602 | 0.913093 | 1.399992 | 0.002000 | 0.001908 | 0.001886 |
| copy_move_algo_test.test | RUN | 0.310881 | 1.162389 | 1.193029 | 0.002234 | 0.002449 | 0.002133 |
| common_iterator_test.test | RUN | 0.027179 | 0.056992 | 0.059933 | 0.000775 | 0.000853 | 0.002066 |
| boost_iterator_comp_test.test | RUN | 0.460094 | 1.327736 | 1.869747 | 0.001883 | 0.002038 | 0.002032 |
| allocator_traits_test.test | RUN | 0.280809 | 0.607304 | 0.938116 | 0.001941 | 0.002078 | 0.002064 |
| alloc_full_test.test | RUN | 0.282636 | 1.233575 | 1.263066 | 0.006126 | 0.006446 | 0.005972 |
| alloc_basic_test.test | RUN | 0.248835 | 0.881503 | 0.928462 | 0.002002 | 0.002173 | 0.002269 |
| adaptive_pool_test.test | RUN | 2.936257 | 12.426894 | 14.991274 | 0.012813 | 0.011278 | 0.012523 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.956× | 0.950×, 0.962× | 1.028× |
| clang | 1.007× | 1.009×, 1.006× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013233s | 0.011781s | 0.013501s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001213s | 0.001227s | 0.001264s | byte equality observed |
| alloc_full_test.test | 6 | 0.003895s | 0.003754s | 0.003966s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001127s | 0.001101s | 0.001145s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001189s | 0.001182s | 0.001178s | byte equality observed |
| common_iterator_test.test | 10 | 0.000595s | 0.000560s | 0.001186s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001395s | 0.001332s | 0.001333s | byte equality observed |
| deque_options_test.test | 10 | 0.001236s | 0.001275s | 0.001233s | byte equality observed |
| deque_test.test | 1 | 0.469865s | 0.470253s | 0.583802s | byte equality observed |
| devector_options_test.test | 10 | 0.001380s | 0.001264s | 0.001264s | byte equality observed |
| devector_test.test | 4 | 0.003647s | 0.003568s | 0.004813s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001095s | 0.001097s | 0.001101s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001072s | 0.001099s | 0.001098s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001100s | 0.001087s | 0.001091s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001095s | 0.001098s | 0.001110s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001085s | 0.001081s | 0.001069s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001096s | 0.001085s | 0.001073s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001094s | 0.001094s | 0.001080s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001093s | 0.001090s | 0.001082s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001087s | 0.001100s | 0.001087s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001098s | 0.001097s | 0.001111s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001081s | 0.001078s | 0.001115s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001107s | 0.001099s | 0.001096s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001093s | 0.001087s | 0.001117s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006929s | 0.006731s | 0.006760s | byte equality observed |
| flat_map_test.test | 3 | 0.007416s | 0.007181s | 0.006991s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007126s | 0.006385s | 0.006961s | byte equality observed |
| flat_set_test.test | 3 | 0.007024s | 0.006178s | 0.006905s | byte equality observed |
| flat_tree_test.test | 10 | 0.001117s | 0.001100s | 0.001104s | byte equality observed |
| global_resource_test.test | 10 | 0.001123s | 0.001123s | 0.001120s | byte equality observed |
| hub_api_test.test | 7 | 0.002956s | 0.002646s | 0.002611s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001100s | 0.001097s | 0.001094s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.071634s | 0.077596s | 0.072236s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001200s | 0.001204s | 0.001171s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001174s | 0.001184s | 0.001127s | byte equality observed |
| hub_sort_test.test | 1 | 0.514598s | 0.512221s | 0.490238s | byte equality observed |
| hub_stability_test.test | 10 | 0.001366s | 0.001359s | 0.001406s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001088s | 0.001089s | 0.001107s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001143s | 0.001130s | 0.001145s | byte equality observed |
| is_constructible_test.test | 10 | 0.000532s | 0.000520s | 0.001096s | byte equality observed |
| list_test.test | 1 | 0.021478s | 0.020722s | 0.021230s | byte equality observed |
| map_test.test | 3 | 0.009324s | 0.009216s | 0.009088s | byte equality observed |
| memory_resource_test.test | 10 | 0.001116s | 0.001084s | 0.001118s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001143s | 0.001111s | 0.001127s | byte equality observed |
| nest_api_test.test | 9 | 0.001894s | 0.001904s | 0.001945s | byte equality observed |
| nest_test.test | 10 | 0.001159s | 0.001129s | 0.001161s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001667s | 0.001634s | 0.001659s | byte equality observed |
| node_allocator_test.test | 3 | 0.008686s | 0.008542s | 0.008608s | byte equality observed |
| node_handle_test.test | 10 | 0.001128s | 0.001134s | 0.001146s | byte equality observed |
| null_iterators_test.test | 10 | 0.001113s | 0.001086s | 0.001096s | byte equality observed |
| pair_test.test | 10 | 0.001104s | 0.001075s | 0.001095s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001088s | 0.001062s | 0.001075s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001084s | 0.001067s | 0.001114s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001082s | 0.001066s | 0.001095s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001083s | 0.001074s | 0.001102s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001086s | 0.001112s | 0.001125s | byte equality observed |
| pmr_list_test.test | 10 | 0.001091s | 0.001087s | 0.001083s | byte equality observed |
| pmr_map_test.test | 10 | 0.001085s | 0.001114s | 0.001105s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001085s | 0.001119s | 0.001129s | byte equality observed |
| pmr_set_test.test | 10 | 0.001077s | 0.001091s | 0.001160s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001077s | 0.001084s | 0.001144s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001088s | 0.001093s | 0.001168s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001096s | 0.001117s | 0.001212s | byte equality observed |
| pmr_string_test.test | 10 | 0.000539s | 0.000545s | 0.001199s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000543s | 0.000549s | 0.001149s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001158s | 0.001148s | 0.001238s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001113s | 0.001116s | 0.001177s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001184s | 0.001155s | 0.001197s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001249s | 0.001183s | 0.001234s | byte equality observed |
| segtor_options_test.test | 10 | 0.001176s | 0.001172s | 0.001157s | byte equality observed |
| segtor_test.test | 1 | 0.523090s | 0.456748s | 0.442156s | byte equality observed |
| set_test.test | 2 | 0.013204s | 0.011695s | 0.013157s | byte equality observed |
| slist_test.test | 1 | 0.020223s | 0.020053s | 0.020206s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001245s | 0.001187s | 0.001217s | byte equality observed |
| small_vector_test.test | 5 | 0.002381s | 0.002152s | 0.004054s | byte equality observed |
| stable_vector_test.test | 1 | 0.028798s | 0.029218s | 0.030392s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001197s | 0.001154s | 0.001210s | byte equality observed |
| static_vector_test.test | 10 | 0.001491s | 0.001423s | 0.001501s | byte equality observed |
| string_options_test.test | 10 | 0.001150s | 0.001156s | 0.001172s | byte equality observed |
| string_test.test | 2 | 0.014450s | 0.015310s | 0.014947s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001119s | 0.001121s | 0.001128s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001183s | 0.001142s | 0.001171s | byte equality observed |
| throw_exception_test.test | 10 | 0.001096s | 0.001067s | 0.001125s | byte equality observed |
| tree_test.test | 10 | 0.001096s | 0.001080s | 0.001094s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001175s | 0.001156s | 0.001168s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001103s | 0.001090s | 0.001104s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000540s | 0.000524s | 0.001095s | byte equality observed |
| vector_options_test.test | 10 | 0.001279s | 0.001253s | 0.001259s | byte equality observed |
| vector_test.test | 4 | 0.003950s | 0.003801s | 0.005485s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
