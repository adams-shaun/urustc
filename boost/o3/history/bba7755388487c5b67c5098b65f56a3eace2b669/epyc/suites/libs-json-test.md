# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.268910 | 6.500376 | 6.932918 | 0.003294 | 0.003357 | 0.003793 |
| basic_parser.test | RUN | 8.097363 | 143.551333 | 103.312293 | 0.693748 | 0.273067 | 1.084795 |
| conversion.test | RUN | 0.961144 | 2.474463 | 3.556198 | 0.002197 | 0.002125 | 0.002262 |
| doc_background.test | RUN | 0.914550 | 2.514438 | 3.613411 | 0.002186 | 0.002240 | 0.002186 |
| doc_forward_conversion.test | RUN | 0.946216 | 2.909678 | 4.063118 | 0.002350 | 0.002220 | 0.002346 |
| doc_parsing.test | RUN | 0.958569 | 2.643791 | 3.786388 | 0.002186 | 0.002124 | 0.002328 |
| doc_quick_look.test | RUN | 1.229282 | 3.237867 | 5.052724 | 0.002236 | 0.001956 | 0.002126 |
| doc_serializing.test | RUN | 0.857168 | 2.325768 | 3.429006 | 0.002082 | 0.001872 | 0.002012 |
| doc_storage_ptr.test | RUN | 0.856187 | 2.379393 | 3.419376 | 0.002123 | 0.002043 | 0.002172 |
| doc_uses_allocator.test | RUN | 0.849687 | 2.279578 | 3.435825 | 0.002146 | 0.002037 | 0.002204 |
| doc_using_numbers.test | RUN | 0.927968 | 2.524718 | 3.749051 | 0.001945 | 0.002143 | 0.002298 |
| double.test | RUN | 1.013735 | 4.130965 | 4.583470 | 1.937488 | 2.006209 | 2.141384 |
| error.test | RUN | 0.709179 | 2.225996 | 2.777665 | 0.002049 | 0.002005 | 0.002034 |
| fwd.test | RUN | 0.852465 | 2.345741 | 3.213556 | 0.002142 | 0.001905 | 0.002099 |
| json.test | RUN | 0.933867 | 2.694319 | 4.083517 | 0.001953 | 0.002192 | 0.002185 |
| kind.test | RUN | 0.715874 | 2.077534 | 2.722131 | 0.002194 | 0.002254 | 0.002270 |
| memory_resource.test | RUN | 0.933077 | 2.947156 | 3.638994 | 0.001939 | 0.002309 | 0.002191 |
| monotonic_resource.test | RUN | 0.819152 | 2.617269 | 3.336558 | 0.003283 | 0.002934 | 0.002779 |
| natvis.test | RUN | 0.845410 | 2.544416 | 3.654591 | 0.002290 | 0.002178 | 0.002301 |
| null_resource.test | RUN | 0.726765 | 2.253036 | 2.653626 | 0.002009 | 0.002188 | 0.002372 |
| object.test | RUN | 1.479987 | 7.571503 | 7.400418 | 0.010033 | 0.007352 | 0.007612 |
| parse.test | RUN | 0.976542 | 3.930474 | 4.127474 | 0.002821 | 0.002954 | 0.003124 |
| parser.test | RUN | 0.929849 | 3.265265 | 3.879546 | 0.002474 | 0.002402 | 0.002476 |
| pilfer.test | RUN | 0.475725 | 1.442277 | 1.528426 | 0.002052 | 0.001887 | 0.001912 |
| pointer.test | RUN | 1.068165 | 4.492715 | 4.946875 | 0.002459 | 0.002320 | 0.002311 |
| result_for.test | RUN | 0.887244 | 2.745253 | 3.406031 | 0.001708 | 0.002116 | 0.002158 |
| serialize.test | RUN | 0.934540 | 2.866150 | 3.648602 | 0.002292 | 0.002333 | 0.002548 |
| serializer.test | RUN | 1.417597 | 7.660694 | 7.591798 | 0.003405 | 0.003249 | 0.003691 |
| snippets.test | RUN | 2.292859 | 11.112565 | 10.807672 | 0.002476 | 0.002460 | 0.002437 |
| static_resource.test | RUN | 0.890083 | 2.604465 | 3.462014 | 0.002323 | 0.002281 | 0.002324 |
| storage_ptr.test | RUN | 0.907557 | 2.562399 | 3.656642 | 0.002084 | 0.002074 | 0.002230 |
| stream_parser.test | RUN | 1.087620 | 4.730322 | 5.081256 | 0.136031 | 0.173639 | 0.110427 |
| string.test | RUN | 1.936450 | 10.774063 | 10.993347 | 0.004469 | 0.002650 | 0.003724 |
| string_view.test | RUN | 0.552627 | 1.671627 | 1.761600 | 0.001903 | 0.002177 | 0.001979 |
| value.test | RUN | 1.824350 | 13.189172 | 10.326486 | 0.004677 | 0.004489 | 0.004738 |
| value_from.test | RUN | 1.801145 | 7.207059 | 8.472896 | 0.002454 | 0.002281 | 0.002082 |
| value_stack.test | RUN | 0.886078 | 2.416811 | 3.242872 | 0.001627 | 0.002022 | 0.002242 |
| value_to.test | RUN | 3.926123 | 22.900835 | 22.582626 | 0.003438 | 0.003517 | 0.003932 |
| value_ref.test | RUN | 0.989647 | 3.482202 | 4.105111 | 0.002228 | 0.002382 | 0.002222 |
| utf8.test | RUN | 0.742125 | 2.297197 | 2.944358 | 0.002178 | 0.002099 | 0.002165 |
| visit.test | RUN | 1.006122 | 3.362387 | 3.898940 | 0.001925 | 0.002007 | 0.001906 |
| d2s_intrinsics_test.test | RUN | 0.720463 | 2.035658 | 2.708509 | 0.001956 | 0.002228 | 0.001968 |
| d2s_table_test.test | RUN | 0.724354 | 2.363289 | 2.598134 | 0.002006 | 0.001953 | 0.002220 |
| d2s_test.test | RUN | 0.795874 | 2.825177 | 3.184871 | 0.002290 | 0.002218 | 0.001968 |
| parse_into.test | RUN | 24.440157 | 183.736164 | 123.019591 | 0.003205 | 0.003240 | 0.003063 |
| limits.test | RUN | 3.103353 | 16.738598 | 13.789937 | 0.002680 | 0.002444 | 0.002760 |
| header_only.test | RUN | 1.910227 | 12.623240 | 9.340249 | 0.002230 | 0.002006 | 0.001811 |
| no_exceptions.test | RUN | 2.805002 | 14.033886 | 13.982175 | 0.002264 | 0.002247 | 0.002084 |
| intrusive_macros.test | RUN | 2.316329 | 14.069729 | 11.097648 | 0.002142 | 0.002056 | 0.002116 |
| _gdb-printers.test | RUN | 0.417093 | 1.053067 | 1.526961 | 0.235853 | 0.288929 | 0.263433 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.932× | 0.930×, 0.934× | 0.981× |
| clang | 1.128× | 1.137×, 1.119× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 8 | 0.002040s | 0.001791s | 0.001996s | native test oracle; output varies |
| basic_parser.test | 1 | 0.400948s | 0.298902s | 0.646393s | native test oracle; output varies |
| conversion.test | 10 | 0.001164s | 0.001139s | 0.001165s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001149s | 0.001138s | 0.001161s | byte equality observed |
| d2s_table_test.test | 10 | 0.001190s | 0.001154s | 0.001187s | byte equality observed |
| d2s_test.test | 10 | 0.001246s | 0.001215s | 0.001229s | byte equality observed |
| doc_background.test | 10 | 0.001189s | 0.001139s | 0.001171s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001213s | 0.001197s | 0.001200s | byte equality observed |
| doc_parsing.test | 10 | 0.001237s | 0.001192s | 0.001214s | byte equality observed |
| doc_quick_look.test | 10 | 0.001212s | 0.001185s | 0.001171s | byte equality observed |
| doc_serializing.test | 10 | 0.001202s | 0.001158s | 0.001171s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001196s | 0.001179s | 0.001203s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001201s | 0.001156s | 0.001164s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001210s | 0.001133s | 0.001147s | byte equality observed |
| double.test | 1 | 1.199301s | 1.173726s | 1.195089s | native test oracle; output varies |
| error.test | 10 | 0.001283s | 0.001241s | 0.001267s | byte equality observed |
| fwd.test | 10 | 0.001144s | 0.001137s | 0.001154s | byte equality observed |
| header_only.test | 10 | 0.001120s | 0.001112s | 0.001122s | byte equality observed |
| intrusive_macros.test | 10 | 0.001186s | 0.001154s | 0.001174s | byte equality observed |
| json.test | 10 | 0.001169s | 0.001144s | 0.001194s | byte equality observed |
| kind.test | 10 | 0.001194s | 0.001175s | 0.001204s | byte equality observed |
| limits.test | 10 | 0.001391s | 0.001344s | 0.001396s | byte equality observed |
| memory_resource.test | 10 | 0.001193s | 0.001161s | 0.001213s | byte equality observed |
| monotonic_resource.test | 10 | 0.001778s | 0.001522s | 0.001691s | byte equality observed |
| natvis.test | 10 | 0.001209s | 0.001176s | 0.001224s | byte equality observed |
| no_exceptions.test | 10 | 0.001207s | 0.001180s | 0.001203s | byte equality observed |
| null_resource.test | 10 | 0.001232s | 0.001210s | 0.001258s | byte equality observed |
| object.test | 4 | 0.004934s | 0.004058s | 0.004911s | native test oracle; output varies |
| parse.test | 9 | 0.001687s | 0.001638s | 0.001756s | byte equality observed |
| parse_into.test | 6 | 0.002779s | 0.002561s | 0.002671s | native test oracle; output varies |
| parser.test | 10 | 0.001334s | 0.001303s | 0.001356s | byte equality observed |
| pilfer.test | 10 | 0.001149s | 0.001149s | 0.001160s | byte equality observed |
| pointer.test | 10 | 0.001389s | 0.001356s | 0.001384s | byte equality observed |
| result_for.test | 10 | 0.001169s | 0.001150s | 0.001156s | byte equality observed |
| serialize.test | 10 | 0.001215s | 0.001202s | 0.001211s | byte equality observed |
| serializer.test | 9 | 0.001975s | 0.001940s | 0.001985s | native test oracle; output varies |
| snippets.test | 10 | 0.001390s | 0.001374s | 0.001374s | byte equality observed |
| static_resource.test | 10 | 0.001268s | 0.001220s | 0.001214s | byte equality observed |
| storage_ptr.test | 10 | 0.001212s | 0.001211s | 0.001194s | byte equality observed |
| stream_parser.test | 1 | 0.081321s | 0.078242s | 0.057062s | native test oracle; output varies |
| string.test | 8 | 0.002083s | 0.001730s | 0.002070s | native test oracle; output varies |
| string_view.test | 10 | 0.001178s | 0.001154s | 0.001169s | byte equality observed |
| utf8.test | 10 | 0.001188s | 0.001152s | 0.001150s | byte equality observed |
| value.test | 7 | 0.002611s | 0.002429s | 0.002916s | native test oracle; output varies |
| value_from.test | 10 | 0.001380s | 0.001340s | 0.001353s | byte equality observed |
| value_ref.test | 10 | 0.001245s | 0.001214s | 0.001232s | byte equality observed |
| value_stack.test | 10 | 0.001214s | 0.001231s | 0.001219s | byte equality observed |
| value_to.test | 8 | 0.002120s | 0.002103s | 0.002157s | native test oracle; output varies |
| visit.test | 10 | 0.001229s | 0.001210s | 0.001211s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
