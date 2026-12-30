# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.363751 | 26.858240 | 22.621614 | 0.004714 | 0.004840 | 0.005947 |
| vector_options_test.test | RUN | 0.285137 | 1.199677 | 0.899108 | 0.001788 | 0.001908 | 0.001786 |
| uses_allocator_test.test | RUN | 0.049169 | 0.100037 | 0.119441 | 0.000755 | 0.000780 | 0.001554 |
| uses_allocator_construction_test.test | RUN | 0.148666 | 0.362176 | 0.375197 | 0.001814 | 0.001702 | 0.001614 |
| unsynchronized_pool_resource_test.test | RUN | 0.187854 | 1.085515 | 0.516186 | 0.001746 | 0.001792 | 0.001622 |
| tree_test.test | RUN | 0.820600 | 4.063983 | 3.080611 | 0.001503 | 0.001746 | 0.001344 |
| throw_exception_test.test | RUN | 0.101486 | 0.216650 | 0.284203 | 0.001783 | 0.001739 | 0.001656 |
| synchronized_pool_resource_test.test | RUN | 0.201028 | 1.056918 | 0.539928 | 0.001556 | 0.001914 | 0.001820 |
| string_view_compat_test.test | RUN | 0.333301 | 2.170420 | 1.015930 | 0.001395 | 0.001933 | 0.001616 |
| string_test.test | RUN | 1.530043 | 8.479328 | 5.636270 | 0.012723 | 0.012212 | 0.012422 |
| string_options_test.test | RUN | 0.258637 | 1.750392 | 0.927359 | 0.001937 | 0.001812 | 0.001489 |
| static_vector_test.test | RUN | 1.378909 | 7.103295 | 5.914551 | 0.002188 | 0.002120 | 0.002062 |
| static_vector_options_test.test | RUN | 0.203790 | 0.441221 | 0.487065 | 0.001946 | 0.001751 | 0.001701 |
| stable_vector_test.test | RUN | 3.241855 | 14.966035 | 11.505284 | 0.025201 | 0.025695 | 0.025694 |
| small_vector_test.test | RUN | 2.185632 | 10.382494 | 8.435721 | 0.006178 | 0.002997 | 0.004350 |
| small_vector_options_test.test | RUN | 0.321960 | 1.218278 | 1.067567 | 0.001990 | 0.002004 | 0.001874 |
| slist_test.test | RUN | 1.881533 | 9.423539 | 7.602188 | 0.019302 | 0.019991 | 0.019724 |
| set_test.test | RUN | 2.757329 | 17.543168 | 13.368549 | 0.013136 | 0.011608 | 0.012709 |
| segtor_test.test | RUN | 4.017361 | 18.862673 | 14.844168 | 0.475351 | 0.466158 | 0.421194 |
| segtor_options_test.test | RUN | 0.228801 | 0.546468 | 0.640631 | 0.001912 | 0.001798 | 0.001776 |
| scoped_allocator_usage_test.test | RUN | 0.718027 | 2.857398 | 2.457653 | 0.001674 | 0.001706 | 0.001651 |
| scoped_allocator_adaptor_test.test | RUN | 0.357132 | 0.807054 | 0.990661 | 0.001904 | 0.001719 | 0.001714 |
| resource_adaptor_test.test | RUN | 0.173926 | 0.473537 | 0.471343 | 0.001645 | 0.001714 | 0.001641 |
| polymorphic_allocator_test.test | RUN | 0.145949 | 0.378710 | 0.405760 | 0.001536 | 0.001737 | 0.001427 |
| pmr_vector_test.test | RUN | 0.078295 | 0.164144 | 0.183143 | 0.000840 | 0.000671 | 0.001487 |
| pmr_string_test.test | RUN | 0.158516 | 0.297898 | 0.372539 | 0.000831 | 0.000724 | 0.001638 |
| pmr_stable_vector_test.test | RUN | 0.177053 | 0.484091 | 0.545924 | 0.001656 | 0.001689 | 0.001719 |
| pmr_small_vector_test.test | RUN | 0.099010 | 0.195500 | 0.235374 | 0.001357 | 0.001732 | 0.001610 |
| pmr_slist_test.test | RUN | 0.132558 | 0.675764 | 0.548856 | 0.001749 | 0.001813 | 0.001646 |
| pmr_set_test.test | RUN | 0.144848 | 0.337510 | 0.422982 | 0.001452 | 0.001625 | 0.001602 |
| pmr_nest_test.test | RUN | 0.113535 | 0.249625 | 0.271498 | 0.001488 | 0.001688 | 0.001683 |
| pmr_map_test.test | RUN | 0.153055 | 0.313564 | 0.396624 | 0.001498 | 0.001723 | 0.001629 |
| pmr_list_test.test | RUN | 0.099500 | 0.214354 | 0.245188 | 0.001738 | 0.001706 | 0.001710 |
| pmr_hub_test.test | RUN | 0.143750 | 0.296621 | 0.321898 | 0.001436 | 0.001713 | 0.001672 |
| pmr_flat_set_test.test | RUN | 0.111547 | 0.232157 | 0.274590 | 0.001736 | 0.001839 | 0.001548 |
| pmr_flat_map_test.test | RUN | 0.131717 | 0.271814 | 0.323279 | 0.001378 | 0.001638 | 0.001564 |
| pmr_devector_test.test | RUN | 0.087770 | 0.236181 | 0.248324 | 0.001566 | 0.001700 | 0.001666 |
| pmr_deque_test.test | RUN | 0.088924 | 0.195851 | 0.254688 | 0.001612 | 0.001718 | 0.001632 |
| pair_test.test | RUN | 0.227029 | 0.460062 | 0.578754 | 0.001716 | 0.001752 | 0.001654 |
| null_iterators_test.test | RUN | 0.329815 | 0.897671 | 0.945424 | 0.001742 | 0.001744 | 0.001353 |
| node_handle_test.test | RUN | 0.146031 | 1.087118 | 0.402895 | 0.001764 | 0.001816 | 0.001679 |
| node_allocator_test.test | RUN | 2.180399 | 11.425008 | 9.140297 | 0.008861 | 0.007984 | 0.008601 |
| new_delete_resource_test.test | RUN | 0.186963 | 0.683783 | 0.534512 | 0.002425 | 0.002288 | 0.002328 |
| nest_test.test | RUN | 0.461271 | 3.140150 | 1.872495 | 0.001854 | 0.001854 | 0.001538 |
| nest_api_test.test | RUN | 0.843507 | 5.885659 | 3.862697 | 0.002388 | 0.002131 | 0.002379 |
| monotonic_buffer_resource_test.test | RUN | 0.195050 | 1.182063 | 0.521361 | 0.001899 | 0.001724 | 0.001495 |
| memory_resource_test.test | RUN | 0.112713 | 0.323308 | 0.309618 | 0.001729 | 0.001686 | 0.001693 |
| map_test.test | RUN | 3.873085 | 19.669470 | 19.000012 | 0.009564 | 0.009736 | 0.009198 |
| list_test.test | RUN | 2.012549 | 10.008635 | 7.813108 | 0.020135 | 0.020784 | 0.019568 |
| is_constructible_test.test | RUN | 0.067676 | 0.122413 | 0.170935 | 0.000700 | 0.000750 | 0.001605 |
| insert_vs_emplace_test.test | RUN | 0.216932 | 0.808327 | 0.985181 | 0.001782 | 0.001545 | 0.001710 |
| hub_uses_allocator_test.test | RUN | 0.266397 | 0.690481 | 0.736778 | 0.001788 | 0.001724 | 0.001658 |
| hub_stability_test.test | RUN | 0.513364 | 3.164238 | 2.744037 | 0.002106 | 0.002008 | 0.001954 |
| hub_sort_test.test | RUN | 0.327496 | 1.450164 | 1.305598 | 0.490096 | 0.473355 | 0.459572 |
| hub_pocxx_test.test | RUN | 0.309460 | 1.599719 | 0.848709 | 0.001791 | 0.001386 | 0.001586 |
| hub_new_extended_alignment_test.test | RUN | 0.175636 | 0.509179 | 0.489214 | 0.001799 | 0.001594 | 0.001598 |
| hub_exception_safety_test.test | RUN | 0.702984 | 3.908310 | 2.634623 | 0.075945 | 0.077161 | 0.081313 |
| hub_empty_sort_test.test | RUN | 0.198625 | 0.442468 | 0.564346 | 0.001784 | 0.001734 | 0.001678 |
| hub_api_test.test | RUN | 2.193134 | 16.897882 | 8.654302 | 0.003506 | 0.003285 | 0.003142 |
| global_resource_test.test | RUN | 0.119097 | 0.323594 | 0.296177 | 0.001738 | 0.001774 | 0.001672 |
| flat_tree_test.test | RUN | 3.664920 | 25.016765 | 16.435093 | 0.001630 | 0.001710 | 0.001606 |
| flat_set_test.test | RUN | 4.500245 | 31.200931 | 20.954076 | 0.007503 | 0.006219 | 0.006982 |
| flat_set_adaptor_test.test | RUN | 3.406372 | 27.751462 | 16.205003 | 0.007934 | 0.006678 | 0.006958 |
| flat_map_test.test | RUN | 7.007450 | 46.529857 | 34.732843 | 0.008514 | 0.007594 | 0.007601 |
| flat_map_adaptor_test.test | RUN | 4.610750 | 34.057938 | 24.241258 | 0.008141 | 0.007077 | 0.007478 |
| explicit_inst_vector_test.test | RUN | 0.721606 | 4.778746 | 3.597505 | 0.003073 | 0.001733 | 0.001628 |
| explicit_inst_string_test.test | RUN | 1.078494 | 8.348325 | 5.153306 | 0.001545 | 0.001766 | 0.001567 |
| explicit_inst_static_vector_test.test | RUN | 0.104490 | 0.310737 | 0.365395 | 0.001690 | 0.001794 | 0.001713 |
| explicit_inst_stable_vector_test.test | RUN | 0.643255 | 3.059113 | 2.379747 | 0.001663 | 0.001839 | 0.001622 |
| explicit_inst_small_vector_test.test | RUN | 0.513643 | 2.756879 | 2.178440 | 0.001764 | 0.001844 | 0.001643 |
| explicit_inst_slist_test.test | RUN | 0.402782 | 2.449428 | 1.717301 | 0.001540 | 0.001729 | 0.001781 |
| explicit_inst_set_test.test | RUN | 0.551969 | 2.795631 | 1.895521 | 0.001658 | 0.001681 | 0.001608 |
| explicit_inst_map_test.test | RUN | 0.602370 | 2.982479 | 2.077652 | 0.001688 | 0.001794 | 0.001701 |
| explicit_inst_list_test.test | RUN | 0.136169 | 0.679063 | 0.527565 | 0.001666 | 0.001691 | 0.001584 |
| explicit_inst_flat_set_test.test | RUN | 2.947292 | 20.077185 | 12.682134 | 0.001852 | 0.001755 | 0.001600 |
| explicit_inst_flat_map_test.test | RUN | 3.279937 | 21.187646 | 14.054170 | 0.001772 | 0.001728 | 0.001460 |
| explicit_inst_devector_test.test | RUN | 0.437616 | 2.580278 | 1.736423 | 0.001736 | 0.001614 | 0.001627 |
| explicit_inst_deque_test.test | RUN | 0.457596 | 2.724407 | 1.849789 | 0.001788 | 0.001684 | 0.001647 |
| devector_test.test | RUN | 5.921951 | 31.773939 | 24.230303 | 0.003499 | 0.003354 | 0.004072 |
| devector_options_test.test | RUN | 0.288903 | 1.516520 | 0.996884 | 0.002037 | 0.001870 | 0.001863 |
| deque_test.test | RUN | 4.199396 | 20.820340 | 15.122770 | 0.572765 | 0.316040 | 0.342233 |
| deque_options_test.test | RUN | 0.240999 | 0.570053 | 0.665060 | 0.001788 | 0.001824 | 0.001657 |
| copy_move_algo_test.test | RUN | 0.210830 | 0.688769 | 0.609754 | 0.001998 | 0.001926 | 0.001686 |
| common_iterator_test.test | RUN | 0.018605 | 0.041424 | 0.038461 | 0.000741 | 0.000704 | 0.001610 |
| boost_iterator_comp_test.test | RUN | 0.307660 | 0.849764 | 0.867714 | 0.001586 | 0.001671 | 0.001634 |
| allocator_traits_test.test | RUN | 0.181036 | 0.333856 | 0.369920 | 0.001832 | 0.001460 | 0.001606 |
| alloc_full_test.test | RUN | 0.192904 | 0.742062 | 0.654303 | 0.003913 | 0.004146 | 0.003806 |
| alloc_basic_test.test | RUN | 0.162542 | 0.522815 | 0.464557 | 0.001617 | 0.001681 | 0.001559 |
| adaptive_pool_test.test | RUN | 2.315275 | 12.084448 | 6.198757 | 0.012005 | 0.011152 | 0.007950 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.959× | 0.956×, 0.962× | 0.987× |
| clang | 0.963× | 0.957×, 0.969× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.007862s | 0.007369s | 0.008136s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000952s | 0.000950s | 0.000956s | byte equality observed |
| alloc_full_test.test | 8 | 0.002668s | 0.002606s | 0.002828s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000900s | 0.000887s | 0.000899s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000906s | 0.000901s | 0.000911s | byte equality observed |
| common_iterator_test.test | 10 | 0.000428s | 0.000433s | 0.000895s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001069s | 0.000993s | 0.001005s | byte equality observed |
| deque_options_test.test | 10 | 0.000945s | 0.000940s | 0.000954s | byte equality observed |
| deque_test.test | 1 | 0.378302s | 0.345496s | 0.348604s | byte equality observed |
| devector_options_test.test | 10 | 0.000998s | 0.000982s | 0.000977s | byte equality observed |
| devector_test.test | 6 | 0.002668s | 0.002765s | 0.003559s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000864s | 0.000872s | 0.000870s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000848s | 0.000865s | 0.000840s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000853s | 0.000883s | 0.000855s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000824s | 0.000886s | 0.000868s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000839s | 0.000864s | 0.000840s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000839s | 0.000859s | 0.000863s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000879s | 0.000863s | 0.000871s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000856s | 0.000863s | 0.000869s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000850s | 0.000861s | 0.000874s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000848s | 0.000868s | 0.000878s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000838s | 0.000862s | 0.000867s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000852s | 0.000869s | 0.000879s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000859s | 0.000847s | 0.000889s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005054s | 0.004722s | 0.004963s | byte equality observed |
| flat_map_test.test | 4 | 0.005485s | 0.004998s | 0.005121s | byte equality observed |
| flat_set_adaptor_test.test | 5 | 0.004802s | 0.004332s | 0.004750s | byte equality observed |
| flat_set_test.test | 4 | 0.004802s | 0.004285s | 0.004779s | byte equality observed |
| flat_tree_test.test | 10 | 0.000867s | 0.000873s | 0.000907s | byte equality observed |
| global_resource_test.test | 10 | 0.000884s | 0.000899s | 0.000904s | byte equality observed |
| hub_api_test.test | 9 | 0.002091s | 0.001940s | 0.001999s | byte equality observed |
| hub_empty_sort_test.test | 9 | 0.000864s | 0.000879s | 0.000919s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.059635s | 0.058680s | 0.059548s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000980s | 0.000915s | 0.001010s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000936s | 0.000892s | 0.000958s | byte equality observed |
| hub_sort_test.test | 1 | 0.426087s | 0.429287s | 0.419060s | byte equality observed |
| hub_stability_test.test | 10 | 0.001071s | 0.001150s | 0.001204s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000878s | 0.000858s | 0.000911s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000910s | 0.000886s | 0.000910s | byte equality observed |
| is_constructible_test.test | 10 | 0.000420s | 0.000416s | 0.000852s | byte equality observed |
| list_test.test | 2 | 0.013395s | 0.013314s | 0.013551s | byte equality observed |
| map_test.test | 4 | 0.006531s | 0.006380s | 0.006500s | byte equality observed |
| memory_resource_test.test | 10 | 0.000895s | 0.000877s | 0.000939s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000901s | 0.000893s | 0.000905s | byte equality observed |
| nest_api_test.test | 10 | 0.001440s | 0.001456s | 0.001482s | byte equality observed |
| nest_test.test | 10 | 0.000924s | 0.000915s | 0.000940s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001342s | 0.001317s | 0.001329s | byte equality observed |
| node_allocator_test.test | 3 | 0.006037s | 0.005921s | 0.006111s | byte equality observed |
| node_handle_test.test | 10 | 0.000935s | 0.000877s | 0.000929s | byte equality observed |
| null_iterators_test.test | 10 | 0.000888s | 0.000888s | 0.000907s | byte equality observed |
| pair_test.test | 10 | 0.000883s | 0.000855s | 0.000879s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000862s | 0.000848s | 0.000862s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000862s | 0.000834s | 0.000879s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000868s | 0.000847s | 0.000867s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000869s | 0.000847s | 0.000902s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000870s | 0.000860s | 0.000871s | byte equality observed |
| pmr_list_test.test | 10 | 0.000872s | 0.000847s | 0.000875s | byte equality observed |
| pmr_map_test.test | 10 | 0.000859s | 0.000824s | 0.000886s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000871s | 0.000842s | 0.000882s | byte equality observed |
| pmr_set_test.test | 10 | 0.000877s | 0.000842s | 0.000905s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000881s | 0.000846s | 0.000891s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000864s | 0.000829s | 0.000891s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000886s | 0.000840s | 0.000902s | byte equality observed |
| pmr_string_test.test | 10 | 0.000437s | 0.000399s | 0.000888s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000432s | 0.000411s | 0.000934s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000962s | 0.000942s | 0.000949s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000903s | 0.000898s | 0.000919s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000943s | 0.000905s | 0.000927s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000929s | 0.000917s | 0.000928s | byte equality observed |
| segtor_options_test.test | 10 | 0.000952s | 0.000939s | 0.000944s | byte equality observed |
| segtor_test.test | 1 | 0.298111s | 0.279767s | 0.279404s | byte equality observed |
| set_test.test | 3 | 0.008808s | 0.007808s | 0.009028s | byte equality observed |
| slist_test.test | 2 | 0.013520s | 0.013397s | 0.013771s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001020s | 0.000931s | 0.001033s | byte equality observed |
| small_vector_test.test | 7 | 0.001740s | 0.001609s | 0.002822s | byte equality observed |
| stable_vector_test.test | 1 | 0.021192s | 0.021920s | 0.022314s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000968s | 0.000920s | 0.001064s | byte equality observed |
| static_vector_test.test | 10 | 0.001164s | 0.001089s | 0.001150s | byte equality observed |
| string_options_test.test | 10 | 0.000919s | 0.000922s | 0.000924s | byte equality observed |
| string_test.test | 3 | 0.008129s | 0.008596s | 0.009010s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000893s | 0.000903s | 0.000949s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000929s | 0.000956s | 0.000949s | byte equality observed |
| throw_exception_test.test | 10 | 0.000885s | 0.000876s | 0.000893s | byte equality observed |
| tree_test.test | 10 | 0.000888s | 0.000869s | 0.000886s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000938s | 0.000935s | 0.000990s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000860s | 0.000859s | 0.000939s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000402s | 0.000425s | 0.000919s | byte equality observed |
| vector_options_test.test | 10 | 0.001006s | 0.001015s | 0.001036s | byte equality observed |
| vector_test.test | 5 | 0.002872s | 0.003087s | 0.004078s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
