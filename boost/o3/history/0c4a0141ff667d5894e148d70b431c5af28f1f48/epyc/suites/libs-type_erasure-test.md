# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.731061 | 2.825871 | 2.833043 | 0.004068 | 0.004445 | 0.004403 |
| test_increment.test | RUN | 0.684577 | 2.114055 | 2.522043 | 0.004065 | 0.004120 | 0.003979 |
| test_add.test | RUN | 0.917909 | 3.303318 | 3.545276 | 0.004280 | 0.004714 | 0.004562 |
| test_add_assign.test | RUN | 0.889073 | 3.559134 | 3.700320 | 0.004690 | 0.005047 | 0.004498 |
| test_callable.test | RUN | 1.447096 | 6.045627 | 7.880411 | 0.007428 | 0.008546 | 0.007994 |
| test_reference.test | RUN | 0.727053 | 2.489345 | 2.549138 | 0.004581 | 0.004506 | 0.004440 |
| test_construct.test | RUN | 2.843320 | 28.701931 | 22.237716 | 0.010405 | 0.010237 | 0.010703 |
| test_relaxed.test | RUN | 0.669953 | 1.809160 | 2.291077 | 0.004162 | 0.003768 | 0.003704 |
| test_assign.test | RUN | 7.259419 | 90.777535 | 73.747373 | 0.016646 | 0.008909 | 0.009268 |
| test_construct_ref.test | RUN | 0.835678 | 4.248957 | 3.635223 | 0.005765 | 0.005390 | 0.006159 |
| test_construct_cref.test | RUN | 1.018918 | 4.132949 | 4.642781 | 0.007158 | 0.007351 | 0.007155 |
| test_any_cast.test | RUN | 0.786477 | 4.164651 | 3.533755 | 0.005753 | 0.005297 | 0.004875 |
| test_binding_of.test | RUN | 0.654658 | 1.721829 | 2.246239 | 0.003767 | 0.003378 | 0.003703 |
| test_typeid_of.test | RUN | 0.729507 | 2.240521 | 2.485812 | 0.004578 | 0.004424 | 0.004385 |
| test_nested.test | RUN | 0.748098 | 2.299012 | 2.890451 | 0.004288 | 0.003812 | 0.004095 |
| test_less.test | RUN | 0.987674 | 4.491044 | 4.465233 | 0.005837 | 0.005335 | 0.006394 |
| test_equal.test | RUN | 0.913305 | 4.146203 | 3.756923 | 0.005390 | 0.005572 | 0.004478 |
| test_negate.test | RUN | 0.655823 | 1.647915 | 2.228113 | 0.003948 | 0.003400 | 0.004098 |
| test_dereference.test | RUN | 0.744144 | 2.162257 | 2.529311 | 0.004320 | 0.003760 | 0.004443 |
| test_subscript.test | RUN | 0.742030 | 2.386806 | 2.750082 | 0.004837 | 0.004181 | 0.004517 |
| test_forward_iterator.test | RUN | 0.882271 | 2.939365 | 2.981514 | 0.004535 | 0.004093 | 0.003901 |
| test_tuple.test | RUN | 0.820935 | 2.955130 | 2.947610 | 0.004633 | 0.003944 | 0.003883 |
| test_stream.test | RUN | 0.963602 | 4.381631 | 4.481765 | 0.006021 | 0.005510 | 0.006967 |
| test_deduced.test | RUN | 0.669941 | 1.661756 | 2.247986 | 0.004016 | 0.003856 | 0.003732 |
| test_same_type.test | RUN | 0.767229 | 2.280042 | 2.402146 | 0.004225 | 0.003828 | 0.004018 |
| test_member.test | RUN | 0.965872 | 4.373481 | 4.314903 | 0.007316 | 0.006650 | 0.006856 |
| test_null.test | RUN | 0.655176 | 2.255459 | 2.035605 | 0.004287 | 0.004061 | 0.004120 |
| test_free.test | RUN | 0.835488 | 3.755243 | 3.315798 | 0.005482 | 0.005454 | 0.004617 |
| test_is_empty.test | RUN | 0.647575 | 1.838924 | 2.031183 | 0.003691 | 0.003556 | 0.003460 |
| test_dynamic_any_cast.test | RUN | 1.213843 | 5.271504 | 5.972374 | 0.007075 | 0.006160 | 0.006020 |
| test_limits.test | RUN | 1.136244 | 3.767422 | 4.372828 | 0.004335 | 0.004058 | 0.004372 |
| test_param.test | COMPILE | 0.482713 | 0.984075 | 1.333517 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.464903 | 0.784964 | 1.222644 | — | — | — |
| test_sfinae.test | COMPILE | 0.429948 | 0.858432 | 1.130767 | — | — | — |
| test_interface_order.test | COMPILE | 0.427572 | 0.838214 | 1.193061 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.051211 | 0.082894 | 0.100580 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.407551 | 0.808962 | 1.168611 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.407713 | 0.786500 | 1.212878 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.403094 | 0.730744 | 1.224246 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.403188 | 0.785200 | 1.033445 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.406609 | 0.822179 | 1.231123 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.390477 | 0.721698 | 1.071992 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.399284 | 0.823509 | 1.231878 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.426726 | 0.848249 | 1.100574 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.402879 | 0.736575 | 1.163770 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.405849 | 0.820143 | 1.205901 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.402400 | 0.811101 | 1.174724 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.408204 | 0.806384 | 1.223570 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.411873 | 0.864759 | 1.109821 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.413251 | 0.864460 | 1.249130 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.414100 | 0.799575 | 1.256923 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.401980 | 0.827299 | 1.143435 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.406877 | 0.842833 | 1.267129 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.405782 | 0.781885 | 1.268409 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.409176 | 0.857296 | 1.074096 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.413354 | 0.758614 | 1.242699 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.410343 | 0.826866 | 1.250524 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.409624 | 0.847575 | 1.083957 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.405911 | 0.757606 | 0.904313 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.391318 | 0.655258 | 0.826333 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.972× | 0.967×, 0.977× | 0.996× |
| clang | 0.967× | 0.970×, 0.964× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 8 | 0.003049s | 0.002990s | 0.002936s | byte equality observed |
| test_add_assign.test | 8 | 0.003038s | 0.003007s | 0.002988s | byte equality observed |
| test_any_cast.test | 7 | 0.003505s | 0.003504s | 0.003460s | byte equality observed |
| test_assign.test | 3 | 0.011165s | 0.009486s | 0.010387s | byte equality observed |
| test_binding.test | 9 | 0.002840s | 0.002791s | 0.002771s | byte equality observed |
| test_binding_of.test | 9 | 0.002612s | 0.002471s | 0.002474s | byte equality observed |
| test_callable.test | 5 | 0.004858s | 0.004755s | 0.004706s | byte equality observed |
| test_construct.test | 4 | 0.006300s | 0.006301s | 0.006143s | byte equality observed |
| test_construct_cref.test | 6 | 0.004434s | 0.004343s | 0.004185s | byte equality observed |
| test_construct_ref.test | 6 | 0.003766s | 0.003742s | 0.003684s | byte equality observed |
| test_deduced.test | 7 | 0.002651s | 0.002534s | 0.002571s | byte equality observed |
| test_dereference.test | 8 | 0.002859s | 0.002765s | 0.002727s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004220s | 0.004163s | 0.004189s | byte equality observed |
| test_equal.test | 7 | 0.003489s | 0.003471s | 0.003298s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002863s | 0.002753s | 0.002712s | byte equality observed |
| test_free.test | 7 | 0.003514s | 0.003370s | 0.003413s | byte equality observed |
| test_increment.test | 8 | 0.002738s | 0.002726s | 0.002700s | byte equality observed |
| test_is_empty.test | 8 | 0.002763s | 0.002641s | 0.002619s | byte equality observed |
| test_less.test | 7 | 0.003876s | 0.003907s | 0.003689s | byte equality observed |
| test_limits.test | 7 | 0.003039s | 0.002933s | 0.002828s | byte equality observed |
| test_member.test | 5 | 0.004416s | 0.004448s | 0.004339s | byte equality observed |
| test_negate.test | 8 | 0.002639s | 0.002606s | 0.002541s | byte equality observed |
| test_nested.test | 9 | 0.002715s | 0.002680s | 0.002677s | byte equality observed |
| test_null.test | 8 | 0.002851s | 0.002784s | 0.002756s | byte equality observed |
| test_reference.test | 8 | 0.003001s | 0.002878s | 0.002887s | byte equality observed |
| test_relaxed.test | 8 | 0.002669s | 0.002669s | 0.002607s | byte equality observed |
| test_same_type.test | 8 | 0.002885s | 0.002758s | 0.002740s | byte equality observed |
| test_stream.test | 6 | 0.004069s | 0.003991s | 0.004040s | byte equality observed |
| test_subscript.test | 8 | 0.002910s | 0.002893s | 0.002857s | byte equality observed |
| test_tuple.test | 8 | 0.002957s | 0.002967s | 0.002893s | byte equality observed |
| test_typeid_of.test | 8 | 0.002954s | 0.002894s | 0.002903s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
