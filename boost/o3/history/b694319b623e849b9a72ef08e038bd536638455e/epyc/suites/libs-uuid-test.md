# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.595305 | 1.274114 | 2.205141 | 0.000870 | 0.000808 | 0.001943 |
| test_uuid.test | RUN | 0.366236 | 1.057390 | 1.576010 | 0.001957 | 0.001908 | 0.001966 |
| test_uuid_no_simd.test | RUN | 0.358986 | 0.992719 | 1.364592 | 0.002026 | 0.001745 | 0.001860 |
| test_uuid_2.test | RUN | 0.239141 | 0.749495 | 1.017820 | 0.001615 | 0.001822 | 0.001334 |
| test_uuid_3.test | RUN | 0.206589 | 0.550816 | 0.852836 | 0.002080 | 0.001917 | 0.001766 |
| test_alignment.test | RUN | 0.190072 | 0.479627 | 0.725289 | 0.001835 | 0.001934 | 0.002020 |
| test_alignment_2.test | RUN | 0.200025 | 0.466186 | 0.759674 | 0.001698 | 0.001789 | 0.001657 |
| test_attribute_packed.test | RUN | 0.206667 | 0.475134 | 0.763454 | 0.001989 | 0.002058 | 0.001672 |
| test_pragma_pack.test | RUN | 0.196075 | 0.476108 | 0.733281 | 0.001978 | 0.001999 | 0.002085 |
| test_data.test | RUN | 0.229133 | 0.854058 | 1.023256 | 0.001787 | 0.002027 | 0.002005 |
| test_comparison.test | RUN | 0.321343 | 1.001623 | 1.444577 | 0.002457 | 0.002006 | 0.001708 |
| test_comparison_no_simd.test | RUN | 0.324456 | 1.131424 | 1.314219 | 0.001871 | 0.001695 | 0.001715 |
| test_io.test | RUN | 0.405762 | 1.841216 | 1.975710 | 0.002074 | 0.002135 | 0.002222 |
| test_io_no_simd.test | RUN | 0.413507 | 1.810516 | 1.896204 | 0.001531 | 0.001946 | 0.002170 |
| test_io_2.test | RUN | 0.318893 | 1.870817 | 1.378675 | 0.001931 | 0.001971 | 0.001980 |
| test_io_2_no_simd.test | RUN | 0.292542 | 1.765445 | 1.325083 | 0.002120 | 0.001984 | 0.002040 |
| test_to_chars.test | RUN | 0.287104 | 1.185438 | 1.342195 | 0.002000 | 0.002190 | 0.002054 |
| test_to_chars_no_simd.test | RUN | 0.273680 | 1.223728 | 1.255424 | 0.001810 | 0.002152 | 0.002127 |
| test_to_chars_2.test | RUN | 0.347266 | 2.181191 | 1.566100 | 0.001930 | 0.001902 | 0.002007 |
| test_to_chars_2_no_simd.test | RUN | 0.349317 | 2.338814 | 1.408532 | 0.001742 | 0.001900 | 0.001990 |
| test_to_chars_3.test | RUN | 0.231224 | 0.796934 | 0.933692 | 0.001824 | 0.001992 | 0.001826 |
| test_from_chars.test | RUN | 0.255284 | 1.137682 | 1.125612 | 0.001853 | 0.001685 | 0.001696 |
| test_from_chars_no_simd.test | RUN | 0.222083 | 0.905210 | 0.914385 | 0.001710 | 0.001746 | 0.001850 |
| test_from_chars_2.test | RUN | 0.253472 | 1.065133 | 1.087272 | 0.001817 | 0.001972 | 0.001894 |
| test_from_chars_2_no_simd.test | RUN | 0.216585 | 0.830647 | 0.888872 | 0.001539 | 0.001886 | 0.002188 |
| test_uuid_from_string.test | RUN | 0.307430 | 1.163546 | 1.311923 | 0.001362 | 0.001728 | 0.001614 |
| test_uuid_from_string_2.test | RUN | 0.264691 | 1.068292 | 1.097997 | 0.002038 | 0.002253 | 0.002307 |
| test_uuid_from_string_3.test | RUN | 0.269908 | 1.060720 | 1.177969 | 0.001830 | 0.002183 | 0.002210 |
| test_uuid_clock.test | RUN | 0.181508 | 0.458646 | 0.721313 | 0.001940 | 0.002058 | 0.001818 |
| test_nil_generator.test | RUN | 0.210234 | 0.529841 | 0.845147 | 0.002005 | 0.002013 | 0.001825 |
| test_string_generator.test | RUN | 0.259768 | 0.858713 | 1.086276 | 0.001984 | 0.002176 | 0.002120 |
| test_string_generator_2.test | RUN | 0.281064 | 1.218930 | 1.213286 | 0.001687 | 0.001753 | 0.002018 |
| test_random_generator.test | RUN | 0.429875 | 2.331113 | 1.891782 | 0.003169 | 0.003387 | 0.003346 |
| test_random_generator_2.test | RUN | 0.316068 | 0.927456 | 1.298243 | 0.001627 | 0.001930 | 0.001872 |
| test_name_generator.test | RUN | 0.288834 | 3.009545 | 1.338935 | 0.001718 | 0.002095 | 0.001968 |
| test_namespaces.test | RUN | 0.228963 | 0.651893 | 0.923624 | 0.001936 | 0.002168 | 0.001810 |
| test_name_generator_md5.test | RUN | 0.283345 | 1.407997 | 1.284574 | 0.001854 | 0.001972 | 0.001872 |
| test_name_generator_sha1.test | RUN | 0.271744 | 4.470170 | 1.273293 | 0.001813 | 0.002145 | 0.001867 |
| test_time_generator.test | RUN | 0.309677 | 0.892360 | 1.294063 | 0.001812 | 0.001932 | 0.002068 |
| test_time_generator_v1.test | RUN | 0.340107 | 0.993575 | 1.386078 | 0.002416 | 0.002592 | 0.002664 |
| test_time_generator_v1_2.test | RUN | 0.338179 | 0.918793 | 1.347876 | 0.002130 | 0.002396 | 0.002407 |
| test_time_generator_v1_3.test | RUN | 0.375160 | 0.972550 | 1.495048 | 0.006590 | 0.005987 | 0.005262 |
| test_time_generator_v6.test | RUN | 0.344482 | 0.990718 | 1.466318 | 0.002094 | 0.002724 | 0.002802 |
| test_time_generator_v6_2.test | RUN | 0.346844 | 0.931588 | 1.330288 | 0.002090 | 0.002457 | 0.002358 |
| test_time_generator_v6_3.test | RUN | 0.362616 | 0.982698 | 1.525959 | 0.005440 | 0.005498 | 0.004438 |
| test_time_generator_v7.test | RUN | 0.335919 | 0.975431 | 1.392092 | 0.002150 | 0.002272 | 0.002299 |
| test_time_generator_v7_2.test | RUN | 0.310229 | 0.875223 | 1.285612 | 0.001870 | 0.002104 | 0.001948 |
| test_time_generator_v7_3.test | RUN | 0.320471 | 1.125871 | 1.313741 | 0.002736 | 0.003144 | 0.003036 |
| test_serialization.test | RUN | 0.554532 | 1.672732 | 2.267717 | 0.002298 | 0.001670 | 0.002106 |
| test_tagging.test | RUN | 0.319662 | 1.065995 | 1.339797 | 0.001744 | 0.001885 | 0.001637 |
| test_uuid_class.test | RUN | 0.332429 | 0.954103 | 1.401827 | 0.001859 | 0.001829 | 0.001601 |
| test_uuid_in_map.test | RUN | 0.359915 | 1.073088 | 1.486030 | 0.001824 | 0.001836 | 0.002020 |
| test_hash.test | RUN | 0.351954 | 0.990611 | 1.420180 | 0.001883 | 0.001909 | 0.002053 |
| test_hash_value.test | RUN | 0.259573 | 0.678299 | 1.036750 | 0.006188 | 0.005854 | 0.005234 |
| test_std_unordered.test | RUN | 0.345742 | 1.093218 | 1.477662 | 0.001932 | 0.002173 | 0.001952 |
| test_boost_unordered.test | RUN | 0.467221 | 1.423850 | 1.755926 | 0.001482 | 0.001833 | 0.001979 |
| test_detail_md5.test | RUN | 0.230494 | 0.686835 | 0.984323 | 0.001706 | 0.001782 | 0.002060 |
| test_detail_sha1.test | RUN | 0.209274 | 0.861960 | 0.873604 | 0.013670 | 0.010959 | 0.011916 |
| test_detail_endian.test | RUN | 0.169428 | 0.502116 | 0.639093 | 0.001986 | 0.002040 | 0.002011 |
| test_detail_chacha20.test | RUN | 0.185138 | 0.613746 | 0.680660 | 0.001954 | 0.001845 | 0.002004 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.161914 | 0.353427 | 0.559679 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.161691 | 0.360767 | 0.563554 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.273354 | 0.697419 | 1.035984 | 0.002008 | 0.002094 | 0.002025 |
| test_bench_random.test | RUN | 0.309733 | 0.914393 | 1.350726 | 0.009344 | 0.008694 | 0.008591 |
| test_entropy_error.test | RUN | 0.153083 | 0.407493 | 0.605425 | 0.001919 | 0.002106 | 0.002058 |
| test_detail_random_provider.test | RUN | 0.289505 | 0.697054 | 1.192221 | 0.001938 | 0.001950 | 0.001873 |
| test_constants.test | RUN | 0.231581 | 0.642609 | 0.900160 | 0.001566 | 0.002112 | 0.001769 |
| test_uuid_cx.test | COMPILE | 0.137907 | 0.320725 | 0.479017 | — | — | — |
| test_uuid_cx2.test | RUN | 0.244223 | 0.742739 | 1.016734 | 0.001882 | 0.001989 | 0.001952 |
| test_uuid_cx3.test | RUN | 0.215849 | 0.581479 | 0.908732 | 0.001664 | 0.001870 | 0.002030 |
| test_uuid_cx3_no_simd.test | RUN | 0.200627 | 0.553736 | 0.768006 | 0.001701 | 0.001758 | 0.002054 |
| test_hash_value_cx.test | RUN | 0.204144 | 0.527642 | 0.842837 | 0.001951 | 0.002046 | 0.001822 |
| test_string_generator_cx.test | RUN | 0.224128 | 0.650293 | 0.902031 | 0.001733 | 0.001933 | 0.001937 |
| test_string_generator_cx2.test | RUN | 0.289550 | 0.797124 | 1.062860 | 0.001729 | 0.002090 | 0.001879 |
| test_constants_cx.test | RUN | 0.194734 | 0.472991 | 0.759771 | 0.001897 | 0.001330 | 0.001649 |
| test_from_chars_cx.test | RUN | 0.250842 | 0.876508 | 1.031242 | 0.001832 | 0.002065 | 0.001942 |
| test_from_chars_cx2.test | RUN | 0.250372 | 1.053862 | 1.082553 | 0.001776 | 0.001948 | 0.002062 |
| test_to_chars_cx.test | RUN | 0.261437 | 0.964425 | 1.173385 | 0.001876 | 0.001880 | 0.001786 |
| test_uuid_from_string_cx.test | RUN | 0.271908 | 1.002494 | 1.101471 | 0.001360 | 0.001415 | 0.001385 |
| quick.test | RUN | 0.283913 | 0.757295 | 1.018730 | 0.001169 | 0.001360 | 0.001618 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.982× | 0.983×, 0.981× | 0.996× |
| clang | 0.987× | 0.990×, 0.985× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001426s | 0.001401s | 0.001398s | byte equality observed |
| test_alignment.test | 10 | 0.001434s | 0.001376s | 0.001415s | byte equality observed |
| test_alignment_2.test | 10 | 0.001408s | 0.001407s | 0.001422s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001384s | 0.001433s | 0.001384s | byte equality observed |
| test_bench_random.test | 3 | 0.008215s | 0.008211s | 0.008209s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001441s | 0.001428s | 0.001452s | byte equality observed |
| test_comparison.test | 10 | 0.001448s | 0.001425s | 0.001394s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001449s | 0.001466s | 0.001419s | byte equality observed |
| test_constants.test | 10 | 0.001431s | 0.001438s | 0.001427s | byte equality observed |
| test_constants_cx.test | 10 | 0.001412s | 0.001399s | 0.001415s | byte equality observed |
| test_data.test | 10 | 0.001411s | 0.001399s | 0.001423s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001429s | 0.001418s | 0.001426s | byte equality observed |
| test_detail_endian.test | 10 | 0.001417s | 0.001461s | 0.001398s | byte equality observed |
| test_detail_md5.test | 10 | 0.001444s | 0.001468s | 0.001460s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001425s | 0.001447s | 0.001445s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012806s | 0.010283s | 0.010390s | byte equality observed |
| test_entropy_error.test | 10 | 0.001380s | 0.001384s | 0.001402s | byte equality observed |
| test_from_chars.test | 10 | 0.001392s | 0.001373s | 0.001421s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001406s | 0.001394s | 0.001392s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001411s | 0.001393s | 0.001439s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001418s | 0.001426s | 0.001421s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001417s | 0.001446s | 0.001404s | byte equality observed |
| test_from_chars_no_simd.test | 9 | 0.001431s | 0.001413s | 0.001420s | byte equality observed |
| test_hash.test | 9 | 0.001426s | 0.001404s | 0.001410s | byte equality observed |
| test_hash_value.test | 5 | 0.005520s | 0.005222s | 0.005179s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001396s | 0.001405s | 0.001388s | byte equality observed |
| test_include1.test | 10 | 0.000631s | 0.000646s | 0.001374s | byte equality observed |
| test_io.test | 10 | 0.001471s | 0.001489s | 0.001489s | byte equality observed |
| test_io_2.test | 10 | 0.001586s | 0.001581s | 0.001580s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001603s | 0.001637s | 0.001631s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001540s | 0.001505s | 0.001534s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001410s | 0.001457s | 0.001439s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001475s | 0.001458s | 0.001471s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001456s | 0.001463s | 0.001461s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001474s | 0.001477s | 0.001475s | byte equality observed |
| test_namespaces.test | 10 | 0.001462s | 0.001421s | 0.001406s | byte equality observed |
| test_nil_generator.test | 10 | 0.001413s | 0.001381s | 0.001419s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001425s | 0.001422s | 0.001393s | byte equality observed |
| test_random_generator.test | 7 | 0.002863s | 0.002829s | 0.002821s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001440s | 0.001436s | 0.001404s | byte equality observed |
| test_serialization.test | 10 | 0.001523s | 0.001562s | 0.001502s | byte equality observed |
| test_std_unordered.test | 10 | 0.001490s | 0.001529s | 0.001510s | byte equality observed |
| test_string_generator.test | 10 | 0.001566s | 0.001573s | 0.001576s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001471s | 0.001465s | 0.001457s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001433s | 0.001429s | 0.001421s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001462s | 0.001433s | 0.001458s | byte equality observed |
| test_tagging.test | 10 | 0.001446s | 0.001405s | 0.001440s | byte equality observed |
| test_time_generator.test | 10 | 0.001453s | 0.001464s | 0.001450s | byte equality observed |
| test_time_generator_v1.test | 9 | 0.001980s | 0.002113s | 0.002112s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001770s | 0.001768s | 0.001805s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004533s | 0.004500s | 0.004527s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001974s | 0.002084s | 0.002150s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001734s | 0.001804s | 0.001794s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004529s | 0.004418s | 0.004657s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001763s | 0.001774s | 0.001814s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001523s | 0.001497s | 0.001493s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002452s | 0.002456s | 0.002449s | byte equality observed |
| test_to_chars.test | 10 | 0.001507s | 0.001502s | 0.001460s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001423s | 0.001496s | 0.001483s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001465s | 0.001475s | 0.001477s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001442s | 0.001435s | 0.001401s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001435s | 0.001446s | 0.001431s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001515s | 0.001573s | 0.001504s | byte equality observed |
| test_uuid.test | 10 | 0.001415s | 0.001418s | 0.001454s | byte equality observed |
| test_uuid_2.test | 10 | 0.001445s | 0.001471s | 0.001449s | byte equality observed |
| test_uuid_3.test | 10 | 0.001442s | 0.001414s | 0.001392s | byte equality observed |
| test_uuid_class.test | 10 | 0.001464s | 0.001460s | 0.001481s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001408s | 0.001443s | 0.001430s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001449s | 0.001442s | 0.001452s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001404s | 0.001446s | 0.001425s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001443s | 0.001438s | 0.001434s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001423s | 0.001468s | 0.001409s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001864s | 0.001803s | 0.001859s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001552s | 0.001517s | 0.001563s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001442s | 0.001425s | 0.001422s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001437s | 0.001456s | 0.001436s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001412s | 0.001443s | 0.001448s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
