# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.120620 | 42.091467 | 32.884930 | 0.006618 | 0.006838 | 0.008892 |
| vector_options_test.test | RUN | 0.408337 | 1.893765 | 1.410232 | 0.001870 | 0.001865 | 0.001655 |
| uses_allocator_test.test | RUN | 0.069472 | 0.154558 | 0.190553 | 0.000749 | 0.000660 | 0.001420 |
| uses_allocator_construction_test.test | RUN | 0.208582 | 0.586321 | 0.631851 | 0.001637 | 0.001660 | 0.001394 |
| unsynchronized_pool_resource_test.test | RUN | 0.277134 | 1.786375 | 0.816909 | 0.001772 | 0.001781 | 0.001508 |
| tree_test.test | RUN | 1.169197 | 6.245686 | 4.560488 | 0.001684 | 0.001605 | 0.001460 |
| throw_exception_test.test | RUN | 0.140257 | 0.339057 | 0.426962 | 0.001682 | 0.001610 | 0.001423 |
| synchronized_pool_resource_test.test | RUN | 0.275826 | 1.758285 | 0.828535 | 0.001808 | 0.001772 | 0.001561 |
| string_view_compat_test.test | RUN | 0.480465 | 3.504156 | 1.621084 | 0.001683 | 0.001648 | 0.001382 |
| string_test.test | RUN | 2.167509 | 13.360141 | 8.697967 | 0.018101 | 0.018967 | 0.017358 |
| string_options_test.test | RUN | 0.387685 | 2.825539 | 1.410785 | 0.001705 | 0.001740 | 0.001540 |
| static_vector_test.test | RUN | 2.063035 | 11.013294 | 8.733351 | 0.002524 | 0.002272 | 0.002130 |
| static_vector_options_test.test | RUN | 0.269607 | 0.726560 | 0.812524 | 0.001738 | 0.001708 | 0.001565 |
| stable_vector_test.test | RUN | 4.912101 | 22.867431 | 16.715630 | 0.036606 | 0.037529 | 0.040052 |
| small_vector_test.test | RUN | 3.283534 | 16.114541 | 12.115398 | 0.004058 | 0.003545 | 0.007225 |
| small_vector_options_test.test | RUN | 0.465700 | 1.917711 | 1.648224 | 0.001848 | 0.001825 | 0.001592 |
| slist_test.test | RUN | 2.816114 | 14.436482 | 10.872942 | 0.033043 | 0.032012 | 0.033041 |
| set_test.test | RUN | 4.099251 | 27.212460 | 19.512711 | 0.017369 | 0.015792 | 0.016397 |
| segtor_test.test | RUN | 6.071055 | 29.609472 | 21.786360 | 0.719310 | 0.702604 | 0.789706 |
| segtor_options_test.test | RUN | 0.302203 | 0.862892 | 0.991866 | 0.001752 | 0.001668 | 0.001696 |
| scoped_allocator_usage_test.test | RUN | 1.030984 | 4.307239 | 3.721788 | 0.001690 | 0.001654 | 0.001482 |
| scoped_allocator_adaptor_test.test | RUN | 0.521441 | 1.239501 | 1.668842 | 0.001714 | 0.001726 | 0.001485 |
| resource_adaptor_test.test | RUN | 0.246958 | 0.747663 | 0.739107 | 0.001640 | 0.001640 | 0.001451 |
| polymorphic_allocator_test.test | RUN | 0.199819 | 0.604513 | 0.613484 | 0.001591 | 0.001676 | 0.001519 |
| pmr_vector_test.test | RUN | 0.117589 | 0.228499 | 0.313055 | 0.000767 | 0.000719 | 0.001390 |
| pmr_string_test.test | RUN | 0.223408 | 0.483486 | 0.615115 | 0.000764 | 0.000712 | 0.001450 |
| pmr_stable_vector_test.test | RUN | 0.254980 | 0.778174 | 0.854070 | 0.001738 | 0.001589 | 0.001418 |
| pmr_small_vector_test.test | RUN | 0.136165 | 0.312354 | 0.406270 | 0.001618 | 0.001619 | 0.001328 |
| pmr_slist_test.test | RUN | 0.193021 | 1.002108 | 0.839059 | 0.001605 | 0.001637 | 0.001344 |
| pmr_set_test.test | RUN | 0.212162 | 0.524843 | 0.658744 | 0.001598 | 0.001652 | 0.001442 |
| pmr_nest_test.test | RUN | 0.164352 | 0.359062 | 0.437548 | 0.001481 | 0.001625 | 0.001342 |
| pmr_map_test.test | RUN | 0.214056 | 0.550171 | 0.664027 | 0.001639 | 0.001625 | 0.001399 |
| pmr_list_test.test | RUN | 0.140715 | 0.331835 | 0.456748 | 0.001631 | 0.001505 | 0.001438 |
| pmr_hub_test.test | RUN | 0.204420 | 0.475662 | 0.538420 | 0.001525 | 0.001582 | 0.001432 |
| pmr_flat_set_test.test | RUN | 0.153049 | 0.359256 | 0.497289 | 0.001560 | 0.001594 | 0.001396 |
| pmr_flat_map_test.test | RUN | 0.191842 | 0.417023 | 0.522510 | 0.001620 | 0.001475 | 0.001437 |
| pmr_devector_test.test | RUN | 0.124617 | 0.368413 | 0.433584 | 0.001548 | 0.001536 | 0.001428 |
| pmr_deque_test.test | RUN | 0.124036 | 0.289094 | 0.394471 | 0.001625 | 0.001546 | 0.001478 |
| pair_test.test | RUN | 0.325296 | 0.733490 | 0.928752 | 0.001508 | 0.001591 | 0.001425 |
| null_iterators_test.test | RUN | 0.487620 | 1.405124 | 1.485672 | 0.001658 | 0.001688 | 0.001288 |
| node_handle_test.test | RUN | 0.217353 | 1.818189 | 0.628806 | 0.001513 | 0.001660 | 0.001393 |
| node_allocator_test.test | RUN | 3.214550 | 17.658197 | 13.496835 | 0.012690 | 0.012247 | 0.012742 |
| new_delete_resource_test.test | RUN | 0.271650 | 1.073048 | 0.851045 | 0.002298 | 0.002388 | 0.002192 |
| nest_test.test | RUN | 0.667207 | 4.913010 | 2.943991 | 0.001711 | 0.001743 | 0.001463 |
| nest_api_test.test | RUN | 1.140711 | 9.317966 | 5.689812 | 0.002811 | 0.002887 | 0.002583 |
| monotonic_buffer_resource_test.test | RUN | 0.278080 | 1.909890 | 0.872027 | 0.001565 | 0.001670 | 0.001478 |
| memory_resource_test.test | RUN | 0.166071 | 0.548589 | 0.488371 | 0.001673 | 0.001668 | 0.001364 |
| map_test.test | RUN | 5.731627 | 29.861234 | 28.759203 | 0.013665 | 0.012676 | 0.012360 |
| list_test.test | RUN | 3.039748 | 15.459380 | 11.727359 | 0.030123 | 0.032878 | 0.031776 |
| is_constructible_test.test | RUN | 0.103262 | 0.203504 | 0.284063 | 0.000789 | 0.000777 | 0.001369 |
| insert_vs_emplace_test.test | RUN | 0.324913 | 1.266185 | 1.631086 | 0.001843 | 0.001719 | 0.001541 |
| hub_uses_allocator_test.test | RUN | 0.361258 | 1.069221 | 1.158891 | 0.001521 | 0.001557 | 0.001467 |
| hub_stability_test.test | RUN | 0.749657 | 4.980510 | 3.976776 | 0.002080 | 0.002152 | 0.001861 |
| hub_sort_test.test | RUN | 0.458647 | 2.275578 | 1.916971 | 0.677957 | 0.663174 | 0.613982 |
| hub_pocxx_test.test | RUN | 0.450135 | 2.678369 | 1.435087 | 0.001715 | 0.001476 | 0.001490 |
| hub_new_extended_alignment_test.test | RUN | 0.242984 | 0.794728 | 0.780864 | 0.001759 | 0.001519 | 0.001375 |
| hub_exception_safety_test.test | RUN | 1.001385 | 6.187592 | 3.918465 | 0.101842 | 0.093847 | 0.091607 |
| hub_empty_sort_test.test | RUN | 0.271321 | 0.717644 | 0.879518 | 0.001638 | 0.001636 | 0.001484 |
| hub_api_test.test | RUN | 3.260835 | 25.192246 | 12.677934 | 0.004711 | 0.004076 | 0.003637 |
| global_resource_test.test | RUN | 0.156835 | 0.504123 | 0.468534 | 0.001670 | 0.001720 | 0.001552 |
| flat_tree_test.test | RUN | 5.546211 | 37.610325 | 23.763085 | 0.001698 | 0.001548 | 0.001555 |
| flat_set_test.test | RUN | 6.769253 | 47.712916 | 31.071190 | 0.009182 | 0.008296 | 0.008664 |
| flat_set_adaptor_test.test | RUN | 5.229580 | 42.317637 | 24.705948 | 0.009137 | 0.008569 | 0.008928 |
| flat_map_test.test | RUN | 10.720303 | 70.881710 | 51.200712 | 0.010883 | 0.010245 | 0.009670 |
| flat_map_adaptor_test.test | RUN | 7.127781 | 51.779391 | 36.507202 | 0.009975 | 0.009394 | 0.009193 |
| explicit_inst_vector_test.test | RUN | 1.081954 | 7.085600 | 5.446005 | 0.001628 | 0.001576 | 0.001415 |
| explicit_inst_string_test.test | RUN | 1.543287 | 12.362420 | 7.559507 | 0.001610 | 0.001668 | 0.001442 |
| explicit_inst_static_vector_test.test | RUN | 0.145111 | 0.462545 | 0.553532 | 0.001489 | 0.001594 | 0.001430 |
| explicit_inst_stable_vector_test.test | RUN | 0.904537 | 4.436887 | 3.568091 | 0.001650 | 0.001685 | 0.001379 |
| explicit_inst_small_vector_test.test | RUN | 0.764223 | 3.945798 | 3.149266 | 0.001380 | 0.001584 | 0.001384 |
| explicit_inst_slist_test.test | RUN | 0.578727 | 3.629211 | 2.465682 | 0.001669 | 0.001687 | 0.001384 |
| explicit_inst_set_test.test | RUN | 0.785855 | 4.245998 | 2.917110 | 0.001589 | 0.001676 | 0.001408 |
| explicit_inst_map_test.test | RUN | 0.855132 | 4.407525 | 3.215338 | 0.001763 | 0.001638 | 0.001412 |
| explicit_inst_list_test.test | RUN | 0.202464 | 1.017007 | 0.839335 | 0.001637 | 0.001559 | 0.001402 |
| explicit_inst_flat_set_test.test | RUN | 4.471880 | 31.805320 | 18.897554 | 0.001664 | 0.001607 | 0.001452 |
| explicit_inst_flat_map_test.test | RUN | 4.950812 | 33.166721 | 20.964241 | 0.001726 | 0.001581 | 0.001521 |
| explicit_inst_devector_test.test | RUN | 0.598661 | 4.075666 | 2.607530 | 0.001616 | 0.001636 | 0.001448 |
| explicit_inst_deque_test.test | RUN | 0.631516 | 4.362670 | 2.784936 | 0.001704 | 0.001679 | 0.001440 |
| devector_test.test | RUN | 9.125965 | 47.573445 | 34.742337 | 0.003913 | 0.003599 | 0.005968 |
| devector_options_test.test | RUN | 0.416910 | 2.423384 | 1.519653 | 0.002030 | 0.001900 | 0.001693 |
| deque_test.test | RUN | 5.927604 | 30.935694 | 22.098794 | 0.431953 | 0.369820 | 0.449211 |
| deque_options_test.test | RUN | 0.325490 | 0.896400 | 1.086539 | 0.001820 | 0.001801 | 0.001537 |
| copy_move_algo_test.test | RUN | 0.289716 | 1.049642 | 0.959193 | 0.002151 | 0.001794 | 0.001627 |
| common_iterator_test.test | RUN | 0.021150 | 0.053087 | 0.050994 | 0.000804 | 0.000721 | 0.001341 |
| boost_iterator_comp_test.test | RUN | 0.429603 | 1.279661 | 1.432219 | 0.001594 | 0.001681 | 0.001420 |
| allocator_traits_test.test | RUN | 0.250612 | 0.573742 | 0.716838 | 0.001625 | 0.001632 | 0.001438 |
| alloc_full_test.test | RUN | 0.265148 | 1.151562 | 0.990748 | 0.005873 | 0.005650 | 0.005682 |
| alloc_basic_test.test | RUN | 0.230943 | 0.838768 | 0.754652 | 0.001807 | 0.001618 | 0.001534 |
| adaptive_pool_test.test | RUN | 2.409667 | 15.899878 | 8.972880 | 0.011378 | 0.010157 | 0.011398 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.932× | 0.930×, 0.933× | 0.996× |
| clang | 1.009× | 1.003×, 1.015× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.011765s | 0.010729s | 0.011822s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000994s | 0.000985s | 0.001027s | byte equality observed |
| alloc_full_test.test | 6 | 0.003363s | 0.003380s | 0.003626s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000911s | 0.000873s | 0.000931s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000937s | 0.000925s | 0.000963s | byte equality observed |
| common_iterator_test.test | 10 | 0.000435s | 0.000439s | 0.000928s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001344s | 0.001103s | 0.001188s | byte equality observed |
| deque_options_test.test | 10 | 0.001010s | 0.001037s | 0.000995s | byte equality observed |
| deque_test.test | 1 | 0.464878s | 0.391437s | 0.468981s | byte equality observed |
| devector_options_test.test | 10 | 0.001148s | 0.001018s | 0.001042s | byte equality observed |
| devector_test.test | 4 | 0.003468s | 0.003465s | 0.004773s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000866s | 0.000879s | 0.000882s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000852s | 0.000871s | 0.000876s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000873s | 0.000885s | 0.000883s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000870s | 0.000886s | 0.000879s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000866s | 0.000874s | 0.000874s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000874s | 0.000887s | 0.000882s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000882s | 0.000870s | 0.000901s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000874s | 0.000867s | 0.000901s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000870s | 0.000863s | 0.000881s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000876s | 0.000871s | 0.000884s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000855s | 0.000865s | 0.000888s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000873s | 0.000860s | 0.000883s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000873s | 0.000858s | 0.000881s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006816s | 0.006406s | 0.006484s | byte equality observed |
| flat_map_test.test | 3 | 0.007391s | 0.006913s | 0.006856s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.006546s | 0.005957s | 0.006321s | byte equality observed |
| flat_set_test.test | 4 | 0.006480s | 0.005800s | 0.006168s | byte equality observed |
| flat_tree_test.test | 10 | 0.000892s | 0.000890s | 0.000883s | byte equality observed |
| global_resource_test.test | 10 | 0.000915s | 0.000954s | 0.000921s | byte equality observed |
| hub_api_test.test | 7 | 0.002838s | 0.002472s | 0.002450s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000895s | 0.000884s | 0.000930s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.060930s | 0.063439s | 0.061189s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000943s | 0.000971s | 0.000944s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000940s | 0.000968s | 0.000929s | byte equality observed |
| hub_sort_test.test | 1 | 0.509132s | 0.510065s | 0.502131s | byte equality observed |
| hub_stability_test.test | 10 | 0.001150s | 0.001150s | 0.001118s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000878s | 0.000903s | 0.000875s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000911s | 0.000931s | 0.000885s | byte equality observed |
| is_constructible_test.test | 10 | 0.000405s | 0.000413s | 0.000830s | byte equality observed |
| list_test.test | 2 | 0.019335s | 0.019605s | 0.019714s | byte equality observed |
| map_test.test | 3 | 0.009184s | 0.008951s | 0.008740s | byte equality observed |
| memory_resource_test.test | 10 | 0.000902s | 0.000910s | 0.000879s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000915s | 0.000915s | 0.000897s | byte equality observed |
| nest_api_test.test | 10 | 0.001757s | 0.001783s | 0.001748s | byte equality observed |
| nest_test.test | 10 | 0.000937s | 0.000920s | 0.000935s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001338s | 0.001307s | 0.001367s | byte equality observed |
| node_allocator_test.test | 3 | 0.008148s | 0.008046s | 0.008245s | byte equality observed |
| node_handle_test.test | 10 | 0.000917s | 0.000884s | 0.000887s | byte equality observed |
| null_iterators_test.test | 10 | 0.000909s | 0.000875s | 0.000867s | byte equality observed |
| pair_test.test | 10 | 0.000901s | 0.000863s | 0.000875s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000894s | 0.000861s | 0.000865s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000893s | 0.000872s | 0.000895s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000891s | 0.000897s | 0.000882s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000897s | 0.000893s | 0.000881s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000890s | 0.000876s | 0.000880s | byte equality observed |
| pmr_list_test.test | 10 | 0.000884s | 0.000877s | 0.000877s | byte equality observed |
| pmr_map_test.test | 10 | 0.000903s | 0.000883s | 0.000878s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000886s | 0.000885s | 0.000895s | byte equality observed |
| pmr_set_test.test | 10 | 0.000890s | 0.000890s | 0.000890s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000882s | 0.000892s | 0.000882s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000893s | 0.000885s | 0.000902s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000893s | 0.000893s | 0.000921s | byte equality observed |
| pmr_string_test.test | 10 | 0.000425s | 0.000432s | 0.000894s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000427s | 0.000425s | 0.000883s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000913s | 0.000912s | 0.000909s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000915s | 0.000913s | 0.000911s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000915s | 0.000900s | 0.000950s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000939s | 0.000902s | 0.000976s | byte equality observed |
| segtor_options_test.test | 10 | 0.000974s | 0.000947s | 0.000951s | byte equality observed |
| segtor_test.test | 1 | 0.414305s | 0.378961s | 0.417156s | byte equality observed |
| set_test.test | 2 | 0.012890s | 0.011324s | 0.012567s | byte equality observed |
| slist_test.test | 1 | 0.020279s | 0.020212s | 0.020167s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000997s | 0.000969s | 0.000983s | byte equality observed |
| small_vector_test.test | 5 | 0.002187s | 0.001935s | 0.003939s | byte equality observed |
| stable_vector_test.test | 1 | 0.030977s | 0.031539s | 0.032807s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000968s | 0.000918s | 0.000950s | byte equality observed |
| static_vector_test.test | 10 | 0.001270s | 0.001205s | 0.001269s | byte equality observed |
| string_options_test.test | 10 | 0.000936s | 0.000936s | 0.000940s | byte equality observed |
| string_test.test | 2 | 0.011376s | 0.011946s | 0.011468s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000895s | 0.000896s | 0.000903s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000937s | 0.000940s | 0.000953s | byte equality observed |
| throw_exception_test.test | 10 | 0.000872s | 0.000878s | 0.000891s | byte equality observed |
| tree_test.test | 10 | 0.000879s | 0.000898s | 0.000886s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000925s | 0.000942s | 0.000951s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000863s | 0.000881s | 0.000885s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000392s | 0.000411s | 0.000871s | byte equality observed |
| vector_options_test.test | 10 | 0.001018s | 0.001024s | 0.001036s | byte equality observed |
| vector_test.test | 4 | 0.003742s | 0.003893s | 0.005708s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
