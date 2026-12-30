# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.439761 | 1.785629 | 1.578628 | 0.003603 | 0.003545 | 0.003519 |
| test_increment.test | RUN | 0.466812 | 1.334746 | 1.330029 | 0.003635 | 0.003387 | 0.003051 |
| test_add.test | RUN | 0.559937 | 2.111780 | 2.020711 | 0.003740 | 0.003342 | 0.003685 |
| test_add_assign.test | RUN | 0.573323 | 2.238322 | 2.084743 | 0.004011 | 0.003480 | 0.003928 |
| test_callable.test | RUN | 0.977478 | 4.020969 | 5.042058 | 0.005718 | 0.005722 | 0.006023 |
| test_reference.test | RUN | 0.477980 | 1.552975 | 1.426749 | 0.003448 | 0.003375 | 0.003700 |
| test_construct.test | RUN | 1.933641 | 23.819621 | 15.138151 | 0.008058 | 0.007180 | 0.007632 |
| test_relaxed.test | RUN | 0.424852 | 1.174459 | 1.303689 | 0.003182 | 0.003222 | 0.003461 |
| test_assign.test | RUN | 5.052827 | 76.003725 | 52.472998 | 0.010383 | 0.007476 | 0.007430 |
| test_construct_ref.test | RUN | 0.540700 | 2.708718 | 2.192460 | 0.004583 | 0.004515 | 0.005052 |
| test_construct_cref.test | RUN | 0.602557 | 2.604146 | 2.730118 | 0.005289 | 0.005225 | 0.005832 |
| test_any_cast.test | RUN | 0.507214 | 2.745310 | 2.011825 | 0.004229 | 0.004303 | 0.004551 |
| test_binding_of.test | RUN | 0.429447 | 1.069938 | 1.250299 | 0.003256 | 0.003218 | 0.003168 |
| test_typeid_of.test | RUN | 0.432189 | 1.439202 | 1.409492 | 0.003496 | 0.003616 | 0.003715 |
| test_nested.test | RUN | 0.479787 | 1.526803 | 1.543686 | 0.003270 | 0.003614 | 0.003575 |
| test_less.test | RUN | 0.660911 | 2.930914 | 2.670826 | 0.005317 | 0.004521 | 0.004759 |
| test_equal.test | RUN | 0.582867 | 2.730457 | 2.284033 | 0.005039 | 0.004216 | 0.004124 |
| test_negate.test | RUN | 0.422905 | 1.122156 | 1.217342 | 0.003930 | 0.003262 | 0.003381 |
| test_dereference.test | RUN | 0.539657 | 1.387699 | 1.518306 | 0.003511 | 0.003647 | 0.003656 |
| test_subscript.test | RUN | 0.503449 | 1.581074 | 1.646178 | 0.003530 | 0.003738 | 0.003786 |
| test_forward_iterator.test | RUN | 0.601216 | 1.788735 | 1.946594 | 0.003455 | 0.003537 | 0.003101 |
| test_tuple.test | RUN | 0.526238 | 1.763139 | 1.655482 | 0.003646 | 0.003656 | 0.003731 |
| test_stream.test | RUN | 0.671537 | 2.909733 | 2.460119 | 0.005104 | 0.005077 | 0.004772 |
| test_deduced.test | RUN | 0.434169 | 1.075608 | 1.250257 | 0.003285 | 0.003113 | 0.002971 |
| test_same_type.test | RUN | 0.490937 | 1.493979 | 1.547943 | 0.003551 | 0.003530 | 0.003456 |
| test_member.test | RUN | 0.634918 | 3.143665 | 2.230616 | 0.005237 | 0.005427 | 0.005016 |
| test_null.test | RUN | 0.437382 | 1.471174 | 1.269250 | 0.003473 | 0.003489 | 0.003362 |
| test_free.test | RUN | 0.551003 | 2.524242 | 1.872575 | 0.003938 | 0.004554 | 0.003994 |
| test_is_empty.test | RUN | 0.418658 | 1.247914 | 1.185438 | 0.003382 | 0.003193 | 0.003165 |
| test_dynamic_any_cast.test | RUN | 0.800165 | 3.517372 | 3.114735 | 0.005017 | 0.005344 | 0.004804 |
| test_limits.test | RUN | 0.694191 | 2.446161 | 2.351199 | 0.003642 | 0.003537 | 0.003697 |
| test_param.test | COMPILE | 0.279369 | 0.687224 | 0.740838 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.283574 | 0.481328 | 0.652939 | — | — | — |
| test_sfinae.test | COMPILE | 0.278836 | 0.520463 | 0.711637 | — | — | — |
| test_interface_order.test | COMPILE | 0.272289 | 0.482664 | 0.664469 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.036205 | 0.052587 | 0.057961 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.275170 | 0.499100 | 0.609775 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.269019 | 0.494638 | 0.556971 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.262212 | 0.471286 | 0.612503 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.272600 | 0.484131 | 0.614735 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.264697 | 0.489607 | 0.568117 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.257558 | 0.475146 | 0.591928 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.262160 | 0.485522 | 0.600949 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.281084 | 0.548944 | 0.573691 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.255603 | 0.515177 | 0.594660 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.249958 | 0.535306 | 0.615620 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.249229 | 0.500791 | 0.594584 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.255450 | 0.506998 | 0.634832 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.264853 | 0.503822 | 0.562165 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.265675 | 0.538053 | 0.646455 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.259765 | 0.525299 | 0.649485 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.258719 | 0.519255 | 0.522780 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.260136 | 0.516520 | 0.644209 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.258340 | 0.516720 | 0.648306 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.259596 | 0.501933 | 0.567635 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.273399 | 0.497721 | 0.644286 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.260534 | 0.503531 | 0.551492 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.261497 | 0.505142 | 0.615532 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.262922 | 0.500390 | 0.520400 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.236443 | 0.451860 | 0.471471 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.939× | 0.956×, 0.922× | 0.971× |
| clang | 0.961× | 0.969×, 0.954× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 9 | 0.001992s | 0.001956s | 0.001845s | byte equality observed |
| test_add_assign.test | 9 | 0.001979s | 0.001941s | 0.001823s | byte equality observed |
| test_any_cast.test | 8 | 0.002301s | 0.002169s | 0.002102s | byte equality observed |
| test_assign.test | 4 | 0.005759s | 0.005191s | 0.005410s | byte equality observed |
| test_binding.test | 10 | 0.001825s | 0.001768s | 0.001698s | byte equality observed |
| test_binding_of.test | 10 | 0.001684s | 0.001610s | 0.001556s | byte equality observed |
| test_callable.test | 6 | 0.003027s | 0.002939s | 0.002841s | byte equality observed |
| test_construct.test | 5 | 0.003881s | 0.003858s | 0.003809s | byte equality observed |
| test_construct_cref.test | 7 | 0.002697s | 0.002611s | 0.002542s | byte equality observed |
| test_construct_ref.test | 7 | 0.002423s | 0.002343s | 0.002265s | byte equality observed |
| test_deduced.test | 10 | 0.001704s | 0.001645s | 0.001562s | byte equality observed |
| test_dereference.test | 10 | 0.001828s | 0.001746s | 0.001704s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002668s | 0.002560s | 0.002531s | byte equality observed |
| test_equal.test | 8 | 0.002212s | 0.002125s | 0.002067s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001802s | 0.001763s | 0.001696s | byte equality observed |
| test_free.test | 8 | 0.002185s | 0.002112s | 0.002084s | byte equality observed |
| test_increment.test | 10 | 0.001726s | 0.001682s | 0.001612s | byte equality observed |
| test_is_empty.test | 10 | 0.001754s | 0.001669s | 0.001622s | byte equality observed |
| test_less.test | 8 | 0.002389s | 0.002339s | 0.002257s | byte equality observed |
| test_limits.test | 9 | 0.001938s | 0.001893s | 0.001833s | byte equality observed |
| test_member.test | 7 | 0.002738s | 0.002683s | 0.002581s | byte equality observed |
| test_negate.test | 10 | 0.001663s | 0.001618s | 0.001554s | byte equality observed |
| test_nested.test | 10 | 0.001752s | 0.001699s | 0.001635s | byte equality observed |
| test_null.test | 10 | 0.001826s | 0.001830s | 0.001692s | byte equality observed |
| test_reference.test | 10 | 0.001900s | 0.001864s | 0.001727s | byte equality observed |
| test_relaxed.test | 10 | 0.001696s | 0.001640s | 0.001557s | byte equality observed |
| test_same_type.test | 10 | 0.001825s | 0.001794s | 0.001641s | byte equality observed |
| test_stream.test | 7 | 0.002603s | 0.002471s | 0.002405s | byte equality observed |
| test_subscript.test | 9 | 0.001848s | 0.001800s | 0.001748s | byte equality observed |
| test_tuple.test | 9 | 0.001872s | 0.001844s | 0.001753s | byte equality observed |
| test_typeid_of.test | 9 | 0.001895s | 0.001865s | 0.001742s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
