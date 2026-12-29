# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.797084 | 4.397711 | 3.596063 | 0.002170 | 0.001793 | 0.002033 |
| basic_parser.test | RUN | 5.479528 | 108.128892 | 62.271944 | 0.345738 | 0.173378 | 0.580927 |
| conversion.test | RUN | 0.523248 | 1.555691 | 1.798668 | 0.001434 | 0.001204 | 0.001058 |
| doc_background.test | RUN | 0.527290 | 1.544185 | 1.770098 | 0.001240 | 0.001240 | 0.001104 |
| doc_forward_conversion.test | RUN | 0.566237 | 1.830351 | 1.987259 | 0.001414 | 0.001419 | 0.001119 |
| doc_parsing.test | RUN | 0.570509 | 1.696346 | 1.814835 | 0.001412 | 0.001299 | 0.001182 |
| doc_quick_look.test | RUN | 0.735822 | 2.095415 | 2.446983 | 0.001426 | 0.001244 | 0.001148 |
| doc_serializing.test | RUN | 0.511507 | 1.525323 | 1.683323 | 0.001450 | 0.001116 | 0.001242 |
| doc_storage_ptr.test | RUN | 0.501325 | 1.581857 | 1.707114 | 0.001388 | 0.001440 | 0.001323 |
| doc_uses_allocator.test | RUN | 0.521167 | 1.555851 | 1.683213 | 0.001486 | 0.001262 | 0.001193 |
| doc_using_numbers.test | RUN | 0.575225 | 1.615836 | 1.840472 | 0.001297 | 0.001317 | 0.001299 |
| double.test | RUN | 0.617424 | 2.712180 | 2.163216 | 1.222539 | 1.166982 | 1.254760 |
| error.test | RUN | 0.432185 | 1.551147 | 1.415871 | 0.001463 | 0.001250 | 0.001241 |
| fwd.test | RUN | 0.472062 | 1.487353 | 1.632197 | 0.001316 | 0.001215 | 0.001087 |
| json.test | RUN | 0.512280 | 1.760303 | 1.976648 | 0.001180 | 0.001515 | 0.001285 |
| kind.test | RUN | 0.395338 | 1.379004 | 1.367054 | 0.001543 | 0.001246 | 0.001229 |
| memory_resource.test | RUN | 0.587520 | 1.835415 | 1.856001 | 0.001453 | 0.001353 | 0.001319 |
| monotonic_resource.test | RUN | 0.522851 | 1.701575 | 1.778804 | 0.001939 | 0.001911 | 0.001916 |
| natvis.test | RUN | 0.539513 | 1.672429 | 1.821446 | 0.001496 | 0.001363 | 0.001326 |
| null_resource.test | RUN | 0.432654 | 1.409974 | 1.499294 | 0.001495 | 0.001500 | 0.001537 |
| object.test | RUN | 0.935672 | 5.001050 | 4.374978 | 0.005535 | 0.004223 | 0.005350 |
| parse.test | RUN | 0.579948 | 2.500584 | 2.205702 | 0.002089 | 0.001834 | 0.002063 |
| parser.test | RUN | 0.544455 | 2.152184 | 2.061790 | 0.001678 | 0.001547 | 0.001766 |
| pilfer.test | RUN | 0.296345 | 0.962977 | 1.011812 | 0.001325 | 0.001341 | 0.001126 |
| pointer.test | RUN | 0.663857 | 2.896191 | 2.524255 | 0.001708 | 0.001672 | 0.001362 |
| result_for.test | RUN | 0.524276 | 1.738446 | 1.815473 | 0.001175 | 0.001498 | 0.001246 |
| serialize.test | RUN | 0.529684 | 1.769302 | 1.769849 | 0.001496 | 0.001459 | 0.001337 |
| serializer.test | RUN | 0.886442 | 5.215244 | 4.153588 | 0.002376 | 0.002282 | 0.002154 |
| snippets.test | RUN | 1.447257 | 7.601990 | 6.282126 | 0.001735 | 0.001714 | 0.001552 |
| static_resource.test | RUN | 0.504225 | 1.604571 | 1.672004 | 0.001343 | 0.001585 | 0.001355 |
| storage_ptr.test | RUN | 0.526901 | 1.762861 | 1.853719 | 0.001335 | 0.001654 | 0.001559 |
| stream_parser.test | RUN | 0.681343 | 3.294252 | 2.632527 | 0.076847 | 0.068160 | 0.063309 |
| string.test | RUN | 1.300350 | 8.468375 | 6.388368 | 0.002270 | 0.001987 | 0.002326 |
| string_view.test | RUN | 0.308935 | 1.087519 | 1.066254 | 0.001190 | 0.001317 | 0.001226 |
| value.test | RUN | 1.140234 | 8.991539 | 5.615240 | 0.003203 | 0.002500 | 0.003219 |
| value_from.test | RUN | 1.109118 | 5.312237 | 4.780285 | 0.001492 | 0.001731 | 0.001407 |
| value_stack.test | RUN | 0.513008 | 1.599229 | 1.667056 | 0.001521 | 0.001791 | 0.001468 |
| value_to.test | RUN | 2.637402 | 16.649684 | 12.488784 | 0.002857 | 0.002500 | 0.002172 |
| value_ref.test | RUN | 0.573665 | 2.252774 | 2.142033 | 0.001373 | 0.001489 | 0.001469 |
| utf8.test | RUN | 0.435086 | 1.499458 | 1.440789 | 0.001332 | 0.001877 | 0.001315 |
| visit.test | RUN | 0.597418 | 2.499026 | 1.999393 | 0.001446 | 0.001486 | 0.001290 |
| d2s_intrinsics_test.test | RUN | 0.421373 | 1.317032 | 1.395504 | 0.001397 | 0.001361 | 0.001270 |
| d2s_table_test.test | RUN | 0.440362 | 1.552755 | 1.436875 | 0.001574 | 0.001491 | 0.001245 |
| d2s_test.test | RUN | 0.472639 | 1.913530 | 1.675557 | 0.001471 | 0.001483 | 0.001285 |
| parse_into.test | RUN | 17.935953 | 136.583538 | 82.930308 | 0.002908 | 0.002450 | 0.002518 |
| limits.test | RUN | 1.882973 | 11.931807 | 8.103999 | 0.001522 | 0.001778 | 0.001678 |
| header_only.test | RUN | 1.255248 | 8.887225 | 5.897868 | 0.001323 | 0.001489 | 0.001272 |
| no_exceptions.test | RUN | 1.810605 | 10.349276 | 7.292027 | 0.001240 | 0.001424 | 0.001383 |
| intrusive_macros.test | RUN | 1.507667 | 9.914766 | 6.806622 | 0.001291 | 0.001374 | 0.001300 |
| _gdb-printers.test | RUN | 0.238527 | 0.691305 | 0.828223 | 0.161765 | 0.257140 | 0.170190 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.928× | 0.933×, 0.924× | 1.010× |
| clang | 1.186× | 1.204×, 1.167× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001418s | 0.001276s | 0.001387s | byte equality observed |
| basic_parser.test | 1 | 0.243927s | 0.194437s | 0.441348s | native test oracle; output varies |
| conversion.test | 10 | 0.000788s | 0.000798s | 0.000780s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000779s | 0.000795s | 0.000765s | byte equality observed |
| d2s_table_test.test | 10 | 0.000795s | 0.000820s | 0.000777s | byte equality observed |
| d2s_test.test | 10 | 0.000845s | 0.000876s | 0.000813s | byte equality observed |
| doc_background.test | 10 | 0.000820s | 0.000768s | 0.000770s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000834s | 0.000837s | 0.000785s | byte equality observed |
| doc_parsing.test | 10 | 0.000844s | 0.000832s | 0.000802s | byte equality observed |
| doc_quick_look.test | 10 | 0.000827s | 0.000797s | 0.000773s | byte equality observed |
| doc_serializing.test | 10 | 0.000829s | 0.000782s | 0.000754s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000821s | 0.000801s | 0.000803s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000819s | 0.000764s | 0.000816s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000816s | 0.000769s | 0.000802s | byte equality observed |
| double.test | 1 | 0.864160s | 0.840380s | 0.889031s | native test oracle; output varies |
| error.test | 10 | 0.000865s | 0.000840s | 0.000898s | byte equality observed |
| fwd.test | 10 | 0.000790s | 0.000803s | 0.000789s | byte equality observed |
| header_only.test | 10 | 0.000755s | 0.000803s | 0.000771s | byte equality observed |
| intrusive_macros.test | 10 | 0.000816s | 0.000831s | 0.000783s | byte equality observed |
| json.test | 10 | 0.000791s | 0.000824s | 0.000779s | byte equality observed |
| kind.test | 10 | 0.000820s | 0.000827s | 0.000779s | byte equality observed |
| limits.test | 10 | 0.000948s | 0.000971s | 0.000931s | byte equality observed |
| memory_resource.test | 10 | 0.000797s | 0.000828s | 0.000783s | byte equality observed |
| monotonic_resource.test | 10 | 0.001235s | 0.001215s | 0.001212s | byte equality observed |
| natvis.test | 10 | 0.000823s | 0.000851s | 0.000795s | byte equality observed |
| no_exceptions.test | 10 | 0.000822s | 0.000820s | 0.000794s | byte equality observed |
| null_resource.test | 10 | 0.000834s | 0.000836s | 0.000800s | byte equality observed |
| object.test | 6 | 0.003387s | 0.002866s | 0.003336s | native test oracle; output varies |
| parse.test | 10 | 0.001139s | 0.001175s | 0.001130s | byte equality observed |
| parse_into.test | 7 | 0.002011s | 0.001908s | 0.001813s | native test oracle; output varies |
| parser.test | 10 | 0.000894s | 0.000922s | 0.000895s | byte equality observed |
| pilfer.test | 10 | 0.000787s | 0.000797s | 0.000773s | byte equality observed |
| pointer.test | 10 | 0.000969s | 0.000951s | 0.000955s | byte equality observed |
| result_for.test | 10 | 0.000777s | 0.000808s | 0.000803s | byte equality observed |
| serialize.test | 10 | 0.000807s | 0.000851s | 0.000847s | byte equality observed |
| serializer.test | 10 | 0.001376s | 0.001428s | 0.001424s | byte equality observed |
| snippets.test | 10 | 0.000952s | 0.000979s | 0.000982s | byte equality observed |
| static_resource.test | 10 | 0.000839s | 0.000882s | 0.000863s | byte equality observed |
| storage_ptr.test | 10 | 0.000814s | 0.000870s | 0.000854s | byte equality observed |
| stream_parser.test | 1 | 0.045623s | 0.041123s | 0.044529s | native test oracle; output varies |
| string.test | 10 | 0.001409s | 0.001212s | 0.001409s | byte equality observed |
| string_view.test | 10 | 0.000800s | 0.000808s | 0.000792s | byte equality observed |
| utf8.test | 10 | 0.000793s | 0.000808s | 0.000808s | byte equality observed |
| value.test | 9 | 0.001750s | 0.001654s | 0.002063s | native test oracle; output varies |
| value_from.test | 10 | 0.000930s | 0.000950s | 0.000938s | byte equality observed |
| value_ref.test | 10 | 0.000838s | 0.000864s | 0.000856s | byte equality observed |
| value_stack.test | 10 | 0.000819s | 0.000849s | 0.000823s | byte equality observed |
| value_to.test | 10 | 0.001480s | 0.001526s | 0.001476s | byte equality observed |
| visit.test | 10 | 0.000831s | 0.000843s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
