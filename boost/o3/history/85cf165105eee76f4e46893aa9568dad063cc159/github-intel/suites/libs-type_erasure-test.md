# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.397837 | 1.819181 | 1.517452 | 0.002284 | 0.002385 | 0.002254 |
| test_increment.test | RUN | 0.386309 | 1.401828 | 1.303754 | 0.002294 | 0.002440 | 0.002226 |
| test_add.test | RUN | 0.504274 | 2.235180 | 1.964273 | 0.002267 | 0.002633 | 0.002317 |
| test_add_assign.test | RUN | 0.512002 | 2.420766 | 2.064276 | 0.002632 | 0.002498 | 0.002572 |
| test_callable.test | RUN | 0.860475 | 4.189582 | 4.577047 | 0.003171 | 0.003588 | 0.003522 |
| test_reference.test | RUN | 0.403885 | 1.697877 | 1.395841 | 0.002223 | 0.002626 | 0.002315 |
| test_construct.test | RUN | 1.794799 | 20.794050 | 14.080524 | 0.004066 | 0.004326 | 0.004348 |
| test_relaxed.test | RUN | 0.374733 | 1.184043 | 1.226669 | 0.001920 | 0.002293 | 0.002259 |
| test_assign.test | RUN | 4.862012 | 64.971713 | 49.467060 | 0.006881 | 0.004213 | 0.004497 |
| test_construct_ref.test | RUN | 0.508886 | 2.989922 | 2.032363 | 0.002362 | 0.002805 | 0.002706 |
| test_construct_cref.test | RUN | 0.566575 | 2.668250 | 2.518653 | 0.002972 | 0.003444 | 0.003242 |
| test_any_cast.test | RUN | 0.455540 | 2.875459 | 1.967566 | 0.002547 | 0.003161 | 0.002858 |
| test_binding_of.test | RUN | 0.364894 | 1.026575 | 1.188199 | 0.001968 | 0.002311 | 0.002247 |
| test_typeid_of.test | RUN | 0.398581 | 1.544081 | 1.300408 | 0.002066 | 0.002674 | 0.002332 |
| test_nested.test | RUN | 0.427437 | 1.555187 | 1.552017 | 0.002118 | 0.002206 | 0.002229 |
| test_less.test | RUN | 0.568606 | 2.989382 | 2.457980 | 0.002815 | 0.003025 | 0.002896 |
| test_equal.test | RUN | 0.542632 | 2.923437 | 2.122058 | 0.002233 | 0.002857 | 0.002788 |
| test_negate.test | RUN | 0.365684 | 1.173465 | 1.230909 | 0.002160 | 0.002128 | 0.002190 |
| test_dereference.test | RUN | 0.439009 | 1.519041 | 1.435510 | 0.001976 | 0.002531 | 0.002467 |
| test_subscript.test | RUN | 0.428325 | 1.705974 | 1.383969 | 0.002142 | 0.002531 | 0.002025 |
| test_forward_iterator.test | RUN | 0.489485 | 1.930757 | 1.865737 | 0.002304 | 0.002328 | 0.002264 |
| test_tuple.test | RUN | 0.480358 | 1.924416 | 1.464190 | 0.002256 | 0.002472 | 0.002095 |
| test_stream.test | RUN | 0.589382 | 3.332365 | 2.502506 | 0.002853 | 0.003020 | 0.002931 |
| test_deduced.test | RUN | 0.369919 | 1.160527 | 1.140674 | 0.002034 | 0.002367 | 0.002072 |
| test_same_type.test | RUN | 0.453586 | 1.571483 | 1.472760 | 0.002468 | 0.002529 | 0.002490 |
| test_member.test | RUN | 0.549121 | 3.064063 | 2.269198 | 0.003237 | 0.002484 | 0.003328 |
| test_null.test | RUN | 0.377383 | 1.473869 | 1.270962 | 0.002032 | 0.002357 | 0.002340 |
| test_free.test | RUN | 0.476525 | 2.505086 | 1.827759 | 0.002599 | 0.002516 | 0.002656 |
| test_is_empty.test | RUN | 0.356138 | 1.227989 | 1.208005 | 0.002031 | 0.002256 | 0.002349 |
| test_dynamic_any_cast.test | RUN | 0.704441 | 3.666321 | 3.427775 | 0.002936 | 0.002999 | 0.002957 |
| test_limits.test | RUN | 0.617236 | 2.574672 | 2.420320 | 0.002397 | 0.002500 | 0.002341 |
| test_param.test | COMPILE | 0.240174 | 0.678836 | 0.756819 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.230098 | 0.517630 | 0.671382 | — | — | — |
| test_sfinae.test | COMPILE | 0.240535 | 0.525100 | 0.668881 | — | — | — |
| test_interface_order.test | COMPILE | 0.230776 | 0.513816 | 0.670925 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027327 | 0.048338 | 0.057220 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.222970 | 0.501383 | 0.600675 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.226452 | 0.515185 | 0.623004 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.218808 | 0.497868 | 0.573644 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.220017 | 0.488984 | 0.617323 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.218894 | 0.504260 | 0.613432 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.211880 | 0.489309 | 0.556900 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.219989 | 0.489735 | 0.623335 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.234380 | 0.509613 | 0.650438 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.221067 | 0.501514 | 0.558856 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.217450 | 0.489700 | 0.619586 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.220134 | 0.481950 | 0.583906 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.218438 | 0.510169 | 0.617562 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.218417 | 0.538939 | 0.643071 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.225419 | 0.529959 | 0.609147 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.223408 | 0.533883 | 0.646702 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.218703 | 0.509730 | 0.602783 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.219287 | 0.513595 | 0.597547 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.224732 | 0.513985 | 0.634575 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.225120 | 0.515631 | 0.653142 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.225615 | 0.507076 | 0.631235 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.221875 | 0.512196 | 0.643879 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.220678 | 0.509081 | 0.644656 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.214909 | 0.507243 | 0.617591 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.151727 | 0.344978 | 0.550316 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.968×, 0.982× | 0.998× |
| clang | 0.970× | 0.970×, 0.969× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001402s | 0.001364s | 0.001352s | byte equality observed |
| test_add_assign.test | 10 | 0.001408s | 0.001394s | 0.001345s | byte equality observed |
| test_any_cast.test | 10 | 0.001518s | 0.001482s | 0.001478s | byte equality observed |
| test_assign.test | 5 | 0.004044s | 0.003456s | 0.003862s | byte equality observed |
| test_binding.test | 10 | 0.001316s | 0.001273s | 0.001249s | byte equality observed |
| test_binding_of.test | 10 | 0.001270s | 0.001232s | 0.001206s | byte equality observed |
| test_callable.test | 7 | 0.001828s | 0.001798s | 0.001787s | byte equality observed |
| test_construct.test | 7 | 0.002343s | 0.002287s | 0.002319s | byte equality observed |
| test_construct_cref.test | 10 | 0.001678s | 0.001679s | 0.001642s | byte equality observed |
| test_construct_ref.test | 10 | 0.001567s | 0.001529s | 0.001493s | byte equality observed |
| test_deduced.test | 10 | 0.001282s | 0.001268s | 0.001236s | byte equality observed |
| test_dereference.test | 10 | 0.001318s | 0.001310s | 0.001280s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001673s | 0.001666s | 0.001637s | byte equality observed |
| test_equal.test | 10 | 0.001488s | 0.001481s | 0.001432s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001324s | 0.001299s | 0.001271s | byte equality observed |
| test_free.test | 10 | 0.001468s | 0.001423s | 0.001428s | byte equality observed |
| test_increment.test | 9 | 0.001296s | 0.001315s | 0.001260s | byte equality observed |
| test_is_empty.test | 10 | 0.001301s | 0.001274s | 0.001237s | byte equality observed |
| test_less.test | 10 | 0.001564s | 0.001563s | 0.001508s | byte equality observed |
| test_limits.test | 10 | 0.001375s | 0.001360s | 0.001347s | byte equality observed |
| test_member.test | 10 | 0.001711s | 0.001671s | 0.001654s | byte equality observed |
| test_negate.test | 10 | 0.001269s | 0.001261s | 0.001257s | byte equality observed |
| test_nested.test | 10 | 0.001296s | 0.001291s | 0.001223s | byte equality observed |
| test_null.test | 10 | 0.001309s | 0.001323s | 0.001284s | byte equality observed |
| test_reference.test | 10 | 0.001329s | 0.001315s | 0.001292s | byte equality observed |
| test_relaxed.test | 10 | 0.001306s | 0.001277s | 0.001261s | byte equality observed |
| test_same_type.test | 10 | 0.001305s | 0.001302s | 0.001272s | byte equality observed |
| test_stream.test | 10 | 0.001620s | 0.001614s | 0.001595s | byte equality observed |
| test_subscript.test | 10 | 0.001385s | 0.001345s | 0.001344s | byte equality observed |
| test_tuple.test | 10 | 0.001329s | 0.001332s | 0.001328s | byte equality observed |
| test_typeid_of.test | 10 | 0.001351s | 0.001329s | 0.001302s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
