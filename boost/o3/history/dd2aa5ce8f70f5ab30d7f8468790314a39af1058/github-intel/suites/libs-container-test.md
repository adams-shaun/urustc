# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.002617 | 30.424380 | 25.658173 | 0.004727 | 0.004529 | 0.006314 |
| vector_options_test.test | RUN | 0.284585 | 1.375982 | 1.029314 | 0.001489 | 0.001497 | 0.001624 |
| uses_allocator_test.test | RUN | 0.044996 | 0.105101 | 0.127388 | 0.000480 | 0.000492 | 0.001432 |
| uses_allocator_construction_test.test | RUN | 0.147207 | 0.404679 | 0.460337 | 0.001159 | 0.001254 | 0.001502 |
| unsynchronized_pool_resource_test.test | RUN | 0.191560 | 1.261805 | 0.618898 | 0.001444 | 0.001325 | 0.001564 |
| tree_test.test | RUN | 0.820139 | 4.471816 | 3.648293 | 0.001178 | 0.001258 | 0.001447 |
| throw_exception_test.test | RUN | 0.106277 | 0.258411 | 0.311975 | 0.001158 | 0.001227 | 0.001474 |
| synchronized_pool_resource_test.test | RUN | 0.178525 | 1.209657 | 0.609445 | 0.001236 | 0.001259 | 0.001401 |
| string_view_compat_test.test | RUN | 0.323097 | 2.401872 | 1.196387 | 0.001150 | 0.001214 | 0.001430 |
| string_test.test | RUN | 1.585264 | 9.370010 | 6.713059 | 0.013475 | 0.012658 | 0.013527 |
| string_options_test.test | RUN | 0.264058 | 1.813163 | 0.939553 | 0.001297 | 0.001402 | 0.001555 |
| static_vector_test.test | RUN | 1.540244 | 7.872765 | 6.710166 | 0.001742 | 0.002102 | 0.002024 |
| static_vector_options_test.test | RUN | 0.185558 | 0.522421 | 0.578617 | 0.001580 | 0.001432 | 0.001428 |
| stable_vector_test.test | RUN | 3.639814 | 16.454440 | 13.322086 | 0.033471 | 0.033196 | 0.035125 |
| small_vector_test.test | RUN | 2.413265 | 11.514377 | 9.541648 | 0.002896 | 0.002574 | 0.004538 |
| small_vector_options_test.test | RUN | 0.322361 | 1.370782 | 1.219120 | 0.001412 | 0.001528 | 0.001516 |
| slist_test.test | RUN | 2.100870 | 10.454421 | 8.374231 | 0.022879 | 0.023652 | 0.022757 |
| set_test.test | RUN | 3.082970 | 19.327152 | 15.450443 | 0.015142 | 0.013299 | 0.014187 |
| segtor_test.test | RUN | 4.223553 | 21.199263 | 16.989407 | 0.472260 | 0.470637 | 0.478452 |
| segtor_options_test.test | RUN | 0.219270 | 0.590714 | 0.710122 | 0.001370 | 0.001530 | 0.001475 |
| scoped_allocator_usage_test.test | RUN | 0.753966 | 3.143016 | 2.780753 | 0.001408 | 0.001212 | 0.001557 |
| scoped_allocator_adaptor_test.test | RUN | 0.362839 | 0.809502 | 1.204210 | 0.001330 | 0.001264 | 0.001446 |
| resource_adaptor_test.test | RUN | 0.168343 | 0.514880 | 0.526922 | 0.001355 | 0.001247 | 0.001616 |
| polymorphic_allocator_test.test | RUN | 0.151601 | 0.411183 | 0.432424 | 0.001321 | 0.001299 | 0.001284 |
| pmr_vector_test.test | RUN | 0.077663 | 0.151542 | 0.225962 | 0.000505 | 0.000448 | 0.001371 |
| pmr_string_test.test | RUN | 0.154025 | 0.322495 | 0.418977 | 0.000485 | 0.000543 | 0.001257 |
| pmr_stable_vector_test.test | RUN | 0.180381 | 0.530778 | 0.623810 | 0.001217 | 0.001151 | 0.001267 |
| pmr_small_vector_test.test | RUN | 0.096114 | 0.208763 | 0.297006 | 0.001334 | 0.001129 | 0.001660 |
| pmr_slist_test.test | RUN | 0.141919 | 0.685262 | 0.622932 | 0.001284 | 0.001288 | 0.001248 |
| pmr_set_test.test | RUN | 0.154536 | 0.348795 | 0.461850 | 0.001189 | 0.001271 | 0.001361 |
| pmr_nest_test.test | RUN | 0.118984 | 0.242514 | 0.313145 | 0.001186 | 0.001185 | 0.001420 |
| pmr_map_test.test | RUN | 0.162050 | 0.356085 | 0.467101 | 0.001328 | 0.001213 | 0.001424 |
| pmr_list_test.test | RUN | 0.107816 | 0.224556 | 0.297747 | 0.001161 | 0.001241 | 0.001450 |
| pmr_hub_test.test | RUN | 0.142052 | 0.317012 | 0.373714 | 0.001379 | 0.001222 | 0.001478 |
| pmr_flat_set_test.test | RUN | 0.109335 | 0.242920 | 0.326112 | 0.001205 | 0.001286 | 0.001417 |
| pmr_flat_map_test.test | RUN | 0.130755 | 0.284544 | 0.379643 | 0.001228 | 0.001147 | 0.001408 |
| pmr_devector_test.test | RUN | 0.086192 | 0.247892 | 0.290996 | 0.001390 | 0.001149 | 0.001477 |
| pmr_deque_test.test | RUN | 0.082864 | 0.201926 | 0.291065 | 0.001210 | 0.001135 | 0.001458 |
| pair_test.test | RUN | 0.217156 | 0.473506 | 0.642097 | 0.001289 | 0.001364 | 0.001309 |
| null_iterators_test.test | RUN | 0.338123 | 0.963151 | 1.082637 | 0.001505 | 0.001326 | 0.001358 |
| node_handle_test.test | RUN | 0.150905 | 1.261357 | 0.440390 | 0.001199 | 0.001408 | 0.001249 |
| node_allocator_test.test | RUN | 2.522456 | 13.313178 | 10.465954 | 0.010537 | 0.009889 | 0.009997 |
| new_delete_resource_test.test | RUN | 0.198584 | 0.759480 | 0.618602 | 0.001907 | 0.001809 | 0.001997 |
| nest_test.test | RUN | 0.420196 | 3.498243 | 2.163017 | 0.001254 | 0.001302 | 0.001520 |
| nest_api_test.test | RUN | 0.902358 | 6.794665 | 4.285677 | 0.002324 | 0.002702 | 0.002682 |
| monotonic_buffer_resource_test.test | RUN | 0.200228 | 1.348397 | 0.625683 | 0.001284 | 0.001448 | 0.001316 |
| memory_resource_test.test | RUN | 0.115354 | 0.385049 | 0.361052 | 0.001335 | 0.001375 | 0.001343 |
| map_test.test | RUN | 4.323193 | 22.027553 | 21.824105 | 0.011240 | 0.011689 | 0.009968 |
| list_test.test | RUN | 2.304703 | 11.404503 | 9.050914 | 0.022853 | 0.023712 | 0.021509 |
| is_constructible_test.test | RUN | 0.071423 | 0.136598 | 0.198900 | 0.000525 | 0.000556 | 0.001230 |
| insert_vs_emplace_test.test | RUN | 0.233500 | 0.882675 | 1.215085 | 0.001488 | 0.001365 | 0.001362 |
| hub_uses_allocator_test.test | RUN | 0.277337 | 0.769352 | 0.752156 | 0.001432 | 0.001317 | 0.001597 |
| hub_stability_test.test | RUN | 0.531924 | 3.597835 | 2.987050 | 0.001419 | 0.001782 | 0.001879 |
| hub_sort_test.test | RUN | 0.326189 | 1.586160 | 1.423227 | 0.528075 | 0.549474 | 0.523621 |
| hub_pocxx_test.test | RUN | 0.286094 | 1.872168 | 1.035269 | 0.001304 | 0.001494 | 0.001408 |
| hub_new_extended_alignment_test.test | RUN | 0.170712 | 0.559729 | 0.551106 | 0.001260 | 0.001552 | 0.001407 |
| hub_exception_safety_test.test | RUN | 0.732942 | 4.562278 | 2.941735 | 0.073119 | 0.071554 | 0.082753 |
| hub_empty_sort_test.test | RUN | 0.190955 | 0.522474 | 0.646834 | 0.001313 | 0.001401 | 0.001323 |
| hub_api_test.test | RUN | 2.226172 | 17.733902 | 9.715412 | 0.003546 | 0.003151 | 0.003411 |
| global_resource_test.test | RUN | 0.106696 | 0.346284 | 0.341192 | 0.001253 | 0.001507 | 0.001540 |
| flat_tree_test.test | RUN | 4.104974 | 27.958718 | 18.572571 | 0.001228 | 0.001275 | 0.001176 |
| flat_set_test.test | RUN | 4.940022 | 35.290357 | 24.193698 | 0.007407 | 0.007204 | 0.007092 |
| flat_set_adaptor_test.test | RUN | 3.796450 | 31.395321 | 18.834735 | 0.007747 | 0.007568 | 0.007295 |
| flat_map_test.test | RUN | 7.966141 | 53.293249 | 39.242939 | 0.008449 | 0.008243 | 0.008136 |
| flat_map_adaptor_test.test | RUN | 5.303645 | 38.741299 | 27.547692 | 0.008090 | 0.007413 | 0.007766 |
| explicit_inst_vector_test.test | RUN | 0.800011 | 5.323992 | 4.043198 | 0.001325 | 0.001199 | 0.001190 |
| explicit_inst_string_test.test | RUN | 1.150220 | 9.227991 | 5.542722 | 0.001436 | 0.001411 | 0.001357 |
| explicit_inst_static_vector_test.test | RUN | 0.102137 | 0.325456 | 0.376815 | 0.001163 | 0.001273 | 0.001258 |
| explicit_inst_stable_vector_test.test | RUN | 0.671373 | 3.276216 | 2.600806 | 0.001286 | 0.001370 | 0.001209 |
| explicit_inst_small_vector_test.test | RUN | 0.553998 | 3.007051 | 2.295923 | 0.001350 | 0.001369 | 0.001170 |
| explicit_inst_slist_test.test | RUN | 0.422909 | 2.740091 | 1.842795 | 0.001206 | 0.001435 | 0.001245 |
| explicit_inst_set_test.test | RUN | 0.565494 | 3.129798 | 2.150182 | 0.001329 | 0.001408 | 0.001375 |
| explicit_inst_map_test.test | RUN | 0.635539 | 3.244842 | 2.333936 | 0.001395 | 0.001222 | 0.001236 |
| explicit_inst_list_test.test | RUN | 0.146414 | 0.749182 | 0.592688 | 0.001142 | 0.001377 | 0.001357 |
| explicit_inst_flat_set_test.test | RUN | 3.337204 | 23.529543 | 14.036079 | 0.001268 | 0.001206 | 0.001217 |
| explicit_inst_flat_map_test.test | RUN | 3.678469 | 24.552568 | 15.632711 | 0.001241 | 0.001409 | 0.001377 |
| explicit_inst_devector_test.test | RUN | 0.452701 | 2.837560 | 1.997312 | 0.001436 | 0.001206 | 0.001135 |
| explicit_inst_deque_test.test | RUN | 0.464072 | 3.123375 | 2.051326 | 0.001374 | 0.001257 | 0.001173 |
| devector_test.test | RUN | 6.908259 | 38.381963 | 26.163076 | 0.003237 | 0.002956 | 0.003950 |
| devector_options_test.test | RUN | 0.301227 | 1.713113 | 1.089890 | 0.001816 | 0.001441 | 0.001633 |
| deque_test.test | RUN | 3.904384 | 21.852594 | 17.838730 | 0.375575 | 0.359337 | 0.447877 |
| deque_options_test.test | RUN | 0.215913 | 0.605713 | 0.761168 | 0.001575 | 0.001352 | 0.001502 |
| copy_move_algo_test.test | RUN | 0.206799 | 0.744351 | 0.689545 | 0.001783 | 0.001566 | 0.001502 |
| common_iterator_test.test | RUN | 0.014303 | 0.036057 | 0.039563 | 0.000476 | 0.000507 | 0.001128 |
| boost_iterator_comp_test.test | RUN | 0.303621 | 0.898164 | 1.018886 | 0.001207 | 0.001211 | 0.001250 |
| allocator_traits_test.test | RUN | 0.174250 | 0.391836 | 0.403810 | 0.001028 | 0.001234 | 0.001403 |
| alloc_full_test.test | RUN | 0.184135 | 0.841261 | 0.658482 | 0.003922 | 0.003700 | 0.004204 |
| alloc_basic_test.test | RUN | 0.159628 | 0.591695 | 0.513265 | 0.001501 | 0.001413 | 0.001361 |
| adaptive_pool_test.test | RUN | 2.400223 | 10.320028 | 10.365388 | 0.009772 | 0.008018 | 0.012794 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.011×, 0.984× | 0.989× |
| clang | 1.080× | 1.106×, 1.054× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.009204s | 0.008456s | 0.009647s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000858s | 0.000859s | 0.000831s | byte equality observed |
| alloc_full_test.test | 7 | 0.002649s | 0.002710s | 0.002849s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000798s | 0.000802s | 0.000807s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000819s | 0.000815s | 0.000831s | byte equality observed |
| common_iterator_test.test | 10 | 0.000376s | 0.000379s | 0.000791s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001201s | 0.000902s | 0.001009s | byte equality observed |
| deque_options_test.test | 10 | 0.000830s | 0.000848s | 0.000844s | byte equality observed |
| deque_test.test | 1 | 0.376087s | 0.377004s | 0.454600s | byte equality observed |
| devector_options_test.test | 10 | 0.000891s | 0.000859s | 0.000845s | byte equality observed |
| devector_test.test | 5 | 0.002960s | 0.002883s | 0.003670s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000735s | 0.000726s | 0.000708s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000718s | 0.000719s | 0.000714s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000718s | 0.000727s | 0.000730s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000726s | 0.000718s | 0.000729s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000714s | 0.000710s | 0.000716s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000707s | 0.000703s | 0.000714s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000720s | 0.000710s | 0.000727s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000729s | 0.000706s | 0.000724s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000717s | 0.000694s | 0.000727s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000768s | 0.000708s | 0.000728s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000732s | 0.000697s | 0.000753s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000759s | 0.000694s | 0.000761s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000736s | 0.000706s | 0.000750s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005695s | 0.005390s | 0.005419s | byte equality observed |
| flat_map_test.test | 3 | 0.006167s | 0.005633s | 0.005724s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005552s | 0.004917s | 0.005455s | byte equality observed |
| flat_set_test.test | 4 | 0.005638s | 0.004927s | 0.005333s | byte equality observed |
| flat_tree_test.test | 10 | 0.000739s | 0.000726s | 0.000785s | byte equality observed |
| global_resource_test.test | 10 | 0.000761s | 0.000753s | 0.000791s | byte equality observed |
| hub_api_test.test | 8 | 0.002378s | 0.002258s | 0.002260s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000746s | 0.000742s | 0.000765s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.055041s | 0.057422s | 0.055662s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000803s | 0.000800s | 0.000795s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000829s | 0.000796s | 0.000787s | byte equality observed |
| hub_sort_test.test | 1 | 0.435585s | 0.447117s | 0.424181s | byte equality observed |
| hub_stability_test.test | 10 | 0.000992s | 0.001017s | 0.001017s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000775s | 0.000753s | 0.000792s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000791s | 0.000787s | 0.000800s | byte equality observed |
| is_constructible_test.test | 10 | 0.000347s | 0.000355s | 0.000751s | byte equality observed |
| list_test.test | 2 | 0.016023s | 0.016122s | 0.016852s | byte equality observed |
| map_test.test | 3 | 0.007564s | 0.007156s | 0.007453s | byte equality observed |
| memory_resource_test.test | 10 | 0.000774s | 0.000754s | 0.000785s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000793s | 0.000762s | 0.000794s | byte equality observed |
| nest_api_test.test | 10 | 0.001684s | 0.001632s | 0.001674s | byte equality observed |
| nest_test.test | 10 | 0.000807s | 0.000784s | 0.000807s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001172s | 0.001155s | 0.001190s | byte equality observed |
| node_allocator_test.test | 3 | 0.006842s | 0.006790s | 0.006977s | byte equality observed |
| node_handle_test.test | 10 | 0.000783s | 0.000744s | 0.000781s | byte equality observed |
| null_iterators_test.test | 10 | 0.000784s | 0.000764s | 0.000772s | byte equality observed |
| pair_test.test | 10 | 0.000784s | 0.000748s | 0.000780s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000767s | 0.000753s | 0.000757s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000759s | 0.000747s | 0.000780s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000756s | 0.000753s | 0.000767s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000750s | 0.000735s | 0.000747s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000749s | 0.000764s | 0.000755s | byte equality observed |
| pmr_list_test.test | 10 | 0.000746s | 0.000758s | 0.000741s | byte equality observed |
| pmr_map_test.test | 10 | 0.000747s | 0.000748s | 0.000771s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000730s | 0.000744s | 0.000756s | byte equality observed |
| pmr_set_test.test | 10 | 0.000752s | 0.000753s | 0.000799s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000745s | 0.000739s | 0.000775s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000753s | 0.000755s | 0.000807s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000750s | 0.000770s | 0.000816s | byte equality observed |
| pmr_string_test.test | 10 | 0.000356s | 0.000352s | 0.000811s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000353s | 0.000361s | 0.000783s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000803s | 0.000809s | 0.000828s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000792s | 0.000817s | 0.000848s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000798s | 0.000801s | 0.000819s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000815s | 0.000839s | 0.000823s | byte equality observed |
| segtor_options_test.test | 10 | 0.000828s | 0.000831s | 0.000804s | byte equality observed |
| segtor_test.test | 1 | 0.295344s | 0.286366s | 0.326547s | byte equality observed |
| set_test.test | 2 | 0.010906s | 0.009648s | 0.010513s | byte equality observed |
| slist_test.test | 2 | 0.017081s | 0.016951s | 0.016976s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000866s | 0.000838s | 0.000837s | byte equality observed |
| small_vector_test.test | 7 | 0.001708s | 0.001644s | 0.002804s | byte equality observed |
| stable_vector_test.test | 1 | 0.028146s | 0.027851s | 0.028630s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000843s | 0.000818s | 0.000803s | byte equality observed |
| static_vector_test.test | 10 | 0.001075s | 0.001011s | 0.001018s | byte equality observed |
| string_options_test.test | 10 | 0.000790s | 0.000823s | 0.000780s | byte equality observed |
| string_test.test | 2 | 0.009303s | 0.008940s | 0.009354s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000772s | 0.000791s | 0.000754s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000808s | 0.000813s | 0.000809s | byte equality observed |
| throw_exception_test.test | 10 | 0.000757s | 0.000750s | 0.000741s | byte equality observed |
| tree_test.test | 10 | 0.000739s | 0.000762s | 0.000732s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000798s | 0.000806s | 0.000812s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000757s | 0.000750s | 0.000769s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000363s | 0.000358s | 0.000717s | byte equality observed |
| vector_options_test.test | 10 | 0.000924s | 0.000875s | 0.000873s | byte equality observed |
| vector_test.test | 5 | 0.003099s | 0.003144s | 0.003977s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
