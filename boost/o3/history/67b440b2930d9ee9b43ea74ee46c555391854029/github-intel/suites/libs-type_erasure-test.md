# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.415139 | 1.818471 | 1.462222 | 0.001991 | 0.002778 | 0.002044 |
| test_increment.test | RUN | 0.412832 | 1.385805 | 1.274120 | 0.002378 | 0.002403 | 0.002161 |
| test_add.test | RUN | 0.524417 | 2.245404 | 1.873887 | 0.002369 | 0.002670 | 0.002107 |
| test_add_assign.test | RUN | 0.531683 | 2.409182 | 1.970488 | 0.002635 | 0.002438 | 0.002201 |
| test_callable.test | RUN | 0.911250 | 4.204676 | 4.303887 | 0.002998 | 0.003678 | 0.003301 |
| test_reference.test | RUN | 0.410459 | 1.677307 | 1.357160 | 0.002231 | 0.002533 | 0.002129 |
| test_construct.test | RUN | 2.043613 | 21.310528 | 13.237543 | 0.004191 | 0.004262 | 0.003940 |
| test_relaxed.test | RUN | 0.399423 | 1.182891 | 1.188119 | 0.002463 | 0.002441 | 0.001882 |
| test_assign.test | RUN | 5.945067 | 68.407364 | 45.553173 | 0.006446 | 0.004220 | 0.004316 |
| test_construct_ref.test | RUN | 0.503478 | 2.905088 | 1.960043 | 0.002850 | 0.002876 | 0.002627 |
| test_construct_cref.test | RUN | 0.674644 | 2.756815 | 2.410616 | 0.003003 | 0.003296 | 0.002897 |
| test_any_cast.test | RUN | 0.492053 | 2.882230 | 1.909195 | 0.002758 | 0.002621 | 0.002597 |
| test_binding_of.test | RUN | 0.372463 | 1.050731 | 1.125595 | 0.001953 | 0.002444 | 0.002023 |
| test_typeid_of.test | RUN | 0.404186 | 1.518973 | 1.265425 | 0.002168 | 0.002606 | 0.002146 |
| test_nested.test | RUN | 0.467804 | 1.534439 | 1.451665 | 0.002213 | 0.002785 | 0.002066 |
| test_less.test | RUN | 0.647576 | 3.061098 | 2.443801 | 0.002848 | 0.002948 | 0.002836 |
| test_equal.test | RUN | 0.544708 | 2.917828 | 2.057433 | 0.002721 | 0.002823 | 0.002282 |
| test_negate.test | RUN | 0.479663 | 1.148954 | 1.155343 | 0.003404 | 0.002404 | 0.002041 |
| test_dereference.test | RUN | 0.425298 | 1.510341 | 1.328480 | 0.002183 | 0.002397 | 0.002334 |
| test_subscript.test | RUN | 0.436981 | 1.650686 | 1.462466 | 0.002019 | 0.002642 | 0.002063 |
| test_forward_iterator.test | RUN | 0.560689 | 1.883805 | 1.644535 | 0.002204 | 0.002591 | 0.002108 |
| test_tuple.test | RUN | 0.615965 | 1.889063 | 1.534126 | 0.002308 | 0.002597 | 0.002322 |
| test_stream.test | RUN | 0.617937 | 3.175040 | 2.391374 | 0.003085 | 0.003056 | 0.002849 |
| test_deduced.test | RUN | 0.379458 | 1.120882 | 1.129607 | 0.002347 | 0.002336 | 0.002078 |
| test_same_type.test | RUN | 0.492156 | 1.527873 | 1.387141 | 0.003054 | 0.002722 | 0.002289 |
| test_member.test | RUN | 0.579013 | 2.990781 | 2.289936 | 0.003312 | 0.003421 | 0.002910 |
| test_null.test | RUN | 0.402232 | 1.420492 | 1.214421 | 0.002230 | 0.002375 | 0.002020 |
| test_free.test | RUN | 0.484717 | 2.563785 | 1.623440 | 0.002709 | 0.003003 | 0.002439 |
| test_is_empty.test | RUN | 0.403240 | 1.251409 | 1.135117 | 0.002083 | 0.002388 | 0.001873 |
| test_dynamic_any_cast.test | RUN | 0.735944 | 3.745161 | 3.352058 | 0.003074 | 0.003151 | 0.002886 |
| test_limits.test | RUN | 0.670689 | 2.548463 | 2.170866 | 0.002399 | 0.002590 | 0.002121 |
| test_param.test | COMPILE | 0.255109 | 0.678275 | 0.727013 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.246782 | 0.512760 | 0.652813 | — | — | — |
| test_sfinae.test | COMPILE | 0.248972 | 0.538015 | 0.661582 | — | — | — |
| test_interface_order.test | COMPILE | 0.244710 | 0.512701 | 0.608697 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027996 | 0.049618 | 0.055410 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.234768 | 0.517664 | 0.586904 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.235536 | 0.505173 | 0.569124 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.228798 | 0.498223 | 0.586459 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.233567 | 0.507503 | 0.606462 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.228255 | 0.501633 | 0.564802 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.226255 | 0.489326 | 0.576552 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.231082 | 0.508147 | 0.588017 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.245161 | 0.521247 | 0.622492 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.227295 | 0.490912 | 0.576281 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.231610 | 0.491848 | 0.590049 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.231139 | 0.491784 | 0.565290 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.232435 | 0.505298 | 0.595573 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.231847 | 0.530085 | 0.612918 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.236885 | 0.536806 | 0.606058 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.233557 | 0.510021 | 0.608889 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.231868 | 0.513364 | 0.573239 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.232233 | 0.525098 | 0.587130 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.237942 | 0.521293 | 0.609768 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.234738 | 0.521291 | 0.625620 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.237358 | 0.529303 | 0.633929 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.234218 | 0.509416 | 0.614792 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.213723 | 0.519074 | 0.619158 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.215011 | 0.504715 | 0.588309 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.194434 | 0.454983 | 0.511476 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981× | 0.978×, 0.984× | 0.999× |
| clang | 0.978× | 0.980×, 0.976× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001365s | 0.001374s | 0.001335s | byte equality observed |
| test_add_assign.test | 10 | 0.001377s | 0.001384s | 0.001349s | byte equality observed |
| test_any_cast.test | 10 | 0.001501s | 0.001438s | 0.001463s | byte equality observed |
| test_assign.test | 5 | 0.004024s | 0.003363s | 0.003937s | byte equality observed |
| test_binding.test | 10 | 0.001253s | 0.001292s | 0.001249s | byte equality observed |
| test_binding_of.test | 10 | 0.001257s | 0.001233s | 0.001227s | byte equality observed |
| test_callable.test | 10 | 0.001781s | 0.001761s | 0.001745s | byte equality observed |
| test_construct.test | 8 | 0.002286s | 0.002306s | 0.002262s | byte equality observed |
| test_construct_cref.test | 10 | 0.001679s | 0.001660s | 0.001604s | byte equality observed |
| test_construct_ref.test | 10 | 0.001529s | 0.001515s | 0.001499s | byte equality observed |
| test_deduced.test | 10 | 0.001266s | 0.001260s | 0.001218s | byte equality observed |
| test_dereference.test | 10 | 0.001311s | 0.001267s | 0.001266s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001680s | 0.001657s | 0.001660s | byte equality observed |
| test_equal.test | 10 | 0.001463s | 0.001461s | 0.001410s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001340s | 0.001290s | 0.001264s | byte equality observed |
| test_free.test | 8 | 0.001413s | 0.001456s | 0.001431s | byte equality observed |
| test_increment.test | 10 | 0.001287s | 0.001264s | 0.001246s | byte equality observed |
| test_is_empty.test | 10 | 0.001277s | 0.001245s | 0.001250s | byte equality observed |
| test_less.test | 10 | 0.001529s | 0.001542s | 0.001519s | byte equality observed |
| test_limits.test | 10 | 0.001374s | 0.001350s | 0.001317s | byte equality observed |
| test_member.test | 10 | 0.001698s | 0.001698s | 0.001623s | byte equality observed |
| test_negate.test | 10 | 0.001246s | 0.001238s | 0.001237s | byte equality observed |
| test_nested.test | 8 | 0.001263s | 0.001283s | 0.001209s | byte equality observed |
| test_null.test | 7 | 0.001286s | 0.001279s | 0.001302s | byte equality observed |
| test_reference.test | 10 | 0.001324s | 0.001308s | 0.001266s | byte equality observed |
| test_relaxed.test | 10 | 0.001253s | 0.001267s | 0.001252s | byte equality observed |
| test_same_type.test | 5 | 0.001320s | 0.001305s | 0.001274s | byte equality observed |
| test_stream.test | 10 | 0.001577s | 0.001571s | 0.001585s | byte equality observed |
| test_subscript.test | 10 | 0.001358s | 0.001319s | 0.001311s | byte equality observed |
| test_tuple.test | 9 | 0.001323s | 0.001316s | 0.001280s | byte equality observed |
| test_typeid_of.test | 10 | 0.001332s | 0.001321s | 0.001301s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
