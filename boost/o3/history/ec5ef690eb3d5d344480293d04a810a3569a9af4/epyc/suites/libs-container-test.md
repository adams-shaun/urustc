# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.081902 | 27.873594 | 23.368454 | 0.004236 | 0.004488 | 0.005871 |
| vector_options_test.test | RUN | 0.276628 | 1.193131 | 0.932300 | 0.001915 | 0.001796 | 0.001926 |
| uses_allocator_test.test | RUN | 0.045091 | 0.100919 | 0.122852 | 0.000535 | 0.000711 | 0.001798 |
| uses_allocator_construction_test.test | RUN | 0.145816 | 0.371160 | 0.381687 | 0.001803 | 0.001768 | 0.001712 |
| unsynchronized_pool_resource_test.test | RUN | 0.184113 | 1.133869 | 0.557034 | 0.001702 | 0.002010 | 0.001794 |
| tree_test.test | RUN | 0.759653 | 4.328261 | 3.203508 | 0.001390 | 0.001823 | 0.001736 |
| throw_exception_test.test | RUN | 0.107467 | 0.240976 | 0.282181 | 0.001480 | 0.001774 | 0.001762 |
| synchronized_pool_resource_test.test | RUN | 0.191111 | 1.134336 | 0.561904 | 0.001689 | 0.001987 | 0.001679 |
| string_view_compat_test.test | RUN | 0.323892 | 2.320927 | 1.040327 | 0.001350 | 0.001869 | 0.001707 |
| string_test.test | RUN | 1.459689 | 8.772440 | 6.258702 | 0.011557 | 0.012087 | 0.012769 |
| string_options_test.test | RUN | 0.250017 | 1.792263 | 0.825810 | 0.001785 | 0.001830 | 0.001690 |
| static_vector_test.test | RUN | 1.310829 | 7.266166 | 6.403879 | 0.002184 | 0.002133 | 0.002259 |
| static_vector_options_test.test | RUN | 0.183594 | 0.492674 | 0.529424 | 0.001689 | 0.001875 | 0.001801 |
| stable_vector_test.test | RUN | 3.061991 | 15.313897 | 11.947865 | 0.023659 | 0.025636 | 0.025176 |
| small_vector_test.test | RUN | 2.040348 | 10.699747 | 8.599808 | 0.002707 | 0.002806 | 0.004368 |
| small_vector_options_test.test | RUN | 0.295924 | 1.251272 | 1.127197 | 0.001717 | 0.001919 | 0.001982 |
| slist_test.test | RUN | 1.761256 | 9.610683 | 7.733730 | 0.019437 | 0.020183 | 0.019876 |
| set_test.test | RUN | 2.554259 | 18.181348 | 13.974479 | 0.011575 | 0.011696 | 0.012514 |
| segtor_test.test | RUN | 3.836427 | 19.404516 | 15.336523 | 0.476214 | 0.429247 | 0.440978 |
| segtor_options_test.test | RUN | 0.192443 | 0.561200 | 0.628441 | 0.001799 | 0.001970 | 0.001780 |
| scoped_allocator_usage_test.test | RUN | 0.672713 | 2.826268 | 2.594502 | 0.001564 | 0.001720 | 0.001712 |
| scoped_allocator_adaptor_test.test | RUN | 0.323898 | 0.759001 | 1.092306 | 0.001817 | 0.001808 | 0.001646 |
| resource_adaptor_test.test | RUN | 0.154071 | 0.544467 | 0.445477 | 0.001414 | 0.001826 | 0.001635 |
| polymorphic_allocator_test.test | RUN | 0.125866 | 0.425319 | 0.387038 | 0.001516 | 0.001620 | 0.001622 |
| pmr_vector_test.test | RUN | 0.075053 | 0.150084 | 0.207383 | 0.000581 | 0.000709 | 0.001603 |
| pmr_string_test.test | RUN | 0.147102 | 0.317780 | 0.390768 | 0.000763 | 0.000813 | 0.001566 |
| pmr_stable_vector_test.test | RUN | 0.159995 | 0.519336 | 0.575414 | 0.001603 | 0.001705 | 0.001670 |
| pmr_small_vector_test.test | RUN | 0.088825 | 0.201311 | 0.260679 | 0.001125 | 0.001769 | 0.001639 |
| pmr_slist_test.test | RUN | 0.127928 | 0.645310 | 0.590656 | 0.001598 | 0.001749 | 0.001435 |
| pmr_set_test.test | RUN | 0.134228 | 0.343532 | 0.350569 | 0.001210 | 0.001696 | 0.001545 |
| pmr_nest_test.test | RUN | 0.106949 | 0.244260 | 0.221760 | 0.001295 | 0.001796 | 0.001636 |
| pmr_map_test.test | RUN | 0.147616 | 0.361327 | 0.391088 | 0.001362 | 0.001785 | 0.001787 |
| pmr_list_test.test | RUN | 0.094121 | 0.222360 | 0.292325 | 0.001437 | 0.001657 | 0.001644 |
| pmr_hub_test.test | RUN | 0.134367 | 0.326596 | 0.350368 | 0.001372 | 0.001706 | 0.001603 |
| pmr_flat_set_test.test | RUN | 0.146680 | 0.258769 | 0.287368 | 0.001493 | 0.001756 | 0.001664 |
| pmr_flat_map_test.test | RUN | 0.150676 | 0.283166 | 0.342480 | 0.001404 | 0.001772 | 0.001585 |
| pmr_devector_test.test | RUN | 0.101072 | 0.240742 | 0.255219 | 0.001403 | 0.001494 | 0.001620 |
| pmr_deque_test.test | RUN | 0.080593 | 0.220423 | 0.259873 | 0.001438 | 0.001843 | 0.001649 |
| pair_test.test | RUN | 0.205517 | 0.497923 | 0.600507 | 0.001475 | 0.001781 | 0.001796 |
| null_iterators_test.test | RUN | 0.309070 | 0.945022 | 1.008999 | 0.001618 | 0.001753 | 0.001622 |
| node_handle_test.test | RUN | 0.142191 | 1.109820 | 0.404920 | 0.001557 | 0.001844 | 0.001563 |
| node_allocator_test.test | RUN | 2.061478 | 11.909979 | 9.608154 | 0.008925 | 0.008824 | 0.009048 |
| new_delete_resource_test.test | RUN | 0.172201 | 0.707772 | 0.553617 | 0.002379 | 0.002422 | 0.002326 |
| nest_test.test | RUN | 0.440990 | 3.239274 | 2.006140 | 0.001673 | 0.001971 | 0.001810 |
| nest_api_test.test | RUN | 0.796184 | 5.991939 | 4.092163 | 0.002527 | 0.002617 | 0.002464 |
| monotonic_buffer_resource_test.test | RUN | 0.184359 | 1.214427 | 0.599023 | 0.001449 | 0.001731 | 0.001668 |
| memory_resource_test.test | RUN | 0.107779 | 0.329775 | 0.336401 | 0.001670 | 0.001792 | 0.001802 |
| map_test.test | RUN | 3.859511 | 20.594109 | 19.911244 | 0.009086 | 0.009691 | 0.009782 |
| list_test.test | RUN | 2.050515 | 10.378608 | 8.263602 | 0.019757 | 0.019748 | 0.020005 |
| is_constructible_test.test | RUN | 0.072826 | 0.120984 | 0.185319 | 0.000827 | 0.000804 | 0.001702 |
| insert_vs_emplace_test.test | RUN | 0.223940 | 0.806667 | 1.099408 | 0.001692 | 0.001914 | 0.001930 |
| hub_uses_allocator_test.test | RUN | 0.238029 | 0.703969 | 0.750591 | 0.001760 | 0.001872 | 0.001797 |
| hub_stability_test.test | RUN | 0.491261 | 3.288392 | 2.799593 | 0.001788 | 0.002195 | 0.003385 |
| hub_sort_test.test | RUN | 0.305470 | 1.519468 | 1.361031 | 0.480307 | 0.492891 | 0.477159 |
| hub_pocxx_test.test | RUN | 0.271303 | 1.726323 | 0.957045 | 0.001532 | 0.001814 | 0.001582 |
| hub_new_extended_alignment_test.test | RUN | 0.161102 | 0.540350 | 0.542263 | 0.001454 | 0.001948 | 0.001428 |
| hub_exception_safety_test.test | RUN | 0.691399 | 4.175642 | 2.841636 | 0.076454 | 0.078637 | 0.079485 |
| hub_empty_sort_test.test | RUN | 0.180438 | 0.484877 | 0.592556 | 0.001515 | 0.001778 | 0.001681 |
| hub_api_test.test | RUN | 2.138739 | 17.525577 | 8.997850 | 0.003318 | 0.003416 | 0.003330 |
| global_resource_test.test | RUN | 0.115385 | 0.342179 | 0.315288 | 0.003345 | 0.001725 | 0.001772 |
| flat_tree_test.test | RUN | 3.569276 | 25.869874 | 17.217855 | 0.001710 | 0.001675 | 0.001655 |
| flat_set_test.test | RUN | 4.350660 | 31.737613 | 22.001789 | 0.007313 | 0.006391 | 0.007206 |
| flat_set_adaptor_test.test | RUN | 3.330525 | 27.570951 | 17.068106 | 0.007141 | 0.007012 | 0.006592 |
| flat_map_test.test | RUN | 6.868888 | 47.042244 | 35.071484 | 0.008242 | 0.008009 | 0.007648 |
| flat_map_adaptor_test.test | RUN | 4.469678 | 33.754313 | 24.595602 | 0.007735 | 0.007465 | 0.007301 |
| explicit_inst_vector_test.test | RUN | 0.701882 | 4.541437 | 3.521421 | 0.001663 | 0.001694 | 0.001547 |
| explicit_inst_string_test.test | RUN | 0.996881 | 8.322143 | 4.896743 | 0.001940 | 0.001886 | 0.001564 |
| explicit_inst_static_vector_test.test | RUN | 0.095502 | 0.315597 | 0.338616 | 0.001602 | 0.001951 | 0.001556 |
| explicit_inst_stable_vector_test.test | RUN | 0.597085 | 2.980507 | 2.276859 | 0.001652 | 0.001612 | 0.001628 |
| explicit_inst_small_vector_test.test | RUN | 0.471242 | 2.713197 | 2.134862 | 0.001572 | 0.002126 | 0.001554 |
| explicit_inst_slist_test.test | RUN | 0.389093 | 2.485755 | 1.564564 | 0.001674 | 0.001934 | 0.001532 |
| explicit_inst_set_test.test | RUN | 0.524447 | 2.948126 | 1.914721 | 0.001670 | 0.001798 | 0.001710 |
| explicit_inst_map_test.test | RUN | 0.557466 | 3.027100 | 2.139746 | 0.001691 | 0.001787 | 0.001596 |
| explicit_inst_list_test.test | RUN | 0.133438 | 0.673321 | 0.533770 | 0.001626 | 0.001810 | 0.001567 |
| explicit_inst_flat_set_test.test | RUN | 2.868945 | 20.724115 | 12.655548 | 0.001724 | 0.001764 | 0.001597 |
| explicit_inst_flat_map_test.test | RUN | 3.204305 | 21.840507 | 14.078399 | 0.001618 | 0.001603 | 0.001364 |
| explicit_inst_devector_test.test | RUN | 0.414589 | 2.594002 | 1.765688 | 0.001371 | 0.001760 | 0.001512 |
| explicit_inst_deque_test.test | RUN | 0.438253 | 2.879752 | 1.882354 | 0.001805 | 0.001759 | 0.001295 |
| devector_test.test | RUN | 5.547089 | 34.817967 | 23.263918 | 0.003238 | 0.003247 | 0.003871 |
| devector_options_test.test | RUN | 0.266611 | 1.501299 | 1.050537 | 0.001916 | 0.001980 | 0.001926 |
| deque_test.test | RUN | 3.964058 | 20.472189 | 16.305851 | 0.386634 | 0.359201 | 0.335770 |
| deque_options_test.test | RUN | 0.202880 | 0.598939 | 0.675575 | 0.001826 | 0.001828 | 0.001715 |
| copy_move_algo_test.test | RUN | 0.180193 | 0.652768 | 0.606872 | 0.001800 | 0.001482 | 0.001553 |
| common_iterator_test.test | RUN | 0.015460 | 0.038853 | 0.042641 | 0.000749 | 0.000711 | 0.001631 |
| boost_iterator_comp_test.test | RUN | 0.284941 | 0.803343 | 0.941133 | 0.001878 | 0.001728 | 0.001642 |
| allocator_traits_test.test | RUN | 0.175403 | 0.354658 | 0.435386 | 0.001493 | 0.001706 | 0.001668 |
| alloc_full_test.test | RUN | 0.176437 | 0.746517 | 0.637313 | 0.004020 | 0.003760 | 0.003989 |
| alloc_basic_test.test | RUN | 0.154281 | 0.533521 | 0.464408 | 0.001517 | 0.001631 | 0.001692 |
| adaptive_pool_test.test | RUN | 2.130946 | 8.762776 | 9.329870 | 0.011399 | 0.007513 | 0.011568 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.978×, 0.997× | 1.028× |
| clang | 0.951×† | 0.979×, 0.923× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.007957s | 0.007594s | 0.008377s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000946s | 0.000944s | 0.000971s | byte equality observed |
| alloc_full_test.test | 8 | 0.002607s | 0.002713s | 0.002830s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000908s | 0.000904s | 0.000918s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000916s | 0.000914s | 0.000919s | byte equality observed |
| common_iterator_test.test | 10 | 0.000432s | 0.000433s | 0.000902s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001071s | 0.001007s | 0.001012s | byte equality observed |
| deque_options_test.test | 10 | 0.000955s | 0.000953s | 0.000998s | byte equality observed |
| deque_test.test | 1 | 0.371830s | 0.379876s | 0.327198s | byte equality observed |
| devector_options_test.test | 10 | 0.001023s | 0.001015s | 0.001003s | byte equality observed |
| devector_test.test | 5 | 0.002709s | 0.002828s | 0.003564s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000857s | 0.000881s | 0.000883s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000852s | 0.000866s | 0.000858s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000878s | 0.000888s | 0.000875s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000866s | 0.000871s | 0.000871s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000872s | 0.000860s | 0.000854s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000865s | 0.000864s | 0.000878s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000873s | 0.000882s | 0.000852s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000867s | 0.000872s | 0.000860s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000849s | 0.000854s | 0.000874s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000866s | 0.000855s | 0.000871s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000849s | 0.000851s | 0.000852s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000870s | 0.000886s | 0.000848s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000866s | 0.000867s | 0.000868s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005037s | 0.004805s | 0.004854s | byte equality observed |
| flat_map_test.test | 4 | 0.005548s | 0.005158s | 0.004982s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.004817s | 0.004554s | 0.004630s | byte equality observed |
| flat_set_test.test | 4 | 0.004815s | 0.004344s | 0.004746s | byte equality observed |
| flat_tree_test.test | 10 | 0.000882s | 0.000905s | 0.000881s | byte equality observed |
| global_resource_test.test | 10 | 0.000904s | 0.000927s | 0.000904s | byte equality observed |
| hub_api_test.test | 9 | 0.002078s | 0.001980s | 0.001987s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000881s | 0.000864s | 0.000877s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.060449s | 0.060061s | 0.059875s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000989s | 0.000932s | 0.000899s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000944s | 0.000888s | 0.000909s | byte equality observed |
| hub_sort_test.test | 1 | 0.420481s | 0.429121s | 0.412712s | byte equality observed |
| hub_stability_test.test | 10 | 0.001064s | 0.001079s | 0.001215s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000871s | 0.000877s | 0.000946s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000914s | 0.000914s | 0.000899s | byte equality observed |
| is_constructible_test.test | 10 | 0.000401s | 0.000433s | 0.000867s | byte equality observed |
| list_test.test | 2 | 0.013151s | 0.013340s | 0.013713s | byte equality observed |
| map_test.test | 3 | 0.006529s | 0.006632s | 0.006807s | byte equality observed |
| memory_resource_test.test | 10 | 0.000891s | 0.000931s | 0.000979s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000886s | 0.000938s | 0.000939s | byte equality observed |
| nest_api_test.test | 10 | 0.001423s | 0.001465s | 0.001488s | byte equality observed |
| nest_test.test | 10 | 0.000922s | 0.000949s | 0.000915s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001312s | 0.001340s | 0.001382s | byte equality observed |
| node_allocator_test.test | 4 | 0.006012s | 0.006002s | 0.006314s | byte equality observed |
| node_handle_test.test | 10 | 0.000947s | 0.000925s | 0.000974s | byte equality observed |
| null_iterators_test.test | 10 | 0.000877s | 0.000874s | 0.000868s | byte equality observed |
| pair_test.test | 10 | 0.000865s | 0.000869s | 0.000872s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000844s | 0.000874s | 0.000894s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000863s | 0.000873s | 0.000888s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000853s | 0.000868s | 0.000896s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000851s | 0.000861s | 0.000876s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000857s | 0.000879s | 0.000869s | byte equality observed |
| pmr_list_test.test | 10 | 0.000851s | 0.000867s | 0.000878s | byte equality observed |
| pmr_map_test.test | 10 | 0.000851s | 0.000869s | 0.000883s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000851s | 0.000856s | 0.000878s | byte equality observed |
| pmr_set_test.test | 10 | 0.000857s | 0.000846s | 0.000884s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000849s | 0.000856s | 0.000909s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000844s | 0.000869s | 0.000881s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000853s | 0.000886s | 0.000900s | byte equality observed |
| pmr_string_test.test | 10 | 0.000416s | 0.000416s | 0.000900s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000419s | 0.000400s | 0.000861s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000940s | 0.000946s | 0.000899s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000901s | 0.000937s | 0.000921s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000914s | 0.000957s | 0.000925s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000919s | 0.000941s | 0.000909s | byte equality observed |
| segtor_options_test.test | 10 | 0.000959s | 0.000961s | 0.000925s | byte equality observed |
| segtor_test.test | 1 | 0.298568s | 0.283390s | 0.274040s | byte equality observed |
| set_test.test | 3 | 0.008816s | 0.008228s | 0.008688s | byte equality observed |
| slist_test.test | 2 | 0.013551s | 0.013323s | 0.013415s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000993s | 0.001125s | 0.000965s | byte equality observed |
| small_vector_test.test | 7 | 0.001734s | 0.001661s | 0.002826s | byte equality observed |
| stable_vector_test.test | 1 | 0.021317s | 0.021644s | 0.022172s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000988s | 0.000993s | 0.000960s | byte equality observed |
| static_vector_test.test | 10 | 0.001185s | 0.001128s | 0.001168s | byte equality observed |
| string_options_test.test | 10 | 0.000935s | 0.000934s | 0.000903s | byte equality observed |
| string_test.test | 3 | 0.008187s | 0.008880s | 0.008598s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000902s | 0.000900s | 0.000901s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000936s | 0.000949s | 0.000921s | byte equality observed |
| throw_exception_test.test | 10 | 0.000866s | 0.000911s | 0.000870s | byte equality observed |
| tree_test.test | 10 | 0.000869s | 0.000901s | 0.000864s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000935s | 0.000947s | 0.000930s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000853s | 0.000874s | 0.000889s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000420s | 0.000425s | 0.000866s | byte equality observed |
| vector_options_test.test | 10 | 0.000994s | 0.001050s | 0.001038s | byte equality observed |
| vector_test.test | 5 | 0.002859s | 0.003204s | 0.003989s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
