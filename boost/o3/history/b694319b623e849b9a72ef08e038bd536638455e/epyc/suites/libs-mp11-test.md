# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.048079 | 0.092576 | 0.136044 | — | — | — |
| complex_h.test | COMPILE | 0.201910 | 0.396424 | 0.561765 | — | — | — |
| mp_size.test | RUN | 0.224296 | 1.200173 | 0.685600 | 0.002160 | 0.002110 | 0.001860 |
| mp_size_2.test | RUN | 0.019164 | 0.045615 | 0.061818 | 0.000884 | 0.001086 | 0.002188 |
| mp_empty.test | RUN | 0.227984 | 0.776720 | 0.694116 | 0.002134 | 0.002332 | 0.002138 |
| mp_empty_2.test | RUN | 0.021724 | 0.048786 | 0.074912 | 0.000698 | 0.000917 | 0.002346 |
| mp_assign.test | RUN | 0.244577 | 1.581200 | 0.940989 | 0.001870 | 0.002510 | 0.001847 |
| mp_assign_2.test | RUN | 0.018902 | 0.046453 | 0.062872 | 0.000855 | 0.001120 | 0.002052 |
| mp_clear.test | RUN | 0.217381 | 0.687410 | 0.720452 | 0.002298 | 0.001906 | 0.001866 |
| mp_clear_2.test | RUN | 0.018844 | 0.048581 | 0.068155 | 0.000781 | 0.000973 | 0.002403 |
| mp_front.test | RUN | 0.222192 | 1.069824 | 0.734703 | 0.001860 | 0.002405 | 0.001872 |
| mp_front_2.test | RUN | 0.020074 | 0.048253 | 0.076755 | 0.000807 | 0.000830 | 0.001809 |
| mp_pop_front.test | RUN | 0.224378 | 1.129825 | 0.824441 | 0.001934 | 0.002376 | 0.002218 |
| mp_pop_front_2.test | RUN | 0.020667 | 0.044321 | 0.067050 | 0.000775 | 0.000972 | 0.001735 |
| mp_second.test | RUN | 0.214842 | 0.751914 | 0.787104 | 0.001929 | 0.001592 | 0.001930 |
| mp_second_2.test | RUN | 0.019088 | 0.046204 | 0.068990 | 0.000950 | 0.000902 | 0.002318 |
| mp_third.test | RUN | 0.218436 | 0.659934 | 0.661392 | 0.002076 | 0.002146 | 0.002051 |
| mp_third_2.test | RUN | 0.020220 | 0.046356 | 0.073393 | 0.000882 | 0.000748 | 0.001695 |
| mp_push_front.test | RUN | 0.285512 | 2.367581 | 1.158514 | 0.002254 | 0.002282 | 0.002037 |
| mp_push_front_2.test | RUN | 0.019112 | 0.045995 | 0.068389 | 0.000797 | 0.000804 | 0.002372 |
| mp_push_back.test | RUN | 0.291650 | 2.337465 | 1.248640 | 0.002242 | 0.002450 | 0.001705 |
| mp_push_back_2.test | RUN | 0.020035 | 0.047078 | 0.072849 | 0.001046 | 0.001084 | 0.002536 |
| mp_rename.test | RUN | 0.280691 | 2.121482 | 1.081833 | 0.002114 | 0.002291 | 0.001982 |
| mp_rename_2.test | RUN | 0.019855 | 0.045933 | 0.069088 | 0.000752 | 0.000963 | 0.002414 |
| mp_append.test | RUN | 0.281278 | 2.443667 | 1.130197 | 0.002300 | 0.002470 | 0.002468 |
| mp_append_2.test | RUN | 0.629657 | 5.530303 | 1.493716 | 0.001890 | 0.002398 | 0.001870 |
| mp_append_3.test | RUN | 0.020051 | 0.046499 | 0.067636 | 0.000967 | 0.001024 | 0.002412 |
| mp_append_sf.test | RUN | 0.215583 | 0.626499 | 0.643012 | 0.002416 | 0.002140 | 0.002192 |
| mp_replace_front.test | RUN | 0.277505 | 1.778258 | 0.933233 | 0.001843 | 0.002259 | 0.001894 |
| mp_replace_front_2.test | RUN | 0.020446 | 0.044730 | 0.078258 | 0.000737 | 0.001007 | 0.001806 |
| mp_replace_second.test | RUN | 0.244485 | 1.138955 | 0.857933 | 0.001851 | 0.002472 | 0.002558 |
| mp_replace_second_2.test | RUN | 0.019279 | 0.046685 | 0.077094 | 0.000782 | 0.001077 | 0.002052 |
| mp_replace_third.test | RUN | 0.237128 | 0.969555 | 0.788476 | 0.002211 | 0.002543 | 0.002093 |
| mp_replace_third_2.test | RUN | 0.019462 | 0.047393 | 0.075054 | 0.000888 | 0.000815 | 0.002076 |
| mp_apply_q.test | RUN | 0.256834 | 2.152854 | 1.046092 | 0.002201 | 0.002234 | 0.002276 |
| mp_apply_q_sf.test | RUN | 0.213921 | 0.643019 | 0.649727 | 0.002278 | 0.002402 | 0.002564 |
| mp_is_list.test | RUN | 0.222768 | 0.758470 | 0.694313 | 0.001933 | 0.002494 | 0.001860 |
| mp_list_c.test | RUN | 0.232139 | 0.917289 | 0.755030 | 0.002580 | 0.002352 | 0.002256 |
| mp_transform_front.test | RUN | 0.252790 | 1.783171 | 1.001166 | 0.002184 | 0.002509 | 0.002111 |
| mp_transform_front_2.test | RUN | 0.020605 | 0.045995 | 0.066117 | 0.000937 | 0.000974 | 0.002172 |
| mp_transform_second.test | RUN | 0.236484 | 1.495036 | 0.889325 | 0.002186 | 0.002120 | 0.002351 |
| mp_transform_second_2.test | RUN | 0.021101 | 0.045078 | 0.068992 | 0.000825 | 0.000927 | 0.002014 |
| mp_transform_third.test | RUN | 0.228218 | 1.154476 | 0.734325 | 0.001896 | 0.002096 | 0.002374 |
| mp_transform_third_2.test | RUN | 0.020858 | 0.047180 | 0.070838 | 0.000721 | 0.000790 | 0.002472 |
| mp_list_v.test | RUN | 0.019667 | 0.046057 | 0.066214 | 0.000864 | 0.000899 | 0.002150 |
| mp_rename_v.test | RUN | 0.019567 | 0.045736 | 0.073363 | 0.000848 | 0.000778 | 0.002218 |
| mp_is_value_list.test | RUN | 0.222080 | 0.478108 | 0.634007 | 0.002036 | 0.002377 | 0.002126 |
| mp_transform.test | RUN | 0.508626 | 3.736298 | 1.957421 | 0.002102 | 0.002096 | 0.002148 |
| mp_transform_2.test | RUN | 0.203587 | 0.439290 | 0.658767 | 0.002114 | 0.002486 | 0.002304 |
| mp_transform_q.test | RUN | 0.502608 | 3.580940 | 1.897214 | 0.002220 | 0.002266 | 0.002160 |
| mp_transform_q_2.test | RUN | 0.501143 | 1.165998 | 2.540011 | 0.002244 | 0.002306 | 0.001654 |
| mp_transform_sf.test | RUN | 0.223153 | 0.671511 | 0.740247 | 0.001892 | 0.002394 | 0.001835 |
| mp_transform_if.test | RUN | 0.269090 | 1.827306 | 1.067880 | 0.002182 | 0.001992 | 0.001664 |
| mp_transform_if_q.test | RUN | 0.268392 | 1.796861 | 1.090448 | 0.001958 | 0.002069 | 0.001806 |
| mp_filter.test | RUN | 0.244071 | 1.080807 | 0.839038 | 0.002118 | 0.001932 | 0.001989 |
| mp_fill.test | RUN | 0.229408 | 0.827367 | 0.770558 | 0.002226 | 0.002382 | 0.002360 |
| mp_fill_2.test | RUN | 0.035680 | 0.069403 | 0.117118 | 0.000729 | 0.001041 | 0.002104 |
| mp_count.test | RUN | 0.486968 | 1.963992 | 1.191281 | 0.001848 | 0.002352 | 0.001946 |
| mp_count_if.test | RUN | 0.494994 | 1.995240 | 1.386454 | 0.002016 | 0.002302 | 0.002008 |
| mp_count_if_q.test | RUN | 0.251263 | 1.286391 | 0.733274 | 0.002096 | 0.002290 | 0.002104 |
| mp_contains.test | RUN | 0.235266 | 0.785101 | 0.700444 | 0.001918 | 0.002308 | 0.002138 |
| mp_starts_with.test | RUN | 0.242359 | 0.806227 | 0.738226 | 0.001885 | 0.002485 | 0.001686 |
| mp_starts_with_sf.test | RUN | 0.231820 | 0.709422 | 0.750420 | 0.002268 | 0.002191 | 0.001935 |
| mp_repeat.test | RUN | 0.308804 | 3.169587 | 1.338665 | 0.002302 | 0.002235 | 0.002097 |
| mp_repeat_2.test | RUN | 0.038316 | 0.067637 | 0.127464 | 0.000919 | 0.001316 | 0.002040 |
| mp_repeat_3.test | RUN | 0.300926 | 0.425761 | 0.708858 | 0.002131 | 0.002532 | 0.002174 |
| mp_product.test | RUN | 0.273487 | 1.959424 | 1.023083 | 0.002266 | 0.002540 | 0.002080 |
| mp_drop.test | RUN | 0.286263 | 2.377406 | 1.145359 | 0.002172 | 0.002338 | 0.001872 |
| mp_drop_2.test | RUN | 0.042161 | 0.080618 | 0.110693 | 0.000749 | 0.001039 | 0.002056 |
| mp_iota.test | RUN | 0.274615 | 1.997284 | 0.995006 | 0.002178 | 0.002334 | 0.002340 |
| mp_iota_2.test | RUN | 0.300187 | 2.430030 | 1.106322 | 0.002036 | 0.002302 | 0.001932 |
| mp_at.test | RUN | 0.251057 | 1.078709 | 0.748929 | 0.002398 | 0.002634 | 0.001974 |
| mp_at_2.test | RUN | 0.035790 | 0.073392 | 0.119015 | 0.000948 | 0.000978 | 0.002175 |
| mp_at_sf.test | RUN | 0.230975 | 0.694011 | 0.672225 | 0.002148 | 0.002489 | 0.001633 |
| mp_take.test | RUN | 0.357570 | 3.150906 | 1.297496 | 0.002075 | 0.002023 | 0.002298 |
| mp_take_2.test | RUN | 0.035412 | 0.074163 | 0.121878 | 0.000943 | 0.001064 | 0.002219 |
| mp_slice.test | RUN | 0.461492 | 3.180638 | 1.685676 | 0.002261 | 0.002370 | 0.002463 |
| mp_slice_2.test | RUN | 0.037134 | 0.072603 | 0.103790 | 0.000980 | 0.001042 | 0.002097 |
| mp_replace.test | RUN | 0.291388 | 1.635998 | 1.050240 | 0.002355 | 0.002346 | 0.002428 |
| mp_replace_if.test | RUN | 0.261449 | 1.439158 | 0.993451 | 0.001998 | 0.002099 | 0.002154 |
| mp_replace_if_q.test | RUN | 0.273442 | 1.427465 | 1.029517 | 0.001938 | 0.002426 | 0.002044 |
| mp_copy_if.test | RUN | 0.269361 | 1.997722 | 0.953319 | 0.002350 | 0.002536 | 0.002277 |
| mp_copy_if_q.test | RUN | 0.262010 | 2.016867 | 0.920334 | 0.002652 | 0.002378 | 0.002106 |
| mp_remove.test | RUN | 0.269213 | 1.333642 | 0.957243 | 0.002149 | 0.002300 | 0.002259 |
| mp_remove_if.test | RUN | 0.278536 | 2.099791 | 1.054285 | 0.002279 | 0.002204 | 0.001873 |
| mp_remove_if_q.test | RUN | 0.294064 | 2.101591 | 1.041628 | 0.002452 | 0.002176 | 0.002050 |
| mp_partition.test | RUN | 0.283197 | 1.967513 | 1.068911 | 0.002361 | 0.002260 | 0.002118 |
| mp_partition_q.test | RUN | 0.282335 | 1.941540 | 1.093059 | 0.002242 | 0.002376 | 0.002317 |
| mp_sort.test | RUN | 0.265330 | 1.430141 | 0.963130 | 0.002039 | 0.002696 | 0.001838 |
| mp_sort_q.test | RUN | 0.271903 | 1.414868 | 0.960219 | 0.002407 | 0.001834 | 0.002410 |
| mp_find.test | RUN | 0.269834 | 1.517793 | 0.825438 | 0.002391 | 0.002326 | 0.002079 |
| mp_find_if.test | RUN | 0.255695 | 1.396697 | 0.804860 | 0.002416 | 0.001976 | 0.002274 |
| mp_find_if_q.test | RUN | 0.274749 | 1.584803 | 0.993720 | 0.001828 | 0.002364 | 0.002576 |
| mp_reverse.test | RUN | 0.519154 | 4.160880 | 1.853409 | 0.002320 | 0.002406 | 0.001384 |
| mp_fold.test | RUN | 0.895968 | 3.312038 | 4.667444 | 0.002469 | 0.002430 | 0.001734 |
| mp_fold_q.test | RUN | 0.264316 | 1.410728 | 0.944353 | 0.001966 | 0.002364 | 0.002572 |
| mp_fold_q_sf.test | RUN | 0.242364 | 0.652274 | 0.735821 | 0.001920 | 0.002421 | 0.002213 |
| mp_reverse_fold.test | RUN | 0.438735 | 3.139046 | 1.272994 | 0.002441 | 0.002796 | 0.002098 |
| mp_reverse_fold_q.test | RUN | 0.259461 | 1.750996 | 0.982676 | 0.001975 | 0.002472 | 0.001767 |
| mp_unique.test | RUN | 0.259778 | 1.572942 | 0.959140 | 0.002062 | 0.002070 | 0.001980 |
| mp_unique_if.test | RUN | 0.493624 | 3.192149 | 1.463257 | 0.001892 | 0.002474 | 0.002010 |
| mp_unique_if_q.test | RUN | 0.435662 | 3.231731 | 1.165240 | 0.002416 | 0.002368 | 0.002110 |
| mp_all_of.test | RUN | 0.684527 | 1.768135 | 1.668891 | 0.002510 | 0.002456 | 0.002592 |
| mp_all_of_q.test | RUN | 0.225530 | 0.768685 | 0.697953 | 0.002180 | 0.002273 | 0.002214 |
| mp_any_of.test | RUN | 0.704892 | 1.871672 | 1.677082 | 0.002322 | 0.002201 | 0.002021 |
| mp_any_of_q.test | RUN | 0.242891 | 0.786421 | 0.745338 | 0.002279 | 0.002680 | 0.002120 |
| mp_none_of.test | RUN | 0.689875 | 1.831067 | 1.618633 | 0.001791 | 0.002172 | 0.002112 |
| mp_none_of_q.test | RUN | 0.247196 | 0.782460 | 0.647846 | 0.001781 | 0.002572 | 0.002050 |
| mp_replace_at.test | RUN | 0.273113 | 1.550424 | 1.010994 | 0.002287 | 0.002432 | 0.002501 |
| mp_replace_at_c.test | RUN | 0.277572 | 1.546153 | 1.078564 | 0.002409 | 0.002027 | 0.002499 |
| mp_for_each.test | RUN | 0.293356 | 1.133451 | 1.186830 | 0.002368 | 0.002330 | 0.002494 |
| mp_insert.test | RUN | 0.445723 | 3.113713 | 1.498517 | 0.002258 | 0.002096 | 0.001888 |
| mp_insert_2.test | RUN | 0.037986 | 0.069516 | 0.126136 | 0.001102 | 0.000764 | 0.002210 |
| mp_erase.test | RUN | 0.468348 | 3.302944 | 1.819392 | 0.002276 | 0.002582 | 0.002206 |
| mp_erase_2.test | RUN | 0.038087 | 0.068908 | 0.120788 | 0.001010 | 0.001064 | 0.002152 |
| mp_with_index.test | RUN | 0.631868 | 6.788700 | 3.890477 | 0.003304 | 0.002664 | 0.002479 |
| mp_with_index_cx.test | RUN | 0.003988 | 0.025347 | 0.037274 | 0.001101 | 0.000997 | 0.002195 |
| mp_from_sequence.test | RUN | 0.293295 | 1.786786 | 1.032720 | 0.002544 | 0.002196 | 0.001928 |
| mp_from_sequence_2.test | RUN | 0.309236 | 2.077886 | 1.116962 | 0.002080 | 0.002302 | 0.002114 |
| mp_from_sequence_3.test | RUN | 0.254060 | 0.929382 | 0.829323 | 0.002084 | 0.002732 | 0.002108 |
| mp_min_element.test | RUN | 0.243128 | 0.851165 | 0.700228 | 0.002170 | 0.002232 | 0.002249 |
| mp_min_element_2.test | RUN | 0.037900 | 0.073983 | 0.120042 | 0.000801 | 0.001017 | 0.002411 |
| mp_min_element_q.test | RUN | 0.240638 | 0.839066 | 0.746070 | 0.002317 | 0.002106 | 0.001720 |
| mp_min_element_q_2.test | RUN | 0.036617 | 0.075735 | 0.113788 | 0.000907 | 0.001023 | 0.001962 |
| mp_max_element.test | RUN | 0.245341 | 0.869816 | 0.747795 | 0.002264 | 0.002366 | 0.002163 |
| mp_max_element_2.test | RUN | 0.040925 | 0.069612 | 0.110349 | 0.000771 | 0.000899 | 0.001901 |
| mp_max_element_q.test | RUN | 0.238514 | 0.823665 | 0.710413 | 0.002026 | 0.002324 | 0.002382 |
| mp_max_element_q_2.test | RUN | 0.036616 | 0.066314 | 0.106324 | 0.000770 | 0.001047 | 0.001842 |
| mp_nth_element.test | RUN | 0.263656 | 1.165647 | 0.947287 | 0.002448 | 0.002178 | 0.001986 |
| mp_nth_element_q.test | RUN | 0.264583 | 1.157930 | 0.948455 | 0.002017 | 0.002332 | 0.001768 |
| mp_back.test | RUN | 0.249441 | 0.998062 | 0.796445 | 0.002054 | 0.002052 | 0.002134 |
| mp_back_2.test | RUN | 0.037420 | 0.065412 | 0.128368 | 0.000950 | 0.000907 | 0.002164 |
| mp_pop_back.test | RUN | 0.691147 | 6.292758 | 1.745641 | 0.002079 | 0.002370 | 0.001962 |
| mp_pop_back_2.test | RUN | 0.039058 | 0.070494 | 0.106574 | 0.000943 | 0.000731 | 0.001846 |
| mp_flatten.test | RUN | 0.291148 | 2.240189 | 1.185598 | 0.002292 | 0.002563 | 0.002366 |
| mp_rotate_left.test | RUN | 0.292229 | 2.398053 | 1.227521 | 0.002390 | 0.002101 | 0.002340 |
| mp_rotate_right.test | RUN | 0.299723 | 2.403843 | 1.181503 | 0.002286 | 0.002173 | 0.001644 |
| mp_power_set.test | RUN | 0.292751 | 2.326831 | 1.159435 | 0.002593 | 0.002506 | 0.002016 |
| mp_partial_sum.test | RUN | 0.412660 | 3.103649 | 1.351542 | 0.002093 | 0.002330 | 0.001696 |
| mp_iterate.test | RUN | 0.264203 | 0.950730 | 0.959381 | 0.002371 | 0.002461 | 0.002192 |
| mp_pairwise_fold.test | RUN | 0.295307 | 2.151043 | 1.177411 | 0.002086 | 0.002439 | 0.002233 |
| mp_pairwise_fold_q.test | RUN | 0.243199 | 0.612042 | 0.693473 | 0.002427 | 0.002287 | 0.002538 |
| mp_sliding_fold.test | RUN | 0.605706 | 4.140740 | 2.167996 | 0.002382 | 0.002190 | 0.001984 |
| mp_sliding_fold_q.test | RUN | 0.596356 | 4.095314 | 2.202369 | 0.002074 | 0.002092 | 0.002290 |
| mp_intersperse.test | RUN | 0.296930 | 1.581251 | 1.056924 | 0.002738 | 0.002458 | 0.002447 |
| mp_split.test | RUN | 0.419854 | 2.977620 | 1.454732 | 0.002280 | 0.002368 | 0.001853 |
| mp_join.test | RUN | 0.314608 | 2.509828 | 1.307193 | 0.002198 | 0.002412 | 0.002370 |
| integral.test | RUN | 0.259695 | 1.141788 | 0.812774 | 0.002257 | 0.002228 | 0.002248 |
| mp_value.test | RUN | 0.014978 | 0.037115 | 0.057328 | 0.001046 | 0.000829 | 0.002366 |
| mp_identity.test | RUN | 0.239476 | 1.010808 | 0.749553 | 0.002314 | 0.002406 | 0.002164 |
| mp_inherit.test | RUN | 0.233521 | 0.727022 | 0.695932 | 0.002668 | 0.002264 | 0.001910 |
| mp_if.test | RUN | 0.239983 | 0.840657 | 0.671701 | 0.002456 | 0.002112 | 0.002378 |
| mp_if_sf.test | RUN | 0.237775 | 0.601488 | 0.670648 | 0.002456 | 0.002138 | 0.002196 |
| mp_eval_if.test | RUN | 0.229013 | 0.872139 | 0.749604 | 0.002282 | 0.002340 | 0.002456 |
| mp_eval_if_sf.test | RUN | 0.229296 | 0.642867 | 0.643277 | 0.002415 | 0.001874 | 0.002247 |
| mp_valid.test | RUN | 0.244260 | 0.620758 | 0.694857 | 0.002172 | 0.002071 | 0.002362 |
| mp_defer.test | RUN | 0.252165 | 1.054610 | 0.796226 | 0.002602 | 0.002460 | 0.002764 |
| mp_quote.test | RUN | 0.255262 | 1.087208 | 0.793289 | 0.002149 | 0.002406 | 0.002260 |
| mp_invoke_q.test | RUN | 0.271768 | 1.383687 | 0.914488 | 0.002606 | 0.002400 | 0.002122 |
| mp_invoke_q_sf.test | RUN | 0.237852 | 0.635941 | 0.685404 | 0.002398 | 0.002436 | 0.002574 |
| mp_quote_trait.test | RUN | 0.245345 | 1.181367 | 0.757709 | 0.002459 | 0.002522 | 0.002230 |
| mp_cond.test | RUN | 0.231539 | 0.734035 | 0.689056 | 0.002060 | 0.002112 | 0.002148 |
| mp_cond_sf.test | RUN | 0.228181 | 0.641547 | 0.639320 | 0.002360 | 0.001936 | 0.002524 |
| mp_not_fn.test | RUN | 0.225072 | 0.623641 | 0.674632 | 0.002355 | 0.002568 | 0.002300 |
| mp_eval_if_not.test | RUN | 0.240632 | 0.906018 | 0.759404 | 0.002390 | 0.002380 | 0.002022 |
| mp_eval_or.test | RUN | 0.226502 | 0.480090 | 0.676593 | 0.002712 | 0.002379 | 0.001914 |
| mp_compose.test | RUN | 0.269113 | 1.480237 | 0.894515 | 0.002476 | 0.002263 | 0.002114 |
| mp_valid_and_true.test | RUN | 0.245141 | 0.745472 | 0.714878 | 0.002207 | 0.002611 | 0.002016 |
| mp_compose_sf.test | COMPILE | 0.055372 | 0.098560 | 0.168243 | — | — | — |
| integer_sequence.test | RUN | 0.265665 | 1.418048 | 0.987481 | 0.002177 | 0.002242 | 0.001832 |
| tuple_for_each.test | RUN | 0.233069 | 0.550206 | 0.686530 | 0.002232 | 0.002462 | 0.002031 |
| tuple_for_each_cx.test | COMPILE | 0.041186 | 0.084837 | 0.134877 | — | — | — |
| tuple_apply.test | RUN | 0.228197 | 0.544158 | 0.780166 | 0.002306 | 0.001940 | 0.001860 |
| tuple_apply_cx.test | COMPILE | 0.061797 | 0.112797 | 0.182197 | — | — | — |
| construct_from_tuple.test | RUN | 0.236813 | 0.599585 | 0.715237 | 0.002078 | 0.002296 | 0.002438 |
| construct_from_tuple_cx.test | COMPILE | 0.063485 | 0.113467 | 0.170639 | — | — | — |
| tuple_transform.test | RUN | 0.367274 | 1.163791 | 1.392920 | 0.002300 | 0.001930 | 0.002002 |
| tuple_transform_2.test | RUN | 0.323627 | 0.859788 | 1.287818 | 0.002078 | 0.002002 | 0.002208 |
| tuple_transform_cx.test | COMPILE | 0.055793 | 0.103228 | 0.153489 | — | — | — |
| mp_set_contains.test | RUN | 0.232004 | 0.761544 | 0.734071 | 0.002180 | 0.002128 | 0.002236 |
| mp_set_push_back.test | RUN | 0.282505 | 2.314365 | 1.208392 | 0.002581 | 0.002158 | 0.002372 |
| mp_set_push_front.test | RUN | 0.394546 | 2.731283 | 1.375239 | 0.002226 | 0.002440 | 0.002036 |
| mp_is_set.test | RUN | 0.233667 | 0.763361 | 0.675820 | 0.002187 | 0.002500 | 0.002268 |
| mp_set_union.test | RUN | 0.303459 | 1.980237 | 1.147398 | 0.002583 | 0.002346 | 0.002074 |
| mp_set_union_sf.test | RUN | 0.244056 | 0.618036 | 0.632963 | 0.002198 | 0.002083 | 0.001780 |
| mp_set_difference.test | RUN | 0.271935 | 1.566545 | 0.926967 | 0.002034 | 0.002243 | 0.002253 |
| mp_set_difference_sf.test | RUN | 0.228372 | 0.607510 | 0.667316 | 0.002319 | 0.002272 | 0.001964 |
| mp_set_intersection.test | RUN | 0.263082 | 1.540766 | 0.977897 | 0.002397 | 0.002637 | 0.002360 |
| mp_set_intersection_sf.test | RUN | 0.229114 | 0.638992 | 0.630804 | 0.002310 | 0.002253 | 0.001914 |
| mp_all.test | RUN | 0.233676 | 0.748787 | 0.681814 | 0.002310 | 0.002296 | 0.002316 |
| mp_all_2.test | RUN | 0.706164 | 1.657060 | 1.687508 | 0.002282 | 0.002233 | 0.001791 |
| mp_and.test | RUN | 0.222307 | 0.741419 | 0.718592 | 0.002254 | 0.002702 | 0.002232 |
| mp_any.test | RUN | 0.229584 | 0.737968 | 0.714063 | 0.001996 | 0.002336 | 0.002486 |
| mp_any_2.test | RUN | 0.708333 | 1.630985 | 1.638156 | 0.002074 | 0.002210 | 0.002048 |
| mp_or.test | RUN | 0.231880 | 0.710009 | 0.684476 | 0.002974 | 0.002416 | 0.002432 |
| mp_same.test | RUN | 0.475430 | 1.258113 | 1.056300 | 0.002352 | 0.002386 | 0.002241 |
| mp_plus.test | RUN | 0.239552 | 0.877493 | 0.828438 | 0.001981 | 0.002287 | 0.001876 |
| mp_less.test | RUN | 0.227489 | 0.745523 | 0.739695 | 0.002504 | 0.002158 | 0.001876 |
| mp_min.test | RUN | 0.226781 | 0.718048 | 0.721242 | 0.001828 | 0.002462 | 0.002188 |
| mp_max.test | RUN | 0.220210 | 0.760181 | 0.742970 | 0.002403 | 0.002491 | 0.001481 |
| mp_similar.test | RUN | 0.229064 | 0.768692 | 0.726896 | 0.001908 | 0.002655 | 0.002242 |
| mp_map_find.test | RUN | 0.271998 | 1.369626 | 0.937343 | 0.002402 | 0.001994 | 0.002238 |
| mp_map_find_2.test | RUN | 0.238854 | 0.545366 | 0.837181 | 0.002288 | 0.002136 | 0.001868 |
| mp_map_find_3.test | RUN | 0.244120 | 0.539662 | 0.833260 | 0.001808 | 0.002158 | 0.002084 |
| mp_map_find_4.test | RUN | 0.234845 | 0.499188 | 0.734126 | 0.002155 | 0.002325 | 0.002381 |
| mp_map_contains.test | RUN | 0.233695 | 0.762358 | 0.780159 | 0.002392 | 0.002288 | 0.002352 |
| mp_map_insert.test | RUN | 0.297134 | 2.563513 | 1.285616 | 0.002260 | 0.002262 | 0.002228 |
| mp_map_replace.test | RUN | 0.424384 | 2.875954 | 1.481767 | 0.002189 | 0.002508 | 0.001402 |
| mp_map_erase.test | RUN | 0.306882 | 2.155522 | 1.248976 | 0.002007 | 0.002028 | 0.002008 |
| mp_map_update.test | RUN | 0.263493 | 1.393989 | 0.985075 | 0.002241 | 0.002103 | 0.001198 |
| mp_map_update_q.test | RUN | 0.259121 | 1.429251 | 0.968795 | 0.002337 | 0.002168 | 0.002218 |
| mp_map_keys.test | RUN | 0.253698 | 1.252782 | 0.934167 | 0.002044 | 0.002085 | 0.002158 |
| mp_is_map.test | RUN | 0.235397 | 0.780918 | 0.775316 | 0.002102 | 0.002343 | 0.001566 |
| mp_bind.test | RUN | 0.270942 | 2.243048 | 1.105522 | 0.002300 | 0.002136 | 0.002370 |
| mp_bind_q.test | RUN | 0.263779 | 1.390494 | 0.919003 | 0.002024 | 0.002388 | 0.002260 |
| mp_bind_front.test | RUN | 0.253053 | 1.539545 | 0.879562 | 0.002046 | 0.002074 | 0.001893 |
| mp_bind_back.test | RUN | 0.255622 | 1.522727 | 0.906199 | 0.002254 | 0.002281 | 0.002360 |
| mp_lambda.test | RUN | 0.575094 | 4.609721 | 2.285130 | 0.002454 | 0.001706 | 0.002324 |
| mpl.test | RUN | 0.503197 | 1.241253 | 1.854445 | 0.002183 | 0.002353 | 0.002084 |
| mpl_list.test | RUN | 0.284220 | 0.915635 | 0.874227 | 0.001916 | 0.002176 | 0.002004 |
| mpl_tuple.test | RUN | 0.282009 | 0.922399 | 0.883661 | 0.001790 | 0.001878 | 0.002456 |
| version.test | RUN | 0.144815 | 0.320227 | 0.447482 | 0.001958 | 0.002380 | 0.002310 |
| mp11_version.test | RUN | 0.176104 | 0.407810 | 0.551442 | 0.001998 | 0.002092 | 0.001607 |
| list_version.test | RUN | 0.148368 | 0.350546 | 0.470616 | 0.001894 | 0.001784 | 0.002340 |
| algorithm_version.test | RUN | 0.164884 | 0.380681 | 0.514222 | 0.001934 | 0.002374 | 0.002281 |
| integral_version.test | RUN | 0.146372 | 0.342885 | 0.473469 | 0.001984 | 0.002168 | 0.002026 |
| utility_version.test | RUN | 0.148928 | 0.357651 | 0.482415 | 0.002204 | 0.002042 | 0.001944 |
| function_version.test | RUN | 0.151261 | 0.366978 | 0.447878 | 0.002022 | 0.002012 | 0.002290 |
| map_version.test | RUN | 0.165313 | 0.360893 | 0.496549 | 0.002439 | 0.002324 | 0.002140 |
| set_version.test | RUN | 0.164648 | 0.359557 | 0.499325 | 0.002054 | 0.002112 | 0.001624 |
| bind_version.test | RUN | 0.175473 | 0.385445 | 0.529243 | 0.002178 | 0.002255 | 0.001864 |
| integer_sequence_version.test | RUN | 0.151554 | 0.340600 | 0.437667 | 0.001482 | 0.002116 | 0.002256 |
| tuple_version.test | RUN | 0.165714 | 0.377398 | 0.400337 | 0.001964 | 0.002118 | 0.001720 |
| mpl_version.test | RUN | 0.123071 | 0.329794 | 0.377323 | 0.001537 | 0.001688 | 0.001598 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 0.995×, 1.019× | 1.017× |
| clang | 1.078× | 1.090×, 1.066× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001102s | 0.001104s | 0.001077s | byte equality observed |
| bind_version.test | 10 | 0.001121s | 0.001134s | 0.001115s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001103s | 0.001111s | 0.001194s | byte equality observed |
| function_version.test | 10 | 0.001064s | 0.001104s | 0.001206s | byte equality observed |
| integer_sequence.test | 10 | 0.001071s | 0.001135s | 0.001266s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001078s | 0.001107s | 0.001226s | byte equality observed |
| integral.test | 10 | 0.001086s | 0.001125s | 0.001203s | byte equality observed |
| integral_version.test | 10 | 0.001057s | 0.001115s | 0.001182s | byte equality observed |
| list_version.test | 10 | 0.001070s | 0.001125s | 0.001208s | byte equality observed |
| map_version.test | 10 | 0.001069s | 0.001120s | 0.001238s | byte equality observed |
| mp11_version.test | 10 | 0.001076s | 0.001107s | 0.001204s | byte equality observed |
| mp_all.test | 10 | 0.001061s | 0.001127s | 0.001212s | byte equality observed |
| mp_all_2.test | 10 | 0.001065s | 0.001096s | 0.001193s | byte equality observed |
| mp_all_of.test | 10 | 0.001053s | 0.001098s | 0.001157s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001082s | 0.001142s | 0.001124s | byte equality observed |
| mp_and.test | 10 | 0.001093s | 0.001144s | 0.001161s | byte equality observed |
| mp_any.test | 10 | 0.001125s | 0.001150s | 0.001148s | byte equality observed |
| mp_any_2.test | 10 | 0.001135s | 0.001158s | 0.001131s | byte equality observed |
| mp_any_of.test | 10 | 0.001107s | 0.001115s | 0.001131s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001129s | 0.001112s | 0.001160s | byte equality observed |
| mp_append.test | 10 | 0.001148s | 0.001172s | 0.001120s | byte equality observed |
| mp_append_2.test | 10 | 0.001182s | 0.001181s | 0.001102s | byte equality observed |
| mp_append_3.test | 10 | 0.000542s | 0.000548s | 0.001120s | byte equality observed |
| mp_append_sf.test | 10 | 0.001137s | 0.001146s | 0.001118s | byte equality observed |
| mp_apply_q.test | 10 | 0.001149s | 0.001177s | 0.001117s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001191s | 0.001175s | 0.001116s | byte equality observed |
| mp_assign.test | 10 | 0.001171s | 0.001156s | 0.001129s | byte equality observed |
| mp_assign_2.test | 10 | 0.000534s | 0.000531s | 0.001099s | byte equality observed |
| mp_at.test | 10 | 0.001156s | 0.001173s | 0.001094s | byte equality observed |
| mp_at_2.test | 10 | 0.000539s | 0.000533s | 0.001087s | byte equality observed |
| mp_at_sf.test | 10 | 0.001154s | 0.001135s | 0.001119s | byte equality observed |
| mp_back.test | 10 | 0.001169s | 0.001146s | 0.001102s | byte equality observed |
| mp_back_2.test | 10 | 0.000545s | 0.000529s | 0.001117s | byte equality observed |
| mp_bind.test | 10 | 0.001135s | 0.001175s | 0.001130s | byte equality observed |
| mp_bind_back.test | 10 | 0.001133s | 0.001123s | 0.001142s | byte equality observed |
| mp_bind_front.test | 10 | 0.001148s | 0.001166s | 0.001120s | byte equality observed |
| mp_bind_q.test | 10 | 0.001158s | 0.001135s | 0.001121s | byte equality observed |
| mp_clear.test | 10 | 0.001169s | 0.001164s | 0.001117s | byte equality observed |
| mp_clear_2.test | 10 | 0.000558s | 0.000545s | 0.001091s | byte equality observed |
| mp_compose.test | 10 | 0.001162s | 0.001164s | 0.001093s | byte equality observed |
| mp_cond.test | 10 | 0.001149s | 0.001175s | 0.001111s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001155s | 0.001168s | 0.001130s | byte equality observed |
| mp_contains.test | 10 | 0.001172s | 0.001168s | 0.001135s | byte equality observed |
| mp_copy_if.test | 10 | 0.001184s | 0.001141s | 0.001178s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001171s | 0.001139s | 0.001142s | byte equality observed |
| mp_count.test | 10 | 0.001170s | 0.001148s | 0.001147s | byte equality observed |
| mp_count_if.test | 10 | 0.001192s | 0.001161s | 0.001150s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001133s | 0.001155s | 0.001156s | byte equality observed |
| mp_defer.test | 10 | 0.001231s | 0.001151s | 0.001154s | byte equality observed |
| mp_drop.test | 10 | 0.001198s | 0.001198s | 0.001114s | byte equality observed |
| mp_drop_2.test | 10 | 0.000549s | 0.000535s | 0.001077s | byte equality observed |
| mp_empty.test | 10 | 0.001197s | 0.001202s | 0.001139s | byte equality observed |
| mp_empty_2.test | 10 | 0.000568s | 0.000548s | 0.001135s | byte equality observed |
| mp_erase.test | 10 | 0.001209s | 0.001191s | 0.001131s | byte equality observed |
| mp_erase_2.test | 10 | 0.000548s | 0.000540s | 0.001138s | byte equality observed |
| mp_eval_if.test | 10 | 0.001174s | 0.001200s | 0.001148s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001184s | 0.001155s | 0.001130s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001180s | 0.001165s | 0.001117s | byte equality observed |
| mp_eval_or.test | 10 | 0.001217s | 0.001120s | 0.001150s | byte equality observed |
| mp_fill.test | 10 | 0.001196s | 0.001201s | 0.001162s | byte equality observed |
| mp_fill_2.test | 10 | 0.000569s | 0.000536s | 0.001100s | byte equality observed |
| mp_filter.test | 10 | 0.001177s | 0.001168s | 0.001125s | byte equality observed |
| mp_find.test | 10 | 0.001165s | 0.001195s | 0.001138s | byte equality observed |
| mp_find_if.test | 10 | 0.001226s | 0.001182s | 0.001120s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001179s | 0.001191s | 0.001131s | byte equality observed |
| mp_flatten.test | 10 | 0.001140s | 0.001215s | 0.001098s | byte equality observed |
| mp_fold.test | 10 | 0.001155s | 0.001217s | 0.001092s | byte equality observed |
| mp_fold_q.test | 10 | 0.001154s | 0.001193s | 0.001105s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001145s | 0.001201s | 0.001151s | byte equality observed |
| mp_for_each.test | 10 | 0.001178s | 0.001218s | 0.001126s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001218s | 0.001238s | 0.001107s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001188s | 0.001182s | 0.001099s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001144s | 0.001193s | 0.001094s | byte equality observed |
| mp_front.test | 10 | 0.001172s | 0.001220s | 0.001114s | byte equality observed |
| mp_front_2.test | 10 | 0.000560s | 0.000551s | 0.001088s | byte equality observed |
| mp_identity.test | 10 | 0.001147s | 0.001194s | 0.001124s | byte equality observed |
| mp_if.test | 10 | 0.001182s | 0.001194s | 0.001111s | byte equality observed |
| mp_if_sf.test | 10 | 0.001171s | 0.001195s | 0.001123s | byte equality observed |
| mp_inherit.test | 10 | 0.001168s | 0.001164s | 0.001132s | byte equality observed |
| mp_insert.test | 10 | 0.001234s | 0.001174s | 0.001111s | byte equality observed |
| mp_insert_2.test | 10 | 0.000540s | 0.000559s | 0.001113s | byte equality observed |
| mp_intersperse.test | 10 | 0.001145s | 0.001135s | 0.001117s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001174s | 0.001149s | 0.001199s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001168s | 0.001141s | 0.001132s | byte equality observed |
| mp_iota.test | 10 | 0.001168s | 0.001156s | 0.001122s | byte equality observed |
| mp_iota_2.test | 10 | 0.001165s | 0.001177s | 0.001127s | byte equality observed |
| mp_is_list.test | 10 | 0.001172s | 0.001158s | 0.001136s | byte equality observed |
| mp_is_map.test | 10 | 0.001183s | 0.001132s | 0.001139s | byte equality observed |
| mp_is_set.test | 10 | 0.001147s | 0.001142s | 0.001145s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001163s | 0.001144s | 0.001147s | byte equality observed |
| mp_iterate.test | 10 | 0.001174s | 0.001172s | 0.001172s | byte equality observed |
| mp_join.test | 10 | 0.001189s | 0.001144s | 0.001114s | byte equality observed |
| mp_lambda.test | 10 | 0.001187s | 0.001168s | 0.001145s | byte equality observed |
| mp_less.test | 10 | 0.001182s | 0.001131s | 0.001216s | byte equality observed |
| mp_list_c.test | 10 | 0.001163s | 0.001139s | 0.001205s | byte equality observed |
| mp_list_v.test | 10 | 0.000536s | 0.000548s | 0.001229s | byte equality observed |
| mp_map_contains.test | 10 | 0.001145s | 0.001163s | 0.001235s | byte equality observed |
| mp_map_erase.test | 10 | 0.001153s | 0.001134s | 0.001245s | byte equality observed |
| mp_map_find.test | 10 | 0.001133s | 0.001160s | 0.001239s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001105s | 0.001148s | 0.001227s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001109s | 0.001162s | 0.001238s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001101s | 0.001205s | 0.001187s | byte equality observed |
| mp_map_insert.test | 10 | 0.001113s | 0.001208s | 0.001165s | byte equality observed |
| mp_map_keys.test | 10 | 0.001120s | 0.001195s | 0.001138s | byte equality observed |
| mp_map_replace.test | 10 | 0.001150s | 0.001198s | 0.001162s | byte equality observed |
| mp_map_update.test | 10 | 0.001151s | 0.001216s | 0.001140s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001155s | 0.001174s | 0.001182s | byte equality observed |
| mp_max.test | 10 | 0.001119s | 0.001181s | 0.001176s | byte equality observed |
| mp_max_element.test | 10 | 0.001160s | 0.001209s | 0.001170s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000541s | 0.000551s | 0.001103s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001145s | 0.001179s | 0.001107s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000542s | 0.000544s | 0.001095s | byte equality observed |
| mp_min.test | 10 | 0.001152s | 0.001180s | 0.001111s | byte equality observed |
| mp_min_element.test | 10 | 0.001155s | 0.001168s | 0.001066s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000539s | 0.000546s | 0.001098s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001163s | 0.001164s | 0.001108s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000535s | 0.000531s | 0.001088s | byte equality observed |
| mp_none_of.test | 10 | 0.001116s | 0.001132s | 0.001096s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001112s | 0.001164s | 0.001130s | byte equality observed |
| mp_not_fn.test | 10 | 0.001146s | 0.001115s | 0.001116s | byte equality observed |
| mp_nth_element.test | 10 | 0.001152s | 0.001128s | 0.001123s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001150s | 0.001166s | 0.001091s | byte equality observed |
| mp_or.test | 10 | 0.001139s | 0.001160s | 0.001123s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001158s | 0.001176s | 0.001142s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001163s | 0.001201s | 0.001122s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001181s | 0.001170s | 0.001096s | byte equality observed |
| mp_partition.test | 10 | 0.001178s | 0.001191s | 0.001126s | byte equality observed |
| mp_partition_q.test | 10 | 0.001151s | 0.001185s | 0.001108s | byte equality observed |
| mp_plus.test | 10 | 0.001168s | 0.001177s | 0.001127s | byte equality observed |
| mp_pop_back.test | 10 | 0.001194s | 0.001180s | 0.001142s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000543s | 0.000546s | 0.001091s | byte equality observed |
| mp_pop_front.test | 10 | 0.001154s | 0.001188s | 0.001118s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000538s | 0.000562s | 0.001091s | byte equality observed |
| mp_power_set.test | 10 | 0.001152s | 0.001172s | 0.001120s | byte equality observed |
| mp_product.test | 10 | 0.001135s | 0.001185s | 0.001143s | byte equality observed |
| mp_push_back.test | 10 | 0.001178s | 0.001191s | 0.001118s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000547s | 0.000542s | 0.001121s | byte equality observed |
| mp_push_front.test | 10 | 0.001163s | 0.001201s | 0.001102s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000543s | 0.000539s | 0.001093s | byte equality observed |
| mp_quote.test | 10 | 0.001156s | 0.001178s | 0.001138s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001166s | 0.001165s | 0.001177s | byte equality observed |
| mp_remove.test | 10 | 0.001169s | 0.001219s | 0.001167s | byte equality observed |
| mp_remove_if.test | 10 | 0.001170s | 0.001137s | 0.001132s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001173s | 0.001152s | 0.001162s | byte equality observed |
| mp_rename.test | 10 | 0.001143s | 0.001141s | 0.001139s | byte equality observed |
| mp_rename_2.test | 10 | 0.000550s | 0.000543s | 0.001115s | byte equality observed |
| mp_rename_v.test | 10 | 0.000559s | 0.000546s | 0.001126s | byte equality observed |
| mp_repeat.test | 10 | 0.001183s | 0.001174s | 0.001100s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000539s | 0.000538s | 0.001118s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001111s | 0.001158s | 0.001105s | byte equality observed |
| mp_replace.test | 10 | 0.001124s | 0.001113s | 0.001170s | byte equality observed |
| mp_replace_at.test | 10 | 0.001140s | 0.001143s | 0.001163s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001113s | 0.001121s | 0.001171s | byte equality observed |
| mp_replace_front.test | 10 | 0.001163s | 0.001183s | 0.001108s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000535s | 0.000551s | 0.001151s | byte equality observed |
| mp_replace_if.test | 10 | 0.001160s | 0.001188s | 0.001126s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001216s | 0.001166s | 0.001111s | byte equality observed |
| mp_replace_second.test | 10 | 0.001199s | 0.001185s | 0.001111s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000548s | 0.000555s | 0.001143s | byte equality observed |
| mp_replace_third.test | 10 | 0.001179s | 0.001196s | 0.001141s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000540s | 0.000542s | 0.001088s | byte equality observed |
| mp_reverse.test | 10 | 0.001217s | 0.001206s | 0.001126s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001209s | 0.001230s | 0.001195s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001204s | 0.001207s | 0.001172s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001184s | 0.001221s | 0.001149s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001156s | 0.001229s | 0.001140s | byte equality observed |
| mp_same.test | 10 | 0.001156s | 0.001216s | 0.001150s | byte equality observed |
| mp_second.test | 10 | 0.001193s | 0.001215s | 0.001123s | byte equality observed |
| mp_second_2.test | 10 | 0.000541s | 0.000579s | 0.001128s | byte equality observed |
| mp_set_contains.test | 10 | 0.001162s | 0.001210s | 0.001130s | byte equality observed |
| mp_set_difference.test | 10 | 0.001174s | 0.001159s | 0.001165s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001149s | 0.001161s | 0.001156s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001130s | 0.001150s | 0.001130s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001150s | 0.001152s | 0.001135s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001161s | 0.001140s | 0.001142s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001162s | 0.001200s | 0.001186s | byte equality observed |
| mp_set_union.test | 10 | 0.001169s | 0.001161s | 0.001137s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001162s | 0.001172s | 0.001176s | byte equality observed |
| mp_similar.test | 10 | 0.001176s | 0.001210s | 0.001120s | byte equality observed |
| mp_size.test | 10 | 0.001165s | 0.001193s | 0.001119s | byte equality observed |
| mp_size_2.test | 10 | 0.000551s | 0.000549s | 0.001079s | byte equality observed |
| mp_slice.test | 10 | 0.001182s | 0.001191s | 0.001145s | byte equality observed |
| mp_slice_2.test | 10 | 0.000551s | 0.000549s | 0.001091s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001195s | 0.001188s | 0.001129s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001213s | 0.001178s | 0.001137s | byte equality observed |
| mp_sort.test | 10 | 0.001192s | 0.001193s | 0.001178s | byte equality observed |
| mp_sort_q.test | 10 | 0.001172s | 0.001161s | 0.001152s | byte equality observed |
| mp_split.test | 10 | 0.001218s | 0.001199s | 0.001150s | byte equality observed |
| mp_starts_with.test | 10 | 0.001200s | 0.001180s | 0.001137s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001171s | 0.001168s | 0.001204s | byte equality observed |
| mp_take.test | 10 | 0.001203s | 0.001181s | 0.001229s | byte equality observed |
| mp_take_2.test | 10 | 0.000558s | 0.000539s | 0.001199s | byte equality observed |
| mp_third.test | 10 | 0.001180s | 0.001192s | 0.001192s | byte equality observed |
| mp_third_2.test | 10 | 0.000544s | 0.000551s | 0.001214s | byte equality observed |
| mp_transform.test | 10 | 0.001174s | 0.001159s | 0.001227s | byte equality observed |
| mp_transform_2.test | 10 | 0.001132s | 0.001122s | 0.001215s | byte equality observed |
| mp_transform_front.test | 10 | 0.001164s | 0.001158s | 0.001213s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000544s | 0.000535s | 0.001219s | byte equality observed |
| mp_transform_if.test | 10 | 0.001163s | 0.001174s | 0.001230s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001131s | 0.001216s | 0.001234s | byte equality observed |
| mp_transform_q.test | 10 | 0.001158s | 0.001224s | 0.001216s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001163s | 0.001158s | 0.001199s | byte equality observed |
| mp_transform_second.test | 10 | 0.001144s | 0.001228s | 0.001217s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000540s | 0.000531s | 0.001192s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001130s | 0.001240s | 0.001218s | byte equality observed |
| mp_transform_third.test | 10 | 0.001119s | 0.001239s | 0.001195s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000538s | 0.000568s | 0.001130s | byte equality observed |
| mp_unique.test | 10 | 0.001139s | 0.001270s | 0.001164s | byte equality observed |
| mp_unique_if.test | 10 | 0.001125s | 0.001237s | 0.001122s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001175s | 0.001223s | 0.001133s | byte equality observed |
| mp_valid.test | 10 | 0.001175s | 0.001238s | 0.001132s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001160s | 0.001224s | 0.001121s | byte equality observed |
| mp_value.test | 10 | 0.000550s | 0.000571s | 0.001101s | byte equality observed |
| mp_with_index.test | 9 | 0.001574s | 0.001574s | 0.001450s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000537s | 0.000551s | 0.001122s | byte equality observed |
| mpl.test | 10 | 0.001150s | 0.001206s | 0.001129s | byte equality observed |
| mpl_list.test | 10 | 0.001162s | 0.001237s | 0.001099s | byte equality observed |
| mpl_tuple.test | 10 | 0.001140s | 0.001228s | 0.001126s | byte equality observed |
| mpl_version.test | 10 | 0.001156s | 0.001209s | 0.001178s | byte equality observed |
| set_version.test | 10 | 0.001171s | 0.001213s | 0.001163s | byte equality observed |
| tuple_apply.test | 10 | 0.001183s | 0.001198s | 0.001145s | byte equality observed |
| tuple_for_each.test | 10 | 0.001157s | 0.001229s | 0.001141s | byte equality observed |
| tuple_transform.test | 10 | 0.001157s | 0.001204s | 0.001157s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001143s | 0.001154s | 0.001140s | byte equality observed |
| tuple_version.test | 10 | 0.001149s | 0.001150s | 0.001195s | byte equality observed |
| utility_version.test | 10 | 0.001171s | 0.001136s | 0.001116s | byte equality observed |
| version.test | 10 | 0.001161s | 0.001147s | 0.001135s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
