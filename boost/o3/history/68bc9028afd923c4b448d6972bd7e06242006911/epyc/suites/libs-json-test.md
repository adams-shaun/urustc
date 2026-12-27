# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.763762 | 3.805455 | 3.148968 | 0.002322 | 0.002417 | 0.002175 |
| basic_parser.test | RUN | 4.675165 | 97.182965 | 57.068506 | 0.311775 | 0.135391 | 0.475636 |
| conversion.test | RUN | 0.578226 | 1.401238 | 1.546344 | 0.001536 | 0.001666 | 0.001481 |
| doc_background.test | RUN | 0.572565 | 1.401140 | 1.529063 | 0.001986 | 0.001600 | 0.001210 |
| doc_forward_conversion.test | RUN | 0.593794 | 1.651664 | 1.719057 | 0.001835 | 0.001681 | 0.001401 |
| doc_parsing.test | RUN | 0.601125 | 1.555662 | 1.512656 | 0.001851 | 0.001750 | 0.001590 |
| doc_quick_look.test | RUN | 0.769527 | 1.851849 | 2.062613 | 0.001727 | 0.001799 | 0.001490 |
| doc_serializing.test | RUN | 0.524096 | 1.343157 | 1.434225 | 0.001761 | 0.001440 | 0.001494 |
| doc_storage_ptr.test | RUN | 0.545983 | 1.407055 | 1.422262 | 0.001815 | 0.001602 | 0.001578 |
| doc_uses_allocator.test | RUN | 0.555541 | 1.311339 | 1.413205 | 0.001902 | 0.001492 | 0.001551 |
| doc_using_numbers.test | RUN | 0.596874 | 1.423206 | 1.604335 | 0.004485 | 0.001592 | 0.001571 |
| double.test | RUN | 0.670605 | 2.362738 | 1.805442 | 1.001944 | 0.960682 | 1.030811 |
| error.test | RUN | 0.461458 | 1.350276 | 1.180899 | 0.001868 | 0.001636 | 0.001618 |
| fwd.test | RUN | 0.528974 | 1.285449 | 1.431558 | 0.001864 | 0.001554 | 0.001676 |
| json.test | RUN | 0.572867 | 1.562096 | 1.766810 | 0.001642 | 0.001590 | 0.001510 |
| kind.test | RUN | 0.469035 | 1.253818 | 1.154042 | 0.001547 | 0.001816 | 0.001630 |
| memory_resource.test | RUN | 0.671973 | 1.577904 | 1.534691 | 0.001938 | 0.001721 | 0.001556 |
| monotonic_resource.test | RUN | 0.578466 | 1.496102 | 1.504901 | 0.002467 | 0.002229 | 0.002150 |
| natvis.test | RUN | 0.542965 | 1.497209 | 1.433126 | 0.001769 | 0.001702 | 0.001592 |
| null_resource.test | RUN | 0.447048 | 1.241495 | 1.198050 | 0.001890 | 0.001737 | 0.001643 |
| object.test | RUN | 0.921536 | 4.393649 | 4.033964 | 0.005272 | 0.004401 | 0.005470 |
| parse.test | RUN | 0.587087 | 2.217889 | 1.651433 | 0.002334 | 0.002252 | 0.002420 |
| parser.test | RUN | 0.576861 | 1.874772 | 1.704376 | 0.002022 | 0.001801 | 0.001632 |
| pilfer.test | RUN | 0.299546 | 0.883048 | 0.814562 | 0.001791 | 0.001682 | 0.001690 |
| pointer.test | RUN | 0.650251 | 2.537487 | 2.325363 | 0.001946 | 0.001921 | 0.002090 |
| result_for.test | RUN | 0.540329 | 1.552684 | 1.669827 | 0.001487 | 0.001777 | 0.001632 |
| serialize.test | RUN | 0.544770 | 1.667696 | 1.557232 | 0.001739 | 0.001768 | 0.001937 |
| serializer.test | RUN | 0.852919 | 4.598814 | 3.972177 | 0.002548 | 0.002700 | 0.002634 |
| snippets.test | RUN | 1.358986 | 6.343104 | 5.636927 | 0.002122 | 0.002008 | 0.001812 |
| static_resource.test | RUN | 0.531235 | 1.480244 | 1.557595 | 0.001990 | 0.001818 | 0.001854 |
| storage_ptr.test | RUN | 0.574321 | 1.599132 | 1.826819 | 0.001772 | 0.001797 | 0.001586 |
| stream_parser.test | RUN | 0.675069 | 3.045439 | 2.184717 | 0.072224 | 0.074130 | 0.063903 |
| string.test | RUN | 1.160651 | 7.120364 | 5.605533 | 0.002870 | 0.002389 | 0.002342 |
| string_view.test | RUN | 0.331291 | 0.864435 | 0.925626 | 0.001752 | 0.001720 | 0.001728 |
| value.test | RUN | 1.062033 | 7.631798 | 5.017303 | 0.003132 | 0.003007 | 0.003392 |
| value_from.test | RUN | 1.062756 | 4.261283 | 4.138727 | 0.002008 | 0.001874 | 0.001910 |
| value_stack.test | RUN | 0.527982 | 1.425635 | 1.467817 | 0.001753 | 0.001857 | 0.001662 |
| value_to.test | RUN | 2.356576 | 13.754788 | 10.985105 | 0.002988 | 0.005411 | 0.002860 |
| value_ref.test | RUN | 0.595498 | 2.074970 | 1.768523 | 0.001756 | 0.001781 | 0.002300 |
| utf8.test | RUN | 0.436341 | 1.327802 | 1.232701 | 0.001752 | 0.001770 | 0.001542 |
| visit.test | RUN | 0.559729 | 1.982041 | 1.682590 | 0.001560 | 0.001666 | 0.001824 |
| d2s_intrinsics_test.test | RUN | 0.434451 | 1.224379 | 1.209157 | 0.001772 | 0.001597 | 0.001616 |
| d2s_table_test.test | RUN | 0.450606 | 1.316512 | 1.220044 | 0.001898 | 0.001820 | 0.001642 |
| d2s_test.test | RUN | 0.478949 | 1.589205 | 1.471935 | 0.001944 | 0.001834 | 0.001607 |
| parse_into.test | RUN | 15.282353 | 116.003012 | 73.570652 | 0.003153 | 0.002793 | 0.002526 |
| limits.test | RUN | 1.809717 | 10.123043 | 7.351932 | 0.001983 | 0.002027 | 0.002012 |
| header_only.test | RUN | 1.200691 | 7.529906 | 5.027688 | 0.001757 | 0.001601 | 0.001583 |
| no_exceptions.test | RUN | 1.756027 | 8.814539 | 7.018813 | 0.001914 | 0.001754 | 0.001732 |
| intrusive_macros.test | RUN | 1.438881 | 8.072868 | 6.402999 | 0.001692 | 0.001692 | 0.001366 |
| _gdb-printers.test | RUN | 0.252138 | 0.603751 | 0.680365 | 0.165368 | 0.168743 | 0.191994 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.919× | 0.916×, 0.923× | 1.022× |
| clang | 1.127×† | 1.095×, 1.159× | 0.981× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001341s | 0.001267s | 0.001300s | byte equality observed |
| basic_parser.test | 1 | 0.185983s | 0.151942s | 0.319948s | native test oracle; output varies |
| conversion.test | 10 | 0.000839s | 0.000801s | 0.000824s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000838s | 0.000802s | 0.000818s | byte equality observed |
| d2s_table_test.test | 10 | 0.000856s | 0.000826s | 0.000847s | byte equality observed |
| d2s_test.test | 10 | 0.000904s | 0.000875s | 0.000888s | byte equality observed |
| doc_background.test | 10 | 0.000853s | 0.000805s | 0.000842s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000878s | 0.000845s | 0.000869s | byte equality observed |
| doc_parsing.test | 10 | 0.000893s | 0.000854s | 0.000884s | byte equality observed |
| doc_quick_look.test | 10 | 0.000851s | 0.000848s | 0.000857s | byte equality observed |
| doc_serializing.test | 10 | 0.000862s | 0.000816s | 0.000831s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000847s | 0.000851s | 0.000846s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000856s | 0.000847s | 0.000835s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000868s | 0.000840s | 0.000835s | byte equality observed |
| double.test | 1 | 0.669833s | 0.621698s | 0.675707s | native test oracle; output varies |
| error.test | 10 | 0.000864s | 0.000878s | 0.000877s | byte equality observed |
| fwd.test | 10 | 0.000814s | 0.000828s | 0.000813s | byte equality observed |
| header_only.test | 10 | 0.000818s | 0.000826s | 0.000809s | byte equality observed |
| intrusive_macros.test | 10 | 0.000876s | 0.000865s | 0.000830s | byte equality observed |
| json.test | 10 | 0.000832s | 0.000844s | 0.000826s | byte equality observed |
| kind.test | 10 | 0.000851s | 0.000866s | 0.000867s | byte equality observed |
| limits.test | 10 | 0.000978s | 0.000999s | 0.000974s | byte equality observed |
| memory_resource.test | 10 | 0.000844s | 0.000874s | 0.000852s | byte equality observed |
| monotonic_resource.test | 10 | 0.001168s | 0.001145s | 0.001121s | byte equality observed |
| natvis.test | 10 | 0.000851s | 0.000888s | 0.000846s | byte equality observed |
| no_exceptions.test | 10 | 0.000844s | 0.000867s | 0.000833s | byte equality observed |
| null_resource.test | 10 | 0.000858s | 0.000880s | 0.000865s | byte equality observed |
| object.test | 7 | 0.002734s | 0.002385s | 0.002708s | native test oracle; output varies |
| parse.test | 10 | 0.001167s | 0.001177s | 0.001142s | byte equality observed |
| parse_into.test | 7 | 0.002107s | 0.002059s | 0.001912s | native test oracle; output varies |
| parser.test | 10 | 0.000932s | 0.000954s | 0.000920s | byte equality observed |
| pilfer.test | 10 | 0.000818s | 0.000823s | 0.000807s | byte equality observed |
| pointer.test | 10 | 0.000997s | 0.000996s | 0.000978s | byte equality observed |
| result_for.test | 10 | 0.000840s | 0.000833s | 0.000837s | byte equality observed |
| serialize.test | 10 | 0.000879s | 0.000885s | 0.000859s | byte equality observed |
| serializer.test | 10 | 0.001404s | 0.001367s | 0.001339s | byte equality observed |
| snippets.test | 10 | 0.001017s | 0.001033s | 0.001014s | byte equality observed |
| static_resource.test | 10 | 0.000917s | 0.000892s | 0.000885s | byte equality observed |
| storage_ptr.test | 10 | 0.000891s | 0.000873s | 0.000869s | byte equality observed |
| stream_parser.test | 1 | 0.050324s | 0.045685s | 0.036667s | native test oracle; output varies |
| string.test | 10 | 0.001370s | 0.001220s | 0.001309s | byte equality observed |
| string_view.test | 10 | 0.000829s | 0.000825s | 0.000842s | byte equality observed |
| utf8.test | 10 | 0.000824s | 0.000837s | 0.000845s | byte equality observed |
| value.test | 10 | 0.001613s | 0.001583s | 0.001808s | native test oracle; output varies |
| value_from.test | 10 | 0.001000s | 0.001005s | 0.000985s | byte equality observed |
| value_ref.test | 10 | 0.000901s | 0.000900s | 0.000883s | byte equality observed |
| value_stack.test | 10 | 0.000893s | 0.000895s | 0.000886s | byte equality observed |
| value_to.test | 10 | 0.001465s | 0.001461s | 0.001439s | native test oracle; output varies |
| visit.test | 10 | 0.000867s | 0.000890s | 0.000870s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
