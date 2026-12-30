# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.433959 | 1.620627 | 1.429384 | 0.003463 | 0.003412 | 0.003476 |
| test_increment.test | RUN | 0.416950 | 1.268654 | 1.261322 | 0.003068 | 0.003197 | 0.003138 |
| test_add.test | RUN | 0.561009 | 2.045682 | 1.897282 | 0.003286 | 0.003536 | 0.003648 |
| test_add_assign.test | RUN | 0.547622 | 2.178986 | 1.983371 | 0.003475 | 0.003529 | 0.003733 |
| test_callable.test | RUN | 0.885337 | 3.913780 | 4.550285 | 0.005490 | 0.007114 | 0.005784 |
| test_reference.test | RUN | 0.451071 | 1.580103 | 1.335446 | 0.003373 | 0.003415 | 0.003414 |
| test_construct.test | RUN | 1.731877 | 22.200600 | 13.357673 | 0.007381 | 0.007622 | 0.007456 |
| test_relaxed.test | RUN | 0.422646 | 1.107557 | 1.120212 | 0.002951 | 0.003109 | 0.003140 |
| test_assign.test | RUN | 4.555247 | 68.411588 | 41.319022 | 0.009479 | 0.006989 | 0.007134 |
| test_construct_ref.test | RUN | 0.503638 | 2.567761 | 1.963180 | 0.004418 | 0.004307 | 0.004410 |
| test_construct_cref.test | RUN | 0.572195 | 2.436432 | 2.485286 | 0.005254 | 0.005275 | 0.004990 |
| test_any_cast.test | RUN | 0.492547 | 2.507356 | 1.772199 | 0.004124 | 0.004050 | 0.004213 |
| test_binding_of.test | RUN | 0.398157 | 1.013252 | 1.062280 | 0.003020 | 0.002930 | 0.002944 |
| test_typeid_of.test | RUN | 0.414776 | 1.480223 | 1.243387 | 0.003556 | 0.003583 | 0.003285 |
| test_nested.test | RUN | 0.443953 | 1.347862 | 1.419441 | 0.003364 | 0.003070 | 0.003240 |
| test_less.test | RUN | 0.582971 | 2.850497 | 2.336286 | 0.004475 | 0.004386 | 0.004279 |
| test_equal.test | RUN | 0.564379 | 2.649621 | 2.025315 | 0.004232 | 0.003788 | 0.003627 |
| test_negate.test | RUN | 0.405200 | 1.044233 | 1.093959 | 0.003128 | 0.002889 | 0.002768 |
| test_dereference.test | RUN | 0.424902 | 1.334383 | 1.315389 | 0.003127 | 0.003250 | 0.003012 |
| test_subscript.test | RUN | 0.466882 | 1.532993 | 1.269910 | 0.003322 | 0.003448 | 0.003193 |
| test_forward_iterator.test | RUN | 0.513890 | 1.681616 | 1.619909 | 0.002977 | 0.003282 | 0.003144 |
| test_tuple.test | RUN | 0.465966 | 1.701283 | 1.360528 | 0.003515 | 0.003373 | 0.003380 |
| test_stream.test | RUN | 0.606446 | 2.950603 | 2.426506 | 0.005749 | 0.004722 | 0.004618 |
| test_deduced.test | RUN | 0.378207 | 1.015908 | 1.019373 | 0.002858 | 0.003066 | 0.002875 |
| test_same_type.test | RUN | 0.439652 | 1.405095 | 1.357230 | 0.002782 | 0.003245 | 0.003193 |
| test_member.test | RUN | 0.585871 | 2.790689 | 1.984564 | 0.004599 | 0.005220 | 0.004727 |
| test_null.test | RUN | 0.384039 | 1.265226 | 1.142805 | 0.002946 | 0.003092 | 0.003062 |
| test_free.test | RUN | 0.459706 | 2.260718 | 1.631024 | 0.003623 | 0.006017 | 0.003576 |
| test_is_empty.test | RUN | 0.363219 | 1.090858 | 1.062143 | 0.002689 | 0.003208 | 0.003071 |
| test_dynamic_any_cast.test | RUN | 0.667208 | 3.549317 | 3.078431 | 0.004438 | 0.005055 | 0.004729 |
| test_limits.test | RUN | 0.610112 | 2.384196 | 1.902807 | 0.003093 | 0.003540 | 0.002900 |
| test_param.test | COMPILE | 0.245655 | 0.625309 | 0.663359 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.236896 | 0.523363 | 0.598181 | — | — | — |
| test_sfinae.test | COMPILE | 0.245353 | 0.519791 | 0.587943 | — | — | — |
| test_interface_order.test | COMPILE | 0.238413 | 0.524439 | 0.543627 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.031601 | 0.051431 | 0.049714 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.228567 | 0.480410 | 0.518695 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.228061 | 0.478418 | 0.524746 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.226417 | 0.482631 | 0.528170 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.228142 | 0.489088 | 0.541344 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.225034 | 0.507787 | 0.483274 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.217396 | 0.473168 | 0.536594 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.225589 | 0.492693 | 0.549676 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.238697 | 0.522191 | 0.514765 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.224426 | 0.472752 | 0.533876 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.223297 | 0.476375 | 0.545512 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.227290 | 0.492865 | 0.476837 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.227206 | 0.512876 | 0.544306 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.227090 | 0.551067 | 0.493144 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.237934 | 0.571465 | 0.554992 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.238423 | 0.524818 | 0.547524 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.235876 | 0.501253 | 0.498259 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.230991 | 0.504593 | 0.549461 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.230643 | 0.479451 | 0.551196 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.234161 | 0.500858 | 0.505911 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.231609 | 0.484912 | 0.554195 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.231588 | 0.478103 | 0.558736 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.231126 | 0.490488 | 0.543461 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.231785 | 0.488383 | 0.511308 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.212901 | 0.409782 | 0.347343 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997×† | 1.043×, 0.952× | 1.001× |
| clang | 0.997× | 0.997×, 0.996× | 1.044× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001848s | 0.001869s | 0.001845s | byte equality observed |
| test_add_assign.test | 10 | 0.001813s | 0.001828s | 0.001789s | byte equality observed |
| test_any_cast.test | 9 | 0.002116s | 0.002131s | 0.002079s | byte equality observed |
| test_assign.test | 3 | 0.005256s | 0.005053s | 0.005289s | byte equality observed |
| test_binding.test | 10 | 0.001677s | 0.001730s | 0.001689s | byte equality observed |
| test_binding_of.test | 10 | 0.001556s | 0.001610s | 0.001533s | byte equality observed |
| test_callable.test | 6 | 0.002805s | 0.002869s | 0.002810s | byte equality observed |
| test_construct.test | 5 | 0.003562s | 0.003725s | 0.003690s | byte equality observed |
| test_construct_cref.test | 6 | 0.002530s | 0.002600s | 0.002542s | byte equality observed |
| test_construct_ref.test | 7 | 0.002224s | 0.002245s | 0.002291s | byte equality observed |
| test_deduced.test | 9 | 0.001579s | 0.001582s | 0.001579s | byte equality observed |
| test_dereference.test | 10 | 0.001662s | 0.001703s | 0.001674s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002495s | 0.002513s | 0.002459s | byte equality observed |
| test_equal.test | 9 | 0.002035s | 0.002095s | 0.002062s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001685s | 0.001749s | 0.001658s | byte equality observed |
| test_free.test | 8 | 0.002068s | 0.002071s | 0.002037s | byte equality observed |
| test_increment.test | 10 | 0.001616s | 0.001660s | 0.001582s | byte equality observed |
| test_is_empty.test | 10 | 0.001638s | 0.001665s | 0.001580s | byte equality observed |
| test_less.test | 8 | 0.002280s | 0.002247s | 0.002264s | byte equality observed |
| test_limits.test | 9 | 0.001824s | 0.001811s | 0.001774s | byte equality observed |
| test_member.test | 7 | 0.002616s | 0.002610s | 0.002566s | byte equality observed |
| test_negate.test | 10 | 0.001582s | 0.001596s | 0.001539s | byte equality observed |
| test_nested.test | 9 | 0.001632s | 0.001643s | 0.001623s | byte equality observed |
| test_null.test | 9 | 0.001714s | 0.001713s | 0.001710s | byte equality observed |
| test_reference.test | 9 | 0.001736s | 0.001784s | 0.001763s | byte equality observed |
| test_relaxed.test | 10 | 0.001592s | 0.001630s | 0.001569s | byte equality observed |
| test_same_type.test | 10 | 0.001717s | 0.001696s | 0.001669s | byte equality observed |
| test_stream.test | 7 | 0.002350s | 0.002411s | 0.002366s | byte equality observed |
| test_subscript.test | 10 | 0.001783s | 0.001777s | 0.001725s | byte equality observed |
| test_tuple.test | 10 | 0.001730s | 0.001772s | 0.001765s | byte equality observed |
| test_typeid_of.test | 9 | 0.001801s | 0.001787s | 0.001738s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
