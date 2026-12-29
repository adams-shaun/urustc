# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 7.983918 | 40.181213 | 32.493431 | 0.006419 | 0.005907 | 0.008538 |
| vector_options_test.test | RUN | 0.369412 | 1.764574 | 1.310554 | 0.001879 | 0.001927 | 0.001796 |
| uses_allocator_test.test | RUN | 0.060433 | 0.148181 | 0.175326 | 0.000639 | 0.000629 | 0.001537 |
| uses_allocator_construction_test.test | RUN | 0.182401 | 0.537495 | 0.587979 | 0.001665 | 0.001619 | 0.001514 |
| unsynchronized_pool_resource_test.test | RUN | 0.255782 | 1.633817 | 0.754026 | 0.001542 | 0.001850 | 0.001595 |
| tree_test.test | RUN | 1.095456 | 6.024933 | 4.455590 | 0.001426 | 0.001586 | 0.001513 |
| throw_exception_test.test | RUN | 0.132798 | 0.331544 | 0.380286 | 0.001600 | 0.001636 | 0.001482 |
| synchronized_pool_resource_test.test | RUN | 0.250850 | 1.622030 | 0.771446 | 0.001534 | 0.001654 | 0.001648 |
| string_view_compat_test.test | RUN | 0.430836 | 3.346578 | 1.497471 | 0.001494 | 0.001715 | 0.001478 |
| string_test.test | RUN | 2.121974 | 12.648394 | 8.506190 | 0.017716 | 0.016850 | 0.018364 |
| string_options_test.test | RUN | 0.362476 | 2.641747 | 1.336703 | 0.001697 | 0.001823 | 0.001575 |
| static_vector_test.test | RUN | 2.039311 | 10.449111 | 8.691221 | 0.002335 | 0.002133 | 0.002080 |
| static_vector_options_test.test | RUN | 0.252754 | 0.686490 | 0.742001 | 0.001930 | 0.001746 | 0.001713 |
| stable_vector_test.test | RUN | 4.775342 | 22.204098 | 16.774537 | 0.041597 | 0.042567 | 0.043513 |
| small_vector_test.test | RUN | 3.166174 | 15.199906 | 12.088432 | 0.003824 | 0.003523 | 0.006081 |
| small_vector_options_test.test | RUN | 0.403586 | 1.805922 | 1.516755 | 0.002016 | 0.001676 | 0.001709 |
| slist_test.test | RUN | 2.714759 | 13.819889 | 10.703516 | 0.031760 | 0.031680 | 0.029345 |
| set_test.test | RUN | 3.991758 | 25.430734 | 19.212834 | 0.019178 | 0.017486 | 0.018227 |
| segtor_test.test | RUN | 5.609776 | 27.950995 | 21.697887 | 0.741874 | 0.654934 | 0.719753 |
| segtor_options_test.test | RUN | 0.277253 | 0.782080 | 0.935257 | 0.001684 | 0.001647 | 0.001812 |
| scoped_allocator_usage_test.test | RUN | 0.933683 | 4.185778 | 3.553797 | 0.001567 | 0.001834 | 0.001663 |
| scoped_allocator_adaptor_test.test | RUN | 0.438325 | 1.100387 | 1.493314 | 0.001411 | 0.001579 | 0.001425 |
| resource_adaptor_test.test | RUN | 0.223704 | 0.653987 | 0.698417 | 0.001582 | 0.001542 | 0.001548 |
| polymorphic_allocator_test.test | RUN | 0.180781 | 0.545783 | 0.572706 | 0.001655 | 0.001718 | 0.001409 |
| pmr_vector_test.test | RUN | 0.098623 | 0.217899 | 0.292052 | 0.000697 | 0.000730 | 0.001564 |
| pmr_string_test.test | RUN | 0.193438 | 0.417157 | 0.560204 | 0.000659 | 0.000780 | 0.001607 |
| pmr_stable_vector_test.test | RUN | 0.226615 | 0.717149 | 0.785846 | 0.001494 | 0.001480 | 0.001368 |
| pmr_small_vector_test.test | RUN | 0.120672 | 0.283456 | 0.364399 | 0.001678 | 0.001789 | 0.001428 |
| pmr_slist_test.test | RUN | 0.183301 | 0.964177 | 0.822105 | 0.001526 | 0.001562 | 0.001600 |
| pmr_set_test.test | RUN | 0.195523 | 0.486839 | 0.586770 | 0.001445 | 0.001617 | 0.001632 |
| pmr_nest_test.test | RUN | 0.144538 | 0.336794 | 0.362914 | 0.001524 | 0.001535 | 0.001612 |
| pmr_map_test.test | RUN | 0.196773 | 0.496574 | 0.577605 | 0.001493 | 0.001427 | 0.001574 |
| pmr_list_test.test | RUN | 0.127580 | 0.309334 | 0.377173 | 0.001528 | 0.001468 | 0.001506 |
| pmr_hub_test.test | RUN | 0.177160 | 0.419627 | 0.509327 | 0.001726 | 0.001505 | 0.001487 |
| pmr_flat_set_test.test | RUN | 0.139214 | 0.327007 | 0.448833 | 0.001414 | 0.001792 | 0.001578 |
| pmr_flat_map_test.test | RUN | 0.171579 | 0.382675 | 0.479573 | 0.001561 | 0.001636 | 0.001542 |
| pmr_devector_test.test | RUN | 0.117647 | 0.334691 | 0.400421 | 0.001799 | 0.001359 | 0.001437 |
| pmr_deque_test.test | RUN | 0.117280 | 0.272609 | 0.388686 | 0.001446 | 0.001674 | 0.001557 |
| pair_test.test | RUN | 0.279036 | 0.652437 | 0.774705 | 0.001719 | 0.001684 | 0.001565 |
| null_iterators_test.test | RUN | 0.432282 | 1.289274 | 1.424589 | 0.001706 | 0.001906 | 0.001573 |
| node_handle_test.test | RUN | 0.200523 | 1.652994 | 0.539509 | 0.001531 | 0.001733 | 0.001521 |
| node_allocator_test.test | RUN | 3.068848 | 17.170472 | 13.258020 | 0.012495 | 0.012588 | 0.012388 |
| new_delete_resource_test.test | RUN | 0.241005 | 1.006383 | 0.770774 | 0.002806 | 0.002504 | 0.002406 |
| nest_test.test | RUN | 0.659749 | 4.751183 | 2.799626 | 0.001670 | 0.001900 | 0.001594 |
| nest_api_test.test | RUN | 1.155705 | 9.052446 | 5.595226 | 0.003123 | 0.003148 | 0.002983 |
| monotonic_buffer_resource_test.test | RUN | 0.248129 | 1.814972 | 0.754267 | 0.001796 | 0.001828 | 0.001448 |
| memory_resource_test.test | RUN | 0.144351 | 0.511301 | 0.371631 | 0.001891 | 0.001662 | 0.001548 |
| map_test.test | RUN | 5.652877 | 28.848003 | 27.951783 | 0.014331 | 0.013751 | 0.013337 |
| list_test.test | RUN | 2.981550 | 14.821303 | 11.466768 | 0.029441 | 0.029752 | 0.029342 |
| is_constructible_test.test | RUN | 0.093213 | 0.183154 | 0.255900 | 0.000694 | 0.000747 | 0.001463 |
| insert_vs_emplace_test.test | RUN | 0.305811 | 1.176499 | 1.495991 | 0.001633 | 0.001740 | 0.001606 |
| hub_uses_allocator_test.test | RUN | 0.325902 | 1.004816 | 1.044370 | 0.001622 | 0.001674 | 0.001510 |
| hub_stability_test.test | RUN | 0.680357 | 4.749463 | 3.791522 | 0.002022 | 0.002069 | 0.001970 |
| hub_sort_test.test | RUN | 0.421276 | 2.152197 | 1.814990 | 0.746382 | 0.727936 | 0.694169 |
| hub_pocxx_test.test | RUN | 0.423485 | 2.512834 | 1.355552 | 0.001678 | 0.001724 | 0.001465 |
| hub_new_extended_alignment_test.test | RUN | 0.219294 | 0.764876 | 0.704983 | 0.001581 | 0.001666 | 0.001543 |
| hub_exception_safety_test.test | RUN | 0.991728 | 6.075478 | 3.874503 | 0.095199 | 0.095905 | 0.091575 |
| hub_empty_sort_test.test | RUN | 0.248124 | 0.700700 | 0.813826 | 0.001589 | 0.001663 | 0.001508 |
| hub_api_test.test | RUN | 2.896686 | 23.787506 | 12.367404 | 0.004391 | 0.004221 | 0.004009 |
| global_resource_test.test | RUN | 0.145135 | 0.461628 | 0.408207 | 0.001861 | 0.001548 | 0.001597 |
| flat_tree_test.test | RUN | 5.449229 | 37.305869 | 23.797128 | 0.001464 | 0.001638 | 0.001496 |
| flat_set_test.test | RUN | 6.651251 | 46.526756 | 31.096369 | 0.009735 | 0.009066 | 0.009325 |
| flat_set_adaptor_test.test | RUN | 5.035689 | 41.091704 | 24.317082 | 0.010334 | 0.009105 | 0.009780 |
| flat_map_test.test | RUN | 10.541660 | 69.491860 | 51.576852 | 0.011518 | 0.010622 | 0.010379 |
| flat_map_adaptor_test.test | RUN | 7.059549 | 50.364716 | 36.330947 | 0.010612 | 0.010399 | 0.010234 |
| explicit_inst_vector_test.test | RUN | 1.055125 | 6.929424 | 5.452802 | 0.001731 | 0.001683 | 0.001570 |
| explicit_inst_string_test.test | RUN | 1.549304 | 12.121496 | 7.514853 | 0.001645 | 0.001648 | 0.001504 |
| explicit_inst_static_vector_test.test | RUN | 0.133647 | 0.437204 | 0.483088 | 0.001608 | 0.001557 | 0.001500 |
| explicit_inst_stable_vector_test.test | RUN | 0.902059 | 4.338638 | 3.407519 | 0.001518 | 0.001571 | 0.001723 |
| explicit_inst_small_vector_test.test | RUN | 0.721937 | 3.882652 | 3.164893 | 0.001607 | 0.001581 | 0.001610 |
| explicit_inst_slist_test.test | RUN | 0.542589 | 3.596569 | 2.387092 | 0.001552 | 0.001604 | 0.001570 |
| explicit_inst_set_test.test | RUN | 0.757677 | 4.100864 | 2.843271 | 0.001633 | 0.001558 | 0.001608 |
| explicit_inst_map_test.test | RUN | 0.798988 | 4.243604 | 3.103705 | 0.001592 | 0.001643 | 0.001603 |
| explicit_inst_list_test.test | RUN | 0.184729 | 0.990385 | 0.777837 | 0.001628 | 0.001464 | 0.001623 |
| explicit_inst_flat_set_test.test | RUN | 4.394282 | 31.217480 | 18.578281 | 0.001558 | 0.001619 | 0.001565 |
| explicit_inst_flat_map_test.test | RUN | 4.861763 | 32.345487 | 20.737948 | 0.001533 | 0.001580 | 0.001506 |
| explicit_inst_devector_test.test | RUN | 0.589890 | 3.873914 | 2.615186 | 0.001489 | 0.001548 | 0.001642 |
| explicit_inst_deque_test.test | RUN | 0.592718 | 4.205475 | 2.795536 | 0.001633 | 0.001619 | 0.001517 |
| devector_test.test | RUN | 8.839030 | 50.043304 | 35.682986 | 0.004182 | 0.003902 | 0.005718 |
| devector_options_test.test | RUN | 0.381890 | 2.314111 | 1.521998 | 0.001932 | 0.001805 | 0.001708 |
| deque_test.test | RUN | 5.088598 | 25.624021 | 21.750031 | 0.484138 | 0.406510 | 0.525249 |
| deque_options_test.test | RUN | 0.284500 | 0.844151 | 1.035125 | 0.001716 | 0.001779 | 0.001701 |
| copy_move_algo_test.test | RUN | 0.264618 | 1.021131 | 0.931283 | 0.002076 | 0.001767 | 0.001640 |
| common_iterator_test.test | RUN | 0.018758 | 0.049165 | 0.048407 | 0.000706 | 0.000639 | 0.001551 |
| boost_iterator_comp_test.test | RUN | 0.376579 | 1.184284 | 1.267869 | 0.001516 | 0.001637 | 0.001663 |
| allocator_traits_test.test | RUN | 0.215780 | 0.525789 | 0.643743 | 0.001542 | 0.001542 | 0.001456 |
| alloc_full_test.test | RUN | 0.234763 | 1.106104 | 0.896430 | 0.004975 | 0.005259 | 0.005338 |
| alloc_basic_test.test | RUN | 0.201729 | 0.790476 | 0.719069 | 0.001858 | 0.001777 | 0.001835 |
| adaptive_pool_test.test | RUN | 3.050570 | 17.000401 | 8.741717 | 0.011173 | 0.010116 | 0.011339 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.935× | 0.943×, 0.926× | 1.012× |
| clang | 1.015× | 1.009×, 1.021× | 0.982× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.011868s | 0.011081s | 0.012182s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001103s | 0.001056s | 0.001017s | byte equality observed |
| alloc_full_test.test | 6 | 0.003573s | 0.003499s | 0.003651s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000980s | 0.000992s | 0.000980s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001017s | 0.001020s | 0.001020s | byte equality observed |
| common_iterator_test.test | 10 | 0.000469s | 0.000468s | 0.000992s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001503s | 0.001196s | 0.001301s | byte equality observed |
| deque_options_test.test | 10 | 0.001069s | 0.001076s | 0.001077s | byte equality observed |
| deque_test.test | 1 | 0.512635s | 0.437295s | 0.531281s | byte equality observed |
| devector_options_test.test | 10 | 0.001150s | 0.001124s | 0.001079s | byte equality observed |
| devector_test.test | 4 | 0.003881s | 0.003663s | 0.005382s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000922s | 0.000911s | 0.000944s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000928s | 0.000910s | 0.000923s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000937s | 0.000928s | 0.000913s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000930s | 0.000939s | 0.000919s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000925s | 0.000944s | 0.000915s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000939s | 0.000945s | 0.000918s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000951s | 0.000956s | 0.000928s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000929s | 0.000936s | 0.000910s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000940s | 0.000955s | 0.000943s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000929s | 0.000946s | 0.000948s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000929s | 0.000923s | 0.000910s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000940s | 0.000939s | 0.000922s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000935s | 0.000934s | 0.000918s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007579s | 0.007110s | 0.007077s | byte equality observed |
| flat_map_test.test | 3 | 0.008245s | 0.007676s | 0.007352s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007421s | 0.006681s | 0.007050s | byte equality observed |
| flat_set_test.test | 3 | 0.007297s | 0.006479s | 0.006835s | byte equality observed |
| flat_tree_test.test | 10 | 0.000955s | 0.000945s | 0.000952s | byte equality observed |
| global_resource_test.test | 10 | 0.000988s | 0.000980s | 0.000997s | byte equality observed |
| hub_api_test.test | 7 | 0.003049s | 0.002727s | 0.002689s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000965s | 0.000950s | 0.000975s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.066973s | 0.070455s | 0.067471s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001050s | 0.001060s | 0.001041s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001015s | 0.001066s | 0.000988s | byte equality observed |
| hub_sort_test.test | 1 | 0.581177s | 0.587896s | 0.564310s | byte equality observed |
| hub_stability_test.test | 10 | 0.001262s | 0.001239s | 0.001220s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000966s | 0.000954s | 0.000945s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000986s | 0.000963s | 0.000965s | byte equality observed |
| is_constructible_test.test | 10 | 0.000445s | 0.000430s | 0.000938s | byte equality observed |
| list_test.test | 1 | 0.020064s | 0.020287s | 0.020945s | byte equality observed |
| map_test.test | 2 | 0.010184s | 0.009991s | 0.009579s | byte equality observed |
| memory_resource_test.test | 10 | 0.000977s | 0.000984s | 0.000960s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000977s | 0.000988s | 0.000961s | byte equality observed |
| nest_api_test.test | 9 | 0.002009s | 0.002005s | 0.001991s | byte equality observed |
| nest_test.test | 10 | 0.001015s | 0.001022s | 0.001016s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001458s | 0.001473s | 0.001463s | byte equality observed |
| node_allocator_test.test | 3 | 0.008554s | 0.008721s | 0.008681s | byte equality observed |
| node_handle_test.test | 10 | 0.000979s | 0.001004s | 0.000957s | byte equality observed |
| null_iterators_test.test | 10 | 0.000980s | 0.000976s | 0.000947s | byte equality observed |
| pair_test.test | 10 | 0.000970s | 0.000966s | 0.000930s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000944s | 0.000963s | 0.000909s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000944s | 0.000938s | 0.000897s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000949s | 0.000931s | 0.000910s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000937s | 0.000917s | 0.000916s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000947s | 0.000928s | 0.000911s | byte equality observed |
| pmr_list_test.test | 10 | 0.000946s | 0.000939s | 0.000904s | byte equality observed |
| pmr_map_test.test | 10 | 0.000950s | 0.000926s | 0.000899s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000930s | 0.000942s | 0.000891s | byte equality observed |
| pmr_set_test.test | 10 | 0.000949s | 0.000970s | 0.000892s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000936s | 0.000915s | 0.000895s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000932s | 0.000904s | 0.000904s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000939s | 0.000941s | 0.000935s | byte equality observed |
| pmr_string_test.test | 10 | 0.000446s | 0.000437s | 0.000909s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000441s | 0.000443s | 0.000913s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000973s | 0.000986s | 0.000961s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000979s | 0.000984s | 0.000966s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000969s | 0.000970s | 0.000972s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000946s | 0.000936s | 0.001018s | byte equality observed |
| segtor_options_test.test | 10 | 0.001030s | 0.000996s | 0.001059s | byte equality observed |
| segtor_test.test | 1 | 0.428659s | 0.389114s | 0.442387s | byte equality observed |
| set_test.test | 2 | 0.014128s | 0.012771s | 0.013633s | byte equality observed |
| slist_test.test | 1 | 0.021008s | 0.020805s | 0.020754s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001067s | 0.001094s | 0.001071s | byte equality observed |
| small_vector_test.test | 4 | 0.002317s | 0.002086s | 0.004481s | byte equality observed |
| stable_vector_test.test | 1 | 0.035013s | 0.035874s | 0.037098s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001053s | 0.001038s | 0.001084s | byte equality observed |
| static_vector_test.test | 10 | 0.001358s | 0.001296s | 0.001317s | byte equality observed |
| string_options_test.test | 10 | 0.001028s | 0.001042s | 0.000999s | byte equality observed |
| string_test.test | 2 | 0.012739s | 0.012184s | 0.013060s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000976s | 0.000991s | 0.000976s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001010s | 0.001042s | 0.001013s | byte equality observed |
| throw_exception_test.test | 10 | 0.000948s | 0.000972s | 0.000943s | byte equality observed |
| tree_test.test | 10 | 0.000930s | 0.000957s | 0.000943s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001022s | 0.001014s | 0.001007s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000961s | 0.000957s | 0.000952s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000449s | 0.000445s | 0.000921s | byte equality observed |
| vector_options_test.test | 10 | 0.001117s | 0.001112s | 0.001097s | byte equality observed |
| vector_test.test | 3 | 0.004044s | 0.003953s | 0.006128s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
