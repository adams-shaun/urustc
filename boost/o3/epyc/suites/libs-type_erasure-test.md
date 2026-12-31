# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.697455 | 2.751291 | 2.756327 | 0.004211 | 0.003835 | 0.003980 |
| test_increment.test | RUN | 0.697995 | 2.052781 | 2.427177 | 0.004222 | 0.004094 | 0.003922 |
| test_add.test | RUN | 0.835691 | 3.259577 | 3.508367 | 0.004296 | 0.004757 | 0.004341 |
| test_add_assign.test | RUN | 0.854531 | 3.548944 | 3.586956 | 0.004198 | 0.004213 | 0.004718 |
| test_callable.test | RUN | 1.444706 | 5.966724 | 7.699637 | 0.007315 | 0.007885 | 0.008240 |
| test_reference.test | RUN | 0.665751 | 2.428935 | 2.477129 | 0.004401 | 0.004491 | 0.004492 |
| test_construct.test | RUN | 2.846697 | 27.725149 | 21.250908 | 0.009902 | 0.010024 | 0.010302 |
| test_relaxed.test | RUN | 0.649598 | 1.702395 | 2.263093 | 0.003924 | 0.003917 | 0.003779 |
| test_assign.test | RUN | 7.497523 | 85.908357 | 69.708591 | 0.015059 | 0.008739 | 0.008948 |
| test_construct_ref.test | RUN | 0.822682 | 4.352300 | 3.614394 | 0.005975 | 0.006049 | 0.005968 |
| test_construct_cref.test | RUN | 0.936739 | 3.924624 | 4.332848 | 0.006330 | 0.006446 | 0.007009 |
| test_any_cast.test | RUN | 0.813694 | 4.059098 | 3.529620 | 0.004919 | 0.005312 | 0.005703 |
| test_binding_of.test | RUN | 0.608270 | 1.602211 | 2.104426 | 0.003844 | 0.003577 | 0.003270 |
| test_typeid_of.test | RUN | 0.653803 | 2.321634 | 2.433430 | 0.004153 | 0.004073 | 0.004193 |
| test_nested.test | RUN | 0.729398 | 2.272987 | 2.756857 | 0.003431 | 0.003973 | 0.003971 |
| test_less.test | RUN | 0.938870 | 4.470765 | 4.321669 | 0.005665 | 0.005925 | 0.005708 |
| test_equal.test | RUN | 0.903610 | 4.180362 | 3.541501 | 0.005147 | 0.005249 | 0.004686 |
| test_negate.test | RUN | 0.636773 | 1.685513 | 2.272369 | 0.003660 | 0.003653 | 0.003763 |
| test_dereference.test | RUN | 0.765416 | 2.163501 | 2.479944 | 0.003958 | 0.003842 | 0.004372 |
| test_subscript.test | RUN | 0.742055 | 2.442576 | 2.749365 | 0.005315 | 0.004271 | 0.004616 |
| test_forward_iterator.test | RUN | 0.853481 | 2.663921 | 2.771403 | 0.004239 | 0.003635 | 0.003759 |
| test_tuple.test | RUN | 0.770438 | 2.666776 | 2.804506 | 0.004050 | 0.004163 | 0.004500 |
| test_stream.test | RUN | 1.003025 | 4.321358 | 4.304469 | 0.006330 | 0.005638 | 0.006972 |
| test_deduced.test | RUN | 0.632164 | 1.577263 | 2.047437 | 0.003704 | 0.003384 | 0.003267 |
| test_same_type.test | RUN | 0.669981 | 2.144467 | 2.627553 | 0.003977 | 0.003844 | 0.004196 |
| test_member.test | RUN | 0.936568 | 4.319132 | 3.739412 | 0.006424 | 0.006623 | 0.007157 |
| test_null.test | RUN | 0.666002 | 2.162155 | 2.320703 | 0.004052 | 0.004191 | 0.004200 |
| test_free.test | RUN | 0.769721 | 3.714226 | 3.361290 | 0.005067 | 0.005332 | 0.005491 |
| test_is_empty.test | RUN | 0.603925 | 1.832098 | 2.211171 | 0.003957 | 0.003481 | 0.004105 |
| test_dynamic_any_cast.test | RUN | 1.167917 | 5.179762 | 5.759856 | 0.006311 | 0.006155 | 0.006500 |
| test_limits.test | RUN | 1.096778 | 3.650179 | 4.188039 | 0.003863 | 0.004281 | 0.004372 |
| test_param.test | COMPILE | 0.445943 | 0.970004 | 1.274052 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.416109 | 0.816010 | 1.144947 | — | — | — |
| test_sfinae.test | COMPILE | 0.432673 | 0.800419 | 1.137260 | — | — | — |
| test_interface_order.test | COMPILE | 0.404606 | 0.784213 | 1.223094 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.048592 | 0.079980 | 0.081863 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.392137 | 0.786218 | 1.211497 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.389114 | 0.722439 | 1.053389 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.387667 | 0.709837 | 1.155278 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.392882 | 0.789338 | 1.186023 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.385998 | 0.814782 | 1.199853 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.378606 | 0.770520 | 1.010039 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.388407 | 0.738389 | 1.193325 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.409941 | 0.838687 | 1.281528 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.392122 | 0.766002 | 1.064145 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.385128 | 0.768028 | 1.187580 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.396799 | 0.799160 | 1.178841 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.390561 | 0.767292 | 1.083991 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.392944 | 0.831441 | 1.163542 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.388500 | 0.857447 | 1.200686 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.394719 | 0.811120 | 1.181966 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.386768 | 0.762011 | 1.073271 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.394308 | 0.837812 | 1.225941 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.388793 | 0.791461 | 1.252784 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.402634 | 0.846121 | 1.079529 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.396249 | 0.752207 | 1.251125 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.396039 | 0.807739 | 1.227609 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.399823 | 0.821670 | 1.077721 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.370188 | 0.802531 | 1.242521 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.304266 | 0.544208 | 1.108403 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.969×, 0.981× | 1.001× |
| clang | 0.966× | 0.968×, 0.964× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.002983s | 0.002978s | 0.003020s | byte equality observed |
| test_add_assign.test | 8 | 0.002949s | 0.002958s | 0.002920s | byte equality observed |
| test_any_cast.test | 7 | 0.003548s | 0.003383s | 0.003514s | byte equality observed |
| test_assign.test | 3 | 0.010884s | 0.009049s | 0.010170s | byte equality observed |
| test_binding.test | 8 | 0.002744s | 0.002636s | 0.002717s | byte equality observed |
| test_binding_of.test | 10 | 0.002553s | 0.002506s | 0.002450s | byte equality observed |
| test_callable.test | 5 | 0.004778s | 0.004546s | 0.004614s | byte equality observed |
| test_construct.test | 4 | 0.006107s | 0.006228s | 0.006083s | byte equality observed |
| test_construct_cref.test | 6 | 0.004343s | 0.004237s | 0.004202s | byte equality observed |
| test_construct_ref.test | 7 | 0.003707s | 0.003667s | 0.003458s | byte equality observed |
| test_deduced.test | 8 | 0.002609s | 0.002480s | 0.002514s | byte equality observed |
| test_dereference.test | 8 | 0.002793s | 0.002680s | 0.002683s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004097s | 0.004132s | 0.004164s | byte equality observed |
| test_equal.test | 7 | 0.003389s | 0.003359s | 0.003306s | byte equality observed |
| test_forward_iterator.test | 9 | 0.002790s | 0.002782s | 0.002667s | byte equality observed |
| test_free.test | 7 | 0.003408s | 0.003353s | 0.003329s | byte equality observed |
| test_increment.test | 8 | 0.002692s | 0.002630s | 0.002565s | byte equality observed |
| test_is_empty.test | 8 | 0.002685s | 0.002569s | 0.002585s | byte equality observed |
| test_less.test | 6 | 0.003855s | 0.003720s | 0.003535s | byte equality observed |
| test_limits.test | 8 | 0.002947s | 0.002849s | 0.002879s | byte equality observed |
| test_member.test | 5 | 0.004363s | 0.004385s | 0.004303s | byte equality observed |
| test_negate.test | 10 | 0.002584s | 0.002495s | 0.002557s | byte equality observed |
| test_nested.test | 9 | 0.002670s | 0.002574s | 0.002498s | byte equality observed |
| test_null.test | 8 | 0.002787s | 0.002733s | 0.002775s | byte equality observed |
| test_reference.test | 8 | 0.002916s | 0.002801s | 0.002777s | byte equality observed |
| test_relaxed.test | 9 | 0.002616s | 0.002552s | 0.002529s | byte equality observed |
| test_same_type.test | 9 | 0.002779s | 0.002711s | 0.002758s | byte equality observed |
| test_stream.test | 6 | 0.004010s | 0.003937s | 0.003843s | byte equality observed |
| test_subscript.test | 8 | 0.002879s | 0.002732s | 0.002839s | byte equality observed |
| test_tuple.test | 8 | 0.002960s | 0.002887s | 0.002830s | byte equality observed |
| test_typeid_of.test | 7 | 0.002869s | 0.002856s | 0.002806s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
