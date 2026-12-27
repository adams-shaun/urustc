# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.166535 | 0.346449 | 0.598353 | 0.002036 | 0.000893 | 0.002092 |
| variant_size.test | RUN | 0.301526 | 0.869094 | 1.058167 | 0.002120 | 0.002070 | 0.002012 |
| variant_alternative.test | RUN | 0.374769 | 2.668269 | 1.769242 | 0.002092 | 0.002010 | 0.002082 |
| variant_holds_alternative.test | RUN | 0.274009 | 0.675316 | 1.095908 | 0.002019 | 0.002046 | 0.002104 |
| variant_holds_alternative_cx.test | COMPILE | 0.183297 | 0.387063 | 0.636644 | — | — | — |
| variant_get_by_index.test | RUN | 0.413678 | 2.901359 | 2.145262 | 0.002113 | 0.002150 | 0.002105 |
| variant_get_by_index_cx.test | COMPILE | 0.187945 | 0.397968 | 0.625628 | — | — | — |
| variant_get_by_type.test | RUN | 0.462859 | 3.087511 | 2.340954 | 0.002260 | 0.002051 | 0.002122 |
| variant_get_by_type_cx.test | COMPILE | 0.162725 | 0.361463 | 0.555848 | — | — | — |
| variant_default_construct.test | RUN | 0.400307 | 2.265847 | 1.857568 | 0.001739 | 0.002108 | 0.002118 |
| variant_default_construct_cx.test | COMPILE | 0.189058 | 0.374626 | 0.651318 | — | — | — |
| variant_copy_construct.test | RUN | 0.627274 | 3.788155 | 3.335587 | 0.001976 | 0.001964 | 0.002076 |
| variant_copy_construct_cx.test | COMPILE | 0.200169 | 0.435931 | 0.721894 | — | — | — |
| variant_move_construct.test | RUN | 0.581108 | 3.312525 | 3.085243 | 0.001920 | 0.002050 | 0.001870 |
| variant_move_construct_cx.test | COMPILE | 0.156765 | 0.366000 | 0.560568 | — | — | — |
| variant_value_construct.test | RUN | 0.342784 | 0.849416 | 1.369089 | 0.001680 | 0.001990 | 0.002050 |
| variant_value_construct_cx.test | COMPILE | 0.194937 | 0.393512 | 0.666172 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.328800 | 0.861520 | 1.339453 | 0.001914 | 0.001577 | 0.002072 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.180758 | 0.404217 | 0.644041 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.335303 | 0.857441 | 1.328866 | 0.002132 | 0.001908 | 0.002031 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.184289 | 0.393678 | 0.664284 | — | — | — |
| variant_copy_assign.test | RUN | 0.425025 | 2.637004 | 2.029493 | 0.001944 | 0.002070 | 0.002034 |
| variant_copy_assign_cx.test | COMPILE | 0.162274 | 0.350395 | 0.560838 | — | — | — |
| variant_move_assign.test | RUN | 0.431758 | 2.664817 | 2.036804 | 0.001746 | 0.001984 | 0.001918 |
| variant_move_assign_cx.test | COMPILE | 0.168842 | 0.350993 | 0.552962 | — | — | — |
| variant_value_assign.test | RUN | 0.339080 | 0.967569 | 1.507463 | 0.001982 | 0.002054 | 0.001779 |
| variant_value_assign_cx.test | COMPILE | 0.159567 | 0.347794 | 0.495543 | — | — | — |
| variant_emplace_index.test | RUN | 0.369120 | 1.112313 | 1.665514 | 0.001892 | 0.002236 | 0.002153 |
| variant_emplace_index_cx.test | COMPILE | 0.165570 | 0.336621 | 0.567910 | — | — | — |
| variant_emplace_type.test | RUN | 0.352720 | 0.973073 | 1.462096 | 0.002072 | 0.002146 | 0.001867 |
| variant_emplace_type_cx.test | COMPILE | 0.166163 | 0.358449 | 0.561914 | — | — | — |
| variant_swap.test | RUN | 0.366251 | 1.186061 | 1.529342 | 0.001872 | 0.002104 | 0.002066 |
| variant_eq_ne.test | RUN | 0.299760 | 0.719632 | 1.201899 | 0.001714 | 0.002094 | 0.001931 |
| variant_eq_ne_cx.test | COMPILE | 0.155557 | 0.362059 | 0.565666 | — | — | — |
| variant_lt_gt.test | RUN | 0.328319 | 0.819409 | 1.218222 | 0.002083 | 0.002100 | 0.001854 |
| variant_lt_gt_cx.test | COMPILE | 0.165722 | 0.334215 | 0.488957 | — | — | — |
| variant_destroy.test | RUN | 0.307994 | 0.809728 | 1.217754 | 0.001868 | 0.002172 | 0.002070 |
| variant_visit.test | RUN | 1.840406 | 6.117953 | 18.130813 | 0.001848 | 0.002030 | 0.002027 |
| variant_convert_construct.test | RUN | 0.388121 | 1.075436 | 1.703652 | 0.002578 | 0.002070 | 0.002054 |
| variant_subset.test | RUN | 0.403465 | 1.125892 | 1.761100 | 0.001942 | 0.002109 | 0.002062 |
| variant_valueless.test | RUN | 0.301210 | 0.781119 | 1.229260 | 0.002003 | 0.002110 | 0.002184 |
| variant_copy_construct_throw.test | RUN | 0.253815 | 0.544887 | 0.809722 | 0.001924 | 0.001888 | 0.002039 |
| variant_move_construct_throw.test | RUN | 0.225478 | 0.554436 | 0.834781 | 0.001934 | 0.001928 | 0.002148 |
| variant_convert_construct_throw.test | RUN | 0.240907 | 0.575400 | 0.939425 | 0.001911 | 0.002066 | 0.002060 |
| variant_copy_assign_throw.test | RUN | 0.221196 | 0.543262 | 0.816393 | 0.001774 | 0.002132 | 0.002123 |
| variant_move_assign_throw.test | RUN | 0.238252 | 0.531534 | 0.855253 | 0.002109 | 0.002083 | 0.002087 |
| variant_get_by_index_nx.test | RUN | 0.490859 | 2.502143 | 2.111199 | 0.002061 | 0.001818 | 0.001994 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.194263 | 0.407850 | 0.637903 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.497250 | 2.729635 | 2.241234 | 0.002074 | 0.001950 | 0.002106 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.164576 | 0.344301 | 0.552928 | — | — | — |
| variant_subset_nx.test | RUN | 0.410878 | 1.093923 | 1.820831 | 0.001844 | 0.002174 | 0.002040 |
| variant_hash.test | RUN | 0.398191 | 1.292633 | 1.663525 | 0.002038 | 0.002185 | 0.001995 |
| variant_trivial.test | RUN | 2.486646 | 6.831866 | 12.325689 | 0.002114 | 0.002098 | 0.001974 |
| variant_special.test | RUN | 2.438329 | 7.589381 | 12.150816 | 0.002042 | 0.002058 | 0.002158 |
| variant_visit_derived.test | RUN | 0.266096 | 0.687531 | 1.213799 | 0.002087 | 0.002120 | 0.002071 |
| variant_many_types.test | RUN | 2.135156 | 9.831935 | 16.464715 | 0.001948 | 0.002150 | 0.001790 |
| variant_visit_r.test | RUN | 0.951622 | 3.039892 | 6.141769 | 0.001824 | 0.002224 | 0.001622 |
| variant_derived_construct.test | COMPILE | 0.170097 | 0.370736 | 0.569979 | — | — | — |
| variant_visit_by_index.test | RUN | 0.360970 | 0.847705 | 1.632248 | 0.001592 | 0.001988 | 0.002029 |
| variant_ostream_insert.test | RUN | 0.255218 | 0.719138 | 1.002635 | 0.002192 | 0.002081 | 0.001864 |
| is_output_streamable.test | RUN | 0.318890 | 1.431453 | 1.388183 | 0.001816 | 0.001858 | 0.002093 |
| variant_json_value_from.test | RUN | 0.506429 | 1.291161 | 1.966183 | 0.001983 | 0.002006 | 0.002104 |
| variant_json_value_to.test | RUN | 0.618239 | 1.614256 | 2.505367 | 0.002089 | 0.002087 | 0.001917 |
| variant_uses_double_storage.test | COMPILE | 0.181304 | 0.387141 | 0.638965 | — | — | — |
| variant_derived_construct2.test | RUN | 0.248082 | 0.599475 | 0.929259 | 0.001788 | 0.002130 | 0.001850 |
| variant_visit_cx.test | COMPILE | 0.154780 | 0.351811 | 0.543272 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.166307 | 0.361543 | 0.562949 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.149771 | 0.357410 | 0.473844 | — | — | — |
| variant_index_type_126.test | RUN | 1.416283 | 3.324433 | 7.676402 | 0.001778 | 0.002085 | 0.001937 |
| variant_index_type_127.test | RUN | 1.435951 | 3.353701 | 7.877873 | 0.001798 | 0.002080 | 0.001698 |
| variant_index_type_128.test | RUN | 1.490893 | 3.400867 | 7.773460 | 0.001902 | 0.002168 | 0.001832 |
| variant_index_type_129.test | RUN | 1.480024 | 3.401177 | 7.948836 | 0.002200 | 0.002108 | 0.002134 |
| variant_index_type_254.test | RUN | 4.826284 | 11.866239 | 22.567439 | 0.001964 | 0.001809 | 0.001822 |
| variant_index_type_255.test | RUN | 4.942995 | 11.734334 | 22.715935 | 0.001832 | 0.002050 | 0.002078 |
| variant_index_type_256.test | RUN | 4.980826 | 12.176432 | 23.118970 | 0.001667 | 0.002057 | 0.002024 |
| variant_index_type_257.test | RUN | 4.989520 | 12.263780 | 22.979735 | 0.001796 | 0.002082 | 0.002037 |
| variant_default_construct_cx_2.test | COMPILE | 0.148297 | 0.334876 | 0.576961 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.148030 | 0.346739 | 0.484875 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.163366 | 0.334998 | 0.488824 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.163569 | 0.352144 | 0.515495 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.163158 | 0.346244 | 0.521294 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.143502 | 0.300418 | 0.541395 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.141564 | 0.322914 | 0.548093 | — | — | — |
| variant_issue_55.test | RUN | 0.184694 | 0.549099 | 0.713934 | 0.001485 | 0.001526 | 0.001310 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.996×, 0.987× | 0.993× |
| clang | 0.997× | 0.999×, 0.995× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001437s | 0.001477s | 0.001446s | byte equality observed |
| quick.test | 10 | 0.001390s | 0.000656s | 0.001427s | byte equality observed |
| variant_alternative.test | 10 | 0.001453s | 0.001451s | 0.001464s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001453s | 0.001448s | 0.001459s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001474s | 0.001483s | 0.001428s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001453s | 0.001429s | 0.001437s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001487s | 0.001480s | 0.001476s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001441s | 0.001483s | 0.001436s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001469s | 0.001472s | 0.001482s | byte equality observed |
| variant_default_construct.test | 10 | 0.001441s | 0.001468s | 0.001465s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001458s | 0.001442s | 0.001470s | byte equality observed |
| variant_destroy.test | 10 | 0.001463s | 0.001483s | 0.001452s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001447s | 0.001451s | 0.001439s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001438s | 0.001463s | 0.001472s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001447s | 0.001418s | 0.001430s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001502s | 0.001574s | 0.001561s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001437s | 0.001455s | 0.001473s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001540s | 0.001515s | 0.001548s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001450s | 0.001429s | 0.001485s | byte equality observed |
| variant_hash.test | 10 | 0.001481s | 0.001447s | 0.001461s | byte equality observed |
| variant_holds_alternative.test | 8 | 0.001459s | 0.001464s | 0.001418s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001457s | 0.001471s | 0.001450s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001451s | 0.001458s | 0.001424s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001459s | 0.001451s | 0.001425s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001473s | 0.001443s | 0.001438s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001444s | 0.001453s | 0.001454s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001450s | 0.001488s | 0.001431s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001457s | 0.001427s | 0.001440s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001463s | 0.001458s | 0.001415s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001466s | 0.001469s | 0.001465s | byte equality observed |
| variant_index_type_257.test | 9 | 0.001454s | 0.001436s | 0.001448s | byte equality observed |
| variant_issue_55.test | 10 | 0.001444s | 0.001456s | 0.001460s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001501s | 0.001494s | 0.001480s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001485s | 0.001510s | 0.001489s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001446s | 0.001472s | 0.001441s | byte equality observed |
| variant_many_types.test | 10 | 0.001489s | 0.001481s | 0.001467s | byte equality observed |
| variant_move_assign.test | 10 | 0.001436s | 0.001455s | 0.001471s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001498s | 0.001492s | 0.001485s | byte equality observed |
| variant_move_construct.test | 10 | 0.001414s | 0.001443s | 0.001489s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001505s | 0.001484s | 0.001473s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001491s | 0.001494s | 0.001496s | byte equality observed |
| variant_size.test | 10 | 0.001437s | 0.001445s | 0.001463s | byte equality observed |
| variant_special.test | 10 | 0.001543s | 0.001486s | 0.001514s | byte equality observed |
| variant_subset.test | 10 | 0.001463s | 0.001451s | 0.001523s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001455s | 0.001436s | 0.001449s | byte equality observed |
| variant_swap.test | 10 | 0.001476s | 0.001459s | 0.001420s | byte equality observed |
| variant_trivial.test | 10 | 0.001471s | 0.001491s | 0.001501s | byte equality observed |
| variant_value_assign.test | 10 | 0.001460s | 0.001449s | 0.001453s | byte equality observed |
| variant_value_construct.test | 10 | 0.001465s | 0.001447s | 0.001432s | byte equality observed |
| variant_valueless.test | 10 | 0.001495s | 0.001497s | 0.001494s | byte equality observed |
| variant_visit.test | 10 | 0.001493s | 0.001466s | 0.001461s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001444s | 0.001471s | 0.001462s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001438s | 0.001417s | 0.001392s | byte equality observed |
| variant_visit_r.test | 10 | 0.001454s | 0.001411s | 0.001447s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
