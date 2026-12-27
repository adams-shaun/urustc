# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.356702 | 0.740529 | 0.920750 | 0.000776 | 0.000707 | 0.001451 |
| test_uuid.test | RUN | 0.212772 | 0.603795 | 0.659760 | 0.001688 | 0.001652 | 0.001426 |
| test_uuid_no_simd.test | RUN | 0.205749 | 0.578349 | 0.587137 | 0.001532 | 0.001558 | 0.001544 |
| test_uuid_2.test | RUN | 0.145845 | 0.444087 | 0.446976 | 0.001529 | 0.001399 | 0.001392 |
| test_uuid_3.test | RUN | 0.132881 | 0.312754 | 0.362704 | 0.001534 | 0.001689 | 0.001239 |
| test_alignment.test | RUN | 0.119747 | 0.274296 | 0.316174 | 0.001493 | 0.001497 | 0.001480 |
| test_alignment_2.test | RUN | 0.119205 | 0.266445 | 0.310144 | 0.001636 | 0.001462 | 0.001475 |
| test_attribute_packed.test | RUN | 0.126512 | 0.279920 | 0.326116 | 0.001688 | 0.001632 | 0.001377 |
| test_pragma_pack.test | RUN | 0.126170 | 0.279969 | 0.319364 | 0.001669 | 0.001578 | 0.001243 |
| test_data.test | RUN | 0.139267 | 0.492359 | 0.452885 | 0.001416 | 0.001546 | 0.001420 |
| test_comparison.test | RUN | 0.194462 | 0.581746 | 0.610119 | 0.001694 | 0.001779 | 0.001416 |
| test_comparison_no_simd.test | RUN | 0.193520 | 0.657576 | 0.552865 | 0.001481 | 0.001528 | 0.001456 |
| test_io.test | RUN | 0.250671 | 1.132289 | 0.925208 | 0.001821 | 0.001782 | 0.001452 |
| test_io_no_simd.test | RUN | 0.252438 | 1.090762 | 0.881911 | 0.001450 | 0.001573 | 0.001422 |
| test_io_2.test | RUN | 0.193054 | 1.138384 | 0.663406 | 0.001710 | 0.001559 | 0.001658 |
| test_io_2_no_simd.test | RUN | 0.180323 | 1.069123 | 0.615803 | 0.001230 | 0.001741 | 0.001410 |
| test_to_chars.test | RUN | 0.176971 | 0.720290 | 0.620823 | 0.001693 | 0.001701 | 0.001507 |
| test_to_chars_no_simd.test | RUN | 0.168274 | 0.716721 | 0.610637 | 0.001813 | 0.001586 | 0.001400 |
| test_to_chars_2.test | RUN | 0.210212 | 1.324276 | 0.749472 | 0.001349 | 0.001513 | 0.001222 |
| test_to_chars_2_no_simd.test | RUN | 0.207846 | 1.387012 | 0.672613 | 0.001445 | 0.001408 | 0.001460 |
| test_to_chars_3.test | RUN | 0.149335 | 0.469390 | 0.427222 | 0.001712 | 0.001415 | 0.001407 |
| test_from_chars.test | RUN | 0.157187 | 0.673042 | 0.498760 | 0.001271 | 0.001453 | 0.001496 |
| test_from_chars_no_simd.test | RUN | 0.131927 | 0.538209 | 0.437714 | 0.001468 | 0.001511 | 0.001222 |
| test_from_chars_2.test | RUN | 0.150261 | 0.624381 | 0.491550 | 0.001608 | 0.001595 | 0.001121 |
| test_from_chars_2_no_simd.test | RUN | 0.128128 | 0.483207 | 0.403863 | 0.001353 | 0.001732 | 0.001335 |
| test_uuid_from_string.test | RUN | 0.175913 | 0.708140 | 0.601719 | 0.001401 | 0.001706 | 0.001367 |
| test_uuid_from_string_2.test | RUN | 0.162275 | 0.642793 | 0.511475 | 0.001776 | 0.001653 | 0.001570 |
| test_uuid_from_string_3.test | RUN | 0.165311 | 0.636637 | 0.507133 | 0.001431 | 0.001641 | 0.001284 |
| test_uuid_clock.test | RUN | 0.105949 | 0.255918 | 0.307343 | 0.001287 | 0.001673 | 0.001509 |
| test_nil_generator.test | RUN | 0.121528 | 0.313335 | 0.357969 | 0.001484 | 0.001581 | 0.001561 |
| test_string_generator.test | RUN | 0.146151 | 0.499088 | 0.512759 | 0.001694 | 0.001773 | 0.001303 |
| test_string_generator_2.test | RUN | 0.160442 | 0.714717 | 0.572430 | 0.001440 | 0.001461 | 0.001436 |
| test_random_generator.test | RUN | 0.258851 | 1.345943 | 0.852465 | 0.059235 | 0.059143 | 0.059257 |
| test_random_generator_2.test | RUN | 0.181236 | 0.534618 | 0.542348 | 0.001313 | 0.001713 | 0.001412 |
| test_name_generator.test | RUN | 0.170973 | 1.739768 | 0.615374 | 0.001395 | 0.001698 | 0.001498 |
| test_namespaces.test | RUN | 0.134798 | 0.383241 | 0.423431 | 0.001622 | 0.001670 | 0.001409 |
| test_name_generator_md5.test | RUN | 0.179322 | 0.843374 | 0.586286 | 0.001588 | 0.001658 | 0.001631 |
| test_name_generator_sha1.test | RUN | 0.172473 | 2.497066 | 0.587422 | 0.001318 | 0.001631 | 0.001486 |
| test_time_generator.test | RUN | 0.181824 | 0.530021 | 0.564154 | 0.001470 | 0.001722 | 0.001467 |
| test_time_generator_v1.test | RUN | 0.204694 | 0.570454 | 0.614581 | 0.002000 | 0.002080 | 0.001936 |
| test_time_generator_v1_2.test | RUN | 0.196809 | 0.558436 | 0.577139 | 0.001834 | 0.001956 | 0.001880 |
| test_time_generator_v1_3.test | RUN | 0.213930 | 0.583727 | 0.653709 | 0.003040 | 0.003774 | 0.004195 |
| test_time_generator_v6.test | RUN | 0.203676 | 0.593839 | 0.630807 | 0.001768 | 0.002170 | 0.003939 |
| test_time_generator_v6_2.test | RUN | 0.202147 | 0.554813 | 0.584178 | 0.001705 | 0.001856 | 0.001688 |
| test_time_generator_v6_3.test | RUN | 0.219710 | 0.572114 | 0.697128 | 0.003568 | 0.003254 | 0.004045 |
| test_time_generator_v7.test | RUN | 0.195278 | 0.574899 | 0.577213 | 0.001632 | 0.001962 | 0.001728 |
| test_time_generator_v7_2.test | RUN | 0.184590 | 0.498264 | 0.560498 | 0.001593 | 0.001801 | 0.001548 |
| test_time_generator_v7_3.test | RUN | 0.187507 | 0.634058 | 0.559376 | 0.030344 | 0.030429 | 0.030105 |
| test_serialization.test | RUN | 0.340756 | 0.990126 | 1.050729 | 0.001936 | 0.001676 | 0.001874 |
| test_tagging.test | RUN | 0.184369 | 0.590795 | 0.572165 | 0.001517 | 0.001514 | 0.001377 |
| test_uuid_class.test | RUN | 0.191818 | 0.541980 | 0.612557 | 0.001409 | 0.001689 | 0.001537 |
| test_uuid_in_map.test | RUN | 0.212770 | 0.608826 | 0.648189 | 0.001359 | 0.001711 | 0.001439 |
| test_hash.test | RUN | 0.222236 | 0.540812 | 0.611654 | 0.001691 | 0.001586 | 0.001459 |
| test_hash_value.test | RUN | 0.157476 | 0.385813 | 0.432280 | 0.004058 | 0.003952 | 0.003721 |
| test_std_unordered.test | RUN | 0.200717 | 0.615745 | 0.594622 | 0.001388 | 0.001765 | 0.001598 |
| test_boost_unordered.test | RUN | 0.279896 | 0.802958 | 0.782188 | 0.001596 | 0.001497 | 0.001251 |
| test_detail_md5.test | RUN | 0.135614 | 0.385116 | 0.438335 | 0.001665 | 0.001627 | 0.001336 |
| test_detail_sha1.test | RUN | 0.125269 | 0.477151 | 0.389451 | 0.006966 | 0.007045 | 0.006339 |
| test_detail_endian.test | RUN | 0.100885 | 0.279877 | 0.292546 | 0.001346 | 0.001431 | 0.001396 |
| test_detail_chacha20.test | RUN | 0.110992 | 0.341425 | 0.296523 | 0.001828 | 0.001478 | 0.001343 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.093053 | 0.190362 | 0.236978 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.098609 | 0.192187 | 0.233524 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.168618 | 0.393592 | 0.423011 | 0.001950 | 0.001712 | 0.001400 |
| test_bench_random.test | RUN | 0.185645 | 0.514604 | 0.575700 | 0.312101 | 0.312832 | 0.312389 |
| test_entropy_error.test | RUN | 0.093079 | 0.228777 | 0.266976 | 0.001544 | 0.001640 | 0.001524 |
| test_detail_random_provider.test | RUN | 0.179629 | 0.410748 | 0.518002 | 0.003036 | 0.003013 | 0.003394 |
| test_constants.test | RUN | 0.140627 | 0.341127 | 0.425212 | 0.001706 | 0.001572 | 0.001366 |
| test_uuid_cx.test | COMPILE | 0.066939 | 0.172109 | 0.193913 | — | — | — |
| test_uuid_cx2.test | RUN | 0.138543 | 0.409696 | 0.410305 | 0.001248 | 0.001421 | 0.001612 |
| test_uuid_cx3.test | RUN | 0.127113 | 0.330107 | 0.421090 | 0.001393 | 0.001496 | 0.001202 |
| test_uuid_cx3_no_simd.test | RUN | 0.100308 | 0.317112 | 0.352733 | 0.001561 | 0.001402 | 0.001534 |
| test_hash_value_cx.test | RUN | 0.123981 | 0.306373 | 0.370477 | 0.001691 | 0.001434 | 0.001276 |
| test_string_generator_cx.test | RUN | 0.135038 | 0.374108 | 0.431052 | 0.001804 | 0.001362 | 0.001676 |
| test_string_generator_cx2.test | RUN | 0.167117 | 0.464752 | 0.494100 | 0.001434 | 0.001514 | 0.001299 |
| test_constants_cx.test | RUN | 0.117667 | 0.265342 | 0.329919 | 0.001522 | 0.001488 | 0.001554 |
| test_from_chars_cx.test | RUN | 0.150130 | 0.497261 | 0.456679 | 0.001700 | 0.001704 | 0.001426 |
| test_from_chars_cx2.test | RUN | 0.155942 | 0.608573 | 0.483918 | 0.001605 | 0.001256 | 0.001544 |
| test_to_chars_cx.test | RUN | 0.153722 | 0.574264 | 0.498227 | 0.001610 | 0.001398 | 0.001163 |
| test_uuid_from_string_cx.test | RUN | 0.163701 | 0.580576 | 0.512704 | 0.001282 | 0.001082 | 0.001200 |
| quick.test | RUN | 0.172067 | 0.472759 | 0.501185 | 0.005222 | 0.001143 | 0.001034 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008×† | 0.998×, 1.017× | 0.904× |
| clang | 0.998× | 0.997×, 0.999× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000846s | 0.000834s | 0.000834s | byte equality observed |
| test_alignment.test | 10 | 0.000851s | 0.000838s | 0.000833s | byte equality observed |
| test_alignment_2.test | 10 | 0.000831s | 0.000828s | 0.000840s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000810s | 0.000806s | 0.000825s | byte equality observed |
| test_bench_random.test | 1 | 0.323313s | 0.323076s | 0.322941s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001387s | 0.001384s | 0.001421s | byte equality observed |
| test_comparison.test | 10 | 0.000817s | 0.000823s | 0.000832s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000827s | 0.000815s | 0.000847s | byte equality observed |
| test_constants.test | 10 | 0.000797s | 0.000815s | 0.000806s | byte equality observed |
| test_constants_cx.test | 10 | 0.000766s | 0.000792s | 0.000794s | byte equality observed |
| test_data.test | 10 | 0.000799s | 0.000820s | 0.000804s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000794s | 0.000819s | 0.000793s | byte equality observed |
| test_detail_endian.test | 10 | 0.000788s | 0.000832s | 0.000806s | byte equality observed |
| test_detail_md5.test | 10 | 0.000827s | 0.000855s | 0.000825s | byte equality observed |
| test_detail_random_provider.test | 8 | 0.002396s | 0.002429s | 0.002403s | byte equality observed |
| test_detail_sha1.test | 4 | 0.004795s | 0.005406s | 0.004031s | byte equality observed |
| test_entropy_error.test | 10 | 0.000830s | 0.000832s | 0.000817s | byte equality observed |
| test_from_chars.test | 10 | 0.000822s | 0.000826s | 0.000815s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000808s | 0.000837s | 0.000812s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000821s | 0.000844s | 0.000823s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000804s | 0.000843s | 0.000826s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000823s | 0.000842s | 0.000816s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000810s | 0.000847s | 0.000814s | byte equality observed |
| test_hash.test | 10 | 0.001380s | 0.001343s | 0.001373s | byte equality observed |
| test_hash_value.test | 7 | 0.002711s | 0.002720s | 0.002688s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000807s | 0.000843s | 0.000821s | byte equality observed |
| test_include1.test | 10 | 0.000393s | 0.000396s | 0.000789s | byte equality observed |
| test_io.test | 10 | 0.000875s | 0.000902s | 0.000859s | byte equality observed |
| test_io_2.test | 10 | 0.000904s | 0.000918s | 0.000904s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000926s | 0.000958s | 0.000918s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000900s | 0.000899s | 0.000914s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000839s | 0.000852s | 0.000854s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000857s | 0.000885s | 0.000848s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000866s | 0.000873s | 0.000852s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000878s | 0.000903s | 0.000854s | byte equality observed |
| test_namespaces.test | 10 | 0.000841s | 0.000851s | 0.000820s | byte equality observed |
| test_nil_generator.test | 10 | 0.000840s | 0.000863s | 0.000828s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000816s | 0.000813s | 0.000788s | byte equality observed |
| test_random_generator.test | 1 | 0.061366s | 0.061416s | 0.061354s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000824s | 0.000795s | 0.000817s | byte equality observed |
| test_serialization.test | 10 | 0.000903s | 0.000894s | 0.000884s | byte equality observed |
| test_std_unordered.test | 10 | 0.001420s | 0.001415s | 0.001432s | byte equality observed |
| test_string_generator.test | 10 | 0.000893s | 0.000863s | 0.000888s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000866s | 0.000881s | 0.000848s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000837s | 0.000881s | 0.000851s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000855s | 0.000893s | 0.000872s | byte equality observed |
| test_tagging.test | 10 | 0.000884s | 0.000907s | 0.000871s | byte equality observed |
| test_time_generator.test | 10 | 0.000867s | 0.000892s | 0.000844s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001155s | 0.001260s | 0.001215s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001028s | 0.001078s | 0.001070s | byte equality observed |
| test_time_generator_v1_3.test | 7 | 0.003070s | 0.003017s | 0.002972s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001153s | 0.001264s | 0.001252s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001046s | 0.001062s | 0.001059s | byte equality observed |
| test_time_generator_v6_3.test | 7 | 0.003023s | 0.003026s | 0.003027s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001031s | 0.001085s | 0.001089s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001243s | 0.001238s | 0.001114s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.031703s | 0.031705s | 0.031008s | byte equality observed |
| test_to_chars.test | 10 | 0.000861s | 0.000850s | 0.000859s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000854s | 0.000849s | 0.000834s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000868s | 0.000891s | 0.000844s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000871s | 0.000851s | 0.000835s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000872s | 0.000848s | 0.000843s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000905s | 0.000899s | 0.000901s | byte equality observed |
| test_uuid.test | 10 | 0.000871s | 0.000867s | 0.000859s | byte equality observed |
| test_uuid_2.test | 10 | 0.000861s | 0.000863s | 0.000846s | byte equality observed |
| test_uuid_3.test | 10 | 0.000850s | 0.000868s | 0.000834s | byte equality observed |
| test_uuid_class.test | 10 | 0.000873s | 0.000892s | 0.000874s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000878s | 0.000863s | 0.000849s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000850s | 0.000847s | 0.000860s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000852s | 0.000890s | 0.000844s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000841s | 0.000857s | 0.000844s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000861s | 0.000881s | 0.000844s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000989s | 0.000985s | 0.000993s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000911s | 0.000905s | 0.000907s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000845s | 0.000850s | 0.000837s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000863s | 0.000864s | 0.000859s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000835s | 0.000874s | 0.000861s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
