# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.259013 | 6.112831 | 5.576591 | 0.003686 | 0.003289 | 0.003452 |
| basic_parser.test | RUN | 7.518253 | 168.193782 | 93.726394 | 0.543159 | 0.229305 | 0.810822 |
| conversion.test | RUN | 0.864971 | 2.309666 | 2.815524 | 0.002578 | 0.002282 | 0.002518 |
| doc_background.test | RUN | 0.884661 | 2.367671 | 2.771673 | 0.002569 | 0.002206 | 0.001837 |
| doc_forward_conversion.test | RUN | 0.916259 | 2.806576 | 3.181392 | 0.002088 | 0.002488 | 0.002719 |
| doc_parsing.test | RUN | 0.774900 | 2.580597 | 2.790247 | 0.002228 | 0.002401 | 0.002119 |
| doc_quick_look.test | RUN | 0.944239 | 3.052656 | 3.984601 | 0.002940 | 0.002216 | 0.002024 |
| doc_serializing.test | RUN | 0.729342 | 2.178727 | 2.723419 | 0.002545 | 0.002408 | 0.002189 |
| doc_storage_ptr.test | RUN | 0.850680 | 2.273700 | 2.741796 | 0.002066 | 0.002625 | 0.002076 |
| doc_uses_allocator.test | RUN | 0.867533 | 2.175996 | 2.708775 | 0.002746 | 0.002661 | 0.002508 |
| doc_using_numbers.test | RUN | 0.927798 | 2.240362 | 3.042987 | 0.002462 | 0.002316 | 0.002696 |
| double.test | RUN | 1.024689 | 3.807368 | 3.485935 | 1.673117 | 1.605343 | 1.443488 |
| error.test | RUN | 0.693323 | 2.299349 | 2.358969 | 0.002148 | 0.002613 | 0.002646 |
| fwd.test | RUN | 0.832072 | 2.172444 | 2.953968 | 0.002290 | 0.002235 | 0.002434 |
| json.test | RUN | 0.896765 | 2.453197 | 3.076452 | 0.002560 | 0.002240 | 0.001934 |
| kind.test | RUN | 0.687254 | 2.133400 | 2.205534 | 0.002326 | 0.002428 | 0.002565 |
| memory_resource.test | RUN | 0.902583 | 2.564746 | 2.838226 | 0.002638 | 0.002634 | 0.002443 |
| monotonic_resource.test | RUN | 0.824504 | 2.619646 | 2.606731 | 0.003378 | 0.003220 | 0.003270 |
| natvis.test | RUN | 0.887857 | 2.345050 | 2.646154 | 0.002316 | 0.002436 | 0.002516 |
| null_resource.test | RUN | 0.738048 | 1.950019 | 2.056184 | 0.002775 | 0.002416 | 0.002218 |
| object.test | RUN | 1.463283 | 7.117036 | 6.874138 | 0.008857 | 0.006640 | 0.007407 |
| parse.test | RUN | 0.993761 | 3.590211 | 2.984014 | 0.002860 | 0.003414 | 0.003531 |
| parser.test | RUN | 0.900544 | 3.030424 | 2.739404 | 0.002737 | 0.002700 | 0.002408 |
| pilfer.test | RUN | 0.476816 | 1.355820 | 1.317565 | 0.002276 | 0.002306 | 0.002218 |
| pointer.test | RUN | 1.023266 | 4.153251 | 3.719309 | 0.003135 | 0.003064 | 0.002895 |
| result_for.test | RUN | 0.873126 | 2.473518 | 2.736966 | 0.002278 | 0.002291 | 0.002104 |
| serialize.test | RUN | 0.869890 | 2.572703 | 2.932085 | 0.002610 | 0.002567 | 0.002364 |
| serializer.test | RUN | 1.336854 | 7.351319 | 6.063771 | 0.004207 | 0.003993 | 0.003424 |
| snippets.test | RUN | 2.188466 | 10.253060 | 9.207881 | 0.002980 | 0.002850 | 0.002788 |
| static_resource.test | RUN | 0.872138 | 2.397306 | 2.670239 | 0.002989 | 0.002628 | 0.002176 |
| storage_ptr.test | RUN | 0.899856 | 2.552577 | 2.878075 | 0.002352 | 0.002632 | 0.002374 |
| stream_parser.test | RUN | 1.085469 | 4.669930 | 4.217770 | 0.111540 | 0.142368 | 0.119314 |
| string.test | RUN | 1.835509 | 10.054191 | 9.706770 | 0.003702 | 0.003004 | 0.003178 |
| string_view.test | RUN | 0.520809 | 1.491320 | 1.544454 | 0.002810 | 0.002583 | 0.002408 |
| value.test | RUN | 1.934645 | 12.870409 | 7.744011 | 0.004848 | 0.004326 | 0.004882 |
| value_from.test | RUN | 1.753244 | 7.098263 | 7.339027 | 0.003054 | 0.002758 | 0.002444 |
| value_stack.test | RUN | 0.858279 | 2.253087 | 2.593985 | 0.002672 | 0.002258 | 0.002305 |
| value_to.test | RUN | 4.049389 | 20.894986 | 18.159282 | 0.003900 | 0.004165 | 0.004222 |
| value_ref.test | RUN | 1.037110 | 3.320236 | 3.291877 | 0.002494 | 0.002613 | 0.002520 |
| utf8.test | RUN | 0.727922 | 2.078696 | 2.219227 | 0.002624 | 0.002568 | 0.002452 |
| visit.test | RUN | 0.932579 | 3.393094 | 3.040730 | 0.002694 | 0.002450 | 0.002614 |
| d2s_intrinsics_test.test | RUN | 0.699953 | 1.986692 | 2.166298 | 0.002510 | 0.002562 | 0.002250 |
| d2s_table_test.test | RUN | 0.710544 | 2.190940 | 2.138356 | 0.002628 | 0.002226 | 0.002670 |
| d2s_test.test | RUN | 0.790448 | 2.650631 | 2.612561 | 0.002558 | 0.002673 | 0.002452 |
| parse_into.test | RUN | 24.712422 | 189.296315 | 111.306514 | 0.003985 | 0.003648 | 0.003393 |
| limits.test | RUN | 2.867200 | 15.962960 | 10.976927 | 0.003001 | 0.002754 | 0.002709 |
| header_only.test | RUN | 1.905202 | 11.890189 | 8.474179 | 0.002596 | 0.002028 | 0.002253 |
| no_exceptions.test | RUN | 2.710957 | 13.773433 | 11.093400 | 0.002422 | 0.002570 | 0.002157 |
| intrusive_macros.test | RUN | 2.194315 | 13.286636 | 8.670957 | 0.002498 | 0.002266 | 0.002348 |
| _gdb-printers.test | RUN | 0.401692 | 0.991705 | 1.168894 | 0.233537 | 0.345531 | 0.257139 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.911× | 0.907×, 0.915× | 1.010× |
| clang | 1.111× | 1.128×, 1.095× | 0.974× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 9 | 0.002029s | 0.001807s | 0.001888s | native test oracle; output varies |
| basic_parser.test | 1 | 0.343451s | 0.248227s | 0.529007s | native test oracle; output varies |
| conversion.test | 10 | 0.001122s | 0.001138s | 0.001155s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001131s | 0.001136s | 0.001139s | byte equality observed |
| d2s_table_test.test | 10 | 0.001188s | 0.001152s | 0.001183s | byte equality observed |
| d2s_test.test | 10 | 0.001184s | 0.001241s | 0.001207s | byte equality observed |
| doc_background.test | 10 | 0.001179s | 0.001176s | 0.001163s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001215s | 0.001211s | 0.001207s | byte equality observed |
| doc_parsing.test | 10 | 0.001246s | 0.001205s | 0.001200s | byte equality observed |
| doc_quick_look.test | 10 | 0.001210s | 0.001153s | 0.001137s | byte equality observed |
| doc_serializing.test | 10 | 0.001186s | 0.001148s | 0.001117s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001188s | 0.001201s | 0.001139s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001176s | 0.001165s | 0.001134s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001162s | 0.001128s | 0.001139s | byte equality observed |
| double.test | 1 | 1.041851s | 0.980107s | 1.028732s | native test oracle; output varies |
| error.test | 9 | 0.001265s | 0.001294s | 0.001208s | byte equality observed |
| fwd.test | 10 | 0.001110s | 0.001165s | 0.001107s | byte equality observed |
| header_only.test | 10 | 0.001112s | 0.001114s | 0.001061s | byte equality observed |
| intrusive_macros.test | 10 | 0.001175s | 0.001199s | 0.001143s | byte equality observed |
| json.test | 10 | 0.001130s | 0.001136s | 0.001139s | byte equality observed |
| kind.test | 10 | 0.001158s | 0.001158s | 0.001145s | byte equality observed |
| limits.test | 10 | 0.001376s | 0.001339s | 0.001335s | byte equality observed |
| memory_resource.test | 10 | 0.001176s | 0.001186s | 0.001163s | byte equality observed |
| monotonic_resource.test | 10 | 0.001632s | 0.001529s | 0.001591s | byte equality observed |
| natvis.test | 10 | 0.001195s | 0.001176s | 0.001173s | byte equality observed |
| no_exceptions.test | 10 | 0.001152s | 0.001235s | 0.001164s | byte equality observed |
| null_resource.test | 10 | 0.001173s | 0.001261s | 0.001165s | byte equality observed |
| object.test | 4 | 0.004593s | 0.004035s | 0.004328s | native test oracle; output varies |
| parse.test | 10 | 0.001629s | 0.001776s | 0.001633s | byte equality observed |
| parse_into.test | 6 | 0.002653s | 0.002796s | 0.002444s | native test oracle; output varies |
| parser.test | 10 | 0.001257s | 0.001364s | 0.001314s | byte equality observed |
| pilfer.test | 10 | 0.001111s | 0.001197s | 0.001132s | byte equality observed |
| pointer.test | 10 | 0.001330s | 0.001400s | 0.001351s | byte equality observed |
| result_for.test | 10 | 0.001115s | 0.001160s | 0.001148s | byte equality observed |
| serialize.test | 10 | 0.001173s | 0.001228s | 0.001215s | byte equality observed |
| serializer.test | 9 | 0.001872s | 0.001972s | 0.001898s | native test oracle; output varies |
| snippets.test | 10 | 0.001358s | 0.001378s | 0.001357s | byte equality observed |
| static_resource.test | 10 | 0.001238s | 0.001240s | 0.001220s | byte equality observed |
| storage_ptr.test | 10 | 0.001227s | 0.001214s | 0.001196s | byte equality observed |
| stream_parser.test | 1 | 0.062739s | 0.078865s | 0.053975s | native test oracle; output varies |
| string.test | 8 | 0.002011s | 0.001827s | 0.001893s | native test oracle; output varies |
| string_view.test | 10 | 0.001164s | 0.001180s | 0.001119s | byte equality observed |
| utf8.test | 10 | 0.001152s | 0.001146s | 0.001130s | byte equality observed |
| value.test | 5 | 0.002420s | 0.002230s | 0.002692s | native test oracle; output varies |
| value_from.test | 10 | 0.001323s | 0.001321s | 0.001324s | byte equality observed |
| value_ref.test | 10 | 0.001245s | 0.001203s | 0.001219s | byte equality observed |
| value_stack.test | 10 | 0.001154s | 0.001193s | 0.001185s | byte equality observed |
| value_to.test | 7 | 0.002008s | 0.001978s | 0.002088s | native test oracle; output varies |
| visit.test | 10 | 0.001186s | 0.001177s | 0.001165s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
