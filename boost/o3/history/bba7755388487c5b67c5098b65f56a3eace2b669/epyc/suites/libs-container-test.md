# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.346710 | 42.394725 | 40.155444 | 0.007260 | 0.005775 | 0.009933 |
| vector_options_test.test | RUN | 0.457013 | 1.993953 | 1.777535 | 0.002428 | 0.002360 | 0.002399 |
| uses_allocator_test.test | RUN | 0.084978 | 0.169981 | 0.244992 | 0.000901 | 0.000807 | 0.001970 |
| uses_allocator_construction_test.test | RUN | 0.251302 | 0.636971 | 0.863836 | 0.001942 | 0.002048 | 0.001944 |
| unsynchronized_pool_resource_test.test | RUN | 0.323551 | 1.821091 | 1.063004 | 0.002088 | 0.002223 | 0.002130 |
| tree_test.test | RUN | 1.283806 | 6.355093 | 5.721207 | 0.001792 | 0.002110 | 0.001792 |
| throw_exception_test.test | RUN | 0.157769 | 0.397442 | 0.539669 | 0.001988 | 0.001938 | 0.002057 |
| synchronized_pool_resource_test.test | RUN | 0.307093 | 1.893720 | 1.092705 | 0.002144 | 0.002341 | 0.002412 |
| string_view_compat_test.test | RUN | 0.551300 | 3.670455 | 2.110965 | 0.001748 | 0.002414 | 0.002120 |
| string_test.test | RUN | 2.321617 | 13.599566 | 10.903753 | 0.022463 | 0.021121 | 0.022951 |
| string_options_test.test | RUN | 0.413952 | 2.989417 | 1.852206 | 0.002072 | 0.002230 | 0.002178 |
| static_vector_test.test | RUN | 2.140394 | 11.283666 | 10.888586 | 0.002832 | 0.002766 | 0.002938 |
| static_vector_options_test.test | RUN | 0.294334 | 0.796798 | 1.080932 | 0.002068 | 0.002286 | 0.002290 |
| stable_vector_test.test | RUN | 4.855890 | 22.803617 | 20.553525 | 0.036529 | 0.036942 | 0.038854 |
| small_vector_test.test | RUN | 3.317560 | 16.185170 | 14.594150 | 0.004580 | 0.004070 | 0.006805 |
| small_vector_options_test.test | RUN | 0.491693 | 2.001183 | 2.017138 | 0.002260 | 0.002181 | 0.002289 |
| slist_test.test | RUN | 2.953691 | 14.484468 | 13.519540 | 0.033462 | 0.029305 | 0.033398 |
| set_test.test | RUN | 4.340901 | 26.987703 | 23.765230 | 0.020251 | 0.018183 | 0.018576 |
| segtor_test.test | RUN | 6.056475 | 29.563332 | 26.586754 | 0.994965 | 0.929668 | 0.918394 |
| segtor_options_test.test | RUN | 0.342279 | 0.897222 | 1.215052 | 0.002240 | 0.002255 | 0.002116 |
| scoped_allocator_usage_test.test | RUN | 1.068243 | 4.538685 | 4.750195 | 0.001978 | 0.002038 | 0.001946 |
| scoped_allocator_adaptor_test.test | RUN | 0.570974 | 1.322273 | 2.264469 | 0.001931 | 0.002198 | 0.002065 |
| resource_adaptor_test.test | RUN | 0.272764 | 0.796855 | 0.961213 | 0.002050 | 0.002308 | 0.002061 |
| polymorphic_allocator_test.test | RUN | 0.228913 | 0.627380 | 0.833068 | 0.001876 | 0.001850 | 0.002064 |
| pmr_vector_test.test | RUN | 0.124143 | 0.248021 | 0.416127 | 0.000878 | 0.000894 | 0.001943 |
| pmr_string_test.test | RUN | 0.250284 | 0.536908 | 0.859574 | 0.000778 | 0.000858 | 0.002083 |
| pmr_stable_vector_test.test | RUN | 0.269320 | 0.814170 | 1.032692 | 0.001930 | 0.002336 | 0.002002 |
| pmr_small_vector_test.test | RUN | 0.143513 | 0.338253 | 0.555216 | 0.001959 | 0.002071 | 0.002120 |
| pmr_slist_test.test | RUN | 0.209619 | 1.028497 | 0.940699 | 0.002034 | 0.002104 | 0.001779 |
| pmr_set_test.test | RUN | 0.227874 | 0.581994 | 0.780934 | 0.001820 | 0.001822 | 0.001972 |
| pmr_nest_test.test | RUN | 0.188696 | 0.376037 | 0.608431 | 0.001934 | 0.002212 | 0.002073 |
| pmr_map_test.test | RUN | 0.248463 | 0.565992 | 0.920747 | 0.002121 | 0.002036 | 0.002118 |
| pmr_list_test.test | RUN | 0.164211 | 0.371194 | 0.551513 | 0.001900 | 0.002124 | 0.002048 |
| pmr_hub_test.test | RUN | 0.234737 | 0.501135 | 0.695043 | 0.001737 | 0.002030 | 0.001794 |
| pmr_flat_set_test.test | RUN | 0.182193 | 0.404050 | 0.660906 | 0.001770 | 0.001882 | 0.002150 |
| pmr_flat_map_test.test | RUN | 0.207793 | 0.436529 | 0.664000 | 0.001802 | 0.001885 | 0.001904 |
| pmr_devector_test.test | RUN | 0.144074 | 0.391672 | 0.530051 | 0.001757 | 0.001831 | 0.002514 |
| pmr_deque_test.test | RUN | 0.144233 | 0.314923 | 0.485925 | 0.001678 | 0.002152 | 0.001987 |
| pair_test.test | RUN | 0.341081 | 0.778789 | 1.198777 | 0.002442 | 0.002080 | 0.001931 |
| null_iterators_test.test | RUN | 0.559906 | 1.518147 | 1.964097 | 0.001782 | 0.002068 | 0.001987 |
| node_handle_test.test | RUN | 0.245534 | 1.784897 | 0.809462 | 0.002128 | 0.002049 | 0.002070 |
| node_allocator_test.test | RUN | 3.473821 | 17.640861 | 16.425005 | 0.013398 | 0.013347 | 0.014094 |
| new_delete_resource_test.test | RUN | 0.305206 | 1.087191 | 1.060133 | 0.002857 | 0.002806 | 0.002883 |
| nest_test.test | RUN | 0.613086 | 4.900819 | 3.735449 | 0.001984 | 0.002136 | 0.002140 |
| nest_api_test.test | RUN | 1.238136 | 9.476583 | 7.275585 | 0.003073 | 0.003144 | 0.003355 |
| monotonic_buffer_resource_test.test | RUN | 0.298772 | 2.000136 | 1.118454 | 0.001975 | 0.002018 | 0.001874 |
| memory_resource_test.test | RUN | 0.185178 | 0.571529 | 0.671301 | 0.001884 | 0.001920 | 0.002152 |
| map_test.test | RUN | 6.080502 | 30.132521 | 34.156475 | 0.014989 | 0.014908 | 0.013898 |
| list_test.test | RUN | 3.246253 | 15.527114 | 14.254745 | 0.032991 | 0.033396 | 0.034304 |
| is_constructible_test.test | RUN | 0.112585 | 0.210797 | 0.394502 | 0.000894 | 0.000836 | 0.002096 |
| insert_vs_emplace_test.test | RUN | 0.358067 | 1.290049 | 2.149821 | 0.002031 | 0.001968 | 0.002334 |
| hub_uses_allocator_test.test | RUN | 0.373023 | 1.134830 | 1.511767 | 0.002137 | 0.002070 | 0.001958 |
| hub_stability_test.test | RUN | 0.767890 | 5.026230 | 4.895051 | 0.002421 | 0.002422 | 0.002308 |
| hub_sort_test.test | RUN | 0.506602 | 2.326995 | 2.451574 | 0.641206 | 0.636973 | 0.616465 |
| hub_pocxx_test.test | RUN | 0.420617 | 2.704181 | 1.760195 | 0.002028 | 0.002090 | 0.002062 |
| hub_new_extended_alignment_test.test | RUN | 0.271768 | 0.822880 | 1.055391 | 0.002140 | 0.001798 | 0.001727 |
| hub_exception_safety_test.test | RUN | 1.026946 | 6.325902 | 4.704285 | 0.106611 | 0.112070 | 0.110060 |
| hub_empty_sort_test.test | RUN | 0.299766 | 0.757593 | 1.196721 | 0.001891 | 0.002172 | 0.002232 |
| hub_api_test.test | RUN | 3.216094 | 25.711943 | 15.502298 | 0.005070 | 0.004600 | 0.004326 |
| global_resource_test.test | RUN | 0.183653 | 0.536204 | 0.670272 | 0.002245 | 0.002240 | 0.002208 |
| flat_tree_test.test | RUN | 5.611108 | 38.034653 | 27.841853 | 0.002028 | 0.002001 | 0.001896 |
| flat_set_test.test | RUN | 6.805899 | 49.161729 | 36.020816 | 0.010758 | 0.009808 | 0.011778 |
| flat_set_adaptor_test.test | RUN | 5.288376 | 43.408296 | 28.161077 | 0.010986 | 0.010192 | 0.010903 |
| flat_map_test.test | RUN | 10.897747 | 71.459884 | 59.744401 | 0.011766 | 0.011464 | 0.011056 |
| flat_map_adaptor_test.test | RUN | 7.281144 | 52.701124 | 42.517080 | 0.010893 | 0.010876 | 0.010240 |
| explicit_inst_vector_test.test | RUN | 1.127253 | 7.321006 | 6.415571 | 0.001962 | 0.002062 | 0.002090 |
| explicit_inst_string_test.test | RUN | 1.524916 | 12.817376 | 8.666576 | 0.001928 | 0.002168 | 0.001965 |
| explicit_inst_static_vector_test.test | RUN | 0.161324 | 0.487693 | 0.684797 | 0.001843 | 0.001976 | 0.001950 |
| explicit_inst_stable_vector_test.test | RUN | 0.924642 | 4.668345 | 3.966000 | 0.001984 | 0.002010 | 0.001776 |
| explicit_inst_small_vector_test.test | RUN | 0.760703 | 4.164034 | 3.911469 | 0.001737 | 0.002026 | 0.002140 |
| explicit_inst_slist_test.test | RUN | 0.599753 | 3.761022 | 2.949413 | 0.001941 | 0.001990 | 0.002075 |
| explicit_inst_set_test.test | RUN | 0.817314 | 4.476365 | 3.714059 | 0.001982 | 0.002086 | 0.002106 |
| explicit_inst_map_test.test | RUN | 0.891755 | 4.655324 | 3.926750 | 0.002032 | 0.002078 | 0.002045 |
| explicit_inst_list_test.test | RUN | 0.216544 | 1.081008 | 0.992805 | 0.001952 | 0.002020 | 0.002128 |
| explicit_inst_flat_set_test.test | RUN | 4.560481 | 32.559296 | 21.586220 | 0.002151 | 0.002246 | 0.001810 |
| explicit_inst_flat_map_test.test | RUN | 5.141746 | 34.525386 | 24.044137 | 0.001819 | 0.002056 | 0.002124 |
| explicit_inst_devector_test.test | RUN | 0.655491 | 4.230250 | 3.105420 | 0.002066 | 0.001842 | 0.001926 |
| explicit_inst_deque_test.test | RUN | 0.660315 | 4.476019 | 3.327415 | 0.002000 | 0.002035 | 0.002052 |
| devector_test.test | RUN | 9.132363 | 53.344170 | 37.750470 | 0.004018 | 0.004033 | 0.005203 |
| devector_options_test.test | RUN | 0.422768 | 2.501463 | 2.034126 | 0.002433 | 0.002256 | 0.002482 |
| deque_test.test | RUN | 6.203462 | 27.276866 | 28.212906 | 0.426434 | 0.427098 | 0.536152 |
| deque_options_test.test | RUN | 0.325433 | 0.936167 | 1.286298 | 0.002052 | 0.002048 | 0.002031 |
| copy_move_algo_test.test | RUN | 0.296357 | 1.174033 | 1.208684 | 0.002052 | 0.002020 | 0.002316 |
| common_iterator_test.test | RUN | 0.024294 | 0.063453 | 0.068737 | 0.000853 | 0.000906 | 0.002002 |
| boost_iterator_comp_test.test | RUN | 0.471990 | 1.397159 | 1.879242 | 0.001659 | 0.002138 | 0.001731 |
| allocator_traits_test.test | RUN | 0.282092 | 0.629278 | 0.973187 | 0.001835 | 0.002154 | 0.002073 |
| alloc_full_test.test | RUN | 0.288506 | 1.255102 | 1.254239 | 0.006096 | 0.006012 | 0.006250 |
| alloc_basic_test.test | RUN | 0.247906 | 0.927449 | 0.955795 | 0.001788 | 0.002350 | 0.002178 |
| adaptive_pool_test.test | RUN | 2.296359 | 17.179903 | 16.296783 | 0.012586 | 0.011376 | 0.019558 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.967× | 0.962×, 0.972× | 0.988× |
| clang | 1.019× | 1.021×, 1.017× | 0.987× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013243s | 0.011885s | 0.013837s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001269s | 0.001248s | 0.001276s | byte equality observed |
| alloc_full_test.test | 6 | 0.003879s | 0.003762s | 0.003957s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001163s | 0.001153s | 0.001188s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001240s | 0.001241s | 0.001219s | byte equality observed |
| common_iterator_test.test | 10 | 0.000579s | 0.000584s | 0.001204s | byte equality observed |
| copy_move_algo_test.test | 8 | 0.001429s | 0.001358s | 0.001389s | byte equality observed |
| deque_options_test.test | 10 | 0.001271s | 0.001261s | 0.001210s | byte equality observed |
| deque_test.test | 1 | 0.486519s | 0.472122s | 0.586324s | byte equality observed |
| devector_options_test.test | 10 | 0.001393s | 0.001289s | 0.001270s | byte equality observed |
| devector_test.test | 4 | 0.003696s | 0.003552s | 0.004948s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001105s | 0.001113s | 0.001147s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001087s | 0.001103s | 0.001115s | byte equality observed |
| explicit_inst_flat_map_test.test | 5 | 0.001102s | 0.001118s | 0.001122s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001093s | 0.001112s | 0.001129s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001077s | 0.001105s | 0.001101s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001096s | 0.001111s | 0.001123s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001108s | 0.001110s | 0.001112s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001109s | 0.001121s | 0.001112s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001112s | 0.001147s | 0.001102s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001105s | 0.001137s | 0.001121s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001093s | 0.001113s | 0.001125s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001123s | 0.001121s | 0.001115s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001120s | 0.001131s | 0.001116s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006990s | 0.006749s | 0.007003s | byte equality observed |
| flat_map_test.test | 3 | 0.007527s | 0.007336s | 0.007292s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007187s | 0.006438s | 0.007254s | byte equality observed |
| flat_set_test.test | 3 | 0.006994s | 0.006251s | 0.007134s | byte equality observed |
| flat_tree_test.test | 10 | 0.001150s | 0.001146s | 0.001159s | byte equality observed |
| global_resource_test.test | 10 | 0.001156s | 0.001153s | 0.001154s | byte equality observed |
| hub_api_test.test | 6 | 0.003047s | 0.002714s | 0.002663s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001131s | 0.001144s | 0.001115s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.076881s | 0.082002s | 0.076635s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001212s | 0.001244s | 0.001167s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001229s | 0.001218s | 0.001141s | byte equality observed |
| hub_sort_test.test | 1 | 0.528056s | 0.519951s | 0.501819s | byte equality observed |
| hub_stability_test.test | 10 | 0.001389s | 0.001393s | 0.001492s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001116s | 0.001130s | 0.001160s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001170s | 0.001133s | 0.001200s | byte equality observed |
| is_constructible_test.test | 10 | 0.000547s | 0.000522s | 0.001127s | byte equality observed |
| list_test.test | 1 | 0.021378s | 0.020966s | 0.021574s | byte equality observed |
| map_test.test | 3 | 0.009424s | 0.009396s | 0.009694s | byte equality observed |
| memory_resource_test.test | 10 | 0.001153s | 0.001118s | 0.001209s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001156s | 0.001119s | 0.001166s | byte equality observed |
| nest_api_test.test | 9 | 0.001931s | 0.001914s | 0.002014s | byte equality observed |
| nest_test.test | 10 | 0.001202s | 0.001147s | 0.001172s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001727s | 0.001718s | 0.001734s | byte equality observed |
| node_allocator_test.test | 3 | 0.009143s | 0.008705s | 0.008905s | byte equality observed |
| node_handle_test.test | 10 | 0.001216s | 0.001137s | 0.001209s | byte equality observed |
| null_iterators_test.test | 10 | 0.001158s | 0.001117s | 0.001141s | byte equality observed |
| pair_test.test | 10 | 0.001154s | 0.001144s | 0.001131s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001153s | 0.001122s | 0.001111s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001146s | 0.001121s | 0.001129s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001160s | 0.001097s | 0.001153s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001149s | 0.001125s | 0.001154s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001121s | 0.001120s | 0.001133s | byte equality observed |
| pmr_list_test.test | 10 | 0.001122s | 0.001122s | 0.001143s | byte equality observed |
| pmr_map_test.test | 10 | 0.001119s | 0.001120s | 0.001152s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001128s | 0.001125s | 0.001124s | byte equality observed |
| pmr_set_test.test | 10 | 0.001132s | 0.001134s | 0.001169s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001128s | 0.001117s | 0.001218s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001149s | 0.001119s | 0.001203s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001139s | 0.001133s | 0.001191s | byte equality observed |
| pmr_string_test.test | 10 | 0.000558s | 0.000563s | 0.001228s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000563s | 0.000556s | 0.001229s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001242s | 0.001170s | 0.001189s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001215s | 0.001147s | 0.001295s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001245s | 0.001207s | 0.001226s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001297s | 0.001215s | 0.001257s | byte equality observed |
| segtor_options_test.test | 10 | 0.001265s | 0.001173s | 0.001242s | byte equality observed |
| segtor_test.test | 1 | 0.497691s | 0.465160s | 0.438018s | byte equality observed |
| set_test.test | 2 | 0.013306s | 0.011730s | 0.013276s | byte equality observed |
| slist_test.test | 1 | 0.020329s | 0.020137s | 0.020575s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001313s | 0.001210s | 0.001322s | byte equality observed |
| small_vector_test.test | 5 | 0.002471s | 0.002178s | 0.004171s | byte equality observed |
| stable_vector_test.test | 1 | 0.029357s | 0.029500s | 0.030983s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001283s | 0.001168s | 0.001324s | byte equality observed |
| static_vector_test.test | 10 | 0.001535s | 0.001424s | 0.001570s | byte equality observed |
| string_options_test.test | 10 | 0.001184s | 0.001151s | 0.001191s | byte equality observed |
| string_test.test | 2 | 0.014652s | 0.015315s | 0.015085s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001189s | 0.001137s | 0.001220s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001216s | 0.001169s | 0.001217s | byte equality observed |
| throw_exception_test.test | 10 | 0.001115s | 0.001091s | 0.001147s | byte equality observed |
| tree_test.test | 10 | 0.001124s | 0.001099s | 0.001146s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001205s | 0.001164s | 0.001206s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001122s | 0.001078s | 0.001128s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000555s | 0.000526s | 0.001109s | byte equality observed |
| vector_options_test.test | 10 | 0.001301s | 0.001255s | 0.001310s | byte equality observed |
| vector_test.test | 4 | 0.003962s | 0.003809s | 0.005594s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
