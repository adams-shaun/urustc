# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.419210 | 40.328187 | 33.144454 | 0.006770 | 0.006152 | 0.008881 |
| vector_options_test.test | RUN | 0.391563 | 1.766041 | 1.360372 | 0.002088 | 0.001932 | 0.001891 |
| uses_allocator_test.test | RUN | 0.063766 | 0.140867 | 0.173416 | 0.000638 | 0.000719 | 0.001637 |
| uses_allocator_construction_test.test | RUN | 0.189948 | 0.534553 | 0.619030 | 0.001664 | 0.001696 | 0.001593 |
| unsynchronized_pool_resource_test.test | RUN | 0.257607 | 1.650185 | 0.776076 | 0.001611 | 0.001913 | 0.001762 |
| tree_test.test | RUN | 1.138678 | 6.066857 | 4.539590 | 0.001599 | 0.001802 | 0.001641 |
| throw_exception_test.test | RUN | 0.140241 | 0.340112 | 0.395660 | 0.001681 | 0.001601 | 0.001664 |
| synchronized_pool_resource_test.test | RUN | 0.259587 | 1.645649 | 0.795105 | 0.001815 | 0.001800 | 0.001752 |
| string_view_compat_test.test | RUN | 0.457493 | 3.354743 | 1.535977 | 0.001549 | 0.001818 | 0.001718 |
| string_test.test | RUN | 2.251717 | 12.793012 | 8.841990 | 0.018775 | 0.017639 | 0.018506 |
| string_options_test.test | RUN | 0.380728 | 2.730007 | 1.362564 | 0.001924 | 0.001837 | 0.001748 |
| static_vector_test.test | RUN | 2.111763 | 10.525382 | 8.925847 | 0.002458 | 0.002385 | 0.002374 |
| static_vector_options_test.test | RUN | 0.251476 | 0.699506 | 0.749953 | 0.001891 | 0.001806 | 0.001845 |
| stable_vector_test.test | RUN | 5.071818 | 22.341546 | 17.114366 | 0.041594 | 0.040612 | 0.043857 |
| small_vector_test.test | RUN | 3.363213 | 15.474980 | 12.451275 | 0.004149 | 0.003738 | 0.006416 |
| small_vector_options_test.test | RUN | 0.441274 | 1.829373 | 1.529483 | 0.001912 | 0.001979 | 0.001870 |
| slist_test.test | RUN | 2.849014 | 13.966891 | 11.091283 | 0.031426 | 0.031056 | 0.029894 |
| set_test.test | RUN | 4.131298 | 25.816267 | 19.866700 | 0.018722 | 0.017628 | 0.018230 |
| segtor_test.test | RUN | 6.331474 | 28.465787 | 22.366035 | 0.735488 | 0.664439 | 0.730929 |
| segtor_options_test.test | RUN | 0.297894 | 0.819204 | 0.983213 | 0.001772 | 0.001750 | 0.001778 |
| scoped_allocator_usage_test.test | RUN | 0.991162 | 4.236609 | 3.706918 | 0.001604 | 0.001768 | 0.001720 |
| scoped_allocator_adaptor_test.test | RUN | 0.471813 | 1.125345 | 1.552622 | 0.001660 | 0.001764 | 0.001708 |
| resource_adaptor_test.test | RUN | 0.226613 | 0.688857 | 0.709765 | 0.001536 | 0.001797 | 0.001726 |
| polymorphic_allocator_test.test | RUN | 0.186695 | 0.558388 | 0.575751 | 0.001777 | 0.001807 | 0.001654 |
| pmr_vector_test.test | RUN | 0.104781 | 0.210338 | 0.286153 | 0.000679 | 0.000664 | 0.001697 |
| pmr_string_test.test | RUN | 0.205625 | 0.441147 | 0.590290 | 0.000754 | 0.000809 | 0.001702 |
| pmr_stable_vector_test.test | RUN | 0.244547 | 0.725297 | 0.800704 | 0.001678 | 0.001595 | 0.001616 |
| pmr_small_vector_test.test | RUN | 0.125730 | 0.288227 | 0.387889 | 0.001532 | 0.001668 | 0.001658 |
| pmr_slist_test.test | RUN | 0.189017 | 0.986344 | 0.829340 | 0.001602 | 0.001656 | 0.001444 |
| pmr_set_test.test | RUN | 0.198200 | 0.489999 | 0.603890 | 0.001361 | 0.001785 | 0.001704 |
| pmr_nest_test.test | RUN | 0.153113 | 0.338113 | 0.412489 | 0.001737 | 0.001647 | 0.001599 |
| pmr_map_test.test | RUN | 0.208462 | 0.502825 | 0.608497 | 0.001386 | 0.001723 | 0.001608 |
| pmr_list_test.test | RUN | 0.138596 | 0.311050 | 0.393837 | 0.001558 | 0.001533 | 0.001630 |
| pmr_hub_test.test | RUN | 0.190390 | 0.437096 | 0.507831 | 0.001558 | 0.001575 | 0.001664 |
| pmr_flat_set_test.test | RUN | 0.149025 | 0.339462 | 0.459549 | 0.001394 | 0.001679 | 0.001635 |
| pmr_flat_map_test.test | RUN | 0.178572 | 0.384426 | 0.493315 | 0.001446 | 0.001476 | 0.001740 |
| pmr_devector_test.test | RUN | 0.121880 | 0.342159 | 0.405212 | 0.001521 | 0.001685 | 0.001679 |
| pmr_deque_test.test | RUN | 0.119197 | 0.282056 | 0.357963 | 0.001440 | 0.001767 | 0.001545 |
| pair_test.test | RUN | 0.293704 | 0.669474 | 0.855143 | 0.001708 | 0.001650 | 0.001678 |
| null_iterators_test.test | RUN | 0.458274 | 1.298075 | 1.351310 | 0.001757 | 0.001718 | 0.001725 |
| node_handle_test.test | RUN | 0.212539 | 1.638327 | 0.591379 | 0.001776 | 0.001724 | 0.001656 |
| node_allocator_test.test | RUN | 3.313438 | 17.398744 | 13.647027 | 0.012416 | 0.012481 | 0.012759 |
| new_delete_resource_test.test | RUN | 0.255906 | 1.009010 | 0.793733 | 0.002616 | 0.002452 | 0.002466 |
| nest_test.test | RUN | 0.683755 | 4.779433 | 2.898506 | 0.001802 | 0.001772 | 0.001700 |
| nest_api_test.test | RUN | 1.174239 | 9.065035 | 5.773055 | 0.002991 | 0.003124 | 0.003013 |
| monotonic_buffer_resource_test.test | RUN | 0.262757 | 1.786901 | 0.813266 | 0.001735 | 0.001779 | 0.001782 |
| memory_resource_test.test | RUN | 0.151846 | 0.504236 | 0.479271 | 0.001663 | 0.001662 | 0.001698 |
| map_test.test | RUN | 5.927004 | 29.209688 | 28.770357 | 0.014998 | 0.014109 | 0.013533 |
| list_test.test | RUN | 3.144965 | 15.073258 | 11.823769 | 0.030741 | 0.030204 | 0.030114 |
| is_constructible_test.test | RUN | 0.092767 | 0.182753 | 0.256725 | 0.000791 | 0.000762 | 0.001632 |
| insert_vs_emplace_test.test | RUN | 0.312587 | 1.159417 | 1.602805 | 0.001742 | 0.001719 | 0.001788 |
| hub_uses_allocator_test.test | RUN | 0.330616 | 1.009915 | 1.018372 | 0.001752 | 0.001738 | 0.001729 |
| hub_stability_test.test | RUN | 0.721210 | 4.778291 | 3.973215 | 0.001988 | 0.002037 | 0.002096 |
| hub_sort_test.test | RUN | 0.456593 | 2.184220 | 1.902410 | 0.735990 | 0.750860 | 0.705868 |
| hub_pocxx_test.test | RUN | 0.395856 | 2.560339 | 1.377853 | 0.001645 | 0.001866 | 0.001765 |
| hub_new_extended_alignment_test.test | RUN | 0.233500 | 0.764830 | 0.723017 | 0.001634 | 0.001733 | 0.001666 |
| hub_exception_safety_test.test | RUN | 1.034248 | 6.049867 | 3.999581 | 0.104563 | 0.102897 | 0.102666 |
| hub_empty_sort_test.test | RUN | 0.257817 | 0.698388 | 0.832411 | 0.001737 | 0.001742 | 0.001676 |
| hub_api_test.test | RUN | 3.223894 | 24.172260 | 12.827275 | 0.004753 | 0.004340 | 0.004248 |
| global_resource_test.test | RUN | 0.144839 | 0.476447 | 0.424955 | 0.001755 | 0.001878 | 0.001706 |
| flat_tree_test.test | RUN | 5.701362 | 37.563302 | 24.334124 | 0.001704 | 0.001838 | 0.001634 |
| flat_set_test.test | RUN | 7.009807 | 47.406408 | 31.802103 | 0.010340 | 0.008469 | 0.009802 |
| flat_set_adaptor_test.test | RUN | 5.322368 | 41.827415 | 24.965546 | 0.010320 | 0.009457 | 0.010041 |
| flat_map_test.test | RUN | 11.123258 | 70.473348 | 51.678856 | 0.012051 | 0.011281 | 0.010704 |
| flat_map_adaptor_test.test | RUN | 7.394217 | 51.446141 | 36.305817 | 0.010780 | 0.010249 | 0.010436 |
| explicit_inst_vector_test.test | RUN | 1.092582 | 7.020955 | 5.605685 | 0.001753 | 0.001715 | 0.001634 |
| explicit_inst_string_test.test | RUN | 1.595664 | 12.338107 | 7.750775 | 0.001700 | 0.001711 | 0.001663 |
| explicit_inst_static_vector_test.test | RUN | 0.138311 | 0.442593 | 0.530585 | 0.001642 | 0.001734 | 0.001629 |
| explicit_inst_stable_vector_test.test | RUN | 0.921807 | 4.443261 | 3.519758 | 0.001601 | 0.001740 | 0.001702 |
| explicit_inst_small_vector_test.test | RUN | 0.743928 | 3.992599 | 3.140368 | 0.001618 | 0.001804 | 0.001565 |
| explicit_inst_slist_test.test | RUN | 0.564154 | 3.640602 | 2.473265 | 0.001696 | 0.001672 | 0.001631 |
| explicit_inst_set_test.test | RUN | 0.772507 | 4.165285 | 2.849150 | 0.001688 | 0.001771 | 0.001639 |
| explicit_inst_map_test.test | RUN | 0.839306 | 4.388271 | 3.109911 | 0.001656 | 0.001545 | 0.001615 |
| explicit_inst_list_test.test | RUN | 0.194013 | 1.017025 | 0.803414 | 0.001650 | 0.001686 | 0.001677 |
| explicit_inst_flat_set_test.test | RUN | 4.611259 | 31.822983 | 19.068999 | 0.001651 | 0.001822 | 0.001622 |
| explicit_inst_flat_map_test.test | RUN | 5.053250 | 33.224426 | 21.360388 | 0.001686 | 0.001710 | 0.001689 |
| explicit_inst_devector_test.test | RUN | 0.617699 | 4.004287 | 2.659364 | 0.001678 | 0.001703 | 0.001681 |
| explicit_inst_deque_test.test | RUN | 0.627305 | 4.290202 | 2.878121 | 0.001816 | 0.001754 | 0.001656 |
| devector_test.test | RUN | 9.226612 | 50.624128 | 37.107618 | 0.004354 | 0.004092 | 0.005905 |
| devector_options_test.test | RUN | 0.405338 | 2.355567 | 1.453021 | 0.002222 | 0.002006 | 0.001926 |
| deque_test.test | RUN | 6.221262 | 30.459188 | 23.230740 | 0.494366 | 0.415463 | 0.520590 |
| deque_options_test.test | RUN | 0.290077 | 0.834374 | 1.004714 | 0.001828 | 0.001807 | 0.001794 |
| copy_move_algo_test.test | RUN | 0.273898 | 1.029882 | 0.931355 | 0.002206 | 0.001910 | 0.001992 |
| common_iterator_test.test | RUN | 0.019537 | 0.052224 | 0.049001 | 0.000708 | 0.000753 | 0.001574 |
| boost_iterator_comp_test.test | RUN | 0.390266 | 1.222743 | 1.358230 | 0.001763 | 0.001819 | 0.001758 |
| allocator_traits_test.test | RUN | 0.227440 | 0.529182 | 0.651820 | 0.001761 | 0.001670 | 0.001701 |
| alloc_full_test.test | RUN | 0.253000 | 1.134543 | 0.958201 | 0.005241 | 0.005210 | 0.005185 |
| alloc_basic_test.test | RUN | 0.217700 | 0.813286 | 0.711551 | 0.001608 | 0.001828 | 0.001578 |
| adaptive_pool_test.test | RUN | 2.595227 | 12.287520 | 8.977102 | 0.017776 | 0.010809 | 0.011817 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.938× | 0.943×, 0.934× | 1.000× |
| clang | 1.026× | 1.025×, 1.027× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.012157s | 0.011070s | 0.011974s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001071s | 0.001061s | 0.001085s | byte equality observed |
| alloc_full_test.test | 6 | 0.003597s | 0.003621s | 0.003850s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001010s | 0.000993s | 0.000988s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001037s | 0.001042s | 0.001058s | byte equality observed |
| common_iterator_test.test | 10 | 0.000475s | 0.000501s | 0.001005s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001519s | 0.001191s | 0.001317s | byte equality observed |
| deque_options_test.test | 10 | 0.001094s | 0.001078s | 0.001068s | byte equality observed |
| deque_test.test | 1 | 0.517790s | 0.441290s | 0.546323s | byte equality observed |
| devector_options_test.test | 10 | 0.001164s | 0.001163s | 0.001083s | byte equality observed |
| devector_test.test | 4 | 0.003944s | 0.003779s | 0.005485s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000962s | 0.000962s | 0.000924s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000936s | 0.000966s | 0.000895s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000946s | 0.000958s | 0.000898s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000952s | 0.000962s | 0.000902s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000937s | 0.000956s | 0.000905s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000955s | 0.000965s | 0.000921s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000954s | 0.000956s | 0.000923s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000954s | 0.000958s | 0.000923s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000953s | 0.000952s | 0.000930s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000958s | 0.000958s | 0.000927s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000939s | 0.000940s | 0.000902s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000949s | 0.000962s | 0.000905s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000954s | 0.000946s | 0.000899s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007664s | 0.007254s | 0.007243s | byte equality observed |
| flat_map_test.test | 3 | 0.008414s | 0.007838s | 0.007447s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007516s | 0.006871s | 0.007155s | byte equality observed |
| flat_set_test.test | 3 | 0.007482s | 0.006661s | 0.006993s | byte equality observed |
| flat_tree_test.test | 10 | 0.000982s | 0.000996s | 0.000942s | byte equality observed |
| global_resource_test.test | 10 | 0.001015s | 0.001020s | 0.000990s | byte equality observed |
| hub_api_test.test | 6 | 0.003091s | 0.002829s | 0.002750s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000997s | 0.000991s | 0.000981s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.073817s | 0.077533s | 0.074401s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001075s | 0.001119s | 0.001051s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001032s | 0.001108s | 0.001023s | byte equality observed |
| hub_sort_test.test | 1 | 0.596085s | 0.602597s | 0.578941s | byte equality observed |
| hub_stability_test.test | 10 | 0.001317s | 0.001271s | 0.001341s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000996s | 0.000974s | 0.000993s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001034s | 0.001002s | 0.001017s | byte equality observed |
| is_constructible_test.test | 10 | 0.000465s | 0.000430s | 0.000945s | byte equality observed |
| list_test.test | 1 | 0.020557s | 0.020686s | 0.021369s | byte equality observed |
| map_test.test | 2 | 0.010549s | 0.010192s | 0.010017s | byte equality observed |
| memory_resource_test.test | 10 | 0.001026s | 0.001026s | 0.001032s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001022s | 0.001030s | 0.001014s | byte equality observed |
| nest_api_test.test | 9 | 0.002058s | 0.002056s | 0.002059s | byte equality observed |
| nest_test.test | 10 | 0.001044s | 0.001046s | 0.001041s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001517s | 0.001554s | 0.001519s | byte equality observed |
| node_allocator_test.test | 3 | 0.008830s | 0.008928s | 0.008950s | byte equality observed |
| node_handle_test.test | 10 | 0.001030s | 0.001021s | 0.001010s | byte equality observed |
| null_iterators_test.test | 10 | 0.001002s | 0.000983s | 0.001005s | byte equality observed |
| pair_test.test | 10 | 0.001003s | 0.000990s | 0.000986s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000970s | 0.000974s | 0.000971s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000955s | 0.000973s | 0.000992s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000951s | 0.000962s | 0.000954s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000961s | 0.000969s | 0.000953s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000958s | 0.000966s | 0.000954s | byte equality observed |
| pmr_list_test.test | 10 | 0.000952s | 0.000961s | 0.000978s | byte equality observed |
| pmr_map_test.test | 10 | 0.000959s | 0.000974s | 0.000981s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000952s | 0.000955s | 0.000952s | byte equality observed |
| pmr_set_test.test | 10 | 0.000971s | 0.000959s | 0.000958s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000951s | 0.000956s | 0.000973s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000951s | 0.000979s | 0.000940s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000973s | 0.000960s | 0.000970s | byte equality observed |
| pmr_string_test.test | 10 | 0.000457s | 0.000455s | 0.000950s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000456s | 0.000472s | 0.000945s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001009s | 0.001022s | 0.001018s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000994s | 0.001000s | 0.001034s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000999s | 0.000989s | 0.001069s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000987s | 0.000994s | 0.001064s | byte equality observed |
| segtor_options_test.test | 10 | 0.001054s | 0.001052s | 0.001053s | byte equality observed |
| segtor_test.test | 1 | 0.432392s | 0.399144s | 0.455468s | byte equality observed |
| set_test.test | 2 | 0.014614s | 0.012933s | 0.014082s | byte equality observed |
| slist_test.test | 1 | 0.021671s | 0.021406s | 0.021380s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001141s | 0.001100s | 0.001117s | byte equality observed |
| small_vector_test.test | 5 | 0.002421s | 0.002110s | 0.004555s | byte equality observed |
| stable_vector_test.test | 1 | 0.035906s | 0.036598s | 0.037921s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001112s | 0.001054s | 0.001116s | byte equality observed |
| static_vector_test.test | 10 | 0.001377s | 0.001288s | 0.001370s | byte equality observed |
| string_options_test.test | 10 | 0.001025s | 0.001033s | 0.001024s | byte equality observed |
| string_test.test | 2 | 0.013153s | 0.012428s | 0.013243s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000999s | 0.000976s | 0.000990s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001047s | 0.001007s | 0.001019s | byte equality observed |
| throw_exception_test.test | 10 | 0.000933s | 0.000945s | 0.000959s | byte equality observed |
| tree_test.test | 10 | 0.000945s | 0.000936s | 0.000929s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001017s | 0.001009s | 0.001004s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000960s | 0.000948s | 0.000956s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000442s | 0.000427s | 0.000947s | byte equality observed |
| vector_options_test.test | 10 | 0.001146s | 0.001091s | 0.001127s | byte equality observed |
| vector_test.test | 3 | 0.004135s | 0.003996s | 0.006180s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
