# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.346387 | 0.818950 | 1.047377 | 0.000484 | 0.000672 | 0.001036 |
| test_uuid.test | RUN | 0.226445 | 0.682242 | 0.750140 | 0.001247 | 0.001426 | 0.001023 |
| test_uuid_no_simd.test | RUN | 0.213033 | 0.656969 | 0.678514 | 0.001234 | 0.001253 | 0.001048 |
| test_uuid_2.test | RUN | 0.151214 | 0.498067 | 0.505713 | 0.001166 | 0.001456 | 0.000987 |
| test_uuid_3.test | RUN | 0.127892 | 0.345881 | 0.403990 | 0.001326 | 0.001477 | 0.000979 |
| test_alignment.test | RUN | 0.119705 | 0.303512 | 0.363239 | 0.001378 | 0.001298 | 0.001035 |
| test_alignment_2.test | RUN | 0.116894 | 0.292843 | 0.370643 | 0.001271 | 0.001421 | 0.001101 |
| test_attribute_packed.test | RUN | 0.118366 | 0.310321 | 0.364723 | 0.001181 | 0.001392 | 0.001048 |
| test_pragma_pack.test | RUN | 0.118190 | 0.305047 | 0.368153 | 0.001476 | 0.001400 | 0.000952 |
| test_data.test | RUN | 0.141032 | 0.567109 | 0.533605 | 0.001173 | 0.001499 | 0.001129 |
| test_comparison.test | RUN | 0.197153 | 0.657350 | 0.720741 | 0.001389 | 0.001445 | 0.001083 |
| test_comparison_no_simd.test | RUN | 0.191173 | 0.745710 | 0.634927 | 0.001416 | 0.001422 | 0.001088 |
| test_io.test | RUN | 0.269283 | 1.268846 | 1.093254 | 0.001335 | 0.001697 | 0.001282 |
| test_io_no_simd.test | RUN | 0.270186 | 1.268767 | 1.026807 | 0.001255 | 0.001512 | 0.001119 |
| test_io_2.test | RUN | 0.208721 | 1.318618 | 0.751606 | 0.001264 | 0.001589 | 0.001186 |
| test_io_2_no_simd.test | RUN | 0.188452 | 1.235831 | 0.695490 | 0.001479 | 0.001505 | 0.001216 |
| test_to_chars.test | RUN | 0.187553 | 0.829484 | 0.707966 | 0.001447 | 0.001440 | 0.001229 |
| test_to_chars_no_simd.test | RUN | 0.180590 | 0.826629 | 0.679251 | 0.001428 | 0.001441 | 0.001147 |
| test_to_chars_2.test | RUN | 0.234846 | 1.508231 | 0.842494 | 0.001184 | 0.001424 | 0.001025 |
| test_to_chars_2_no_simd.test | RUN | 0.237745 | 1.604409 | 0.764530 | 0.001163 | 0.001256 | 0.001109 |
| test_to_chars_3.test | RUN | 0.150491 | 0.525487 | 0.501915 | 0.001297 | 0.001354 | 0.001109 |
| test_from_chars.test | RUN | 0.164817 | 0.758832 | 0.578287 | 0.001346 | 0.001224 | 0.001123 |
| test_from_chars_no_simd.test | RUN | 0.141289 | 0.607768 | 0.483575 | 0.001482 | 0.001486 | 0.001039 |
| test_from_chars_2.test | RUN | 0.159047 | 0.712807 | 0.570737 | 0.001423 | 0.001266 | 0.001044 |
| test_from_chars_2_no_simd.test | RUN | 0.134419 | 0.540937 | 0.455845 | 0.001233 | 0.001256 | 0.001054 |
| test_uuid_from_string.test | RUN | 0.194509 | 0.782776 | 0.696510 | 0.001332 | 0.001278 | 0.001077 |
| test_uuid_from_string_2.test | RUN | 0.173961 | 0.721359 | 0.579878 | 0.001450 | 0.001518 | 0.001505 |
| test_uuid_from_string_3.test | RUN | 0.177192 | 0.711787 | 0.605153 | 0.001213 | 0.001427 | 0.001089 |
| test_uuid_clock.test | RUN | 0.107463 | 0.289297 | 0.351504 | 0.001258 | 0.001430 | 0.001353 |
| test_nil_generator.test | RUN | 0.126547 | 0.345070 | 0.426805 | 0.001274 | 0.001338 | 0.001158 |
| test_string_generator.test | RUN | 0.162314 | 0.564599 | 0.579150 | 0.001429 | 0.001481 | 0.001181 |
| test_string_generator_2.test | RUN | 0.181511 | 0.806811 | 0.653218 | 0.001227 | 0.001143 | 0.001127 |
| test_random_generator.test | RUN | 0.274890 | 1.541723 | 0.979020 | 0.004160 | 0.004529 | 0.003947 |
| test_random_generator_2.test | RUN | 0.196732 | 0.596521 | 0.662027 | 0.001228 | 0.001479 | 0.001048 |
| test_name_generator.test | RUN | 0.187344 | 2.044350 | 0.712440 | 0.001231 | 0.001621 | 0.001075 |
| test_namespaces.test | RUN | 0.140209 | 0.422172 | 0.467695 | 0.001169 | 0.001421 | 0.001045 |
| test_name_generator_md5.test | RUN | 0.187666 | 0.958747 | 0.686517 | 0.001328 | 0.001559 | 0.001158 |
| test_name_generator_sha1.test | RUN | 0.176740 | 2.996740 | 0.687536 | 0.001473 | 0.001499 | 0.001149 |
| test_time_generator.test | RUN | 0.192031 | 0.595885 | 0.634569 | 0.001322 | 0.001565 | 0.001101 |
| test_time_generator_v1.test | RUN | 0.211723 | 0.666610 | 0.715090 | 0.001614 | 0.001788 | 0.001684 |
| test_time_generator_v1_2.test | RUN | 0.207213 | 0.619698 | 0.678557 | 0.001584 | 0.001802 | 0.001378 |
| test_time_generator_v1_3.test | RUN | 0.226712 | 0.656664 | 0.754546 | 0.005055 | 0.004556 | 0.003864 |
| test_time_generator_v6.test | RUN | 0.213575 | 0.662212 | 0.718062 | 0.001626 | 0.001972 | 0.001614 |
| test_time_generator_v6_2.test | RUN | 0.210545 | 0.623702 | 0.682982 | 0.001454 | 0.001800 | 0.001369 |
| test_time_generator_v6_3.test | RUN | 0.229188 | 0.655311 | 0.752261 | 0.003940 | 0.003868 | 0.003243 |
| test_time_generator_v7.test | RUN | 0.201926 | 0.654335 | 0.689892 | 0.001501 | 0.001696 | 0.001300 |
| test_time_generator_v7_2.test | RUN | 0.188104 | 0.578211 | 0.633784 | 0.001224 | 0.001476 | 0.001144 |
| test_time_generator_v7_3.test | RUN | 0.191195 | 0.736760 | 0.638613 | 0.002631 | 0.002928 | 0.002566 |
| test_serialization.test | RUN | 0.335521 | 1.128736 | 1.194457 | 0.001539 | 0.001439 | 0.001216 |
| test_tagging.test | RUN | 0.193457 | 0.688775 | 0.647577 | 0.001431 | 0.001342 | 0.001071 |
| test_uuid_class.test | RUN | 0.198868 | 0.614649 | 0.695953 | 0.001290 | 0.001214 | 0.001092 |
| test_uuid_in_map.test | RUN | 0.220291 | 0.710917 | 0.759418 | 0.001158 | 0.001269 | 0.001140 |
| test_hash.test | RUN | 0.219531 | 0.649495 | 0.691981 | 0.001414 | 0.001432 | 0.001036 |
| test_hash_value.test | RUN | 0.158570 | 0.453867 | 0.504475 | 0.004350 | 0.004400 | 0.003961 |
| test_std_unordered.test | RUN | 0.205421 | 0.731881 | 0.706340 | 0.001240 | 0.001498 | 0.001224 |
| test_boost_unordered.test | RUN | 0.291039 | 0.928570 | 0.918679 | 0.001285 | 0.001583 | 0.001124 |
| test_detail_md5.test | RUN | 0.138167 | 0.449303 | 0.496604 | 0.001141 | 0.001420 | 0.001070 |
| test_detail_sha1.test | RUN | 0.134638 | 0.579741 | 0.455431 | 0.007803 | 0.008194 | 0.006833 |
| test_detail_endian.test | RUN | 0.101478 | 0.327962 | 0.336468 | 0.001290 | 0.001694 | 0.001056 |
| test_detail_chacha20.test | RUN | 0.111217 | 0.405198 | 0.349797 | 0.001153 | 0.001433 | 0.001031 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.093676 | 0.223298 | 0.281628 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.097012 | 0.229046 | 0.269317 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.162964 | 0.449010 | 0.494807 | 0.001443 | 0.001384 | 0.001092 |
| test_bench_random.test | RUN | 0.189583 | 0.592496 | 0.660479 | 0.016316 | 0.016304 | 0.016106 |
| test_entropy_error.test | RUN | 0.095369 | 0.265503 | 0.309050 | 0.001327 | 0.001336 | 0.001031 |
| test_detail_random_provider.test | RUN | 0.184562 | 0.455027 | 0.578532 | 0.001403 | 0.001300 | 0.001075 |
| test_constants.test | RUN | 0.137499 | 0.423775 | 0.453398 | 0.001353 | 0.001391 | 0.001033 |
| test_uuid_cx.test | COMPILE | 0.081866 | 0.192437 | 0.229105 | — | — | — |
| test_uuid_cx2.test | RUN | 0.151470 | 0.491809 | 0.505618 | 0.001294 | 0.001248 | 0.001090 |
| test_uuid_cx3.test | RUN | 0.134346 | 0.379882 | 0.461324 | 0.001059 | 0.001297 | 0.001044 |
| test_uuid_cx3_no_simd.test | RUN | 0.127653 | 0.355201 | 0.397983 | 0.001176 | 0.001239 | 0.001026 |
| test_hash_value_cx.test | RUN | 0.123257 | 0.338481 | 0.407526 | 0.001274 | 0.001589 | 0.000859 |
| test_string_generator_cx.test | RUN | 0.142043 | 0.434875 | 0.471269 | 0.001280 | 0.001438 | 0.001209 |
| test_string_generator_cx2.test | RUN | 0.195068 | 0.527981 | 0.550987 | 0.001238 | 0.001376 | 0.001045 |
| test_constants_cx.test | RUN | 0.119952 | 0.290924 | 0.386455 | 0.001320 | 0.001419 | 0.000994 |
| test_from_chars_cx.test | RUN | 0.160510 | 0.568396 | 0.501640 | 0.001272 | 0.001466 | 0.001055 |
| test_from_chars_cx2.test | RUN | 0.164286 | 0.700371 | 0.557391 | 0.001219 | 0.001371 | 0.001311 |
| test_to_chars_cx.test | RUN | 0.164590 | 0.654304 | 0.605597 | 0.000925 | 0.001154 | 0.000823 |
| test_uuid_from_string_cx.test | RUN | 0.176725 | 0.653767 | 0.560896 | 0.000902 | 0.000982 | 0.000738 |
| quick.test | RUN | 0.183109 | 0.509692 | 0.549436 | 0.000839 | 0.000966 | 0.000774 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.001×, 1.010× | 0.999× |
| clang | 1.008× | 1.006×, 1.009× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000761s | 0.000778s | 0.000769s | byte equality observed |
| test_alignment.test | 10 | 0.000766s | 0.000806s | 0.000792s | byte equality observed |
| test_alignment_2.test | 10 | 0.000769s | 0.000780s | 0.000819s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000725s | 0.000714s | 0.000729s | byte equality observed |
| test_bench_random.test | 2 | 0.015675s | 0.015698s | 0.015679s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000780s | 0.000784s | 0.000757s | byte equality observed |
| test_comparison.test | 10 | 0.000751s | 0.000717s | 0.000733s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000781s | 0.000787s | 0.000780s | byte equality observed |
| test_constants.test | 10 | 0.000790s | 0.000782s | 0.000818s | byte equality observed |
| test_constants_cx.test | 10 | 0.000775s | 0.000755s | 0.000775s | byte equality observed |
| test_data.test | 10 | 0.000786s | 0.000805s | 0.000790s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000787s | 0.000808s | 0.000799s | byte equality observed |
| test_detail_endian.test | 10 | 0.000781s | 0.000774s | 0.000806s | byte equality observed |
| test_detail_md5.test | 10 | 0.000792s | 0.000822s | 0.000831s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000813s | 0.000802s | 0.000803s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005392s | 0.006344s | 0.005693s | byte equality observed |
| test_entropy_error.test | 10 | 0.000723s | 0.000750s | 0.000726s | byte equality observed |
| test_from_chars.test | 10 | 0.000731s | 0.000719s | 0.000732s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000807s | 0.000782s | 0.000804s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000822s | 0.000781s | 0.000790s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000799s | 0.000783s | 0.000802s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000818s | 0.000795s | 0.000797s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000782s | 0.000763s | 0.000780s | byte equality observed |
| test_hash.test | 10 | 0.000799s | 0.000809s | 0.000797s | byte equality observed |
| test_hash_value.test | 6 | 0.003235s | 0.003157s | 0.003080s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000736s | 0.000737s | 0.000754s | byte equality observed |
| test_include1.test | 10 | 0.000350s | 0.000352s | 0.000731s | byte equality observed |
| test_io.test | 10 | 0.000827s | 0.000853s | 0.000823s | byte equality observed |
| test_io_2.test | 10 | 0.000883s | 0.000895s | 0.000846s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000902s | 0.000875s | 0.000886s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000854s | 0.000852s | 0.000844s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000780s | 0.000776s | 0.000803s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000797s | 0.000780s | 0.000826s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000813s | 0.000831s | 0.000810s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000832s | 0.000858s | 0.000805s | byte equality observed |
| test_namespaces.test | 10 | 0.000821s | 0.000794s | 0.000790s | byte equality observed |
| test_nil_generator.test | 10 | 0.000807s | 0.000777s | 0.000771s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000749s | 0.000730s | 0.000730s | byte equality observed |
| test_random_generator.test | 5 | 0.003704s | 0.003677s | 0.003669s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000758s | 0.000748s | 0.000736s | byte equality observed |
| test_serialization.test | 10 | 0.000839s | 0.000853s | 0.000854s | byte equality observed |
| test_std_unordered.test | 10 | 0.000850s | 0.000833s | 0.000851s | byte equality observed |
| test_string_generator.test | 10 | 0.000865s | 0.000833s | 0.000846s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000795s | 0.000783s | 0.000797s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000792s | 0.000789s | 0.000778s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000818s | 0.000768s | 0.000772s | byte equality observed |
| test_tagging.test | 10 | 0.000816s | 0.000808s | 0.000791s | byte equality observed |
| test_time_generator.test | 10 | 0.000803s | 0.000806s | 0.000807s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001113s | 0.001205s | 0.001198s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000977s | 0.001014s | 0.001012s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004437s | 0.004179s | 0.004383s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001155s | 0.001233s | 0.001253s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.000996s | 0.001018s | 0.001038s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004512s | 0.004405s | 0.004744s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000978s | 0.001013s | 0.001022s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000855s | 0.000842s | 0.000836s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002283s | 0.002288s | 0.002279s | byte equality observed |
| test_to_chars.test | 10 | 0.000797s | 0.000792s | 0.000785s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000779s | 0.000786s | 0.000777s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000807s | 0.000814s | 0.000788s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000802s | 0.000787s | 0.000795s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000822s | 0.000808s | 0.000780s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000825s | 0.000818s | 0.000837s | byte equality observed |
| test_uuid.test | 10 | 0.000775s | 0.000804s | 0.000763s | byte equality observed |
| test_uuid_2.test | 10 | 0.000783s | 0.000772s | 0.000775s | byte equality observed |
| test_uuid_3.test | 10 | 0.000764s | 0.000779s | 0.000765s | byte equality observed |
| test_uuid_class.test | 10 | 0.000803s | 0.000797s | 0.000800s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000765s | 0.000801s | 0.000771s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000796s | 0.000805s | 0.000792s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000784s | 0.000813s | 0.000791s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000790s | 0.000783s | 0.000793s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000778s | 0.000786s | 0.000781s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000934s | 0.000943s | 0.000966s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000847s | 0.000835s | 0.000859s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000781s | 0.000802s | 0.000770s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000788s | 0.000789s | 0.000805s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000776s | 0.000792s | 0.000773s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
