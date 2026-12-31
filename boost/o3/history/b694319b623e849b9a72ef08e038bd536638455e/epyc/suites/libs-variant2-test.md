# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.161764 | 0.338566 | 0.551350 | 0.001897 | 0.000928 | 0.002036 |
| variant_size.test | RUN | 0.280366 | 0.855989 | 1.041689 | 0.002082 | 0.001900 | 0.001962 |
| variant_alternative.test | RUN | 0.361947 | 2.619639 | 1.725125 | 0.001909 | 0.001852 | 0.001684 |
| variant_holds_alternative.test | RUN | 0.263814 | 0.647510 | 1.076593 | 0.001911 | 0.002071 | 0.001680 |
| variant_holds_alternative_cx.test | COMPILE | 0.176444 | 0.379319 | 0.628770 | — | — | — |
| variant_get_by_index.test | RUN | 0.409297 | 2.817322 | 2.105551 | 0.002046 | 0.002038 | 0.002071 |
| variant_get_by_index_cx.test | COMPILE | 0.180005 | 0.374038 | 0.652371 | — | — | — |
| variant_get_by_type.test | RUN | 0.454138 | 2.994788 | 2.298410 | 0.002000 | 0.002190 | 0.001952 |
| variant_get_by_type_cx.test | COMPILE | 0.153872 | 0.347076 | 0.547861 | — | — | — |
| variant_default_construct.test | RUN | 0.397022 | 2.245088 | 1.788968 | 0.001943 | 0.001960 | 0.002015 |
| variant_default_construct_cx.test | COMPILE | 0.180786 | 0.336670 | 0.630127 | — | — | — |
| variant_copy_construct.test | RUN | 0.609560 | 3.725220 | 3.205103 | 0.001793 | 0.001798 | 0.001951 |
| variant_copy_construct_cx.test | COMPILE | 0.190783 | 0.430875 | 0.728092 | — | — | — |
| variant_move_construct.test | RUN | 0.565194 | 3.245886 | 2.962320 | 0.001970 | 0.002038 | 0.002196 |
| variant_move_construct_cx.test | COMPILE | 0.167316 | 0.351790 | 0.549932 | — | — | — |
| variant_value_construct.test | RUN | 0.327239 | 0.838634 | 1.300583 | 0.001762 | 0.001973 | 0.001787 |
| variant_value_construct_cx.test | COMPILE | 0.175566 | 0.386272 | 0.588773 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.321370 | 0.835964 | 1.323784 | 0.001774 | 0.001716 | 0.001984 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.171561 | 0.385138 | 0.647503 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.328561 | 0.840673 | 1.310976 | 0.002120 | 0.002053 | 0.002012 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.167379 | 0.391176 | 0.596438 | — | — | — |
| variant_copy_assign.test | RUN | 0.425370 | 2.601674 | 2.005384 | 0.001949 | 0.001928 | 0.001625 |
| variant_copy_assign_cx.test | COMPILE | 0.161546 | 0.346748 | 0.516399 | — | — | — |
| variant_move_assign.test | RUN | 0.401163 | 2.598473 | 2.022415 | 0.001797 | 0.001775 | 0.001828 |
| variant_move_assign_cx.test | COMPILE | 0.164454 | 0.338255 | 0.533546 | — | — | — |
| variant_value_assign.test | RUN | 0.311432 | 0.928357 | 1.450162 | 0.001931 | 0.001886 | 0.001614 |
| variant_value_assign_cx.test | COMPILE | 0.152961 | 0.325916 | 0.498922 | — | — | — |
| variant_emplace_index.test | RUN | 0.371370 | 1.075066 | 1.605121 | 0.001908 | 0.001854 | 0.002050 |
| variant_emplace_index_cx.test | COMPILE | 0.164398 | 0.326168 | 0.551266 | — | — | — |
| variant_emplace_type.test | RUN | 0.331226 | 0.930102 | 1.419769 | 0.001947 | 0.002056 | 0.002011 |
| variant_emplace_type_cx.test | COMPILE | 0.161324 | 0.353094 | 0.557649 | — | — | — |
| variant_swap.test | RUN | 0.328639 | 1.140932 | 1.493459 | 0.001840 | 0.002110 | 0.001638 |
| variant_eq_ne.test | RUN | 0.283553 | 0.694262 | 1.070191 | 0.001841 | 0.001728 | 0.001926 |
| variant_eq_ne_cx.test | COMPILE | 0.155080 | 0.349445 | 0.551982 | — | — | — |
| variant_lt_gt.test | RUN | 0.312366 | 0.803252 | 1.165206 | 0.001968 | 0.002104 | 0.001962 |
| variant_lt_gt_cx.test | COMPILE | 0.153685 | 0.335603 | 0.504675 | — | — | — |
| variant_destroy.test | RUN | 0.292641 | 0.794751 | 1.177982 | 0.001964 | 0.002110 | 0.002024 |
| variant_visit.test | RUN | 1.754986 | 5.950387 | 17.869537 | 0.002042 | 0.001910 | 0.002074 |
| variant_convert_construct.test | RUN | 0.362578 | 1.046200 | 1.697193 | 0.001895 | 0.001914 | 0.001976 |
| variant_subset.test | RUN | 0.392732 | 1.118612 | 1.758402 | 0.002069 | 0.002024 | 0.002052 |
| variant_valueless.test | RUN | 0.278323 | 0.765101 | 1.167443 | 0.001962 | 0.002043 | 0.002072 |
| variant_copy_construct_throw.test | RUN | 0.216984 | 0.532817 | 0.804328 | 0.001937 | 0.002079 | 0.002025 |
| variant_move_construct_throw.test | RUN | 0.220990 | 0.542639 | 0.812367 | 0.001894 | 0.001979 | 0.002159 |
| variant_convert_construct_throw.test | RUN | 0.224434 | 0.540983 | 0.925562 | 0.001904 | 0.002046 | 0.002020 |
| variant_copy_assign_throw.test | RUN | 0.225542 | 0.507404 | 0.803351 | 0.002026 | 0.002080 | 0.002044 |
| variant_move_assign_throw.test | RUN | 0.217034 | 0.512969 | 0.817016 | 0.001665 | 0.001934 | 0.002033 |
| variant_get_by_index_nx.test | RUN | 0.454942 | 2.457606 | 2.105276 | 0.002010 | 0.002079 | 0.001957 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.168589 | 0.367467 | 0.653081 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.479544 | 2.740892 | 2.207256 | 0.002093 | 0.002056 | 0.001918 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.165902 | 0.351549 | 0.531792 | — | — | — |
| variant_subset_nx.test | RUN | 0.400697 | 1.104319 | 1.772614 | 0.002064 | 0.001946 | 0.001938 |
| variant_hash.test | RUN | 0.382541 | 1.244200 | 1.593807 | 0.001952 | 0.002080 | 0.002037 |
| variant_trivial.test | RUN | 2.335236 | 6.636078 | 11.562613 | 0.002084 | 0.002136 | 0.002184 |
| variant_special.test | RUN | 2.311174 | 7.186538 | 12.365902 | 0.001943 | 0.002078 | 0.002106 |
| variant_visit_derived.test | RUN | 0.264349 | 0.682356 | 1.188638 | 0.002504 | 0.002096 | 0.001992 |
| variant_many_types.test | RUN | 2.072384 | 9.728022 | 16.049898 | 0.001736 | 0.002216 | 0.002056 |
| variant_visit_r.test | RUN | 0.919020 | 3.031442 | 5.879029 | 0.001729 | 0.001871 | 0.001892 |
| variant_derived_construct.test | COMPILE | 0.164023 | 0.313803 | 0.556760 | — | — | — |
| variant_visit_by_index.test | RUN | 0.342859 | 0.823070 | 1.502314 | 0.001710 | 0.001979 | 0.002022 |
| variant_ostream_insert.test | RUN | 0.237934 | 0.694788 | 1.006806 | 0.002088 | 0.002094 | 0.001711 |
| is_output_streamable.test | RUN | 0.312528 | 1.419145 | 1.396969 | 0.001896 | 0.001930 | 0.002012 |
| variant_json_value_from.test | RUN | 0.487314 | 1.156916 | 1.800173 | 0.002090 | 0.002154 | 0.002102 |
| variant_json_value_to.test | RUN | 0.602880 | 1.588807 | 2.437393 | 0.002169 | 0.002052 | 0.002094 |
| variant_uses_double_storage.test | COMPILE | 0.169017 | 0.350474 | 0.657508 | — | — | — |
| variant_derived_construct2.test | RUN | 0.222022 | 0.569236 | 0.935288 | 0.001936 | 0.001884 | 0.002095 |
| variant_visit_cx.test | COMPILE | 0.164332 | 0.346624 | 0.493179 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.146131 | 0.330620 | 0.495345 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.158106 | 0.336784 | 0.502646 | — | — | — |
| variant_index_type_126.test | RUN | 1.362955 | 3.381343 | 7.642809 | 0.001938 | 0.001867 | 0.001960 |
| variant_index_type_127.test | RUN | 1.389573 | 3.266545 | 7.747842 | 0.001875 | 0.002041 | 0.001990 |
| variant_index_type_128.test | RUN | 1.411057 | 3.291117 | 7.837042 | 0.001744 | 0.002101 | 0.002070 |
| variant_index_type_129.test | RUN | 1.400102 | 3.418916 | 7.716976 | 0.002006 | 0.002079 | 0.002130 |
| variant_index_type_254.test | RUN | 4.922511 | 11.766843 | 21.935161 | 0.001800 | 0.001746 | 0.002004 |
| variant_index_type_255.test | RUN | 4.952427 | 11.628888 | 22.504852 | 0.001734 | 0.001920 | 0.002098 |
| variant_index_type_256.test | RUN | 4.773671 | 12.010186 | 22.494503 | 0.001629 | 0.002168 | 0.002032 |
| variant_index_type_257.test | RUN | 4.792109 | 12.031824 | 22.826515 | 0.001840 | 0.001552 | 0.002010 |
| variant_default_construct_cx_2.test | COMPILE | 0.150544 | 0.332980 | 0.464182 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.145049 | 0.342349 | 0.551112 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.149675 | 0.332920 | 0.550202 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.149761 | 0.340041 | 0.511527 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.150283 | 0.333196 | 0.546934 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.151218 | 0.335671 | 0.532070 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.144212 | 0.359387 | 0.418978 | — | — | — |
| variant_issue_55.test | RUN | 0.176365 | 0.531370 | 0.702352 | 0.001562 | 0.001397 | 0.001504 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.991×, 0.991× | 0.992× |
| clang | 0.993× | 0.991×, 0.995× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001429s | 0.001455s | 0.001448s | byte equality observed |
| quick.test | 10 | 0.001430s | 0.000649s | 0.001408s | byte equality observed |
| variant_alternative.test | 10 | 0.001420s | 0.001454s | 0.001395s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001424s | 0.001457s | 0.001440s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001468s | 0.001511s | 0.001464s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001457s | 0.001424s | 0.001432s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001459s | 0.001497s | 0.001434s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001445s | 0.001459s | 0.001415s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001456s | 0.001439s | 0.001454s | byte equality observed |
| variant_default_construct.test | 10 | 0.001440s | 0.001438s | 0.001420s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001455s | 0.001423s | 0.001434s | byte equality observed |
| variant_destroy.test | 10 | 0.001441s | 0.001431s | 0.001441s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001489s | 0.001448s | 0.001410s | byte equality observed |
| variant_emplace_type.test | 9 | 0.001463s | 0.001455s | 0.001443s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001416s | 0.001400s | 0.001443s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001517s | 0.001545s | 0.001569s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001426s | 0.001435s | 0.001422s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001475s | 0.001537s | 0.001485s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001437s | 0.001451s | 0.001409s | byte equality observed |
| variant_hash.test | 10 | 0.001444s | 0.001420s | 0.001402s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001421s | 0.001451s | 0.001430s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001435s | 0.001452s | 0.001441s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001432s | 0.001464s | 0.001424s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001435s | 0.001403s | 0.001465s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001416s | 0.001391s | 0.001410s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001415s | 0.001446s | 0.001434s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001437s | 0.001420s | 0.001445s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001430s | 0.001419s | 0.001409s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001408s | 0.001454s | 0.001419s | byte equality observed |
| variant_index_type_256.test | 9 | 0.001451s | 0.001430s | 0.001433s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001407s | 0.001443s | 0.001422s | byte equality observed |
| variant_issue_55.test | 10 | 0.001443s | 0.001453s | 0.001461s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001481s | 0.001461s | 0.001501s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001498s | 0.001489s | 0.001432s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001426s | 0.001395s | 0.001388s | byte equality observed |
| variant_many_types.test | 10 | 0.001461s | 0.001483s | 0.001482s | byte equality observed |
| variant_move_assign.test | 10 | 0.001431s | 0.001441s | 0.001437s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001451s | 0.001465s | 0.001452s | byte equality observed |
| variant_move_construct.test | 10 | 0.001434s | 0.001464s | 0.001410s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001459s | 0.001465s | 0.001451s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001443s | 0.001470s | 0.001455s | byte equality observed |
| variant_size.test | 10 | 0.001405s | 0.001421s | 0.001409s | byte equality observed |
| variant_special.test | 10 | 0.001513s | 0.001506s | 0.001493s | byte equality observed |
| variant_subset.test | 10 | 0.001475s | 0.001436s | 0.001442s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001414s | 0.001446s | 0.001413s | byte equality observed |
| variant_swap.test | 9 | 0.001455s | 0.001429s | 0.001389s | byte equality observed |
| variant_trivial.test | 10 | 0.001476s | 0.001450s | 0.001420s | byte equality observed |
| variant_value_assign.test | 10 | 0.001460s | 0.001472s | 0.001462s | byte equality observed |
| variant_value_construct.test | 10 | 0.001432s | 0.001446s | 0.001376s | byte equality observed |
| variant_valueless.test | 10 | 0.001488s | 0.001491s | 0.001513s | byte equality observed |
| variant_visit.test | 10 | 0.001457s | 0.001442s | 0.001394s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001443s | 0.001396s | 0.001418s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001421s | 0.001412s | 0.001402s | byte equality observed |
| variant_visit_r.test | 10 | 0.001427s | 0.001420s | 0.001448s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
