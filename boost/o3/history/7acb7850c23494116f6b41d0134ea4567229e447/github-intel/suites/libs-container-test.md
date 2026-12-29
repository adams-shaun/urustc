# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.713829 | 29.960670 | 24.200662 | 0.004462 | 0.004734 | 0.005882 |
| vector_options_test.test | RUN | 0.275122 | 1.237675 | 0.970655 | 0.001430 | 0.001452 | 0.001614 |
| uses_allocator_test.test | RUN | 0.045075 | 0.098112 | 0.125515 | 0.000443 | 0.000504 | 0.001317 |
| uses_allocator_construction_test.test | RUN | 0.134522 | 0.377395 | 0.444366 | 0.001307 | 0.001290 | 0.001194 |
| unsynchronized_pool_resource_test.test | RUN | 0.181912 | 1.174774 | 0.575014 | 0.001177 | 0.001376 | 0.001229 |
| tree_test.test | RUN | 0.802941 | 4.420216 | 3.392343 | 0.001438 | 0.001282 | 0.001182 |
| throw_exception_test.test | RUN | 0.096771 | 0.237703 | 0.293060 | 0.001266 | 0.001238 | 0.001160 |
| synchronized_pool_resource_test.test | RUN | 0.183108 | 1.199306 | 0.571578 | 0.001162 | 0.001448 | 0.001277 |
| string_view_compat_test.test | RUN | 0.320409 | 2.361115 | 1.111859 | 0.001189 | 0.001272 | 0.001301 |
| string_test.test | RUN | 1.521979 | 9.273258 | 6.104384 | 0.013342 | 0.012620 | 0.013986 |
| string_options_test.test | RUN | 0.260187 | 1.913953 | 0.990356 | 0.001428 | 0.001299 | 0.001380 |
| static_vector_test.test | RUN | 1.484111 | 7.779975 | 6.642415 | 0.001774 | 0.001746 | 0.001897 |
| static_vector_options_test.test | RUN | 0.177728 | 0.476770 | 0.536525 | 0.001600 | 0.001308 | 0.001406 |
| stable_vector_test.test | RUN | 3.468011 | 16.256588 | 13.039839 | 0.030858 | 0.030025 | 0.032553 |
| small_vector_test.test | RUN | 2.310749 | 11.314286 | 8.866743 | 0.002804 | 0.002598 | 0.004162 |
| small_vector_options_test.test | RUN | 0.311640 | 1.317927 | 1.155680 | 0.001446 | 0.001525 | 0.001339 |
| slist_test.test | RUN | 2.000201 | 10.294034 | 7.892439 | 0.023101 | 0.022642 | 0.021792 |
| set_test.test | RUN | 2.988890 | 19.039221 | 14.116959 | 0.014065 | 0.012846 | 0.013309 |
| segtor_test.test | RUN | 4.155110 | 20.667495 | 16.107926 | 0.450444 | 0.482502 | 0.453086 |
| segtor_options_test.test | RUN | 0.209165 | 0.595937 | 0.704111 | 0.001484 | 0.001142 | 0.001363 |
| scoped_allocator_usage_test.test | RUN | 0.715570 | 3.087361 | 2.618286 | 0.001343 | 0.001377 | 0.001390 |
| scoped_allocator_adaptor_test.test | RUN | 0.348308 | 0.857626 | 1.152330 | 0.001251 | 0.001348 | 0.001208 |
| resource_adaptor_test.test | RUN | 0.168346 | 0.508083 | 0.497919 | 0.001354 | 0.001390 | 0.001194 |
| polymorphic_allocator_test.test | RUN | 0.137840 | 0.395132 | 0.409569 | 0.001348 | 0.001440 | 0.001200 |
| pmr_vector_test.test | RUN | 0.076482 | 0.152430 | 0.222391 | 0.000458 | 0.000518 | 0.001203 |
| pmr_string_test.test | RUN | 0.148520 | 0.315746 | 0.416778 | 0.000499 | 0.000464 | 0.001372 |
| pmr_stable_vector_test.test | RUN | 0.183782 | 0.517239 | 0.582187 | 0.001401 | 0.001202 | 0.001172 |
| pmr_small_vector_test.test | RUN | 0.098581 | 0.202487 | 0.276011 | 0.001315 | 0.001257 | 0.000993 |
| pmr_slist_test.test | RUN | 0.138804 | 0.687226 | 0.558551 | 0.001046 | 0.001336 | 0.001066 |
| pmr_set_test.test | RUN | 0.145477 | 0.344987 | 0.430059 | 0.001361 | 0.001147 | 0.001252 |
| pmr_nest_test.test | RUN | 0.111582 | 0.238446 | 0.305369 | 0.001191 | 0.001273 | 0.001300 |
| pmr_map_test.test | RUN | 0.152314 | 0.351668 | 0.451957 | 0.001432 | 0.001200 | 0.001052 |
| pmr_list_test.test | RUN | 0.097883 | 0.220501 | 0.274969 | 0.001337 | 0.001551 | 0.001148 |
| pmr_hub_test.test | RUN | 0.141969 | 0.300674 | 0.372274 | 0.001220 | 0.001202 | 0.001333 |
| pmr_flat_set_test.test | RUN | 0.112588 | 0.241551 | 0.297700 | 0.001241 | 0.001253 | 0.001168 |
| pmr_flat_map_test.test | RUN | 0.127527 | 0.273367 | 0.382207 | 0.001217 | 0.001391 | 0.001227 |
| pmr_devector_test.test | RUN | 0.084874 | 0.241365 | 0.257422 | 0.001263 | 0.001261 | 0.001177 |
| pmr_deque_test.test | RUN | 0.084124 | 0.204722 | 0.291555 | 0.001445 | 0.001360 | 0.001120 |
| pair_test.test | RUN | 0.209041 | 0.476875 | 0.573649 | 0.001465 | 0.001362 | 0.001279 |
| null_iterators_test.test | RUN | 0.323089 | 0.929520 | 1.006348 | 0.001222 | 0.001352 | 0.001240 |
| node_handle_test.test | RUN | 0.141988 | 1.181134 | 0.410501 | 0.001278 | 0.001512 | 0.001352 |
| node_allocator_test.test | RUN | 2.328750 | 12.776063 | 9.538771 | 0.009257 | 0.009317 | 0.009201 |
| new_delete_resource_test.test | RUN | 0.181127 | 0.714164 | 0.575519 | 0.002062 | 0.001880 | 0.001779 |
| nest_test.test | RUN | 0.471626 | 3.366781 | 2.013891 | 0.001260 | 0.001385 | 0.001242 |
| nest_api_test.test | RUN | 0.858303 | 6.373186 | 3.917679 | 0.002560 | 0.002384 | 0.002342 |
| monotonic_buffer_resource_test.test | RUN | 0.183625 | 1.303455 | 0.586112 | 0.001222 | 0.001284 | 0.001318 |
| memory_resource_test.test | RUN | 0.106433 | 0.361862 | 0.332695 | 0.001267 | 0.001307 | 0.001126 |
| map_test.test | RUN | 4.190554 | 21.905923 | 19.969602 | 0.010815 | 0.009972 | 0.009649 |
| list_test.test | RUN | 2.202552 | 11.078487 | 8.465368 | 0.021760 | 0.022924 | 0.020688 |
| is_constructible_test.test | RUN | 0.068097 | 0.129940 | 0.191483 | 0.000741 | 0.000486 | 0.001277 |
| insert_vs_emplace_test.test | RUN | 0.218079 | 0.838254 | 1.115871 | 0.001365 | 0.001344 | 0.001283 |
| hub_uses_allocator_test.test | RUN | 0.244618 | 0.710268 | 0.793887 | 0.001285 | 0.001351 | 0.001148 |
| hub_stability_test.test | RUN | 0.511075 | 3.415044 | 2.856137 | 0.001500 | 0.001677 | 0.001504 |
| hub_sort_test.test | RUN | 0.315704 | 1.555872 | 1.295927 | 0.526678 | 0.523184 | 0.487054 |
| hub_pocxx_test.test | RUN | 0.283932 | 1.811373 | 0.977438 | 0.001303 | 0.001486 | 0.001180 |
| hub_new_extended_alignment_test.test | RUN | 0.158028 | 0.538804 | 0.510112 | 0.001183 | 0.001681 | 0.001093 |
| hub_exception_safety_test.test | RUN | 0.728911 | 4.399912 | 2.849220 | 0.069074 | 0.071922 | 0.076767 |
| hub_empty_sort_test.test | RUN | 0.181251 | 0.506950 | 0.580829 | 0.001303 | 0.001260 | 0.001095 |
| hub_api_test.test | RUN | 2.194946 | 17.657461 | 9.294101 | 0.003431 | 0.003313 | 0.003044 |
| global_resource_test.test | RUN | 0.099784 | 0.342703 | 0.301319 | 0.001443 | 0.001444 | 0.001245 |
| flat_tree_test.test | RUN | 3.988846 | 27.059296 | 17.229940 | 0.001210 | 0.001284 | 0.001360 |
| flat_set_test.test | RUN | 4.837991 | 34.307449 | 22.911996 | 0.007184 | 0.005888 | 0.006651 |
| flat_set_adaptor_test.test | RUN | 3.687792 | 30.408868 | 17.642413 | 0.007371 | 0.006904 | 0.007151 |
| flat_map_test.test | RUN | 7.667448 | 51.787853 | 36.633649 | 0.008454 | 0.007717 | 0.007084 |
| flat_map_adaptor_test.test | RUN | 5.095638 | 37.217867 | 25.567380 | 0.007564 | 0.007366 | 0.007235 |
| explicit_inst_vector_test.test | RUN | 0.769533 | 4.916764 | 3.955622 | 0.001363 | 0.001323 | 0.001301 |
| explicit_inst_string_test.test | RUN | 1.106747 | 8.733852 | 5.642102 | 0.001335 | 0.001148 | 0.001254 |
| explicit_inst_static_vector_test.test | RUN | 0.097467 | 0.322212 | 0.385707 | 0.001261 | 0.001428 | 0.001144 |
| explicit_inst_stable_vector_test.test | RUN | 0.642382 | 3.181467 | 2.585685 | 0.001358 | 0.001247 | 0.001210 |
| explicit_inst_small_vector_test.test | RUN | 0.521979 | 2.835411 | 2.271138 | 0.001354 | 0.001414 | 0.001371 |
| explicit_inst_slist_test.test | RUN | 0.408652 | 2.579391 | 1.763590 | 0.001391 | 0.001403 | 0.001202 |
| explicit_inst_set_test.test | RUN | 0.559247 | 2.958780 | 2.105976 | 0.001467 | 0.001376 | 0.001281 |
| explicit_inst_map_test.test | RUN | 0.606161 | 3.136027 | 2.351325 | 0.001317 | 0.001418 | 0.001303 |
| explicit_inst_list_test.test | RUN | 0.137036 | 0.712467 | 0.596654 | 0.001421 | 0.001270 | 0.001288 |
| explicit_inst_flat_set_test.test | RUN | 3.194006 | 22.875992 | 13.371662 | 0.001245 | 0.001272 | 0.001183 |
| explicit_inst_flat_map_test.test | RUN | 3.523130 | 24.279668 | 15.045226 | 0.001239 | 0.001287 | 0.001092 |
| explicit_inst_devector_test.test | RUN | 0.424335 | 2.756872 | 1.831700 | 0.001384 | 0.001232 | 0.001271 |
| explicit_inst_deque_test.test | RUN | 0.431214 | 3.050985 | 1.972032 | 0.001337 | 0.001397 | 0.001375 |
| devector_test.test | RUN | 6.594628 | 34.961539 | 27.160700 | 0.003121 | 0.003058 | 0.004245 |
| devector_options_test.test | RUN | 0.289323 | 1.668703 | 1.065800 | 0.001885 | 0.001701 | 0.001400 |
| deque_test.test | RUN | 4.243441 | 23.753451 | 16.622267 | 0.347422 | 0.352110 | 0.420099 |
| deque_options_test.test | RUN | 0.200407 | 0.617384 | 0.722603 | 0.001197 | 0.001383 | 0.001324 |
| copy_move_algo_test.test | RUN | 0.194224 | 0.711971 | 0.655025 | 0.001821 | 0.001463 | 0.001489 |
| common_iterator_test.test | RUN | 0.012991 | 0.036383 | 0.038127 | 0.000470 | 0.000533 | 0.001156 |
| boost_iterator_comp_test.test | RUN | 0.290733 | 0.885963 | 1.001797 | 0.001410 | 0.001477 | 0.001361 |
| allocator_traits_test.test | RUN | 0.161227 | 0.369332 | 0.458503 | 0.001130 | 0.001224 | 0.001382 |
| alloc_full_test.test | RUN | 0.178179 | 0.839405 | 0.694830 | 0.003880 | 0.003756 | 0.003671 |
| alloc_basic_test.test | RUN | 0.150193 | 0.596961 | 0.499858 | 0.001269 | 0.001370 | 0.001395 |
| adaptive_pool_test.test | RUN | 1.697475 | 13.413871 | 6.525005 | 0.008506 | 0.011204 | 0.008785 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.016× | 1.005×, 1.026× | 0.997× |
| clang | 1.089× | 1.086×, 1.092× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.009341s | 0.008410s | 0.009671s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000861s | 0.000826s | 0.000842s | byte equality observed |
| alloc_full_test.test | 7 | 0.002633s | 0.002753s | 0.002919s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000829s | 0.000796s | 0.000832s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000823s | 0.000819s | 0.000835s | byte equality observed |
| common_iterator_test.test | 10 | 0.000376s | 0.000389s | 0.000824s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001177s | 0.000943s | 0.001040s | byte equality observed |
| deque_options_test.test | 10 | 0.000863s | 0.000846s | 0.000875s | byte equality observed |
| deque_test.test | 1 | 0.373236s | 0.378080s | 0.454865s | byte equality observed |
| devector_options_test.test | 10 | 0.000897s | 0.000874s | 0.000907s | byte equality observed |
| devector_test.test | 5 | 0.002971s | 0.002865s | 0.003759s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000727s | 0.000748s | 0.000785s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000716s | 0.000728s | 0.000785s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000731s | 0.000721s | 0.000793s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000756s | 0.000732s | 0.000773s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000721s | 0.000718s | 0.000767s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000727s | 0.000726s | 0.000767s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000741s | 0.000756s | 0.000781s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000729s | 0.000778s | 0.000783s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000724s | 0.000741s | 0.000774s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000728s | 0.000762s | 0.000768s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000716s | 0.000737s | 0.000777s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000734s | 0.000762s | 0.000780s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000740s | 0.000759s | 0.000772s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005680s | 0.005404s | 0.005595s | byte equality observed |
| flat_map_test.test | 3 | 0.006364s | 0.005892s | 0.005728s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005660s | 0.005086s | 0.005584s | byte equality observed |
| flat_set_test.test | 4 | 0.005579s | 0.004945s | 0.005252s | byte equality observed |
| flat_tree_test.test | 10 | 0.000758s | 0.000767s | 0.000782s | byte equality observed |
| global_resource_test.test | 10 | 0.000797s | 0.000798s | 0.000791s | byte equality observed |
| hub_api_test.test | 8 | 0.002473s | 0.002372s | 0.002233s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000777s | 0.000776s | 0.000778s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.057508s | 0.061595s | 0.058922s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000829s | 0.000858s | 0.000842s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000834s | 0.000861s | 0.000830s | byte equality observed |
| hub_sort_test.test | 1 | 0.446879s | 0.459785s | 0.430790s | byte equality observed |
| hub_stability_test.test | 10 | 0.000975s | 0.001001s | 0.000997s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000741s | 0.000781s | 0.000753s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000784s | 0.000811s | 0.000768s | byte equality observed |
| is_constructible_test.test | 10 | 0.000360s | 0.000355s | 0.000728s | byte equality observed |
| list_test.test | 2 | 0.016202s | 0.016492s | 0.016952s | byte equality observed |
| map_test.test | 3 | 0.007697s | 0.007666s | 0.007325s | byte equality observed |
| memory_resource_test.test | 10 | 0.000797s | 0.000787s | 0.000758s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000779s | 0.000817s | 0.000751s | byte equality observed |
| nest_api_test.test | 10 | 0.001679s | 0.001717s | 0.001699s | byte equality observed |
| nest_test.test | 10 | 0.000801s | 0.000838s | 0.000825s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001178s | 0.001179s | 0.001181s | byte equality observed |
| node_allocator_test.test | 3 | 0.006897s | 0.006889s | 0.007171s | byte equality observed |
| node_handle_test.test | 10 | 0.000772s | 0.000794s | 0.000779s | byte equality observed |
| null_iterators_test.test | 10 | 0.000771s | 0.000777s | 0.000796s | byte equality observed |
| pair_test.test | 10 | 0.000759s | 0.000786s | 0.000795s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000747s | 0.000787s | 0.000787s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000754s | 0.000775s | 0.000788s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000768s | 0.000791s | 0.000773s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000775s | 0.000780s | 0.000777s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000762s | 0.000780s | 0.000770s | byte equality observed |
| pmr_list_test.test | 10 | 0.000775s | 0.000785s | 0.000787s | byte equality observed |
| pmr_map_test.test | 10 | 0.000778s | 0.000783s | 0.000758s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000777s | 0.000747s | 0.000763s | byte equality observed |
| pmr_set_test.test | 10 | 0.000762s | 0.000776s | 0.000778s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000775s | 0.000781s | 0.000784s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000796s | 0.000794s | 0.000766s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000780s | 0.000779s | 0.000792s | byte equality observed |
| pmr_string_test.test | 10 | 0.000379s | 0.000372s | 0.000808s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000369s | 0.000384s | 0.000845s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000808s | 0.000803s | 0.000864s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000807s | 0.000796s | 0.000862s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000832s | 0.000791s | 0.000831s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000837s | 0.000811s | 0.000826s | byte equality observed |
| segtor_options_test.test | 10 | 0.000829s | 0.000836s | 0.000806s | byte equality observed |
| segtor_test.test | 1 | 0.292567s | 0.293189s | 0.332180s | byte equality observed |
| set_test.test | 2 | 0.010939s | 0.009731s | 0.010817s | byte equality observed |
| slist_test.test | 2 | 0.017240s | 0.016879s | 0.017304s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000855s | 0.000849s | 0.000843s | byte equality observed |
| small_vector_test.test | 7 | 0.001714s | 0.001625s | 0.002859s | byte equality observed |
| stable_vector_test.test | 1 | 0.028304s | 0.027810s | 0.029615s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000839s | 0.000807s | 0.000839s | byte equality observed |
| static_vector_test.test | 10 | 0.001087s | 0.001025s | 0.001066s | byte equality observed |
| string_options_test.test | 10 | 0.000816s | 0.000827s | 0.000813s | byte equality observed |
| string_test.test | 2 | 0.009447s | 0.009181s | 0.009585s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000774s | 0.000779s | 0.000790s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000827s | 0.000824s | 0.000833s | byte equality observed |
| throw_exception_test.test | 10 | 0.000757s | 0.000742s | 0.000774s | byte equality observed |
| tree_test.test | 10 | 0.000758s | 0.000770s | 0.000763s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000805s | 0.000808s | 0.000814s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000757s | 0.000776s | 0.000769s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000353s | 0.000364s | 0.000748s | byte equality observed |
| vector_options_test.test | 10 | 0.000882s | 0.000897s | 0.000893s | byte equality observed |
| vector_test.test | 4 | 0.003083s | 0.003137s | 0.004112s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
