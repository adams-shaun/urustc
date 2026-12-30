# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.316996 | 0.791996 | 0.962936 | 0.000693 | 0.000800 | 0.001479 |
| test_uuid.test | RUN | 0.212694 | 0.629054 | 0.676027 | 0.001728 | 0.001760 | 0.001678 |
| test_uuid_no_simd.test | RUN | 0.194376 | 0.632604 | 0.634983 | 0.001588 | 0.001628 | 0.001409 |
| test_uuid_2.test | RUN | 0.141838 | 0.503285 | 0.473331 | 0.001434 | 0.001560 | 0.001601 |
| test_uuid_3.test | RUN | 0.120475 | 0.366502 | 0.382927 | 0.001597 | 0.001865 | 0.001357 |
| test_alignment.test | RUN | 0.109404 | 0.292634 | 0.345199 | 0.001628 | 0.001731 | 0.001639 |
| test_alignment_2.test | RUN | 0.113744 | 0.291760 | 0.332556 | 0.001444 | 0.001531 | 0.001402 |
| test_attribute_packed.test | RUN | 0.111364 | 0.287295 | 0.330298 | 0.001755 | 0.001654 | 0.001339 |
| test_pragma_pack.test | RUN | 0.111899 | 0.290850 | 0.349035 | 0.001786 | 0.001777 | 0.001158 |
| test_data.test | RUN | 0.140351 | 0.529473 | 0.484945 | 0.001812 | 0.001406 | 0.001616 |
| test_comparison.test | RUN | 0.204604 | 0.603423 | 0.645032 | 0.001691 | 0.001784 | 0.001453 |
| test_comparison_no_simd.test | RUN | 0.187292 | 0.706182 | 0.611562 | 0.001715 | 0.001619 | 0.001472 |
| test_io.test | RUN | 0.264667 | 1.195425 | 1.014322 | 0.001848 | 0.001876 | 0.001726 |
| test_io_no_simd.test | RUN | 0.248519 | 1.128272 | 0.982502 | 0.001459 | 0.001878 | 0.001700 |
| test_io_2.test | RUN | 0.199209 | 1.170558 | 0.719368 | 0.001641 | 0.001552 | 0.001687 |
| test_io_2_no_simd.test | RUN | 0.183207 | 1.103979 | 0.673331 | 0.001484 | 0.001784 | 0.001547 |
| test_to_chars.test | RUN | 0.172998 | 0.729090 | 0.661273 | 0.001764 | 0.001886 | 0.001712 |
| test_to_chars_no_simd.test | RUN | 0.205774 | 0.758684 | 0.656558 | 0.001618 | 0.001849 | 0.001826 |
| test_to_chars_2.test | RUN | 0.251127 | 1.377206 | 0.830848 | 0.001469 | 0.001604 | 0.001859 |
| test_to_chars_2_no_simd.test | RUN | 0.249751 | 1.452264 | 0.757551 | 0.001433 | 0.001474 | 0.001596 |
| test_to_chars_3.test | RUN | 0.145533 | 0.496940 | 0.490162 | 0.001600 | 0.001394 | 0.001537 |
| test_from_chars.test | RUN | 0.151150 | 0.687585 | 0.562501 | 0.001359 | 0.001660 | 0.001773 |
| test_from_chars_no_simd.test | RUN | 0.130977 | 0.551931 | 0.487169 | 0.001354 | 0.001442 | 0.001394 |
| test_from_chars_2.test | RUN | 0.147068 | 0.636240 | 0.538467 | 0.001306 | 0.001571 | 0.001359 |
| test_from_chars_2_no_simd.test | RUN | 0.126893 | 0.485651 | 0.458668 | 0.001401 | 0.001804 | 0.001333 |
| test_uuid_from_string.test | RUN | 0.176855 | 0.704775 | 0.678600 | 0.001479 | 0.001732 | 0.001694 |
| test_uuid_from_string_2.test | RUN | 0.160981 | 0.647757 | 0.566677 | 0.001609 | 0.001896 | 0.001756 |
| test_uuid_from_string_3.test | RUN | 0.161456 | 0.641378 | 0.570135 | 0.001277 | 0.001693 | 0.001722 |
| test_uuid_clock.test | RUN | 0.104836 | 0.265421 | 0.340462 | 0.001392 | 0.001718 | 0.001857 |
| test_nil_generator.test | RUN | 0.118914 | 0.324280 | 0.380211 | 0.001668 | 0.001570 | 0.001712 |
| test_string_generator.test | RUN | 0.149159 | 0.516374 | 0.550836 | 0.001554 | 0.001892 | 0.001744 |
| test_string_generator_2.test | RUN | 0.163962 | 0.733796 | 0.611762 | 0.001337 | 0.001544 | 0.001579 |
| test_random_generator.test | RUN | 0.260079 | 1.435426 | 0.902387 | 0.059093 | 0.058896 | 0.059520 |
| test_random_generator_2.test | RUN | 0.182381 | 0.550870 | 0.602004 | 0.001352 | 0.002324 | 0.001388 |
| test_name_generator.test | RUN | 0.168307 | 1.933985 | 0.672299 | 0.001276 | 0.001748 | 0.001790 |
| test_namespaces.test | RUN | 0.131124 | 0.435157 | 0.398469 | 0.001326 | 0.001929 | 0.001634 |
| test_name_generator_md5.test | RUN | 0.167088 | 0.906132 | 0.652487 | 0.001121 | 0.001676 | 0.001794 |
| test_name_generator_sha1.test | RUN | 0.162366 | 2.780147 | 0.634739 | 0.001540 | 0.001862 | 0.001685 |
| test_time_generator.test | RUN | 0.174328 | 0.564318 | 0.571757 | 0.001395 | 0.001834 | 0.001820 |
| test_time_generator_v1.test | RUN | 0.196581 | 0.636693 | 0.667961 | 0.001759 | 0.002091 | 0.002202 |
| test_time_generator_v1_2.test | RUN | 0.195809 | 0.603174 | 0.634088 | 0.001816 | 0.002274 | 0.002004 |
| test_time_generator_v1_3.test | RUN | 0.209634 | 0.618082 | 0.689141 | 0.007716 | 0.004198 | 0.003650 |
| test_time_generator_v6.test | RUN | 0.202876 | 0.622747 | 0.663574 | 0.003051 | 0.002092 | 0.001990 |
| test_time_generator_v6_2.test | RUN | 0.192283 | 0.589023 | 0.644157 | 0.001680 | 0.002148 | 0.002068 |
| test_time_generator_v6_3.test | RUN | 0.213917 | 0.642316 | 0.703979 | 0.003984 | 0.004566 | 0.004109 |
| test_time_generator_v7.test | RUN | 0.191506 | 0.644424 | 0.657883 | 0.001456 | 0.002078 | 0.001810 |
| test_time_generator_v7_2.test | RUN | 0.176398 | 0.553151 | 0.617365 | 0.001528 | 0.001908 | 0.001662 |
| test_time_generator_v7_3.test | RUN | 0.180433 | 0.708957 | 0.603819 | 0.030168 | 0.030576 | 0.030541 |
| test_serialization.test | RUN | 0.368722 | 1.094836 | 1.107079 | 0.001750 | 0.001728 | 0.001812 |
| test_tagging.test | RUN | 0.181196 | 0.713948 | 0.607885 | 0.001167 | 0.001701 | 0.001619 |
| test_uuid_class.test | RUN | 0.186054 | 0.639715 | 0.654611 | 0.001626 | 0.001425 | 0.001617 |
| test_uuid_in_map.test | RUN | 0.208035 | 0.719760 | 0.709082 | 0.001365 | 0.003433 | 0.001702 |
| test_hash.test | RUN | 0.210844 | 0.621478 | 0.646572 | 0.001336 | 0.002382 | 0.001542 |
| test_hash_value.test | RUN | 0.152581 | 0.445645 | 0.483831 | 0.004058 | 0.004452 | 0.003928 |
| test_std_unordered.test | RUN | 0.201228 | 0.699313 | 0.621429 | 0.001427 | 0.001919 | 0.001682 |
| test_boost_unordered.test | RUN | 0.287439 | 0.925780 | 0.808659 | 0.001580 | 0.001786 | 0.001348 |
| test_detail_md5.test | RUN | 0.132933 | 0.451355 | 0.458859 | 0.001424 | 0.001781 | 0.001434 |
| test_detail_sha1.test | RUN | 0.127002 | 0.551769 | 0.398815 | 0.007632 | 0.007549 | 0.006294 |
| test_detail_endian.test | RUN | 0.097283 | 0.320942 | 0.311255 | 0.001387 | 0.001696 | 0.001601 |
| test_detail_chacha20.test | RUN | 0.107289 | 0.389930 | 0.326498 | 0.001391 | 0.001645 | 0.001393 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.092184 | 0.222930 | 0.252652 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.089332 | 0.223205 | 0.241454 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.157314 | 0.453700 | 0.451272 | 0.003099 | 0.001840 | 0.001582 |
| test_bench_random.test | RUN | 0.183258 | 0.563115 | 0.654195 | 0.310681 | 0.312489 | 0.307798 |
| test_entropy_error.test | RUN | 0.089069 | 0.258405 | 0.309632 | 0.001622 | 0.001730 | 0.001476 |
| test_detail_random_provider.test | RUN | 0.171826 | 0.434572 | 0.534214 | 0.002920 | 0.003254 | 0.001393 |
| test_constants.test | RUN | 0.136760 | 0.416846 | 0.437257 | 0.001165 | 0.001870 | 0.001129 |
| test_uuid_cx.test | COMPILE | 0.066673 | 0.162888 | 0.165739 | — | — | — |
| test_uuid_cx2.test | RUN | 0.118590 | 0.469637 | 0.473685 | 0.001644 | 0.001389 | 0.001486 |
| test_uuid_cx3.test | RUN | 0.124135 | 0.360214 | 0.423338 | 0.001513 | 0.001599 | 0.001324 |
| test_uuid_cx3_no_simd.test | RUN | 0.114414 | 0.352044 | 0.378068 | 0.001326 | 0.001442 | 0.001287 |
| test_hash_value_cx.test | RUN | 0.119165 | 0.336485 | 0.377994 | 0.001554 | 0.001670 | 0.001310 |
| test_string_generator_cx.test | RUN | 0.120553 | 0.411568 | 0.440375 | 0.001581 | 0.001765 | 0.001664 |
| test_string_generator_cx2.test | RUN | 0.165572 | 0.488378 | 0.500787 | 0.001400 | 0.001499 | 0.001326 |
| test_constants_cx.test | RUN | 0.111364 | 0.280773 | 0.342935 | 0.001417 | 0.001784 | 0.001576 |
| test_from_chars_cx.test | RUN | 0.146175 | 0.551986 | 0.462996 | 0.001670 | 0.001843 | 0.001448 |
| test_from_chars_cx2.test | RUN | 0.147700 | 0.674189 | 0.539772 | 0.001566 | 0.001589 | 0.001588 |
| test_to_chars_cx.test | RUN | 0.152088 | 0.630758 | 0.572854 | 0.001630 | 0.001534 | 0.001641 |
| test_uuid_from_string_cx.test | RUN | 0.164039 | 0.645951 | 0.563883 | 0.001208 | 0.001488 | 0.000972 |
| quick.test | RUN | 0.132335 | 0.501440 | 0.570049 | 0.001121 | 0.001335 | 0.001171 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.042× | 1.019×, 1.065× | 1.001× |
| clang | 1.085×† | 1.165×, 1.006× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000877s | 0.000898s | 0.000905s | byte equality observed |
| test_alignment.test | 10 | 0.000878s | 0.000907s | 0.000903s | byte equality observed |
| test_alignment_2.test | 10 | 0.000871s | 0.000933s | 0.000972s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000855s | 0.000886s | 0.000950s | byte equality observed |
| test_bench_random.test | 1 | 0.322449s | 0.321304s | 0.322648s | native test oracle; output varies |
| test_boost_unordered.test | 9 | 0.001432s | 0.001452s | 0.001451s | byte equality observed |
| test_comparison.test | 10 | 0.000876s | 0.000904s | 0.000932s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000874s | 0.000900s | 0.000908s | byte equality observed |
| test_constants.test | 10 | 0.000874s | 0.000872s | 0.000957s | byte equality observed |
| test_constants_cx.test | 10 | 0.000834s | 0.000872s | 0.000861s | byte equality observed |
| test_data.test | 10 | 0.000848s | 0.000874s | 0.000893s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000860s | 0.000898s | 0.000869s | byte equality observed |
| test_detail_endian.test | 10 | 0.000871s | 0.000872s | 0.000915s | byte equality observed |
| test_detail_md5.test | 10 | 0.000884s | 0.000884s | 0.000960s | byte equality observed |
| test_detail_random_provider.test | 7 | 0.002459s | 0.002492s | 0.002530s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005179s | 0.005865s | 0.004459s | byte equality observed |
| test_entropy_error.test | 10 | 0.000903s | 0.000927s | 0.000975s | byte equality observed |
| test_from_chars.test | 10 | 0.000880s | 0.000940s | 0.000922s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000875s | 0.000923s | 0.000969s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000885s | 0.000895s | 0.000927s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000871s | 0.000925s | 0.000954s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000871s | 0.000937s | 0.001007s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000881s | 0.000930s | 0.000967s | byte equality observed |
| test_hash.test | 10 | 0.001421s | 0.001265s | 0.001506s | byte equality observed |
| test_hash_value.test | 6 | 0.002892s | 0.003199s | 0.003167s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000876s | 0.000931s | 0.000929s | byte equality observed |
| test_include1.test | 10 | 0.000431s | 0.000454s | 0.000926s | byte equality observed |
| test_io.test | 10 | 0.000981s | 0.001034s | 0.001003s | byte equality observed |
| test_io_2.test | 10 | 0.000990s | 0.001107s | 0.001056s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000980s | 0.001087s | 0.001041s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000958s | 0.001052s | 0.001057s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000904s | 0.000948s | 0.000954s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000932s | 0.000989s | 0.000984s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000916s | 0.000994s | 0.001007s | byte equality observed |
| test_name_generator_sha1.test | 9 | 0.000909s | 0.000971s | 0.001033s | byte equality observed |
| test_namespaces.test | 10 | 0.000893s | 0.000959s | 0.001005s | byte equality observed |
| test_nil_generator.test | 10 | 0.000894s | 0.000939s | 0.000968s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000863s | 0.000925s | 0.000987s | byte equality observed |
| test_random_generator.test | 1 | 0.061511s | 0.061873s | 0.062853s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000869s | 0.000941s | 0.001001s | byte equality observed |
| test_serialization.test | 10 | 0.000934s | 0.001027s | 0.001077s | byte equality observed |
| test_std_unordered.test | 10 | 0.001458s | 0.001595s | 0.001550s | byte equality observed |
| test_string_generator.test | 10 | 0.000948s | 0.001044s | 0.001068s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000917s | 0.001017s | 0.001000s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000920s | 0.000985s | 0.000989s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000903s | 0.001006s | 0.000980s | byte equality observed |
| test_tagging.test | 9 | 0.000932s | 0.001115s | 0.001504s | byte equality observed |
| test_time_generator.test | 10 | 0.000938s | 0.001070s | 0.001180s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001236s | 0.001513s | 0.001498s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001119s | 0.001264s | 0.001268s | byte equality observed |
| test_time_generator_v1_3.test | 7 | 0.003208s | 0.003189s | 0.003188s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001263s | 0.001485s | 0.001493s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001151s | 0.001297s | 0.001278s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003247s | 0.003267s | 0.003313s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001154s | 0.001507s | 0.001585s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001179s | 0.001389s | 0.001409s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.030901s | 0.031822s | 0.032283s | byte equality observed |
| test_to_chars.test | 10 | 0.000950s | 0.001044s | 0.001045s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000946s | 0.001038s | 0.001010s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000969s | 0.001039s | 0.001010s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000953s | 0.001058s | 0.001013s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000969s | 0.001035s | 0.001011s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000995s | 0.001070s | 0.001065s | byte equality observed |
| test_uuid.test | 10 | 0.000942s | 0.001054s | 0.000982s | byte equality observed |
| test_uuid_2.test | 10 | 0.000971s | 0.001024s | 0.001012s | byte equality observed |
| test_uuid_3.test | 10 | 0.000962s | 0.001005s | 0.000990s | byte equality observed |
| test_uuid_class.test | 10 | 0.001019s | 0.001050s | 0.001009s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000962s | 0.001031s | 0.000971s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000986s | 0.001027s | 0.000987s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000964s | 0.001032s | 0.000994s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000966s | 0.001042s | 0.000990s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001002s | 0.001042s | 0.001042s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001177s | 0.001236s | 0.001248s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001050s | 0.001098s | 0.001078s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000987s | 0.001038s | 0.001007s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000985s | 0.001052s | 0.001044s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000981s | 0.001019s | 0.001005s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
