# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.103372 | 0.232379 | 0.297880 | 0.001234 | 0.000538 | 0.001496 |
| variant_size.test | RUN | 0.174314 | 0.560612 | 0.592090 | 0.001359 | 0.001482 | 0.001271 |
| variant_alternative.test | RUN | 0.227741 | 1.834560 | 0.956337 | 0.001277 | 0.001337 | 0.001316 |
| variant_holds_alternative.test | RUN | 0.166005 | 0.418290 | 0.528205 | 0.001302 | 0.001403 | 0.001181 |
| variant_holds_alternative_cx.test | COMPILE | 0.106814 | 0.239847 | 0.294444 | — | — | — |
| variant_get_by_index.test | RUN | 0.273416 | 1.958525 | 1.163674 | 0.001394 | 0.001578 | 0.001567 |
| variant_get_by_index_cx.test | COMPILE | 0.111207 | 0.247437 | 0.314471 | — | — | — |
| variant_get_by_type.test | RUN | 0.280943 | 2.116073 | 1.234726 | 0.001349 | 0.001930 | 0.001329 |
| variant_get_by_type_cx.test | COMPILE | 0.096962 | 0.219304 | 0.268691 | — | — | — |
| variant_default_construct.test | RUN | 0.257966 | 1.519050 | 1.003111 | 0.001306 | 0.001488 | 0.001238 |
| variant_default_construct_cx.test | COMPILE | 0.106397 | 0.238261 | 0.311479 | — | — | — |
| variant_copy_construct.test | RUN | 0.395840 | 2.589341 | 1.892776 | 0.001216 | 0.001296 | 0.001347 |
| variant_copy_construct_cx.test | COMPILE | 0.117827 | 0.264921 | 0.386537 | — | — | — |
| variant_move_construct.test | RUN | 0.373165 | 2.224229 | 1.730086 | 0.001376 | 0.001368 | 0.001440 |
| variant_move_construct_cx.test | COMPILE | 0.096277 | 0.219982 | 0.279434 | — | — | — |
| variant_value_construct.test | RUN | 0.212633 | 0.545346 | 0.710928 | 0.001245 | 0.001434 | 0.001276 |
| variant_value_construct_cx.test | COMPILE | 0.111954 | 0.250476 | 0.333080 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.204405 | 0.568680 | 0.729130 | 0.001315 | 0.001310 | 0.001166 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.112494 | 0.253005 | 0.324838 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.210104 | 0.559633 | 0.709698 | 0.001429 | 0.001434 | 0.001366 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.109366 | 0.257703 | 0.316963 | — | — | — |
| variant_copy_assign.test | RUN | 0.272084 | 1.799904 | 1.129436 | 0.001400 | 0.001437 | 0.001451 |
| variant_copy_assign_cx.test | COMPILE | 0.098363 | 0.211777 | 0.258508 | — | — | — |
| variant_move_assign.test | RUN | 0.270724 | 1.790903 | 1.117466 | 0.001401 | 0.001482 | 0.001274 |
| variant_move_assign_cx.test | COMPILE | 0.098296 | 0.212788 | 0.276875 | — | — | — |
| variant_value_assign.test | RUN | 0.214161 | 0.630654 | 0.782273 | 0.001383 | 0.001491 | 0.001360 |
| variant_value_assign_cx.test | COMPILE | 0.100654 | 0.209139 | 0.272058 | — | — | — |
| variant_emplace_index.test | RUN | 0.242622 | 0.747696 | 0.879754 | 0.001326 | 0.001582 | 0.001298 |
| variant_emplace_index_cx.test | COMPILE | 0.102994 | 0.221143 | 0.264941 | — | — | — |
| variant_emplace_type.test | RUN | 0.228698 | 0.628701 | 0.766479 | 0.001471 | 0.001368 | 0.001470 |
| variant_emplace_type_cx.test | COMPILE | 0.102212 | 0.215307 | 0.266206 | — | — | — |
| variant_swap.test | RUN | 0.228335 | 0.601298 | 0.822298 | 0.001474 | 0.001274 | 0.001390 |
| variant_eq_ne.test | RUN | 0.179661 | 0.366508 | 0.587279 | 0.001232 | 0.001274 | 0.001415 |
| variant_eq_ne_cx.test | COMPILE | 0.099827 | 0.221037 | 0.267431 | — | — | — |
| variant_lt_gt.test | RUN | 0.199023 | 0.533522 | 0.622469 | 0.001354 | 0.001415 | 0.001426 |
| variant_lt_gt_cx.test | COMPILE | 0.098142 | 0.220766 | 0.274001 | — | — | — |
| variant_destroy.test | RUN | 0.185566 | 0.526673 | 0.654108 | 0.001229 | 0.001327 | 0.001335 |
| variant_visit.test | RUN | 1.112750 | 4.131287 | 11.118280 | 0.001430 | 0.001278 | 0.001381 |
| variant_convert_construct.test | RUN | 0.233902 | 0.691128 | 0.913004 | 0.001504 | 0.001611 | 0.001390 |
| variant_subset.test | RUN | 0.244158 | 0.776278 | 0.926810 | 0.001552 | 0.001438 | 0.001276 |
| variant_valueless.test | RUN | 0.181212 | 0.479093 | 0.628955 | 0.001583 | 0.001375 | 0.001332 |
| variant_copy_construct_throw.test | RUN | 0.147127 | 0.351149 | 0.436196 | 0.001324 | 0.001403 | 0.001490 |
| variant_move_construct_throw.test | RUN | 0.143899 | 0.354917 | 0.438651 | 0.001331 | 0.001580 | 0.001275 |
| variant_convert_construct_throw.test | RUN | 0.144563 | 0.382953 | 0.477114 | 0.001126 | 0.001380 | 0.001388 |
| variant_copy_assign_throw.test | RUN | 0.143659 | 0.333921 | 0.437211 | 0.001323 | 0.001209 | 0.001477 |
| variant_move_assign_throw.test | RUN | 0.139529 | 0.337837 | 0.432502 | 0.001259 | 0.001552 | 0.001322 |
| variant_get_by_index_nx.test | RUN | 0.312050 | 1.665060 | 1.128519 | 0.001292 | 0.001302 | 0.001407 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.112060 | 0.257010 | 0.315600 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.320303 | 1.861628 | 1.194418 | 0.001374 | 0.001280 | 0.001324 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.097909 | 0.212015 | 0.259812 | — | — | — |
| variant_subset_nx.test | RUN | 0.251853 | 0.728597 | 0.942902 | 0.001310 | 0.001468 | 0.001518 |
| variant_hash.test | RUN | 0.247721 | 0.848481 | 0.840898 | 0.001374 | 0.001324 | 0.001360 |
| variant_trivial.test | RUN | 1.523709 | 4.783240 | 6.637681 | 0.001402 | 0.001420 | 0.001404 |
| variant_special.test | RUN | 1.501958 | 5.285920 | 6.975381 | 0.001645 | 0.001544 | 0.001589 |
| variant_visit_derived.test | RUN | 0.171462 | 0.429258 | 0.650927 | 0.001545 | 0.001494 | 0.001514 |
| variant_many_types.test | RUN | 1.487178 | 6.409875 | 9.743774 | 0.001618 | 0.001370 | 0.001575 |
| variant_visit_r.test | RUN | 0.636580 | 2.051512 | 3.682101 | 0.001338 | 0.001417 | 0.001339 |
| variant_derived_construct.test | COMPILE | 0.108162 | 0.229192 | 0.273533 | — | — | — |
| variant_visit_by_index.test | RUN | 0.243167 | 0.576606 | 0.856375 | 0.001401 | 0.001250 | 0.001236 |
| variant_ostream_insert.test | RUN | 0.165440 | 0.487154 | 0.569973 | 0.001214 | 0.001314 | 0.001546 |
| is_output_streamable.test | RUN | 0.209256 | 0.987481 | 0.781473 | 0.001237 | 0.001372 | 0.001326 |
| variant_json_value_from.test | RUN | 0.322764 | 0.762695 | 0.979104 | 0.001487 | 0.001428 | 0.001364 |
| variant_json_value_to.test | RUN | 0.401870 | 1.075864 | 1.360902 | 0.001480 | 0.001444 | 0.001410 |
| variant_uses_double_storage.test | COMPILE | 0.109620 | 0.225691 | 0.327958 | — | — | — |
| variant_derived_construct2.test | RUN | 0.150408 | 0.377379 | 0.487952 | 0.001390 | 0.001501 | 0.001285 |
| variant_visit_cx.test | COMPILE | 0.099485 | 0.221402 | 0.274306 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.103093 | 0.215915 | 0.272825 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.099081 | 0.204238 | 0.270669 | — | — | — |
| variant_index_type_126.test | RUN | 0.918862 | 2.114300 | 4.078214 | 0.001367 | 0.001447 | 0.001369 |
| variant_index_type_127.test | RUN | 0.958713 | 2.119443 | 4.125690 | 0.001536 | 0.001506 | 0.001356 |
| variant_index_type_128.test | RUN | 0.943165 | 2.144957 | 4.172191 | 0.001291 | 0.001262 | 0.001312 |
| variant_index_type_129.test | RUN | 0.967307 | 2.136743 | 4.162751 | 0.001410 | 0.001183 | 0.001200 |
| variant_index_type_254.test | RUN | 3.438936 | 8.343135 | 13.409924 | 0.001388 | 0.001263 | 0.001251 |
| variant_index_type_255.test | RUN | 3.304058 | 8.288586 | 13.443113 | 0.001452 | 0.001255 | 0.001352 |
| variant_index_type_256.test | RUN | 3.407173 | 8.521757 | 13.454929 | 0.001490 | 0.001307 | 0.001385 |
| variant_index_type_257.test | RUN | 3.356844 | 8.667171 | 13.724376 | 0.001318 | 0.001289 | 0.001440 |
| variant_default_construct_cx_2.test | COMPILE | 0.095809 | 0.227722 | 0.270149 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.096413 | 0.214044 | 0.265873 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.096305 | 0.205243 | 0.261740 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.097220 | 0.214218 | 0.261483 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.096161 | 0.213735 | 0.261569 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.095298 | 0.207592 | 0.267039 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.065458 | 0.161045 | 0.267435 | — | — | — |
| variant_issue_55.test | RUN | 0.128289 | 0.403703 | 0.418601 | 0.001030 | 0.000993 | 0.001019 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.961× | 0.972×, 0.949× | 0.976× |
| clang | 0.999× | 1.010×, 0.989× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000900s | 0.000911s | 0.000921s | byte equality observed |
| quick.test | 10 | 0.000871s | 0.000401s | 0.000900s | byte equality observed |
| variant_alternative.test | 10 | 0.000890s | 0.000904s | 0.000904s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000916s | 0.000915s | 0.000906s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000942s | 0.000910s | 0.000937s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000902s | 0.000899s | 0.000894s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000934s | 0.000890s | 0.000930s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000919s | 0.000888s | 0.000919s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000926s | 0.000903s | 0.000936s | byte equality observed |
| variant_default_construct.test | 10 | 0.000926s | 0.000871s | 0.000908s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000924s | 0.000891s | 0.000906s | byte equality observed |
| variant_destroy.test | 10 | 0.000916s | 0.000903s | 0.000909s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000907s | 0.000921s | 0.000910s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000917s | 0.000894s | 0.000909s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000908s | 0.000869s | 0.000927s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000957s | 0.000943s | 0.000948s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000912s | 0.000903s | 0.000907s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000953s | 0.000960s | 0.000928s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000922s | 0.000888s | 0.000885s | byte equality observed |
| variant_hash.test | 10 | 0.000923s | 0.000907s | 0.000908s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000920s | 0.000922s | 0.000889s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000937s | 0.000917s | 0.000891s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000926s | 0.000924s | 0.000915s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000917s | 0.000882s | 0.000891s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000916s | 0.000895s | 0.000908s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000920s | 0.000890s | 0.000906s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000910s | 0.000889s | 0.000899s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000905s | 0.000908s | 0.000914s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000928s | 0.000901s | 0.000902s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000927s | 0.000877s | 0.000891s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000913s | 0.000894s | 0.000927s | byte equality observed |
| variant_issue_55.test | 10 | 0.000934s | 0.000912s | 0.000912s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000960s | 0.000936s | 0.000943s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000962s | 0.000937s | 0.000933s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000917s | 0.000903s | 0.000902s | byte equality observed |
| variant_many_types.test | 10 | 0.000943s | 0.000926s | 0.000926s | byte equality observed |
| variant_move_assign.test | 10 | 0.000921s | 0.000924s | 0.000906s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000948s | 0.000929s | 0.000933s | byte equality observed |
| variant_move_construct.test | 10 | 0.000913s | 0.000931s | 0.000898s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000939s | 0.000923s | 0.000931s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000940s | 0.000931s | 0.000928s | byte equality observed |
| variant_size.test | 10 | 0.000925s | 0.000916s | 0.000894s | byte equality observed |
| variant_special.test | 10 | 0.000982s | 0.000971s | 0.000947s | byte equality observed |
| variant_subset.test | 10 | 0.000929s | 0.000931s | 0.000935s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000913s | 0.000887s | 0.000913s | byte equality observed |
| variant_swap.test | 10 | 0.000909s | 0.000925s | 0.000921s | byte equality observed |
| variant_trivial.test | 10 | 0.000936s | 0.000955s | 0.000918s | byte equality observed |
| variant_value_assign.test | 10 | 0.000905s | 0.000894s | 0.000897s | byte equality observed |
| variant_value_construct.test | 10 | 0.000900s | 0.000900s | 0.000925s | byte equality observed |
| variant_valueless.test | 10 | 0.000943s | 0.000910s | 0.000939s | byte equality observed |
| variant_visit.test | 10 | 0.000935s | 0.000897s | 0.000918s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000912s | 0.000859s | 0.000907s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000919s | 0.000882s | 0.000910s | byte equality observed |
| variant_visit_r.test | 10 | 0.000934s | 0.000868s | 0.000921s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
