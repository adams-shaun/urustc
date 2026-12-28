# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.756511 | 4.251809 | 3.726073 | 0.002094 | 0.001986 | 0.002048 |
| basic_parser.test | RUN | 5.312038 | 107.542819 | 64.160173 | 0.341967 | 0.181342 | 0.604401 |
| conversion.test | RUN | 0.512646 | 1.539833 | 1.813397 | 0.001235 | 0.001287 | 0.001236 |
| doc_background.test | RUN | 0.516010 | 1.566639 | 1.782858 | 0.001316 | 0.001368 | 0.001336 |
| doc_forward_conversion.test | RUN | 0.560208 | 1.821847 | 2.040387 | 0.001355 | 0.001225 | 0.001352 |
| doc_parsing.test | RUN | 0.544432 | 1.720114 | 1.894072 | 0.001303 | 0.001360 | 0.001291 |
| doc_quick_look.test | RUN | 0.736814 | 2.025463 | 2.558963 | 0.001316 | 0.001309 | 0.001325 |
| doc_serializing.test | RUN | 0.480048 | 1.494813 | 1.714805 | 0.001263 | 0.001141 | 0.001269 |
| doc_storage_ptr.test | RUN | 0.490911 | 1.566091 | 1.748541 | 0.001433 | 0.001259 | 0.001280 |
| doc_uses_allocator.test | RUN | 0.499831 | 1.521074 | 1.751714 | 0.001009 | 0.001359 | 0.001391 |
| doc_using_numbers.test | RUN | 0.550861 | 1.582394 | 1.921696 | 0.001433 | 0.001273 | 0.001377 |
| double.test | RUN | 0.590317 | 2.775664 | 2.219445 | 1.265983 | 1.152269 | 1.306047 |
| error.test | RUN | 0.425348 | 1.514965 | 1.313223 | 0.001200 | 0.001427 | 0.001249 |
| fwd.test | RUN | 0.457349 | 1.553052 | 1.734613 | 0.001478 | 0.001346 | 0.001420 |
| json.test | RUN | 0.504165 | 1.789898 | 1.994734 | 0.001179 | 0.001415 | 0.001246 |
| kind.test | RUN | 0.366284 | 1.372457 | 1.441528 | 0.001344 | 0.001284 | 0.001415 |
| memory_resource.test | RUN | 0.539101 | 1.834188 | 1.922319 | 0.001352 | 0.001272 | 0.001314 |
| monotonic_resource.test | RUN | 0.499960 | 1.701812 | 1.780355 | 0.001814 | 0.001700 | 0.002008 |
| natvis.test | RUN | 0.463106 | 1.659545 | 1.771352 | 0.001257 | 0.001265 | 0.001522 |
| null_resource.test | RUN | 0.408589 | 1.387332 | 1.473308 | 0.001385 | 0.001239 | 0.001449 |
| object.test | RUN | 0.894602 | 5.072706 | 4.263939 | 0.005201 | 0.004360 | 0.005133 |
| parse.test | RUN | 0.552356 | 2.496616 | 2.166560 | 0.001617 | 0.001781 | 0.001911 |
| parser.test | RUN | 0.523147 | 2.131739 | 1.985667 | 0.001522 | 0.001352 | 0.001538 |
| pilfer.test | RUN | 0.275902 | 0.967519 | 0.971606 | 0.001335 | 0.001320 | 0.001353 |
| pointer.test | RUN | 0.622815 | 2.913943 | 2.547778 | 0.001598 | 0.001487 | 0.001633 |
| result_for.test | RUN | 0.505891 | 1.716027 | 1.867667 | 0.001249 | 0.001218 | 0.001384 |
| serialize.test | RUN | 0.510303 | 1.765568 | 1.806464 | 0.001366 | 0.001326 | 0.001483 |
| serializer.test | RUN | 0.872831 | 5.212737 | 4.228658 | 0.002134 | 0.002281 | 0.002276 |
| snippets.test | RUN | 1.415609 | 7.642214 | 6.417803 | 0.001618 | 0.001575 | 0.001557 |
| static_resource.test | RUN | 0.489564 | 1.591010 | 1.685603 | 0.001339 | 0.001406 | 0.001424 |
| storage_ptr.test | RUN | 0.515765 | 1.744286 | 1.875479 | 0.001289 | 0.001407 | 0.001389 |
| stream_parser.test | RUN | 0.654323 | 3.277078 | 2.714237 | 0.079802 | 0.070952 | 0.068217 |
| string.test | RUN | 1.270983 | 8.259272 | 6.533139 | 0.002142 | 0.002094 | 0.002425 |
| string_view.test | RUN | 0.299480 | 1.035448 | 1.081560 | 0.001333 | 0.001321 | 0.001304 |
| value.test | RUN | 1.121892 | 8.295844 | 5.724257 | 0.002725 | 0.002577 | 0.003412 |
| value_from.test | RUN | 1.089321 | 5.443854 | 4.849924 | 0.001420 | 0.001664 | 0.001510 |
| value_stack.test | RUN | 0.482030 | 1.554893 | 1.686310 | 0.001378 | 0.001484 | 0.001333 |
| value_to.test | RUN | 2.524164 | 17.663982 | 12.859563 | 0.002340 | 0.002868 | 0.002617 |
| value_ref.test | RUN | 0.569926 | 2.294163 | 2.159189 | 0.001300 | 0.001656 | 0.001221 |
| utf8.test | RUN | 0.411124 | 1.478217 | 1.422989 | 0.001256 | 0.001302 | 0.001330 |
| visit.test | RUN | 0.572677 | 2.354330 | 2.034645 | 0.001373 | 0.001462 | 0.001267 |
| d2s_intrinsics_test.test | RUN | 0.407779 | 1.376841 | 1.395894 | 0.001381 | 0.001300 | 0.001426 |
| d2s_table_test.test | RUN | 0.422509 | 1.517367 | 1.476929 | 0.001243 | 0.001346 | 0.001388 |
| d2s_test.test | RUN | 0.451570 | 1.848008 | 1.736955 | 0.001322 | 0.001361 | 0.001454 |
| parse_into.test | RUN | 17.731950 | 138.035046 | 84.055981 | 0.002578 | 0.002500 | 0.002330 |
| limits.test | RUN | 1.869375 | 11.886297 | 7.989302 | 0.001426 | 0.001686 | 0.001614 |
| header_only.test | RUN | 1.261894 | 9.095886 | 6.190000 | 0.001331 | 0.001192 | 0.001304 |
| no_exceptions.test | RUN | 1.787297 | 10.250366 | 7.392486 | 0.001377 | 0.001494 | 0.001434 |
| intrusive_macros.test | RUN | 1.490810 | 9.889310 | 6.982734 | 0.001458 | 0.001421 | 0.001345 |
| _gdb-printers.test | RUN | 0.231091 | 0.666021 | 0.805391 | 0.155151 | 0.245249 | 0.172224 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.918× | 0.915×, 0.921× | 1.009× |
| clang | 1.174× | 1.168×, 1.180× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.001364s | 0.001205s | 0.001333s | byte equality observed |
| basic_parser.test | 1 | 0.240507s | 0.189213s | 0.432700s | native test oracle; output varies |
| conversion.test | 10 | 0.000742s | 0.000730s | 0.000753s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000731s | 0.000721s | 0.000742s | byte equality observed |
| d2s_table_test.test | 10 | 0.000752s | 0.000740s | 0.000764s | byte equality observed |
| d2s_test.test | 10 | 0.000790s | 0.000779s | 0.000789s | byte equality observed |
| doc_background.test | 10 | 0.000753s | 0.000729s | 0.000744s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000778s | 0.000755s | 0.000759s | byte equality observed |
| doc_parsing.test | 10 | 0.000763s | 0.000773s | 0.000769s | byte equality observed |
| doc_quick_look.test | 10 | 0.000756s | 0.000744s | 0.000754s | byte equality observed |
| doc_serializing.test | 10 | 0.000757s | 0.000728s | 0.000740s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000747s | 0.000744s | 0.000751s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000763s | 0.000738s | 0.000728s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000766s | 0.000739s | 0.000737s | byte equality observed |
| double.test | 1 | 0.850588s | 0.813018s | 0.864969s | native test oracle; output varies |
| error.test | 10 | 0.000845s | 0.000828s | 0.000839s | byte equality observed |
| fwd.test | 10 | 0.000746s | 0.000760s | 0.000761s | byte equality observed |
| header_only.test | 10 | 0.000749s | 0.000746s | 0.000729s | byte equality observed |
| intrusive_macros.test | 10 | 0.000773s | 0.000774s | 0.000752s | byte equality observed |
| json.test | 10 | 0.000765s | 0.000773s | 0.000752s | byte equality observed |
| kind.test | 10 | 0.000782s | 0.000783s | 0.000771s | byte equality observed |
| limits.test | 10 | 0.000920s | 0.000903s | 0.000912s | byte equality observed |
| memory_resource.test | 10 | 0.000773s | 0.000758s | 0.000767s | byte equality observed |
| monotonic_resource.test | 10 | 0.001132s | 0.001134s | 0.001131s | byte equality observed |
| natvis.test | 10 | 0.000772s | 0.000770s | 0.000778s | byte equality observed |
| no_exceptions.test | 10 | 0.000774s | 0.000762s | 0.000771s | byte equality observed |
| null_resource.test | 10 | 0.000792s | 0.000784s | 0.000791s | byte equality observed |
| object.test | 6 | 0.003314s | 0.002855s | 0.003292s | native test oracle; output varies |
| parse.test | 10 | 0.001095s | 0.001102s | 0.001078s | byte equality observed |
| parse_into.test | 9 | 0.001862s | 0.001758s | 0.001719s | native test oracle; output varies |
| parser.test | 10 | 0.000857s | 0.000862s | 0.000857s | byte equality observed |
| pilfer.test | 10 | 0.000747s | 0.000757s | 0.000748s | byte equality observed |
| pointer.test | 10 | 0.000903s | 0.000903s | 0.000906s | byte equality observed |
| result_for.test | 10 | 0.000755s | 0.000756s | 0.000732s | byte equality observed |
| serialize.test | 10 | 0.000789s | 0.000804s | 0.000770s | byte equality observed |
| serializer.test | 10 | 0.001350s | 0.001362s | 0.001341s | byte equality observed |
| snippets.test | 10 | 0.000905s | 0.000891s | 0.000903s | byte equality observed |
| static_resource.test | 10 | 0.000807s | 0.000813s | 0.000803s | byte equality observed |
| storage_ptr.test | 10 | 0.000788s | 0.000791s | 0.000795s | byte equality observed |
| stream_parser.test | 1 | 0.044633s | 0.040493s | 0.042964s | native test oracle; output varies |
| string.test | 10 | 0.001344s | 0.001161s | 0.001320s | byte equality observed |
| string_view.test | 10 | 0.000752s | 0.000746s | 0.000742s | byte equality observed |
| utf8.test | 10 | 0.000754s | 0.000751s | 0.000735s | byte equality observed |
| value.test | 10 | 0.001689s | 0.001601s | 0.001961s | native test oracle; output varies |
| value_from.test | 10 | 0.000894s | 0.000890s | 0.000881s | byte equality observed |
| value_ref.test | 10 | 0.000801s | 0.000808s | 0.000790s | byte equality observed |
| value_stack.test | 10 | 0.000782s | 0.000798s | 0.000780s | byte equality observed |
| value_to.test | 10 | 0.001408s | 0.001437s | 0.001415s | byte equality observed |
| visit.test | 10 | 0.000784s | 0.000776s | 0.000768s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
