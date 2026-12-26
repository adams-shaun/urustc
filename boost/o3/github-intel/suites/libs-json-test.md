# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.807802 | 4.402808 | 3.640045 | 0.002132 | 0.001739 | 0.001844 |
| basic_parser.test | RUN | 5.856594 | 105.877187 | 61.960863 | 0.335765 | 0.181374 | 0.579398 |
| conversion.test | RUN | 0.538710 | 1.581188 | 1.799739 | 0.001103 | 0.001282 | 0.001166 |
| doc_background.test | RUN | 0.548046 | 1.579253 | 1.755883 | 0.001385 | 0.001196 | 0.001013 |
| doc_forward_conversion.test | RUN | 0.574571 | 1.863005 | 1.991346 | 0.001386 | 0.001286 | 0.001144 |
| doc_parsing.test | RUN | 0.593554 | 1.743153 | 1.832914 | 0.001447 | 0.001339 | 0.001345 |
| doc_quick_look.test | RUN | 0.761863 | 2.081693 | 2.491382 | 0.001470 | 0.001192 | 0.001352 |
| doc_serializing.test | RUN | 0.530393 | 1.533255 | 1.684385 | 0.001356 | 0.001300 | 0.001088 |
| doc_storage_ptr.test | RUN | 0.521636 | 1.605865 | 1.733058 | 0.001394 | 0.001282 | 0.001407 |
| doc_uses_allocator.test | RUN | 0.538678 | 1.537865 | 1.708877 | 0.001384 | 0.001383 | 0.001308 |
| doc_using_numbers.test | RUN | 0.590896 | 1.615510 | 1.862879 | 0.001474 | 0.001318 | 0.001496 |
| double.test | RUN | 0.615751 | 2.765215 | 2.280930 | 1.259736 | 1.164027 | 1.280501 |
| error.test | RUN | 0.450819 | 1.542273 | 1.302172 | 0.001348 | 0.001532 | 0.001173 |
| fwd.test | RUN | 0.510824 | 1.597587 | 1.845692 | 0.001215 | 0.001368 | 0.001137 |
| json.test | RUN | 0.528767 | 1.847840 | 1.985520 | 0.001381 | 0.001447 | 0.001208 |
| kind.test | RUN | 0.412042 | 1.413123 | 1.390503 | 0.001513 | 0.001439 | 0.001468 |
| memory_resource.test | RUN | 0.570536 | 1.850270 | 1.924710 | 0.001517 | 0.001457 | 0.001285 |
| monotonic_resource.test | RUN | 0.524273 | 1.767380 | 1.764992 | 0.001977 | 0.001912 | 0.001808 |
| natvis.test | RUN | 0.535238 | 1.671687 | 1.760774 | 0.001290 | 0.001428 | 0.001353 |
| null_resource.test | RUN | 0.414472 | 1.390496 | 1.435704 | 0.001285 | 0.001375 | 0.001271 |
| object.test | RUN | 0.948040 | 5.193709 | 4.218756 | 0.005381 | 0.004552 | 0.005130 |
| parse.test | RUN | 0.583854 | 2.582224 | 2.119392 | 0.001921 | 0.001934 | 0.001978 |
| parser.test | RUN | 0.559200 | 2.174905 | 1.962150 | 0.001369 | 0.001509 | 0.001479 |
| pilfer.test | RUN | 0.291385 | 0.988402 | 0.946791 | 0.001223 | 0.001194 | 0.001304 |
| pointer.test | RUN | 0.661001 | 2.973144 | 2.481550 | 0.001531 | 0.001520 | 0.001441 |
| result_for.test | RUN | 0.526886 | 1.741872 | 1.853039 | 0.001242 | 0.001600 | 0.001295 |
| serialize.test | RUN | 0.527821 | 1.821353 | 1.844489 | 0.001534 | 0.001474 | 0.001320 |
| serializer.test | RUN | 0.914807 | 5.281593 | 4.102695 | 0.002166 | 0.002361 | 0.002132 |
| snippets.test | RUN | 1.512917 | 7.754205 | 6.296365 | 0.001614 | 0.001564 | 0.001557 |
| static_resource.test | RUN | 0.519547 | 1.607675 | 1.716168 | 0.001394 | 0.001497 | 0.001350 |
| storage_ptr.test | RUN | 0.544071 | 1.762232 | 1.832504 | 0.001360 | 0.001611 | 0.001331 |
| stream_parser.test | RUN | 0.686183 | 3.295246 | 2.590001 | 0.078019 | 0.069983 | 0.066413 |
| string.test | RUN | 1.337404 | 8.276197 | 6.732852 | 0.002462 | 0.002159 | 0.002138 |
| string_view.test | RUN | 0.322986 | 1.041930 | 0.993541 | 0.001285 | 0.001297 | 0.001371 |
| value.test | RUN | 1.181059 | 8.897320 | 5.506906 | 0.003172 | 0.002463 | 0.003048 |
| value_from.test | RUN | 1.144206 | 5.266800 | 4.725291 | 0.001642 | 0.001448 | 0.001386 |
| value_stack.test | RUN | 0.521315 | 1.587298 | 1.710161 | 0.001576 | 0.001439 | 0.001400 |
| value_to.test | RUN | 2.723951 | 16.414761 | 12.430364 | 0.002530 | 0.002608 | 0.002156 |
| value_ref.test | RUN | 0.601808 | 2.237280 | 2.090222 | 0.001431 | 0.001823 | 0.001297 |
| utf8.test | RUN | 0.438241 | 1.622854 | 1.441215 | 0.001354 | 0.001276 | 0.001218 |
| visit.test | RUN | 0.611047 | 2.299048 | 2.011748 | 0.001360 | 0.001386 | 0.001324 |
| d2s_intrinsics_test.test | RUN | 0.434574 | 1.382554 | 1.417380 | 0.001527 | 0.001487 | 0.001122 |
| d2s_table_test.test | RUN | 0.449108 | 1.596454 | 1.444511 | 0.001535 | 0.001408 | 0.001225 |
| d2s_test.test | RUN | 0.481498 | 1.877135 | 1.730346 | 0.001504 | 0.001511 | 0.001527 |
| parse_into.test | RUN | 19.636434 | 136.576960 | 82.823133 | 0.002665 | 0.002440 | 0.002422 |
| limits.test | RUN | 2.022300 | 12.560455 | 7.995128 | 0.001710 | 0.001478 | 0.001639 |
| header_only.test | RUN | 1.336633 | 8.907242 | 5.957878 | 0.001286 | 0.001432 | 0.001249 |
| no_exceptions.test | RUN | 1.862864 | 10.068985 | 7.663476 | 0.001508 | 0.001504 | 0.001322 |
| intrusive_macros.test | RUN | 1.598887 | 9.852247 | 6.507948 | 0.001422 | 0.001296 | 0.001300 |
| _gdb-printers.test | RUN | 0.243234 | 0.690197 | 0.838204 | 0.159625 | 0.251023 | 0.170708 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.927× | 0.923×, 0.930× | 0.997× |
| clang | 1.177× | 1.174×, 1.180× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001350s | 0.001204s | 0.001303s | byte equality observed |
| basic_parser.test | 1 | 0.240136s | 0.188771s | 0.431635s | native test oracle; output varies |
| conversion.test | 10 | 0.000728s | 0.000731s | 0.000720s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000736s | 0.000714s | 0.000719s | byte equality observed |
| d2s_table_test.test | 10 | 0.000750s | 0.000742s | 0.000735s | byte equality observed |
| d2s_test.test | 10 | 0.000776s | 0.000770s | 0.000764s | byte equality observed |
| doc_background.test | 10 | 0.000734s | 0.000724s | 0.000717s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000763s | 0.000753s | 0.000744s | byte equality observed |
| doc_parsing.test | 10 | 0.000775s | 0.000766s | 0.000752s | byte equality observed |
| doc_quick_look.test | 10 | 0.000748s | 0.000737s | 0.000735s | byte equality observed |
| doc_serializing.test | 10 | 0.000744s | 0.000727s | 0.000728s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000743s | 0.000747s | 0.000738s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000742s | 0.000726s | 0.000739s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000737s | 0.000717s | 0.000731s | byte equality observed |
| double.test | 1 | 0.844710s | 0.815828s | 0.863253s | native test oracle; output varies |
| error.test | 10 | 0.000825s | 0.000783s | 0.000867s | byte equality observed |
| fwd.test | 10 | 0.000758s | 0.000743s | 0.000755s | byte equality observed |
| header_only.test | 10 | 0.000744s | 0.000730s | 0.000725s | byte equality observed |
| intrusive_macros.test | 10 | 0.000762s | 0.000769s | 0.000758s | byte equality observed |
| json.test | 10 | 0.000760s | 0.000737s | 0.000770s | byte equality observed |
| kind.test | 10 | 0.000764s | 0.000763s | 0.000760s | byte equality observed |
| limits.test | 10 | 0.000909s | 0.000891s | 0.000898s | byte equality observed |
| memory_resource.test | 10 | 0.000760s | 0.000760s | 0.000780s | byte equality observed |
| monotonic_resource.test | 10 | 0.001157s | 0.001142s | 0.001124s | byte equality observed |
| natvis.test | 10 | 0.000781s | 0.000772s | 0.000781s | byte equality observed |
| no_exceptions.test | 10 | 0.000777s | 0.000749s | 0.000738s | byte equality observed |
| null_resource.test | 10 | 0.000787s | 0.000772s | 0.000794s | byte equality observed |
| object.test | 6 | 0.003340s | 0.002799s | 0.003290s | native test oracle; output varies |
| parse.test | 10 | 0.001077s | 0.001072s | 0.001089s | byte equality observed |
| parse_into.test | 9 | 0.001788s | 0.001736s | 0.001697s | native test oracle; output varies |
| parser.test | 10 | 0.000855s | 0.000836s | 0.000857s | byte equality observed |
| pilfer.test | 10 | 0.000744s | 0.000728s | 0.000746s | byte equality observed |
| pointer.test | 10 | 0.000904s | 0.000879s | 0.000893s | byte equality observed |
| result_for.test | 10 | 0.000755s | 0.000744s | 0.000753s | byte equality observed |
| serialize.test | 10 | 0.000779s | 0.000767s | 0.000783s | byte equality observed |
| serializer.test | 10 | 0.001339s | 0.001337s | 0.001343s | byte equality observed |
| snippets.test | 10 | 0.000897s | 0.000888s | 0.000908s | byte equality observed |
| static_resource.test | 10 | 0.000806s | 0.000788s | 0.000797s | byte equality observed |
| storage_ptr.test | 10 | 0.000791s | 0.000771s | 0.000766s | byte equality observed |
| stream_parser.test | 1 | 0.044115s | 0.040150s | 0.043678s | native test oracle; output varies |
| string.test | 10 | 0.001323s | 0.001130s | 0.001323s | byte equality observed |
| string_view.test | 10 | 0.000742s | 0.000744s | 0.000752s | byte equality observed |
| utf8.test | 10 | 0.000743s | 0.000729s | 0.000744s | byte equality observed |
| value.test | 10 | 0.001688s | 0.001564s | 0.001959s | native test oracle; output varies |
| value_from.test | 10 | 0.000880s | 0.000892s | 0.000879s | byte equality observed |
| value_ref.test | 10 | 0.000786s | 0.000797s | 0.000790s | byte equality observed |
| value_stack.test | 10 | 0.000774s | 0.000760s | 0.000771s | byte equality observed |
| value_to.test | 10 | 0.001397s | 0.001402s | 0.001414s | byte equality observed |
| visit.test | 10 | 0.000764s | 0.000752s | 0.000774s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
