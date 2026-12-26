# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.165075 | 0.348449 | 0.596865 | 0.002005 | 0.000960 | 0.001883 |
| variant_size.test | RUN | 0.298712 | 0.885187 | 1.077437 | 0.001998 | 0.002079 | 0.002036 |
| variant_alternative.test | RUN | 0.368495 | 2.708022 | 1.802680 | 0.001770 | 0.002242 | 0.002126 |
| variant_holds_alternative.test | RUN | 0.280813 | 0.673404 | 1.064970 | 0.002010 | 0.002074 | 0.002042 |
| variant_holds_alternative_cx.test | COMPILE | 0.181243 | 0.388132 | 0.636533 | — | — | — |
| variant_get_by_index.test | RUN | 0.415811 | 2.892682 | 2.090650 | 0.002030 | 0.002170 | 0.002237 |
| variant_get_by_index_cx.test | COMPILE | 0.192128 | 0.397233 | 0.646863 | — | — | — |
| variant_get_by_type.test | RUN | 0.455091 | 3.086558 | 2.322307 | 0.002094 | 0.002352 | 0.002178 |
| variant_get_by_type_cx.test | COMPILE | 0.157324 | 0.360794 | 0.561891 | — | — | — |
| variant_default_construct.test | RUN | 0.410339 | 2.287361 | 1.922677 | 0.002015 | 0.001966 | 0.002110 |
| variant_default_construct_cx.test | COMPILE | 0.187479 | 0.380527 | 0.643793 | — | — | — |
| variant_copy_construct.test | RUN | 0.641757 | 3.811015 | 3.285460 | 0.002130 | 0.001993 | 0.002139 |
| variant_copy_construct_cx.test | COMPILE | 0.204501 | 0.446944 | 0.761120 | — | — | — |
| variant_move_construct.test | RUN | 0.590863 | 3.339789 | 2.991241 | 0.001922 | 0.001859 | 0.002052 |
| variant_move_construct_cx.test | COMPILE | 0.172978 | 0.361654 | 0.548570 | — | — | — |
| variant_value_construct.test | RUN | 0.333814 | 0.891229 | 1.341153 | 0.001806 | 0.002260 | 0.001840 |
| variant_value_construct_cx.test | COMPILE | 0.189847 | 0.421693 | 0.618039 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.328716 | 0.909175 | 1.392576 | 0.002092 | 0.001911 | 0.002131 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.186401 | 0.419517 | 0.677195 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.335402 | 0.852741 | 1.304951 | 0.002042 | 0.001956 | 0.002085 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.182655 | 0.408870 | 0.675314 | — | — | — |
| variant_copy_assign.test | RUN | 0.428905 | 2.697800 | 2.079871 | 0.002094 | 0.002126 | 0.002147 |
| variant_copy_assign_cx.test | COMPILE | 0.160692 | 0.334785 | 0.556719 | — | — | — |
| variant_move_assign.test | RUN | 0.435470 | 2.695244 | 2.033280 | 0.001617 | 0.001800 | 0.001808 |
| variant_move_assign_cx.test | COMPILE | 0.163538 | 0.341670 | 0.559684 | — | — | — |
| variant_value_assign.test | RUN | 0.347072 | 0.990771 | 1.426174 | 0.002026 | 0.002080 | 0.001882 |
| variant_value_assign_cx.test | COMPILE | 0.161690 | 0.343022 | 0.557687 | — | — | — |
| variant_emplace_index.test | RUN | 0.389642 | 1.123040 | 1.602115 | 0.002016 | 0.002132 | 0.002087 |
| variant_emplace_index_cx.test | COMPILE | 0.158697 | 0.340510 | 0.481419 | — | — | — |
| variant_emplace_type.test | RUN | 0.351997 | 0.984224 | 1.475432 | 0.002103 | 0.002232 | 0.002020 |
| variant_emplace_type_cx.test | COMPILE | 0.161874 | 0.371567 | 0.557743 | — | — | — |
| variant_swap.test | RUN | 0.365931 | 1.202641 | 1.546194 | 0.001842 | 0.002102 | 0.001778 |
| variant_eq_ne.test | RUN | 0.302973 | 0.717014 | 1.135456 | 0.002136 | 0.001856 | 0.002108 |
| variant_eq_ne_cx.test | COMPILE | 0.164308 | 0.351762 | 0.499015 | — | — | — |
| variant_lt_gt.test | RUN | 0.317738 | 0.862526 | 1.203124 | 0.002056 | 0.002036 | 0.002110 |
| variant_lt_gt_cx.test | COMPILE | 0.161433 | 0.340995 | 0.553921 | — | — | — |
| variant_destroy.test | RUN | 0.311786 | 0.814483 | 1.242691 | 0.002053 | 0.002144 | 0.002108 |
| variant_visit.test | RUN | 1.813919 | 6.229748 | 18.367966 | 0.002056 | 0.002177 | 0.002132 |
| variant_convert_construct.test | RUN | 0.414638 | 1.078710 | 1.665249 | 0.002730 | 0.002186 | 0.002027 |
| variant_subset.test | RUN | 0.385511 | 1.180220 | 1.786353 | 0.001912 | 0.001954 | 0.002072 |
| variant_valueless.test | RUN | 0.299963 | 0.751843 | 1.191670 | 0.002141 | 0.002254 | 0.002229 |
| variant_copy_construct_throw.test | RUN | 0.248191 | 0.554168 | 0.838007 | 0.002040 | 0.002194 | 0.002118 |
| variant_move_construct_throw.test | RUN | 0.224016 | 0.560723 | 0.820193 | 0.001946 | 0.002196 | 0.002056 |
| variant_convert_construct_throw.test | RUN | 0.236614 | 0.611699 | 0.930991 | 0.002134 | 0.001994 | 0.002050 |
| variant_copy_assign_throw.test | RUN | 0.229596 | 0.545561 | 0.810410 | 0.001978 | 0.002228 | 0.002090 |
| variant_move_assign_throw.test | RUN | 0.224961 | 0.535165 | 0.895204 | 0.001803 | 0.001921 | 0.002040 |
| variant_get_by_index_nx.test | RUN | 0.473044 | 2.519043 | 2.082457 | 0.002004 | 0.002212 | 0.002081 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.179537 | 0.380511 | 0.641647 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.503090 | 2.822778 | 2.207901 | 0.002138 | 0.001928 | 0.001994 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.161230 | 0.367380 | 0.544961 | — | — | — |
| variant_subset_nx.test | RUN | 0.413208 | 1.141075 | 1.812514 | 0.002032 | 0.002134 | 0.001999 |
| variant_hash.test | RUN | 0.399784 | 1.309095 | 1.624686 | 0.002234 | 0.002169 | 0.002214 |
| variant_trivial.test | RUN | 2.308086 | 6.667084 | 12.259825 | 0.001934 | 0.002228 | 0.002197 |
| variant_special.test | RUN | 2.317144 | 7.294591 | 12.517579 | 0.002244 | 0.002402 | 0.002174 |
| variant_visit_derived.test | RUN | 0.291145 | 0.697678 | 1.238055 | 0.002198 | 0.001906 | 0.002074 |
| variant_many_types.test | RUN | 2.203448 | 9.939239 | 16.944188 | 0.001796 | 0.002108 | 0.002050 |
| variant_visit_r.test | RUN | 1.006798 | 3.137625 | 6.084298 | 0.002158 | 0.002017 | 0.001878 |
| variant_derived_construct.test | COMPILE | 0.157985 | 0.324528 | 0.611073 | — | — | — |
| variant_visit_by_index.test | RUN | 0.351028 | 0.837694 | 1.608532 | 0.001928 | 0.001765 | 0.001973 |
| variant_ostream_insert.test | RUN | 0.243865 | 0.706044 | 1.089009 | 0.001906 | 0.002192 | 0.002012 |
| is_output_streamable.test | RUN | 0.315308 | 1.461958 | 1.445961 | 0.002118 | 0.002100 | 0.002128 |
| variant_json_value_from.test | RUN | 0.504532 | 1.202199 | 1.936776 | 0.001583 | 0.001932 | 0.002078 |
| variant_json_value_to.test | RUN | 0.602495 | 1.590395 | 2.492079 | 0.002130 | 0.002214 | 0.002221 |
| variant_uses_double_storage.test | COMPILE | 0.181758 | 0.407907 | 0.682346 | — | — | — |
| variant_derived_construct2.test | RUN | 0.234726 | 0.595588 | 0.957317 | 0.001914 | 0.002212 | 0.002132 |
| variant_visit_cx.test | COMPILE | 0.152416 | 0.340477 | 0.545388 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.153736 | 0.354391 | 0.513945 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.158212 | 0.357160 | 0.573029 | — | — | — |
| variant_index_type_126.test | RUN | 1.424103 | 3.488361 | 7.829814 | 0.001976 | 0.001724 | 0.001836 |
| variant_index_type_127.test | RUN | 1.425862 | 3.363054 | 7.912278 | 0.001978 | 0.001830 | 0.001940 |
| variant_index_type_128.test | RUN | 1.482355 | 3.481918 | 7.824137 | 0.001928 | 0.002204 | 0.002181 |
| variant_index_type_129.test | RUN | 1.461485 | 3.546640 | 7.911799 | 0.001988 | 0.002044 | 0.002110 |
| variant_index_type_254.test | RUN | 4.749160 | 12.215731 | 22.689372 | 0.001838 | 0.002210 | 0.002106 |
| variant_index_type_255.test | RUN | 4.751444 | 12.052518 | 22.906261 | 0.001742 | 0.002174 | 0.001743 |
| variant_index_type_256.test | RUN | 4.875428 | 12.341819 | 23.051853 | 0.001952 | 0.001859 | 0.001904 |
| variant_index_type_257.test | RUN | 4.904257 | 12.435811 | 23.017839 | 0.001926 | 0.001588 | 0.002058 |
| variant_default_construct_cx_2.test | COMPILE | 0.156428 | 0.389749 | 0.480536 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.151344 | 0.387849 | 0.553592 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.159908 | 0.340428 | 0.507585 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.155717 | 0.339154 | 0.479335 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.160979 | 0.355649 | 0.543227 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.153994 | 0.376542 | 0.546773 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.125538 | 0.328136 | 0.501951 | — | — | — |
| variant_issue_55.test | RUN | 0.193107 | 0.601836 | 0.922833 | 0.001412 | 0.001470 | 0.001560 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 0.991×, 1.033× | 0.998× |
| clang | 0.999× | 0.992×, 1.005× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001413s | 0.001457s | 0.001421s | byte equality observed |
| quick.test | 10 | 0.001431s | 0.000652s | 0.001435s | byte equality observed |
| variant_alternative.test | 10 | 0.001451s | 0.001497s | 0.001455s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001439s | 0.001473s | 0.001457s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001469s | 0.001474s | 0.001488s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001475s | 0.001444s | 0.001423s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001454s | 0.001474s | 0.001496s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001459s | 0.001466s | 0.001454s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001462s | 0.001461s | 0.001511s | byte equality observed |
| variant_default_construct.test | 10 | 0.001456s | 0.001462s | 0.001464s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001433s | 0.001445s | 0.001408s | byte equality observed |
| variant_destroy.test | 10 | 0.001454s | 0.001447s | 0.001467s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001462s | 0.001482s | 0.001465s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001448s | 0.001458s | 0.001484s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001423s | 0.001407s | 0.001434s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001540s | 0.001562s | 0.001551s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001446s | 0.001479s | 0.001485s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001537s | 0.001555s | 0.001551s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001473s | 0.001457s | 0.001468s | byte equality observed |
| variant_hash.test | 10 | 0.001457s | 0.001467s | 0.001452s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001468s | 0.001440s | 0.001452s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001474s | 0.001437s | 0.001439s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001436s | 0.001458s | 0.001459s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001452s | 0.001429s | 0.001460s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001464s | 0.001462s | 0.001441s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001435s | 0.001468s | 0.001451s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001448s | 0.001417s | 0.001473s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001453s | 0.001453s | 0.001425s | byte equality observed |
| variant_index_type_255.test | 8 | 0.001443s | 0.001376s | 0.001454s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001461s | 0.001421s | 0.001450s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001439s | 0.001456s | 0.001477s | byte equality observed |
| variant_issue_55.test | 10 | 0.001430s | 0.001471s | 0.001476s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001523s | 0.001465s | 0.001513s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001527s | 0.001500s | 0.001491s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001446s | 0.001444s | 0.001452s | byte equality observed |
| variant_many_types.test | 10 | 0.001509s | 0.001474s | 0.001482s | byte equality observed |
| variant_move_assign.test | 8 | 0.001482s | 0.001480s | 0.001483s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001485s | 0.001507s | 0.001474s | byte equality observed |
| variant_move_construct.test | 10 | 0.001468s | 0.001456s | 0.001443s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001521s | 0.001532s | 0.001489s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001477s | 0.001490s | 0.001496s | byte equality observed |
| variant_size.test | 10 | 0.001456s | 0.001435s | 0.001448s | byte equality observed |
| variant_special.test | 10 | 0.001531s | 0.001517s | 0.001545s | byte equality observed |
| variant_subset.test | 10 | 0.001487s | 0.001495s | 0.001538s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001464s | 0.001453s | 0.001484s | byte equality observed |
| variant_swap.test | 10 | 0.001488s | 0.001477s | 0.001506s | byte equality observed |
| variant_trivial.test | 10 | 0.001525s | 0.001470s | 0.001521s | byte equality observed |
| variant_value_assign.test | 10 | 0.001460s | 0.001438s | 0.001477s | byte equality observed |
| variant_value_construct.test | 10 | 0.001487s | 0.001457s | 0.001462s | byte equality observed |
| variant_valueless.test | 10 | 0.001501s | 0.001516s | 0.001526s | byte equality observed |
| variant_visit.test | 10 | 0.001476s | 0.001473s | 0.001487s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001448s | 0.001435s | 0.001490s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001447s | 0.001473s | 0.001489s | byte equality observed |
| variant_visit_r.test | 10 | 0.001457s | 0.001405s | 0.001486s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
