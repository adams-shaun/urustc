# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.380380 | 42.358952 | 38.232223 | 0.007389 | 0.006512 | 0.009082 |
| vector_options_test.test | RUN | 0.438032 | 1.972636 | 1.769401 | 0.002275 | 0.002127 | 0.002382 |
| uses_allocator_test.test | RUN | 0.079534 | 0.168217 | 0.249115 | 0.000886 | 0.000863 | 0.001962 |
| uses_allocator_construction_test.test | RUN | 0.242323 | 0.632526 | 0.838738 | 0.001810 | 0.001897 | 0.001984 |
| unsynchronized_pool_resource_test.test | RUN | 0.301997 | 1.806597 | 1.151083 | 0.001886 | 0.002167 | 0.002220 |
| tree_test.test | RUN | 1.216008 | 6.286860 | 5.790413 | 0.001843 | 0.001954 | 0.002035 |
| throw_exception_test.test | RUN | 0.187494 | 0.394567 | 0.621252 | 0.001815 | 0.001918 | 0.001676 |
| synchronized_pool_resource_test.test | RUN | 0.314924 | 1.842233 | 1.125992 | 0.001867 | 0.002298 | 0.002191 |
| string_view_compat_test.test | RUN | 0.521629 | 3.703697 | 2.217912 | 0.002091 | 0.002092 | 0.002095 |
| string_test.test | RUN | 2.294147 | 13.416863 | 10.865494 | 0.022540 | 0.021481 | 0.022971 |
| string_options_test.test | RUN | 0.427281 | 3.019097 | 1.645792 | 0.002116 | 0.002220 | 0.002214 |
| static_vector_test.test | RUN | 2.165384 | 11.265562 | 10.463692 | 0.002804 | 0.002629 | 0.002714 |
| static_vector_options_test.test | RUN | 0.307419 | 0.811231 | 1.071970 | 0.002221 | 0.002200 | 0.002090 |
| stable_vector_test.test | RUN | 4.808210 | 22.899542 | 19.967234 | 0.036307 | 0.036808 | 0.038861 |
| small_vector_test.test | RUN | 3.415719 | 16.160580 | 14.562112 | 0.004542 | 0.003962 | 0.007142 |
| small_vector_options_test.test | RUN | 0.497959 | 2.026477 | 2.018614 | 0.002188 | 0.002230 | 0.002201 |
| slist_test.test | RUN | 2.949585 | 14.357319 | 12.695724 | 0.034156 | 0.033893 | 0.033985 |
| set_test.test | RUN | 4.268143 | 27.161703 | 23.492669 | 0.020432 | 0.017974 | 0.019794 |
| segtor_test.test | RUN | 6.061438 | 29.484434 | 25.988188 | 1.006690 | 0.909037 | 0.901857 |
| segtor_options_test.test | RUN | 0.368517 | 0.861581 | 1.342533 | 0.001989 | 0.001855 | 0.001796 |
| scoped_allocator_usage_test.test | RUN | 1.047884 | 4.648695 | 4.543037 | 0.001917 | 0.001950 | 0.001833 |
| scoped_allocator_adaptor_test.test | RUN | 0.570469 | 1.354077 | 2.201082 | 0.001912 | 0.002064 | 0.001726 |
| resource_adaptor_test.test | RUN | 0.277406 | 0.783349 | 1.007499 | 0.002232 | 0.002021 | 0.001969 |
| polymorphic_allocator_test.test | RUN | 0.223049 | 0.637194 | 0.851814 | 0.001878 | 0.002018 | 0.001855 |
| pmr_vector_test.test | RUN | 0.130781 | 0.255685 | 0.428186 | 0.000785 | 0.000959 | 0.001954 |
| pmr_string_test.test | RUN | 0.257554 | 0.540959 | 0.804863 | 0.000851 | 0.000869 | 0.002122 |
| pmr_stable_vector_test.test | RUN | 0.264189 | 0.806191 | 1.063913 | 0.001809 | 0.001887 | 0.001637 |
| pmr_small_vector_test.test | RUN | 0.146993 | 0.337457 | 0.552380 | 0.001872 | 0.002226 | 0.001722 |
| pmr_slist_test.test | RUN | 0.214591 | 1.039056 | 1.053391 | 0.001956 | 0.001882 | 0.002024 |
| pmr_set_test.test | RUN | 0.232172 | 0.517187 | 0.868051 | 0.002096 | 0.002098 | 0.001484 |
| pmr_nest_test.test | RUN | 0.187480 | 0.404527 | 0.621888 | 0.001650 | 0.001935 | 0.001920 |
| pmr_map_test.test | RUN | 0.247805 | 0.584673 | 0.755949 | 0.002013 | 0.001972 | 0.001798 |
| pmr_list_test.test | RUN | 0.169333 | 0.372623 | 0.517054 | 0.001894 | 0.001690 | 0.001956 |
| pmr_hub_test.test | RUN | 0.231356 | 0.485678 | 0.759933 | 0.001909 | 0.001904 | 0.001972 |
| pmr_flat_set_test.test | RUN | 0.180799 | 0.371860 | 0.639021 | 0.002000 | 0.001917 | 0.001882 |
| pmr_flat_map_test.test | RUN | 0.212783 | 0.459104 | 0.740079 | 0.001851 | 0.002331 | 0.001922 |
| pmr_devector_test.test | RUN | 0.138300 | 0.386116 | 0.481042 | 0.001456 | 0.001868 | 0.001802 |
| pmr_deque_test.test | RUN | 0.142462 | 0.338204 | 0.566354 | 0.002036 | 0.001879 | 0.002052 |
| pair_test.test | RUN | 0.374233 | 0.745974 | 1.079804 | 0.001910 | 0.002070 | 0.001756 |
| null_iterators_test.test | RUN | 0.556921 | 1.518005 | 1.986083 | 0.002122 | 0.001880 | 0.001867 |
| node_handle_test.test | RUN | 0.233390 | 1.817207 | 0.724760 | 0.001781 | 0.002044 | 0.002003 |
| node_allocator_test.test | RUN | 3.357115 | 17.932356 | 15.983919 | 0.013552 | 0.012770 | 0.013909 |
| new_delete_resource_test.test | RUN | 0.310685 | 1.090303 | 1.068689 | 0.003015 | 0.002766 | 0.002906 |
| nest_test.test | RUN | 0.722496 | 4.821298 | 3.456927 | 0.001863 | 0.002168 | 0.001856 |
| nest_api_test.test | RUN | 1.238633 | 9.487199 | 6.868171 | 0.003162 | 0.003066 | 0.003087 |
| monotonic_buffer_resource_test.test | RUN | 0.303219 | 1.950566 | 0.845539 | 0.002068 | 0.001770 | 0.001911 |
| memory_resource_test.test | RUN | 0.188821 | 0.500763 | 0.661852 | 0.001926 | 0.001814 | 0.002086 |
| map_test.test | RUN | 6.031486 | 30.095908 | 34.360357 | 0.014518 | 0.014799 | 0.014037 |
| list_test.test | RUN | 3.174009 | 15.585113 | 14.398175 | 0.032664 | 0.033631 | 0.035324 |
| is_constructible_test.test | RUN | 0.124262 | 0.206018 | 0.393209 | 0.000952 | 0.000877 | 0.002062 |
| insert_vs_emplace_test.test | RUN | 0.388514 | 1.315776 | 1.944692 | 0.002128 | 0.001856 | 0.002012 |
| hub_uses_allocator_test.test | RUN | 0.390415 | 1.119757 | 1.472127 | 0.002030 | 0.002238 | 0.001895 |
| hub_stability_test.test | RUN | 0.747247 | 5.073627 | 4.837075 | 0.001979 | 0.002376 | 0.002447 |
| hub_sort_test.test | RUN | 0.490336 | 2.357947 | 2.270923 | 0.642953 | 0.636170 | 0.617397 |
| hub_pocxx_test.test | RUN | 0.468625 | 2.756809 | 1.790254 | 0.002094 | 0.002256 | 0.002116 |
| hub_new_extended_alignment_test.test | RUN | 0.264065 | 0.833638 | 0.959019 | 0.001954 | 0.002062 | 0.001798 |
| hub_exception_safety_test.test | RUN | 1.067939 | 6.452633 | 4.978730 | 0.109891 | 0.118836 | 0.108593 |
| hub_empty_sort_test.test | RUN | 0.324253 | 0.799168 | 1.138809 | 0.001945 | 0.002080 | 0.001936 |
| hub_api_test.test | RUN | 3.116328 | 25.695418 | 15.074529 | 0.004751 | 0.004437 | 0.004050 |
| global_resource_test.test | RUN | 0.174335 | 0.531133 | 0.585769 | 0.001816 | 0.002082 | 0.001952 |
| flat_tree_test.test | RUN | 5.577596 | 38.477450 | 27.569269 | 0.002096 | 0.001904 | 0.001924 |
| flat_set_test.test | RUN | 6.834338 | 48.555588 | 35.751545 | 0.010595 | 0.009674 | 0.010083 |
| flat_set_adaptor_test.test | RUN | 5.333674 | 43.936456 | 28.698165 | 0.010917 | 0.010270 | 0.010564 |
| flat_map_test.test | RUN | 10.856526 | 72.548593 | 59.701213 | 0.011648 | 0.011181 | 0.011212 |
| flat_map_adaptor_test.test | RUN | 7.297546 | 53.335304 | 42.399474 | 0.010590 | 0.010740 | 0.010154 |
| explicit_inst_vector_test.test | RUN | 1.120428 | 7.400707 | 6.363319 | 0.001881 | 0.002140 | 0.001954 |
| explicit_inst_string_test.test | RUN | 1.562793 | 12.697323 | 8.574385 | 0.002026 | 0.002064 | 0.001920 |
| explicit_inst_static_vector_test.test | RUN | 0.152135 | 0.485973 | 0.667090 | 0.001954 | 0.002034 | 0.001855 |
| explicit_inst_stable_vector_test.test | RUN | 0.903023 | 4.614520 | 4.080419 | 0.001947 | 0.002064 | 0.001767 |
| explicit_inst_small_vector_test.test | RUN | 0.795201 | 4.139240 | 3.823957 | 0.001844 | 0.002050 | 0.002098 |
| explicit_inst_slist_test.test | RUN | 0.601788 | 3.822796 | 2.998616 | 0.001936 | 0.002038 | 0.001922 |
| explicit_inst_set_test.test | RUN | 0.824517 | 4.443452 | 3.615228 | 0.001907 | 0.002078 | 0.002038 |
| explicit_inst_map_test.test | RUN | 0.894989 | 4.588664 | 3.872510 | 0.001890 | 0.001928 | 0.001731 |
| explicit_inst_list_test.test | RUN | 0.214742 | 1.036075 | 1.065095 | 0.001840 | 0.002060 | 0.001940 |
| explicit_inst_flat_set_test.test | RUN | 4.554810 | 32.590102 | 21.894829 | 0.002026 | 0.001886 | 0.001935 |
| explicit_inst_flat_map_test.test | RUN | 5.133057 | 34.242848 | 24.308479 | 0.001941 | 0.002051 | 0.002112 |
| explicit_inst_devector_test.test | RUN | 0.664088 | 4.206896 | 3.085964 | 0.001926 | 0.002003 | 0.001926 |
| explicit_inst_deque_test.test | RUN | 0.666879 | 4.486562 | 3.310511 | 0.001964 | 0.001776 | 0.001902 |
| devector_test.test | RUN | 8.952063 | 49.007707 | 41.360153 | 0.004327 | 0.004201 | 0.005081 |
| devector_options_test.test | RUN | 0.431425 | 2.531434 | 2.028183 | 0.002379 | 0.002294 | 0.002487 |
| deque_test.test | RUN | 5.801404 | 33.485020 | 26.046506 | 0.422331 | 0.453262 | 0.539812 |
| deque_options_test.test | RUN | 0.350037 | 0.973511 | 1.290686 | 0.002047 | 0.002197 | 0.002144 |
| copy_move_algo_test.test | RUN | 0.323185 | 1.132125 | 1.198613 | 0.002353 | 0.002344 | 0.002302 |
| common_iterator_test.test | RUN | 0.025444 | 0.062073 | 0.061603 | 0.000751 | 0.000927 | 0.001950 |
| boost_iterator_comp_test.test | RUN | 0.463575 | 1.379205 | 1.863540 | 0.001972 | 0.002003 | 0.001962 |
| allocator_traits_test.test | RUN | 0.282090 | 0.600170 | 0.977808 | 0.001799 | 0.002028 | 0.002124 |
| alloc_full_test.test | RUN | 0.289932 | 1.273336 | 1.269589 | 0.006064 | 0.006180 | 0.006384 |
| alloc_basic_test.test | RUN | 0.248358 | 0.917509 | 0.948019 | 0.002042 | 0.002266 | 0.002224 |
| adaptive_pool_test.test | RUN | 3.268484 | 18.880733 | 10.199441 | 0.012718 | 0.017132 | 0.012514 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.959× | 0.952×, 0.966× | 1.013× |
| clang | 1.027× | 1.017×, 1.037× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013363s | 0.011800s | 0.013570s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001211s | 0.001248s | 0.001218s | byte equality observed |
| alloc_full_test.test | 6 | 0.003805s | 0.003749s | 0.003865s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001150s | 0.001179s | 0.001154s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001207s | 0.001218s | 0.001155s | byte equality observed |
| common_iterator_test.test | 10 | 0.000576s | 0.000561s | 0.001206s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001396s | 0.001358s | 0.001336s | byte equality observed |
| deque_options_test.test | 10 | 0.001267s | 0.001288s | 0.001273s | byte equality observed |
| deque_test.test | 1 | 0.471214s | 0.466491s | 0.576480s | byte equality observed |
| devector_options_test.test | 10 | 0.001386s | 0.001286s | 0.001269s | byte equality observed |
| devector_test.test | 4 | 0.003662s | 0.003601s | 0.004936s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001118s | 0.001136s | 0.001110s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001102s | 0.001119s | 0.001102s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001122s | 0.001118s | 0.001116s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001111s | 0.001122s | 0.001106s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001093s | 0.001106s | 0.001095s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001120s | 0.001121s | 0.001128s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001121s | 0.001121s | 0.001107s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001108s | 0.001113s | 0.001111s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001118s | 0.001121s | 0.001116s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001121s | 0.001120s | 0.001125s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001109s | 0.001105s | 0.001091s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001115s | 0.001115s | 0.001107s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001110s | 0.001115s | 0.001117s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006979s | 0.006807s | 0.006836s | byte equality observed |
| flat_map_test.test | 3 | 0.007528s | 0.007328s | 0.007071s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007227s | 0.006576s | 0.007037s | byte equality observed |
| flat_set_test.test | 3 | 0.006981s | 0.006286s | 0.006920s | byte equality observed |
| flat_tree_test.test | 10 | 0.001126s | 0.001149s | 0.001127s | byte equality observed |
| global_resource_test.test | 10 | 0.001143s | 0.001166s | 0.001139s | byte equality observed |
| hub_api_test.test | 6 | 0.002996s | 0.002712s | 0.002659s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001150s | 0.001118s | 0.001115s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.076352s | 0.082520s | 0.076584s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001242s | 0.001257s | 0.001185s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001222s | 0.001212s | 0.001141s | byte equality observed |
| hub_sort_test.test | 1 | 0.520792s | 0.513111s | 0.500524s | byte equality observed |
| hub_stability_test.test | 10 | 0.001382s | 0.001392s | 0.001419s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001120s | 0.001131s | 0.001099s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001165s | 0.001171s | 0.001130s | byte equality observed |
| is_constructible_test.test | 10 | 0.000542s | 0.000560s | 0.001084s | byte equality observed |
| list_test.test | 1 | 0.021350s | 0.021019s | 0.021450s | byte equality observed |
| map_test.test | 2 | 0.009630s | 0.009688s | 0.009492s | byte equality observed |
| memory_resource_test.test | 10 | 0.001154s | 0.001143s | 0.001196s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001149s | 0.001154s | 0.001139s | byte equality observed |
| nest_api_test.test | 9 | 0.001912s | 0.001957s | 0.001992s | byte equality observed |
| nest_test.test | 10 | 0.001178s | 0.001183s | 0.001132s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001696s | 0.001723s | 0.001678s | byte equality observed |
| node_allocator_test.test | 3 | 0.009057s | 0.008769s | 0.008621s | byte equality observed |
| node_handle_test.test | 10 | 0.001154s | 0.001181s | 0.001127s | byte equality observed |
| null_iterators_test.test | 10 | 0.001133s | 0.001109s | 0.001135s | byte equality observed |
| pair_test.test | 10 | 0.001150s | 0.001141s | 0.001102s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001115s | 0.001113s | 0.001099s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001117s | 0.001113s | 0.001084s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001095s | 0.001097s | 0.001107s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001120s | 0.001117s | 0.001116s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001126s | 0.001123s | 0.001113s | byte equality observed |
| pmr_list_test.test | 10 | 0.001107s | 0.001112s | 0.001119s | byte equality observed |
| pmr_map_test.test | 10 | 0.001120s | 0.001118s | 0.001127s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001114s | 0.001110s | 0.001118s | byte equality observed |
| pmr_set_test.test | 10 | 0.001109s | 0.001124s | 0.001096s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001102s | 0.001112s | 0.001229s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001124s | 0.001110s | 0.001138s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001127s | 0.001108s | 0.001232s | byte equality observed |
| pmr_string_test.test | 10 | 0.000561s | 0.000566s | 0.001189s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000558s | 0.000564s | 0.001218s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001158s | 0.001187s | 0.001210s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001167s | 0.001232s | 0.001244s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001216s | 0.001231s | 0.001277s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001203s | 0.001239s | 0.001210s | byte equality observed |
| segtor_options_test.test | 10 | 0.001188s | 0.001202s | 0.001216s | byte equality observed |
| segtor_test.test | 1 | 0.487997s | 0.436422s | 0.446008s | byte equality observed |
| set_test.test | 2 | 0.013264s | 0.011851s | 0.013335s | byte equality observed |
| slist_test.test | 1 | 0.020446s | 0.020405s | 0.020533s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001253s | 0.001239s | 0.001268s | byte equality observed |
| small_vector_test.test | 5 | 0.002417s | 0.002295s | 0.004087s | byte equality observed |
| stable_vector_test.test | 1 | 0.029165s | 0.029585s | 0.030714s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001214s | 0.001187s | 0.001210s | byte equality observed |
| static_vector_test.test | 10 | 0.001505s | 0.001476s | 0.001522s | byte equality observed |
| string_options_test.test | 10 | 0.001152s | 0.001183s | 0.001163s | byte equality observed |
| string_test.test | 2 | 0.014582s | 0.015442s | 0.014961s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001141s | 0.001144s | 0.001125s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001174s | 0.001183s | 0.001195s | byte equality observed |
| throw_exception_test.test | 10 | 0.001095s | 0.001117s | 0.001100s | byte equality observed |
| tree_test.test | 10 | 0.001110s | 0.001121s | 0.001105s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001185s | 0.001185s | 0.001164s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001085s | 0.001117s | 0.001099s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000540s | 0.000552s | 0.001073s | byte equality observed |
| vector_options_test.test | 10 | 0.001308s | 0.001308s | 0.001267s | byte equality observed |
| vector_test.test | 4 | 0.003963s | 0.003929s | 0.005614s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
