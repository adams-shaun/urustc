# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.482142 | 27.205459 | 25.483597 | 0.005318 | 0.004632 | 0.006198 |
| vector_options_test.test | RUN | 0.280147 | 1.218123 | 1.009587 | 0.002036 | 0.001806 | 0.002066 |
| uses_allocator_test.test | RUN | 0.049416 | 0.096743 | 0.127302 | 0.000781 | 0.000781 | 0.001824 |
| uses_allocator_construction_test.test | RUN | 0.142554 | 0.362490 | 0.395692 | 0.001651 | 0.001860 | 0.001954 |
| unsynchronized_pool_resource_test.test | RUN | 0.188200 | 1.095639 | 0.582490 | 0.001817 | 0.001518 | 0.001892 |
| tree_test.test | RUN | 0.794797 | 4.116594 | 3.413937 | 0.001622 | 0.001899 | 0.001902 |
| throw_exception_test.test | RUN | 0.117509 | 0.236808 | 0.279671 | 0.001787 | 0.001726 | 0.001853 |
| synchronized_pool_resource_test.test | RUN | 0.200661 | 1.076447 | 0.572323 | 0.001589 | 0.001922 | 0.001942 |
| string_view_compat_test.test | RUN | 0.321371 | 2.198990 | 1.145129 | 0.001623 | 0.001814 | 0.001914 |
| string_test.test | RUN | 1.502760 | 8.476122 | 6.729592 | 0.012618 | 0.012922 | 0.013378 |
| string_options_test.test | RUN | 0.280146 | 1.742845 | 1.016767 | 0.001891 | 0.001956 | 0.002004 |
| static_vector_test.test | RUN | 1.473417 | 7.188538 | 7.061547 | 0.002350 | 0.002352 | 0.002251 |
| static_vector_options_test.test | RUN | 0.213083 | 0.455023 | 0.568808 | 0.001577 | 0.001777 | 0.001960 |
| stable_vector_test.test | RUN | 3.421998 | 15.287607 | 12.827931 | 0.025619 | 0.024946 | 0.027717 |
| small_vector_test.test | RUN | 2.331459 | 10.581764 | 9.184933 | 0.003487 | 0.002602 | 0.004747 |
| small_vector_options_test.test | RUN | 0.331922 | 1.332553 | 1.216818 | 0.002052 | 0.001856 | 0.001898 |
| slist_test.test | RUN | 1.983156 | 9.360193 | 8.257241 | 0.020751 | 0.019889 | 0.020163 |
| set_test.test | RUN | 2.906813 | 16.905287 | 15.024505 | 0.013069 | 0.011510 | 0.013002 |
| segtor_test.test | RUN | 4.193661 | 18.382991 | 16.368395 | 0.468468 | 0.435142 | 0.405225 |
| segtor_options_test.test | RUN | 0.240511 | 0.559234 | 0.695546 | 0.002190 | 0.001855 | 0.001902 |
| scoped_allocator_usage_test.test | RUN | 0.777964 | 2.773469 | 2.803727 | 0.001918 | 0.001461 | 0.001757 |
| scoped_allocator_adaptor_test.test | RUN | 0.389656 | 0.739328 | 1.136896 | 0.001900 | 0.001346 | 0.001799 |
| resource_adaptor_test.test | RUN | 0.185885 | 0.441663 | 0.499242 | 0.001658 | 0.001493 | 0.001653 |
| polymorphic_allocator_test.test | RUN | 0.154500 | 0.379258 | 0.413273 | 0.001583 | 0.001725 | 0.001434 |
| pmr_vector_test.test | RUN | 0.080721 | 0.144108 | 0.219896 | 0.000811 | 0.000753 | 0.001754 |
| pmr_string_test.test | RUN | 0.166618 | 0.300327 | 0.408852 | 0.000824 | 0.000758 | 0.001788 |
| pmr_stable_vector_test.test | RUN | 0.183202 | 0.475405 | 0.595574 | 0.001716 | 0.001645 | 0.001823 |
| pmr_small_vector_test.test | RUN | 0.097247 | 0.191815 | 0.252998 | 0.001321 | 0.001488 | 0.001863 |
| pmr_slist_test.test | RUN | 0.138275 | 0.621886 | 0.571673 | 0.001823 | 0.001585 | 0.001750 |
| pmr_set_test.test | RUN | 0.147398 | 0.316012 | 0.429535 | 0.001648 | 0.001677 | 0.001784 |
| pmr_nest_test.test | RUN | 0.122511 | 0.228612 | 0.300012 | 0.001541 | 0.001630 | 0.001828 |
| pmr_map_test.test | RUN | 0.150033 | 0.327496 | 0.469657 | 0.001762 | 0.001616 | 0.001830 |
| pmr_list_test.test | RUN | 0.101847 | 0.201128 | 0.285601 | 0.001764 | 0.001727 | 0.001743 |
| pmr_hub_test.test | RUN | 0.149115 | 0.292157 | 0.387768 | 0.001637 | 0.001586 | 0.001662 |
| pmr_flat_set_test.test | RUN | 0.115255 | 0.226396 | 0.297848 | 0.001726 | 0.001519 | 0.002392 |
| pmr_flat_map_test.test | RUN | 0.140338 | 0.260090 | 0.422904 | 0.001782 | 0.001592 | 0.001803 |
| pmr_devector_test.test | RUN | 0.089985 | 0.228963 | 0.271712 | 0.001481 | 0.001344 | 0.001538 |
| pmr_deque_test.test | RUN | 0.089841 | 0.180980 | 0.273399 | 0.001601 | 0.001665 | 0.001695 |
| pair_test.test | RUN | 0.229462 | 0.436324 | 0.570416 | 0.001686 | 0.001716 | 0.001799 |
| null_iterators_test.test | RUN | 0.344857 | 0.853825 | 0.995810 | 0.001692 | 0.001659 | 0.001604 |
| node_handle_test.test | RUN | 0.152842 | 1.031141 | 0.416045 | 0.001505 | 0.002063 | 0.001808 |
| node_allocator_test.test | RUN | 2.226544 | 11.280860 | 9.657671 | 0.008949 | 0.008611 | 0.009162 |
| new_delete_resource_test.test | RUN | 0.191295 | 0.673558 | 0.543081 | 0.002363 | 0.002394 | 0.002273 |
| nest_test.test | RUN | 0.456763 | 3.099544 | 2.035282 | 0.001698 | 0.001842 | 0.001604 |
| nest_api_test.test | RUN | 0.851629 | 5.824590 | 4.058964 | 0.002634 | 0.002545 | 0.002515 |
| monotonic_buffer_resource_test.test | RUN | 0.201233 | 1.181585 | 0.536388 | 0.001738 | 0.001552 | 0.001382 |
| memory_resource_test.test | RUN | 0.124431 | 0.309162 | 0.329832 | 0.002977 | 0.001633 | 0.001499 |
| map_test.test | RUN | 4.005503 | 19.866337 | 19.364149 | 0.011361 | 0.009794 | 0.008551 |
| list_test.test | RUN | 2.109557 | 9.938945 | 8.264654 | 0.020783 | 0.019829 | 0.019097 |
| is_constructible_test.test | RUN | 0.075518 | 0.125285 | 0.182808 | 0.000829 | 0.000826 | 0.001683 |
| insert_vs_emplace_test.test | RUN | 0.238196 | 0.738008 | 1.072869 | 0.001896 | 0.001766 | 0.001853 |
| hub_uses_allocator_test.test | RUN | 0.261335 | 0.657985 | 0.747256 | 0.001860 | 0.001706 | 0.001615 |
| hub_stability_test.test | RUN | 0.537959 | 3.046470 | 2.751747 | 0.002086 | 0.001972 | 0.001568 |
| hub_sort_test.test | RUN | 0.332970 | 1.407588 | 1.273730 | 0.490668 | 0.481680 | 0.459251 |
| hub_pocxx_test.test | RUN | 0.321054 | 1.641713 | 0.911006 | 0.001954 | 0.001724 | 0.001700 |
| hub_new_extended_alignment_test.test | RUN | 0.184245 | 0.537357 | 0.482731 | 0.001817 | 0.001780 | 0.001351 |
| hub_exception_safety_test.test | RUN | 0.701376 | 3.930549 | 2.565577 | 0.080650 | 0.077239 | 0.077818 |
| hub_empty_sort_test.test | RUN | 0.205587 | 0.474385 | 0.572381 | 0.001810 | 0.001692 | 0.001691 |
| hub_api_test.test | RUN | 2.339093 | 16.766253 | 8.771163 | 0.003781 | 0.003412 | 0.003142 |
| global_resource_test.test | RUN | 0.119853 | 0.338443 | 0.302263 | 0.001597 | 0.001831 | 0.001824 |
| flat_tree_test.test | RUN | 3.788534 | 24.984810 | 16.495615 | 0.001782 | 0.001632 | 0.001579 |
| flat_set_test.test | RUN | 4.632862 | 30.973638 | 21.603329 | 0.007380 | 0.006178 | 0.006963 |
| flat_set_adaptor_test.test | RUN | 3.526404 | 27.099682 | 16.767256 | 0.007374 | 0.006307 | 0.007148 |
| flat_map_test.test | RUN | 7.277967 | 45.943868 | 35.785706 | 0.008582 | 0.007456 | 0.007594 |
| flat_map_adaptor_test.test | RUN | 4.895841 | 32.889684 | 25.488705 | 0.007570 | 0.007575 | 0.007037 |
| explicit_inst_vector_test.test | RUN | 0.711222 | 4.535569 | 3.757027 | 0.001803 | 0.001728 | 0.001431 |
| explicit_inst_string_test.test | RUN | 1.063344 | 8.215388 | 5.295867 | 0.002050 | 0.001647 | 0.001744 |
| explicit_inst_static_vector_test.test | RUN | 0.105918 | 0.298557 | 0.342415 | 0.001731 | 0.001622 | 0.003168 |
| explicit_inst_stable_vector_test.test | RUN | 0.644055 | 2.996810 | 2.257648 | 0.001804 | 0.001666 | 0.001589 |
| explicit_inst_small_vector_test.test | RUN | 0.530491 | 2.562642 | 2.201362 | 0.001842 | 0.001824 | 0.001690 |
| explicit_inst_slist_test.test | RUN | 0.419915 | 2.381315 | 1.650516 | 0.001822 | 0.001660 | 0.001701 |
| explicit_inst_set_test.test | RUN | 0.549904 | 2.754417 | 2.261566 | 0.001801 | 0.001663 | 0.002133 |
| explicit_inst_map_test.test | RUN | 0.601057 | 2.894561 | 2.547666 | 0.002785 | 0.001652 | 0.001874 |
| explicit_inst_list_test.test | RUN | 0.138776 | 0.671274 | 0.676860 | 0.002016 | 0.001701 | 0.001868 |
| explicit_inst_flat_set_test.test | RUN | 3.042339 | 20.349875 | 13.113242 | 0.001816 | 0.001945 | 0.001747 |
| explicit_inst_flat_map_test.test | RUN | 3.340905 | 21.408247 | 14.418575 | 0.001692 | 0.001731 | 0.001299 |
| explicit_inst_devector_test.test | RUN | 0.405555 | 2.623965 | 1.783331 | 0.001880 | 0.001434 | 0.001667 |
| explicit_inst_deque_test.test | RUN | 0.483961 | 2.739869 | 2.000680 | 0.001883 | 0.001720 | 0.001810 |
| devector_test.test | RUN | 6.341957 | 35.943444 | 23.926813 | 0.003432 | 0.003602 | 0.004152 |
| devector_options_test.test | RUN | 0.304687 | 1.525362 | 1.027558 | 0.002110 | 0.001820 | 0.002014 |
| deque_test.test | RUN | 4.242690 | 18.060045 | 16.587742 | 0.370281 | 0.342749 | 0.343826 |
| deque_options_test.test | RUN | 0.234155 | 0.606139 | 0.671587 | 0.001920 | 0.001826 | 0.001770 |
| copy_move_algo_test.test | RUN | 0.200134 | 0.674160 | 0.557759 | 0.001989 | 0.001688 | 0.001563 |
| common_iterator_test.test | RUN | 0.017601 | 0.038109 | 0.041729 | 0.000762 | 0.000568 | 0.001644 |
| boost_iterator_comp_test.test | RUN | 0.293254 | 0.819023 | 0.984231 | 0.001716 | 0.001764 | 0.001672 |
| allocator_traits_test.test | RUN | 0.178574 | 0.359336 | 0.376565 | 0.001446 | 0.001772 | 0.001507 |
| alloc_full_test.test | RUN | 0.188633 | 0.761727 | 0.655986 | 0.004276 | 0.004105 | 0.004076 |
| alloc_basic_test.test | RUN | 0.163993 | 0.544408 | 0.481943 | 0.001778 | 0.001776 | 0.001754 |
| adaptive_pool_test.test | RUN | 1.685159 | 12.219991 | 8.977593 | 0.008294 | 0.007758 | 0.011606 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.994×, 0.980× | 0.989× |
| clang | 0.931×† | 0.960×, 0.902× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008371s | 0.008158s | 0.007976s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001004s | 0.001136s | 0.000975s | byte equality observed |
| alloc_full_test.test | 7 | 0.002789s | 0.002900s | 0.002777s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000922s | 0.000965s | 0.000903s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000955s | 0.001015s | 0.000919s | byte equality observed |
| common_iterator_test.test | 10 | 0.000452s | 0.000471s | 0.000911s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001104s | 0.001106s | 0.001017s | byte equality observed |
| deque_options_test.test | 10 | 0.001010s | 0.001023s | 0.000947s | byte equality observed |
| deque_test.test | 1 | 0.383728s | 0.358286s | 0.337743s | byte equality observed |
| devector_options_test.test | 8 | 0.001081s | 0.001175s | 0.000984s | byte equality observed |
| devector_test.test | 4 | 0.002939s | 0.003172s | 0.003853s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000923s | 0.000976s | 0.000879s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000888s | 0.000915s | 0.000870s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000882s | 0.000928s | 0.000867s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000889s | 0.000930s | 0.000861s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000883s | 0.000888s | 0.000847s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000893s | 0.000931s | 0.000861s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000889s | 0.000907s | 0.000851s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000881s | 0.000911s | 0.000863s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000894s | 0.000899s | 0.000856s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000887s | 0.000900s | 0.000865s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000868s | 0.000903s | 0.000851s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000897s | 0.000946s | 0.000855s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000886s | 0.000939s | 0.000861s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.005301s | 0.005130s | 0.004903s | byte equality observed |
| flat_map_test.test | 3 | 0.005920s | 0.005549s | 0.005296s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.005234s | 0.004864s | 0.004673s | byte equality observed |
| flat_set_test.test | 4 | 0.005231s | 0.004811s | 0.004660s | byte equality observed |
| flat_tree_test.test | 10 | 0.000998s | 0.001072s | 0.000917s | byte equality observed |
| global_resource_test.test | 9 | 0.000932s | 0.001176s | 0.000894s | byte equality observed |
| hub_api_test.test | 5 | 0.002207s | 0.002404s | 0.001952s | byte equality observed |
| hub_empty_sort_test.test | 8 | 0.000939s | 0.001014s | 0.000896s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.061089s | 0.062491s | 0.057989s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001012s | 0.001198s | 0.001072s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000959s | 0.001058s | 0.000935s | byte equality observed |
| hub_sort_test.test | 1 | 0.439943s | 0.473641s | 0.416931s | byte equality observed |
| hub_stability_test.test | 10 | 0.001112s | 0.001155s | 0.001111s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000915s | 0.000931s | 0.000866s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000946s | 0.000964s | 0.000902s | byte equality observed |
| is_constructible_test.test | 10 | 0.000421s | 0.000430s | 0.000842s | byte equality observed |
| list_test.test | 2 | 0.013979s | 0.014404s | 0.013624s | byte equality observed |
| map_test.test | 3 | 0.007058s | 0.007330s | 0.006653s | byte equality observed |
| memory_resource_test.test | 10 | 0.001057s | 0.001128s | 0.000935s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000954s | 0.001022s | 0.000891s | byte equality observed |
| nest_api_test.test | 10 | 0.001511s | 0.001666s | 0.001493s | byte equality observed |
| nest_test.test | 10 | 0.000969s | 0.001387s | 0.000941s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001388s | 0.001892s | 0.001354s | byte equality observed |
| node_allocator_test.test | 3 | 0.006658s | 0.007364s | 0.006232s | byte equality observed |
| node_handle_test.test | 10 | 0.001092s | 0.001376s | 0.001000s | byte equality observed |
| null_iterators_test.test | 10 | 0.000981s | 0.001015s | 0.000897s | byte equality observed |
| pair_test.test | 10 | 0.000942s | 0.000970s | 0.000884s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000904s | 0.000953s | 0.000855s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000917s | 0.000965s | 0.000862s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000913s | 0.000934s | 0.000866s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000927s | 0.000974s | 0.000879s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000922s | 0.000926s | 0.000856s | byte equality observed |
| pmr_list_test.test | 10 | 0.000914s | 0.000925s | 0.000867s | byte equality observed |
| pmr_map_test.test | 10 | 0.000905s | 0.000911s | 0.000880s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000919s | 0.000917s | 0.000863s | byte equality observed |
| pmr_set_test.test | 10 | 0.000914s | 0.000953s | 0.000864s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000911s | 0.000941s | 0.000868s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000915s | 0.001032s | 0.000873s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000926s | 0.000958s | 0.000875s | byte equality observed |
| pmr_string_test.test | 10 | 0.000449s | 0.000451s | 0.000876s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000453s | 0.000460s | 0.000877s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001077s | 0.001020s | 0.000936s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000967s | 0.000967s | 0.000925s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000951s | 0.000967s | 0.000936s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000951s | 0.000990s | 0.000930s | byte equality observed |
| segtor_options_test.test | 10 | 0.000975s | 0.000998s | 0.000943s | byte equality observed |
| segtor_test.test | 1 | 0.310832s | 0.288861s | 0.278636s | byte equality observed |
| set_test.test | 2 | 0.009255s | 0.008495s | 0.008950s | byte equality observed |
| slist_test.test | 2 | 0.014271s | 0.014365s | 0.013833s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001211s | 0.001152s | 0.001086s | byte equality observed |
| small_vector_test.test | 6 | 0.001886s | 0.001731s | 0.002967s | byte equality observed |
| stable_vector_test.test | 1 | 0.021819s | 0.023020s | 0.023055s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001131s | 0.001082s | 0.001060s | byte equality observed |
| static_vector_test.test | 10 | 0.001218s | 0.001197s | 0.001187s | byte equality observed |
| string_options_test.test | 10 | 0.000958s | 0.000975s | 0.000952s | byte equality observed |
| string_test.test | 2 | 0.008530s | 0.009263s | 0.008832s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001037s | 0.001070s | 0.000948s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000987s | 0.001002s | 0.000981s | byte equality observed |
| throw_exception_test.test | 10 | 0.000917s | 0.000897s | 0.000896s | byte equality observed |
| tree_test.test | 10 | 0.000919s | 0.000914s | 0.000877s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000963s | 0.001005s | 0.000951s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000905s | 0.000935s | 0.000868s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000427s | 0.000453s | 0.000838s | byte equality observed |
| vector_options_test.test | 9 | 0.001152s | 0.001141s | 0.001007s | byte equality observed |
| vector_test.test | 5 | 0.003089s | 0.003291s | 0.004056s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
