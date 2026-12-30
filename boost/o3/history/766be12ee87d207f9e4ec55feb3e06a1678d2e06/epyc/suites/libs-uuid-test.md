# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.381896 | 0.809798 | 1.052406 | 0.000788 | 0.000798 | 0.001651 |
| test_uuid.test | RUN | 0.235241 | 0.662199 | 0.723026 | 0.001788 | 0.001906 | 0.001741 |
| test_uuid_no_simd.test | RUN | 0.216567 | 0.651994 | 0.653620 | 0.001789 | 0.002073 | 0.001423 |
| test_uuid_2.test | RUN | 0.159194 | 0.512077 | 0.461278 | 0.001600 | 0.001988 | 0.001206 |
| test_uuid_3.test | RUN | 0.127617 | 0.355871 | 0.388466 | 0.001697 | 0.002022 | 0.001734 |
| test_alignment.test | RUN | 0.127986 | 0.322020 | 0.338422 | 0.001788 | 0.001960 | 0.001647 |
| test_alignment_2.test | RUN | 0.119219 | 0.333505 | 0.345828 | 0.001582 | 0.001898 | 0.001582 |
| test_attribute_packed.test | RUN | 0.132103 | 0.319944 | 0.340827 | 0.001765 | 0.001927 | 0.001544 |
| test_pragma_pack.test | RUN | 0.127572 | 0.324363 | 0.346048 | 0.001788 | 0.001672 | 0.001727 |
| test_data.test | RUN | 0.145995 | 0.597237 | 0.502507 | 0.001736 | 0.001676 | 0.001670 |
| test_comparison.test | RUN | 0.215733 | 0.687383 | 0.691871 | 0.001846 | 0.002035 | 0.001704 |
| test_comparison_no_simd.test | RUN | 0.196549 | 0.754225 | 0.595553 | 0.001703 | 0.001566 | 0.001761 |
| test_io.test | RUN | 0.269954 | 1.286856 | 1.012068 | 0.001820 | 0.001977 | 0.001801 |
| test_io_no_simd.test | RUN | 0.269788 | 1.223081 | 0.983082 | 0.001748 | 0.001770 | 0.001930 |
| test_io_2.test | RUN | 0.209749 | 1.241274 | 0.717665 | 0.001936 | 0.001487 | 0.001429 |
| test_io_2_no_simd.test | RUN | 0.185081 | 1.186676 | 0.669090 | 0.001504 | 0.001710 | 0.001732 |
| test_to_chars.test | RUN | 0.192177 | 0.798135 | 0.674856 | 0.001954 | 0.001858 | 0.001704 |
| test_to_chars_no_simd.test | RUN | 0.182142 | 0.762991 | 0.649298 | 0.001815 | 0.001614 | 0.001786 |
| test_to_chars_2.test | RUN | 0.226108 | 1.422566 | 0.808028 | 0.001664 | 0.001673 | 0.001700 |
| test_to_chars_2_no_simd.test | RUN | 0.226621 | 1.509467 | 0.739182 | 0.001578 | 0.001509 | 0.001707 |
| test_to_chars_3.test | RUN | 0.162798 | 0.513517 | 0.513726 | 0.001952 | 0.001824 | 0.001340 |
| test_from_chars.test | RUN | 0.169355 | 0.728859 | 0.567410 | 0.001566 | 0.001582 | 0.001618 |
| test_from_chars_no_simd.test | RUN | 0.141700 | 0.587202 | 0.475154 | 0.001529 | 0.001634 | 0.001662 |
| test_from_chars_2.test | RUN | 0.168742 | 0.657628 | 0.561642 | 0.001756 | 0.001571 | 0.001620 |
| test_from_chars_2_no_simd.test | RUN | 0.142745 | 0.493253 | 0.448604 | 0.001960 | 0.001742 | 0.001566 |
| test_uuid_from_string.test | RUN | 0.200609 | 0.752619 | 0.665860 | 0.001471 | 0.001549 | 0.001296 |
| test_uuid_from_string_2.test | RUN | 0.177777 | 0.667462 | 0.577128 | 0.001870 | 0.001782 | 0.001831 |
| test_uuid_from_string_3.test | RUN | 0.180248 | 0.674179 | 0.592409 | 0.001715 | 0.001657 | 0.001601 |
| test_uuid_clock.test | RUN | 0.112928 | 0.281814 | 0.356120 | 0.001519 | 0.001799 | 0.001460 |
| test_nil_generator.test | RUN | 0.128932 | 0.334219 | 0.392708 | 0.001403 | 0.001818 | 0.002847 |
| test_string_generator.test | RUN | 0.160755 | 0.532157 | 0.552255 | 0.001669 | 0.001898 | 0.001684 |
| test_string_generator_2.test | RUN | 0.176124 | 0.765814 | 0.608819 | 0.001724 | 0.001502 | 0.001466 |
| test_random_generator.test | RUN | 0.271075 | 1.441266 | 0.937576 | 0.058681 | 0.059667 | 0.059451 |
| test_random_generator_2.test | RUN | 0.200367 | 0.586520 | 0.568134 | 0.001289 | 0.001856 | 0.001648 |
| test_name_generator.test | RUN | 0.182470 | 1.849993 | 0.671460 | 0.001450 | 0.001786 | 0.001519 |
| test_namespaces.test | RUN | 0.146309 | 0.405880 | 0.444959 | 0.001460 | 0.001815 | 0.001092 |
| test_name_generator_md5.test | RUN | 0.188362 | 0.879489 | 0.647782 | 0.001638 | 0.001808 | 0.001670 |
| test_name_generator_sha1.test | RUN | 0.177426 | 2.635892 | 0.631976 | 0.001427 | 0.001581 | 0.001737 |
| test_time_generator.test | RUN | 0.195196 | 0.549387 | 0.594254 | 0.001756 | 0.001800 | 0.001724 |
| test_time_generator_v1.test | RUN | 0.223807 | 0.603796 | 0.671981 | 0.002018 | 0.002222 | 0.002170 |
| test_time_generator_v1_2.test | RUN | 0.210558 | 0.570192 | 0.605550 | 0.001886 | 0.002193 | 0.001887 |
| test_time_generator_v1_3.test | RUN | 0.232082 | 0.617246 | 0.690445 | 0.003586 | 0.004185 | 0.003402 |
| test_time_generator_v6.test | RUN | 0.217186 | 0.632939 | 0.650463 | 0.001985 | 0.002396 | 0.001995 |
| test_time_generator_v6_2.test | RUN | 0.215157 | 0.597975 | 0.616896 | 0.001784 | 0.002180 | 0.001569 |
| test_time_generator_v6_3.test | RUN | 0.231001 | 0.657076 | 0.697160 | 0.003581 | 0.003555 | 0.004391 |
| test_time_generator_v7.test | RUN | 0.206609 | 0.640733 | 0.624517 | 0.001880 | 0.002153 | 0.001914 |
| test_time_generator_v7_2.test | RUN | 0.191626 | 0.542055 | 0.580023 | 0.001580 | 0.001906 | 0.001630 |
| test_time_generator_v7_3.test | RUN | 0.195691 | 0.706331 | 0.595902 | 0.030483 | 0.030599 | 0.030186 |
| test_serialization.test | RUN | 0.352943 | 1.056836 | 1.093653 | 0.001933 | 0.001598 | 0.001797 |
| test_tagging.test | RUN | 0.199017 | 0.701586 | 0.586200 | 0.001699 | 0.001652 | 0.001479 |
| test_uuid_class.test | RUN | 0.206632 | 0.607279 | 0.637515 | 0.001566 | 0.001466 | 0.001660 |
| test_uuid_in_map.test | RUN | 0.229778 | 0.710073 | 0.701459 | 0.001670 | 0.001878 | 0.001802 |
| test_hash.test | RUN | 0.232734 | 0.605294 | 0.644196 | 0.001700 | 0.001819 | 0.001704 |
| test_hash_value.test | RUN | 0.167458 | 0.418411 | 0.501601 | 0.004324 | 0.004375 | 0.004212 |
| test_std_unordered.test | RUN | 0.216614 | 0.687659 | 0.686225 | 0.001809 | 0.002077 | 0.001736 |
| test_boost_unordered.test | RUN | 0.301010 | 0.909830 | 0.902868 | 0.001677 | 0.001616 | 0.001785 |
| test_detail_md5.test | RUN | 0.144891 | 0.425235 | 0.466887 | 0.001454 | 0.001892 | 0.001858 |
| test_detail_sha1.test | RUN | 0.137437 | 0.565508 | 0.451182 | 0.007907 | 0.007898 | 0.006727 |
| test_detail_endian.test | RUN | 0.105514 | 0.322999 | 0.321252 | 0.001481 | 0.001831 | 0.001596 |
| test_detail_chacha20.test | RUN | 0.117010 | 0.398815 | 0.337626 | 0.001516 | 0.001458 | 0.001543 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.105607 | 0.227115 | 0.259025 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.105667 | 0.230936 | 0.257591 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.180076 | 0.457419 | 0.468291 | 0.001811 | 0.002031 | 0.001630 |
| test_bench_random.test | RUN | 0.202197 | 0.582819 | 0.624441 | 0.311965 | 0.309021 | 0.309717 |
| test_entropy_error.test | RUN | 0.102857 | 0.282235 | 0.286840 | 0.001524 | 0.001837 | 0.001598 |
| test_detail_random_provider.test | RUN | 0.190997 | 0.465232 | 0.557500 | 0.003142 | 0.003185 | 0.003043 |
| test_constants.test | RUN | 0.148532 | 0.422626 | 0.448059 | 0.001672 | 0.001776 | 0.001467 |
| test_uuid_cx.test | COMPILE | 0.071198 | 0.161384 | 0.178530 | — | — | — |
| test_uuid_cx2.test | RUN | 0.153466 | 0.470089 | 0.471630 | 0.001441 | 0.001652 | 0.001669 |
| test_uuid_cx3.test | RUN | 0.140077 | 0.373805 | 0.438181 | 0.001376 | 0.001400 | 0.001230 |
| test_uuid_cx3_no_simd.test | RUN | 0.119721 | 0.336270 | 0.397195 | 0.001701 | 0.001455 | 0.001297 |
| test_hash_value_cx.test | RUN | 0.137122 | 0.337212 | 0.400045 | 0.001748 | 0.001442 | 0.001246 |
| test_string_generator_cx.test | RUN | 0.140160 | 0.402853 | 0.445202 | 0.001715 | 0.001758 | 0.001342 |
| test_string_generator_cx2.test | RUN | 0.187899 | 0.505420 | 0.503000 | 0.001760 | 0.001764 | 0.001346 |
| test_constants_cx.test | RUN | 0.120463 | 0.281078 | 0.346561 | 0.001737 | 0.001547 | 0.001424 |
| test_from_chars_cx.test | RUN | 0.160509 | 0.543807 | 0.478836 | 0.001797 | 0.001742 | 0.001366 |
| test_from_chars_cx2.test | RUN | 0.159250 | 0.697501 | 0.529206 | 0.001796 | 0.002406 | 0.001348 |
| test_to_chars_cx.test | RUN | 0.166736 | 0.659343 | 0.574488 | 0.001638 | 0.001890 | 0.001459 |
| test_uuid_from_string_cx.test | RUN | 0.174065 | 0.657301 | 0.552542 | 0.001328 | 0.001413 | 0.001119 |
| quick.test | RUN | 0.171879 | 0.572317 | 0.526610 | 0.001305 | 0.001422 | 0.001178 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008×† | 1.028×, 0.989× | 1.088× |
| clang | 1.013×† | 1.161×, 0.866× | 0.879× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000942s | 0.001036s | 0.000889s | byte equality observed |
| test_alignment.test | 10 | 0.000961s | 0.001014s | 0.000905s | byte equality observed |
| test_alignment_2.test | 10 | 0.000951s | 0.001010s | 0.000901s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000921s | 0.001018s | 0.000853s | byte equality observed |
| test_bench_random.test | 1 | 0.343127s | 0.385590s | 0.327898s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001528s | 0.001552s | 0.001428s | byte equality observed |
| test_comparison.test | 10 | 0.000989s | 0.001033s | 0.000886s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000981s | 0.001059s | 0.000874s | byte equality observed |
| test_constants.test | 10 | 0.001017s | 0.001005s | 0.000858s | byte equality observed |
| test_constants_cx.test | 10 | 0.000995s | 0.000997s | 0.000840s | byte equality observed |
| test_data.test | 10 | 0.000970s | 0.001007s | 0.000896s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000980s | 0.001017s | 0.000867s | byte equality observed |
| test_detail_endian.test | 10 | 0.000963s | 0.001008s | 0.000913s | byte equality observed |
| test_detail_md5.test | 10 | 0.000986s | 0.001037s | 0.000878s | byte equality observed |
| test_detail_random_provider.test | 8 | 0.002623s | 0.002608s | 0.002499s | byte equality observed |
| test_detail_sha1.test | 4 | 0.006154s | 0.006237s | 0.004921s | byte equality observed |
| test_entropy_error.test | 10 | 0.001076s | 0.001052s | 0.000941s | byte equality observed |
| test_from_chars.test | 10 | 0.001044s | 0.001026s | 0.000934s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001030s | 0.001036s | 0.000952s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001035s | 0.001018s | 0.000950s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001030s | 0.001042s | 0.000931s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001055s | 0.001050s | 0.000935s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001058s | 0.001009s | 0.000923s | byte equality observed |
| test_hash.test | 10 | 0.001615s | 0.001569s | 0.001476s | byte equality observed |
| test_hash_value.test | 6 | 0.003498s | 0.003411s | 0.003041s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001045s | 0.001032s | 0.000912s | byte equality observed |
| test_include1.test | 10 | 0.000485s | 0.000477s | 0.000904s | byte equality observed |
| test_io.test | 10 | 0.001125s | 0.001102s | 0.001001s | byte equality observed |
| test_io_2.test | 10 | 0.001157s | 0.001147s | 0.001047s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001164s | 0.001127s | 0.001054s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001089s | 0.001078s | 0.000998s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001046s | 0.001003s | 0.000949s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001054s | 0.001050s | 0.000966s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001050s | 0.001049s | 0.000955s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001060s | 0.001040s | 0.000960s | byte equality observed |
| test_namespaces.test | 10 | 0.001035s | 0.001004s | 0.000936s | byte equality observed |
| test_nil_generator.test | 10 | 0.000989s | 0.001000s | 0.000921s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001008s | 0.000990s | 0.000894s | byte equality observed |
| test_random_generator.test | 1 | 0.086898s | 0.126130s | 0.071074s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001028s | 0.000998s | 0.000875s | byte equality observed |
| test_serialization.test | 10 | 0.001125s | 0.001111s | 0.000991s | byte equality observed |
| test_std_unordered.test | 10 | 0.001644s | 0.001851s | 0.001506s | byte equality observed |
| test_string_generator.test | 10 | 0.001114s | 0.001079s | 0.000973s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001042s | 0.001031s | 0.000940s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001031s | 0.001009s | 0.000932s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001025s | 0.001025s | 0.000938s | byte equality observed |
| test_tagging.test | 9 | 0.002052s | 0.002515s | 0.001547s | byte equality observed |
| test_time_generator.test | 9 | 0.001667s | 0.002200s | 0.001247s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001503s | 0.001569s | 0.001442s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001266s | 0.001267s | 0.001212s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003351s | 0.003192s | 0.003131s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001487s | 0.001530s | 0.001440s | byte equality observed |
| test_time_generator_v6_2.test | 9 | 0.001308s | 0.001318s | 0.001271s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.003248s | 0.003408s | 0.003306s | byte equality observed |
| test_time_generator_v7.test | 6 | 0.001603s | 0.001441s | 0.001372s | byte equality observed |
| test_time_generator_v7_2.test | 9 | 0.001568s | 0.001462s | 0.001335s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.032163s | 0.031012s | 0.031199s | byte equality observed |
| test_to_chars.test | 10 | 0.001080s | 0.001058s | 0.001063s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001070s | 0.001040s | 0.001022s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001082s | 0.001085s | 0.001029s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001076s | 0.001031s | 0.001034s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001066s | 0.001036s | 0.001011s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001094s | 0.001103s | 0.001054s | byte equality observed |
| test_uuid.test | 10 | 0.001076s | 0.001037s | 0.001013s | byte equality observed |
| test_uuid_2.test | 10 | 0.001064s | 0.001045s | 0.001015s | byte equality observed |
| test_uuid_3.test | 10 | 0.001058s | 0.001020s | 0.001001s | byte equality observed |
| test_uuid_class.test | 9 | 0.001084s | 0.001068s | 0.001001s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001053s | 0.001065s | 0.001005s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001087s | 0.001058s | 0.001025s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001053s | 0.001047s | 0.000993s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001074s | 0.001063s | 0.001005s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001086s | 0.001088s | 0.001030s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001283s | 0.001263s | 0.001245s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001155s | 0.001139s | 0.001070s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001077s | 0.001072s | 0.001009s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001072s | 0.001057s | 0.001024s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001070s | 0.001069s | 0.000997s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
