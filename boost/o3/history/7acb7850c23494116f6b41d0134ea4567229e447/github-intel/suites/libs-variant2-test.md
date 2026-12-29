# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.094660 | 0.209107 | 0.299448 | 0.001254 | 0.000525 | 0.001392 |
| variant_size.test | RUN | 0.169456 | 0.524047 | 0.578971 | 0.001342 | 0.001270 | 0.001347 |
| variant_alternative.test | RUN | 0.211371 | 1.701192 | 1.020213 | 0.001433 | 0.001292 | 0.001374 |
| variant_holds_alternative.test | RUN | 0.152825 | 0.395659 | 0.553548 | 0.001179 | 0.001214 | 0.001292 |
| variant_holds_alternative_cx.test | COMPILE | 0.099782 | 0.226666 | 0.310869 | — | — | — |
| variant_get_by_index.test | RUN | 0.244602 | 1.894145 | 1.200558 | 0.001348 | 0.001362 | 0.001578 |
| variant_get_by_index_cx.test | COMPILE | 0.099099 | 0.238687 | 0.327399 | — | — | — |
| variant_get_by_type.test | RUN | 0.254563 | 2.025364 | 1.319062 | 0.001332 | 0.001277 | 0.001472 |
| variant_get_by_type_cx.test | COMPILE | 0.088315 | 0.203042 | 0.281361 | — | — | — |
| variant_default_construct.test | RUN | 0.244430 | 1.459899 | 1.051239 | 0.001353 | 0.001143 | 0.001407 |
| variant_default_construct_cx.test | COMPILE | 0.101703 | 0.231130 | 0.317368 | — | — | — |
| variant_copy_construct.test | RUN | 0.375303 | 2.493915 | 1.976796 | 0.001399 | 0.001298 | 0.001422 |
| variant_copy_construct_cx.test | COMPILE | 0.114994 | 0.241184 | 0.375711 | — | — | — |
| variant_move_construct.test | RUN | 0.345144 | 2.147003 | 1.727664 | 0.001251 | 0.001136 | 0.001300 |
| variant_move_construct_cx.test | COMPILE | 0.090220 | 0.203162 | 0.278177 | — | — | — |
| variant_value_construct.test | RUN | 0.190299 | 0.525704 | 0.716777 | 0.001230 | 0.001304 | 0.001344 |
| variant_value_construct_cx.test | COMPILE | 0.103801 | 0.236778 | 0.340703 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.190615 | 0.531379 | 0.736343 | 0.001319 | 0.001283 | 0.001343 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.101940 | 0.239269 | 0.330554 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.197941 | 0.533553 | 0.722980 | 0.001322 | 0.001278 | 0.001507 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.108706 | 0.240848 | 0.342510 | — | — | — |
| variant_copy_assign.test | RUN | 0.265947 | 1.726402 | 1.159924 | 0.001273 | 0.001317 | 0.001185 |
| variant_copy_assign_cx.test | COMPILE | 0.091011 | 0.206007 | 0.265034 | — | — | — |
| variant_move_assign.test | RUN | 0.253039 | 1.709797 | 1.151676 | 0.001363 | 0.001264 | 0.001302 |
| variant_move_assign_cx.test | COMPILE | 0.091882 | 0.205076 | 0.277882 | — | — | — |
| variant_value_assign.test | RUN | 0.199067 | 0.601604 | 0.796454 | 0.001242 | 0.001412 | 0.001233 |
| variant_value_assign_cx.test | COMPILE | 0.088799 | 0.207283 | 0.276073 | — | — | — |
| variant_emplace_index.test | RUN | 0.219421 | 0.701868 | 0.880686 | 0.001236 | 0.001321 | 0.001356 |
| variant_emplace_index_cx.test | COMPILE | 0.088547 | 0.204816 | 0.281734 | — | — | — |
| variant_emplace_type.test | RUN | 0.203199 | 0.584836 | 0.768710 | 0.001278 | 0.001211 | 0.001490 |
| variant_emplace_type_cx.test | COMPILE | 0.092984 | 0.210117 | 0.277480 | — | — | — |
| variant_swap.test | RUN | 0.209035 | 0.730690 | 0.840328 | 0.001444 | 0.001161 | 0.001045 |
| variant_eq_ne.test | RUN | 0.162343 | 0.442431 | 0.585741 | 0.001287 | 0.001322 | 0.001304 |
| variant_eq_ne_cx.test | COMPILE | 0.088105 | 0.207686 | 0.275793 | — | — | — |
| variant_lt_gt.test | RUN | 0.188809 | 0.501351 | 0.627510 | 0.001260 | 0.001336 | 0.001580 |
| variant_lt_gt_cx.test | COMPILE | 0.090347 | 0.201080 | 0.262668 | — | — | — |
| variant_destroy.test | RUN | 0.176984 | 0.498423 | 0.642132 | 0.001264 | 0.001279 | 0.001469 |
| variant_visit.test | RUN | 1.080228 | 3.909432 | 11.261452 | 0.001188 | 0.001286 | 0.001434 |
| variant_convert_construct.test | RUN | 0.221296 | 0.660557 | 0.927805 | 0.001346 | 0.001330 | 0.001339 |
| variant_subset.test | RUN | 0.231764 | 0.725379 | 0.979443 | 0.001474 | 0.001402 | 0.001338 |
| variant_valueless.test | RUN | 0.173350 | 0.453454 | 0.630670 | 0.001718 | 0.001334 | 0.001454 |
| variant_copy_construct_throw.test | RUN | 0.138484 | 0.341038 | 0.451647 | 0.001317 | 0.001340 | 0.001350 |
| variant_move_construct_throw.test | RUN | 0.134956 | 0.325048 | 0.449107 | 0.001576 | 0.001201 | 0.001368 |
| variant_convert_construct_throw.test | RUN | 0.141809 | 0.369276 | 0.462892 | 0.001340 | 0.001361 | 0.001260 |
| variant_copy_assign_throw.test | RUN | 0.129998 | 0.318949 | 0.436719 | 0.001264 | 0.001292 | 0.001570 |
| variant_move_assign_throw.test | RUN | 0.133960 | 0.322674 | 0.448994 | 0.001387 | 0.001475 | 0.001406 |
| variant_get_by_index_nx.test | RUN | 0.293596 | 1.573236 | 1.174593 | 0.001306 | 0.001260 | 0.001294 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.102629 | 0.230863 | 0.332188 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.294639 | 1.786883 | 1.276915 | 0.001307 | 0.001245 | 0.001403 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.089275 | 0.209107 | 0.281878 | — | — | — |
| variant_subset_nx.test | RUN | 0.235932 | 0.697533 | 0.989809 | 0.001364 | 0.001343 | 0.001349 |
| variant_hash.test | RUN | 0.237583 | 0.794252 | 0.881549 | 0.001542 | 0.001400 | 0.001406 |
| variant_trivial.test | RUN | 1.457038 | 4.674016 | 6.597045 | 0.001576 | 0.001351 | 0.001324 |
| variant_special.test | RUN | 1.398405 | 4.908068 | 6.835838 | 0.001590 | 0.001386 | 0.001499 |
| variant_visit_derived.test | RUN | 0.159901 | 0.419513 | 0.676164 | 0.001355 | 0.001377 | 0.001495 |
| variant_many_types.test | RUN | 1.367021 | 6.213009 | 9.643551 | 0.001264 | 0.001233 | 0.001732 |
| variant_visit_r.test | RUN | 0.562515 | 1.890376 | 3.679032 | 0.001247 | 0.001399 | 0.001458 |
| variant_derived_construct.test | COMPILE | 0.096140 | 0.202931 | 0.287093 | — | — | — |
| variant_visit_by_index.test | RUN | 0.234747 | 0.516526 | 0.852087 | 0.001343 | 0.001388 | 0.001435 |
| variant_ostream_insert.test | RUN | 0.156730 | 0.451229 | 0.567261 | 0.001223 | 0.001366 | 0.001414 |
| is_output_streamable.test | RUN | 0.195171 | 0.911262 | 0.772195 | 0.001467 | 0.001323 | 0.001460 |
| variant_json_value_from.test | RUN | 0.303035 | 0.739490 | 0.986700 | 0.001229 | 0.001466 | 0.001388 |
| variant_json_value_to.test | RUN | 0.352783 | 1.025085 | 1.367401 | 0.001331 | 0.001357 | 0.001436 |
| variant_uses_double_storage.test | COMPILE | 0.097067 | 0.215213 | 0.315971 | — | — | — |
| variant_derived_construct2.test | RUN | 0.137129 | 0.349897 | 0.499737 | 0.001225 | 0.001313 | 0.001421 |
| variant_visit_cx.test | COMPILE | 0.093553 | 0.205072 | 0.270290 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.090839 | 0.202859 | 0.289109 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.085515 | 0.199709 | 0.290284 | — | — | — |
| variant_index_type_126.test | RUN | 0.888596 | 1.967030 | 4.072606 | 0.001171 | 0.001179 | 0.001406 |
| variant_index_type_127.test | RUN | 0.856035 | 1.979523 | 4.145070 | 0.001257 | 0.001202 | 0.001172 |
| variant_index_type_128.test | RUN | 0.872479 | 2.043173 | 4.129730 | 0.001071 | 0.001346 | 0.001071 |
| variant_index_type_129.test | RUN | 0.882656 | 2.021832 | 4.120755 | 0.001344 | 0.001298 | 0.001340 |
| variant_index_type_254.test | RUN | 3.089274 | 7.869192 | 13.528625 | 0.001226 | 0.001527 | 0.001413 |
| variant_index_type_255.test | RUN | 3.303677 | 7.899732 | 13.781353 | 0.001422 | 0.001488 | 0.001377 |
| variant_index_type_256.test | RUN | 3.322581 | 8.275766 | 13.614867 | 0.001178 | 0.001273 | 0.001495 |
| variant_index_type_257.test | RUN | 3.176076 | 8.335207 | 13.853022 | 0.001398 | 0.001270 | 0.001373 |
| variant_default_construct_cx_2.test | COMPILE | 0.083596 | 0.204212 | 0.262015 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.092954 | 0.206028 | 0.273072 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.090077 | 0.207191 | 0.269955 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.089997 | 0.206288 | 0.267991 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.091138 | 0.208508 | 0.269452 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.088024 | 0.183249 | 0.274196 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.060353 | 0.189324 | 0.255547 | — | — | — |
| variant_issue_55.test | RUN | 0.121323 | 0.393903 | 0.433737 | 0.000944 | 0.000971 | 0.000953 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.968× | 0.991×, 0.945× | 0.989× |
| clang | 1.000× | 1.005×, 0.996× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000897s | 0.000924s | 0.000911s | byte equality observed |
| quick.test | 10 | 0.000897s | 0.000395s | 0.000911s | byte equality observed |
| variant_alternative.test | 10 | 0.000921s | 0.000903s | 0.000902s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000938s | 0.000900s | 0.000911s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000953s | 0.000928s | 0.000923s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000929s | 0.000903s | 0.000895s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000943s | 0.000926s | 0.000907s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000927s | 0.000928s | 0.000913s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000964s | 0.000921s | 0.000936s | byte equality observed |
| variant_default_construct.test | 10 | 0.000909s | 0.000890s | 0.000905s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000916s | 0.000903s | 0.000916s | byte equality observed |
| variant_destroy.test | 10 | 0.000929s | 0.000902s | 0.000906s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000924s | 0.000899s | 0.000908s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000927s | 0.000884s | 0.000918s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000916s | 0.000894s | 0.000895s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000966s | 0.000964s | 0.000989s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000923s | 0.000883s | 0.000916s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000960s | 0.000954s | 0.000972s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000920s | 0.000912s | 0.000937s | byte equality observed |
| variant_hash.test | 10 | 0.000903s | 0.000904s | 0.000926s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000910s | 0.000923s | 0.000942s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000922s | 0.000919s | 0.000931s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000922s | 0.000910s | 0.000930s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000937s | 0.000904s | 0.000905s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000927s | 0.000892s | 0.000911s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000921s | 0.000907s | 0.000919s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000928s | 0.000904s | 0.000920s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000928s | 0.000890s | 0.000900s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000922s | 0.000896s | 0.000908s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000931s | 0.000875s | 0.000929s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000917s | 0.000895s | 0.000913s | byte equality observed |
| variant_issue_55.test | 10 | 0.000921s | 0.000892s | 0.000947s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000961s | 0.000937s | 0.000938s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000947s | 0.000935s | 0.000957s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000915s | 0.000910s | 0.000908s | byte equality observed |
| variant_many_types.test | 10 | 0.000946s | 0.000917s | 0.000949s | byte equality observed |
| variant_move_assign.test | 10 | 0.000929s | 0.000927s | 0.000922s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000925s | 0.000943s | 0.000938s | byte equality observed |
| variant_move_construct.test | 10 | 0.000925s | 0.000912s | 0.000934s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000943s | 0.000925s | 0.000963s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000940s | 0.000917s | 0.000922s | byte equality observed |
| variant_size.test | 10 | 0.000938s | 0.000892s | 0.000919s | byte equality observed |
| variant_special.test | 10 | 0.000979s | 0.000939s | 0.000952s | byte equality observed |
| variant_subset.test | 10 | 0.000946s | 0.000930s | 0.000932s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000921s | 0.000913s | 0.000920s | byte equality observed |
| variant_swap.test | 10 | 0.000920s | 0.000907s | 0.000929s | byte equality observed |
| variant_trivial.test | 10 | 0.000957s | 0.000951s | 0.000952s | byte equality observed |
| variant_value_assign.test | 10 | 0.000923s | 0.000897s | 0.000921s | byte equality observed |
| variant_value_construct.test | 10 | 0.000925s | 0.000909s | 0.000937s | byte equality observed |
| variant_valueless.test | 10 | 0.000963s | 0.000948s | 0.000930s | byte equality observed |
| variant_visit.test | 10 | 0.000942s | 0.000894s | 0.000953s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000924s | 0.000881s | 0.000940s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000920s | 0.000880s | 0.000942s | byte equality observed |
| variant_visit_r.test | 10 | 0.000938s | 0.000884s | 0.000958s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
