# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.042565 | 27.487245 | 21.053873 | 0.004685 | 0.004653 | 0.005638 |
| vector_options_test.test | RUN | 0.259413 | 1.241888 | 0.810811 | 0.001874 | 0.001964 | 0.001636 |
| uses_allocator_test.test | RUN | 0.046751 | 0.100147 | 0.105363 | 0.000679 | 0.000733 | 0.001409 |
| uses_allocator_construction_test.test | RUN | 0.140832 | 0.370156 | 0.370150 | 0.001716 | 0.001520 | 0.001483 |
| unsynchronized_pool_resource_test.test | RUN | 0.172153 | 1.092858 | 0.461934 | 0.001731 | 0.001679 | 0.001482 |
| tree_test.test | RUN | 0.735204 | 4.175247 | 2.726979 | 0.001594 | 0.001738 | 0.001420 |
| throw_exception_test.test | RUN | 0.108400 | 0.221807 | 0.231892 | 0.001641 | 0.001546 | 0.001453 |
| synchronized_pool_resource_test.test | RUN | 0.189335 | 1.086154 | 0.465265 | 0.001814 | 0.001910 | 0.001514 |
| string_view_compat_test.test | RUN | 0.310266 | 2.190089 | 0.904899 | 0.001580 | 0.001816 | 0.001438 |
| string_test.test | RUN | 1.374652 | 8.635993 | 5.293671 | 0.011716 | 0.012447 | 0.011357 |
| string_options_test.test | RUN | 0.258174 | 1.768271 | 0.819149 | 0.001830 | 0.001848 | 0.001511 |
| static_vector_test.test | RUN | 1.374930 | 7.216509 | 5.442662 | 0.002223 | 0.002218 | 0.001970 |
| static_vector_options_test.test | RUN | 0.181078 | 0.476143 | 0.462946 | 0.001487 | 0.001829 | 0.001503 |
| stable_vector_test.test | RUN | 3.077753 | 15.252737 | 10.512494 | 0.024104 | 0.024836 | 0.024327 |
| small_vector_test.test | RUN | 2.087118 | 10.433227 | 7.521197 | 0.002789 | 0.002463 | 0.003850 |
| small_vector_options_test.test | RUN | 0.303588 | 1.245243 | 0.971880 | 0.001926 | 0.001973 | 0.001657 |
| slist_test.test | RUN | 1.759735 | 9.483538 | 6.700753 | 0.018632 | 0.019499 | 0.018141 |
| set_test.test | RUN | 2.633924 | 18.092430 | 12.829569 | 0.012318 | 0.011635 | 0.011373 |
| segtor_test.test | RUN | 3.556052 | 19.066808 | 14.431376 | 0.474463 | 0.457225 | 0.389443 |
| segtor_options_test.test | RUN | 0.210410 | 0.570596 | 0.575035 | 0.001813 | 0.004562 | 0.001650 |
| scoped_allocator_usage_test.test | RUN | 0.668800 | 2.855357 | 2.863126 | 0.001844 | 0.001724 | 0.001577 |
| scoped_allocator_adaptor_test.test | RUN | 0.346448 | 0.819402 | 0.996333 | 0.001680 | 0.001592 | 0.001430 |
| resource_adaptor_test.test | RUN | 0.165408 | 0.466990 | 0.431115 | 0.001571 | 0.002018 | 0.001615 |
| polymorphic_allocator_test.test | RUN | 0.140180 | 0.383184 | 0.338544 | 0.001361 | 0.001731 | 0.001462 |
| pmr_vector_test.test | RUN | 0.076319 | 0.138966 | 0.169216 | 0.000666 | 0.000805 | 0.001428 |
| pmr_string_test.test | RUN | 0.150479 | 0.293174 | 0.334792 | 0.000788 | 0.000770 | 0.001519 |
| pmr_stable_vector_test.test | RUN | 0.165845 | 0.481374 | 0.510016 | 0.001375 | 0.001574 | 0.001316 |
| pmr_small_vector_test.test | RUN | 0.091099 | 0.199997 | 0.239395 | 0.001408 | 0.001546 | 0.001264 |
| pmr_slist_test.test | RUN | 0.175963 | 0.649715 | 0.480284 | 0.001701 | 0.001734 | 0.001327 |
| pmr_set_test.test | RUN | 0.195240 | 0.344117 | 0.375223 | 0.001486 | 0.001866 | 0.001565 |
| pmr_nest_test.test | RUN | 0.164075 | 0.227743 | 0.204168 | 0.001276 | 0.001690 | 0.001549 |
| pmr_map_test.test | RUN | 0.144671 | 0.360724 | 0.358229 | 0.001414 | 0.001730 | 0.001447 |
| pmr_list_test.test | RUN | 0.098042 | 0.220212 | 0.251572 | 0.001416 | 0.001776 | 0.001430 |
| pmr_hub_test.test | RUN | 0.135764 | 0.302487 | 0.309858 | 0.001345 | 0.001733 | 0.001390 |
| pmr_flat_set_test.test | RUN | 0.101525 | 0.240145 | 0.282301 | 0.001353 | 0.001519 | 0.001524 |
| pmr_flat_map_test.test | RUN | 0.125091 | 0.276052 | 0.295702 | 0.001311 | 0.001490 | 0.001458 |
| pmr_devector_test.test | RUN | 0.083292 | 0.241990 | 0.247753 | 0.002027 | 0.001534 | 0.001538 |
| pmr_deque_test.test | RUN | 0.076254 | 0.195756 | 0.228352 | 0.001632 | 0.001646 | 0.001491 |
| pair_test.test | RUN | 0.205279 | 0.498029 | 0.533085 | 0.001496 | 0.001736 | 0.001517 |
| null_iterators_test.test | RUN | 0.325294 | 0.923109 | 0.843481 | 0.001540 | 0.001714 | 0.001264 |
| node_handle_test.test | RUN | 0.145488 | 1.084631 | 0.362518 | 0.001624 | 0.001826 | 0.001443 |
| node_allocator_test.test | RUN | 2.014253 | 11.695882 | 8.323918 | 0.008434 | 0.008805 | 0.008056 |
| new_delete_resource_test.test | RUN | 0.181202 | 0.675647 | 0.475967 | 0.002363 | 0.002316 | 0.002056 |
| nest_test.test | RUN | 0.427555 | 3.155523 | 1.782718 | 0.001648 | 0.001898 | 0.001577 |
| nest_api_test.test | RUN | 0.749665 | 6.031842 | 3.537636 | 0.002324 | 0.002614 | 0.002246 |
| monotonic_buffer_resource_test.test | RUN | 0.190989 | 1.239867 | 0.509695 | 0.001662 | 0.002010 | 0.001431 |
| memory_resource_test.test | RUN | 0.112892 | 0.354123 | 0.280721 | 0.001636 | 0.001766 | 0.001468 |
| map_test.test | RUN | 3.625863 | 20.140807 | 17.351689 | 0.009481 | 0.009648 | 0.008622 |
| list_test.test | RUN | 1.904601 | 10.358183 | 7.247853 | 0.019528 | 0.020009 | 0.018360 |
| is_constructible_test.test | RUN | 0.067722 | 0.128892 | 0.158225 | 0.000738 | 0.000722 | 0.001504 |
| insert_vs_emplace_test.test | RUN | 0.216839 | 0.829881 | 0.872019 | 0.001712 | 0.001894 | 0.001548 |
| hub_uses_allocator_test.test | RUN | 0.232833 | 0.656872 | 0.687232 | 0.001698 | 0.001744 | 0.001545 |
| hub_stability_test.test | RUN | 0.461310 | 3.280888 | 2.456685 | 0.002054 | 0.002006 | 0.001803 |
| hub_sort_test.test | RUN | 0.295728 | 1.470403 | 1.143092 | 0.469954 | 0.486978 | 0.430582 |
| hub_pocxx_test.test | RUN | 0.291030 | 1.629592 | 0.832557 | 0.001645 | 0.001788 | 0.001487 |
| hub_new_extended_alignment_test.test | RUN | 0.166684 | 0.524497 | 0.441515 | 0.001735 | 0.001787 | 0.001497 |
| hub_exception_safety_test.test | RUN | 0.635410 | 4.046518 | 2.349482 | 0.078414 | 0.078719 | 0.073358 |
| hub_empty_sort_test.test | RUN | 0.191245 | 0.484798 | 0.505391 | 0.001734 | 0.001739 | 0.001511 |
| hub_api_test.test | RUN | 2.040260 | 17.801554 | 7.748511 | 0.003622 | 0.003403 | 0.002916 |
| global_resource_test.test | RUN | 0.110892 | 0.311529 | 0.270110 | 0.001738 | 0.001878 | 0.001492 |
| flat_tree_test.test | RUN | 3.459808 | 25.353943 | 15.290168 | 0.001661 | 0.001753 | 0.001481 |
| flat_set_test.test | RUN | 4.254221 | 31.775498 | 19.686986 | 0.007490 | 0.006650 | 0.006591 |
| flat_set_adaptor_test.test | RUN | 3.156711 | 27.811753 | 15.459842 | 0.007312 | 0.006717 | 0.006529 |
| flat_map_test.test | RUN | 6.721325 | 46.119266 | 32.553720 | 0.008218 | 0.007865 | 0.006949 |
| flat_map_adaptor_test.test | RUN | 4.538969 | 32.760169 | 22.922391 | 0.007698 | 0.007368 | 0.006711 |
| explicit_inst_vector_test.test | RUN | 0.721988 | 4.580038 | 3.462085 | 0.001776 | 0.001616 | 0.001534 |
| explicit_inst_string_test.test | RUN | 1.059579 | 8.081404 | 4.857603 | 0.001613 | 0.001618 | 0.001502 |
| explicit_inst_static_vector_test.test | RUN | 0.104118 | 0.298861 | 0.301114 | 0.001786 | 0.001725 | 0.001500 |
| explicit_inst_stable_vector_test.test | RUN | 0.632847 | 2.951826 | 2.076903 | 0.001710 | 0.001667 | 0.001380 |
| explicit_inst_small_vector_test.test | RUN | 0.499337 | 2.596516 | 1.979959 | 0.001754 | 0.001686 | 0.003389 |
| explicit_inst_slist_test.test | RUN | 0.388789 | 2.367423 | 1.417669 | 0.001566 | 0.001666 | 0.001451 |
| explicit_inst_set_test.test | RUN | 0.537697 | 2.769957 | 1.811038 | 0.001659 | 0.001644 | 0.001668 |
| explicit_inst_map_test.test | RUN | 0.588306 | 2.882933 | 1.939297 | 0.001527 | 0.001664 | 0.001482 |
| explicit_inst_list_test.test | RUN | 0.134927 | 0.637638 | 0.491598 | 0.002316 | 0.001752 | 0.001349 |
| explicit_inst_flat_set_test.test | RUN | 2.750692 | 20.302645 | 11.709554 | 0.001714 | 0.001818 | 0.001476 |
| explicit_inst_flat_map_test.test | RUN | 3.021472 | 21.677789 | 13.087057 | 0.001766 | 0.001692 | 0.001614 |
| explicit_inst_devector_test.test | RUN | 0.411405 | 2.595040 | 1.611604 | 0.001634 | 0.001727 | 0.001507 |
| explicit_inst_deque_test.test | RUN | 0.427749 | 2.908489 | 1.722385 | 0.001737 | 0.001744 | 0.001422 |
| devector_test.test | RUN | 5.555672 | 32.628818 | 23.226818 | 0.003296 | 0.003411 | 0.003688 |
| devector_options_test.test | RUN | 0.270370 | 1.529389 | 0.877666 | 0.001912 | 0.001984 | 0.001655 |
| deque_test.test | RUN | 3.619708 | 21.479041 | 14.394347 | 0.509766 | 0.322332 | 0.313832 |
| deque_options_test.test | RUN | 0.229854 | 0.572966 | 0.640426 | 0.001852 | 0.001694 | 0.001622 |
| copy_move_algo_test.test | RUN | 0.201176 | 0.638595 | 0.613601 | 0.001551 | 0.001843 | 0.001788 |
| common_iterator_test.test | RUN | 0.017068 | 0.039843 | 0.035318 | 0.000644 | 0.000737 | 0.001398 |
| boost_iterator_comp_test.test | RUN | 0.279287 | 0.835163 | 0.844564 | 0.001916 | 0.001606 | 0.001618 |
| allocator_traits_test.test | RUN | 0.169446 | 0.332375 | 0.379585 | 0.001816 | 0.001604 | 0.001531 |
| alloc_full_test.test | RUN | 0.199818 | 0.771835 | 0.619403 | 0.004030 | 0.003964 | 0.003648 |
| alloc_basic_test.test | RUN | 0.159833 | 0.547195 | 0.455121 | 0.001720 | 0.001700 | 0.001299 |
| adaptive_pool_test.test | RUN | 2.003057 | 12.441306 | 5.980004 | 0.008131 | 0.010752 | 0.007601 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.036× | 1.028×, 1.044× | 0.989× |
| clang | 0.968× | 0.969×, 0.967× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.007537s | 0.006774s | 0.007547s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000857s | 0.000885s | 0.000872s | byte equality observed |
| alloc_full_test.test | 8 | 0.002446s | 0.002461s | 0.002537s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000827s | 0.000834s | 0.000817s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000841s | 0.000861s | 0.000839s | byte equality observed |
| common_iterator_test.test | 10 | 0.000405s | 0.000398s | 0.000807s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.000990s | 0.000931s | 0.000923s | byte equality observed |
| deque_options_test.test | 10 | 0.000890s | 0.000917s | 0.000845s | byte equality observed |
| deque_test.test | 1 | 0.283026s | 0.327873s | 0.315130s | byte equality observed |
| devector_options_test.test | 10 | 0.000974s | 0.000918s | 0.000928s | byte equality observed |
| devector_test.test | 6 | 0.002616s | 0.002683s | 0.003315s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000807s | 0.000848s | 0.000824s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000801s | 0.000808s | 0.000784s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000813s | 0.000816s | 0.000810s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000798s | 0.000805s | 0.000811s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000786s | 0.000801s | 0.000801s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000797s | 0.000825s | 0.000805s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000790s | 0.000801s | 0.000797s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000801s | 0.000807s | 0.000809s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000804s | 0.000819s | 0.000811s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000799s | 0.000833s | 0.000803s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000780s | 0.000813s | 0.000797s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000808s | 0.000827s | 0.000797s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000806s | 0.000834s | 0.000802s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.004662s | 0.004507s | 0.004482s | byte equality observed |
| flat_map_test.test | 4 | 0.004990s | 0.004769s | 0.004580s | byte equality observed |
| flat_set_adaptor_test.test | 5 | 0.004401s | 0.004119s | 0.004228s | byte equality observed |
| flat_set_test.test | 5 | 0.004404s | 0.004037s | 0.004206s | byte equality observed |
| flat_tree_test.test | 10 | 0.000798s | 0.000817s | 0.000809s | byte equality observed |
| global_resource_test.test | 10 | 0.000843s | 0.000852s | 0.000847s | byte equality observed |
| hub_api_test.test | 9 | 0.002000s | 0.001866s | 0.001831s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000828s | 0.000834s | 0.000812s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.054789s | 0.057080s | 0.054387s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000832s | 0.000862s | 0.000839s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000859s | 0.000863s | 0.000869s | byte equality observed |
| hub_sort_test.test | 1 | 0.396528s | 0.396740s | 0.373808s | byte equality observed |
| hub_stability_test.test | 10 | 0.001031s | 0.001084s | 0.001091s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000807s | 0.000826s | 0.000822s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000833s | 0.000886s | 0.000839s | byte equality observed |
| is_constructible_test.test | 10 | 0.000393s | 0.000395s | 0.000793s | byte equality observed |
| list_test.test | 2 | 0.012263s | 0.012728s | 0.012388s | byte equality observed |
| map_test.test | 4 | 0.005862s | 0.006017s | 0.005898s | byte equality observed |
| memory_resource_test.test | 10 | 0.000822s | 0.000844s | 0.000828s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000825s | 0.000843s | 0.000866s | byte equality observed |
| nest_api_test.test | 10 | 0.001320s | 0.001380s | 0.001384s | byte equality observed |
| nest_test.test | 10 | 0.000849s | 0.000875s | 0.000863s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001205s | 0.001261s | 0.001242s | byte equality observed |
| node_allocator_test.test | 4 | 0.005484s | 0.005582s | 0.005596s | byte equality observed |
| node_handle_test.test | 10 | 0.000812s | 0.000845s | 0.000855s | byte equality observed |
| null_iterators_test.test | 10 | 0.000811s | 0.000829s | 0.000833s | byte equality observed |
| pair_test.test | 10 | 0.000808s | 0.000822s | 0.000821s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000788s | 0.000808s | 0.000801s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000798s | 0.000815s | 0.000783s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000807s | 0.000809s | 0.000795s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000803s | 0.000805s | 0.000801s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000786s | 0.000812s | 0.000779s | byte equality observed |
| pmr_list_test.test | 10 | 0.000784s | 0.000817s | 0.000801s | byte equality observed |
| pmr_map_test.test | 10 | 0.000793s | 0.000807s | 0.000795s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000803s | 0.000805s | 0.000819s | byte equality observed |
| pmr_set_test.test | 10 | 0.000803s | 0.000809s | 0.000802s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000775s | 0.000805s | 0.000800s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000796s | 0.000801s | 0.000803s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000820s | 0.000811s | 0.000820s | byte equality observed |
| pmr_string_test.test | 10 | 0.000398s | 0.000400s | 0.000837s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000394s | 0.000395s | 0.000823s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000843s | 0.000858s | 0.000820s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000857s | 0.000869s | 0.000827s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000845s | 0.000837s | 0.000835s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000846s | 0.000845s | 0.000821s | byte equality observed |
| segtor_options_test.test | 10 | 0.000853s | 0.000850s | 0.000838s | byte equality observed |
| segtor_test.test | 1 | 0.291793s | 0.259941s | 0.253424s | byte equality observed |
| set_test.test | 3 | 0.008048s | 0.007226s | 0.008008s | byte equality observed |
| slist_test.test | 1 | 0.012268s | 0.012246s | 0.012319s | byte equality observed |
| small_vector_options_test.test | 7 | 0.000882s | 0.000883s | 0.000867s | byte equality observed |
| small_vector_test.test | 7 | 0.001652s | 0.001513s | 0.002568s | byte equality observed |
| stable_vector_test.test | 1 | 0.019518s | 0.020109s | 0.020395s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000852s | 0.000817s | 0.000844s | byte equality observed |
| static_vector_test.test | 10 | 0.001065s | 0.001012s | 0.001062s | byte equality observed |
| string_options_test.test | 10 | 0.000855s | 0.000837s | 0.000845s | byte equality observed |
| string_test.test | 3 | 0.007527s | 0.007954s | 0.007944s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000821s | 0.000804s | 0.000829s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000858s | 0.000849s | 0.000884s | byte equality observed |
| throw_exception_test.test | 10 | 0.000810s | 0.000785s | 0.000825s | byte equality observed |
| tree_test.test | 10 | 0.000796s | 0.000783s | 0.000814s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000859s | 0.000840s | 0.000873s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000802s | 0.000781s | 0.000819s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000389s | 0.000367s | 0.000798s | byte equality observed |
| vector_options_test.test | 10 | 0.000926s | 0.000907s | 0.000932s | byte equality observed |
| vector_test.test | 6 | 0.002600s | 0.002829s | 0.003691s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
