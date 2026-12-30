# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.338081 | 0.720748 | 0.975634 | 0.000644 | 0.000712 | 0.001632 |
| test_uuid.test | RUN | 0.208616 | 0.623029 | 0.691245 | 0.001628 | 0.001580 | 0.001797 |
| test_uuid_no_simd.test | RUN | 0.202370 | 0.574385 | 0.649163 | 0.001824 | 0.001268 | 0.001372 |
| test_uuid_2.test | RUN | 0.150542 | 0.439633 | 0.475602 | 0.001515 | 0.001532 | 0.001367 |
| test_uuid_3.test | RUN | 0.123721 | 0.319308 | 0.395644 | 0.001571 | 0.001582 | 0.001238 |
| test_alignment.test | RUN | 0.115570 | 0.264064 | 0.331547 | 0.001680 | 0.001402 | 0.001700 |
| test_alignment_2.test | RUN | 0.113731 | 0.255785 | 0.348646 | 0.001715 | 0.001298 | 0.001420 |
| test_attribute_packed.test | RUN | 0.112469 | 0.273685 | 0.336736 | 0.001720 | 0.001393 | 0.001434 |
| test_pragma_pack.test | RUN | 0.115015 | 0.280217 | 0.346756 | 0.001508 | 0.001540 | 0.001231 |
| test_data.test | RUN | 0.136838 | 0.490856 | 0.483556 | 0.001642 | 0.001616 | 0.001593 |
| test_comparison.test | RUN | 0.201539 | 0.580147 | 0.673849 | 0.001700 | 0.001786 | 0.001175 |
| test_comparison_no_simd.test | RUN | 0.194067 | 0.646967 | 0.590048 | 0.001564 | 0.001342 | 0.001369 |
| test_io.test | RUN | 0.262266 | 1.128580 | 0.995923 | 0.001792 | 0.001730 | 0.001568 |
| test_io_no_simd.test | RUN | 0.249581 | 1.102652 | 0.926381 | 0.001490 | 0.001585 | 0.001669 |
| test_io_2.test | RUN | 0.195985 | 1.131205 | 0.702905 | 0.001582 | 0.001586 | 0.001388 |
| test_io_2_no_simd.test | RUN | 0.179297 | 1.066890 | 0.659193 | 0.001780 | 0.001881 | 0.001571 |
| test_to_chars.test | RUN | 0.177782 | 0.721462 | 0.664681 | 0.001725 | 0.001806 | 0.001516 |
| test_to_chars_no_simd.test | RUN | 0.167329 | 0.721501 | 0.628175 | 0.001789 | 0.001662 | 0.001616 |
| test_to_chars_2.test | RUN | 0.217918 | 1.324432 | 0.769945 | 0.001632 | 0.001600 | 0.001286 |
| test_to_chars_2_no_simd.test | RUN | 0.219974 | 1.389008 | 0.703599 | 0.001561 | 0.001449 | 0.001452 |
| test_to_chars_3.test | RUN | 0.144732 | 0.467981 | 0.478912 | 0.001691 | 0.001578 | 0.001332 |
| test_from_chars.test | RUN | 0.159418 | 0.676052 | 0.538886 | 0.001683 | 0.001464 | 0.001465 |
| test_from_chars_no_simd.test | RUN | 0.135009 | 0.531426 | 0.447881 | 0.001465 | 0.001491 | 0.001393 |
| test_from_chars_2.test | RUN | 0.155484 | 0.621013 | 0.518125 | 0.001448 | 0.001370 | 0.001239 |
| test_from_chars_2_no_simd.test | RUN | 0.130555 | 0.482964 | 0.438157 | 0.001455 | 0.001443 | 0.001348 |
| test_uuid_from_string.test | RUN | 0.188398 | 0.692141 | 0.618023 | 0.001650 | 0.001468 | 0.001645 |
| test_uuid_from_string_2.test | RUN | 0.166996 | 0.633514 | 0.536887 | 0.001611 | 0.001792 | 0.001394 |
| test_uuid_from_string_3.test | RUN | 0.166123 | 0.632176 | 0.554820 | 0.001563 | 0.001722 | 0.001688 |
| test_uuid_clock.test | RUN | 0.105339 | 0.266636 | 0.325828 | 0.001366 | 0.001705 | 0.001316 |
| test_nil_generator.test | RUN | 0.121259 | 0.307994 | 0.378940 | 0.001580 | 0.001601 | 0.001570 |
| test_string_generator.test | RUN | 0.152914 | 0.508411 | 0.503852 | 0.001629 | 0.001862 | 0.001575 |
| test_string_generator_2.test | RUN | 0.170750 | 0.729076 | 0.590929 | 0.001467 | 0.001268 | 0.001550 |
| test_random_generator.test | RUN | 0.268839 | 1.384512 | 0.901295 | 0.056040 | 0.059580 | 0.059398 |
| test_random_generator_2.test | RUN | 0.190498 | 0.552472 | 0.591531 | 0.001466 | 0.001678 | 0.001363 |
| test_name_generator.test | RUN | 0.177683 | 1.744813 | 0.640126 | 0.001372 | 0.001588 | 0.001317 |
| test_namespaces.test | RUN | 0.136889 | 0.379360 | 0.444518 | 0.001429 | 0.001709 | 0.001566 |
| test_name_generator_md5.test | RUN | 0.174846 | 0.852309 | 0.635204 | 0.001211 | 0.001722 | 0.001740 |
| test_name_generator_sha1.test | RUN | 0.167769 | 2.548806 | 0.647489 | 0.001647 | 0.001681 | 0.001520 |
| test_time_generator.test | RUN | 0.181086 | 0.530440 | 0.575737 | 0.001381 | 0.001745 | 0.001322 |
| test_time_generator_v1.test | RUN | 0.205821 | 0.582046 | 0.670510 | 0.001871 | 0.002258 | 0.002168 |
| test_time_generator_v1_2.test | RUN | 0.198075 | 0.585820 | 0.623769 | 0.001706 | 0.001974 | 0.002018 |
| test_time_generator_v1_3.test | RUN | 0.213214 | 0.587017 | 0.697238 | 0.003706 | 0.004135 | 0.003168 |
| test_time_generator_v6.test | RUN | 0.205778 | 0.585960 | 0.670482 | 0.001736 | 0.002170 | 0.001884 |
| test_time_generator_v6_2.test | RUN | 0.203177 | 0.556920 | 0.630694 | 0.001616 | 0.001688 | 0.001970 |
| test_time_generator_v6_3.test | RUN | 0.214601 | 0.604689 | 0.710151 | 0.003589 | 0.003375 | 0.004324 |
| test_time_generator_v7.test | RUN | 0.191187 | 0.605703 | 0.643072 | 0.001982 | 0.002047 | 0.001893 |
| test_time_generator_v7_2.test | RUN | 0.180792 | 0.506279 | 0.593566 | 0.001622 | 0.001763 | 0.001703 |
| test_time_generator_v7_3.test | RUN | 0.188765 | 0.658164 | 0.602346 | 0.030388 | 0.029989 | 0.030176 |
| test_serialization.test | RUN | 0.331538 | 1.016213 | 1.094127 | 0.001915 | 0.001786 | 0.001702 |
| test_tagging.test | RUN | 0.186594 | 0.620888 | 0.588919 | 0.001632 | 0.001418 | 0.001698 |
| test_uuid_class.test | RUN | 0.193126 | 0.533696 | 0.630963 | 0.001518 | 0.001526 | 0.001567 |
| test_uuid_in_map.test | RUN | 0.212519 | 0.633069 | 0.688106 | 0.001386 | 0.001740 | 0.001692 |
| test_hash.test | RUN | 0.221932 | 0.563978 | 0.634554 | 0.001583 | 0.001800 | 0.001728 |
| test_hash_value.test | RUN | 0.153882 | 0.393755 | 0.488646 | 0.004393 | 0.003940 | 0.004072 |
| test_std_unordered.test | RUN | 0.207605 | 0.640397 | 0.672068 | 0.001625 | 0.001782 | 0.001700 |
| test_boost_unordered.test | RUN | 0.286667 | 0.832054 | 0.848852 | 0.001549 | 0.001617 | 0.001534 |
| test_detail_md5.test | RUN | 0.130784 | 0.398454 | 0.459502 | 0.001468 | 0.001545 | 0.001682 |
| test_detail_sha1.test | RUN | 0.126474 | 0.510479 | 0.433419 | 0.007695 | 0.007141 | 0.006766 |
| test_detail_endian.test | RUN | 0.100605 | 0.287564 | 0.314875 | 0.001453 | 0.001628 | 0.001620 |
| test_detail_chacha20.test | RUN | 0.108147 | 0.365846 | 0.336889 | 0.001712 | 0.001491 | 0.001495 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.091928 | 0.214643 | 0.241829 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.093648 | 0.205954 | 0.257337 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.160909 | 0.417395 | 0.474113 | 0.001633 | 0.001711 | 0.001488 |
| test_bench_random.test | RUN | 0.187424 | 0.524103 | 0.602004 | 0.312340 | 0.312168 | 0.311974 |
| test_entropy_error.test | RUN | 0.094689 | 0.247839 | 0.281516 | 0.001484 | 0.001517 | 0.001290 |
| test_detail_random_provider.test | RUN | 0.174772 | 0.396065 | 0.480675 | 0.003234 | 0.003054 | 0.002834 |
| test_constants.test | RUN | 0.136417 | 0.391094 | 0.417115 | 0.001311 | 0.001391 | 0.001298 |
| test_uuid_cx.test | COMPILE | 0.080213 | 0.187533 | 0.212538 | — | — | — |
| test_uuid_cx2.test | RUN | 0.128168 | 0.428685 | 0.471690 | 0.001547 | 0.001520 | 0.001157 |
| test_uuid_cx3.test | RUN | 0.130700 | 0.338581 | 0.426606 | 0.001380 | 0.001600 | 0.001153 |
| test_uuid_cx3_no_simd.test | RUN | 0.119129 | 0.327305 | 0.382296 | 0.001428 | 0.001287 | 0.001404 |
| test_hash_value_cx.test | RUN | 0.121573 | 0.310972 | 0.376625 | 0.001692 | 0.001380 | 0.001014 |
| test_string_generator_cx.test | RUN | 0.138299 | 0.389330 | 0.433064 | 0.001558 | 0.001466 | 0.001508 |
| test_string_generator_cx2.test | RUN | 0.179288 | 0.478068 | 0.484027 | 0.001539 | 0.001657 | 0.001445 |
| test_constants_cx.test | RUN | 0.116030 | 0.261416 | 0.342150 | 0.001527 | 0.001600 | 0.001333 |
| test_from_chars_cx.test | RUN | 0.152535 | 0.499466 | 0.464232 | 0.001681 | 0.001507 | 0.001197 |
| test_from_chars_cx2.test | RUN | 0.155355 | 0.621967 | 0.502431 | 0.001504 | 0.001464 | 0.001443 |
| test_to_chars_cx.test | RUN | 0.159010 | 0.581221 | 0.552841 | 0.001604 | 0.001213 | 0.001147 |
| test_uuid_from_string_cx.test | RUN | 0.165942 | 0.586251 | 0.516687 | 0.001321 | 0.001069 | 0.001092 |
| quick.test | RUN | 0.168932 | 0.496755 | 0.532410 | 0.001158 | 0.001209 | 0.000985 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.998×, 0.985× | 1.003× |
| clang | 1.004× | 1.006×, 1.002× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000901s | 0.000885s | 0.000908s | byte equality observed |
| test_alignment.test | 10 | 0.000897s | 0.000880s | 0.000900s | byte equality observed |
| test_alignment_2.test | 10 | 0.000906s | 0.000872s | 0.000898s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000859s | 0.000833s | 0.000903s | byte equality observed |
| test_bench_random.test | 1 | 0.322968s | 0.322866s | 0.322914s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001437s | 0.001423s | 0.001454s | byte equality observed |
| test_comparison.test | 10 | 0.000902s | 0.000861s | 0.000901s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000888s | 0.000854s | 0.000881s | byte equality observed |
| test_constants.test | 10 | 0.000869s | 0.000839s | 0.000853s | byte equality observed |
| test_constants_cx.test | 10 | 0.000850s | 0.000808s | 0.000842s | byte equality observed |
| test_data.test | 10 | 0.000870s | 0.000833s | 0.000884s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000865s | 0.000834s | 0.000867s | byte equality observed |
| test_detail_endian.test | 10 | 0.000866s | 0.000831s | 0.000870s | byte equality observed |
| test_detail_md5.test | 10 | 0.000895s | 0.000856s | 0.000890s | byte equality observed |
| test_detail_random_provider.test | 8 | 0.002450s | 0.002413s | 0.002447s | byte equality observed |
| test_detail_sha1.test | 3 | 0.005187s | 0.005683s | 0.004238s | byte equality observed |
| test_entropy_error.test | 10 | 0.000907s | 0.000848s | 0.000896s | byte equality observed |
| test_from_chars.test | 10 | 0.000883s | 0.000836s | 0.000885s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000886s | 0.000836s | 0.000898s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000889s | 0.000836s | 0.000896s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000878s | 0.000842s | 0.000875s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000891s | 0.000851s | 0.000874s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000896s | 0.000853s | 0.000895s | byte equality observed |
| test_hash.test | 10 | 0.001433s | 0.001399s | 0.001419s | byte equality observed |
| test_hash_value.test | 7 | 0.002905s | 0.002877s | 0.002904s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000906s | 0.000858s | 0.000883s | byte equality observed |
| test_include1.test | 10 | 0.000431s | 0.000385s | 0.000847s | byte equality observed |
| test_io.test | 10 | 0.000977s | 0.000923s | 0.000937s | byte equality observed |
| test_io_2.test | 10 | 0.001008s | 0.001000s | 0.001001s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001005s | 0.001025s | 0.001021s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000961s | 0.000983s | 0.000976s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000923s | 0.000915s | 0.000940s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000952s | 0.000923s | 0.000929s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000920s | 0.000923s | 0.000959s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000958s | 0.000941s | 0.000939s | byte equality observed |
| test_namespaces.test | 10 | 0.000921s | 0.000911s | 0.000908s | byte equality observed |
| test_nil_generator.test | 10 | 0.000923s | 0.000899s | 0.000954s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000891s | 0.000916s | 0.000895s | byte equality observed |
| test_random_generator.test | 1 | 0.061503s | 0.061443s | 0.061569s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000877s | 0.000883s | 0.000887s | byte equality observed |
| test_serialization.test | 10 | 0.000962s | 0.000974s | 0.000962s | byte equality observed |
| test_std_unordered.test | 10 | 0.001463s | 0.001468s | 0.001464s | byte equality observed |
| test_string_generator.test | 10 | 0.000973s | 0.000948s | 0.000961s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000954s | 0.000952s | 0.000923s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000940s | 0.000961s | 0.000903s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000951s | 0.000946s | 0.000953s | byte equality observed |
| test_tagging.test | 10 | 0.000942s | 0.000948s | 0.000941s | byte equality observed |
| test_time_generator.test | 10 | 0.000944s | 0.000936s | 0.000995s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001258s | 0.001312s | 0.001410s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001118s | 0.001129s | 0.001222s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003340s | 0.003108s | 0.003255s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001260s | 0.001344s | 0.001448s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001141s | 0.001154s | 0.001239s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003296s | 0.003085s | 0.003171s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001137s | 0.001134s | 0.001377s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001302s | 0.001226s | 0.001358s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.031114s | 0.031411s | 0.031398s | byte equality observed |
| test_to_chars.test | 10 | 0.000922s | 0.000890s | 0.000981s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000923s | 0.000887s | 0.000985s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000948s | 0.000935s | 0.000987s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000964s | 0.000896s | 0.001001s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000939s | 0.000914s | 0.000989s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000976s | 0.000971s | 0.001018s | byte equality observed |
| test_uuid.test | 10 | 0.000968s | 0.000929s | 0.000982s | byte equality observed |
| test_uuid_2.test | 10 | 0.000960s | 0.000909s | 0.000991s | byte equality observed |
| test_uuid_3.test | 10 | 0.000917s | 0.000901s | 0.001007s | byte equality observed |
| test_uuid_class.test | 10 | 0.000954s | 0.000917s | 0.001019s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000964s | 0.000911s | 0.001021s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000974s | 0.000904s | 0.001014s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000975s | 0.000917s | 0.001004s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000964s | 0.000884s | 0.000998s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000992s | 0.000903s | 0.001016s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001156s | 0.001036s | 0.001225s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001060s | 0.000969s | 0.001097s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000994s | 0.000918s | 0.001017s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000987s | 0.000907s | 0.001025s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001006s | 0.000924s | 0.000999s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
