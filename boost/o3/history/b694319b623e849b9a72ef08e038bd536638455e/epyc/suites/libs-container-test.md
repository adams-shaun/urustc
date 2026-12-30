# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.126760 | 31.199182 | 27.352532 | 0.005954 | 0.005421 | 0.007638 |
| vector_options_test.test | RUN | 0.348945 | 1.389251 | 1.151008 | 0.001894 | 0.001942 | 0.001932 |
| uses_allocator_test.test | RUN | 0.077311 | 0.122519 | 0.164104 | 0.000593 | 0.000764 | 0.001656 |
| uses_allocator_construction_test.test | RUN | 0.176655 | 0.451189 | 0.570564 | 0.001562 | 0.001720 | 0.001574 |
| unsynchronized_pool_resource_test.test | RUN | 0.227713 | 1.295012 | 0.751263 | 0.001917 | 0.001779 | 0.001735 |
| tree_test.test | RUN | 0.896339 | 4.660426 | 3.821199 | 0.001541 | 0.001770 | 0.001652 |
| throw_exception_test.test | RUN | 0.128464 | 0.278240 | 0.399650 | 0.001608 | 0.001622 | 0.001714 |
| synchronized_pool_resource_test.test | RUN | 0.226909 | 1.296463 | 0.743475 | 0.001737 | 0.001808 | 0.001842 |
| string_view_compat_test.test | RUN | 0.389503 | 2.598349 | 1.387508 | 0.001391 | 0.001790 | 0.001703 |
| string_test.test | RUN | 1.715019 | 9.877753 | 7.155847 | 0.015251 | 0.015134 | 0.015428 |
| string_options_test.test | RUN | 0.298028 | 2.143656 | 1.193183 | 0.001837 | 0.001961 | 0.001479 |
| static_vector_test.test | RUN | 1.583399 | 8.238608 | 7.272695 | 0.002358 | 0.002170 | 0.002212 |
| static_vector_options_test.test | RUN | 0.221963 | 0.567536 | 0.693601 | 0.001854 | 0.001955 | 0.001792 |
| stable_vector_test.test | RUN | 3.647594 | 16.955080 | 13.984124 | 0.030475 | 0.031911 | 0.032764 |
| small_vector_test.test | RUN | 2.494232 | 11.915805 | 10.056337 | 0.003856 | 0.002922 | 0.005203 |
| small_vector_options_test.test | RUN | 0.364688 | 1.441110 | 1.395456 | 0.001896 | 0.001986 | 0.001647 |
| slist_test.test | RUN | 2.108515 | 10.754333 | 9.111105 | 0.023852 | 0.025405 | 0.024789 |
| set_test.test | RUN | 3.171989 | 20.110187 | 16.158136 | 0.015210 | 0.013833 | 0.014778 |
| segtor_test.test | RUN | 4.573232 | 21.590513 | 17.908851 | 0.707359 | 0.642976 | 0.675745 |
| segtor_options_test.test | RUN | 0.247071 | 0.610049 | 0.855926 | 0.001831 | 0.002006 | 0.001610 |
| scoped_allocator_usage_test.test | RUN | 0.788742 | 3.404733 | 3.121516 | 0.001728 | 0.001619 | 0.001740 |
| scoped_allocator_adaptor_test.test | RUN | 0.403131 | 0.980227 | 1.456361 | 0.001318 | 0.001459 | 0.001506 |
| resource_adaptor_test.test | RUN | 0.196619 | 0.560425 | 0.615739 | 0.001509 | 0.001677 | 0.001732 |
| polymorphic_allocator_test.test | RUN | 0.162476 | 0.452968 | 0.534830 | 0.001597 | 0.001695 | 0.001728 |
| pmr_vector_test.test | RUN | 0.093328 | 0.170566 | 0.249970 | 0.000763 | 0.000807 | 0.001667 |
| pmr_string_test.test | RUN | 0.180372 | 0.362935 | 0.503941 | 0.000763 | 0.000845 | 0.001559 |
| pmr_stable_vector_test.test | RUN | 0.199725 | 0.568820 | 0.731057 | 0.001708 | 0.001608 | 0.001593 |
| pmr_small_vector_test.test | RUN | 0.110745 | 0.244188 | 0.320602 | 0.001534 | 0.001674 | 0.001660 |
| pmr_slist_test.test | RUN | 0.158090 | 0.755155 | 0.687701 | 0.001478 | 0.001739 | 0.001409 |
| pmr_set_test.test | RUN | 0.171950 | 0.419097 | 0.505520 | 0.001466 | 0.001738 | 0.001523 |
| pmr_nest_test.test | RUN | 0.133973 | 0.273424 | 0.358271 | 0.001548 | 0.001806 | 0.001693 |
| pmr_map_test.test | RUN | 0.177181 | 0.409880 | 0.588558 | 0.001420 | 0.001752 | 0.001699 |
| pmr_list_test.test | RUN | 0.119591 | 0.260941 | 0.389031 | 0.001522 | 0.001570 | 0.001608 |
| pmr_hub_test.test | RUN | 0.163969 | 0.352356 | 0.496849 | 0.001328 | 0.001400 | 0.001411 |
| pmr_flat_set_test.test | RUN | 0.128295 | 0.280409 | 0.375466 | 0.001613 | 0.001627 | 0.001745 |
| pmr_flat_map_test.test | RUN | 0.157354 | 0.320986 | 0.468620 | 0.001518 | 0.001453 | 0.001412 |
| pmr_devector_test.test | RUN | 0.101442 | 0.277668 | 0.353814 | 0.001677 | 0.001612 | 0.001623 |
| pmr_deque_test.test | RUN | 0.100849 | 0.227313 | 0.346883 | 0.001730 | 0.001430 | 0.001593 |
| pair_test.test | RUN | 0.253106 | 0.550424 | 0.793559 | 0.001694 | 0.001730 | 0.001786 |
| null_iterators_test.test | RUN | 0.396632 | 1.082820 | 1.292755 | 0.001715 | 0.001768 | 0.001748 |
| node_handle_test.test | RUN | 0.176207 | 1.326361 | 0.548557 | 0.001524 | 0.001804 | 0.001662 |
| node_allocator_test.test | RUN | 2.443279 | 13.368220 | 11.319254 | 0.010557 | 0.010246 | 0.010403 |
| new_delete_resource_test.test | RUN | 0.197130 | 0.791918 | 0.752934 | 0.002338 | 0.002512 | 0.002470 |
| nest_test.test | RUN | 0.537021 | 3.668151 | 2.441835 | 0.001821 | 0.001876 | 0.001702 |
| nest_api_test.test | RUN | 0.886376 | 6.983864 | 4.620230 | 0.002638 | 0.002703 | 0.002549 |
| monotonic_buffer_resource_test.test | RUN | 0.231806 | 1.417047 | 0.742572 | 0.001892 | 0.001722 | 0.001780 |
| memory_resource_test.test | RUN | 0.138180 | 0.400166 | 0.438531 | 0.001739 | 0.001556 | 0.001742 |
| map_test.test | RUN | 4.403015 | 22.611886 | 23.667262 | 0.011143 | 0.010969 | 0.010702 |
| list_test.test | RUN | 2.327999 | 11.463082 | 9.658892 | 0.025722 | 0.025766 | 0.025347 |
| is_constructible_test.test | RUN | 0.086814 | 0.152370 | 0.253636 | 0.000988 | 0.000735 | 0.001694 |
| insert_vs_emplace_test.test | RUN | 0.262559 | 0.934557 | 1.391025 | 0.001872 | 0.001867 | 0.001747 |
| hub_uses_allocator_test.test | RUN | 0.290447 | 0.797934 | 0.978732 | 0.001783 | 0.001862 | 0.001700 |
| hub_stability_test.test | RUN | 0.585407 | 3.656472 | 3.337296 | 0.002128 | 0.002051 | 0.002038 |
| hub_sort_test.test | RUN | 0.352684 | 1.710531 | 1.625171 | 0.530360 | 0.527609 | 0.507221 |
| hub_pocxx_test.test | RUN | 0.351160 | 1.937866 | 1.110916 | 0.001557 | 0.001784 | 0.001691 |
| hub_new_extended_alignment_test.test | RUN | 0.197653 | 0.601731 | 0.652601 | 0.001770 | 0.001718 | 0.001492 |
| hub_exception_safety_test.test | RUN | 0.768249 | 4.641954 | 3.159370 | 0.093826 | 0.089556 | 0.093040 |
| hub_empty_sort_test.test | RUN | 0.217632 | 0.566700 | 0.793233 | 0.001531 | 0.001830 | 0.001732 |
| hub_api_test.test | RUN | 2.399971 | 18.665157 | 10.677893 | 0.004009 | 0.003715 | 0.003496 |
| global_resource_test.test | RUN | 0.129458 | 0.383266 | 0.425438 | 0.001786 | 0.001808 | 0.001770 |
| flat_tree_test.test | RUN | 4.157430 | 28.699468 | 19.767571 | 0.001659 | 0.001688 | 0.001657 |
| flat_set_test.test | RUN | 5.080868 | 35.809682 | 25.343436 | 0.008430 | 0.007501 | 0.008150 |
| flat_set_adaptor_test.test | RUN | 3.858911 | 32.177159 | 19.879804 | 0.008325 | 0.007775 | 0.008427 |
| flat_map_test.test | RUN | 7.949771 | 53.722385 | 41.595294 | 0.008973 | 0.008951 | 0.008437 |
| flat_map_adaptor_test.test | RUN | 5.244358 | 39.166428 | 29.360321 | 0.007676 | 0.008210 | 0.008152 |
| explicit_inst_vector_test.test | RUN | 0.840520 | 5.337270 | 4.398389 | 0.001635 | 0.001650 | 0.001514 |
| explicit_inst_string_test.test | RUN | 1.195036 | 9.418195 | 6.053464 | 0.001681 | 0.001700 | 0.001578 |
| explicit_inst_static_vector_test.test | RUN | 0.116489 | 0.352946 | 0.455523 | 0.001606 | 0.001741 | 0.001593 |
| explicit_inst_stable_vector_test.test | RUN | 0.700860 | 3.407806 | 2.906376 | 0.001620 | 0.001688 | 0.001619 |
| explicit_inst_small_vector_test.test | RUN | 0.565398 | 3.029941 | 2.623602 | 0.001646 | 0.001731 | 0.001673 |
| explicit_inst_slist_test.test | RUN | 0.460962 | 2.767586 | 2.091152 | 0.001774 | 0.001738 | 0.001737 |
| explicit_inst_set_test.test | RUN | 0.612260 | 3.239368 | 2.436619 | 0.001745 | 0.001754 | 0.001695 |
| explicit_inst_map_test.test | RUN | 0.655492 | 3.365074 | 2.662453 | 0.001652 | 0.001896 | 0.001701 |
| explicit_inst_list_test.test | RUN | 0.157812 | 0.779544 | 0.662582 | 0.001520 | 0.001848 | 0.001702 |
| explicit_inst_flat_set_test.test | RUN | 3.289629 | 24.139839 | 15.349871 | 0.001750 | 0.001753 | 0.001778 |
| explicit_inst_flat_map_test.test | RUN | 3.668657 | 25.133315 | 17.158034 | 0.001494 | 0.001810 | 0.001644 |
| explicit_inst_devector_test.test | RUN | 0.486539 | 3.066876 | 2.126077 | 0.001302 | 0.001744 | 0.001538 |
| explicit_inst_deque_test.test | RUN | 0.496492 | 3.295308 | 2.246720 | 0.001731 | 0.001770 | 0.001568 |
| devector_test.test | RUN | 7.064812 | 40.129818 | 27.759065 | 0.003702 | 0.003520 | 0.004578 |
| devector_options_test.test | RUN | 0.325146 | 1.826718 | 1.336033 | 0.002018 | 0.001945 | 0.001941 |
| deque_test.test | RUN | 4.021734 | 23.575947 | 19.560368 | 0.631243 | 0.358676 | 0.426634 |
| deque_options_test.test | RUN | 0.261174 | 0.649950 | 0.946039 | 0.001726 | 0.002048 | 0.001810 |
| copy_move_algo_test.test | RUN | 0.229708 | 0.797447 | 0.837625 | 0.001998 | 0.001819 | 0.001836 |
| common_iterator_test.test | RUN | 0.019008 | 0.047178 | 0.048672 | 0.000788 | 0.000516 | 0.001378 |
| boost_iterator_comp_test.test | RUN | 0.335172 | 0.957223 | 1.250322 | 0.001578 | 0.001734 | 0.001730 |
| allocator_traits_test.test | RUN | 0.200492 | 0.440640 | 0.628796 | 0.001635 | 0.001720 | 0.001704 |
| alloc_full_test.test | RUN | 0.210539 | 0.897140 | 0.843199 | 0.004738 | 0.004400 | 0.004728 |
| alloc_basic_test.test | RUN | 0.182565 | 0.651892 | 0.612371 | 0.001750 | 0.001848 | 0.001866 |
| adaptive_pool_test.test | RUN | 2.492463 | 10.168325 | 10.638385 | 0.010102 | 0.009633 | 0.014636 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.971× | 0.985×, 0.957× | 0.994× |
| clang | 1.011× | 1.013×, 1.009× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010152s | 0.009762s | 0.010495s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001025s | 0.001026s | 0.001027s | byte equality observed |
| alloc_full_test.test | 7 | 0.002978s | 0.002925s | 0.003050s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000950s | 0.000955s | 0.000947s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000983s | 0.001000s | 0.000963s | byte equality observed |
| common_iterator_test.test | 10 | 0.000465s | 0.000464s | 0.000969s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001191s | 0.001101s | 0.001112s | byte equality observed |
| deque_options_test.test | 10 | 0.001016s | 0.001024s | 0.001014s | byte equality observed |
| deque_test.test | 1 | 0.401381s | 0.395281s | 0.458799s | byte equality observed |
| devector_options_test.test | 10 | 0.001129s | 0.001048s | 0.001061s | byte equality observed |
| devector_test.test | 5 | 0.003209s | 0.003076s | 0.004357s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000924s | 0.000904s | 0.000905s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000923s | 0.000889s | 0.000915s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000931s | 0.000905s | 0.000924s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000935s | 0.000904s | 0.000930s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000918s | 0.000890s | 0.000910s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000927s | 0.000901s | 0.000926s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000935s | 0.000899s | 0.000920s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000935s | 0.000900s | 0.000932s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000924s | 0.000918s | 0.000937s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000928s | 0.000906s | 0.000919s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000925s | 0.000886s | 0.000924s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000925s | 0.000893s | 0.000933s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000930s | 0.000905s | 0.000936s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.005767s | 0.005561s | 0.005711s | byte equality observed |
| flat_map_test.test | 4 | 0.006161s | 0.006058s | 0.005891s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005824s | 0.005321s | 0.005858s | byte equality observed |
| flat_set_test.test | 4 | 0.005768s | 0.005131s | 0.005763s | byte equality observed |
| flat_tree_test.test | 10 | 0.000940s | 0.000926s | 0.000926s | byte equality observed |
| global_resource_test.test | 10 | 0.000955s | 0.000946s | 0.000969s | byte equality observed |
| hub_api_test.test | 8 | 0.002407s | 0.002175s | 0.002142s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000941s | 0.000931s | 0.000936s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.068800s | 0.063280s | 0.061497s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001042s | 0.001071s | 0.000992s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000995s | 0.000994s | 0.000997s | byte equality observed |
| hub_sort_test.test | 1 | 0.434927s | 0.432426s | 0.421739s | byte equality observed |
| hub_stability_test.test | 10 | 0.001176s | 0.001159s | 0.001164s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000940s | 0.000945s | 0.000944s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000969s | 0.000967s | 0.000965s | byte equality observed |
| is_constructible_test.test | 10 | 0.000452s | 0.000451s | 0.000913s | byte equality observed |
| list_test.test | 2 | 0.017360s | 0.017633s | 0.017553s | byte equality observed |
| map_test.test | 3 | 0.007676s | 0.007662s | 0.007642s | byte equality observed |
| memory_resource_test.test | 10 | 0.000952s | 0.000953s | 0.000945s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000960s | 0.000963s | 0.000963s | byte equality observed |
| nest_api_test.test | 10 | 0.001550s | 0.001572s | 0.001614s | byte equality observed |
| nest_test.test | 10 | 0.000971s | 0.000979s | 0.000993s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001387s | 0.001393s | 0.001424s | byte equality observed |
| node_allocator_test.test | 3 | 0.007014s | 0.006985s | 0.007101s | byte equality observed |
| node_handle_test.test | 10 | 0.000948s | 0.000947s | 0.000974s | byte equality observed |
| null_iterators_test.test | 10 | 0.000945s | 0.000941s | 0.000947s | byte equality observed |
| pair_test.test | 10 | 0.000935s | 0.000921s | 0.000952s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000920s | 0.000923s | 0.000930s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000916s | 0.000920s | 0.000919s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000920s | 0.000908s | 0.000925s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000917s | 0.000913s | 0.000931s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000917s | 0.000919s | 0.000921s | byte equality observed |
| pmr_list_test.test | 10 | 0.000918s | 0.000928s | 0.000920s | byte equality observed |
| pmr_map_test.test | 10 | 0.000923s | 0.000924s | 0.000933s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000925s | 0.000913s | 0.000919s | byte equality observed |
| pmr_set_test.test | 10 | 0.000934s | 0.000920s | 0.000918s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000929s | 0.000918s | 0.000934s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000917s | 0.000916s | 0.000927s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000927s | 0.000940s | 0.000966s | byte equality observed |
| pmr_string_test.test | 10 | 0.000455s | 0.000451s | 0.000933s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000444s | 0.000454s | 0.000978s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000981s | 0.001016s | 0.000980s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001007s | 0.000991s | 0.000990s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000995s | 0.000970s | 0.000975s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000996s | 0.001018s | 0.000957s | byte equality observed |
| segtor_options_test.test | 10 | 0.000983s | 0.001010s | 0.001002s | byte equality observed |
| segtor_test.test | 1 | 0.407090s | 0.382683s | 0.376698s | byte equality observed |
| set_test.test | 2 | 0.010750s | 0.009624s | 0.010962s | byte equality observed |
| slist_test.test | 2 | 0.016826s | 0.017006s | 0.017016s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001031s | 0.001012s | 0.001035s | byte equality observed |
| small_vector_test.test | 6 | 0.002127s | 0.001878s | 0.003546s | byte equality observed |
| stable_vector_test.test | 1 | 0.025107s | 0.025335s | 0.026460s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001004s | 0.000969s | 0.001004s | byte equality observed |
| static_vector_test.test | 10 | 0.001248s | 0.001182s | 0.001242s | byte equality observed |
| string_options_test.test | 10 | 0.000971s | 0.000982s | 0.000966s | byte equality observed |
| string_test.test | 2 | 0.010717s | 0.011695s | 0.011328s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000935s | 0.000941s | 0.000930s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000973s | 0.000976s | 0.000974s | byte equality observed |
| throw_exception_test.test | 10 | 0.000906s | 0.000926s | 0.000919s | byte equality observed |
| tree_test.test | 10 | 0.000912s | 0.000939s | 0.000932s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000973s | 0.000998s | 0.000993s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000908s | 0.000924s | 0.000930s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000430s | 0.000449s | 0.000920s | byte equality observed |
| vector_options_test.test | 10 | 0.001059s | 0.001075s | 0.001069s | byte equality observed |
| vector_test.test | 4 | 0.003484s | 0.003391s | 0.004831s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
