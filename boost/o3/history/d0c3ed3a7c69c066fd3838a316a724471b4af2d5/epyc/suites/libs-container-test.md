# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.315340 | 27.933628 | 23.830248 | 0.005416 | 0.004884 | 0.005402 |
| vector_options_test.test | RUN | 0.284792 | 1.283142 | 0.900452 | 0.001991 | 0.001899 | 0.001846 |
| uses_allocator_test.test | RUN | 0.048699 | 0.102394 | 0.116656 | 0.000806 | 0.000818 | 0.001590 |
| uses_allocator_construction_test.test | RUN | 0.149078 | 0.382004 | 0.356744 | 0.001894 | 0.001361 | 0.001352 |
| unsynchronized_pool_resource_test.test | RUN | 0.182023 | 1.109831 | 0.513044 | 0.002020 | 0.001506 | 0.001788 |
| tree_test.test | RUN | 0.825870 | 4.250491 | 3.231035 | 0.001817 | 0.001718 | 0.001695 |
| throw_exception_test.test | RUN | 0.105146 | 0.239778 | 0.272444 | 0.001806 | 0.001728 | 0.001642 |
| synchronized_pool_resource_test.test | RUN | 0.202858 | 1.119743 | 0.527759 | 0.001718 | 0.001870 | 0.001666 |
| string_view_compat_test.test | RUN | 0.349873 | 2.271161 | 1.078026 | 0.001540 | 0.002008 | 0.001782 |
| string_test.test | RUN | 1.444587 | 8.837137 | 6.522425 | 0.012914 | 0.012100 | 0.012486 |
| string_options_test.test | RUN | 0.256055 | 1.805424 | 0.843495 | 0.001803 | 0.001808 | 0.001834 |
| static_vector_test.test | RUN | 1.381046 | 7.385620 | 6.667203 | 0.002398 | 0.002169 | 0.002176 |
| static_vector_options_test.test | RUN | 0.211862 | 0.456018 | 0.546284 | 0.001958 | 0.001758 | 0.001882 |
| stable_vector_test.test | RUN | 3.275242 | 15.432682 | 12.355097 | 0.025673 | 0.025792 | 0.026236 |
| small_vector_test.test | RUN | 2.184648 | 10.623828 | 8.746074 | 0.003126 | 0.002821 | 0.004550 |
| small_vector_options_test.test | RUN | 0.352921 | 1.256911 | 1.120646 | 0.002196 | 0.001899 | 0.001938 |
| slist_test.test | RUN | 1.960857 | 9.581498 | 7.686725 | 0.020049 | 0.019255 | 0.019649 |
| set_test.test | RUN | 2.866458 | 18.959757 | 14.465129 | 0.013065 | 0.011751 | 0.012550 |
| segtor_test.test | RUN | 3.857268 | 20.111205 | 15.777447 | 0.495493 | 0.458269 | 0.403045 |
| segtor_options_test.test | RUN | 0.215031 | 0.535932 | 0.676234 | 0.001964 | 0.001849 | 0.001974 |
| scoped_allocator_usage_test.test | RUN | 0.705743 | 3.025652 | 2.613620 | 0.001624 | 0.001808 | 0.001647 |
| scoped_allocator_adaptor_test.test | RUN | 0.368712 | 0.783527 | 1.077821 | 0.001920 | 0.001496 | 0.001416 |
| resource_adaptor_test.test | RUN | 0.180329 | 0.508230 | 0.479639 | 0.001556 | 0.001795 | 0.001701 |
| polymorphic_allocator_test.test | RUN | 0.151424 | 0.372738 | 0.383476 | 0.001523 | 0.001696 | 0.001368 |
| pmr_vector_test.test | RUN | 0.082235 | 0.151370 | 0.200170 | 0.000733 | 0.000872 | 0.001771 |
| pmr_string_test.test | RUN | 0.166621 | 0.324087 | 0.382323 | 0.000634 | 0.001400 | 0.001669 |
| pmr_stable_vector_test.test | RUN | 0.173823 | 0.514553 | 0.573797 | 0.001711 | 0.001741 | 0.001374 |
| pmr_small_vector_test.test | RUN | 0.099641 | 0.200989 | 0.278979 | 0.001584 | 0.001726 | 0.001740 |
| pmr_slist_test.test | RUN | 0.134752 | 0.660275 | 0.566505 | 0.001656 | 0.001772 | 0.001694 |
| pmr_set_test.test | RUN | 0.160869 | 0.340921 | 0.414774 | 0.001669 | 0.001768 | 0.001294 |
| pmr_nest_test.test | RUN | 0.120779 | 0.238676 | 0.275729 | 0.001748 | 0.001642 | 0.001733 |
| pmr_map_test.test | RUN | 0.162235 | 0.362832 | 0.419103 | 0.001647 | 0.001690 | 0.001768 |
| pmr_list_test.test | RUN | 0.110776 | 0.218112 | 0.264003 | 0.001790 | 0.001622 | 0.001870 |
| pmr_hub_test.test | RUN | 0.150880 | 0.306218 | 0.363533 | 0.001486 | 0.001832 | 0.001728 |
| pmr_flat_set_test.test | RUN | 0.118660 | 0.249933 | 0.288111 | 0.001428 | 0.001659 | 0.001704 |
| pmr_flat_map_test.test | RUN | 0.123518 | 0.287706 | 0.329883 | 0.001676 | 0.001881 | 0.001650 |
| pmr_devector_test.test | RUN | 0.086997 | 0.248985 | 0.275390 | 0.001506 | 0.001533 | 0.001857 |
| pmr_deque_test.test | RUN | 0.089860 | 0.200768 | 0.254610 | 0.001409 | 0.001656 | 0.001678 |
| pair_test.test | RUN | 0.222306 | 0.526552 | 0.601473 | 0.001609 | 0.001826 | 0.001771 |
| null_iterators_test.test | RUN | 0.328955 | 0.972612 | 0.940803 | 0.001870 | 0.001817 | 0.001699 |
| node_handle_test.test | RUN | 0.138709 | 1.139073 | 0.399488 | 0.001697 | 0.003571 | 0.001845 |
| node_allocator_test.test | RUN | 2.215465 | 12.558845 | 9.653251 | 0.009465 | 0.008452 | 0.008681 |
| new_delete_resource_test.test | RUN | 0.182306 | 0.704586 | 0.541201 | 0.002484 | 0.002419 | 0.002256 |
| nest_test.test | RUN | 0.442374 | 3.122845 | 1.988307 | 0.001775 | 0.002012 | 0.001618 |
| nest_api_test.test | RUN | 0.828935 | 6.327776 | 4.093633 | 0.002505 | 0.002742 | 0.002462 |
| monotonic_buffer_resource_test.test | RUN | 0.189641 | 1.254259 | 0.516901 | 0.001720 | 0.001755 | 0.001717 |
| memory_resource_test.test | RUN | 0.117170 | 0.356771 | 0.304937 | 0.001623 | 0.001818 | 0.001714 |
| map_test.test | RUN | 3.829371 | 21.427439 | 20.152202 | 0.010292 | 0.010081 | 0.009646 |
| list_test.test | RUN | 2.037171 | 10.818613 | 8.257583 | 0.020527 | 0.019451 | 0.020489 |
| is_constructible_test.test | RUN | 0.071097 | 0.137608 | 0.181629 | 0.001028 | 0.000890 | 0.001666 |
| insert_vs_emplace_test.test | RUN | 0.227785 | 0.843500 | 1.091418 | 0.001835 | 0.001842 | 0.001738 |
| hub_uses_allocator_test.test | RUN | 0.271510 | 0.720953 | 0.761248 | 0.001874 | 0.001838 | 0.001648 |
| hub_stability_test.test | RUN | 0.513119 | 3.419820 | 2.787301 | 0.002054 | 0.002125 | 0.001924 |
| hub_sort_test.test | RUN | 0.325924 | 1.536404 | 1.316289 | 0.490778 | 0.487374 | 0.456829 |
| hub_pocxx_test.test | RUN | 0.299240 | 1.735451 | 0.924985 | 0.001685 | 0.001782 | 0.003647 |
| hub_new_extended_alignment_test.test | RUN | 0.178151 | 0.536154 | 0.482520 | 0.001895 | 0.001802 | 0.001546 |
| hub_exception_safety_test.test | RUN | 0.691659 | 4.046333 | 2.857130 | 0.077627 | 0.080217 | 0.079684 |
| hub_empty_sort_test.test | RUN | 0.205216 | 0.487280 | 0.576470 | 0.001882 | 0.001810 | 0.001648 |
| hub_api_test.test | RUN | 2.177613 | 18.853551 | 9.455595 | 0.003568 | 0.003280 | 0.003199 |
| global_resource_test.test | RUN | 0.116583 | 0.339965 | 0.283867 | 0.001883 | 0.001886 | 0.001822 |
| flat_tree_test.test | RUN | 3.679544 | 26.473565 | 17.340009 | 0.001831 | 0.001797 | 0.001665 |
| flat_set_test.test | RUN | 4.491546 | 33.800092 | 22.606511 | 0.007790 | 0.006637 | 0.007124 |
| flat_set_adaptor_test.test | RUN | 3.344132 | 29.142240 | 17.330570 | 0.007441 | 0.007043 | 0.007180 |
| flat_map_test.test | RUN | 6.844323 | 49.441558 | 37.361602 | 0.008712 | 0.008032 | 0.007750 |
| flat_map_adaptor_test.test | RUN | 4.477910 | 35.647147 | 26.119018 | 0.007574 | 0.007227 | 0.007262 |
| explicit_inst_vector_test.test | RUN | 0.700625 | 4.830191 | 3.941688 | 0.001784 | 0.001841 | 0.002488 |
| explicit_inst_string_test.test | RUN | 1.001259 | 8.523492 | 5.754300 | 0.001600 | 0.001826 | 0.001887 |
| explicit_inst_static_vector_test.test | RUN | 0.103878 | 0.310707 | 0.346155 | 0.001941 | 0.001748 | 0.001735 |
| explicit_inst_stable_vector_test.test | RUN | 0.612803 | 3.025674 | 2.767040 | 0.001674 | 0.001787 | 0.001940 |
| explicit_inst_small_vector_test.test | RUN | 0.480913 | 2.837180 | 2.415274 | 0.001566 | 0.001859 | 0.001884 |
| explicit_inst_slist_test.test | RUN | 0.383822 | 2.665767 | 1.769448 | 0.001306 | 0.001844 | 0.001871 |
| explicit_inst_set_test.test | RUN | 0.511972 | 2.998246 | 2.076545 | 0.001603 | 0.001833 | 0.001820 |
| explicit_inst_map_test.test | RUN | 0.555696 | 3.229178 | 2.215656 | 0.001390 | 0.001880 | 0.001654 |
| explicit_inst_list_test.test | RUN | 0.131167 | 0.744477 | 0.553675 | 0.001451 | 0.001839 | 0.001689 |
| explicit_inst_flat_set_test.test | RUN | 2.855824 | 21.745470 | 13.362363 | 0.001933 | 0.001919 | 0.001818 |
| explicit_inst_flat_map_test.test | RUN | 3.162311 | 23.084781 | 15.070352 | 0.001825 | 0.001794 | 0.001444 |
| explicit_inst_devector_test.test | RUN | 0.391616 | 2.688720 | 1.844586 | 0.001497 | 0.001815 | 0.001796 |
| explicit_inst_deque_test.test | RUN | 0.424188 | 2.917116 | 1.971643 | 0.001824 | 0.001579 | 0.001684 |
| devector_test.test | RUN | 5.869980 | 37.834389 | 26.134071 | 0.003630 | 0.003204 | 0.004008 |
| devector_options_test.test | RUN | 0.280056 | 1.542787 | 1.012766 | 0.002024 | 0.001956 | 0.002044 |
| deque_test.test | RUN | 3.432219 | 19.502672 | 16.896630 | 0.279107 | 0.343090 | 0.338334 |
| deque_options_test.test | RUN | 0.225769 | 0.616303 | 0.709296 | 0.001879 | 0.001914 | 0.001888 |
| copy_move_algo_test.test | RUN | 0.201483 | 0.733588 | 0.559494 | 0.001678 | 0.001732 | 0.001666 |
| common_iterator_test.test | RUN | 0.017230 | 0.039113 | 0.042964 | 0.000813 | 0.000840 | 0.001546 |
| boost_iterator_comp_test.test | RUN | 0.288858 | 0.876123 | 0.960761 | 0.001946 | 0.001916 | 0.001716 |
| allocator_traits_test.test | RUN | 0.172076 | 0.398199 | 0.421120 | 0.001613 | 0.001822 | 0.001668 |
| alloc_full_test.test | RUN | 0.187216 | 0.805701 | 0.710981 | 0.004322 | 0.003993 | 0.003727 |
| alloc_basic_test.test | RUN | 0.157057 | 0.581613 | 0.505663 | 0.001681 | 0.001849 | 0.001720 |
| adaptive_pool_test.test | RUN | 2.025881 | 12.952244 | 8.651857 | 0.007870 | 0.007672 | 0.008736 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.015×† | 1.036×, 0.994× | 1.057× |
| clang | 0.982× | 0.997×, 0.968× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.007672s | 0.007126s | 0.007879s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000900s | 0.000913s | 0.000934s | byte equality observed |
| alloc_full_test.test | 8 | 0.002494s | 0.002504s | 0.002768s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000829s | 0.000856s | 0.001012s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000864s | 0.000874s | 0.001190s | byte equality observed |
| common_iterator_test.test | 10 | 0.000400s | 0.000400s | 0.000881s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001019s | 0.000953s | 0.000976s | byte equality observed |
| deque_options_test.test | 10 | 0.000896s | 0.000912s | 0.000924s | byte equality observed |
| deque_test.test | 1 | 0.292455s | 0.343347s | 0.329202s | byte equality observed |
| devector_options_test.test | 5 | 0.000971s | 0.000959s | 0.000967s | byte equality observed |
| devector_test.test | 3 | 0.002696s | 0.002731s | 0.003522s | byte equality observed |
| explicit_inst_deque_test.test | 8 | 0.000821s | 0.000830s | 0.000880s | byte equality observed |
| explicit_inst_devector_test.test | 9 | 0.000824s | 0.000814s | 0.000851s | byte equality observed |
| explicit_inst_flat_map_test.test | 7 | 0.000825s | 0.000822s | 0.000834s | byte equality observed |
| explicit_inst_flat_set_test.test | 7 | 0.000824s | 0.000818s | 0.000816s | byte equality observed |
| explicit_inst_list_test.test | 8 | 0.000809s | 0.000812s | 0.000825s | byte equality observed |
| explicit_inst_map_test.test | 8 | 0.000818s | 0.000838s | 0.000830s | byte equality observed |
| explicit_inst_set_test.test | 8 | 0.000806s | 0.000813s | 0.000837s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000802s | 0.000828s | 0.000822s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000820s | 0.000844s | 0.000841s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000810s | 0.000840s | 0.000860s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000808s | 0.000817s | 0.000806s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000819s | 0.000843s | 0.000824s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000819s | 0.000839s | 0.000841s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.004968s | 0.004654s | 0.004745s | byte equality observed |
| flat_map_test.test | 4 | 0.005310s | 0.005017s | 0.004880s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.004620s | 0.004274s | 0.004534s | byte equality observed |
| flat_set_test.test | 4 | 0.004658s | 0.004170s | 0.004495s | byte equality observed |
| flat_tree_test.test | 10 | 0.000832s | 0.000837s | 0.000864s | byte equality observed |
| global_resource_test.test | 10 | 0.000868s | 0.000856s | 0.000871s | byte equality observed |
| hub_api_test.test | 9 | 0.002009s | 0.001879s | 0.001965s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000841s | 0.000818s | 0.000852s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.058229s | 0.054775s | 0.056858s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000899s | 0.000889s | 0.000961s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000897s | 0.000845s | 0.000886s | byte equality observed |
| hub_sort_test.test | 1 | 0.412751s | 0.403917s | 0.403933s | byte equality observed |
| hub_stability_test.test | 10 | 0.001123s | 0.001021s | 0.001044s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000855s | 0.000808s | 0.000841s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000866s | 0.000842s | 0.000861s | byte equality observed |
| is_constructible_test.test | 10 | 0.000407s | 0.000380s | 0.000825s | byte equality observed |
| list_test.test | 2 | 0.013047s | 0.012663s | 0.013317s | byte equality observed |
| map_test.test | 3 | 0.006385s | 0.006127s | 0.006481s | byte equality observed |
| memory_resource_test.test | 10 | 0.000870s | 0.000840s | 0.000914s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000873s | 0.000817s | 0.000860s | byte equality observed |
| nest_api_test.test | 10 | 0.001379s | 0.001337s | 0.001425s | byte equality observed |
| nest_test.test | 10 | 0.000856s | 0.000844s | 0.000911s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001275s | 0.001211s | 0.001311s | byte equality observed |
| node_allocator_test.test | 4 | 0.005834s | 0.005574s | 0.005872s | byte equality observed |
| node_handle_test.test | 10 | 0.000891s | 0.000844s | 0.000890s | byte equality observed |
| null_iterators_test.test | 10 | 0.000827s | 0.000821s | 0.000869s | byte equality observed |
| pair_test.test | 10 | 0.000818s | 0.000811s | 0.000855s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000821s | 0.000824s | 0.000852s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000835s | 0.000807s | 0.000849s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000808s | 0.000809s | 0.000853s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000822s | 0.000800s | 0.000848s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000810s | 0.000819s | 0.000827s | byte equality observed |
| pmr_list_test.test | 10 | 0.000841s | 0.000821s | 0.000841s | byte equality observed |
| pmr_map_test.test | 10 | 0.000821s | 0.000815s | 0.000848s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000837s | 0.000827s | 0.000845s | byte equality observed |
| pmr_set_test.test | 10 | 0.000813s | 0.000825s | 0.000841s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000805s | 0.000817s | 0.000840s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000831s | 0.000827s | 0.000843s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000829s | 0.000839s | 0.000848s | byte equality observed |
| pmr_string_test.test | 10 | 0.000406s | 0.000408s | 0.000847s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000409s | 0.000404s | 0.000838s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000907s | 0.000895s | 0.000882s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000865s | 0.000847s | 0.000895s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000874s | 0.000862s | 0.000877s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000887s | 0.000880s | 0.000876s | byte equality observed |
| segtor_options_test.test | 10 | 0.000885s | 0.000845s | 0.000883s | byte equality observed |
| segtor_test.test | 1 | 0.298993s | 0.275313s | 0.272012s | byte equality observed |
| set_test.test | 3 | 0.008462s | 0.007554s | 0.008364s | byte equality observed |
| slist_test.test | 2 | 0.013022s | 0.012536s | 0.013130s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000951s | 0.000913s | 0.000948s | byte equality observed |
| small_vector_test.test | 7 | 0.001657s | 0.001545s | 0.002704s | byte equality observed |
| stable_vector_test.test | 1 | 0.020138s | 0.020641s | 0.021745s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000974s | 0.000892s | 0.000928s | byte equality observed |
| static_vector_test.test | 10 | 0.001123s | 0.001044s | 0.001134s | byte equality observed |
| string_options_test.test | 10 | 0.000878s | 0.000854s | 0.000887s | byte equality observed |
| string_test.test | 2 | 0.007875s | 0.008116s | 0.008495s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000840s | 0.000815s | 0.000867s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000882s | 0.000858s | 0.000914s | byte equality observed |
| throw_exception_test.test | 10 | 0.000839s | 0.000803s | 0.000847s | byte equality observed |
| tree_test.test | 10 | 0.000831s | 0.000797s | 0.000844s | byte equality observed |
| unsynchronized_pool_resource_test.test | 9 | 0.000886s | 0.000855s | 0.000923s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000830s | 0.000848s | 0.000873s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000396s | 0.000396s | 0.000863s | byte equality observed |
| vector_options_test.test | 10 | 0.000969s | 0.000989s | 0.000992s | byte equality observed |
| vector_test.test | 5 | 0.002633s | 0.002983s | 0.004057s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
