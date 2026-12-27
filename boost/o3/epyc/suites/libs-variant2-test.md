# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.165251 | 0.379490 | 0.557918 | 0.002020 | 0.000847 | 0.001956 |
| variant_size.test | RUN | 0.300942 | 0.840377 | 1.060827 | 0.002173 | 0.002048 | 0.001829 |
| variant_alternative.test | RUN | 0.374976 | 2.620216 | 1.715072 | 0.001821 | 0.001875 | 0.001884 |
| variant_holds_alternative.test | RUN | 0.281504 | 0.642064 | 1.057598 | 0.001936 | 0.002004 | 0.002046 |
| variant_holds_alternative_cx.test | COMPILE | 0.171308 | 0.393593 | 0.606913 | — | — | — |
| variant_get_by_index.test | RUN | 0.430263 | 2.824647 | 2.126542 | 0.002056 | 0.002000 | 0.002092 |
| variant_get_by_index_cx.test | COMPILE | 0.173112 | 0.398853 | 0.639429 | — | — | — |
| variant_get_by_type.test | RUN | 0.427789 | 3.008491 | 2.283482 | 0.002112 | 0.002083 | 0.002062 |
| variant_get_by_type_cx.test | COMPILE | 0.163373 | 0.351834 | 0.526166 | — | — | — |
| variant_default_construct.test | RUN | 0.409183 | 2.213036 | 1.849792 | 0.001944 | 0.001933 | 0.001676 |
| variant_default_construct_cx.test | COMPILE | 0.182161 | 0.364249 | 0.564498 | — | — | — |
| variant_copy_construct.test | RUN | 0.645817 | 3.753972 | 3.252669 | 0.001988 | 0.001710 | 0.002066 |
| variant_copy_construct_cx.test | COMPILE | 0.198451 | 0.431098 | 0.758157 | — | — | — |
| variant_move_construct.test | RUN | 0.604486 | 3.248090 | 2.950737 | 0.002196 | 0.001970 | 0.001948 |
| variant_move_construct_cx.test | COMPILE | 0.161599 | 0.355282 | 0.556032 | — | — | — |
| variant_value_construct.test | RUN | 0.324797 | 0.839403 | 1.321314 | 0.001877 | 0.001938 | 0.001914 |
| variant_value_construct_cx.test | COMPILE | 0.187478 | 0.386105 | 0.605780 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.332839 | 0.841894 | 1.307175 | 0.001870 | 0.001896 | 0.002091 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.189786 | 0.396577 | 0.651528 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.334319 | 0.853081 | 1.362389 | 0.002072 | 0.001873 | 0.002090 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.190396 | 0.389806 | 0.666619 | — | — | — |
| variant_copy_assign.test | RUN | 0.442065 | 2.621046 | 2.010772 | 0.001792 | 0.002082 | 0.001921 |
| variant_copy_assign_cx.test | COMPILE | 0.154051 | 0.339797 | 0.545197 | — | — | — |
| variant_move_assign.test | RUN | 0.427830 | 2.620471 | 1.997389 | 0.001936 | 0.001873 | 0.001652 |
| variant_move_assign_cx.test | COMPILE | 0.158308 | 0.343893 | 0.548809 | — | — | — |
| variant_value_assign.test | RUN | 0.335272 | 0.923672 | 1.484422 | 0.001903 | 0.001849 | 0.001617 |
| variant_value_assign_cx.test | COMPILE | 0.159723 | 0.337090 | 0.503740 | — | — | — |
| variant_emplace_index.test | RUN | 0.363079 | 1.067911 | 1.633371 | 0.001902 | 0.002024 | 0.002074 |
| variant_emplace_index_cx.test | COMPILE | 0.159269 | 0.335392 | 0.556522 | — | — | — |
| variant_emplace_type.test | RUN | 0.348229 | 0.938842 | 1.434676 | 0.002118 | 0.001973 | 0.002094 |
| variant_emplace_type_cx.test | COMPILE | 0.159473 | 0.348553 | 0.550153 | — | — | — |
| variant_swap.test | RUN | 0.361478 | 1.166684 | 1.523042 | 0.001976 | 0.002093 | 0.001669 |
| variant_eq_ne.test | RUN | 0.282765 | 0.696471 | 1.125071 | 0.001922 | 0.002207 | 0.002072 |
| variant_eq_ne_cx.test | COMPILE | 0.167083 | 0.352967 | 0.500254 | — | — | — |
| variant_lt_gt.test | RUN | 0.319749 | 0.815621 | 1.205169 | 0.002113 | 0.002182 | 0.002117 |
| variant_lt_gt_cx.test | COMPILE | 0.153509 | 0.330874 | 0.558124 | — | — | — |
| variant_destroy.test | RUN | 0.308581 | 0.798389 | 1.190985 | 0.001966 | 0.002079 | 0.002086 |
| variant_visit.test | RUN | 1.778902 | 6.060137 | 17.925230 | 0.001742 | 0.001938 | 0.001992 |
| variant_convert_construct.test | RUN | 0.375353 | 1.044680 | 1.617511 | 0.001974 | 0.001952 | 0.002068 |
| variant_subset.test | RUN | 0.406393 | 1.149250 | 1.725765 | 0.001810 | 0.002017 | 0.002029 |
| variant_valueless.test | RUN | 0.291129 | 0.729056 | 1.181994 | 0.002103 | 0.001927 | 0.002109 |
| variant_copy_construct_throw.test | RUN | 0.230904 | 0.562580 | 0.807425 | 0.002034 | 0.001725 | 0.001906 |
| variant_move_construct_throw.test | RUN | 0.224967 | 0.544408 | 0.875114 | 0.001952 | 0.001824 | 0.002110 |
| variant_convert_construct_throw.test | RUN | 0.239587 | 0.606455 | 0.848991 | 0.002093 | 0.001922 | 0.002066 |
| variant_copy_assign_throw.test | RUN | 0.229878 | 0.529945 | 0.800531 | 0.001941 | 0.002158 | 0.002086 |
| variant_move_assign_throw.test | RUN | 0.227069 | 0.522335 | 0.861162 | 0.001959 | 0.001960 | 0.002078 |
| variant_get_by_index_nx.test | RUN | 0.475735 | 2.475413 | 2.043911 | 0.002120 | 0.001957 | 0.002098 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.170617 | 0.420190 | 0.646696 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.493801 | 2.706076 | 2.228336 | 0.001890 | 0.002024 | 0.001968 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.158895 | 0.359793 | 0.503376 | — | — | — |
| variant_subset_nx.test | RUN | 0.406344 | 1.081011 | 1.760399 | 0.001992 | 0.001917 | 0.001966 |
| variant_hash.test | RUN | 0.389800 | 1.239335 | 1.622639 | 0.001971 | 0.001768 | 0.002008 |
| variant_trivial.test | RUN | 2.410034 | 6.532959 | 11.185566 | 0.002169 | 0.002110 | 0.001924 |
| variant_special.test | RUN | 2.383800 | 7.097638 | 12.408572 | 0.002212 | 0.002214 | 0.002088 |
| variant_visit_derived.test | RUN | 0.270357 | 0.656203 | 1.194015 | 0.002042 | 0.001936 | 0.001961 |
| variant_many_types.test | RUN | 2.210452 | 9.754406 | 16.045636 | 0.001533 | 0.001848 | 0.001664 |
| variant_visit_r.test | RUN | 1.032218 | 3.091043 | 5.999616 | 0.002311 | 0.001873 | 0.001494 |
| variant_derived_construct.test | COMPILE | 0.166595 | 0.313310 | 0.529888 | — | — | — |
| variant_visit_by_index.test | RUN | 0.371593 | 0.818887 | 1.441383 | 0.002026 | 0.001818 | 0.002067 |
| variant_ostream_insert.test | RUN | 0.261301 | 0.697437 | 0.955517 | 0.002070 | 0.002080 | 0.002084 |
| is_output_streamable.test | RUN | 0.311456 | 1.485678 | 1.417184 | 0.001802 | 0.002082 | 0.001949 |
| variant_json_value_from.test | RUN | 0.499192 | 1.149331 | 1.817587 | 0.002181 | 0.002119 | 0.001839 |
| variant_json_value_to.test | RUN | 0.600854 | 1.624114 | 2.380114 | 0.002144 | 0.002038 | 0.001960 |
| variant_uses_double_storage.test | COMPILE | 0.179905 | 0.354147 | 0.635935 | — | — | — |
| variant_derived_construct2.test | RUN | 0.240139 | 0.577549 | 0.908890 | 0.002056 | 0.002053 | 0.001971 |
| variant_visit_cx.test | COMPILE | 0.156063 | 0.347669 | 0.547358 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.160533 | 0.331348 | 0.462407 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.161106 | 0.333783 | 0.530213 | — | — | — |
| variant_index_type_126.test | RUN | 1.448505 | 3.256795 | 7.457193 | 0.001769 | 0.002028 | 0.002038 |
| variant_index_type_127.test | RUN | 1.439039 | 3.300270 | 7.589552 | 0.002082 | 0.001852 | 0.001886 |
| variant_index_type_128.test | RUN | 1.466195 | 3.420514 | 7.680605 | 0.001890 | 0.002040 | 0.001927 |
| variant_index_type_129.test | RUN | 1.474708 | 3.354643 | 7.695611 | 0.002062 | 0.002170 | 0.001906 |
| variant_index_type_254.test | RUN | 4.945829 | 11.825472 | 22.052076 | 0.002006 | 0.002036 | 0.002038 |
| variant_index_type_255.test | RUN | 4.810204 | 11.821063 | 22.135013 | 0.001815 | 0.001730 | 0.002058 |
| variant_index_type_256.test | RUN | 4.850192 | 11.979600 | 22.165211 | 0.001793 | 0.001769 | 0.002040 |
| variant_index_type_257.test | RUN | 4.910690 | 11.910484 | 22.582788 | 0.001826 | 0.001910 | 0.001695 |
| variant_default_construct_cx_2.test | COMPILE | 0.164475 | 0.319492 | 0.499565 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.163720 | 0.326477 | 0.573581 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.159286 | 0.324022 | 0.512075 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.158595 | 0.337469 | 0.532865 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.156974 | 0.338148 | 0.457716 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.135308 | 0.334623 | 0.531875 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.143988 | 0.229719 | 0.467851 | — | — | — |
| variant_issue_55.test | RUN | 0.187878 | 0.513989 | 0.688410 | 0.001431 | 0.001333 | 0.001326 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.990×, 0.989× | 1.006× |
| clang | 0.996× | 0.997×, 0.995× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001411s | 0.001451s | 0.001418s | byte equality observed |
| quick.test | 10 | 0.001401s | 0.000654s | 0.001444s | byte equality observed |
| variant_alternative.test | 10 | 0.001416s | 0.001434s | 0.001410s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001430s | 0.001416s | 0.001421s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001473s | 0.001457s | 0.001481s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001448s | 0.001416s | 0.001433s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001455s | 0.001468s | 0.001463s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001430s | 0.001453s | 0.001421s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001454s | 0.001469s | 0.001494s | byte equality observed |
| variant_default_construct.test | 10 | 0.001423s | 0.001421s | 0.001429s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001409s | 0.001406s | 0.001405s | byte equality observed |
| variant_destroy.test | 10 | 0.001442s | 0.001437s | 0.001418s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001419s | 0.001439s | 0.001405s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001428s | 0.001453s | 0.001446s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001435s | 0.001414s | 0.001422s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001532s | 0.001527s | 0.001491s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001444s | 0.001413s | 0.001427s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001518s | 0.001510s | 0.001474s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001430s | 0.001412s | 0.001399s | byte equality observed |
| variant_hash.test | 10 | 0.001448s | 0.001451s | 0.001413s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001437s | 0.001442s | 0.001421s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001440s | 0.001457s | 0.001415s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001431s | 0.001479s | 0.001411s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001439s | 0.001402s | 0.001438s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001430s | 0.001423s | 0.001418s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001445s | 0.001462s | 0.001437s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001418s | 0.001441s | 0.001448s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001416s | 0.001388s | 0.001401s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001424s | 0.001412s | 0.001465s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001399s | 0.001429s | 0.001437s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001429s | 0.001419s | 0.001448s | byte equality observed |
| variant_issue_55.test | 10 | 0.001405s | 0.001435s | 0.001443s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001495s | 0.001508s | 0.001477s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001486s | 0.001485s | 0.001463s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001435s | 0.001454s | 0.001434s | byte equality observed |
| variant_many_types.test | 10 | 0.001454s | 0.001449s | 0.001465s | byte equality observed |
| variant_move_assign.test | 10 | 0.001457s | 0.001448s | 0.001451s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001475s | 0.001430s | 0.001469s | byte equality observed |
| variant_move_construct.test | 10 | 0.001432s | 0.001440s | 0.001415s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001440s | 0.001450s | 0.001476s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001454s | 0.001462s | 0.001448s | byte equality observed |
| variant_size.test | 10 | 0.001427s | 0.001420s | 0.001437s | byte equality observed |
| variant_special.test | 10 | 0.001533s | 0.001487s | 0.001500s | byte equality observed |
| variant_subset.test | 10 | 0.001464s | 0.001444s | 0.001450s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001439s | 0.001418s | 0.001462s | byte equality observed |
| variant_swap.test | 10 | 0.001458s | 0.001415s | 0.001436s | byte equality observed |
| variant_trivial.test | 10 | 0.001490s | 0.001448s | 0.001438s | byte equality observed |
| variant_value_assign.test | 10 | 0.001449s | 0.001463s | 0.001451s | byte equality observed |
| variant_value_construct.test | 10 | 0.001417s | 0.001426s | 0.001414s | byte equality observed |
| variant_valueless.test | 10 | 0.001496s | 0.001524s | 0.001466s | byte equality observed |
| variant_visit.test | 10 | 0.001447s | 0.001441s | 0.001423s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001403s | 0.001432s | 0.001406s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001444s | 0.001382s | 0.001408s | byte equality observed |
| variant_visit_r.test | 10 | 0.001404s | 0.001411s | 0.001431s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
