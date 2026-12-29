# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.794099 | 4.362885 | 3.658996 | 0.002138 | 0.002126 | 0.001888 |
| basic_parser.test | RUN | 5.728711 | 105.512080 | 62.070599 | 0.348792 | 0.185805 | 0.426968 |
| conversion.test | RUN | 0.522637 | 1.634427 | 1.811980 | 0.001359 | 0.001502 | 0.001182 |
| doc_background.test | RUN | 0.536020 | 1.617167 | 1.779583 | 0.001359 | 0.001306 | 0.000952 |
| doc_forward_conversion.test | RUN | 0.584047 | 1.898263 | 1.992832 | 0.001277 | 0.001357 | 0.001238 |
| doc_parsing.test | RUN | 0.580691 | 1.767576 | 1.818376 | 0.001380 | 0.001364 | 0.001228 |
| doc_quick_look.test | RUN | 0.744621 | 2.085890 | 2.525953 | 0.001462 | 0.001446 | 0.001221 |
| doc_serializing.test | RUN | 0.515139 | 1.531883 | 1.697299 | 0.001426 | 0.001259 | 0.001264 |
| doc_storage_ptr.test | RUN | 0.507957 | 1.606047 | 1.734477 | 0.001470 | 0.001389 | 0.001192 |
| doc_uses_allocator.test | RUN | 0.529360 | 1.544568 | 1.709799 | 0.001622 | 0.001278 | 0.001157 |
| doc_using_numbers.test | RUN | 0.587496 | 1.602649 | 1.909190 | 0.001480 | 0.001301 | 0.001186 |
| double.test | RUN | 0.626210 | 2.779295 | 2.196652 | 1.274748 | 1.147032 | 1.298952 |
| error.test | RUN | 0.452621 | 1.555548 | 1.404574 | 0.001296 | 0.001327 | 0.001352 |
| fwd.test | RUN | 0.489870 | 1.594028 | 1.654912 | 0.001211 | 0.001384 | 0.001202 |
| json.test | RUN | 0.514829 | 1.829114 | 2.000799 | 0.001586 | 0.001342 | 0.001339 |
| kind.test | RUN | 0.403508 | 1.375530 | 1.389852 | 0.001325 | 0.001444 | 0.001199 |
| memory_resource.test | RUN | 0.551140 | 1.862796 | 1.896064 | 0.001286 | 0.001413 | 0.001197 |
| monotonic_resource.test | RUN | 0.507278 | 1.749124 | 1.787052 | 0.002056 | 0.001788 | 0.001814 |
| natvis.test | RUN | 0.524343 | 1.625253 | 1.786264 | 0.001194 | 0.001169 | 0.001311 |
| null_resource.test | RUN | 0.421139 | 1.429797 | 1.416288 | 0.001294 | 0.001379 | 0.001251 |
| object.test | RUN | 0.906352 | 5.115628 | 4.455259 | 0.005498 | 0.004500 | 0.005077 |
| parse.test | RUN | 0.567023 | 2.539418 | 2.012412 | 0.001782 | 0.001940 | 0.001813 |
| parser.test | RUN | 0.556660 | 2.183220 | 1.932645 | 0.001598 | 0.001451 | 0.001417 |
| pilfer.test | RUN | 0.286859 | 0.983004 | 0.917459 | 0.001328 | 0.001318 | 0.001140 |
| pointer.test | RUN | 0.654269 | 2.960084 | 2.485428 | 0.001616 | 0.001413 | 0.001439 |
| result_for.test | RUN | 0.528786 | 1.733163 | 1.851492 | 0.001455 | 0.001246 | 0.001251 |
| serialize.test | RUN | 0.534280 | 1.805047 | 1.827938 | 0.001582 | 0.001318 | 0.001289 |
| serializer.test | RUN | 0.885438 | 5.192406 | 4.147552 | 0.002467 | 0.002376 | 0.002099 |
| snippets.test | RUN | 1.519510 | 7.262177 | 6.255641 | 0.001509 | 0.001577 | 0.001465 |
| static_resource.test | RUN | 0.513114 | 1.664230 | 1.713549 | 0.001433 | 0.001440 | 0.001279 |
| storage_ptr.test | RUN | 0.537354 | 1.737776 | 1.836542 | 0.001453 | 0.001361 | 0.001385 |
| stream_parser.test | RUN | 0.679492 | 3.559873 | 2.623724 | 0.075406 | 0.074448 | 0.072659 |
| string.test | RUN | 1.232409 | 8.343115 | 6.749357 | 0.002343 | 0.001898 | 0.002212 |
| string_view.test | RUN | 0.318533 | 1.063709 | 0.999438 | 0.001264 | 0.001338 | 0.001315 |
| value.test | RUN | 1.175483 | 8.793268 | 5.538770 | 0.003122 | 0.002557 | 0.003129 |
| value_from.test | RUN | 1.118472 | 5.204006 | 4.765072 | 0.001683 | 0.001462 | 0.001615 |
| value_stack.test | RUN | 0.511945 | 1.553884 | 1.745430 | 0.001336 | 0.001205 | 0.001258 |
| value_to.test | RUN | 2.670000 | 17.043024 | 12.191831 | 0.002692 | 0.002359 | 0.002245 |
| value_ref.test | RUN | 0.587992 | 2.284266 | 2.209131 | 0.001660 | 0.001373 | 0.001480 |
| utf8.test | RUN | 0.430385 | 1.478928 | 1.499330 | 0.001503 | 0.001330 | 0.001148 |
| visit.test | RUN | 0.587837 | 2.349556 | 2.108802 | 0.001592 | 0.001284 | 0.001242 |
| d2s_intrinsics_test.test | RUN | 0.431378 | 1.383664 | 1.427681 | 0.001395 | 0.001237 | 0.001206 |
| d2s_table_test.test | RUN | 0.442544 | 1.525994 | 1.495974 | 0.001456 | 0.001341 | 0.001348 |
| d2s_test.test | RUN | 0.472428 | 1.862450 | 1.701870 | 0.001517 | 0.001472 | 0.001344 |
| parse_into.test | RUN | 18.782536 | 135.126129 | 81.929349 | 0.002580 | 0.001978 | 0.002070 |
| limits.test | RUN | 1.912160 | 11.883679 | 8.291792 | 0.001880 | 0.001610 | 0.001430 |
| header_only.test | RUN | 1.319281 | 9.100964 | 5.949570 | 0.001317 | 0.001432 | 0.001129 |
| no_exceptions.test | RUN | 1.793695 | 10.245170 | 7.729244 | 0.001291 | 0.001369 | 0.001205 |
| intrusive_macros.test | RUN | 1.519085 | 9.914458 | 6.558147 | 0.001343 | 0.001354 | 0.001192 |
| _gdb-printers.test | RUN | 0.241310 | 0.668784 | 0.813889 | 0.160847 | 0.264028 | 0.169631 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.908× | 0.909×, 0.907× | 1.011× |
| clang | 1.164× | 1.160×, 1.169× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001391s | 0.001226s | 0.001297s | byte equality observed |
| basic_parser.test | 1 | 0.241864s | 0.187554s | 0.430212s | native test oracle; output varies |
| conversion.test | 10 | 0.000740s | 0.000752s | 0.000723s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000725s | 0.000735s | 0.000722s | byte equality observed |
| d2s_table_test.test | 10 | 0.000744s | 0.000756s | 0.000746s | byte equality observed |
| d2s_test.test | 10 | 0.000779s | 0.000770s | 0.000767s | byte equality observed |
| doc_background.test | 10 | 0.000754s | 0.000729s | 0.000747s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000770s | 0.000750s | 0.000757s | byte equality observed |
| doc_parsing.test | 10 | 0.000787s | 0.000769s | 0.000771s | byte equality observed |
| doc_quick_look.test | 10 | 0.000750s | 0.000758s | 0.000743s | byte equality observed |
| doc_serializing.test | 10 | 0.000752s | 0.000755s | 0.000738s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000748s | 0.000754s | 0.000748s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000758s | 0.000732s | 0.000740s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000751s | 0.000722s | 0.000753s | byte equality observed |
| double.test | 1 | 0.855101s | 0.808329s | 0.859811s | native test oracle; output varies |
| error.test | 10 | 0.000818s | 0.000779s | 0.000850s | byte equality observed |
| fwd.test | 10 | 0.000755s | 0.000751s | 0.000767s | byte equality observed |
| header_only.test | 10 | 0.000747s | 0.000745s | 0.000725s | byte equality observed |
| intrusive_macros.test | 10 | 0.000767s | 0.000773s | 0.000764s | byte equality observed |
| json.test | 10 | 0.000768s | 0.000762s | 0.000750s | byte equality observed |
| kind.test | 10 | 0.000785s | 0.000775s | 0.000762s | byte equality observed |
| limits.test | 10 | 0.000927s | 0.000897s | 0.000909s | byte equality observed |
| memory_resource.test | 10 | 0.000781s | 0.000783s | 0.000763s | byte equality observed |
| monotonic_resource.test | 10 | 0.001147s | 0.001141s | 0.001130s | byte equality observed |
| natvis.test | 10 | 0.000768s | 0.000778s | 0.000770s | byte equality observed |
| no_exceptions.test | 10 | 0.000776s | 0.000771s | 0.000765s | byte equality observed |
| null_resource.test | 10 | 0.000795s | 0.000795s | 0.000792s | byte equality observed |
| object.test | 6 | 0.003473s | 0.002814s | 0.003281s | native test oracle; output varies |
| parse.test | 10 | 0.001092s | 0.001086s | 0.001088s | byte equality observed |
| parse_into.test | 9 | 0.001854s | 0.001768s | 0.001734s | native test oracle; output varies |
| parser.test | 10 | 0.000856s | 0.000855s | 0.000870s | byte equality observed |
| pilfer.test | 10 | 0.000752s | 0.000759s | 0.000753s | byte equality observed |
| pointer.test | 10 | 0.000913s | 0.000908s | 0.000893s | byte equality observed |
| result_for.test | 10 | 0.000761s | 0.000755s | 0.000761s | byte equality observed |
| serialize.test | 10 | 0.000792s | 0.000786s | 0.000791s | byte equality observed |
| serializer.test | 10 | 0.001353s | 0.001352s | 0.001354s | native test oracle; output varies |
| snippets.test | 10 | 0.000922s | 0.000901s | 0.000894s | byte equality observed |
| static_resource.test | 10 | 0.000827s | 0.000795s | 0.000813s | byte equality observed |
| storage_ptr.test | 10 | 0.000794s | 0.000777s | 0.000791s | byte equality observed |
| stream_parser.test | 1 | 0.044443s | 0.039946s | 0.042850s | native test oracle; output varies |
| string.test | 10 | 0.001337s | 0.001136s | 0.001336s | byte equality observed |
| string_view.test | 10 | 0.000758s | 0.000728s | 0.000751s | byte equality observed |
| utf8.test | 10 | 0.000744s | 0.000734s | 0.000752s | byte equality observed |
| value.test | 10 | 0.001687s | 0.001589s | 0.001959s | native test oracle; output varies |
| value_from.test | 10 | 0.000900s | 0.000887s | 0.000892s | byte equality observed |
| value_ref.test | 10 | 0.000803s | 0.000802s | 0.000787s | byte equality observed |
| value_stack.test | 10 | 0.000787s | 0.000776s | 0.000769s | byte equality observed |
| value_to.test | 10 | 0.001418s | 0.001422s | 0.001413s | byte equality observed |
| visit.test | 10 | 0.000786s | 0.000767s | 0.000779s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
