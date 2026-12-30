# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.784602 | 4.434654 | 3.720884 | 0.001530 | 0.002118 | 0.002149 |
| basic_parser.test | RUN | 6.045327 | 113.593474 | 64.955053 | 0.348233 | 0.180805 | 0.545236 |
| conversion.test | RUN | 0.531032 | 1.659821 | 1.835084 | 0.001140 | 0.001344 | 0.001442 |
| doc_background.test | RUN | 0.535024 | 1.594216 | 1.812900 | 0.001218 | 0.001439 | 0.001294 |
| doc_forward_conversion.test | RUN | 0.599840 | 1.899868 | 2.050592 | 0.001603 | 0.001552 | 0.001378 |
| doc_parsing.test | RUN | 0.558565 | 1.753125 | 1.861227 | 0.001340 | 0.001466 | 0.001523 |
| doc_quick_look.test | RUN | 0.755210 | 2.156939 | 2.528563 | 0.001232 | 0.001342 | 0.001304 |
| doc_serializing.test | RUN | 0.521255 | 1.568919 | 1.729092 | 0.001523 | 0.001211 | 0.001275 |
| doc_storage_ptr.test | RUN | 0.505810 | 1.609193 | 1.749790 | 0.001276 | 0.001801 | 0.001451 |
| doc_uses_allocator.test | RUN | 0.564193 | 1.563027 | 1.748905 | 0.001577 | 0.001336 | 0.001366 |
| doc_using_numbers.test | RUN | 0.567185 | 1.625810 | 1.886978 | 0.001460 | 0.001556 | 0.001363 |
| double.test | RUN | 0.644924 | 2.792204 | 2.208023 | 1.266055 | 1.215674 | 1.297128 |
| error.test | RUN | 0.468404 | 1.587104 | 1.448094 | 0.001204 | 0.001233 | 0.001266 |
| fwd.test | RUN | 0.520639 | 1.507780 | 1.674054 | 0.001209 | 0.001222 | 0.001262 |
| json.test | RUN | 0.533348 | 1.780980 | 1.999927 | 0.001196 | 0.001536 | 0.001449 |
| kind.test | RUN | 0.400077 | 1.421599 | 1.387689 | 0.001270 | 0.001449 | 0.001580 |
| memory_resource.test | RUN | 0.573489 | 1.898848 | 1.894247 | 0.001338 | 0.001408 | 0.001512 |
| monotonic_resource.test | RUN | 0.514190 | 1.774614 | 1.814370 | 0.001779 | 0.001820 | 0.001854 |
| natvis.test | RUN | 0.517708 | 1.712567 | 1.775499 | 0.001307 | 0.001306 | 0.001460 |
| null_resource.test | RUN | 0.428614 | 1.458249 | 1.431463 | 0.001397 | 0.001367 | 0.001532 |
| object.test | RUN | 0.903328 | 5.165951 | 4.540079 | 0.005576 | 0.004725 | 0.005386 |
| parse.test | RUN | 0.549063 | 2.592327 | 2.035225 | 0.001884 | 0.002063 | 0.002142 |
| parser.test | RUN | 0.536847 | 2.217600 | 1.948436 | 0.001390 | 0.001406 | 0.001570 |
| pilfer.test | RUN | 0.284449 | 1.002143 | 0.929522 | 0.001412 | 0.001587 | 0.001461 |
| pointer.test | RUN | 0.646603 | 3.007064 | 2.552611 | 0.001674 | 0.001766 | 0.001606 |
| result_for.test | RUN | 0.516317 | 1.766058 | 1.862955 | 0.001196 | 0.001352 | 0.001348 |
| serialize.test | RUN | 0.530946 | 1.830595 | 1.835137 | 0.001425 | 0.001566 | 0.001392 |
| serializer.test | RUN | 0.876721 | 5.366294 | 4.182796 | 0.002256 | 0.002599 | 0.002189 |
| snippets.test | RUN | 1.488352 | 7.635439 | 6.369265 | 0.001823 | 0.001498 | 0.001590 |
| static_resource.test | RUN | 0.500431 | 1.667682 | 1.684688 | 0.001230 | 0.001671 | 0.001311 |
| storage_ptr.test | RUN | 0.523986 | 1.764665 | 1.877990 | 0.001334 | 0.001547 | 0.001489 |
| stream_parser.test | RUN | 0.670516 | 3.319775 | 2.674675 | 0.079800 | 0.070363 | 0.072936 |
| string.test | RUN | 1.244683 | 8.576684 | 6.845250 | 0.002278 | 0.002304 | 0.002280 |
| string_view.test | RUN | 0.310150 | 1.167631 | 0.993640 | 0.001350 | 0.001398 | 0.001349 |
| value.test | RUN | 1.242467 | 8.892640 | 5.634496 | 0.002758 | 0.002649 | 0.003267 |
| value_from.test | RUN | 1.125197 | 5.672580 | 4.871707 | 0.001525 | 0.001397 | 0.001645 |
| value_stack.test | RUN | 0.504401 | 1.611009 | 1.721293 | 0.001345 | 0.001394 | 0.001367 |
| value_to.test | RUN | 2.644287 | 16.981902 | 12.680263 | 0.002490 | 0.002222 | 0.002438 |
| value_ref.test | RUN | 0.585448 | 2.265015 | 2.205147 | 0.001302 | 0.001642 | 0.001436 |
| utf8.test | RUN | 0.423728 | 1.492543 | 1.384740 | 0.001219 | 0.001337 | 0.001272 |
| visit.test | RUN | 0.570542 | 2.360064 | 2.033268 | 0.001492 | 0.001434 | 0.001404 |
| d2s_intrinsics_test.test | RUN | 0.422916 | 1.364054 | 1.434754 | 0.001261 | 0.001394 | 0.001328 |
| d2s_table_test.test | RUN | 0.426674 | 1.542429 | 1.484954 | 0.001292 | 0.001496 | 0.001549 |
| d2s_test.test | RUN | 0.464105 | 1.928380 | 1.695161 | 0.001394 | 0.001510 | 0.001474 |
| parse_into.test | RUN | 18.611224 | 142.247991 | 83.301372 | 0.002588 | 0.002679 | 0.002372 |
| limits.test | RUN | 1.883092 | 12.193446 | 8.402863 | 0.001550 | 0.001773 | 0.001665 |
| header_only.test | RUN | 1.261222 | 9.271840 | 6.074265 | 0.001243 | 0.001210 | 0.001484 |
| no_exceptions.test | RUN | 1.774023 | 10.271082 | 7.721380 | 0.001273 | 0.001404 | 0.001400 |
| intrusive_macros.test | RUN | 1.499700 | 10.083189 | 6.978809 | 0.001217 | 0.001367 | 0.001312 |
| _gdb-printers.test | RUN | 0.232925 | 0.686897 | 0.836644 | 0.150491 | 0.272054 | 0.176806 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.908× | 0.905×, 0.910× | 0.995× |
| clang | 1.138× | 1.133×, 1.143× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001366s | 0.001222s | 0.001289s | byte equality observed |
| basic_parser.test | 1 | 0.242053s | 0.190248s | 0.431366s | native test oracle; output varies |
| conversion.test | 10 | 0.000713s | 0.000720s | 0.000727s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000719s | 0.000709s | 0.000719s | byte equality observed |
| d2s_table_test.test | 10 | 0.000748s | 0.000732s | 0.000738s | byte equality observed |
| d2s_test.test | 10 | 0.000769s | 0.000766s | 0.000758s | byte equality observed |
| doc_background.test | 10 | 0.000752s | 0.000711s | 0.000719s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000757s | 0.000742s | 0.000749s | byte equality observed |
| doc_parsing.test | 10 | 0.000775s | 0.000757s | 0.000752s | byte equality observed |
| doc_quick_look.test | 10 | 0.000742s | 0.000732s | 0.000730s | byte equality observed |
| doc_serializing.test | 10 | 0.000753s | 0.000710s | 0.000718s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000749s | 0.000729s | 0.000740s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000749s | 0.000710s | 0.000726s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000745s | 0.000713s | 0.000725s | byte equality observed |
| double.test | 1 | 0.861966s | 0.802310s | 0.863598s | native test oracle; output varies |
| error.test | 10 | 0.000823s | 0.000812s | 0.000840s | byte equality observed |
| fwd.test | 10 | 0.000732s | 0.000754s | 0.000746s | byte equality observed |
| header_only.test | 10 | 0.000733s | 0.000733s | 0.000726s | byte equality observed |
| intrusive_macros.test | 10 | 0.000763s | 0.000767s | 0.000785s | byte equality observed |
| json.test | 10 | 0.000752s | 0.000751s | 0.000758s | byte equality observed |
| kind.test | 10 | 0.000775s | 0.000775s | 0.000767s | byte equality observed |
| limits.test | 10 | 0.000917s | 0.000905s | 0.000898s | byte equality observed |
| memory_resource.test | 10 | 0.000751s | 0.000774s | 0.000771s | byte equality observed |
| monotonic_resource.test | 10 | 0.001147s | 0.001127s | 0.001135s | byte equality observed |
| natvis.test | 10 | 0.000762s | 0.000776s | 0.000773s | byte equality observed |
| no_exceptions.test | 10 | 0.000755s | 0.000746s | 0.000756s | byte equality observed |
| null_resource.test | 10 | 0.000784s | 0.000788s | 0.000779s | byte equality observed |
| object.test | 6 | 0.003464s | 0.002818s | 0.003297s | native test oracle; output varies |
| parse.test | 10 | 0.001085s | 0.001085s | 0.001074s | byte equality observed |
| parse_into.test | 8 | 0.001848s | 0.001730s | 0.001687s | native test oracle; output varies |
| parser.test | 10 | 0.000840s | 0.000849s | 0.000864s | byte equality observed |
| pilfer.test | 10 | 0.000718s | 0.000746s | 0.000726s | byte equality observed |
| pointer.test | 10 | 0.000896s | 0.000889s | 0.000891s | byte equality observed |
| result_for.test | 10 | 0.000749s | 0.000764s | 0.000739s | byte equality observed |
| serialize.test | 10 | 0.000778s | 0.000800s | 0.000745s | byte equality observed |
| serializer.test | 10 | 0.001345s | 0.001346s | 0.001328s | byte equality observed |
| snippets.test | 10 | 0.000895s | 0.000897s | 0.000871s | byte equality observed |
| static_resource.test | 10 | 0.000802s | 0.000797s | 0.000789s | byte equality observed |
| storage_ptr.test | 10 | 0.000773s | 0.000780s | 0.000759s | byte equality observed |
| stream_parser.test | 1 | 0.044510s | 0.040127s | 0.042861s | native test oracle; output varies |
| string.test | 10 | 0.001319s | 0.001150s | 0.001298s | byte equality observed |
| string_view.test | 10 | 0.000730s | 0.000757s | 0.000732s | byte equality observed |
| utf8.test | 10 | 0.000732s | 0.000732s | 0.000742s | byte equality observed |
| value.test | 9 | 0.001668s | 0.001585s | 0.001949s | native test oracle; output varies |
| value_from.test | 10 | 0.000872s | 0.000884s | 0.000863s | byte equality observed |
| value_ref.test | 10 | 0.000785s | 0.000804s | 0.000791s | byte equality observed |
| value_stack.test | 10 | 0.000776s | 0.000784s | 0.000777s | byte equality observed |
| value_to.test | 10 | 0.001395s | 0.001433s | 0.001416s | byte equality observed |
| visit.test | 10 | 0.000781s | 0.000769s | 0.000755s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
