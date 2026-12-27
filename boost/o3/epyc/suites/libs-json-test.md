# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.312899 | 6.616385 | 6.815435 | 0.003542 | 0.003462 | 0.003328 |
| basic_parser.test | RUN | 7.969389 | 148.266039 | 102.258041 | 0.700208 | 0.298555 | 1.106593 |
| conversion.test | RUN | 0.946957 | 2.464426 | 3.634123 | 0.002068 | 0.002260 | 0.002081 |
| doc_background.test | RUN | 0.906111 | 2.495020 | 3.583682 | 0.002133 | 0.002086 | 0.002016 |
| doc_forward_conversion.test | RUN | 0.931221 | 2.940083 | 3.969752 | 0.002046 | 0.002139 | 0.002102 |
| doc_parsing.test | RUN | 0.955478 | 2.616461 | 3.578655 | 0.002319 | 0.002088 | 0.002171 |
| doc_quick_look.test | RUN | 1.225029 | 3.265195 | 4.968521 | 0.002156 | 0.001945 | 0.002161 |
| doc_serializing.test | RUN | 0.868327 | 2.401162 | 3.349748 | 0.001982 | 0.001968 | 0.002221 |
| doc_storage_ptr.test | RUN | 0.862445 | 2.361413 | 3.441082 | 0.002162 | 0.001975 | 0.002203 |
| doc_uses_allocator.test | RUN | 0.859622 | 2.329340 | 3.368581 | 0.002190 | 0.001824 | 0.002128 |
| doc_using_numbers.test | RUN | 0.960718 | 2.471469 | 3.741260 | 0.001900 | 0.001984 | 0.002176 |
| double.test | RUN | 1.005350 | 4.119063 | 4.477801 | 1.953639 | 1.789251 | 2.128194 |
| error.test | RUN | 0.733519 | 2.449576 | 2.872227 | 0.002146 | 0.002030 | 0.001849 |
| fwd.test | RUN | 0.864535 | 2.502479 | 3.162633 | 0.002026 | 0.002291 | 0.002198 |
| json.test | RUN | 0.920703 | 2.794047 | 3.940363 | 0.002146 | 0.002008 | 0.002056 |
| kind.test | RUN | 0.718661 | 2.237090 | 2.594678 | 0.002174 | 0.002440 | 0.001905 |
| memory_resource.test | RUN | 0.909264 | 2.861688 | 3.794801 | 0.002130 | 0.002247 | 0.002193 |
| monotonic_resource.test | RUN | 0.828343 | 2.661146 | 3.285855 | 0.003359 | 0.002837 | 0.003030 |
| natvis.test | RUN | 0.868453 | 2.648348 | 3.361788 | 0.002236 | 0.002176 | 0.001983 |
| null_resource.test | RUN | 0.726445 | 2.229633 | 2.662681 | 0.002254 | 0.002292 | 0.002212 |
| object.test | RUN | 1.470835 | 7.728166 | 7.245785 | 0.009327 | 0.007773 | 0.007718 |
| parse.test | RUN | 0.962884 | 3.922757 | 4.112059 | 0.002865 | 0.002920 | 0.003009 |
| parser.test | RUN | 0.919180 | 3.398510 | 3.809371 | 0.002084 | 0.002367 | 0.002388 |
| pilfer.test | RUN | 0.490830 | 1.472294 | 1.609035 | 0.002098 | 0.001964 | 0.001928 |
| pointer.test | RUN | 1.083030 | 4.497005 | 4.927730 | 0.002249 | 0.002470 | 0.002442 |
| result_for.test | RUN | 0.912935 | 2.754685 | 3.330599 | 0.001746 | 0.002148 | 0.001948 |
| serialize.test | RUN | 0.885789 | 2.801635 | 3.377610 | 0.002196 | 0.002260 | 0.002163 |
| serializer.test | RUN | 1.437935 | 7.918408 | 7.786847 | 0.003582 | 0.003630 | 0.003432 |
| snippets.test | RUN | 2.256682 | 10.821460 | 10.766354 | 0.002300 | 0.002547 | 0.002390 |
| static_resource.test | RUN | 0.901906 | 2.487994 | 3.189249 | 0.002252 | 0.002230 | 0.001856 |
| storage_ptr.test | RUN | 0.897686 | 2.659496 | 3.313414 | 0.001862 | 0.002081 | 0.002112 |
| stream_parser.test | RUN | 1.117635 | 4.792887 | 4.599581 | 0.135964 | 0.169584 | 0.108035 |
| string.test | RUN | 1.928555 | 11.591429 | 11.620847 | 0.003676 | 0.002802 | 0.003439 |
| string_view.test | RUN | 0.554602 | 1.513848 | 1.675753 | 0.001946 | 0.001956 | 0.002048 |
| value.test | RUN | 1.857659 | 12.472455 | 9.928349 | 0.004708 | 0.003964 | 0.004938 |
| value_from.test | RUN | 1.770738 | 7.085083 | 8.299485 | 0.002436 | 0.002164 | 0.002352 |
| value_stack.test | RUN | 0.868020 | 2.299902 | 3.189390 | 0.002184 | 0.002248 | 0.001950 |
| value_to.test | RUN | 3.886954 | 24.016908 | 21.827746 | 0.004024 | 0.003980 | 0.004118 |
| value_ref.test | RUN | 1.033076 | 3.622759 | 4.051864 | 0.002188 | 0.002082 | 0.002234 |
| utf8.test | RUN | 0.732731 | 2.273726 | 2.919993 | 0.002144 | 0.002048 | 0.002156 |
| visit.test | RUN | 1.027153 | 3.367451 | 3.873831 | 0.001952 | 0.002070 | 0.001854 |
| d2s_intrinsics_test.test | RUN | 0.720770 | 1.977801 | 2.739607 | 0.002016 | 0.001972 | 0.001778 |
| d2s_table_test.test | RUN | 0.728446 | 2.246997 | 2.586312 | 0.002174 | 0.002043 | 0.002161 |
| d2s_test.test | RUN | 0.778464 | 2.750710 | 3.166678 | 0.002283 | 0.002114 | 0.002182 |
| parse_into.test | RUN | 24.591639 | 183.597352 | 121.136590 | 0.003140 | 0.003102 | 0.002982 |
| limits.test | RUN | 2.936178 | 16.646205 | 14.243906 | 0.002268 | 0.002436 | 0.002256 |
| header_only.test | RUN | 1.888332 | 12.724495 | 10.573804 | 0.002112 | 0.001823 | 0.002154 |
| no_exceptions.test | RUN | 3.003825 | 15.045286 | 13.363066 | 0.002154 | 0.002096 | 0.002168 |
| intrusive_macros.test | RUN | 2.328094 | 13.404312 | 11.085457 | 0.002085 | 0.002143 | 0.002229 |
| _gdb-printers.test | RUN | 0.430010 | 1.083619 | 1.639390 | 0.245165 | 0.283196 | 0.258324 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.941× | 0.950×, 0.933× | 1.039× |
| clang | 1.123× | 1.137×, 1.108× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.002021s | 0.001856s | 0.002020s | native test oracle; output varies |
| basic_parser.test | 1 | 0.402280s | 0.297781s | 0.641259s | native test oracle; output varies |
| conversion.test | 10 | 0.001158s | 0.001145s | 0.001137s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001139s | 0.001131s | 0.001144s | byte equality observed |
| d2s_table_test.test | 10 | 0.001161s | 0.001175s | 0.001163s | byte equality observed |
| d2s_test.test | 10 | 0.001226s | 0.001228s | 0.001220s | byte equality observed |
| doc_background.test | 10 | 0.001143s | 0.001145s | 0.001153s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001193s | 0.001200s | 0.001201s | byte equality observed |
| doc_parsing.test | 10 | 0.001223s | 0.001193s | 0.001204s | byte equality observed |
| doc_quick_look.test | 10 | 0.001195s | 0.001193s | 0.001172s | byte equality observed |
| doc_serializing.test | 10 | 0.001188s | 0.001153s | 0.001164s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001170s | 0.001193s | 0.001168s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001180s | 0.001161s | 0.001136s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001183s | 0.001162s | 0.001154s | byte equality observed |
| double.test | 1 | 1.171166s | 1.185560s | 1.181701s | native test oracle; output varies |
| error.test | 10 | 0.001216s | 0.001256s | 0.001242s | byte equality observed |
| fwd.test | 10 | 0.001153s | 0.001164s | 0.001142s | byte equality observed |
| header_only.test | 10 | 0.001145s | 0.001138s | 0.001130s | byte equality observed |
| intrusive_macros.test | 10 | 0.001193s | 0.001194s | 0.001185s | byte equality observed |
| json.test | 10 | 0.001169s | 0.001158s | 0.001169s | byte equality observed |
| kind.test | 10 | 0.001208s | 0.001199s | 0.001192s | byte equality observed |
| limits.test | 10 | 0.001402s | 0.001373s | 0.001363s | byte equality observed |
| memory_resource.test | 10 | 0.001195s | 0.001190s | 0.001173s | byte equality observed |
| monotonic_resource.test | 10 | 0.001765s | 0.001546s | 0.001689s | native test oracle; output varies |
| natvis.test | 10 | 0.001202s | 0.001207s | 0.001232s | byte equality observed |
| no_exceptions.test | 10 | 0.001186s | 0.001218s | 0.001193s | byte equality observed |
| null_resource.test | 10 | 0.001213s | 0.001226s | 0.001231s | byte equality observed |
| object.test | 4 | 0.004924s | 0.004029s | 0.004802s | native test oracle; output varies |
| parse.test | 8 | 0.001667s | 0.001643s | 0.001675s | byte equality observed |
| parse_into.test | 7 | 0.002623s | 0.002607s | 0.002426s | native test oracle; output varies |
| parser.test | 10 | 0.001313s | 0.001301s | 0.001304s | byte equality observed |
| pilfer.test | 10 | 0.001140s | 0.001174s | 0.001136s | byte equality observed |
| pointer.test | 10 | 0.001402s | 0.001395s | 0.001339s | byte equality observed |
| result_for.test | 10 | 0.001177s | 0.001160s | 0.001157s | byte equality observed |
| serialize.test | 10 | 0.001235s | 0.001243s | 0.001196s | byte equality observed |
| serializer.test | 9 | 0.001970s | 0.001968s | 0.001953s | native test oracle; output varies |
| snippets.test | 10 | 0.001396s | 0.001377s | 0.001395s | byte equality observed |
| static_resource.test | 10 | 0.001264s | 0.001239s | 0.001228s | byte equality observed |
| storage_ptr.test | 10 | 0.001225s | 0.001249s | 0.001209s | byte equality observed |
| stream_parser.test | 1 | 0.081367s | 0.077852s | 0.056939s | native test oracle; output varies |
| string.test | 8 | 0.001977s | 0.001721s | 0.001960s | byte equality observed |
| string_view.test | 10 | 0.001152s | 0.001160s | 0.001165s | byte equality observed |
| utf8.test | 10 | 0.001168s | 0.001178s | 0.001175s | byte equality observed |
| value.test | 7 | 0.002604s | 0.002351s | 0.003059s | native test oracle; output varies |
| value_from.test | 10 | 0.001365s | 0.001426s | 0.001367s | byte equality observed |
| value_ref.test | 10 | 0.001237s | 0.001223s | 0.001213s | byte equality observed |
| value_stack.test | 10 | 0.001200s | 0.001218s | 0.001198s | byte equality observed |
| value_to.test | 9 | 0.002138s | 0.002098s | 0.002117s | native test oracle; output varies |
| visit.test | 10 | 0.001198s | 0.001184s | 0.001187s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
