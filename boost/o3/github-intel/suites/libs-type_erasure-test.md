# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.616462 | 2.563623 | 2.186460 | 0.003633 | 0.002768 | 0.002732 |
| test_increment.test | RUN | 0.607573 | 1.936898 | 1.894781 | 0.003006 | 0.002858 | 0.002682 |
| test_add.test | RUN | 0.751406 | 3.125971 | 2.795108 | 0.003084 | 0.003049 | 0.002698 |
| test_add_assign.test | RUN | 0.769343 | 3.304285 | 2.919700 | 0.003183 | 0.003079 | 0.002939 |
| test_callable.test | RUN | 1.283535 | 5.588264 | 6.254494 | 0.004828 | 0.004860 | 0.004627 |
| test_reference.test | RUN | 0.601478 | 2.343320 | 1.982113 | 0.003047 | 0.003025 | 0.002777 |
| test_construct.test | RUN | 2.830412 | 25.882703 | 18.402775 | 0.006235 | 0.006201 | 0.006011 |
| test_relaxed.test | RUN | 0.571194 | 1.662833 | 1.763288 | 0.002952 | 0.002684 | 0.002662 |
| test_assign.test | RUN | 8.344425 | 78.969179 | 60.306752 | 0.010032 | 0.005338 | 0.006492 |
| test_construct_ref.test | RUN | 0.720258 | 4.055032 | 2.844000 | 0.003717 | 0.003749 | 0.003655 |
| test_construct_cref.test | RUN | 0.816446 | 3.780056 | 3.546643 | 0.004444 | 0.004137 | 0.004152 |
| test_any_cast.test | RUN | 0.691389 | 3.964245 | 2.788823 | 0.004048 | 0.003572 | 0.003435 |
| test_binding_of.test | RUN | 0.558300 | 1.529888 | 1.687667 | 0.002812 | 0.002826 | 0.002492 |
| test_typeid_of.test | RUN | 0.591072 | 2.223948 | 1.934335 | 0.003240 | 0.002931 | 0.002851 |
| test_nested.test | RUN | 0.640247 | 2.126386 | 2.162885 | 0.003117 | 0.002734 | 0.002710 |
| test_less.test | RUN | 0.855525 | 4.190476 | 3.519642 | 0.003705 | 0.003897 | 0.003366 |
| test_equal.test | RUN | 0.786139 | 4.030396 | 2.931729 | 0.003653 | 0.003627 | 0.003291 |
| test_negate.test | RUN | 0.643447 | 1.632985 | 1.726350 | 0.002878 | 0.002748 | 0.002540 |
| test_dereference.test | RUN | 0.614759 | 2.142080 | 2.086217 | 0.003185 | 0.002827 | 0.002829 |
| test_subscript.test | RUN | 0.639783 | 2.387624 | 1.979990 | 0.003207 | 0.003335 | 0.002895 |
| test_forward_iterator.test | RUN | 0.909787 | 2.588441 | 2.646076 | 0.003982 | 0.003039 | 0.002657 |
| test_tuple.test | RUN | 0.659957 | 2.646685 | 2.185708 | 0.003244 | 0.003088 | 0.002914 |
| test_stream.test | RUN | 0.878615 | 4.435268 | 3.562611 | 0.004172 | 0.004081 | 0.003783 |
| test_deduced.test | RUN | 0.565420 | 1.632739 | 1.776517 | 0.002879 | 0.002880 | 0.002574 |
| test_same_type.test | RUN | 0.680850 | 2.204016 | 1.995124 | 0.003103 | 0.002771 | 0.002742 |
| test_member.test | RUN | 0.833715 | 4.247922 | 3.444885 | 0.004456 | 0.004048 | 0.004042 |
| test_null.test | RUN | 0.605088 | 1.997312 | 1.836281 | 0.003085 | 0.002862 | 0.002796 |
| test_free.test | RUN | 0.704521 | 3.552988 | 2.399411 | 0.003684 | 0.003586 | 0.003205 |
| test_is_empty.test | RUN | 0.548593 | 1.753629 | 1.739871 | 0.002987 | 0.002716 | 0.002691 |
| test_dynamic_any_cast.test | RUN | 1.253365 | 4.933979 | 4.829711 | 0.004410 | 0.004225 | 0.003727 |
| test_limits.test | RUN | 1.160121 | 3.468690 | 3.359051 | 0.003205 | 0.003163 | 0.003012 |
| test_param.test | COMPILE | 0.490882 | 1.003987 | 1.080978 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.357808 | 0.741570 | 0.977265 | — | — | — |
| test_sfinae.test | COMPILE | 0.370491 | 0.771813 | 0.947572 | — | — | — |
| test_interface_order.test | COMPILE | 0.352247 | 0.712364 | 0.993074 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.042370 | 0.072831 | 0.072245 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.349025 | 0.744175 | 0.858491 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.358822 | 0.743126 | 0.924609 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.348462 | 0.718862 | 0.916789 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.350757 | 0.733492 | 0.898840 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.350148 | 0.723703 | 0.911806 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.331948 | 0.725389 | 0.888533 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.346031 | 0.741317 | 0.869427 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.362673 | 0.758444 | 0.964361 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.347275 | 0.706825 | 0.893746 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.343184 | 0.727333 | 0.892357 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.347176 | 0.738630 | 0.908016 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.347894 | 0.718494 | 0.921749 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.352367 | 0.783209 | 0.890514 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.356648 | 0.784446 | 0.954664 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.351271 | 0.753153 | 0.950083 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.345323 | 0.736599 | 0.884379 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.356219 | 0.759521 | 0.954197 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.352131 | 0.752013 | 0.948165 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.351703 | 0.745430 | 0.890808 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.354182 | 0.763839 | 0.899072 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.360041 | 0.744608 | 0.956132 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.351335 | 0.747986 | 0.955831 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.274857 | 0.697796 | 0.933743 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.257034 | 0.691811 | 0.935001 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.970× | 0.971×, 0.969× | 1.001× |
| clang | 0.974× | 0.970×, 0.977× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 8 | 0.001762s | 0.001700s | 0.001741s | byte equality observed |
| test_add_assign.test | 10 | 0.001695s | 0.001727s | 0.001721s | byte equality observed |
| test_any_cast.test | 9 | 0.001952s | 0.001848s | 0.001853s | byte equality observed |
| test_assign.test | 4 | 0.005446s | 0.004693s | 0.005082s | byte equality observed |
| test_binding.test | 10 | 0.001619s | 0.001559s | 0.001554s | byte equality observed |
| test_binding_of.test | 10 | 0.001571s | 0.001549s | 0.001521s | byte equality observed |
| test_callable.test | 9 | 0.002374s | 0.002365s | 0.002316s | byte equality observed |
| test_construct.test | 6 | 0.002953s | 0.003029s | 0.002925s | byte equality observed |
| test_construct_cref.test | 9 | 0.002198s | 0.002094s | 0.002101s | byte equality observed |
| test_construct_ref.test | 9 | 0.001981s | 0.001985s | 0.001967s | byte equality observed |
| test_deduced.test | 10 | 0.001566s | 0.001561s | 0.001526s | byte equality observed |
| test_dereference.test | 10 | 0.001644s | 0.001641s | 0.001584s | byte equality observed |
| test_dynamic_any_cast.test | 9 | 0.002176s | 0.002189s | 0.002166s | byte equality observed |
| test_equal.test | 10 | 0.001902s | 0.001774s | 0.001788s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001680s | 0.001681s | 0.001661s | byte equality observed |
| test_free.test | 10 | 0.001907s | 0.001834s | 0.001824s | byte equality observed |
| test_increment.test | 10 | 0.001609s | 0.001583s | 0.001578s | byte equality observed |
| test_is_empty.test | 10 | 0.001593s | 0.001556s | 0.001539s | byte equality observed |
| test_less.test | 9 | 0.001998s | 0.001949s | 0.001961s | byte equality observed |
| test_limits.test | 10 | 0.001743s | 0.001703s | 0.001689s | byte equality observed |
| test_member.test | 8 | 0.002216s | 0.002214s | 0.002202s | byte equality observed |
| test_negate.test | 10 | 0.001553s | 0.001526s | 0.001499s | byte equality observed |
| test_nested.test | 10 | 0.001629s | 0.001634s | 0.001609s | byte equality observed |
| test_null.test | 10 | 0.001658s | 0.001623s | 0.001578s | byte equality observed |
| test_reference.test | 10 | 0.001650s | 0.001655s | 0.001608s | byte equality observed |
| test_relaxed.test | 10 | 0.001641s | 0.001524s | 0.001625s | byte equality observed |
| test_same_type.test | 10 | 0.001600s | 0.001574s | 0.001591s | byte equality observed |
| test_stream.test | 7 | 0.002096s | 0.002067s | 0.002050s | byte equality observed |
| test_subscript.test | 10 | 0.001667s | 0.001652s | 0.001692s | byte equality observed |
| test_tuple.test | 10 | 0.001695s | 0.001652s | 0.001613s | byte equality observed |
| test_typeid_of.test | 10 | 0.001685s | 0.001616s | 0.001658s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
