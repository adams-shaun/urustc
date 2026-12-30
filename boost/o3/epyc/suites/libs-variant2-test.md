# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.161229 | 0.350059 | 0.446735 | 0.002422 | 0.001127 | 0.002254 |
| variant_size.test | RUN | 0.271797 | 0.810166 | 0.844692 | 0.002444 | 0.002764 | 0.002410 |
| variant_alternative.test | RUN | 0.341684 | 2.526272 | 1.427640 | 0.002229 | 0.002522 | 0.001710 |
| variant_holds_alternative.test | RUN | 0.263724 | 0.641812 | 0.838058 | 0.002544 | 0.002430 | 0.002010 |
| variant_holds_alternative_cx.test | COMPILE | 0.176067 | 0.362623 | 0.497689 | — | — | — |
| variant_get_by_index.test | RUN | 0.410155 | 2.730818 | 1.680188 | 0.002545 | 0.002475 | 0.002094 |
| variant_get_by_index_cx.test | COMPILE | 0.181581 | 0.363892 | 0.512982 | — | — | — |
| variant_get_by_type.test | RUN | 0.434497 | 2.886906 | 1.800066 | 0.002589 | 0.002506 | 0.002598 |
| variant_get_by_type_cx.test | COMPILE | 0.175790 | 0.325006 | 0.417567 | — | — | — |
| variant_default_construct.test | RUN | 0.409788 | 2.211786 | 1.457677 | 0.002412 | 0.002446 | 0.002451 |
| variant_default_construct_cx.test | COMPILE | 0.182098 | 0.366286 | 0.476742 | — | — | — |
| variant_copy_construct.test | RUN | 0.557816 | 3.655874 | 2.700187 | 0.002143 | 0.002070 | 0.002364 |
| variant_copy_construct_cx.test | COMPILE | 0.195263 | 0.428963 | 0.604165 | — | — | — |
| variant_move_construct.test | RUN | 0.557918 | 3.185346 | 2.475804 | 0.002082 | 0.002461 | 0.001903 |
| variant_move_construct_cx.test | COMPILE | 0.162123 | 0.319810 | 0.445701 | — | — | — |
| variant_value_construct.test | RUN | 0.312693 | 0.809320 | 1.063698 | 0.001948 | 0.002423 | 0.001929 |
| variant_value_construct_cx.test | COMPILE | 0.169342 | 0.392118 | 0.508653 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.313879 | 0.809355 | 1.082025 | 0.001926 | 0.002092 | 0.001855 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.180904 | 0.382150 | 0.513573 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.316049 | 0.808027 | 1.026480 | 0.001885 | 0.002306 | 0.002106 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.167016 | 0.382175 | 0.447039 | — | — | — |
| variant_copy_assign.test | RUN | 0.403550 | 2.511689 | 1.601456 | 0.002281 | 0.002541 | 0.002292 |
| variant_copy_assign_cx.test | COMPILE | 0.148118 | 0.320421 | 0.394707 | — | — | — |
| variant_move_assign.test | RUN | 0.404920 | 2.519025 | 1.634084 | 0.002112 | 0.002362 | 0.002236 |
| variant_move_assign_cx.test | COMPILE | 0.156124 | 0.320855 | 0.430574 | — | — | — |
| variant_value_assign.test | RUN | 0.326815 | 0.897585 | 1.120050 | 0.002097 | 0.002078 | 0.001791 |
| variant_value_assign_cx.test | COMPILE | 0.154471 | 0.315687 | 0.409262 | — | — | — |
| variant_emplace_index.test | RUN | 0.350891 | 1.064834 | 1.236986 | 0.002475 | 0.002134 | 0.001935 |
| variant_emplace_index_cx.test | COMPILE | 0.150548 | 0.318229 | 0.355995 | — | — | — |
| variant_emplace_type.test | RUN | 0.324347 | 0.888818 | 1.144530 | 0.002234 | 0.002216 | 0.002302 |
| variant_emplace_type_cx.test | COMPILE | 0.155396 | 0.311140 | 0.431420 | — | — | — |
| variant_swap.test | RUN | 0.349231 | 1.098542 | 1.199397 | 0.002192 | 0.002184 | 0.002050 |
| variant_eq_ne.test | RUN | 0.284249 | 0.693763 | 0.868327 | 0.002132 | 0.002122 | 0.001876 |
| variant_eq_ne_cx.test | COMPILE | 0.158500 | 0.309829 | 0.419977 | — | — | — |
| variant_lt_gt.test | RUN | 0.303812 | 0.771016 | 0.954753 | 0.002355 | 0.002518 | 0.002330 |
| variant_lt_gt_cx.test | COMPILE | 0.153324 | 0.312202 | 0.431367 | — | — | — |
| variant_destroy.test | RUN | 0.291986 | 0.761871 | 0.935324 | 0.002394 | 0.002530 | 0.002347 |
| variant_visit.test | RUN | 1.693505 | 6.196806 | 14.909669 | 0.002205 | 0.002084 | 0.001896 |
| variant_convert_construct.test | RUN | 0.362648 | 0.999144 | 1.318336 | 0.002502 | 0.002749 | 0.002178 |
| variant_subset.test | RUN | 0.372065 | 1.138241 | 1.377748 | 0.002532 | 0.002440 | 0.002291 |
| variant_valueless.test | RUN | 0.288958 | 0.690131 | 0.965941 | 0.002102 | 0.002209 | 0.002053 |
| variant_copy_construct_throw.test | RUN | 0.214807 | 0.524824 | 0.683364 | 0.002364 | 0.002579 | 0.002306 |
| variant_move_construct_throw.test | RUN | 0.217300 | 0.447064 | 0.620673 | 0.002404 | 0.002520 | 0.002307 |
| variant_convert_construct_throw.test | RUN | 0.235956 | 0.551564 | 0.681673 | 0.001955 | 0.001870 | 0.002016 |
| variant_copy_assign_throw.test | RUN | 0.217113 | 0.508247 | 0.685579 | 0.002320 | 0.002716 | 0.002002 |
| variant_move_assign_throw.test | RUN | 0.220424 | 0.529082 | 0.582699 | 0.002235 | 0.002518 | 0.002214 |
| variant_get_by_index_nx.test | RUN | 0.448603 | 2.357755 | 1.655122 | 0.002344 | 0.002334 | 0.002103 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.175438 | 0.382946 | 0.465048 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.457028 | 2.670804 | 1.785121 | 0.002458 | 0.001932 | 0.002290 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.156633 | 0.336447 | 0.449521 | — | — | — |
| variant_subset_nx.test | RUN | 0.392152 | 1.114708 | 1.364944 | 0.002322 | 0.002626 | 0.002535 |
| variant_hash.test | RUN | 0.387767 | 1.223123 | 1.306006 | 0.002455 | 0.002472 | 0.001875 |
| variant_trivial.test | RUN | 2.120120 | 7.107951 | 9.874363 | 0.002400 | 0.002799 | 0.001830 |
| variant_special.test | RUN | 2.186688 | 8.034739 | 10.169771 | 0.002729 | 0.002382 | 0.002374 |
| variant_visit_derived.test | RUN | 0.279315 | 0.632372 | 0.956621 | 0.002346 | 0.002634 | 0.002368 |
| variant_many_types.test | RUN | 2.060317 | 9.994141 | 13.016877 | 0.002090 | 0.002491 | 0.002284 |
| variant_visit_r.test | RUN | 0.927437 | 2.987889 | 4.927490 | 0.002404 | 0.002372 | 0.002284 |
| variant_derived_construct.test | COMPILE | 0.172120 | 0.288131 | 0.445735 | — | — | — |
| variant_visit_by_index.test | RUN | 0.361898 | 0.877982 | 1.175932 | 0.002307 | 0.002467 | 0.002232 |
| variant_ostream_insert.test | RUN | 0.245523 | 0.716117 | 0.696223 | 0.002159 | 0.002461 | 0.002140 |
| is_output_streamable.test | RUN | 0.302825 | 1.515818 | 1.121306 | 0.001920 | 0.002554 | 0.002412 |
| variant_json_value_from.test | RUN | 0.494101 | 1.153395 | 1.487075 | 0.002242 | 0.002666 | 0.002293 |
| variant_json_value_to.test | RUN | 0.579121 | 1.583283 | 1.869376 | 0.002323 | 0.002534 | 0.002324 |
| variant_uses_double_storage.test | COMPILE | 0.161768 | 0.343084 | 0.472293 | — | — | — |
| variant_derived_construct2.test | RUN | 0.218912 | 0.572864 | 0.711088 | 0.002027 | 0.002422 | 0.001842 |
| variant_visit_cx.test | COMPILE | 0.144918 | 0.331172 | 0.370378 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.155588 | 0.323300 | 0.379323 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.154354 | 0.313011 | 0.409726 | — | — | — |
| variant_index_type_126.test | RUN | 1.333589 | 3.388211 | 6.110650 | 0.002296 | 0.002446 | 0.001807 |
| variant_index_type_127.test | RUN | 1.351177 | 3.469445 | 6.209498 | 0.002392 | 0.002825 | 0.002060 |
| variant_index_type_128.test | RUN | 1.358609 | 3.491121 | 6.266353 | 0.001906 | 0.002276 | 0.002214 |
| variant_index_type_129.test | RUN | 1.388009 | 3.481247 | 6.134346 | 0.002436 | 0.002529 | 0.002234 |
| variant_index_type_254.test | RUN | 4.806740 | 12.664430 | 18.719876 | 0.001882 | 0.002929 | 0.001734 |
| variant_index_type_255.test | RUN | 4.697728 | 12.483156 | 18.990838 | 0.002035 | 0.002394 | 0.001942 |
| variant_index_type_256.test | RUN | 4.793834 | 12.976592 | 19.491140 | 0.001969 | 0.002108 | 0.002122 |
| variant_index_type_257.test | RUN | 4.756593 | 12.951628 | 19.786976 | 0.002232 | 0.002171 | 0.002400 |
| variant_default_construct_cx_2.test | COMPILE | 0.141899 | 0.325574 | 0.468028 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.135186 | 0.347978 | 0.468405 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.149872 | 0.318615 | 0.447503 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.153277 | 0.331080 | 0.343068 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.149364 | 0.326074 | 0.416779 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.136866 | 0.319857 | 0.352431 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.112250 | 0.284774 | 0.385947 | — | — | — |
| variant_issue_55.test | RUN | 0.213426 | 0.618063 | 0.566049 | 0.001668 | 0.001968 | 0.001587 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 1.011×, 1.016× | 0.992× |
| clang | 1.023× | 1.036×, 1.009× | 0.980× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001291s | 0.001303s | 0.001310s | byte equality observed |
| quick.test | 10 | 0.001263s | 0.000578s | 0.001314s | byte equality observed |
| variant_alternative.test | 10 | 0.001289s | 0.001325s | 0.001405s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001313s | 0.001305s | 0.001390s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001323s | 0.001326s | 0.001408s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001297s | 0.001306s | 0.001409s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001350s | 0.001353s | 0.001423s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001306s | 0.001344s | 0.001432s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001326s | 0.001328s | 0.001495s | byte equality observed |
| variant_default_construct.test | 10 | 0.001289s | 0.001317s | 0.001436s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001294s | 0.001313s | 0.001430s | byte equality observed |
| variant_destroy.test | 10 | 0.001307s | 0.001299s | 0.001412s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001298s | 0.001321s | 0.001426s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001313s | 0.001305s | 0.001427s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001307s | 0.001303s | 0.001437s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001392s | 0.001393s | 0.001510s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001346s | 0.001318s | 0.001409s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001359s | 0.001367s | 0.001483s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001292s | 0.001339s | 0.001412s | byte equality observed |
| variant_hash.test | 8 | 0.001287s | 0.001332s | 0.001422s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001321s | 0.001338s | 0.001427s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001309s | 0.001312s | 0.001421s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001305s | 0.001306s | 0.001401s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001319s | 0.001317s | 0.001409s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001295s | 0.001338s | 0.001365s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001281s | 0.001311s | 0.001346s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001294s | 0.001280s | 0.001289s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001296s | 0.001289s | 0.001330s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001310s | 0.001306s | 0.001342s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001324s | 0.001316s | 0.001338s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001308s | 0.001292s | 0.001341s | byte equality observed |
| variant_issue_55.test | 10 | 0.001331s | 0.001327s | 0.001356s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001386s | 0.001346s | 0.001386s | byte equality observed |
| variant_json_value_to.test | 9 | 0.001352s | 0.001324s | 0.001363s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001309s | 0.001302s | 0.001309s | byte equality observed |
| variant_many_types.test | 10 | 0.001373s | 0.001373s | 0.001299s | byte equality observed |
| variant_move_assign.test | 10 | 0.001326s | 0.001324s | 0.001342s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001345s | 0.001348s | 0.001332s | byte equality observed |
| variant_move_construct.test | 10 | 0.001328s | 0.001298s | 0.001345s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001352s | 0.001302s | 0.001330s | byte equality observed |
| variant_ostream_insert.test | 7 | 0.001348s | 0.001328s | 0.001303s | byte equality observed |
| variant_size.test | 10 | 0.001317s | 0.001356s | 0.001299s | byte equality observed |
| variant_special.test | 10 | 0.001425s | 0.001460s | 0.001377s | byte equality observed |
| variant_subset.test | 10 | 0.001357s | 0.001392s | 0.001351s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001325s | 0.001376s | 0.001328s | byte equality observed |
| variant_swap.test | 10 | 0.001335s | 0.001415s | 0.001303s | byte equality observed |
| variant_trivial.test | 10 | 0.001391s | 0.001447s | 0.001334s | byte equality observed |
| variant_value_assign.test | 10 | 0.001316s | 0.001401s | 0.001311s | byte equality observed |
| variant_value_construct.test | 10 | 0.001321s | 0.001329s | 0.001289s | byte equality observed |
| variant_valueless.test | 8 | 0.001376s | 0.001397s | 0.001350s | byte equality observed |
| variant_visit.test | 10 | 0.001330s | 0.001244s | 0.001320s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001308s | 0.001288s | 0.001294s | byte equality observed |
| variant_visit_derived.test | 9 | 0.001301s | 0.001295s | 0.001261s | byte equality observed |
| variant_visit_r.test | 10 | 0.001321s | 0.001319s | 0.001274s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
