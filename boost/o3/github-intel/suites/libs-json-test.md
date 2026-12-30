# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.157231 | 6.102403 | 5.295156 | 0.003093 | 0.002698 | 0.002674 |
| basic_parser.test | RUN | 8.389333 | 136.947313 | 82.231102 | 0.577453 | 0.240974 | 0.950709 |
| conversion.test | RUN | 0.798683 | 2.291492 | 2.665121 | 0.001607 | 0.001614 | 0.001448 |
| doc_background.test | RUN | 0.799638 | 2.315385 | 2.620742 | 0.001512 | 0.001686 | 0.001429 |
| doc_forward_conversion.test | RUN | 0.864208 | 2.691291 | 2.991430 | 0.001568 | 0.001593 | 0.001458 |
| doc_parsing.test | RUN | 0.833053 | 2.534047 | 2.771564 | 0.001853 | 0.001572 | 0.001509 |
| doc_quick_look.test | RUN | 1.150043 | 3.024924 | 3.671984 | 0.001794 | 0.001463 | 0.001468 |
| doc_serializing.test | RUN | 0.760327 | 2.224966 | 2.530281 | 0.001700 | 0.001384 | 0.001450 |
| doc_storage_ptr.test | RUN | 0.792230 | 2.319598 | 2.565924 | 0.001763 | 0.001626 | 0.001474 |
| doc_uses_allocator.test | RUN | 0.791251 | 2.175351 | 2.569086 | 0.001739 | 0.001537 | 0.001429 |
| doc_using_numbers.test | RUN | 0.835742 | 2.281579 | 2.800816 | 0.001740 | 0.001633 | 0.001446 |
| double.test | RUN | 0.923768 | 3.852898 | 3.415969 | 1.936398 | 1.705134 | 1.965726 |
| error.test | RUN | 0.678614 | 2.201064 | 2.111703 | 0.001871 | 0.001539 | 0.001494 |
| fwd.test | RUN | 0.756408 | 2.265449 | 2.531459 | 0.001770 | 0.001662 | 0.001476 |
| json.test | RUN | 0.814933 | 2.601467 | 2.983680 | 0.001768 | 0.001602 | 0.001448 |
| kind.test | RUN | 0.608496 | 2.061324 | 2.088744 | 0.001692 | 0.001607 | 0.001548 |
| memory_resource.test | RUN | 0.831243 | 2.652063 | 2.774878 | 0.001700 | 0.001532 | 0.001563 |
| monotonic_resource.test | RUN | 0.763035 | 2.519013 | 2.570836 | 0.002634 | 0.002518 | 0.002476 |
| natvis.test | RUN | 0.753333 | 2.385711 | 2.588657 | 0.001556 | 0.001512 | 0.001569 |
| null_resource.test | RUN | 0.632716 | 2.067555 | 2.148873 | 0.002041 | 0.001644 | 0.001600 |
| object.test | RUN | 1.320479 | 7.273199 | 6.005696 | 0.008687 | 0.007088 | 0.007182 |
| parse.test | RUN | 0.848310 | 3.621756 | 3.107106 | 0.002470 | 0.002500 | 0.002176 |
| parser.test | RUN | 0.802371 | 3.116098 | 2.906009 | 0.001850 | 0.001881 | 0.001742 |
| pilfer.test | RUN | 0.421183 | 1.403638 | 1.401244 | 0.001672 | 0.001578 | 0.001427 |
| pointer.test | RUN | 0.940747 | 4.180282 | 3.664127 | 0.002003 | 0.001912 | 0.001821 |
| result_for.test | RUN | 0.775041 | 2.500548 | 2.689710 | 0.001649 | 0.001582 | 0.001516 |
| serialize.test | RUN | 0.773694 | 2.580405 | 2.597564 | 0.001757 | 0.001716 | 0.001494 |
| serializer.test | RUN | 1.245069 | 7.466333 | 6.214988 | 0.003174 | 0.002911 | 0.002756 |
| snippets.test | RUN | 2.078705 | 10.357813 | 8.605605 | 0.002175 | 0.001890 | 0.001730 |
| static_resource.test | RUN | 0.759630 | 2.394042 | 2.547493 | 0.001809 | 0.001792 | 0.001682 |
| storage_ptr.test | RUN | 0.787179 | 2.514581 | 2.743059 | 0.001804 | 0.001832 | 0.001588 |
| stream_parser.test | RUN | 0.991932 | 4.696197 | 3.981058 | 0.137545 | 0.144937 | 0.113373 |
| string.test | RUN | 1.725096 | 11.218323 | 9.280874 | 0.002977 | 0.002342 | 0.002796 |
| string_view.test | RUN | 0.461082 | 1.496967 | 1.510966 | 0.001700 | 0.001619 | 0.001565 |
| value.test | RUN | 1.796121 | 12.035126 | 7.813975 | 0.003814 | 0.003502 | 0.003593 |
| value_from.test | RUN | 1.548332 | 7.184906 | 6.946576 | 0.001962 | 0.001818 | 0.001800 |
| value_stack.test | RUN | 0.803952 | 2.169471 | 2.529583 | 0.001672 | 0.001674 | 0.001484 |
| value_to.test | RUN | 3.635707 | 22.161614 | 16.881659 | 0.003222 | 0.003051 | 0.003073 |
| value_ref.test | RUN | 0.867529 | 3.338974 | 3.212374 | 0.001723 | 0.001796 | 0.001468 |
| utf8.test | RUN | 0.637830 | 2.136930 | 2.186134 | 0.001670 | 0.001729 | 0.001537 |
| visit.test | RUN | 0.857552 | 3.395281 | 3.029019 | 0.001606 | 0.001729 | 0.001565 |
| d2s_intrinsics_test.test | RUN | 0.641323 | 1.992062 | 2.042473 | 0.001728 | 0.001669 | 0.001442 |
| d2s_table_test.test | RUN | 0.647073 | 2.210349 | 2.228858 | 0.001707 | 0.001657 | 0.001587 |
| d2s_test.test | RUN | 0.695699 | 2.707594 | 2.515985 | 0.001824 | 0.001733 | 0.001614 |
| parse_into.test | RUN | 23.633032 | 172.766054 | 103.943470 | 0.002666 | 0.002626 | 0.002396 |
| limits.test | RUN | 2.638571 | 15.946828 | 11.910385 | 0.002106 | 0.001911 | 0.001817 |
| header_only.test | RUN | 1.754040 | 12.233450 | 8.317669 | 0.001667 | 0.001599 | 0.001611 |
| no_exceptions.test | RUN | 2.485158 | 14.042985 | 10.906033 | 0.001702 | 0.001681 | 0.001571 |
| intrusive_macros.test | RUN | 2.067006 | 13.357638 | 9.447937 | 0.001834 | 0.001572 | 0.001470 |
| _gdb-printers.test | RUN | 0.346361 | 0.929138 | 1.202573 | 0.207423 | 0.342720 | 0.219717 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.924× | 0.930×, 0.918× | 1.013× |
| clang | 1.123× | 1.108×, 1.138× | 0.979× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001742s | 0.001535s | 0.001715s | native test oracle; output varies |
| basic_parser.test | 1 | 0.334724s | 0.261635s | 0.567744s | native test oracle; output varies |
| conversion.test | 10 | 0.000869s | 0.000871s | 0.000909s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000873s | 0.000866s | 0.000906s | byte equality observed |
| d2s_table_test.test | 10 | 0.000929s | 0.000902s | 0.000930s | byte equality observed |
| d2s_test.test | 10 | 0.000932s | 0.000943s | 0.000958s | byte equality observed |
| doc_background.test | 10 | 0.000906s | 0.000884s | 0.000912s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000948s | 0.000926s | 0.000960s | byte equality observed |
| doc_parsing.test | 10 | 0.000960s | 0.000941s | 0.000950s | byte equality observed |
| doc_quick_look.test | 10 | 0.000953s | 0.000913s | 0.000942s | byte equality observed |
| doc_serializing.test | 10 | 0.000932s | 0.000911s | 0.000906s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000933s | 0.000928s | 0.000926s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000946s | 0.000880s | 0.000908s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000931s | 0.000890s | 0.000927s | byte equality observed |
| double.test | 1 | 1.196446s | 1.139353s | 1.184575s | native test oracle; output varies |
| error.test | 10 | 0.000977s | 0.000969s | 0.000998s | byte equality observed |
| fwd.test | 10 | 0.000912s | 0.000925s | 0.000913s | byte equality observed |
| header_only.test | 10 | 0.000906s | 0.000902s | 0.000892s | byte equality observed |
| intrusive_macros.test | 10 | 0.000951s | 0.000963s | 0.000942s | byte equality observed |
| json.test | 10 | 0.000929s | 0.000938s | 0.000926s | byte equality observed |
| kind.test | 10 | 0.000948s | 0.000946s | 0.000935s | byte equality observed |
| limits.test | 10 | 0.001123s | 0.001104s | 0.001124s | byte equality observed |
| memory_resource.test | 10 | 0.000939s | 0.000938s | 0.000948s | byte equality observed |
| monotonic_resource.test | 8 | 0.001565s | 0.001540s | 0.001555s | native test oracle; output varies |
| natvis.test | 10 | 0.000955s | 0.000939s | 0.000947s | byte equality observed |
| no_exceptions.test | 10 | 0.000929s | 0.000938s | 0.000924s | byte equality observed |
| null_resource.test | 10 | 0.000966s | 0.000953s | 0.000937s | byte equality observed |
| object.test | 5 | 0.004546s | 0.003601s | 0.004312s | native test oracle; output varies |
| parse.test | 10 | 0.001350s | 0.001332s | 0.001333s | byte equality observed |
| parse_into.test | 8 | 0.002059s | 0.002080s | 0.002017s | native test oracle; output varies |
| parser.test | 10 | 0.001052s | 0.001046s | 0.001048s | byte equality observed |
| pilfer.test | 10 | 0.000920s | 0.000917s | 0.000884s | byte equality observed |
| pointer.test | 10 | 0.001116s | 0.001104s | 0.001091s | byte equality observed |
| result_for.test | 10 | 0.000916s | 0.000916s | 0.000887s | byte equality observed |
| serialize.test | 10 | 0.000972s | 0.000968s | 0.000924s | byte equality observed |
| serializer.test | 10 | 0.001680s | 0.001685s | 0.001671s | native test oracle; output varies |
| snippets.test | 10 | 0.001113s | 0.001090s | 0.001086s | byte equality observed |
| static_resource.test | 10 | 0.000996s | 0.000963s | 0.000959s | byte equality observed |
| storage_ptr.test | 10 | 0.000972s | 0.000965s | 0.000934s | byte equality observed |
| stream_parser.test | 1 | 0.068926s | 0.075016s | 0.058061s | native test oracle; output varies |
| string.test | 10 | 0.001640s | 0.001394s | 0.001647s | native test oracle; output varies |
| string_view.test | 10 | 0.000913s | 0.000891s | 0.000899s | byte equality observed |
| utf8.test | 10 | 0.000922s | 0.000900s | 0.000917s | byte equality observed |
| value.test | 8 | 0.002160s | 0.001991s | 0.002526s | native test oracle; output varies |
| value_from.test | 10 | 0.001086s | 0.001062s | 0.001098s | byte equality observed |
| value_ref.test | 10 | 0.000979s | 0.000956s | 0.000992s | byte equality observed |
| value_stack.test | 10 | 0.000965s | 0.000932s | 0.000953s | byte equality observed |
| value_to.test | 10 | 0.001757s | 0.001763s | 0.001801s | native test oracle; output varies |
| visit.test | 10 | 0.000951s | 0.000926s | 0.000945s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
