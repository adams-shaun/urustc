# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.630298 | 1.336734 | 2.295374 | 0.000865 | 0.000931 | 0.002011 |
| test_uuid.test | RUN | 0.379926 | 1.055165 | 1.580704 | 0.002102 | 0.001982 | 0.001971 |
| test_uuid_no_simd.test | RUN | 0.380775 | 1.010554 | 1.386806 | 0.001817 | 0.001886 | 0.001585 |
| test_uuid_2.test | RUN | 0.261094 | 0.779955 | 1.037413 | 0.001862 | 0.001898 | 0.001638 |
| test_uuid_3.test | RUN | 0.221501 | 0.525432 | 0.790144 | 0.001926 | 0.002056 | 0.001455 |
| test_alignment.test | RUN | 0.201124 | 0.462822 | 0.746740 | 0.001750 | 0.001895 | 0.002106 |
| test_alignment_2.test | RUN | 0.204515 | 0.464569 | 0.782165 | 0.001787 | 0.001683 | 0.002123 |
| test_attribute_packed.test | RUN | 0.198425 | 0.492524 | 0.783288 | 0.002006 | 0.002055 | 0.001760 |
| test_pragma_pack.test | RUN | 0.216709 | 0.493795 | 0.746124 | 0.002130 | 0.001832 | 0.001575 |
| test_data.test | RUN | 0.237931 | 0.876003 | 1.073318 | 0.001790 | 0.002096 | 0.001977 |
| test_comparison.test | RUN | 0.331645 | 1.019627 | 1.513476 | 0.002212 | 0.002042 | 0.001974 |
| test_comparison_no_simd.test | RUN | 0.331387 | 1.181103 | 1.261351 | 0.002022 | 0.002153 | 0.001978 |
| test_io.test | RUN | 0.456182 | 1.883748 | 2.118567 | 0.002102 | 0.002098 | 0.002120 |
| test_io_no_simd.test | RUN | 0.437459 | 1.853475 | 1.943804 | 0.001965 | 0.002077 | 0.001918 |
| test_io_2.test | RUN | 0.333325 | 1.906944 | 1.476572 | 0.001932 | 0.001898 | 0.001825 |
| test_io_2_no_simd.test | RUN | 0.305312 | 1.803572 | 1.345648 | 0.002213 | 0.002247 | 0.001976 |
| test_to_chars.test | RUN | 0.305300 | 1.212446 | 1.351386 | 0.002190 | 0.002194 | 0.002270 |
| test_to_chars_no_simd.test | RUN | 0.296253 | 1.238346 | 1.344368 | 0.001968 | 0.002070 | 0.001987 |
| test_to_chars_2.test | RUN | 0.379055 | 2.184608 | 1.605185 | 0.001890 | 0.001860 | 0.001817 |
| test_to_chars_2_no_simd.test | RUN | 0.388606 | 2.341469 | 1.449233 | 0.001793 | 0.001570 | 0.002114 |
| test_to_chars_3.test | RUN | 0.250683 | 0.800752 | 1.026606 | 0.001799 | 0.001952 | 0.001657 |
| test_from_chars.test | RUN | 0.275090 | 1.155204 | 1.149856 | 0.001824 | 0.001900 | 0.001766 |
| test_from_chars_no_simd.test | RUN | 0.230282 | 0.935119 | 0.948144 | 0.001730 | 0.001963 | 0.001798 |
| test_from_chars_2.test | RUN | 0.275902 | 1.111036 | 1.127537 | 0.001831 | 0.002022 | 0.001928 |
| test_from_chars_2_no_simd.test | RUN | 0.216571 | 0.839115 | 0.931274 | 0.001844 | 0.002008 | 0.001963 |
| test_uuid_from_string.test | RUN | 0.313520 | 1.194330 | 1.352065 | 0.001779 | 0.002086 | 0.001726 |
| test_uuid_from_string_2.test | RUN | 0.288978 | 1.083718 | 1.130034 | 0.002048 | 0.002216 | 0.002703 |
| test_uuid_from_string_3.test | RUN | 0.287033 | 1.089082 | 1.197937 | 0.001974 | 0.001878 | 0.002318 |
| test_uuid_clock.test | RUN | 0.188791 | 0.446424 | 0.743307 | 0.001756 | 0.002182 | 0.001960 |
| test_nil_generator.test | RUN | 0.218016 | 0.563383 | 0.849939 | 0.001888 | 0.002029 | 0.001995 |
| test_string_generator.test | RUN | 0.274210 | 0.872669 | 1.134650 | 0.002707 | 0.002349 | 0.002256 |
| test_string_generator_2.test | RUN | 0.293918 | 1.245781 | 1.288259 | 0.001942 | 0.001832 | 0.001537 |
| test_random_generator.test | RUN | 0.474376 | 2.378288 | 1.932180 | 0.003319 | 0.003425 | 0.003511 |
| test_random_generator_2.test | RUN | 0.338240 | 0.910688 | 1.342994 | 0.001897 | 0.002090 | 0.001938 |
| test_name_generator.test | RUN | 0.296776 | 3.100353 | 1.360363 | 0.001548 | 0.001899 | 0.002068 |
| test_namespaces.test | RUN | 0.249321 | 0.663897 | 0.957147 | 0.001743 | 0.002134 | 0.001819 |
| test_name_generator_md5.test | RUN | 0.311223 | 1.459581 | 1.353048 | 0.002134 | 0.002117 | 0.002060 |
| test_name_generator_sha1.test | RUN | 0.301757 | 4.603241 | 1.283613 | 0.002054 | 0.002190 | 0.001981 |
| test_time_generator.test | RUN | 0.324174 | 0.934402 | 1.350822 | 0.001891 | 0.002108 | 0.002186 |
| test_time_generator_v1.test | RUN | 0.347986 | 0.982844 | 1.491786 | 0.002482 | 0.002747 | 0.002740 |
| test_time_generator_v1_2.test | RUN | 0.353635 | 0.960233 | 1.307872 | 0.002428 | 0.002546 | 0.002440 |
| test_time_generator_v1_3.test | RUN | 0.385637 | 1.004191 | 1.556903 | 0.005954 | 0.005073 | 0.005342 |
| test_time_generator_v6.test | RUN | 0.356211 | 1.023389 | 1.509319 | 0.002406 | 0.002254 | 0.002758 |
| test_time_generator_v6_2.test | RUN | 0.354125 | 0.958155 | 1.399921 | 0.002048 | 0.002374 | 0.002424 |
| test_time_generator_v6_3.test | RUN | 0.385748 | 1.000152 | 1.570877 | 0.004640 | 0.005514 | 0.005475 |
| test_time_generator_v7.test | RUN | 0.344561 | 1.003230 | 1.400675 | 0.002168 | 0.002469 | 0.002356 |
| test_time_generator_v7_2.test | RUN | 0.319425 | 0.900938 | 1.294570 | 0.001912 | 0.002248 | 0.002238 |
| test_time_generator_v7_3.test | RUN | 0.325362 | 1.137053 | 1.346841 | 0.002914 | 0.003103 | 0.003144 |
| test_serialization.test | RUN | 0.576469 | 1.732450 | 2.268555 | 0.002297 | 0.001864 | 0.002361 |
| test_tagging.test | RUN | 0.341609 | 1.105891 | 1.360519 | 0.001823 | 0.002098 | 0.001938 |
| test_uuid_class.test | RUN | 0.338625 | 0.956974 | 1.414947 | 0.001923 | 0.001970 | 0.001938 |
| test_uuid_in_map.test | RUN | 0.386364 | 1.120644 | 1.520370 | 0.002094 | 0.001927 | 0.002048 |
| test_hash.test | RUN | 0.373852 | 1.015145 | 1.486382 | 0.002014 | 0.002254 | 0.002050 |
| test_hash_value.test | RUN | 0.269958 | 0.704984 | 1.020624 | 0.006020 | 0.005880 | 0.005986 |
| test_std_unordered.test | RUN | 0.357908 | 1.123458 | 1.434257 | 0.002126 | 0.002214 | 0.001967 |
| test_boost_unordered.test | RUN | 0.510204 | 1.465705 | 1.871700 | 0.001868 | 0.001805 | 0.001904 |
| test_detail_md5.test | RUN | 0.236601 | 0.696613 | 1.014604 | 0.001863 | 0.001935 | 0.002094 |
| test_detail_sha1.test | RUN | 0.220105 | 0.883498 | 0.956297 | 0.013638 | 0.011267 | 0.011369 |
| test_detail_endian.test | RUN | 0.176816 | 0.511777 | 0.688427 | 0.001832 | 0.002030 | 0.002046 |
| test_detail_chacha20.test | RUN | 0.187864 | 0.626931 | 0.714334 | 0.001670 | 0.001740 | 0.002081 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.170252 | 0.363583 | 0.589114 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.175270 | 0.375322 | 0.573812 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.286207 | 0.723050 | 1.045923 | 0.002273 | 0.002144 | 0.002052 |
| test_bench_random.test | RUN | 0.322829 | 0.921370 | 1.378526 | 0.008657 | 0.008887 | 0.008926 |
| test_entropy_error.test | RUN | 0.164290 | 0.434344 | 0.637006 | 0.001922 | 0.002160 | 0.002136 |
| test_detail_random_provider.test | RUN | 0.316305 | 0.728296 | 1.184253 | 0.001893 | 0.001497 | 0.002218 |
| test_constants.test | RUN | 0.237723 | 0.657798 | 0.951159 | 0.001740 | 0.002230 | 0.002067 |
| test_uuid_cx.test | COMPILE | 0.138214 | 0.324386 | 0.503186 | — | — | — |
| test_uuid_cx2.test | RUN | 0.251094 | 0.774688 | 0.997040 | 0.001918 | 0.002036 | 0.002046 |
| test_uuid_cx3.test | RUN | 0.227951 | 0.591744 | 0.920364 | 0.001692 | 0.001830 | 0.001877 |
| test_uuid_cx3_no_simd.test | RUN | 0.203592 | 0.564458 | 0.829174 | 0.001873 | 0.001860 | 0.001786 |
| test_hash_value_cx.test | RUN | 0.213166 | 0.542696 | 0.826162 | 0.001775 | 0.002088 | 0.001720 |
| test_string_generator_cx.test | RUN | 0.237780 | 0.669809 | 0.939386 | 0.002048 | 0.001958 | 0.002074 |
| test_string_generator_cx2.test | RUN | 0.300969 | 0.797717 | 1.105209 | 0.001886 | 0.001933 | 0.001866 |
| test_constants_cx.test | RUN | 0.208807 | 0.488313 | 0.772632 | 0.001790 | 0.001874 | 0.002054 |
| test_from_chars_cx.test | RUN | 0.261975 | 0.901471 | 1.033258 | 0.001750 | 0.002146 | 0.002050 |
| test_from_chars_cx2.test | RUN | 0.271022 | 1.080637 | 1.131633 | 0.002168 | 0.001510 | 0.002167 |
| test_to_chars_cx.test | RUN | 0.277830 | 1.001538 | 1.161142 | 0.002026 | 0.001926 | 0.001470 |
| test_uuid_from_string_cx.test | RUN | 0.287041 | 1.034529 | 1.155371 | 0.001379 | 0.001403 | 0.001313 |
| quick.test | RUN | 0.283302 | 0.784093 | 1.158956 | 0.001222 | 0.001499 | 0.001480 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981× | 0.986×, 0.976× | 0.992× |
| clang | 0.988× | 0.984×, 0.992× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001437s | 0.001437s | 0.001403s | byte equality observed |
| test_alignment.test | 10 | 0.001442s | 0.001434s | 0.001433s | byte equality observed |
| test_alignment_2.test | 10 | 0.001420s | 0.001385s | 0.001420s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001409s | 0.001378s | 0.001357s | byte equality observed |
| test_bench_random.test | 3 | 0.008241s | 0.008307s | 0.008186s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001462s | 0.001413s | 0.001457s | byte equality observed |
| test_comparison.test | 10 | 0.001464s | 0.001441s | 0.001453s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001491s | 0.001475s | 0.001469s | byte equality observed |
| test_constants.test | 10 | 0.001484s | 0.001459s | 0.001439s | byte equality observed |
| test_constants_cx.test | 10 | 0.001432s | 0.001399s | 0.001423s | byte equality observed |
| test_data.test | 10 | 0.001443s | 0.001463s | 0.001477s | byte equality observed |
| test_detail_chacha20.test | 9 | 0.001408s | 0.001409s | 0.001445s | byte equality observed |
| test_detail_endian.test | 10 | 0.001430s | 0.001405s | 0.001393s | byte equality observed |
| test_detail_md5.test | 10 | 0.001458s | 0.001453s | 0.001451s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001435s | 0.001453s | 0.001426s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012378s | 0.010214s | 0.010512s | byte equality observed |
| test_entropy_error.test | 10 | 0.001404s | 0.001385s | 0.001372s | byte equality observed |
| test_from_chars.test | 10 | 0.001402s | 0.001396s | 0.001412s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001410s | 0.001426s | 0.001407s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001444s | 0.001443s | 0.001472s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001473s | 0.001455s | 0.001441s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001484s | 0.001451s | 0.001455s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001466s | 0.001442s | 0.001450s | byte equality observed |
| test_hash.test | 10 | 0.001459s | 0.001442s | 0.001439s | byte equality observed |
| test_hash_value.test | 5 | 0.005509s | 0.005354s | 0.005221s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001413s | 0.001423s | 0.001432s | byte equality observed |
| test_include1.test | 10 | 0.000653s | 0.000649s | 0.001388s | byte equality observed |
| test_io.test | 10 | 0.001542s | 0.001537s | 0.001530s | byte equality observed |
| test_io_2.test | 10 | 0.001565s | 0.001623s | 0.001600s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001666s | 0.001633s | 0.001613s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001574s | 0.001534s | 0.001518s | byte equality observed |
| test_msvc_simd_bug981648.test | 7 | 0.001434s | 0.001432s | 0.001441s | native test oracle; output varies |
| test_name_generator.test | 9 | 0.001502s | 0.001529s | 0.001499s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001501s | 0.001485s | 0.001474s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001502s | 0.001491s | 0.001509s | byte equality observed |
| test_namespaces.test | 10 | 0.001440s | 0.001443s | 0.001483s | byte equality observed |
| test_nil_generator.test | 10 | 0.001421s | 0.001408s | 0.001439s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001434s | 0.001409s | 0.001437s | byte equality observed |
| test_random_generator.test | 7 | 0.002869s | 0.002848s | 0.002844s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001438s | 0.001414s | 0.001399s | byte equality observed |
| test_serialization.test | 10 | 0.001560s | 0.001560s | 0.001554s | byte equality observed |
| test_std_unordered.test | 10 | 0.001565s | 0.001496s | 0.001500s | byte equality observed |
| test_string_generator.test | 10 | 0.001576s | 0.001592s | 0.001576s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001482s | 0.001483s | 0.001481s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001458s | 0.001464s | 0.001430s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001459s | 0.001442s | 0.001465s | byte equality observed |
| test_tagging.test | 10 | 0.001444s | 0.001460s | 0.001466s | byte equality observed |
| test_time_generator.test | 9 | 0.001496s | 0.001465s | 0.001450s | byte equality observed |
| test_time_generator_v1.test | 9 | 0.002054s | 0.002090s | 0.002109s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001796s | 0.001815s | 0.001834s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004738s | 0.004427s | 0.004601s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.002023s | 0.002117s | 0.002150s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001779s | 0.001819s | 0.001830s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004734s | 0.004628s | 0.004821s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001789s | 0.001813s | 0.001822s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001527s | 0.001565s | 0.001528s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002442s | 0.002499s | 0.002418s | byte equality observed |
| test_to_chars.test | 10 | 0.001547s | 0.001552s | 0.001560s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001465s | 0.001468s | 0.001473s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001493s | 0.001480s | 0.001446s | byte equality observed |
| test_to_chars_3.test | 9 | 0.001475s | 0.001447s | 0.001501s | byte equality observed |
| test_to_chars_cx.test | 9 | 0.001459s | 0.001433s | 0.001483s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001533s | 0.001551s | 0.001526s | byte equality observed |
| test_uuid.test | 10 | 0.001482s | 0.001449s | 0.001458s | byte equality observed |
| test_uuid_2.test | 10 | 0.001441s | 0.001452s | 0.001465s | byte equality observed |
| test_uuid_3.test | 10 | 0.001453s | 0.001462s | 0.001444s | byte equality observed |
| test_uuid_class.test | 10 | 0.001442s | 0.001426s | 0.001483s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001439s | 0.001447s | 0.001438s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001430s | 0.001464s | 0.001409s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001431s | 0.001465s | 0.001452s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001463s | 0.001419s | 0.001411s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001458s | 0.001457s | 0.001460s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001886s | 0.001868s | 0.001900s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001607s | 0.001587s | 0.001591s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001476s | 0.001465s | 0.001445s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001460s | 0.001464s | 0.001442s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001465s | 0.001428s | 0.001462s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
