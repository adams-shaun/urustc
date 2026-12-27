# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.288292 | 6.582900 | 6.650137 | 0.003504 | 0.002994 | 0.003623 |
| basic_parser.test | RUN | 7.459774 | 141.055610 | 101.180456 | 0.683134 | 0.274130 | 1.095642 |
| conversion.test | RUN | 0.944119 | 2.503357 | 3.538732 | 0.001747 | 0.002140 | 0.002141 |
| doc_background.test | RUN | 0.902407 | 2.536239 | 3.530897 | 0.002112 | 0.001873 | 0.002182 |
| doc_forward_conversion.test | RUN | 0.951533 | 2.902680 | 3.950565 | 0.002082 | 0.002236 | 0.002109 |
| doc_parsing.test | RUN | 0.912348 | 2.618944 | 3.604258 | 0.002218 | 0.002054 | 0.002193 |
| doc_quick_look.test | RUN | 1.210626 | 3.288955 | 4.943580 | 0.001866 | 0.002090 | 0.001850 |
| doc_serializing.test | RUN | 0.868620 | 2.338110 | 3.364766 | 0.002017 | 0.001994 | 0.002186 |
| doc_storage_ptr.test | RUN | 0.866169 | 2.426183 | 3.352425 | 0.001934 | 0.001948 | 0.002043 |
| doc_uses_allocator.test | RUN | 0.846246 | 2.318209 | 3.359250 | 0.002179 | 0.002153 | 0.002134 |
| doc_using_numbers.test | RUN | 0.931350 | 2.540821 | 3.668547 | 0.002078 | 0.002198 | 0.001991 |
| double.test | RUN | 1.014245 | 3.995976 | 4.406005 | 1.917190 | 1.982747 | 2.097309 |
| error.test | RUN | 0.701852 | 2.197962 | 2.640451 | 0.002226 | 0.001995 | 0.001852 |
| fwd.test | RUN | 0.860743 | 2.285228 | 3.256846 | 0.002108 | 0.001908 | 0.001923 |
| json.test | RUN | 0.913122 | 2.739555 | 3.713188 | 0.002016 | 0.002173 | 0.002092 |
| kind.test | RUN | 0.704423 | 2.088869 | 2.734324 | 0.002112 | 0.002244 | 0.002206 |
| memory_resource.test | RUN | 0.906181 | 2.848910 | 3.544723 | 0.002226 | 0.002244 | 0.001973 |
| monotonic_resource.test | RUN | 0.860000 | 2.649443 | 3.257051 | 0.003145 | 0.002782 | 0.003138 |
| natvis.test | RUN | 0.872923 | 2.532448 | 3.220797 | 0.002254 | 0.002267 | 0.002324 |
| null_resource.test | RUN | 0.747446 | 2.207448 | 2.582843 | 0.002514 | 0.002250 | 0.002114 |
| object.test | RUN | 1.470779 | 7.418552 | 8.283026 | 0.008737 | 0.007537 | 0.009336 |
| parse.test | RUN | 0.981379 | 3.844321 | 3.730942 | 0.002778 | 0.003061 | 0.002884 |
| parser.test | RUN | 0.936435 | 3.281830 | 3.371794 | 0.002408 | 0.002418 | 0.002054 |
| pilfer.test | RUN | 0.476323 | 1.495515 | 1.523988 | 0.002062 | 0.001920 | 0.001804 |
| pointer.test | RUN | 1.081404 | 4.430709 | 4.785256 | 0.002045 | 0.002334 | 0.002562 |
| result_for.test | RUN | 0.905562 | 2.619663 | 3.131732 | 0.002514 | 0.002008 | 0.001970 |
| serialize.test | RUN | 0.886027 | 2.721223 | 3.283224 | 0.002262 | 0.002288 | 0.002292 |
| serializer.test | RUN | 1.392473 | 7.700130 | 7.791038 | 0.003751 | 0.003330 | 0.003198 |
| snippets.test | RUN | 2.228815 | 10.992560 | 10.256487 | 0.002482 | 0.002598 | 0.002908 |
| static_resource.test | RUN | 0.889283 | 2.588254 | 2.970377 | 0.002300 | 0.002236 | 0.001900 |
| storage_ptr.test | RUN | 0.905254 | 2.535115 | 3.688354 | 0.002126 | 0.002203 | 0.002280 |
| stream_parser.test | RUN | 1.106279 | 4.708027 | 5.154752 | 0.133089 | 0.168953 | 0.121990 |
| string.test | RUN | 1.913888 | 10.883047 | 10.148020 | 0.003636 | 0.002704 | 0.002876 |
| string_view.test | RUN | 0.555952 | 1.659793 | 2.052285 | 0.002131 | 0.002194 | 0.002054 |
| value.test | RUN | 1.771187 | 13.111218 | 10.346736 | 0.004756 | 0.003650 | 0.004843 |
| value_from.test | RUN | 1.715871 | 7.185301 | 8.276382 | 0.002422 | 0.002008 | 0.002474 |
| value_stack.test | RUN | 0.863039 | 2.300152 | 3.132425 | 0.002126 | 0.002032 | 0.002259 |
| value_to.test | RUN | 3.816967 | 23.075083 | 20.382738 | 0.003863 | 0.003660 | 0.003485 |
| value_ref.test | RUN | 1.000699 | 3.262709 | 4.327438 | 0.002241 | 0.002044 | 0.002298 |
| utf8.test | RUN | 0.770409 | 2.174252 | 2.840323 | 0.002184 | 0.001992 | 0.002040 |
| visit.test | RUN | 1.016934 | 3.321328 | 3.986466 | 0.002226 | 0.002229 | 0.002257 |
| d2s_intrinsics_test.test | RUN | 0.713428 | 2.016337 | 2.755010 | 0.002093 | 0.001948 | 0.002134 |
| d2s_table_test.test | RUN | 0.746308 | 2.080498 | 2.862161 | 0.002198 | 0.001912 | 0.002216 |
| d2s_test.test | RUN | 0.779633 | 2.734619 | 3.280096 | 0.002199 | 0.001994 | 0.002133 |
| parse_into.test | RUN | 22.726226 | 179.942042 | 121.782589 | 0.003261 | 0.003190 | 0.003076 |
| limits.test | RUN | 2.994431 | 16.270683 | 13.280875 | 0.002638 | 0.002448 | 0.002610 |
| header_only.test | RUN | 1.846244 | 12.650589 | 9.804965 | 0.002046 | 0.001901 | 0.001798 |
| no_exceptions.test | RUN | 2.727576 | 14.505745 | 12.757005 | 0.002128 | 0.001888 | 0.001834 |
| intrusive_macros.test | RUN | 2.271291 | 14.060972 | 12.231136 | 0.001900 | 0.001882 | 0.002285 |
| _gdb-printers.test | RUN | 0.429076 | 1.068679 | 1.603039 | 0.231623 | 0.380729 | 0.267662 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.918× | 0.919×, 0.916× | 0.989× |
| clang | 1.081× | 1.087×, 1.074× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.002034s | 0.001827s | 0.001950s | native test oracle; output varies |
| basic_parser.test | 1 | 0.395552s | 0.293878s | 0.648920s | native test oracle; output varies |
| conversion.test | 10 | 0.001096s | 0.001127s | 0.001096s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001139s | 0.001131s | 0.001089s | byte equality observed |
| d2s_table_test.test | 10 | 0.001127s | 0.001155s | 0.001124s | byte equality observed |
| d2s_test.test | 10 | 0.001191s | 0.001214s | 0.001183s | byte equality observed |
| doc_background.test | 10 | 0.001137s | 0.001145s | 0.001120s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001162s | 0.001184s | 0.001145s | byte equality observed |
| doc_parsing.test | 10 | 0.001178s | 0.001192s | 0.001156s | byte equality observed |
| doc_quick_look.test | 10 | 0.001145s | 0.001173s | 0.001116s | byte equality observed |
| doc_serializing.test | 10 | 0.001134s | 0.001117s | 0.001117s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001146s | 0.001153s | 0.001163s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001145s | 0.001118s | 0.001109s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001161s | 0.001136s | 0.001113s | byte equality observed |
| double.test | 1 | 1.230004s | 1.164623s | 1.164324s | native test oracle; output varies |
| error.test | 10 | 0.001220s | 0.001179s | 0.001230s | byte equality observed |
| fwd.test | 10 | 0.001131s | 0.001139s | 0.001156s | byte equality observed |
| header_only.test | 10 | 0.001120s | 0.001103s | 0.001118s | byte equality observed |
| intrusive_macros.test | 10 | 0.001182s | 0.001173s | 0.001161s | byte equality observed |
| json.test | 10 | 0.001141s | 0.001154s | 0.001152s | byte equality observed |
| kind.test | 10 | 0.001171s | 0.001184s | 0.001142s | byte equality observed |
| limits.test | 10 | 0.001361s | 0.001341s | 0.001330s | byte equality observed |
| memory_resource.test | 10 | 0.001169s | 0.001168s | 0.001148s | byte equality observed |
| monotonic_resource.test | 10 | 0.001726s | 0.001537s | 0.001636s | native test oracle; output varies |
| natvis.test | 10 | 0.001179s | 0.001190s | 0.001151s | byte equality observed |
| no_exceptions.test | 10 | 0.001172s | 0.001178s | 0.001142s | byte equality observed |
| null_resource.test | 10 | 0.001197s | 0.001193s | 0.001183s | byte equality observed |
| object.test | 4 | 0.004850s | 0.003981s | 0.004746s | native test oracle; output varies |
| parse.test | 9 | 0.001645s | 0.001615s | 0.001643s | byte equality observed |
| parse_into.test | 6 | 0.002631s | 0.002531s | 0.002406s | native test oracle; output varies |
| parser.test | 10 | 0.001289s | 0.001296s | 0.001270s | byte equality observed |
| pilfer.test | 10 | 0.001125s | 0.001131s | 0.001122s | byte equality observed |
| pointer.test | 10 | 0.001344s | 0.001346s | 0.001332s | byte equality observed |
| result_for.test | 10 | 0.001122s | 0.001142s | 0.001127s | byte equality observed |
| serialize.test | 10 | 0.001182s | 0.001206s | 0.001183s | byte equality observed |
| serializer.test | 10 | 0.001947s | 0.001929s | 0.001894s | byte equality observed |
| snippets.test | 10 | 0.001351s | 0.001350s | 0.001326s | byte equality observed |
| static_resource.test | 10 | 0.001220s | 0.001221s | 0.001217s | byte equality observed |
| storage_ptr.test | 10 | 0.001190s | 0.001201s | 0.001179s | byte equality observed |
| stream_parser.test | 1 | 0.081409s | 0.077671s | 0.057025s | native test oracle; output varies |
| string.test | 9 | 0.001945s | 0.001695s | 0.001895s | byte equality observed |
| string_view.test | 10 | 0.001117s | 0.001147s | 0.001137s | byte equality observed |
| utf8.test | 10 | 0.001119s | 0.001158s | 0.001140s | byte equality observed |
| value.test | 7 | 0.002531s | 0.002323s | 0.002877s | native test oracle; output varies |
| value_from.test | 10 | 0.001328s | 0.001337s | 0.001334s | byte equality observed |
| value_ref.test | 10 | 0.001182s | 0.001246s | 0.001177s | byte equality observed |
| value_stack.test | 10 | 0.001171s | 0.001186s | 0.001160s | byte equality observed |
| value_to.test | 9 | 0.002050s | 0.002062s | 0.002060s | native test oracle; output varies |
| visit.test | 10 | 0.001168s | 0.001168s | 0.001150s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
