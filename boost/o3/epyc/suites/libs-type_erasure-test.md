# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.706269 | 2.804242 | 2.826051 | 0.004234 | 0.003984 | 0.003976 |
| test_increment.test | RUN | 0.680230 | 2.076867 | 2.466834 | 0.003627 | 0.003903 | 0.004092 |
| test_add.test | RUN | 0.862453 | 3.290390 | 3.581681 | 0.004420 | 0.004772 | 0.004198 |
| test_add_assign.test | RUN | 0.932906 | 3.568121 | 3.676628 | 0.004283 | 0.004720 | 0.004829 |
| test_callable.test | RUN | 1.416045 | 6.056825 | 7.692482 | 0.007634 | 0.008505 | 0.008283 |
| test_reference.test | RUN | 0.716566 | 2.492314 | 2.565005 | 0.003962 | 0.004538 | 0.004400 |
| test_construct.test | RUN | 2.912788 | 28.810914 | 22.523854 | 0.010965 | 0.009775 | 0.009438 |
| test_relaxed.test | RUN | 0.712185 | 1.748013 | 2.265272 | 0.003622 | 0.003657 | 0.003936 |
| test_assign.test | RUN | 7.206869 | 87.972377 | 72.113544 | 0.016661 | 0.008650 | 0.009263 |
| test_construct_ref.test | RUN | 0.836979 | 4.333202 | 3.571889 | 0.005778 | 0.005862 | 0.006275 |
| test_construct_cref.test | RUN | 0.931773 | 4.015911 | 4.494309 | 0.006631 | 0.006449 | 0.006721 |
| test_any_cast.test | RUN | 0.789166 | 4.043940 | 3.419372 | 0.005502 | 0.005605 | 0.006081 |
| test_binding_of.test | RUN | 0.641674 | 1.709630 | 2.058632 | 0.003523 | 0.003536 | 0.004024 |
| test_typeid_of.test | RUN | 0.748887 | 2.347602 | 2.428821 | 0.004512 | 0.004407 | 0.004211 |
| test_nested.test | RUN | 0.768048 | 2.258362 | 2.794969 | 0.004240 | 0.004100 | 0.004153 |
| test_less.test | RUN | 0.984496 | 4.412398 | 4.483239 | 0.005501 | 0.005856 | 0.005944 |
| test_equal.test | RUN | 0.927216 | 4.235151 | 3.764040 | 0.005221 | 0.004894 | 0.005505 |
| test_negate.test | RUN | 0.650028 | 1.628314 | 2.154829 | 0.003938 | 0.003385 | 0.003618 |
| test_dereference.test | RUN | 0.714312 | 2.118002 | 2.564595 | 0.004009 | 0.004276 | 0.004193 |
| test_subscript.test | RUN | 0.760259 | 2.359842 | 2.691174 | 0.004229 | 0.004225 | 0.004591 |
| test_forward_iterator.test | RUN | 0.896020 | 2.919748 | 2.843952 | 0.004044 | 0.004347 | 0.004198 |
| test_tuple.test | RUN | 0.795431 | 2.928035 | 2.948249 | 0.004550 | 0.003999 | 0.003737 |
| test_stream.test | RUN | 0.960102 | 4.396785 | 4.605271 | 0.006093 | 0.005833 | 0.005709 |
| test_deduced.test | RUN | 0.661603 | 1.549470 | 2.174765 | 0.003601 | 0.003420 | 0.003460 |
| test_same_type.test | RUN | 0.729621 | 2.190093 | 2.636980 | 0.004216 | 0.003873 | 0.004278 |
| test_member.test | RUN | 0.907348 | 4.529587 | 4.208779 | 0.007001 | 0.006598 | 0.007534 |
| test_null.test | RUN | 0.656871 | 2.245872 | 2.014460 | 0.003964 | 0.004007 | 0.003861 |
| test_free.test | RUN | 0.821765 | 3.706043 | 3.313434 | 0.005619 | 0.005253 | 0.005703 |
| test_is_empty.test | RUN | 0.645245 | 1.796539 | 2.028579 | 0.003978 | 0.003863 | 0.003565 |
| test_dynamic_any_cast.test | RUN | 1.144797 | 5.294281 | 5.981303 | 0.006542 | 0.005884 | 0.005750 |
| test_limits.test | RUN | 1.113631 | 3.642271 | 4.255774 | 0.004331 | 0.004778 | 0.004615 |
| test_param.test | COMPILE | 0.452418 | 1.128778 | 1.451532 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.447567 | 0.775565 | 1.174424 | — | — | — |
| test_sfinae.test | COMPILE | 0.429558 | 0.820277 | 1.146328 | — | — | — |
| test_interface_order.test | COMPILE | 0.426719 | 0.840477 | 1.310282 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.049592 | 0.081467 | 0.092411 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.435807 | 0.808635 | 1.208264 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.411577 | 0.829025 | 1.052397 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.412704 | 0.797898 | 1.223914 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.409563 | 0.746703 | 1.227789 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.414612 | 0.822600 | 1.118621 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.395258 | 0.777858 | 1.181212 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.408174 | 0.726621 | 1.219968 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.423530 | 0.834987 | 1.131595 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.405836 | 0.755206 | 1.185439 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.409877 | 0.809680 | 1.222096 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.405922 | 0.799155 | 1.063882 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.415432 | 0.776228 | 1.206488 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.424421 | 0.856242 | 1.250877 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.412627 | 0.861039 | 1.196411 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.414072 | 0.825262 | 1.288711 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.411587 | 0.810476 | 1.028740 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.420250 | 0.841989 | 1.251542 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.408004 | 0.788574 | 1.231433 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.413743 | 0.820304 | 1.104061 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.408555 | 0.846010 | 1.287208 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.418065 | 0.759830 | 1.088242 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.428844 | 0.834871 | 1.272004 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.408787 | 0.807479 | 1.146820 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.267409 | 0.642251 | 0.849176 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.961× | 0.961×, 0.961× | 1.005× |
| clang | 0.974× | 0.983×, 0.965× | 0.979× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 7 | 0.003106s | 0.003049s | 0.003018s | byte equality observed |
| test_add_assign.test | 7 | 0.003026s | 0.003004s | 0.003017s | byte equality observed |
| test_any_cast.test | 7 | 0.003683s | 0.003449s | 0.003575s | byte equality observed |
| test_assign.test | 3 | 0.011211s | 0.009194s | 0.010349s | byte equality observed |
| test_binding.test | 9 | 0.002856s | 0.002769s | 0.002783s | byte equality observed |
| test_binding_of.test | 8 | 0.002611s | 0.002545s | 0.002569s | byte equality observed |
| test_callable.test | 5 | 0.004832s | 0.004768s | 0.004910s | byte equality observed |
| test_construct.test | 4 | 0.006400s | 0.006300s | 0.006258s | byte equality observed |
| test_construct_cref.test | 6 | 0.004319s | 0.004193s | 0.004313s | byte equality observed |
| test_construct_ref.test | 6 | 0.003766s | 0.003675s | 0.003818s | byte equality observed |
| test_deduced.test | 8 | 0.002670s | 0.002548s | 0.002551s | byte equality observed |
| test_dereference.test | 8 | 0.002839s | 0.002708s | 0.002780s | byte equality observed |
| test_dynamic_any_cast.test | 6 | 0.004279s | 0.004152s | 0.004168s | byte equality observed |
| test_equal.test | 7 | 0.003536s | 0.003381s | 0.003466s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002910s | 0.002819s | 0.002844s | byte equality observed |
| test_free.test | 7 | 0.003509s | 0.003382s | 0.003435s | byte equality observed |
| test_increment.test | 8 | 0.002795s | 0.002662s | 0.002733s | byte equality observed |
| test_is_empty.test | 8 | 0.002708s | 0.002693s | 0.002697s | byte equality observed |
| test_less.test | 6 | 0.003831s | 0.003736s | 0.003831s | byte equality observed |
| test_limits.test | 8 | 0.003011s | 0.002962s | 0.002991s | byte equality observed |
| test_member.test | 5 | 0.004448s | 0.004448s | 0.004285s | byte equality observed |
| test_negate.test | 8 | 0.002653s | 0.002544s | 0.002546s | byte equality observed |
| test_nested.test | 8 | 0.002748s | 0.002700s | 0.002665s | byte equality observed |
| test_null.test | 8 | 0.002860s | 0.002779s | 0.002823s | byte equality observed |
| test_reference.test | 8 | 0.002917s | 0.002972s | 0.002832s | byte equality observed |
| test_relaxed.test | 8 | 0.002658s | 0.002610s | 0.002531s | byte equality observed |
| test_same_type.test | 8 | 0.002878s | 0.002804s | 0.002780s | byte equality observed |
| test_stream.test | 6 | 0.004058s | 0.004056s | 0.003999s | byte equality observed |
| test_subscript.test | 8 | 0.002924s | 0.002924s | 0.002901s | byte equality observed |
| test_tuple.test | 7 | 0.002947s | 0.002845s | 0.002922s | byte equality observed |
| test_typeid_of.test | 8 | 0.002949s | 0.002882s | 0.002893s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
