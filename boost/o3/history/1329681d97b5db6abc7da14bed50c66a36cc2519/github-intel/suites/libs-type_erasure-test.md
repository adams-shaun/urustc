# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.416270 | 1.774302 | 1.495645 | 0.002376 | 0.002019 | 0.002265 |
| test_increment.test | RUN | 0.399123 | 1.346867 | 1.297022 | 0.002436 | 0.002240 | 0.002228 |
| test_add.test | RUN | 0.528692 | 2.162335 | 1.973986 | 0.002478 | 0.002277 | 0.002407 |
| test_add_assign.test | RUN | 0.531476 | 2.343480 | 2.089509 | 0.002506 | 0.002392 | 0.002272 |
| test_callable.test | RUN | 0.904149 | 3.993785 | 4.520114 | 0.003297 | 0.003305 | 0.003225 |
| test_reference.test | RUN | 0.429396 | 1.614745 | 1.413637 | 0.002234 | 0.002316 | 0.002270 |
| test_construct.test | RUN | 1.802365 | 18.510560 | 13.757949 | 0.004310 | 0.003891 | 0.003670 |
| test_relaxed.test | RUN | 0.398545 | 1.139249 | 1.236051 | 0.002319 | 0.002200 | 0.002261 |
| test_assign.test | RUN | 5.053772 | 61.727741 | 49.444645 | 0.006932 | 0.003932 | 0.004568 |
| test_construct_ref.test | RUN | 0.500390 | 2.827340 | 2.021805 | 0.002823 | 0.002752 | 0.002629 |
| test_construct_cref.test | RUN | 0.584001 | 2.676774 | 2.572019 | 0.002865 | 0.003106 | 0.003077 |
| test_any_cast.test | RUN | 0.488712 | 2.780214 | 1.956598 | 0.002595 | 0.002729 | 0.002598 |
| test_binding_of.test | RUN | 0.368327 | 1.055316 | 1.143213 | 0.002125 | 0.002064 | 0.002129 |
| test_typeid_of.test | RUN | 0.395390 | 1.538213 | 1.307606 | 0.002096 | 0.002356 | 0.002149 |
| test_nested.test | RUN | 0.449804 | 1.473773 | 1.508212 | 0.002270 | 0.002289 | 0.002237 |
| test_less.test | RUN | 0.587891 | 2.939398 | 2.491426 | 0.002737 | 0.002749 | 0.002956 |
| test_equal.test | RUN | 0.578815 | 2.858599 | 2.111721 | 0.002840 | 0.002539 | 0.002653 |
| test_negate.test | RUN | 0.378591 | 1.117837 | 1.220809 | 0.002401 | 0.002011 | 0.002138 |
| test_dereference.test | RUN | 0.424028 | 1.483839 | 1.441753 | 0.002206 | 0.002276 | 0.002308 |
| test_subscript.test | RUN | 0.479612 | 1.658779 | 1.522535 | 0.002537 | 0.002326 | 0.001896 |
| test_forward_iterator.test | RUN | 0.520335 | 1.876128 | 1.753920 | 0.002452 | 0.002282 | 0.002131 |
| test_tuple.test | RUN | 0.454883 | 1.896051 | 1.484324 | 0.002192 | 0.002414 | 0.002163 |
| test_stream.test | RUN | 0.659318 | 3.122348 | 2.474787 | 0.003354 | 0.002749 | 0.003078 |
| test_deduced.test | RUN | 0.379707 | 1.086105 | 1.191976 | 0.002004 | 0.002280 | 0.002151 |
| test_same_type.test | RUN | 0.434384 | 1.448010 | 1.422335 | 0.002122 | 0.002305 | 0.002294 |
| test_member.test | RUN | 0.587212 | 2.988123 | 2.434744 | 0.002989 | 0.003112 | 0.002866 |
| test_null.test | RUN | 0.386453 | 1.430958 | 1.252558 | 0.001990 | 0.002348 | 0.002498 |
| test_free.test | RUN | 0.490583 | 2.444931 | 1.708540 | 0.002143 | 0.002465 | 0.002396 |
| test_is_empty.test | RUN | 0.369804 | 1.193925 | 1.192678 | 0.002268 | 0.002129 | 0.002252 |
| test_dynamic_any_cast.test | RUN | 0.721882 | 3.534027 | 3.544780 | 0.003026 | 0.003050 | 0.003037 |
| test_limits.test | RUN | 0.644253 | 2.477539 | 2.323320 | 0.002234 | 0.002315 | 0.002348 |
| test_param.test | COMPILE | 0.253751 | 0.667547 | 0.755187 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.246353 | 0.517397 | 0.649713 | — | — | — |
| test_sfinae.test | COMPILE | 0.247355 | 0.523433 | 0.696967 | — | — | — |
| test_interface_order.test | COMPILE | 0.240181 | 0.504831 | 0.645307 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027025 | 0.045860 | 0.056745 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.232430 | 0.491061 | 0.619260 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.231197 | 0.502702 | 0.605514 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.228425 | 0.487336 | 0.610340 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.229219 | 0.492580 | 0.609815 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.228568 | 0.490260 | 0.581279 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.222185 | 0.470035 | 0.591708 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.227684 | 0.477736 | 0.605646 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.239643 | 0.514660 | 0.609460 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.228001 | 0.468325 | 0.588479 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.227639 | 0.479513 | 0.605411 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.228967 | 0.490695 | 0.575266 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.229142 | 0.499748 | 0.609523 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.230502 | 0.512640 | 0.630621 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.231048 | 0.523439 | 0.633337 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.229589 | 0.524403 | 0.636225 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.227587 | 0.490063 | 0.597362 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.232615 | 0.506783 | 0.600104 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.231136 | 0.502412 | 0.631656 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.232648 | 0.496743 | 0.636814 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.233586 | 0.504922 | 0.628345 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.234492 | 0.497025 | 0.632544 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.232294 | 0.496351 | 0.635004 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.229474 | 0.460469 | 0.624961 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.192564 | 0.371015 | 0.428853 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.977×, 0.974× | 0.995× |
| clang | 0.973× | 0.970×, 0.976× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 8 | 0.001440s | 0.001397s | 0.001373s | byte equality observed |
| test_add_assign.test | 10 | 0.001417s | 0.001385s | 0.001345s | byte equality observed |
| test_any_cast.test | 10 | 0.001519s | 0.001496s | 0.001531s | byte equality observed |
| test_assign.test | 5 | 0.003948s | 0.003372s | 0.003829s | byte equality observed |
| test_binding.test | 10 | 0.001306s | 0.001313s | 0.001263s | byte equality observed |
| test_binding_of.test | 10 | 0.001268s | 0.001268s | 0.001221s | byte equality observed |
| test_callable.test | 10 | 0.001822s | 0.001782s | 0.001767s | byte equality observed |
| test_construct.test | 9 | 0.002303s | 0.002317s | 0.002295s | byte equality observed |
| test_construct_cref.test | 10 | 0.001695s | 0.001670s | 0.001643s | byte equality observed |
| test_construct_ref.test | 10 | 0.001562s | 0.001529s | 0.001512s | byte equality observed |
| test_deduced.test | 10 | 0.001282s | 0.001267s | 0.001237s | byte equality observed |
| test_dereference.test | 10 | 0.001344s | 0.001301s | 0.001289s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001675s | 0.001664s | 0.001658s | byte equality observed |
| test_equal.test | 10 | 0.001482s | 0.001500s | 0.001467s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001336s | 0.001302s | 0.001281s | byte equality observed |
| test_free.test | 10 | 0.001454s | 0.001480s | 0.001437s | byte equality observed |
| test_increment.test | 10 | 0.001328s | 0.001281s | 0.001296s | byte equality observed |
| test_is_empty.test | 10 | 0.001312s | 0.001288s | 0.001261s | byte equality observed |
| test_less.test | 10 | 0.001560s | 0.001521s | 0.001515s | byte equality observed |
| test_limits.test | 10 | 0.001399s | 0.001370s | 0.001373s | byte equality observed |
| test_member.test | 9 | 0.001715s | 0.001721s | 0.001667s | byte equality observed |
| test_negate.test | 10 | 0.001269s | 0.001270s | 0.001215s | byte equality observed |
| test_nested.test | 10 | 0.001311s | 0.001303s | 0.001272s | byte equality observed |
| test_null.test | 10 | 0.001326s | 0.001303s | 0.001257s | byte equality observed |
| test_reference.test | 10 | 0.001355s | 0.001351s | 0.001336s | byte equality observed |
| test_relaxed.test | 10 | 0.001297s | 0.001263s | 0.001234s | byte equality observed |
| test_same_type.test | 10 | 0.001316s | 0.001314s | 0.001307s | byte equality observed |
| test_stream.test | 10 | 0.001666s | 0.001588s | 0.001610s | byte equality observed |
| test_subscript.test | 10 | 0.001365s | 0.001325s | 0.001325s | byte equality observed |
| test_tuple.test | 10 | 0.001341s | 0.001334s | 0.001323s | byte equality observed |
| test_typeid_of.test | 8 | 0.001345s | 0.001360s | 0.001330s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
