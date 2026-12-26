# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.623626 | 1.358224 | 2.317894 | 0.000946 | 0.000885 | 0.001982 |
| test_uuid.test | RUN | 0.386632 | 1.060148 | 1.615990 | 0.001940 | 0.002132 | 0.002027 |
| test_uuid_no_simd.test | RUN | 0.379118 | 1.063439 | 1.386167 | 0.001948 | 0.001975 | 0.002000 |
| test_uuid_2.test | RUN | 0.252936 | 0.742106 | 1.038789 | 0.001764 | 0.002184 | 0.001721 |
| test_uuid_3.test | RUN | 0.210121 | 0.537462 | 0.851926 | 0.001966 | 0.002224 | 0.001676 |
| test_alignment.test | RUN | 0.198036 | 0.484762 | 0.739511 | 0.002011 | 0.001934 | 0.002023 |
| test_alignment_2.test | RUN | 0.200813 | 0.501580 | 0.789940 | 0.001983 | 0.002167 | 0.001767 |
| test_attribute_packed.test | RUN | 0.199043 | 0.482706 | 0.771830 | 0.002000 | 0.002054 | 0.001777 |
| test_pragma_pack.test | RUN | 0.200742 | 0.476376 | 0.729158 | 0.001840 | 0.002170 | 0.001862 |
| test_data.test | RUN | 0.235434 | 0.874834 | 1.055403 | 0.001737 | 0.002133 | 0.001841 |
| test_comparison.test | RUN | 0.347915 | 1.033263 | 1.468265 | 0.002218 | 0.002244 | 0.001762 |
| test_comparison_no_simd.test | RUN | 0.324773 | 1.159913 | 1.347787 | 0.001944 | 0.001976 | 0.002098 |
| test_io.test | RUN | 0.432535 | 1.899909 | 2.032977 | 0.002238 | 0.002139 | 0.002366 |
| test_io_no_simd.test | RUN | 0.449755 | 1.834567 | 1.948198 | 0.001988 | 0.002065 | 0.002096 |
| test_io_2.test | RUN | 0.330563 | 1.923385 | 1.501122 | 0.001964 | 0.002072 | 0.002214 |
| test_io_2_no_simd.test | RUN | 0.311154 | 1.832841 | 1.280306 | 0.001994 | 0.001950 | 0.002388 |
| test_to_chars.test | RUN | 0.297070 | 1.225548 | 1.364334 | 0.002140 | 0.002284 | 0.002176 |
| test_to_chars_no_simd.test | RUN | 0.299742 | 1.262465 | 1.298487 | 0.002116 | 0.002098 | 0.002162 |
| test_to_chars_2.test | RUN | 0.365485 | 2.211066 | 1.528876 | 0.002074 | 0.001978 | 0.002052 |
| test_to_chars_2_no_simd.test | RUN | 0.383001 | 2.377692 | 1.456760 | 0.002028 | 0.001790 | 0.002060 |
| test_to_chars_3.test | RUN | 0.251312 | 0.810503 | 1.026733 | 0.001741 | 0.001728 | 0.001971 |
| test_from_chars.test | RUN | 0.275988 | 1.151329 | 1.135479 | 0.001723 | 0.002092 | 0.002023 |
| test_from_chars_no_simd.test | RUN | 0.228627 | 0.921174 | 0.929289 | 0.001978 | 0.002040 | 0.002052 |
| test_from_chars_2.test | RUN | 0.266057 | 1.114883 | 1.112390 | 0.001876 | 0.002098 | 0.001704 |
| test_from_chars_2_no_simd.test | RUN | 0.220437 | 0.839538 | 0.931949 | 0.001830 | 0.002155 | 0.001730 |
| test_uuid_from_string.test | RUN | 0.317000 | 1.217084 | 1.328206 | 0.002130 | 0.002020 | 0.001703 |
| test_uuid_from_string_2.test | RUN | 0.291687 | 1.095874 | 1.150838 | 0.002334 | 0.002400 | 0.002379 |
| test_uuid_from_string_3.test | RUN | 0.281105 | 1.102718 | 1.169685 | 0.001944 | 0.002041 | 0.002294 |
| test_uuid_clock.test | RUN | 0.186869 | 0.454122 | 0.724559 | 0.001840 | 0.002204 | 0.002003 |
| test_nil_generator.test | RUN | 0.217632 | 0.539290 | 0.819604 | 0.001924 | 0.002020 | 0.001972 |
| test_string_generator.test | RUN | 0.267917 | 0.886873 | 1.164222 | 0.002074 | 0.002253 | 0.002157 |
| test_string_generator_2.test | RUN | 0.293230 | 1.239604 | 1.249671 | 0.001789 | 0.002077 | 0.002114 |
| test_random_generator.test | RUN | 0.461483 | 2.412969 | 1.918929 | 0.003370 | 0.003418 | 0.003489 |
| test_random_generator_2.test | RUN | 0.335806 | 0.933765 | 1.349626 | 0.001754 | 0.002282 | 0.002047 |
| test_name_generator.test | RUN | 0.298465 | 3.152264 | 1.418968 | 0.001914 | 0.002069 | 0.002016 |
| test_namespaces.test | RUN | 0.243404 | 0.676483 | 0.916109 | 0.001754 | 0.002040 | 0.001774 |
| test_name_generator_md5.test | RUN | 0.309226 | 1.451903 | 1.326043 | 0.002048 | 0.002254 | 0.002087 |
| test_name_generator_sha1.test | RUN | 0.297704 | 4.577356 | 1.300081 | 0.001916 | 0.001972 | 0.002040 |
| test_time_generator.test | RUN | 0.318163 | 0.935307 | 1.313885 | 0.001910 | 0.002124 | 0.002041 |
| test_time_generator_v1.test | RUN | 0.357090 | 0.992043 | 1.491640 | 0.002568 | 0.002702 | 0.002737 |
| test_time_generator_v1_2.test | RUN | 0.349134 | 0.958076 | 1.397489 | 0.002481 | 0.002434 | 0.002479 |
| test_time_generator_v1_3.test | RUN | 0.390005 | 0.991407 | 1.553058 | 0.005349 | 0.005454 | 0.005242 |
| test_time_generator_v6.test | RUN | 0.353382 | 1.024133 | 1.476392 | 0.002638 | 0.002971 | 0.002906 |
| test_time_generator_v6_2.test | RUN | 0.357989 | 0.957743 | 1.396215 | 0.002156 | 0.002574 | 0.002497 |
| test_time_generator_v6_3.test | RUN | 0.389238 | 1.011902 | 1.550658 | 0.006472 | 0.006538 | 0.004626 |
| test_time_generator_v7.test | RUN | 0.336543 | 1.016934 | 1.437237 | 0.002364 | 0.002423 | 0.002258 |
| test_time_generator_v7_2.test | RUN | 0.327202 | 0.904194 | 1.297581 | 0.001719 | 0.002042 | 0.002038 |
| test_time_generator_v7_3.test | RUN | 0.333411 | 1.151274 | 1.348216 | 0.002950 | 0.003330 | 0.003219 |
| test_serialization.test | RUN | 0.570408 | 1.708789 | 2.311107 | 0.002262 | 0.002081 | 0.002182 |
| test_tagging.test | RUN | 0.335677 | 1.107491 | 1.393404 | 0.001966 | 0.001790 | 0.002070 |
| test_uuid_class.test | RUN | 0.341160 | 0.985255 | 1.436080 | 0.001892 | 0.001988 | 0.001700 |
| test_uuid_in_map.test | RUN | 0.376485 | 1.112454 | 1.560583 | 0.001931 | 0.001940 | 0.002048 |
| test_hash.test | RUN | 0.380534 | 1.025344 | 1.462372 | 0.001865 | 0.002105 | 0.002121 |
| test_hash_value.test | RUN | 0.270054 | 0.690767 | 1.097311 | 0.006052 | 0.006160 | 0.005968 |
| test_std_unordered.test | RUN | 0.350824 | 1.119557 | 1.394284 | 0.002130 | 0.002158 | 0.002138 |
| test_boost_unordered.test | RUN | 0.484121 | 1.468063 | 1.864834 | 0.001771 | 0.001958 | 0.002216 |
| test_detail_md5.test | RUN | 0.225601 | 0.718816 | 1.055347 | 0.002044 | 0.001789 | 0.002025 |
| test_detail_sha1.test | RUN | 0.226873 | 0.903101 | 0.858054 | 0.013634 | 0.011264 | 0.011280 |
| test_detail_endian.test | RUN | 0.183647 | 0.542038 | 0.691137 | 0.001850 | 0.002018 | 0.002050 |
| test_detail_chacha20.test | RUN | 0.188122 | 0.636063 | 0.701324 | 0.002142 | 0.002054 | 0.002034 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.165043 | 0.378156 | 0.615444 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.172037 | 0.364019 | 0.568757 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.285215 | 0.723419 | 1.054931 | 0.002031 | 0.002080 | 0.001916 |
| test_bench_random.test | RUN | 0.320230 | 0.944125 | 1.367200 | 0.008687 | 0.008826 | 0.008810 |
| test_entropy_error.test | RUN | 0.159046 | 0.421800 | 0.625521 | 0.001917 | 0.002167 | 0.002060 |
| test_detail_random_provider.test | RUN | 0.307648 | 0.728138 | 1.207391 | 0.001722 | 0.001862 | 0.001732 |
| test_constants.test | RUN | 0.233123 | 0.662748 | 0.933879 | 0.001959 | 0.002130 | 0.002013 |
| test_uuid_cx.test | COMPILE | 0.143480 | 0.334558 | 0.506326 | — | — | — |
| test_uuid_cx2.test | RUN | 0.260766 | 0.754612 | 1.042838 | 0.001974 | 0.002028 | 0.002011 |
| test_uuid_cx3.test | RUN | 0.224302 | 0.596766 | 0.922023 | 0.001661 | 0.001932 | 0.001701 |
| test_uuid_cx3_no_simd.test | RUN | 0.213782 | 0.554261 | 0.797476 | 0.001891 | 0.002015 | 0.001975 |
| test_hash_value_cx.test | RUN | 0.217979 | 0.556236 | 0.856814 | 0.001758 | 0.002092 | 0.002086 |
| test_string_generator_cx.test | RUN | 0.233916 | 0.672321 | 0.924847 | 0.001938 | 0.001954 | 0.001870 |
| test_string_generator_cx2.test | RUN | 0.298101 | 0.815603 | 1.086313 | 0.001682 | 0.002004 | 0.001860 |
| test_constants_cx.test | RUN | 0.205936 | 0.484035 | 0.795649 | 0.001970 | 0.001723 | 0.001894 |
| test_from_chars_cx.test | RUN | 0.254177 | 0.900568 | 1.059278 | 0.001728 | 0.002166 | 0.001679 |
| test_from_chars_cx2.test | RUN | 0.268010 | 1.101260 | 1.146802 | 0.002014 | 0.001449 | 0.001729 |
| test_to_chars_cx.test | RUN | 0.272656 | 1.012550 | 1.170480 | 0.001954 | 0.001920 | 0.001440 |
| test_uuid_from_string_cx.test | RUN | 0.275562 | 1.015226 | 1.165718 | 0.001408 | 0.001488 | 0.001514 |
| quick.test | RUN | 0.298346 | 0.775421 | 1.158989 | 0.001256 | 0.001498 | 0.001358 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.987×, 1.015× | 0.994× |
| clang | 0.986× | 0.991×, 0.980× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001449s | 0.001441s | 0.001424s | byte equality observed |
| test_alignment.test | 10 | 0.001417s | 0.001404s | 0.001461s | byte equality observed |
| test_alignment_2.test | 10 | 0.001427s | 0.001419s | 0.001414s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001386s | 0.001378s | 0.001438s | byte equality observed |
| test_bench_random.test | 3 | 0.008289s | 0.008195s | 0.008307s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001466s | 0.001420s | 0.001493s | byte equality observed |
| test_comparison.test | 10 | 0.001438s | 0.001438s | 0.001467s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001462s | 0.001460s | 0.001499s | byte equality observed |
| test_constants.test | 10 | 0.001453s | 0.001406s | 0.001481s | byte equality observed |
| test_constants_cx.test | 10 | 0.001411s | 0.001430s | 0.001469s | byte equality observed |
| test_data.test | 10 | 0.001438s | 0.001420s | 0.001443s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001408s | 0.001451s | 0.001465s | byte equality observed |
| test_detail_endian.test | 10 | 0.001432s | 0.001414s | 0.001430s | byte equality observed |
| test_detail_md5.test | 10 | 0.001444s | 0.001449s | 0.001468s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001440s | 0.001434s | 0.001437s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012185s | 0.010334s | 0.010336s | byte equality observed |
| test_entropy_error.test | 10 | 0.001405s | 0.001402s | 0.001397s | byte equality observed |
| test_from_chars.test | 10 | 0.001398s | 0.001404s | 0.001393s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001407s | 0.001426s | 0.001432s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001395s | 0.001416s | 0.001452s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001440s | 0.001430s | 0.001455s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001450s | 0.001419s | 0.001423s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001451s | 0.001424s | 0.001441s | byte equality observed |
| test_hash.test | 10 | 0.001462s | 0.001461s | 0.001442s | byte equality observed |
| test_hash_value.test | 5 | 0.005535s | 0.005353s | 0.005203s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001449s | 0.001406s | 0.001412s | byte equality observed |
| test_include1.test | 10 | 0.000656s | 0.000629s | 0.001397s | byte equality observed |
| test_io.test | 10 | 0.001535s | 0.001521s | 0.001529s | byte equality observed |
| test_io_2.test | 10 | 0.001607s | 0.001618s | 0.001637s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001662s | 0.001634s | 0.001638s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001569s | 0.001562s | 0.001523s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001447s | 0.001416s | 0.001441s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001506s | 0.001500s | 0.001468s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001481s | 0.001477s | 0.001482s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001511s | 0.001517s | 0.001504s | byte equality observed |
| test_namespaces.test | 10 | 0.001484s | 0.001443s | 0.001424s | byte equality observed |
| test_nil_generator.test | 10 | 0.001427s | 0.001428s | 0.001476s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001432s | 0.001409s | 0.001414s | byte equality observed |
| test_random_generator.test | 6 | 0.002871s | 0.002850s | 0.002843s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001471s | 0.001408s | 0.001409s | byte equality observed |
| test_serialization.test | 10 | 0.001578s | 0.001573s | 0.001580s | byte equality observed |
| test_std_unordered.test | 10 | 0.001545s | 0.001565s | 0.001552s | byte equality observed |
| test_string_generator.test | 10 | 0.001592s | 0.001592s | 0.001563s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001476s | 0.001499s | 0.001469s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001456s | 0.001455s | 0.001456s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001451s | 0.001489s | 0.001445s | byte equality observed |
| test_tagging.test | 10 | 0.001489s | 0.001434s | 0.001456s | byte equality observed |
| test_time_generator.test | 10 | 0.001471s | 0.001467s | 0.001492s | byte equality observed |
| test_time_generator_v1.test | 8 | 0.002057s | 0.002078s | 0.002149s | byte equality observed |
| test_time_generator_v1_2.test | 8 | 0.001808s | 0.001819s | 0.001849s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004796s | 0.004611s | 0.004657s | byte equality observed |
| test_time_generator_v6.test | 8 | 0.002021s | 0.002103s | 0.002154s | byte equality observed |
| test_time_generator_v6_2.test | 8 | 0.001766s | 0.001802s | 0.001837s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004633s | 0.004691s | 0.004698s | byte equality observed |
| test_time_generator_v7.test | 8 | 0.001783s | 0.001790s | 0.001841s | byte equality observed |
| test_time_generator_v7_2.test | 8 | 0.001510s | 0.001490s | 0.001533s | byte equality observed |
| test_time_generator_v7_3.test | 6 | 0.002504s | 0.002467s | 0.002476s | byte equality observed |
| test_to_chars.test | 8 | 0.001546s | 0.001521s | 0.001517s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001461s | 0.001459s | 0.001467s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001455s | 0.001461s | 0.001504s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001442s | 0.001481s | 0.001451s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001452s | 0.001441s | 0.001459s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001566s | 0.001521s | 0.001546s | byte equality observed |
| test_uuid.test | 10 | 0.001460s | 0.001411s | 0.001469s | byte equality observed |
| test_uuid_2.test | 9 | 0.001472s | 0.001463s | 0.001464s | byte equality observed |
| test_uuid_3.test | 10 | 0.001458s | 0.001445s | 0.001474s | byte equality observed |
| test_uuid_class.test | 10 | 0.001471s | 0.001478s | 0.001467s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001440s | 0.001475s | 0.001447s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001459s | 0.001457s | 0.001462s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001431s | 0.001445s | 0.001456s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001472s | 0.001437s | 0.001443s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001478s | 0.001451s | 0.001476s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001897s | 0.001858s | 0.001926s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001568s | 0.001549s | 0.001605s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001468s | 0.001455s | 0.001481s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001457s | 0.001464s | 0.001487s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001453s | 0.001478s | 0.001444s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
