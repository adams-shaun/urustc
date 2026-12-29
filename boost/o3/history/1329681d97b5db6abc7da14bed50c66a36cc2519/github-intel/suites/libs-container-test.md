# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.040314 | 30.469911 | 24.158412 | 0.004556 | 0.004593 | 0.005867 |
| vector_options_test.test | RUN | 0.274076 | 1.305401 | 0.976006 | 0.001426 | 0.001655 | 0.001347 |
| uses_allocator_test.test | RUN | 0.043904 | 0.100168 | 0.124725 | 0.000489 | 0.000583 | 0.001306 |
| uses_allocator_construction_test.test | RUN | 0.132901 | 0.381200 | 0.444996 | 0.001194 | 0.001304 | 0.001141 |
| unsynchronized_pool_resource_test.test | RUN | 0.181739 | 1.223466 | 0.592661 | 0.001360 | 0.001490 | 0.001180 |
| tree_test.test | RUN | 0.824380 | 4.610296 | 3.455389 | 0.001316 | 0.001421 | 0.001225 |
| throw_exception_test.test | RUN | 0.101033 | 0.247242 | 0.299721 | 0.001236 | 0.001458 | 0.001178 |
| synchronized_pool_resource_test.test | RUN | 0.183227 | 1.219097 | 0.581904 | 0.001478 | 0.001443 | 0.001334 |
| string_view_compat_test.test | RUN | 0.323562 | 2.456991 | 1.146458 | 0.001256 | 0.001469 | 0.001196 |
| string_test.test | RUN | 1.591094 | 9.545308 | 6.368141 | 0.013078 | 0.013084 | 0.013336 |
| string_options_test.test | RUN | 0.263810 | 1.978214 | 0.921023 | 0.001341 | 0.001626 | 0.001250 |
| static_vector_test.test | RUN | 1.527550 | 8.038375 | 6.382618 | 0.001896 | 0.001874 | 0.001690 |
| static_vector_options_test.test | RUN | 0.176597 | 0.472951 | 0.554370 | 0.001452 | 0.001588 | 0.001436 |
| stable_vector_test.test | RUN | 3.645910 | 16.789369 | 12.446780 | 0.031548 | 0.032726 | 0.032837 |
| small_vector_test.test | RUN | 2.392600 | 11.622804 | 8.910291 | 0.002680 | 0.002710 | 0.004383 |
| small_vector_options_test.test | RUN | 0.307673 | 1.347323 | 1.122720 | 0.001387 | 0.001384 | 0.001351 |
| slist_test.test | RUN | 2.055111 | 10.604771 | 7.808183 | 0.022838 | 0.023517 | 0.022213 |
| set_test.test | RUN | 2.981457 | 19.500924 | 14.396154 | 0.013659 | 0.013140 | 0.013406 |
| segtor_test.test | RUN | 4.186543 | 21.315399 | 16.228476 | 0.749286 | 0.743381 | 0.726898 |
| segtor_options_test.test | RUN | 0.205738 | 0.603773 | 0.714729 | 0.001355 | 0.001446 | 0.001258 |
| scoped_allocator_usage_test.test | RUN | 0.710862 | 3.126698 | 2.659629 | 0.001359 | 0.001491 | 0.001158 |
| scoped_allocator_adaptor_test.test | RUN | 0.333488 | 0.873548 | 1.137717 | 0.001292 | 0.001216 | 0.001102 |
| resource_adaptor_test.test | RUN | 0.167024 | 0.509423 | 0.481706 | 0.001390 | 0.001223 | 0.001156 |
| polymorphic_allocator_test.test | RUN | 0.131944 | 0.396980 | 0.411270 | 0.001264 | 0.001510 | 0.001076 |
| pmr_vector_test.test | RUN | 0.074713 | 0.148470 | 0.193766 | 0.000529 | 0.000573 | 0.001160 |
| pmr_string_test.test | RUN | 0.144248 | 0.310749 | 0.417760 | 0.000559 | 0.000607 | 0.001055 |
| pmr_stable_vector_test.test | RUN | 0.172816 | 0.528250 | 0.582552 | 0.001316 | 0.001298 | 0.001110 |
| pmr_small_vector_test.test | RUN | 0.088000 | 0.204732 | 0.277366 | 0.001376 | 0.001262 | 0.001113 |
| pmr_slist_test.test | RUN | 0.134211 | 0.713187 | 0.604410 | 0.001159 | 0.001397 | 0.001214 |
| pmr_set_test.test | RUN | 0.139148 | 0.352735 | 0.425971 | 0.001111 | 0.001414 | 0.001112 |
| pmr_nest_test.test | RUN | 0.107206 | 0.236841 | 0.277358 | 0.001310 | 0.001302 | 0.001217 |
| pmr_map_test.test | RUN | 0.149433 | 0.364519 | 0.435794 | 0.001153 | 0.001229 | 0.001116 |
| pmr_list_test.test | RUN | 0.097946 | 0.221813 | 0.279730 | 0.001233 | 0.001236 | 0.001076 |
| pmr_hub_test.test | RUN | 0.131287 | 0.308712 | 0.378432 | 0.001157 | 0.001221 | 0.001220 |
| pmr_flat_set_test.test | RUN | 0.102800 | 0.242754 | 0.338795 | 0.001120 | 0.001192 | 0.001069 |
| pmr_flat_map_test.test | RUN | 0.125031 | 0.278028 | 0.361419 | 0.001129 | 0.001261 | 0.001133 |
| pmr_devector_test.test | RUN | 0.084422 | 0.246323 | 0.286802 | 0.001280 | 0.001346 | 0.001074 |
| pmr_deque_test.test | RUN | 0.081543 | 0.206552 | 0.267746 | 0.001092 | 0.001477 | 0.001177 |
| pair_test.test | RUN | 0.207397 | 0.490785 | 0.614245 | 0.001258 | 0.001357 | 0.001171 |
| null_iterators_test.test | RUN | 0.326136 | 0.968697 | 0.986611 | 0.001391 | 0.001496 | 0.001149 |
| node_handle_test.test | RUN | 0.146755 | 1.231900 | 0.417995 | 0.001445 | 0.001556 | 0.001125 |
| node_allocator_test.test | RUN | 2.249664 | 13.078717 | 9.610960 | 0.009957 | 0.009183 | 0.009234 |
| new_delete_resource_test.test | RUN | 0.180422 | 0.731454 | 0.582191 | 0.001730 | 0.001988 | 0.001664 |
| nest_test.test | RUN | 0.484673 | 3.502779 | 2.120735 | 0.001328 | 0.001559 | 0.001167 |
| nest_api_test.test | RUN | 0.871805 | 6.740343 | 4.167214 | 0.001947 | 0.002592 | 0.002226 |
| monotonic_buffer_resource_test.test | RUN | 0.187099 | 1.343469 | 0.602331 | 0.001226 | 0.001565 | 0.001098 |
| memory_resource_test.test | RUN | 0.107023 | 0.373183 | 0.349024 | 0.001247 | 0.001387 | 0.001270 |
| map_test.test | RUN | 4.250310 | 22.288987 | 20.264349 | 0.010758 | 0.010291 | 0.009677 |
| list_test.test | RUN | 2.266299 | 11.403918 | 8.515582 | 0.022056 | 0.022325 | 0.022093 |
| is_constructible_test.test | RUN | 0.064222 | 0.134603 | 0.184868 | 0.000497 | 0.000647 | 0.001221 |
| insert_vs_emplace_test.test | RUN | 0.229439 | 0.879048 | 1.159840 | 0.001370 | 0.001551 | 0.001349 |
| hub_uses_allocator_test.test | RUN | 0.239966 | 0.747199 | 0.747888 | 0.001348 | 0.001533 | 0.001221 |
| hub_stability_test.test | RUN | 0.517272 | 3.550960 | 2.873436 | 0.001473 | 0.001639 | 0.001558 |
| hub_sort_test.test | RUN | 0.320478 | 1.585257 | 1.378427 | 0.543548 | 0.553108 | 0.504755 |
| hub_pocxx_test.test | RUN | 0.302877 | 1.905100 | 0.998051 | 0.001211 | 0.001466 | 0.001131 |
| hub_new_extended_alignment_test.test | RUN | 0.163247 | 0.543810 | 0.521912 | 0.001494 | 0.001460 | 0.001110 |
| hub_exception_safety_test.test | RUN | 0.737481 | 4.514669 | 2.898940 | 0.065905 | 0.072187 | 0.062924 |
| hub_empty_sort_test.test | RUN | 0.181669 | 0.515863 | 0.608796 | 0.001345 | 0.001418 | 0.001198 |
| hub_api_test.test | RUN | 2.265255 | 18.077376 | 9.324097 | 0.003582 | 0.003496 | 0.003093 |
| global_resource_test.test | RUN | 0.105654 | 0.345535 | 0.309912 | 0.001139 | 0.001312 | 0.001248 |
| flat_tree_test.test | RUN | 4.135389 | 28.028051 | 17.736865 | 0.001149 | 0.001325 | 0.001262 |
| flat_set_test.test | RUN | 5.020597 | 35.580095 | 22.934180 | 0.007400 | 0.006962 | 0.006776 |
| flat_set_adaptor_test.test | RUN | 3.786844 | 31.178506 | 17.683525 | 0.007520 | 0.007163 | 0.006983 |
| flat_map_test.test | RUN | 8.041989 | 52.476979 | 37.066475 | 0.008692 | 0.008160 | 0.007635 |
| flat_map_adaptor_test.test | RUN | 5.304513 | 37.990600 | 25.852044 | 0.007858 | 0.007461 | 0.007324 |
| explicit_inst_vector_test.test | RUN | 0.777307 | 5.143496 | 4.038930 | 0.001193 | 0.001390 | 0.001185 |
| explicit_inst_string_test.test | RUN | 1.140099 | 9.141601 | 5.690414 | 0.001262 | 0.001290 | 0.001210 |
| explicit_inst_static_vector_test.test | RUN | 0.093886 | 0.325005 | 0.385552 | 0.001221 | 0.001383 | 0.001193 |
| explicit_inst_stable_vector_test.test | RUN | 0.656723 | 3.238498 | 2.564899 | 0.001319 | 0.001375 | 0.001156 |
| explicit_inst_small_vector_test.test | RUN | 0.527247 | 2.926799 | 2.318501 | 0.001231 | 0.001268 | 0.001020 |
| explicit_inst_slist_test.test | RUN | 0.402722 | 2.679383 | 1.813419 | 0.001290 | 0.001327 | 0.001250 |
| explicit_inst_set_test.test | RUN | 0.549804 | 3.070380 | 2.062905 | 0.001203 | 0.001553 | 0.001233 |
| explicit_inst_map_test.test | RUN | 0.596374 | 3.262546 | 2.278674 | 0.001179 | 0.001501 | 0.001150 |
| explicit_inst_list_test.test | RUN | 0.135329 | 0.742157 | 0.584126 | 0.001329 | 0.001511 | 0.001054 |
| explicit_inst_flat_set_test.test | RUN | 3.276758 | 23.321185 | 13.476957 | 0.001328 | 0.001252 | 0.001190 |
| explicit_inst_flat_map_test.test | RUN | 3.647032 | 24.543051 | 15.066865 | 0.001232 | 0.001407 | 0.001066 |
| explicit_inst_devector_test.test | RUN | 0.445030 | 2.844686 | 1.888819 | 0.001263 | 0.001225 | 0.001161 |
| explicit_inst_deque_test.test | RUN | 0.444452 | 3.082107 | 2.049700 | 0.001173 | 0.001449 | 0.001143 |
| devector_test.test | RUN | 6.833677 | 38.443773 | 27.913331 | 0.003265 | 0.003016 | 0.003637 |
| devector_options_test.test | RUN | 0.275188 | 1.689021 | 1.108173 | 0.001443 | 0.001583 | 0.001419 |
| deque_test.test | RUN | 3.838871 | 19.747359 | 14.365177 | 0.358821 | 0.364149 | 0.464452 |
| deque_options_test.test | RUN | 0.217213 | 0.581807 | 0.720381 | 0.001393 | 0.001404 | 0.001225 |
| copy_move_algo_test.test | RUN | 0.194694 | 0.737945 | 0.641080 | 0.001682 | 0.001444 | 0.001418 |
| common_iterator_test.test | RUN | 0.013537 | 0.036426 | 0.037580 | 0.000459 | 0.000514 | 0.001027 |
| boost_iterator_comp_test.test | RUN | 0.280917 | 0.865447 | 1.013100 | 0.001229 | 0.001290 | 0.001142 |
| allocator_traits_test.test | RUN | 0.160092 | 0.374998 | 0.464367 | 0.001231 | 0.001145 | 0.001147 |
| alloc_full_test.test | RUN | 0.179521 | 0.813966 | 0.705966 | 0.004054 | 0.004118 | 0.003950 |
| alloc_basic_test.test | RUN | 0.156512 | 0.576519 | 0.519987 | 0.001320 | 0.001280 | 0.001182 |
| adaptive_pool_test.test | RUN | 2.336331 | 13.034570 | 9.777483 | 0.008530 | 0.007926 | 0.012592 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 1.011×, 1.009× | 1.006× |
| clang | 1.069× | 1.068×, 1.070× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008832s | 0.008306s | 0.009034s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000789s | 0.000792s | 0.000794s | byte equality observed |
| alloc_full_test.test | 8 | 0.002673s | 0.002724s | 0.002831s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000785s | 0.000781s | 0.000770s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000791s | 0.000759s | 0.000782s | byte equality observed |
| common_iterator_test.test | 10 | 0.000375s | 0.000370s | 0.000761s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001162s | 0.000898s | 0.001004s | byte equality observed |
| deque_options_test.test | 10 | 0.000844s | 0.000847s | 0.000820s | byte equality observed |
| deque_test.test | 1 | 0.367538s | 0.370302s | 0.445236s | byte equality observed |
| devector_options_test.test | 10 | 0.000880s | 0.000836s | 0.000832s | byte equality observed |
| devector_test.test | 6 | 0.002861s | 0.002769s | 0.003597s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000709s | 0.000710s | 0.000703s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000706s | 0.000706s | 0.000709s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000724s | 0.000717s | 0.000705s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000714s | 0.000715s | 0.000712s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000704s | 0.000696s | 0.000700s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000715s | 0.000704s | 0.000702s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000712s | 0.000709s | 0.000702s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000701s | 0.000711s | 0.000698s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000713s | 0.000714s | 0.000697s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000720s | 0.000704s | 0.000695s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000703s | 0.000706s | 0.000685s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000718s | 0.000716s | 0.000690s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000708s | 0.000712s | 0.000688s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005639s | 0.005316s | 0.005367s | byte equality observed |
| flat_map_test.test | 4 | 0.006133s | 0.005673s | 0.005474s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005461s | 0.004981s | 0.005267s | byte equality observed |
| flat_set_test.test | 4 | 0.005387s | 0.004801s | 0.005143s | byte equality observed |
| flat_tree_test.test | 10 | 0.000725s | 0.000716s | 0.000705s | byte equality observed |
| global_resource_test.test | 10 | 0.000756s | 0.000747s | 0.000738s | byte equality observed |
| hub_api_test.test | 8 | 0.002378s | 0.002209s | 0.002153s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000727s | 0.000727s | 0.000712s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.049253s | 0.052904s | 0.052306s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000748s | 0.000737s | 0.000731s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000785s | 0.000761s | 0.000743s | byte equality observed |
| hub_sort_test.test | 1 | 0.428645s | 0.436912s | 0.410241s | byte equality observed |
| hub_stability_test.test | 10 | 0.000955s | 0.000949s | 0.000998s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000753s | 0.000739s | 0.000758s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000745s | 0.000734s | 0.000769s | byte equality observed |
| is_constructible_test.test | 10 | 0.000343s | 0.000332s | 0.000714s | byte equality observed |
| list_test.test | 2 | 0.015233s | 0.015384s | 0.015867s | byte equality observed |
| map_test.test | 3 | 0.007537s | 0.007253s | 0.007198s | byte equality observed |
| memory_resource_test.test | 10 | 0.000742s | 0.000756s | 0.000763s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000754s | 0.000762s | 0.000773s | byte equality observed |
| nest_api_test.test | 10 | 0.001633s | 0.001633s | 0.001656s | byte equality observed |
| nest_test.test | 10 | 0.000775s | 0.000800s | 0.000789s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001116s | 0.001107s | 0.001116s | byte equality observed |
| node_allocator_test.test | 3 | 0.006515s | 0.006519s | 0.006646s | byte equality observed |
| node_handle_test.test | 10 | 0.000757s | 0.000753s | 0.000758s | byte equality observed |
| null_iterators_test.test | 10 | 0.000751s | 0.000739s | 0.000757s | byte equality observed |
| pair_test.test | 10 | 0.000747s | 0.000745s | 0.000738s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000726s | 0.000725s | 0.000725s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000743s | 0.000745s | 0.000751s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000740s | 0.000729s | 0.000736s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000728s | 0.000734s | 0.000748s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000721s | 0.000740s | 0.000749s | byte equality observed |
| pmr_list_test.test | 10 | 0.000728s | 0.000728s | 0.000748s | byte equality observed |
| pmr_map_test.test | 10 | 0.000744s | 0.000721s | 0.000746s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000733s | 0.000729s | 0.000739s | byte equality observed |
| pmr_set_test.test | 10 | 0.000748s | 0.000731s | 0.000742s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000740s | 0.000702s | 0.000741s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000730s | 0.000727s | 0.000751s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000748s | 0.000735s | 0.000778s | byte equality observed |
| pmr_string_test.test | 10 | 0.000357s | 0.000356s | 0.000776s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000364s | 0.000358s | 0.000783s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000767s | 0.000761s | 0.000774s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000759s | 0.000749s | 0.000809s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000755s | 0.000755s | 0.000805s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000766s | 0.000754s | 0.000796s | byte equality observed |
| segtor_options_test.test | 10 | 0.000804s | 0.000793s | 0.000801s | byte equality observed |
| segtor_test.test | 1 | 0.459315s | 0.466447s | 0.496572s | byte equality observed |
| set_test.test | 2 | 0.010603s | 0.009427s | 0.010247s | byte equality observed |
| slist_test.test | 2 | 0.016057s | 0.015837s | 0.015873s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000811s | 0.000797s | 0.000802s | byte equality observed |
| small_vector_test.test | 7 | 0.001667s | 0.001562s | 0.002733s | byte equality observed |
| stable_vector_test.test | 1 | 0.027352s | 0.027790s | 0.028297s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000790s | 0.000773s | 0.000779s | byte equality observed |
| static_vector_test.test | 10 | 0.001026s | 0.000964s | 0.001009s | byte equality observed |
| string_options_test.test | 10 | 0.000779s | 0.000763s | 0.000764s | byte equality observed |
| string_test.test | 3 | 0.008993s | 0.008860s | 0.009248s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000736s | 0.000727s | 0.000743s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000780s | 0.000768s | 0.000760s | byte equality observed |
| throw_exception_test.test | 10 | 0.000726s | 0.000707s | 0.000727s | byte equality observed |
| tree_test.test | 10 | 0.000721s | 0.000694s | 0.000718s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000767s | 0.000767s | 0.000782s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000720s | 0.000717s | 0.000728s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000345s | 0.000333s | 0.000704s | byte equality observed |
| vector_options_test.test | 10 | 0.000836s | 0.000823s | 0.000832s | byte equality observed |
| vector_test.test | 5 | 0.002843s | 0.002935s | 0.003921s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
