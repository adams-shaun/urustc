# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.609426 | 1.290959 | 2.270468 | 0.000771 | 0.000777 | 0.002024 |
| test_uuid.test | RUN | 0.368691 | 1.049953 | 1.558576 | 0.002047 | 0.002044 | 0.002010 |
| test_uuid_no_simd.test | RUN | 0.344097 | 1.003087 | 1.351018 | 0.001834 | 0.001623 | 0.001710 |
| test_uuid_2.test | RUN | 0.261455 | 0.751209 | 1.003035 | 0.001796 | 0.001952 | 0.001558 |
| test_uuid_3.test | RUN | 0.212858 | 0.555720 | 0.817906 | 0.001933 | 0.001976 | 0.001702 |
| test_alignment.test | RUN | 0.198156 | 0.477105 | 0.725627 | 0.002112 | 0.001658 | 0.001888 |
| test_alignment_2.test | RUN | 0.205577 | 0.465597 | 0.741999 | 0.001866 | 0.001666 | 0.001912 |
| test_attribute_packed.test | RUN | 0.197910 | 0.479117 | 0.728878 | 0.001984 | 0.002139 | 0.001959 |
| test_pragma_pack.test | RUN | 0.215182 | 0.483532 | 0.776997 | 0.002004 | 0.002015 | 0.001955 |
| test_data.test | RUN | 0.243094 | 0.861414 | 1.062843 | 0.001849 | 0.002012 | 0.002074 |
| test_comparison.test | RUN | 0.333930 | 1.004824 | 1.465301 | 0.002170 | 0.002062 | 0.001990 |
| test_comparison_no_simd.test | RUN | 0.316479 | 1.153755 | 1.243636 | 0.001806 | 0.001953 | 0.001880 |
| test_io.test | RUN | 0.441301 | 1.843546 | 2.098275 | 0.002356 | 0.002052 | 0.002175 |
| test_io_no_simd.test | RUN | 0.418079 | 1.808359 | 1.955829 | 0.001829 | 0.002098 | 0.002218 |
| test_io_2.test | RUN | 0.328655 | 1.916520 | 1.453848 | 0.001773 | 0.001912 | 0.002238 |
| test_io_2_no_simd.test | RUN | 0.300044 | 1.806094 | 1.253775 | 0.002284 | 0.002004 | 0.002000 |
| test_to_chars.test | RUN | 0.287251 | 1.211874 | 1.321011 | 0.002195 | 0.002242 | 0.002166 |
| test_to_chars_no_simd.test | RUN | 0.281209 | 1.230636 | 1.281320 | 0.002128 | 0.002028 | 0.002152 |
| test_to_chars_2.test | RUN | 0.356342 | 2.160503 | 1.606706 | 0.001952 | 0.001886 | 0.001902 |
| test_to_chars_2_no_simd.test | RUN | 0.358002 | 2.315896 | 1.435393 | 0.001892 | 0.001739 | 0.002028 |
| test_to_chars_3.test | RUN | 0.246216 | 0.777657 | 1.009660 | 0.001776 | 0.001937 | 0.001915 |
| test_from_chars.test | RUN | 0.268472 | 1.141082 | 1.134690 | 0.001764 | 0.001894 | 0.002025 |
| test_from_chars_no_simd.test | RUN | 0.230902 | 0.921750 | 0.962153 | 0.001744 | 0.001832 | 0.001842 |
| test_from_chars_2.test | RUN | 0.262035 | 1.097571 | 1.131251 | 0.001936 | 0.002165 | 0.001894 |
| test_from_chars_2_no_simd.test | RUN | 0.222313 | 0.825087 | 0.878370 | 0.001590 | 0.001824 | 0.002068 |
| test_uuid_from_string.test | RUN | 0.307510 | 1.178860 | 1.290119 | 0.002094 | 0.001932 | 0.001794 |
| test_uuid_from_string_2.test | RUN | 0.277460 | 1.074080 | 1.104045 | 0.002042 | 0.002570 | 0.002210 |
| test_uuid_from_string_3.test | RUN | 0.278563 | 1.070437 | 1.145485 | 0.002118 | 0.001911 | 0.002254 |
| test_uuid_clock.test | RUN | 0.181188 | 0.438528 | 0.712488 | 0.001692 | 0.002168 | 0.001781 |
| test_nil_generator.test | RUN | 0.214876 | 0.549205 | 0.836619 | 0.001840 | 0.001912 | 0.001994 |
| test_string_generator.test | RUN | 0.260090 | 0.865525 | 1.091097 | 0.002176 | 0.002154 | 0.002254 |
| test_string_generator_2.test | RUN | 0.290455 | 1.212421 | 1.259971 | 0.001748 | 0.002038 | 0.002030 |
| test_random_generator.test | RUN | 0.467433 | 2.352037 | 1.919160 | 0.003201 | 0.003361 | 0.003470 |
| test_random_generator_2.test | RUN | 0.332575 | 0.895645 | 1.300413 | 0.001944 | 0.002044 | 0.002027 |
| test_name_generator.test | RUN | 0.300598 | 2.988350 | 1.369336 | 0.001784 | 0.001868 | 0.001766 |
| test_namespaces.test | RUN | 0.246277 | 0.642444 | 0.921629 | 0.001702 | 0.002020 | 0.001867 |
| test_name_generator_md5.test | RUN | 0.304846 | 1.444931 | 1.306736 | 0.001803 | 0.002056 | 0.001963 |
| test_name_generator_sha1.test | RUN | 0.294665 | 4.452701 | 1.277572 | 0.001938 | 0.001864 | 0.002017 |
| test_time_generator.test | RUN | 0.311332 | 0.903720 | 1.278420 | 0.001800 | 0.002091 | 0.001992 |
| test_time_generator_v1.test | RUN | 0.351964 | 1.008063 | 1.436237 | 0.002489 | 0.002679 | 0.002724 |
| test_time_generator_v1_2.test | RUN | 0.344577 | 0.941120 | 1.384882 | 0.002315 | 0.002395 | 0.002385 |
| test_time_generator_v1_3.test | RUN | 0.375379 | 0.989614 | 1.557301 | 0.005138 | 0.004264 | 0.004833 |
| test_time_generator_v6.test | RUN | 0.356974 | 0.982591 | 1.404267 | 0.002470 | 0.002773 | 0.002472 |
| test_time_generator_v6_2.test | RUN | 0.346968 | 0.959340 | 1.328273 | 0.002024 | 0.002390 | 0.002436 |
| test_time_generator_v6_3.test | RUN | 0.384804 | 0.986415 | 1.545595 | 0.004878 | 0.004923 | 0.005286 |
| test_time_generator_v7.test | RUN | 0.355785 | 1.037686 | 1.398390 | 0.002070 | 0.002421 | 0.002038 |
| test_time_generator_v7_2.test | RUN | 0.311420 | 0.887615 | 1.299272 | 0.001894 | 0.002140 | 0.002070 |
| test_time_generator_v7_3.test | RUN | 0.329760 | 1.133618 | 1.298710 | 0.002739 | 0.003033 | 0.003109 |
| test_serialization.test | RUN | 0.577244 | 1.676204 | 2.243622 | 0.002394 | 0.001982 | 0.002062 |
| test_tagging.test | RUN | 0.326586 | 1.062145 | 1.360655 | 0.001975 | 0.001855 | 0.001715 |
| test_uuid_class.test | RUN | 0.333907 | 0.953265 | 1.388910 | 0.001676 | 0.001883 | 0.002022 |
| test_uuid_in_map.test | RUN | 0.375211 | 1.073727 | 1.502688 | 0.002008 | 0.002056 | 0.001940 |
| test_hash.test | RUN | 0.383032 | 1.000245 | 1.428620 | 0.002102 | 0.002133 | 0.001913 |
| test_hash_value.test | RUN | 0.268341 | 0.686226 | 0.979753 | 0.006072 | 0.005914 | 0.006038 |
| test_std_unordered.test | RUN | 0.354663 | 1.108758 | 1.366335 | 0.002144 | 0.002080 | 0.001655 |
| test_boost_unordered.test | RUN | 0.494002 | 1.434136 | 1.860979 | 0.001986 | 0.001860 | 0.001721 |
| test_detail_md5.test | RUN | 0.239915 | 0.692360 | 0.995636 | 0.001662 | 0.001930 | 0.001919 |
| test_detail_sha1.test | RUN | 0.222912 | 0.890192 | 0.919055 | 0.013469 | 0.011205 | 0.011100 |
| test_detail_endian.test | RUN | 0.180848 | 0.499724 | 0.684467 | 0.001870 | 0.001902 | 0.001830 |
| test_detail_chacha20.test | RUN | 0.193146 | 0.632909 | 0.697407 | 0.001723 | 0.001745 | 0.001898 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.162958 | 0.349732 | 0.589699 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.166292 | 0.357619 | 0.617135 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.296086 | 0.726711 | 1.032904 | 0.002094 | 0.002076 | 0.001817 |
| test_bench_random.test | RUN | 0.322445 | 0.917710 | 1.343598 | 0.009049 | 0.008599 | 0.008389 |
| test_entropy_error.test | RUN | 0.158478 | 0.422804 | 0.582338 | 0.001833 | 0.002070 | 0.002052 |
| test_detail_random_provider.test | RUN | 0.305664 | 0.713585 | 1.208732 | 0.001916 | 0.001964 | 0.001866 |
| test_constants.test | RUN | 0.230422 | 0.657193 | 0.876081 | 0.001664 | 0.002043 | 0.002054 |
| test_uuid_cx.test | COMPILE | 0.136187 | 0.329370 | 0.499745 | — | — | — |
| test_uuid_cx2.test | RUN | 0.242557 | 0.731902 | 0.983946 | 0.001984 | 0.001728 | 0.001993 |
| test_uuid_cx3.test | RUN | 0.230537 | 0.582884 | 0.900010 | 0.001536 | 0.001703 | 0.001996 |
| test_uuid_cx3_no_simd.test | RUN | 0.203106 | 0.553230 | 0.772120 | 0.001844 | 0.001797 | 0.001838 |
| test_hash_value_cx.test | RUN | 0.217395 | 0.523975 | 0.814305 | 0.001409 | 0.001934 | 0.001990 |
| test_string_generator_cx.test | RUN | 0.229509 | 0.644965 | 0.913583 | 0.001951 | 0.001704 | 0.001740 |
| test_string_generator_cx2.test | RUN | 0.288628 | 0.786417 | 1.032576 | 0.001762 | 0.002084 | 0.001915 |
| test_constants_cx.test | RUN | 0.205103 | 0.477337 | 0.766249 | 0.002117 | 0.001830 | 0.001947 |
| test_from_chars_cx.test | RUN | 0.253372 | 0.867955 | 1.044000 | 0.001864 | 0.002114 | 0.001942 |
| test_from_chars_cx2.test | RUN | 0.271964 | 1.075797 | 1.107047 | 0.001909 | 0.001424 | 0.001883 |
| test_to_chars_cx.test | RUN | 0.266860 | 0.971941 | 1.137639 | 0.001947 | 0.002066 | 0.001342 |
| test_uuid_from_string_cx.test | RUN | 0.277950 | 1.010904 | 1.140033 | 0.001439 | 0.001458 | 0.001369 |
| quick.test | RUN | 0.292636 | 0.822258 | 1.078791 | 0.001396 | 0.001523 | 0.001378 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.984×, 0.988× | 1.003× |
| clang | 0.986× | 0.981×, 0.990× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001426s | 0.001406s | 0.001396s | byte equality observed |
| test_alignment.test | 10 | 0.001407s | 0.001428s | 0.001412s | byte equality observed |
| test_alignment_2.test | 9 | 0.001388s | 0.001399s | 0.001387s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001375s | 0.001400s | 0.001393s | byte equality observed |
| test_bench_random.test | 3 | 0.008126s | 0.008189s | 0.008146s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001416s | 0.001437s | 0.001439s | byte equality observed |
| test_comparison.test | 10 | 0.001426s | 0.001367s | 0.001421s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001464s | 0.001451s | 0.001456s | byte equality observed |
| test_constants.test | 10 | 0.001434s | 0.001419s | 0.001402s | byte equality observed |
| test_constants_cx.test | 10 | 0.001418s | 0.001376s | 0.001404s | byte equality observed |
| test_data.test | 10 | 0.001403s | 0.001429s | 0.001417s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001438s | 0.001446s | 0.001422s | byte equality observed |
| test_detail_endian.test | 10 | 0.001442s | 0.001368s | 0.001433s | byte equality observed |
| test_detail_md5.test | 10 | 0.001468s | 0.001444s | 0.001440s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001442s | 0.001421s | 0.001411s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012233s | 0.010420s | 0.010710s | byte equality observed |
| test_entropy_error.test | 10 | 0.001393s | 0.001361s | 0.001403s | byte equality observed |
| test_from_chars.test | 10 | 0.001388s | 0.001368s | 0.001403s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001390s | 0.001379s | 0.001375s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001428s | 0.001432s | 0.001406s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001402s | 0.001409s | 0.001399s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001393s | 0.001410s | 0.001421s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001418s | 0.001409s | 0.001412s | byte equality observed |
| test_hash.test | 10 | 0.001450s | 0.001420s | 0.001405s | byte equality observed |
| test_hash_value.test | 5 | 0.005415s | 0.005209s | 0.005306s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001389s | 0.001391s | 0.001382s | byte equality observed |
| test_include1.test | 10 | 0.000632s | 0.000632s | 0.001376s | byte equality observed |
| test_io.test | 10 | 0.001487s | 0.001494s | 0.001457s | byte equality observed |
| test_io_2.test | 10 | 0.001611s | 0.001594s | 0.001558s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001605s | 0.001604s | 0.001592s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001518s | 0.001524s | 0.001524s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001430s | 0.001458s | 0.001446s | native test oracle; output varies |
| test_name_generator.test | 9 | 0.001447s | 0.001454s | 0.001440s | byte equality observed |
| test_name_generator_md5.test | 9 | 0.001477s | 0.001485s | 0.001463s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001486s | 0.001497s | 0.001449s | byte equality observed |
| test_namespaces.test | 10 | 0.001436s | 0.001417s | 0.001397s | byte equality observed |
| test_nil_generator.test | 10 | 0.001418s | 0.001385s | 0.001368s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001406s | 0.001440s | 0.001425s | byte equality observed |
| test_random_generator.test | 8 | 0.002824s | 0.002803s | 0.002744s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001446s | 0.001471s | 0.001399s | byte equality observed |
| test_serialization.test | 10 | 0.001558s | 0.001529s | 0.001541s | byte equality observed |
| test_std_unordered.test | 10 | 0.001502s | 0.001549s | 0.001469s | byte equality observed |
| test_string_generator.test | 10 | 0.001577s | 0.001570s | 0.001550s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001467s | 0.001442s | 0.001400s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001428s | 0.001408s | 0.001439s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001441s | 0.001459s | 0.001433s | byte equality observed |
| test_tagging.test | 10 | 0.001439s | 0.001423s | 0.001413s | byte equality observed |
| test_time_generator.test | 10 | 0.001443s | 0.001438s | 0.001457s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.002006s | 0.002072s | 0.002112s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001776s | 0.001818s | 0.001774s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004558s | 0.004461s | 0.004674s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001978s | 0.002061s | 0.002091s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001744s | 0.001767s | 0.001789s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004762s | 0.004500s | 0.004553s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001780s | 0.001772s | 0.001761s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001539s | 0.001485s | 0.001477s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002430s | 0.002440s | 0.002446s | byte equality observed |
| test_to_chars.test | 10 | 0.001512s | 0.001510s | 0.001453s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001440s | 0.001432s | 0.001441s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001466s | 0.001466s | 0.001472s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001430s | 0.001440s | 0.001419s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001440s | 0.001452s | 0.001446s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001486s | 0.001509s | 0.001480s | byte equality observed |
| test_uuid.test | 10 | 0.001419s | 0.001440s | 0.001446s | byte equality observed |
| test_uuid_2.test | 10 | 0.001438s | 0.001426s | 0.001406s | byte equality observed |
| test_uuid_3.test | 10 | 0.001419s | 0.001437s | 0.001397s | byte equality observed |
| test_uuid_class.test | 10 | 0.001448s | 0.001430s | 0.001471s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001407s | 0.001422s | 0.001478s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001420s | 0.001424s | 0.001432s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001421s | 0.001433s | 0.001426s | byte equality observed |
| test_uuid_cx3_no_simd.test | 9 | 0.001436s | 0.001389s | 0.001399s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001465s | 0.001408s | 0.001418s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001811s | 0.001784s | 0.001864s | byte equality observed |
| test_uuid_from_string_3.test | 8 | 0.001546s | 0.001540s | 0.001573s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001419s | 0.001423s | 0.001431s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001430s | 0.001453s | 0.001431s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001427s | 0.001431s | 0.001393s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
