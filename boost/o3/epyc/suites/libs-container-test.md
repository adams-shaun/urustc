# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 7.964854 | 41.480234 | 38.336917 | 0.007320 | 0.006784 | 0.009697 |
| vector_options_test.test | RUN | 0.443048 | 2.001372 | 1.731983 | 0.002354 | 0.002400 | 0.001908 |
| uses_allocator_test.test | RUN | 0.079729 | 0.168091 | 0.239265 | 0.000926 | 0.000859 | 0.001885 |
| uses_allocator_construction_test.test | RUN | 0.236014 | 0.616521 | 0.849483 | 0.001906 | 0.001964 | 0.002068 |
| unsynchronized_pool_resource_test.test | RUN | 0.306304 | 1.807805 | 1.021282 | 0.002046 | 0.002166 | 0.002055 |
| tree_test.test | RUN | 1.191660 | 6.299430 | 5.501410 | 0.001956 | 0.002012 | 0.001932 |
| throw_exception_test.test | RUN | 0.166582 | 0.346374 | 0.519155 | 0.001922 | 0.001977 | 0.001956 |
| synchronized_pool_resource_test.test | RUN | 0.313126 | 1.838024 | 1.041158 | 0.002008 | 0.002089 | 0.002056 |
| string_view_compat_test.test | RUN | 0.535658 | 3.602327 | 2.072817 | 0.002029 | 0.002244 | 0.001918 |
| string_test.test | RUN | 2.235840 | 13.548900 | 10.539953 | 0.021439 | 0.020954 | 0.022541 |
| string_options_test.test | RUN | 0.400999 | 2.800960 | 1.775581 | 0.002109 | 0.001922 | 0.001912 |
| static_vector_test.test | RUN | 2.143824 | 11.254655 | 10.221422 | 0.002605 | 0.002756 | 0.002738 |
| static_vector_options_test.test | RUN | 0.296752 | 0.788500 | 1.048708 | 0.002214 | 0.002270 | 0.002220 |
| stable_vector_test.test | RUN | 4.731661 | 22.311237 | 19.233226 | 0.036130 | 0.037160 | 0.038993 |
| small_vector_test.test | RUN | 3.244502 | 15.798936 | 14.040884 | 0.004662 | 0.003306 | 0.006924 |
| small_vector_options_test.test | RUN | 0.463071 | 1.968942 | 1.971018 | 0.002123 | 0.002208 | 0.002156 |
| slist_test.test | RUN | 2.789715 | 14.072651 | 12.733210 | 0.034195 | 0.029417 | 0.033153 |
| set_test.test | RUN | 4.091751 | 26.516121 | 22.583807 | 0.020236 | 0.018679 | 0.019620 |
| segtor_test.test | RUN | 5.953364 | 29.036638 | 25.332011 | 0.986401 | 0.917401 | 0.900219 |
| segtor_options_test.test | RUN | 0.325384 | 0.867777 | 1.190152 | 0.002130 | 0.002152 | 0.002104 |
| scoped_allocator_usage_test.test | RUN | 1.028371 | 4.379004 | 4.414643 | 0.001783 | 0.002022 | 0.001902 |
| scoped_allocator_adaptor_test.test | RUN | 0.558854 | 1.329151 | 2.121229 | 0.002004 | 0.002128 | 0.001966 |
| resource_adaptor_test.test | RUN | 0.274046 | 0.762067 | 0.925723 | 0.001949 | 0.002024 | 0.002010 |
| polymorphic_allocator_test.test | RUN | 0.213144 | 0.624510 | 0.758390 | 0.001890 | 0.002016 | 0.001934 |
| pmr_vector_test.test | RUN | 0.126016 | 0.239096 | 0.443368 | 0.000729 | 0.000883 | 0.001763 |
| pmr_string_test.test | RUN | 0.241247 | 0.498638 | 0.782307 | 0.000796 | 0.000905 | 0.002033 |
| pmr_stable_vector_test.test | RUN | 0.255755 | 0.781881 | 1.073109 | 0.001802 | 0.001914 | 0.001979 |
| pmr_small_vector_test.test | RUN | 0.136910 | 0.327979 | 0.525675 | 0.001774 | 0.001638 | 0.001856 |
| pmr_slist_test.test | RUN | 0.203919 | 0.977373 | 1.019903 | 0.001814 | 0.002104 | 0.001633 |
| pmr_set_test.test | RUN | 0.228335 | 0.555717 | 0.725206 | 0.001802 | 0.001978 | 0.001918 |
| pmr_nest_test.test | RUN | 0.176993 | 0.388883 | 0.530102 | 0.001817 | 0.001930 | 0.001900 |
| pmr_map_test.test | RUN | 0.236007 | 0.581801 | 0.888423 | 0.001758 | 0.001977 | 0.001942 |
| pmr_list_test.test | RUN | 0.158406 | 0.350106 | 0.576726 | 0.001856 | 0.001832 | 0.001911 |
| pmr_hub_test.test | RUN | 0.219102 | 0.501462 | 0.639453 | 0.001840 | 0.001746 | 0.001739 |
| pmr_flat_set_test.test | RUN | 0.168092 | 0.380417 | 0.629030 | 0.001812 | 0.002144 | 0.002008 |
| pmr_flat_map_test.test | RUN | 0.198111 | 0.429941 | 0.627410 | 0.001862 | 0.001623 | 0.001701 |
| pmr_devector_test.test | RUN | 0.135396 | 0.381739 | 0.545397 | 0.002010 | 0.001834 | 0.001747 |
| pmr_deque_test.test | RUN | 0.136036 | 0.319781 | 0.477012 | 0.001592 | 0.001938 | 0.001800 |
| pair_test.test | RUN | 0.366096 | 0.775583 | 1.157362 | 0.001906 | 0.001986 | 0.001944 |
| null_iterators_test.test | RUN | 0.542796 | 1.433130 | 1.845415 | 0.002022 | 0.001840 | 0.001964 |
| node_handle_test.test | RUN | 0.225391 | 1.804525 | 0.758479 | 0.001969 | 0.001879 | 0.001553 |
| node_allocator_test.test | RUN | 3.178115 | 17.414168 | 15.668056 | 0.013277 | 0.013249 | 0.013635 |
| new_delete_resource_test.test | RUN | 0.289572 | 1.058193 | 1.026460 | 0.002674 | 0.002713 | 0.002638 |
| nest_test.test | RUN | 0.703865 | 4.721585 | 3.370305 | 0.002078 | 0.002274 | 0.001729 |
| nest_api_test.test | RUN | 1.181761 | 9.204433 | 6.837751 | 0.003156 | 0.003187 | 0.003133 |
| monotonic_buffer_resource_test.test | RUN | 0.303562 | 1.945361 | 0.852224 | 0.001920 | 0.002013 | 0.002022 |
| memory_resource_test.test | RUN | 0.185994 | 0.563551 | 0.598029 | 0.002034 | 0.002048 | 0.002110 |
| map_test.test | RUN | 5.693117 | 29.583664 | 33.422750 | 0.014467 | 0.013662 | 0.013845 |
| list_test.test | RUN | 3.059118 | 15.250361 | 13.528659 | 0.033297 | 0.034326 | 0.034786 |
| is_constructible_test.test | RUN | 0.118464 | 0.204386 | 0.381050 | 0.000905 | 0.000834 | 0.001957 |
| insert_vs_emplace_test.test | RUN | 0.352089 | 1.232973 | 1.980416 | 0.002104 | 0.002088 | 0.002066 |
| hub_uses_allocator_test.test | RUN | 0.379389 | 1.121162 | 1.500086 | 0.001974 | 0.001939 | 0.002031 |
| hub_stability_test.test | RUN | 0.752289 | 4.922666 | 4.601340 | 0.002360 | 0.002353 | 0.002362 |
| hub_sort_test.test | RUN | 0.480408 | 2.264044 | 2.259566 | 0.646186 | 0.632601 | 0.604104 |
| hub_pocxx_test.test | RUN | 0.449636 | 2.685629 | 1.788472 | 0.001960 | 0.001958 | 0.001868 |
| hub_new_extended_alignment_test.test | RUN | 0.268350 | 0.841165 | 0.946053 | 0.001908 | 0.002120 | 0.001988 |
| hub_exception_safety_test.test | RUN | 1.013662 | 6.139734 | 4.864901 | 0.110397 | 0.110855 | 0.113520 |
| hub_empty_sort_test.test | RUN | 0.299938 | 0.749058 | 1.074368 | 0.001957 | 0.001948 | 0.002058 |
| hub_api_test.test | RUN | 3.198709 | 25.260676 | 14.350803 | 0.004655 | 0.004280 | 0.004332 |
| global_resource_test.test | RUN | 0.178021 | 0.544461 | 0.609139 | 0.002038 | 0.002136 | 0.001937 |
| flat_tree_test.test | RUN | 5.318597 | 37.846167 | 27.348326 | 0.001875 | 0.002016 | 0.001797 |
| flat_set_test.test | RUN | 6.676779 | 47.710925 | 35.411010 | 0.010768 | 0.009567 | 0.010250 |
| flat_set_adaptor_test.test | RUN | 4.996887 | 42.843680 | 27.941395 | 0.010843 | 0.010323 | 0.010891 |
| flat_map_test.test | RUN | 10.388175 | 70.895214 | 58.222067 | 0.011586 | 0.011722 | 0.011062 |
| flat_map_adaptor_test.test | RUN | 6.823522 | 51.793640 | 41.065061 | 0.010566 | 0.010281 | 0.010517 |
| explicit_inst_vector_test.test | RUN | 1.090032 | 7.214612 | 6.208224 | 0.001906 | 0.002171 | 0.001913 |
| explicit_inst_string_test.test | RUN | 1.572430 | 12.646836 | 8.454267 | 0.001856 | 0.002008 | 0.001912 |
| explicit_inst_static_vector_test.test | RUN | 0.152502 | 0.484154 | 0.660017 | 0.001875 | 0.002057 | 0.001976 |
| explicit_inst_stable_vector_test.test | RUN | 0.909795 | 4.543311 | 4.078668 | 0.001882 | 0.002142 | 0.002015 |
| explicit_inst_small_vector_test.test | RUN | 0.751873 | 4.118174 | 3.776192 | 0.001927 | 0.001892 | 0.001958 |
| explicit_inst_slist_test.test | RUN | 0.604675 | 3.658420 | 2.979606 | 0.001890 | 0.001964 | 0.002012 |
| explicit_inst_set_test.test | RUN | 0.799552 | 4.256306 | 3.540336 | 0.001841 | 0.002014 | 0.002015 |
| explicit_inst_map_test.test | RUN | 0.858714 | 4.424713 | 3.895562 | 0.001824 | 0.002014 | 0.001833 |
| explicit_inst_list_test.test | RUN | 0.201539 | 1.009754 | 0.969871 | 0.001733 | 0.001930 | 0.001963 |
| explicit_inst_flat_set_test.test | RUN | 4.315654 | 32.122989 | 21.361218 | 0.002076 | 0.001996 | 0.001886 |
| explicit_inst_flat_map_test.test | RUN | 4.781680 | 33.361805 | 23.793833 | 0.001896 | 0.001875 | 0.001883 |
| explicit_inst_devector_test.test | RUN | 0.634925 | 4.153277 | 3.025332 | 0.001859 | 0.001886 | 0.001736 |
| explicit_inst_deque_test.test | RUN | 0.652770 | 4.464579 | 3.235265 | 0.001913 | 0.002030 | 0.001752 |
| devector_test.test | RUN | 8.268506 | 47.455833 | 42.451941 | 0.004224 | 0.003985 | 0.005212 |
| devector_options_test.test | RUN | 0.414296 | 2.519659 | 1.991967 | 0.002522 | 0.002176 | 0.002308 |
| deque_test.test | RUN | 5.911925 | 32.834580 | 22.294317 | 0.673704 | 0.443043 | 0.539177 |
| deque_options_test.test | RUN | 0.354743 | 0.937356 | 1.264046 | 0.002064 | 0.002136 | 0.001830 |
| copy_move_algo_test.test | RUN | 0.307618 | 1.131467 | 1.307550 | 0.002224 | 0.002103 | 0.001956 |
| common_iterator_test.test | RUN | 0.024554 | 0.062151 | 0.062006 | 0.000804 | 0.000889 | 0.001813 |
| boost_iterator_comp_test.test | RUN | 0.447603 | 1.332756 | 1.934488 | 0.002010 | 0.001962 | 0.001846 |
| allocator_traits_test.test | RUN | 0.267125 | 0.619020 | 0.747617 | 0.001715 | 0.001936 | 0.002048 |
| alloc_full_test.test | RUN | 0.277002 | 1.213901 | 1.272253 | 0.005910 | 0.006044 | 0.006162 |
| alloc_basic_test.test | RUN | 0.243732 | 0.904741 | 0.923612 | 0.002086 | 0.002243 | 0.002122 |
| adaptive_pool_test.test | RUN | 3.167320 | 18.887129 | 16.051143 | 0.012444 | 0.016886 | 0.012391 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.971×, 0.996× | 0.998× |
| clang | 1.048× | 1.041×, 1.055× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013309s | 0.011936s | 0.013010s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001213s | 0.001254s | 0.001228s | byte equality observed |
| alloc_full_test.test | 6 | 0.003792s | 0.003724s | 0.003829s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001137s | 0.001139s | 0.001129s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001178s | 0.001194s | 0.001160s | byte equality observed |
| common_iterator_test.test | 10 | 0.000573s | 0.000563s | 0.001173s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001380s | 0.001307s | 0.001325s | byte equality observed |
| deque_options_test.test | 10 | 0.001257s | 0.001264s | 0.001235s | byte equality observed |
| deque_test.test | 1 | 0.464709s | 0.470291s | 0.572033s | byte equality observed |
| devector_options_test.test | 10 | 0.001379s | 0.001255s | 0.001256s | byte equality observed |
| devector_test.test | 4 | 0.003606s | 0.003548s | 0.004806s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001099s | 0.001103s | 0.001092s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001089s | 0.001089s | 0.001089s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001101s | 0.001108s | 0.001098s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001101s | 0.001110s | 0.001111s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001090s | 0.001092s | 0.001100s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001103s | 0.001102s | 0.001089s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001103s | 0.001107s | 0.001088s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001101s | 0.001111s | 0.001081s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001104s | 0.001099s | 0.001093s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001101s | 0.001108s | 0.001091s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001086s | 0.001077s | 0.001084s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001098s | 0.001107s | 0.001102s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001092s | 0.001111s | 0.001096s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006926s | 0.006708s | 0.006785s | byte equality observed |
| flat_map_test.test | 3 | 0.007394s | 0.007201s | 0.006977s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007020s | 0.006404s | 0.007011s | byte equality observed |
| flat_set_test.test | 3 | 0.006894s | 0.006187s | 0.006881s | byte equality observed |
| flat_tree_test.test | 10 | 0.001108s | 0.001095s | 0.001094s | byte equality observed |
| global_resource_test.test | 10 | 0.001145s | 0.001132s | 0.001118s | byte equality observed |
| hub_api_test.test | 7 | 0.002963s | 0.002769s | 0.002597s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001104s | 0.001098s | 0.001085s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.072356s | 0.079396s | 0.071203s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001186s | 0.001202s | 0.001154s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001178s | 0.001182s | 0.001120s | byte equality observed |
| hub_sort_test.test | 1 | 0.515703s | 0.513153s | 0.492238s | byte equality observed |
| hub_stability_test.test | 10 | 0.001362s | 0.001383s | 0.001417s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001090s | 0.001114s | 0.001097s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001124s | 0.001139s | 0.001128s | byte equality observed |
| is_constructible_test.test | 10 | 0.000527s | 0.000551s | 0.001086s | byte equality observed |
| list_test.test | 1 | 0.021199s | 0.020999s | 0.021134s | byte equality observed |
| map_test.test | 3 | 0.009235s | 0.009269s | 0.009102s | byte equality observed |
| memory_resource_test.test | 10 | 0.001100s | 0.001122s | 0.001123s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001105s | 0.001143s | 0.001119s | byte equality observed |
| nest_api_test.test | 10 | 0.001875s | 0.001953s | 0.001936s | byte equality observed |
| nest_test.test | 10 | 0.001137s | 0.001156s | 0.001130s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001632s | 0.001685s | 0.001692s | byte equality observed |
| node_allocator_test.test | 3 | 0.008711s | 0.008482s | 0.008550s | byte equality observed |
| node_handle_test.test | 10 | 0.001128s | 0.001159s | 0.001107s | byte equality observed |
| null_iterators_test.test | 10 | 0.001113s | 0.001126s | 0.001117s | byte equality observed |
| pair_test.test | 10 | 0.001096s | 0.001111s | 0.001089s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001081s | 0.001103s | 0.001084s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001066s | 0.001115s | 0.001077s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001084s | 0.001106s | 0.001078s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001092s | 0.001122s | 0.001078s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001100s | 0.001109s | 0.001079s | byte equality observed |
| pmr_list_test.test | 10 | 0.001097s | 0.001128s | 0.001108s | byte equality observed |
| pmr_map_test.test | 10 | 0.001093s | 0.001110s | 0.001080s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001092s | 0.001105s | 0.001098s | byte equality observed |
| pmr_set_test.test | 10 | 0.001114s | 0.001101s | 0.001114s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001076s | 0.001100s | 0.001217s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001071s | 0.001114s | 0.001160s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001093s | 0.001114s | 0.001226s | byte equality observed |
| pmr_string_test.test | 10 | 0.000535s | 0.000545s | 0.001178s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000538s | 0.000551s | 0.001231s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001125s | 0.001131s | 0.001187s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001124s | 0.001156s | 0.001243s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001208s | 0.001176s | 0.001201s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001205s | 0.001248s | 0.001199s | byte equality observed |
| segtor_options_test.test | 10 | 0.001199s | 0.001211s | 0.001179s | byte equality observed |
| segtor_test.test | 1 | 0.461924s | 0.449028s | 0.451480s | byte equality observed |
| set_test.test | 2 | 0.013122s | 0.011670s | 0.013199s | byte equality observed |
| slist_test.test | 1 | 0.020206s | 0.020073s | 0.020140s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001225s | 0.001191s | 0.001200s | byte equality observed |
| small_vector_test.test | 5 | 0.002435s | 0.002187s | 0.004043s | byte equality observed |
| stable_vector_test.test | 1 | 0.028971s | 0.029455s | 0.030489s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001189s | 0.001143s | 0.001167s | byte equality observed |
| static_vector_test.test | 10 | 0.001502s | 0.001438s | 0.001491s | byte equality observed |
| string_options_test.test | 10 | 0.001163s | 0.001164s | 0.001135s | byte equality observed |
| string_test.test | 2 | 0.014251s | 0.015571s | 0.014715s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001108s | 0.001116s | 0.001093s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001163s | 0.001170s | 0.001167s | byte equality observed |
| throw_exception_test.test | 10 | 0.001101s | 0.001094s | 0.001083s | byte equality observed |
| tree_test.test | 10 | 0.001109s | 0.001101s | 0.001082s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001165s | 0.001163s | 0.001156s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001101s | 0.001105s | 0.001087s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000542s | 0.000543s | 0.001068s | byte equality observed |
| vector_options_test.test | 10 | 0.001275s | 0.001249s | 0.001245s | byte equality observed |
| vector_test.test | 4 | 0.003913s | 0.003812s | 0.005461s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
