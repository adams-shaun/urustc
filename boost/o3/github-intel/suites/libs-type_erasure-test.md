# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.446818 | 1.902112 | 1.567452 | 0.002632 | 0.002739 | 0.002367 |
| test_increment.test | RUN | 0.431618 | 1.427826 | 1.349424 | 0.002351 | 0.002419 | 0.002212 |
| test_add.test | RUN | 0.553390 | 2.320469 | 2.014230 | 0.002702 | 0.002700 | 0.002283 |
| test_add_assign.test | RUN | 0.587204 | 2.482291 | 2.102247 | 0.002584 | 0.002651 | 0.002267 |
| test_callable.test | RUN | 0.972520 | 4.246675 | 4.628603 | 0.003601 | 0.003550 | 0.003766 |
| test_reference.test | RUN | 0.461653 | 1.690303 | 1.408197 | 0.002504 | 0.002555 | 0.002415 |
| test_construct.test | RUN | 1.999712 | 20.878056 | 14.247725 | 0.004601 | 0.004712 | 0.004519 |
| test_relaxed.test | RUN | 0.434590 | 1.200165 | 1.275920 | 0.002238 | 0.002499 | 0.002154 |
| test_assign.test | RUN | 5.391517 | 67.528980 | 48.555629 | 0.007118 | 0.004190 | 0.004543 |
| test_construct_ref.test | RUN | 0.563483 | 2.936302 | 2.048578 | 0.003127 | 0.003256 | 0.003047 |
| test_construct_cref.test | RUN | 0.634013 | 2.772747 | 2.670451 | 0.003500 | 0.003470 | 0.003123 |
| test_any_cast.test | RUN | 0.517714 | 2.923183 | 2.019472 | 0.002927 | 0.002846 | 0.002711 |
| test_binding_of.test | RUN | 0.414867 | 1.126412 | 1.173470 | 0.002281 | 0.002170 | 0.002097 |
| test_typeid_of.test | RUN | 0.453070 | 1.563133 | 1.403423 | 0.002288 | 0.002507 | 0.002471 |
| test_nested.test | RUN | 0.482972 | 1.596117 | 1.569139 | 0.002330 | 0.002398 | 0.001947 |
| test_less.test | RUN | 0.647929 | 3.083262 | 2.550512 | 0.003317 | 0.003174 | 0.003045 |
| test_equal.test | RUN | 0.594356 | 2.982216 | 2.129934 | 0.002744 | 0.002695 | 0.002676 |
| test_negate.test | RUN | 0.419352 | 1.184841 | 1.268677 | 0.002578 | 0.002185 | 0.002297 |
| test_dereference.test | RUN | 0.484794 | 1.566335 | 1.460026 | 0.002579 | 0.002254 | 0.002436 |
| test_subscript.test | RUN | 0.505064 | 1.757442 | 1.434632 | 0.002423 | 0.002442 | 0.002042 |
| test_forward_iterator.test | RUN | 0.587040 | 1.953710 | 1.899582 | 0.002794 | 0.002532 | 0.002418 |
| test_tuple.test | RUN | 0.539817 | 1.961312 | 1.615230 | 0.002633 | 0.002587 | 0.002379 |
| test_stream.test | RUN | 0.649672 | 3.339420 | 2.537234 | 0.003136 | 0.002941 | 0.002998 |
| test_deduced.test | RUN | 0.429773 | 1.195118 | 1.210245 | 0.002391 | 0.002403 | 0.002274 |
| test_same_type.test | RUN | 0.516146 | 1.606594 | 1.470732 | 0.002492 | 0.002274 | 0.002227 |
| test_member.test | RUN | 0.633898 | 3.138190 | 2.452830 | 0.003186 | 0.003428 | 0.003254 |
| test_null.test | RUN | 0.443286 | 1.469462 | 1.245210 | 0.002438 | 0.002516 | 0.002213 |
| test_free.test | RUN | 0.550280 | 2.611285 | 1.798009 | 0.003114 | 0.002545 | 0.002499 |
| test_is_empty.test | RUN | 0.400698 | 1.285574 | 1.198048 | 0.002372 | 0.002376 | 0.002192 |
| test_dynamic_any_cast.test | RUN | 0.784101 | 3.906798 | 3.549698 | 0.003231 | 0.003553 | 0.003052 |
| test_limits.test | RUN | 0.701793 | 2.688345 | 2.348149 | 0.002600 | 0.002724 | 0.002512 |
| test_param.test | COMPILE | 0.274276 | 0.746398 | 0.747416 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.266071 | 0.558360 | 0.673142 | — | — | — |
| test_sfinae.test | COMPILE | 0.268040 | 0.561292 | 0.705387 | — | — | — |
| test_interface_order.test | COMPILE | 0.262353 | 0.545356 | 0.675773 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.031153 | 0.052680 | 0.060785 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.254578 | 0.542882 | 0.614146 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.253697 | 0.553110 | 0.593110 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.257053 | 0.540381 | 0.616588 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.253038 | 0.521546 | 0.621105 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.247473 | 0.526790 | 0.593890 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.238638 | 0.517371 | 0.585822 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.251579 | 0.528466 | 0.605177 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.263351 | 0.527327 | 0.621604 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.251588 | 0.513199 | 0.597830 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.248439 | 0.528351 | 0.610371 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.252974 | 0.521352 | 0.608709 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.252543 | 0.544325 | 0.631197 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.253043 | 0.558673 | 0.638257 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.252730 | 0.541322 | 0.616519 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.261080 | 0.541428 | 0.619967 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.250707 | 0.514175 | 0.588780 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.255819 | 0.524971 | 0.619814 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.254456 | 0.527477 | 0.610253 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.256753 | 0.531972 | 0.609829 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.253661 | 0.539128 | 0.624249 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.253612 | 0.538493 | 0.630085 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.254956 | 0.526599 | 0.650111 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.238639 | 0.495910 | 0.636614 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.173720 | 0.506749 | 0.504203 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.957× | 0.952×, 0.962× | 0.979× |
| clang | 0.988× | 1.010×, 0.967× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.001491s | 0.001431s | 0.001366s | byte equality observed |
| test_add_assign.test | 10 | 0.001430s | 0.001403s | 0.001339s | byte equality observed |
| test_any_cast.test | 10 | 0.001579s | 0.001514s | 0.001497s | byte equality observed |
| test_assign.test | 5 | 0.004024s | 0.003496s | 0.003942s | byte equality observed |
| test_binding.test | 10 | 0.001345s | 0.001296s | 0.001283s | byte equality observed |
| test_binding_of.test | 10 | 0.001292s | 0.001247s | 0.001259s | byte equality observed |
| test_callable.test | 9 | 0.001886s | 0.001858s | 0.001839s | byte equality observed |
| test_construct.test | 7 | 0.002385s | 0.002315s | 0.002324s | byte equality observed |
| test_construct_cref.test | 9 | 0.001759s | 0.001715s | 0.001698s | byte equality observed |
| test_construct_ref.test | 10 | 0.001642s | 0.001545s | 0.001581s | byte equality observed |
| test_deduced.test | 10 | 0.001310s | 0.001253s | 0.001263s | byte equality observed |
| test_dereference.test | 10 | 0.001370s | 0.001297s | 0.001322s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001778s | 0.001725s | 0.001737s | byte equality observed |
| test_equal.test | 10 | 0.001562s | 0.001476s | 0.001498s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001374s | 0.001330s | 0.001332s | byte equality observed |
| test_free.test | 10 | 0.001566s | 0.001519s | 0.001529s | byte equality observed |
| test_increment.test | 10 | 0.001365s | 0.001312s | 0.001306s | byte equality observed |
| test_is_empty.test | 10 | 0.001325s | 0.001285s | 0.001323s | byte equality observed |
| test_less.test | 10 | 0.001613s | 0.001634s | 0.001600s | byte equality observed |
| test_limits.test | 10 | 0.001375s | 0.001388s | 0.001389s | byte equality observed |
| test_member.test | 9 | 0.001745s | 0.001786s | 0.001740s | byte equality observed |
| test_negate.test | 10 | 0.001245s | 0.001280s | 0.001296s | byte equality observed |
| test_nested.test | 10 | 0.001338s | 0.001328s | 0.001315s | byte equality observed |
| test_null.test | 10 | 0.001341s | 0.001369s | 0.001312s | byte equality observed |
| test_reference.test | 10 | 0.001372s | 0.001381s | 0.001368s | byte equality observed |
| test_relaxed.test | 10 | 0.001320s | 0.001323s | 0.001295s | byte equality observed |
| test_same_type.test | 10 | 0.001392s | 0.001350s | 0.001338s | byte equality observed |
| test_stream.test | 10 | 0.001727s | 0.001663s | 0.001707s | byte equality observed |
| test_subscript.test | 10 | 0.001397s | 0.001352s | 0.001374s | byte equality observed |
| test_tuple.test | 10 | 0.001459s | 0.001336s | 0.001419s | byte equality observed |
| test_typeid_of.test | 10 | 0.001438s | 0.001372s | 0.001381s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
