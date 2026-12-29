# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.446514 | 1.596661 | 1.342771 | 0.003690 | 0.003231 | 0.003174 |
| test_increment.test | RUN | 0.435932 | 1.184086 | 1.159128 | 0.003112 | 0.003066 | 0.002971 |
| test_add.test | RUN | 0.542729 | 1.877844 | 1.735328 | 0.003741 | 0.003272 | 0.003418 |
| test_add_assign.test | RUN | 0.597505 | 2.006670 | 1.813077 | 0.003865 | 0.003269 | 0.003474 |
| test_callable.test | RUN | 0.935632 | 3.584153 | 4.283860 | 0.006117 | 0.005334 | 0.006004 |
| test_reference.test | RUN | 0.438317 | 1.413483 | 1.258985 | 0.003422 | 0.003355 | 0.003434 |
| test_construct.test | RUN | 1.823536 | 19.024547 | 13.096559 | 0.007344 | 0.007197 | 0.007033 |
| test_relaxed.test | RUN | 0.427447 | 1.000113 | 1.112320 | 0.003421 | 0.002818 | 0.003010 |
| test_assign.test | RUN | 4.711630 | 56.289059 | 48.618975 | 0.010148 | 0.006851 | 0.007431 |
| test_construct_ref.test | RUN | 0.559274 | 2.487144 | 1.989588 | 0.004143 | 0.003945 | 0.004337 |
| test_construct_cref.test | RUN | 0.603174 | 2.271438 | 2.351598 | 0.005388 | 0.004863 | 0.005098 |
| test_any_cast.test | RUN | 0.497130 | 2.359511 | 1.843425 | 0.004060 | 0.004028 | 0.004062 |
| test_binding_of.test | RUN | 0.403975 | 0.945666 | 1.016636 | 0.003057 | 0.002859 | 0.003145 |
| test_typeid_of.test | RUN | 0.454383 | 1.267983 | 1.248114 | 0.003643 | 0.003294 | 0.003394 |
| test_nested.test | RUN | 0.471654 | 1.338377 | 1.463263 | 0.003012 | 0.003081 | 0.003082 |
| test_less.test | RUN | 0.607525 | 2.545408 | 2.408579 | 0.004517 | 0.004188 | 0.004438 |
| test_equal.test | RUN | 0.587594 | 2.392229 | 1.990820 | 0.004371 | 0.003842 | 0.003913 |
| test_negate.test | RUN | 0.413148 | 1.001387 | 1.031118 | 0.003193 | 0.002865 | 0.002851 |
| test_dereference.test | RUN | 0.473124 | 1.207942 | 1.322413 | 0.003383 | 0.003093 | 0.003197 |
| test_subscript.test | RUN | 0.503328 | 1.410403 | 1.284844 | 0.003608 | 0.003170 | 0.003099 |
| test_forward_iterator.test | RUN | 0.555330 | 1.581415 | 1.847372 | 0.003473 | 0.003127 | 0.003158 |
| test_tuple.test | RUN | 0.506003 | 1.539055 | 1.538406 | 0.003601 | 0.003173 | 0.003320 |
| test_stream.test | RUN | 0.686322 | 2.680393 | 2.390122 | 0.005019 | 0.004244 | 0.004421 |
| test_deduced.test | RUN | 0.417130 | 0.971508 | 1.038489 | 0.003070 | 0.002929 | 0.002865 |
| test_same_type.test | RUN | 0.466153 | 1.304951 | 1.405033 | 0.003485 | 0.003026 | 0.003244 |
| test_member.test | RUN | 0.614006 | 2.553692 | 2.032284 | 0.005201 | 0.005088 | 0.004730 |
| test_null.test | RUN | 0.416248 | 1.191970 | 1.153014 | 0.003670 | 0.003006 | 0.003132 |
| test_free.test | RUN | 0.532910 | 2.159271 | 1.674099 | 0.004453 | 0.003793 | 0.003874 |
| test_is_empty.test | RUN | 0.419743 | 1.060279 | 1.075848 | 0.003489 | 0.003214 | 0.002961 |
| test_dynamic_any_cast.test | RUN | 0.794476 | 3.351128 | 3.176219 | 0.004760 | 0.004687 | 0.004853 |
| test_limits.test | RUN | 0.700341 | 2.307530 | 1.937076 | 0.003509 | 0.003048 | 0.003189 |
| test_param.test | COMPILE | 0.290490 | 0.632406 | 0.681084 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.276890 | 0.457127 | 0.617392 | — | — | — |
| test_sfinae.test | COMPILE | 0.292696 | 0.469468 | 0.648277 | — | — | — |
| test_interface_order.test | COMPILE | 0.276855 | 0.453657 | 0.557962 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.036058 | 0.048027 | 0.058887 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.248670 | 0.448702 | 0.528347 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.248070 | 0.461654 | 0.564808 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.241152 | 0.452837 | 0.579935 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.245412 | 0.494276 | 0.538245 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.253003 | 0.501500 | 0.580566 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.243757 | 0.454149 | 0.552467 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.251742 | 0.453183 | 0.507995 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.261159 | 0.461540 | 0.580618 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.244330 | 0.438011 | 0.527028 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.247224 | 0.445780 | 0.560539 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.242241 | 0.434452 | 0.547150 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.243721 | 0.461852 | 0.500525 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.249907 | 0.444509 | 0.576877 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.249074 | 0.467874 | 0.579920 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.257269 | 0.484866 | 0.508410 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.251368 | 0.462935 | 0.533640 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.251858 | 0.461741 | 0.509337 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.252382 | 0.472864 | 0.558741 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.249852 | 0.451760 | 0.588823 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.254809 | 0.463049 | 0.512172 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.258647 | 0.478249 | 0.576371 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.264803 | 0.469165 | 0.587879 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.251340 | 0.454772 | 0.530721 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.251215 | 0.410814 | 0.467419 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.953×† | 0.927×, 0.980× | 1.032× |
| clang | 0.973× | 0.975×, 0.971× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001822s | 0.001726s | 0.001778s | byte equality observed |
| test_add_assign.test | 10 | 0.001777s | 0.001709s | 0.001729s | byte equality observed |
| test_any_cast.test | 9 | 0.002040s | 0.002000s | 0.002014s | byte equality observed |
| test_assign.test | 4 | 0.005175s | 0.004666s | 0.005030s | byte equality observed |
| test_binding.test | 10 | 0.001668s | 0.001621s | 0.001656s | byte equality observed |
| test_binding_of.test | 10 | 0.001542s | 0.001483s | 0.001494s | byte equality observed |
| test_callable.test | 6 | 0.002783s | 0.002674s | 0.002693s | byte equality observed |
| test_construct.test | 5 | 0.003569s | 0.003504s | 0.003577s | byte equality observed |
| test_construct_cref.test | 7 | 0.002466s | 0.002404s | 0.002404s | byte equality observed |
| test_construct_ref.test | 8 | 0.002220s | 0.002089s | 0.002154s | byte equality observed |
| test_deduced.test | 10 | 0.001578s | 0.001475s | 0.001478s | byte equality observed |
| test_dereference.test | 10 | 0.001679s | 0.001586s | 0.001633s | byte equality observed |
| test_dynamic_any_cast.test | 7 | 0.002433s | 0.002353s | 0.002362s | byte equality observed |
| test_equal.test | 8 | 0.002039s | 0.001958s | 0.001955s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001679s | 0.001612s | 0.001665s | byte equality observed |
| test_free.test | 9 | 0.002005s | 0.001965s | 0.002032s | byte equality observed |
| test_increment.test | 10 | 0.001624s | 0.001523s | 0.001577s | byte equality observed |
| test_is_empty.test | 10 | 0.001613s | 0.001549s | 0.001592s | byte equality observed |
| test_less.test | 8 | 0.002219s | 0.002136s | 0.002167s | byte equality observed |
| test_limits.test | 9 | 0.001774s | 0.001677s | 0.001747s | byte equality observed |
| test_member.test | 7 | 0.002524s | 0.002462s | 0.002510s | byte equality observed |
| test_negate.test | 10 | 0.001518s | 0.001506s | 0.001539s | byte equality observed |
| test_nested.test | 10 | 0.001614s | 0.001565s | 0.001584s | byte equality observed |
| test_null.test | 10 | 0.001658s | 0.001628s | 0.001625s | byte equality observed |
| test_reference.test | 10 | 0.001723s | 0.001679s | 0.001693s | byte equality observed |
| test_relaxed.test | 10 | 0.001583s | 0.001516s | 0.001537s | byte equality observed |
| test_same_type.test | 10 | 0.001666s | 0.001608s | 0.001640s | byte equality observed |
| test_stream.test | 8 | 0.002332s | 0.002254s | 0.002368s | byte equality observed |
| test_subscript.test | 10 | 0.001718s | 0.001653s | 0.001701s | byte equality observed |
| test_tuple.test | 10 | 0.001743s | 0.001673s | 0.001710s | byte equality observed |
| test_typeid_of.test | 8 | 0.001733s | 0.001681s | 0.001720s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
