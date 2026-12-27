# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.804854 | 4.476856 | 3.664155 | 0.002098 | 0.002105 | 0.002270 |
| basic_parser.test | RUN | 5.565737 | 109.764371 | 62.818086 | 0.344971 | 0.182125 | 0.575466 |
| conversion.test | RUN | 0.552536 | 1.658270 | 1.800908 | 0.001142 | 0.001173 | 0.001105 |
| doc_background.test | RUN | 0.570191 | 1.662979 | 1.822925 | 0.001292 | 0.001448 | 0.001095 |
| doc_forward_conversion.test | RUN | 0.591012 | 1.881356 | 2.054917 | 0.001335 | 0.001350 | 0.001418 |
| doc_parsing.test | RUN | 0.615278 | 1.788643 | 1.871332 | 0.001556 | 0.001558 | 0.001149 |
| doc_quick_look.test | RUN | 0.775862 | 2.183845 | 2.519248 | 0.001447 | 0.001468 | 0.000933 |
| doc_serializing.test | RUN | 0.521331 | 1.579203 | 1.720153 | 0.001507 | 0.001320 | 0.001195 |
| doc_storage_ptr.test | RUN | 0.544249 | 1.638754 | 1.752628 | 0.001185 | 0.001454 | 0.001215 |
| doc_uses_allocator.test | RUN | 0.554991 | 1.581871 | 1.748274 | 0.001749 | 0.001310 | 0.001413 |
| doc_using_numbers.test | RUN | 0.654492 | 1.674253 | 1.883452 | 0.001484 | 0.001485 | 0.001449 |
| double.test | RUN | 0.678117 | 2.805380 | 2.215251 | 1.278595 | 1.246698 | 1.274478 |
| error.test | RUN | 0.460797 | 1.677767 | 1.408141 | 0.001264 | 0.001623 | 0.001363 |
| fwd.test | RUN | 0.501379 | 1.571489 | 1.674530 | 0.001572 | 0.001372 | 0.001338 |
| json.test | RUN | 0.538726 | 1.825526 | 1.994763 | 0.001332 | 0.001338 | 0.001235 |
| kind.test | RUN | 0.390336 | 1.487377 | 1.362386 | 0.001439 | 0.001503 | 0.001188 |
| memory_resource.test | RUN | 0.598226 | 1.933031 | 1.853620 | 0.001317 | 0.001638 | 0.001404 |
| monotonic_resource.test | RUN | 0.529982 | 1.813826 | 1.826743 | 0.001810 | 0.001949 | 0.001764 |
| natvis.test | RUN | 0.539066 | 1.735913 | 1.774575 | 0.001476 | 0.001405 | 0.001226 |
| null_resource.test | RUN | 0.439519 | 1.504219 | 1.418032 | 0.001313 | 0.001574 | 0.001273 |
| object.test | RUN | 0.939652 | 5.304317 | 4.521948 | 0.005076 | 0.004510 | 0.004906 |
| parse.test | RUN | 0.589116 | 2.699008 | 2.045500 | 0.001371 | 0.002089 | 0.001926 |
| parser.test | RUN | 0.557089 | 2.272061 | 1.989871 | 0.001451 | 0.001585 | 0.001348 |
| pilfer.test | RUN | 0.296677 | 1.018348 | 0.912603 | 0.001214 | 0.001448 | 0.001327 |
| pointer.test | RUN | 0.665960 | 2.938798 | 2.454128 | 0.001548 | 0.001820 | 0.001338 |
| result_for.test | RUN | 0.542593 | 1.825051 | 1.860928 | 0.001426 | 0.001399 | 0.001281 |
| serialize.test | RUN | 0.561133 | 1.906448 | 1.774718 | 0.001565 | 0.001376 | 0.001357 |
| serializer.test | RUN | 0.916932 | 5.457047 | 4.219680 | 0.002263 | 0.002492 | 0.002237 |
| snippets.test | RUN | 1.480806 | 8.232290 | 6.012346 | 0.001679 | 0.001710 | 0.001569 |
| static_resource.test | RUN | 0.526138 | 1.675542 | 1.756135 | 0.001443 | 0.001527 | 0.001470 |
| storage_ptr.test | RUN | 0.554857 | 1.827900 | 1.829031 | 0.001450 | 0.001414 | 0.001450 |
| stream_parser.test | RUN | 0.701896 | 3.427292 | 2.674292 | 0.083365 | 0.071707 | 0.062150 |
| string.test | RUN | 1.391808 | 8.750705 | 6.642655 | 0.002146 | 0.002100 | 0.002166 |
| string_view.test | RUN | 0.334089 | 1.073625 | 1.024545 | 0.001252 | 0.001368 | 0.001226 |
| value.test | RUN | 1.195645 | 9.041497 | 5.426923 | 0.002943 | 0.002946 | 0.003075 |
| value_from.test | RUN | 1.165378 | 5.800637 | 4.816524 | 0.001453 | 0.001783 | 0.001488 |
| value_stack.test | RUN | 0.546951 | 1.650505 | 1.730143 | 0.001580 | 0.001598 | 0.001362 |
| value_to.test | RUN | 2.717510 | 17.887607 | 12.699411 | 0.002576 | 0.003090 | 0.002531 |
| value_ref.test | RUN | 0.631975 | 2.368734 | 2.107395 | 0.001365 | 0.001798 | 0.001249 |
| utf8.test | RUN | 0.454637 | 1.732886 | 1.473809 | 0.001297 | 0.001567 | 0.001148 |
| visit.test | RUN | 0.634098 | 2.458476 | 2.044422 | 0.001295 | 0.001629 | 0.001392 |
| d2s_intrinsics_test.test | RUN | 0.451112 | 1.477735 | 1.442741 | 0.001364 | 0.001388 | 0.001338 |
| d2s_table_test.test | RUN | 0.452898 | 1.678113 | 1.518722 | 0.001424 | 0.001583 | 0.001223 |
| d2s_test.test | RUN | 0.478274 | 1.991205 | 1.709848 | 0.001559 | 0.001742 | 0.001386 |
| parse_into.test | RUN | 18.545280 | 140.309605 | 85.437361 | 0.002806 | 0.002680 | 0.002394 |
| limits.test | RUN | 1.983297 | 12.685522 | 8.021550 | 0.001626 | 0.001870 | 0.001805 |
| header_only.test | RUN | 1.337789 | 9.227781 | 6.228768 | 0.001339 | 0.001262 | 0.001386 |
| no_exceptions.test | RUN | 1.929454 | 10.365797 | 7.456420 | 0.001476 | 0.001435 | 0.001393 |
| intrusive_macros.test | RUN | 1.585982 | 10.035805 | 7.033936 | 0.001334 | 0.001363 | 0.001320 |
| _gdb-printers.test | RUN | 0.256382 | 0.705463 | 0.859336 | 0.160553 | 0.268059 | 0.179252 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.903×† | 0.933×, 0.873× | 0.987× |
| clang | 1.156× | 1.180×, 1.131× | 0.977× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001354s | 0.001239s | 0.001382s | native test oracle; output varies |
| basic_parser.test | 1 | 0.246384s | 0.192864s | 0.435017s | native test oracle; output varies |
| conversion.test | 10 | 0.000759s | 0.000765s | 0.000775s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000751s | 0.000772s | 0.000752s | byte equality observed |
| d2s_table_test.test | 10 | 0.000777s | 0.000801s | 0.000776s | byte equality observed |
| d2s_test.test | 10 | 0.000810s | 0.000829s | 0.000796s | byte equality observed |
| doc_background.test | 10 | 0.000809s | 0.000786s | 0.000754s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000818s | 0.000822s | 0.000793s | byte equality observed |
| doc_parsing.test | 10 | 0.000828s | 0.000832s | 0.000812s | byte equality observed |
| doc_quick_look.test | 10 | 0.000789s | 0.000816s | 0.000773s | byte equality observed |
| doc_serializing.test | 10 | 0.000780s | 0.000787s | 0.000757s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000795s | 0.000803s | 0.000776s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000799s | 0.000784s | 0.000771s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000788s | 0.000774s | 0.000751s | byte equality observed |
| double.test | 1 | 0.879056s | 0.820678s | 0.877289s | native test oracle; output varies |
| error.test | 10 | 0.000830s | 0.000818s | 0.000909s | byte equality observed |
| fwd.test | 10 | 0.000785s | 0.000770s | 0.000801s | byte equality observed |
| header_only.test | 10 | 0.000767s | 0.000744s | 0.000791s | byte equality observed |
| intrusive_macros.test | 10 | 0.000805s | 0.000782s | 0.000813s | byte equality observed |
| json.test | 10 | 0.000789s | 0.000774s | 0.000813s | byte equality observed |
| kind.test | 10 | 0.000795s | 0.000785s | 0.000824s | byte equality observed |
| limits.test | 10 | 0.000975s | 0.000924s | 0.000976s | byte equality observed |
| memory_resource.test | 10 | 0.000813s | 0.000795s | 0.000842s | byte equality observed |
| monotonic_resource.test | 10 | 0.001240s | 0.001155s | 0.001230s | byte equality observed |
| natvis.test | 10 | 0.000846s | 0.000800s | 0.000829s | byte equality observed |
| no_exceptions.test | 10 | 0.000827s | 0.000788s | 0.000810s | byte equality observed |
| null_resource.test | 10 | 0.000839s | 0.000804s | 0.000829s | byte equality observed |
| object.test | 6 | 0.003501s | 0.002823s | 0.003353s | native test oracle; output varies |
| parse.test | 10 | 0.001136s | 0.001118s | 0.001133s | byte equality observed |
| parse_into.test | 8 | 0.001972s | 0.001824s | 0.001754s | native test oracle; output varies |
| parser.test | 10 | 0.000910s | 0.000859s | 0.000901s | byte equality observed |
| pilfer.test | 10 | 0.000776s | 0.000756s | 0.000780s | byte equality observed |
| pointer.test | 10 | 0.000936s | 0.000932s | 0.000941s | byte equality observed |
| result_for.test | 10 | 0.000805s | 0.000776s | 0.000795s | byte equality observed |
| serialize.test | 10 | 0.000824s | 0.000810s | 0.000833s | byte equality observed |
| serializer.test | 10 | 0.001421s | 0.001392s | 0.001401s | byte equality observed |
| snippets.test | 10 | 0.000963s | 0.000916s | 0.000924s | byte equality observed |
| static_resource.test | 10 | 0.000859s | 0.000822s | 0.000841s | byte equality observed |
| storage_ptr.test | 10 | 0.000838s | 0.000814s | 0.000803s | byte equality observed |
| stream_parser.test | 1 | 0.046702s | 0.040116s | 0.043644s | native test oracle; output varies |
| string.test | 10 | 0.001406s | 0.001190s | 0.001328s | byte equality observed |
| string_view.test | 10 | 0.000799s | 0.000776s | 0.000754s | byte equality observed |
| utf8.test | 10 | 0.000796s | 0.000773s | 0.000755s | byte equality observed |
| value.test | 10 | 0.001748s | 0.001633s | 0.002009s | native test oracle; output varies |
| value_from.test | 10 | 0.000946s | 0.000924s | 0.000909s | byte equality observed |
| value_ref.test | 10 | 0.000835s | 0.000817s | 0.000821s | byte equality observed |
| value_stack.test | 10 | 0.000816s | 0.000820s | 0.000808s | byte equality observed |
| value_to.test | 10 | 0.001457s | 0.001502s | 0.001508s | native test oracle; output varies |
| visit.test | 10 | 0.000806s | 0.000799s | 0.000811s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
