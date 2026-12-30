# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.044094 | 0.089270 | 0.138693 | — | — | — |
| complex_h.test | COMPILE | 0.177450 | 0.390838 | 0.557079 | — | — | — |
| mp_size.test | RUN | 0.211788 | 1.223832 | 0.689748 | 0.001606 | 0.001443 | 0.001209 |
| mp_size_2.test | RUN | 0.018954 | 0.042328 | 0.056704 | 0.000709 | 0.000652 | 0.001320 |
| mp_empty.test | RUN | 0.202350 | 0.733946 | 0.679322 | 0.001312 | 0.001548 | 0.001411 |
| mp_empty_2.test | RUN | 0.018132 | 0.043666 | 0.060108 | 0.000591 | 0.000615 | 0.001424 |
| mp_assign.test | RUN | 0.224424 | 1.589263 | 0.906290 | 0.001446 | 0.001602 | 0.001470 |
| mp_assign_2.test | RUN | 0.017870 | 0.043145 | 0.053789 | 0.000729 | 0.000633 | 0.001258 |
| mp_clear.test | RUN | 0.197816 | 0.685404 | 0.648366 | 0.001637 | 0.001502 | 0.001365 |
| mp_clear_2.test | RUN | 0.018606 | 0.043385 | 0.059782 | 0.000664 | 0.000595 | 0.001356 |
| mp_front.test | RUN | 0.202172 | 1.074534 | 0.770644 | 0.001552 | 0.001502 | 0.001358 |
| mp_front_2.test | RUN | 0.018223 | 0.043622 | 0.060522 | 0.000603 | 0.000625 | 0.001351 |
| mp_pop_front.test | RUN | 0.205362 | 1.138875 | 0.759327 | 0.001433 | 0.001426 | 0.001374 |
| mp_pop_front_2.test | RUN | 0.018625 | 0.043157 | 0.061870 | 0.000669 | 0.000584 | 0.001414 |
| mp_second.test | RUN | 0.203152 | 0.720136 | 0.726669 | 0.001401 | 0.001349 | 0.001422 |
| mp_second_2.test | RUN | 0.016473 | 0.043640 | 0.059024 | 0.000697 | 0.000594 | 0.001452 |
| mp_third.test | RUN | 0.199003 | 0.674619 | 0.672324 | 0.001464 | 0.001456 | 0.001423 |
| mp_third_2.test | RUN | 0.018598 | 0.041615 | 0.061043 | 0.000709 | 0.000536 | 0.001315 |
| mp_push_front.test | RUN | 0.257231 | 2.405124 | 1.234867 | 0.001438 | 0.001455 | 0.001472 |
| mp_push_front_2.test | RUN | 0.017580 | 0.042919 | 0.058541 | 0.000637 | 0.000613 | 0.001399 |
| mp_push_back.test | RUN | 0.252132 | 2.408273 | 1.190731 | 0.001408 | 0.001509 | 0.001439 |
| mp_push_back_2.test | RUN | 0.018494 | 0.043265 | 0.060180 | 0.000704 | 0.000632 | 0.001346 |
| mp_rename.test | RUN | 0.248284 | 2.215804 | 1.070549 | 0.001482 | 0.001448 | 0.001415 |
| mp_rename_2.test | RUN | 0.014982 | 0.043580 | 0.060508 | 0.000688 | 0.000618 | 0.001377 |
| mp_append.test | RUN | 0.258020 | 2.502815 | 1.120613 | 0.001478 | 0.001517 | 0.001440 |
| mp_append_2.test | RUN | 0.614731 | 5.589320 | 1.493288 | 0.001500 | 0.001412 | 0.001375 |
| mp_append_3.test | RUN | 0.018645 | 0.043545 | 0.060204 | 0.000706 | 0.000574 | 0.001400 |
| mp_append_sf.test | RUN | 0.180709 | 0.613760 | 0.635788 | 0.001702 | 0.001366 | 0.001099 |
| mp_replace_front.test | RUN | 0.240913 | 1.783685 | 0.968547 | 0.001556 | 0.001433 | 0.001343 |
| mp_replace_front_2.test | RUN | 0.018976 | 0.042242 | 0.059774 | 0.000586 | 0.000544 | 0.001420 |
| mp_replace_second.test | RUN | 0.232176 | 1.147202 | 0.882682 | 0.001655 | 0.001479 | 0.001584 |
| mp_replace_second_2.test | RUN | 0.018362 | 0.042990 | 0.062595 | 0.000560 | 0.000648 | 0.001280 |
| mp_replace_third.test | RUN | 0.221495 | 0.951978 | 0.765660 | 0.001756 | 0.001443 | 0.001413 |
| mp_replace_third_2.test | RUN | 0.018739 | 0.040232 | 0.061239 | 0.000621 | 0.000612 | 0.001403 |
| mp_apply_q.test | RUN | 0.248213 | 2.215582 | 1.045277 | 0.001490 | 0.001544 | 0.001577 |
| mp_apply_q_sf.test | RUN | 0.203095 | 0.640507 | 0.663435 | 0.001404 | 0.001472 | 0.001494 |
| mp_is_list.test | RUN | 0.200936 | 0.758981 | 0.659725 | 0.001378 | 0.001490 | 0.001597 |
| mp_list_c.test | RUN | 0.213224 | 0.913148 | 0.764731 | 0.001568 | 0.001492 | 0.001386 |
| mp_transform_front.test | RUN | 0.236474 | 1.796917 | 0.911197 | 0.001475 | 0.001392 | 0.001408 |
| mp_transform_front_2.test | RUN | 0.018205 | 0.043391 | 0.060382 | 0.000653 | 0.000705 | 0.001234 |
| mp_transform_second.test | RUN | 0.226151 | 1.534079 | 0.841797 | 0.001546 | 0.001341 | 0.001372 |
| mp_transform_second_2.test | RUN | 0.019408 | 0.044378 | 0.060928 | 0.000612 | 0.000661 | 0.001300 |
| mp_transform_third.test | RUN | 0.210371 | 1.179992 | 0.765439 | 0.001448 | 0.001460 | 0.001452 |
| mp_transform_third_2.test | RUN | 0.018631 | 0.042271 | 0.061286 | 0.000724 | 0.000589 | 0.001397 |
| mp_list_v.test | RUN | 0.018352 | 0.042429 | 0.059406 | 0.000613 | 0.000564 | 0.001354 |
| mp_rename_v.test | RUN | 0.018753 | 0.041747 | 0.058584 | 0.000579 | 0.000566 | 0.001300 |
| mp_is_value_list.test | RUN | 0.197254 | 0.470616 | 0.628068 | 0.001511 | 0.001429 | 0.001319 |
| mp_transform.test | RUN | 0.509770 | 3.734573 | 1.886255 | 0.001559 | 0.001534 | 0.001512 |
| mp_transform_2.test | RUN | 0.188554 | 0.419833 | 0.591936 | 0.001582 | 0.001510 | 0.001310 |
| mp_transform_q.test | RUN | 0.496794 | 3.579714 | 1.836372 | 0.001435 | 0.001514 | 0.001435 |
| mp_transform_q_2.test | RUN | 0.491464 | 1.135418 | 2.351450 | 0.001644 | 0.001401 | 0.001439 |
| mp_transform_sf.test | RUN | 0.210190 | 0.651194 | 0.687410 | 0.001630 | 0.001453 | 0.001388 |
| mp_transform_if.test | RUN | 0.254057 | 1.792251 | 1.033475 | 0.001556 | 0.001406 | 0.001413 |
| mp_transform_if_q.test | RUN | 0.255360 | 1.807220 | 1.017870 | 0.001461 | 0.001424 | 0.001307 |
| mp_filter.test | RUN | 0.226682 | 1.076732 | 0.782564 | 0.001542 | 0.001515 | 0.001432 |
| mp_fill.test | RUN | 0.211783 | 0.801988 | 0.746380 | 0.001511 | 0.001547 | 0.001454 |
| mp_fill_2.test | RUN | 0.032741 | 0.069309 | 0.101429 | 0.000616 | 0.000614 | 0.001434 |
| mp_count.test | RUN | 0.432179 | 1.942103 | 1.178584 | 0.001467 | 0.001502 | 0.001414 |
| mp_count_if.test | RUN | 0.447232 | 1.996112 | 1.344573 | 0.001598 | 0.001397 | 0.001456 |
| mp_count_if_q.test | RUN | 0.214479 | 1.284991 | 0.724295 | 0.001493 | 0.001386 | 0.001355 |
| mp_contains.test | RUN | 0.205125 | 0.776110 | 0.686945 | 0.001338 | 0.001485 | 0.001393 |
| mp_starts_with.test | RUN | 0.213495 | 0.775802 | 0.700472 | 0.001440 | 0.001464 | 0.001387 |
| mp_starts_with_sf.test | RUN | 0.205207 | 0.650119 | 0.663664 | 0.001592 | 0.001458 | 0.001483 |
| mp_repeat.test | RUN | 0.284810 | 3.198764 | 1.301105 | 0.001533 | 0.001466 | 0.001409 |
| mp_repeat_2.test | RUN | 0.033012 | 0.067911 | 0.105620 | 0.000682 | 0.000645 | 0.001416 |
| mp_repeat_3.test | RUN | 0.259349 | 0.413658 | 0.682366 | 0.001579 | 0.001445 | 0.001569 |
| mp_product.test | RUN | 0.241225 | 1.923580 | 0.964648 | 0.001513 | 0.001449 | 0.001412 |
| mp_drop.test | RUN | 0.254291 | 2.403497 | 1.104155 | 0.001402 | 0.001488 | 0.001484 |
| mp_drop_2.test | RUN | 0.033790 | 0.068797 | 0.105087 | 0.000621 | 0.000626 | 0.001353 |
| mp_iota.test | RUN | 0.245811 | 2.037444 | 0.984168 | 0.001573 | 0.001387 | 0.001416 |
| mp_iota_2.test | RUN | 0.266676 | 2.456592 | 1.110465 | 0.001496 | 0.001432 | 0.001422 |
| mp_at.test | RUN | 0.223136 | 1.062132 | 0.763054 | 0.001411 | 0.001458 | 0.001392 |
| mp_at_2.test | RUN | 0.032913 | 0.068943 | 0.103621 | 0.000707 | 0.000681 | 0.001275 |
| mp_at_sf.test | RUN | 0.209337 | 0.656867 | 0.665914 | 0.001557 | 0.001560 | 0.001457 |
| mp_take.test | RUN | 0.337610 | 3.151297 | 1.301865 | 0.001650 | 0.001532 | 0.001471 |
| mp_take_2.test | RUN | 0.033030 | 0.068973 | 0.104556 | 0.000608 | 0.000606 | 0.001388 |
| mp_slice.test | RUN | 0.435520 | 3.172255 | 1.642558 | 0.001818 | 0.001584 | 0.001485 |
| mp_slice_2.test | RUN | 0.034660 | 0.070073 | 0.105343 | 0.000629 | 0.000691 | 0.001400 |
| mp_replace.test | RUN | 0.248041 | 1.633603 | 1.063404 | 0.001650 | 0.001454 | 0.001371 |
| mp_replace_if.test | RUN | 0.242904 | 1.433065 | 0.992119 | 0.001576 | 0.001432 | 0.001402 |
| mp_replace_if_q.test | RUN | 0.241081 | 1.442660 | 0.992073 | 0.001422 | 0.001518 | 0.001401 |
| mp_copy_if.test | RUN | 0.244136 | 2.039063 | 0.949098 | 0.001617 | 0.001506 | 0.001426 |
| mp_copy_if_q.test | RUN | 0.242401 | 2.016596 | 0.934481 | 0.001633 | 0.001532 | 0.001460 |
| mp_remove.test | RUN | 0.242714 | 1.348109 | 0.961882 | 0.001598 | 0.001427 | 0.001372 |
| mp_remove_if.test | RUN | 0.252616 | 2.133547 | 0.983690 | 0.001563 | 0.001514 | 0.001413 |
| mp_remove_if_q.test | RUN | 0.252098 | 2.139711 | 1.007078 | 0.001646 | 0.001382 | 0.001420 |
| mp_partition.test | RUN | 0.253117 | 1.991754 | 1.050576 | 0.001635 | 0.001581 | 0.001386 |
| mp_partition_q.test | RUN | 0.254141 | 2.000769 | 1.070873 | 0.001440 | 0.001416 | 0.001417 |
| mp_sort.test | RUN | 0.237010 | 1.446470 | 0.937497 | 0.001632 | 0.001479 | 0.001432 |
| mp_sort_q.test | RUN | 0.239844 | 1.443408 | 0.937942 | 0.001746 | 0.001444 | 0.001452 |
| mp_find.test | RUN | 0.228220 | 1.551820 | 0.812726 | 0.001460 | 0.001469 | 0.001299 |
| mp_find_if.test | RUN | 0.228237 | 1.426192 | 0.779933 | 0.001400 | 0.001349 | 0.001412 |
| mp_find_if_q.test | RUN | 0.250368 | 1.598915 | 0.957627 | 0.001364 | 0.001460 | 0.001402 |
| mp_reverse.test | RUN | 0.502001 | 4.173505 | 1.782199 | 0.001541 | 0.001475 | 0.001379 |
| mp_fold.test | RUN | 0.864918 | 3.198310 | 4.501954 | 0.001782 | 0.001442 | 0.001446 |
| mp_fold_q.test | RUN | 0.232188 | 1.419159 | 0.887781 | 0.001513 | 0.001445 | 0.001447 |
| mp_fold_q_sf.test | RUN | 0.210914 | 0.671325 | 0.693249 | 0.001330 | 0.001470 | 0.001415 |
| mp_reverse_fold.test | RUN | 0.439346 | 3.120908 | 1.306314 | 0.001654 | 0.001520 | 0.001456 |
| mp_reverse_fold_q.test | RUN | 0.239381 | 1.711263 | 0.964252 | 0.001572 | 0.001527 | 0.001391 |
| mp_unique.test | RUN | 0.237983 | 1.554144 | 0.949038 | 0.001401 | 0.001487 | 0.001433 |
| mp_unique_if.test | RUN | 0.467016 | 3.238902 | 1.469423 | 0.001306 | 0.001667 | 0.001331 |
| mp_unique_if_q.test | RUN | 0.404931 | 3.218236 | 1.183816 | 0.001374 | 0.001568 | 0.001439 |
| mp_all_of.test | RUN | 0.619514 | 1.791985 | 1.663429 | 0.001630 | 0.001468 | 0.001449 |
| mp_all_of_q.test | RUN | 0.201904 | 0.772413 | 0.708972 | 0.001650 | 0.001538 | 0.001398 |
| mp_any_of.test | RUN | 0.622403 | 1.831267 | 1.655218 | 0.001722 | 0.001483 | 0.001460 |
| mp_any_of_q.test | RUN | 0.207556 | 0.741534 | 0.718428 | 0.001614 | 0.001522 | 0.001568 |
| mp_none_of.test | RUN | 0.619936 | 1.835035 | 1.668687 | 0.001525 | 0.001608 | 0.001420 |
| mp_none_of_q.test | RUN | 0.213198 | 0.782615 | 0.663445 | 0.001620 | 0.001610 | 0.001336 |
| mp_replace_at.test | RUN | 0.249909 | 1.582904 | 1.002173 | 0.001500 | 0.001490 | 0.001386 |
| mp_replace_at_c.test | RUN | 0.250636 | 1.540346 | 1.046839 | 0.001611 | 0.001498 | 0.001435 |
| mp_for_each.test | RUN | 0.254591 | 1.163960 | 1.151618 | 0.001439 | 0.001369 | 0.001350 |
| mp_insert.test | RUN | 0.417491 | 3.143841 | 1.519529 | 0.001506 | 0.001507 | 0.001432 |
| mp_insert_2.test | RUN | 0.033653 | 0.069108 | 0.105685 | 0.000656 | 0.000539 | 0.001346 |
| mp_erase.test | RUN | 0.453698 | 3.378922 | 1.775141 | 0.001543 | 0.001533 | 0.001438 |
| mp_erase_2.test | RUN | 0.032484 | 0.068174 | 0.098376 | 0.000655 | 0.000678 | 0.001332 |
| mp_with_index.test | RUN | 0.603157 | 6.885293 | 3.861426 | 0.002104 | 0.001850 | 0.001707 |
| mp_with_index_cx.test | RUN | 0.003379 | 0.019608 | 0.024898 | 0.000718 | 0.000637 | 0.001363 |
| mp_from_sequence.test | RUN | 0.255694 | 1.810981 | 1.003760 | 0.001408 | 0.001365 | 0.001390 |
| mp_from_sequence_2.test | RUN | 0.258793 | 2.106699 | 1.092742 | 0.001555 | 0.001443 | 0.001542 |
| mp_from_sequence_3.test | RUN | 0.222441 | 0.924653 | 0.789351 | 0.001456 | 0.001511 | 0.001429 |
| mp_min_element.test | RUN | 0.216531 | 0.855316 | 0.745759 | 0.001393 | 0.001353 | 0.001353 |
| mp_min_element_2.test | RUN | 0.033987 | 0.069404 | 0.108288 | 0.000602 | 0.000613 | 0.001479 |
| mp_min_element_q.test | RUN | 0.211381 | 0.846479 | 0.737916 | 0.001460 | 0.001514 | 0.001523 |
| mp_min_element_q_2.test | RUN | 0.032715 | 0.066503 | 0.102270 | 0.000705 | 0.000567 | 0.001318 |
| mp_max_element.test | RUN | 0.214161 | 0.847890 | 0.736787 | 0.001678 | 0.001453 | 0.001306 |
| mp_max_element_2.test | RUN | 0.033446 | 0.067217 | 0.102834 | 0.000663 | 0.000611 | 0.001327 |
| mp_max_element_q.test | RUN | 0.215577 | 0.846326 | 0.719813 | 0.001703 | 0.001546 | 0.001422 |
| mp_max_element_q_2.test | RUN | 0.032825 | 0.068927 | 0.101199 | 0.000593 | 0.000643 | 0.001398 |
| mp_nth_element.test | RUN | 0.239708 | 1.193753 | 0.900519 | 0.001499 | 0.001531 | 0.001394 |
| mp_nth_element_q.test | RUN | 0.237009 | 1.191125 | 0.905824 | 0.001418 | 0.001223 | 0.001467 |
| mp_back.test | RUN | 0.231285 | 0.972197 | 0.829723 | 0.001481 | 0.001513 | 0.001349 |
| mp_back_2.test | RUN | 0.033379 | 0.070095 | 0.103634 | 0.000693 | 0.000593 | 0.001361 |
| mp_pop_back.test | RUN | 0.686916 | 6.405641 | 1.715463 | 0.001585 | 0.001497 | 0.001365 |
| mp_pop_back_2.test | RUN | 0.032767 | 0.068752 | 0.098818 | 0.000780 | 0.000581 | 0.001330 |
| mp_flatten.test | RUN | 0.273625 | 2.285436 | 1.181330 | 0.001612 | 0.001471 | 0.001346 |
| mp_rotate_left.test | RUN | 0.272692 | 2.457166 | 1.179288 | 0.001532 | 0.001450 | 0.001367 |
| mp_rotate_right.test | RUN | 0.276572 | 2.482414 | 1.175314 | 0.001612 | 0.001504 | 0.001238 |
| mp_power_set.test | RUN | 0.264414 | 2.349974 | 1.157112 | 0.001552 | 0.001508 | 0.001273 |
| mp_partial_sum.test | RUN | 0.384595 | 3.167346 | 1.329060 | 0.001483 | 0.001549 | 0.001327 |
| mp_iterate.test | RUN | 0.244471 | 0.954576 | 0.923643 | 0.001507 | 0.001473 | 0.001276 |
| mp_pairwise_fold.test | RUN | 0.263646 | 2.174007 | 1.182271 | 0.001499 | 0.001314 | 0.001401 |
| mp_pairwise_fold_q.test | RUN | 0.211045 | 0.641242 | 0.693091 | 0.001616 | 0.001579 | 0.001458 |
| mp_sliding_fold.test | RUN | 0.559762 | 4.107178 | 2.182703 | 0.001584 | 0.001516 | 0.001497 |
| mp_sliding_fold_q.test | RUN | 0.562390 | 4.109787 | 2.201129 | 0.001517 | 0.001506 | 0.001384 |
| mp_intersperse.test | RUN | 0.255282 | 1.551693 | 1.034392 | 0.001387 | 0.001570 | 0.001416 |
| mp_split.test | RUN | 0.399211 | 2.995690 | 1.424593 | 0.001705 | 0.001511 | 0.001318 |
| mp_join.test | RUN | 0.278966 | 2.527285 | 1.287579 | 0.001552 | 0.001584 | 0.001546 |
| integral.test | RUN | 0.216350 | 1.128061 | 0.782896 | 0.001513 | 0.001375 | 0.001383 |
| mp_value.test | RUN | 0.014476 | 0.035094 | 0.049668 | 0.000696 | 0.000575 | 0.001410 |
| mp_identity.test | RUN | 0.206171 | 1.017897 | 0.755483 | 0.001513 | 0.001423 | 0.001370 |
| mp_inherit.test | RUN | 0.201593 | 0.736987 | 0.692591 | 0.001604 | 0.001549 | 0.001430 |
| mp_if.test | RUN | 0.199011 | 0.835013 | 0.687278 | 0.001656 | 0.001490 | 0.001391 |
| mp_if_sf.test | RUN | 0.190613 | 0.623575 | 0.627457 | 0.001483 | 0.001573 | 0.001455 |
| mp_eval_if.test | RUN | 0.209154 | 0.892839 | 0.710476 | 0.001546 | 0.001495 | 0.001380 |
| mp_eval_if_sf.test | RUN | 0.195763 | 0.642687 | 0.645873 | 0.001798 | 0.001516 | 0.001397 |
| mp_valid.test | RUN | 0.197459 | 0.645860 | 0.666372 | 0.001153 | 0.001496 | 0.001480 |
| mp_defer.test | RUN | 0.213197 | 1.087170 | 0.765129 | 0.001462 | 0.001460 | 0.001433 |
| mp_quote.test | RUN | 0.216501 | 1.087340 | 0.800862 | 0.001596 | 0.001570 | 0.001400 |
| mp_invoke_q.test | RUN | 0.234242 | 1.440927 | 0.887096 | 0.001522 | 0.001513 | 0.001322 |
| mp_invoke_q_sf.test | RUN | 0.195526 | 0.637899 | 0.646707 | 0.001401 | 0.001533 | 0.001304 |
| mp_quote_trait.test | RUN | 0.211496 | 1.198738 | 0.775743 | 0.001527 | 0.001410 | 0.001372 |
| mp_cond.test | RUN | 0.202432 | 0.727107 | 0.671660 | 0.001465 | 0.001513 | 0.001378 |
| mp_cond_sf.test | RUN | 0.197315 | 0.638388 | 0.639451 | 0.001579 | 0.001464 | 0.001425 |
| mp_not_fn.test | RUN | 0.194645 | 0.631462 | 0.644243 | 0.001448 | 0.001478 | 0.001255 |
| mp_eval_if_not.test | RUN | 0.203801 | 0.883546 | 0.721166 | 0.001613 | 0.001515 | 0.001469 |
| mp_eval_or.test | RUN | 0.198816 | 0.494073 | 0.668035 | 0.001564 | 0.001508 | 0.001434 |
| mp_compose.test | RUN | 0.218776 | 1.464478 | 0.846370 | 0.001431 | 0.001329 | 0.001434 |
| mp_valid_and_true.test | RUN | 0.200030 | 0.755338 | 0.673680 | 0.001481 | 0.001584 | 0.001370 |
| mp_compose_sf.test | COMPILE | 0.048185 | 0.090806 | 0.149047 | — | — | — |
| integer_sequence.test | RUN | 0.235613 | 1.431489 | 0.950765 | 0.001430 | 0.001373 | 0.001474 |
| tuple_for_each.test | RUN | 0.203472 | 0.551871 | 0.698283 | 0.001419 | 0.001564 | 0.001380 |
| tuple_for_each_cx.test | COMPILE | 0.038002 | 0.079134 | 0.118463 | — | — | — |
| tuple_apply.test | RUN | 0.206358 | 0.551528 | 0.718402 | 0.001464 | 0.001468 | 0.001395 |
| tuple_apply_cx.test | COMPILE | 0.054255 | 0.108893 | 0.162568 | — | — | — |
| construct_from_tuple.test | RUN | 0.205319 | 0.584230 | 0.699157 | 0.001590 | 0.001437 | 0.001338 |
| construct_from_tuple_cx.test | COMPILE | 0.056259 | 0.111616 | 0.155533 | — | — | — |
| tuple_transform.test | RUN | 0.322227 | 1.171248 | 1.351731 | 0.001557 | 0.001332 | 0.001440 |
| tuple_transform_2.test | RUN | 0.282237 | 0.872643 | 1.234956 | 0.001519 | 0.001379 | 0.001491 |
| tuple_transform_cx.test | COMPILE | 0.048475 | 0.102527 | 0.160938 | — | — | — |
| mp_set_contains.test | RUN | 0.204973 | 0.760721 | 0.698263 | 0.001490 | 0.001457 | 0.001434 |
| mp_set_push_back.test | RUN | 0.259983 | 2.359012 | 1.156854 | 0.001650 | 0.001517 | 0.001363 |
| mp_set_push_front.test | RUN | 0.370850 | 2.803893 | 1.349547 | 0.001743 | 0.001542 | 0.001319 |
| mp_is_set.test | RUN | 0.202470 | 0.755827 | 0.698014 | 0.001461 | 0.001520 | 0.001358 |
| mp_set_union.test | RUN | 0.253490 | 2.004797 | 1.133213 | 0.001473 | 0.001607 | 0.001293 |
| mp_set_union_sf.test | RUN | 0.197617 | 0.630485 | 0.637984 | 0.001598 | 0.001399 | 0.001434 |
| mp_set_difference.test | RUN | 0.235259 | 1.558479 | 0.948007 | 0.001606 | 0.001487 | 0.001388 |
| mp_set_difference_sf.test | RUN | 0.200797 | 0.625815 | 0.653218 | 0.001622 | 0.001507 | 0.001380 |
| mp_set_intersection.test | RUN | 0.226750 | 1.551273 | 0.930999 | 0.001615 | 0.001514 | 0.001403 |
| mp_set_intersection_sf.test | RUN | 0.195655 | 0.628024 | 0.656407 | 0.001565 | 0.001086 | 0.001349 |
| mp_all.test | RUN | 0.201634 | 0.767810 | 0.692473 | 0.001611 | 0.001541 | 0.001439 |
| mp_all_2.test | RUN | 0.617468 | 1.661524 | 1.643282 | 0.001432 | 0.001438 | 0.001392 |
| mp_and.test | RUN | 0.200612 | 0.751538 | 0.694938 | 0.001544 | 0.001646 | 0.001423 |
| mp_any.test | RUN | 0.205292 | 0.764367 | 0.714326 | 0.001583 | 0.001530 | 0.001483 |
| mp_any_2.test | RUN | 0.646948 | 1.674684 | 1.604534 | 0.001483 | 0.001651 | 0.001459 |
| mp_or.test | RUN | 0.205616 | 0.751769 | 0.713642 | 0.001655 | 0.001483 | 0.001431 |
| mp_same.test | RUN | 0.429119 | 1.294403 | 1.150319 | 0.001541 | 0.001550 | 0.001462 |
| mp_plus.test | RUN | 0.212335 | 0.926251 | 0.753034 | 0.001397 | 0.001373 | 0.001231 |
| mp_less.test | RUN | 0.204714 | 0.803633 | 0.670774 | 0.001609 | 0.001461 | 0.001392 |
| mp_min.test | RUN | 0.202247 | 0.716135 | 0.673657 | 0.001393 | 0.001503 | 0.001344 |
| mp_max.test | RUN | 0.204593 | 0.774039 | 0.694809 | 0.001407 | 0.001462 | 0.001254 |
| mp_similar.test | RUN | 0.205151 | 0.760586 | 0.688413 | 0.001393 | 0.001446 | 0.001432 |
| mp_map_find.test | RUN | 0.234716 | 1.398261 | 0.909474 | 0.001627 | 0.001650 | 0.001400 |
| mp_map_find_2.test | RUN | 0.221074 | 0.541025 | 0.774037 | 0.001543 | 0.001433 | 0.001460 |
| mp_map_find_3.test | RUN | 0.221000 | 0.540285 | 0.778457 | 0.001386 | 0.001351 | 0.001396 |
| mp_map_find_4.test | RUN | 0.209641 | 0.507041 | 0.705952 | 0.001437 | 0.001366 | 0.001347 |
| mp_map_contains.test | RUN | 0.214858 | 0.784731 | 0.731822 | 0.001594 | 0.001644 | 0.001434 |
| mp_map_insert.test | RUN | 0.274822 | 2.637901 | 1.259282 | 0.001607 | 0.001538 | 0.001439 |
| mp_map_replace.test | RUN | 0.397581 | 2.964337 | 1.462338 | 0.001583 | 0.001506 | 0.001270 |
| mp_map_erase.test | RUN | 0.270916 | 2.228071 | 1.228265 | 0.001408 | 0.001504 | 0.001389 |
| mp_map_update.test | RUN | 0.244646 | 1.454218 | 0.960558 | 0.001369 | 0.001463 | 0.001351 |
| mp_map_update_q.test | RUN | 0.236385 | 1.454271 | 0.927445 | 0.001496 | 0.001504 | 0.001366 |
| mp_map_keys.test | RUN | 0.232721 | 1.292643 | 0.928896 | 0.001353 | 0.001577 | 0.001413 |
| mp_is_map.test | RUN | 0.215044 | 0.780887 | 0.742016 | 0.001482 | 0.001499 | 0.001312 |
| mp_bind.test | RUN | 0.258580 | 2.306637 | 1.108339 | 0.001452 | 0.001415 | 0.001387 |
| mp_bind_q.test | RUN | 0.234563 | 1.440302 | 0.881617 | 0.001524 | 0.001478 | 0.001493 |
| mp_bind_front.test | RUN | 0.228776 | 1.583821 | 0.868180 | 0.001485 | 0.001509 | 0.001350 |
| mp_bind_back.test | RUN | 0.233854 | 1.587829 | 0.871151 | 0.001553 | 0.001441 | 0.001264 |
| mp_lambda.test | RUN | 0.561663 | 4.570677 | 2.258981 | 0.001722 | 0.001003 | 0.001393 |
| mpl.test | RUN | 0.485390 | 1.237416 | 1.845470 | 0.001642 | 0.001507 | 0.001322 |
| mpl_list.test | RUN | 0.266035 | 0.946514 | 0.852007 | 0.001454 | 0.001517 | 0.001384 |
| mpl_tuple.test | RUN | 0.262892 | 0.945152 | 0.851431 | 0.001559 | 0.001454 | 0.001454 |
| version.test | RUN | 0.132752 | 0.338222 | 0.432944 | 0.001803 | 0.001506 | 0.001375 |
| mp11_version.test | RUN | 0.162722 | 0.394409 | 0.517147 | 0.001636 | 0.001550 | 0.001463 |
| list_version.test | RUN | 0.138350 | 0.353429 | 0.443749 | 0.001442 | 0.001510 | 0.001507 |
| algorithm_version.test | RUN | 0.150821 | 0.377459 | 0.476185 | 0.001517 | 0.001468 | 0.001324 |
| integral_version.test | RUN | 0.132625 | 0.339310 | 0.441710 | 0.001522 | 0.001500 | 0.001537 |
| utility_version.test | RUN | 0.134433 | 0.346196 | 0.448546 | 0.001617 | 0.001368 | 0.001398 |
| function_version.test | RUN | 0.140296 | 0.355675 | 0.442324 | 0.001458 | 0.001448 | 0.001467 |
| map_version.test | RUN | 0.150558 | 0.368528 | 0.479028 | 0.001442 | 0.001584 | 0.001387 |
| set_version.test | RUN | 0.140245 | 0.351192 | 0.449293 | 0.001593 | 0.001415 | 0.001374 |
| bind_version.test | RUN | 0.148097 | 0.377337 | 0.488196 | 0.001586 | 0.001505 | 0.001429 |
| integer_sequence_version.test | RUN | 0.135736 | 0.339164 | 0.429331 | 0.001191 | 0.001524 | 0.001005 |
| tuple_version.test | RUN | 0.152171 | 0.370213 | 0.335125 | 0.001090 | 0.001040 | 0.000910 |
| mpl_version.test | RUN | 0.115449 | 0.270367 | 0.452149 | 0.001163 | 0.001048 | 0.000937 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.998×, 1.003× | 0.994× |
| clang | 1.101× | 1.095×, 1.106× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000888s | 0.000866s | 0.000899s | byte equality observed |
| bind_version.test | 10 | 0.000888s | 0.000864s | 0.000895s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000899s | 0.000891s | 0.000910s | byte equality observed |
| function_version.test | 10 | 0.000889s | 0.000868s | 0.000913s | byte equality observed |
| integer_sequence.test | 10 | 0.000896s | 0.000871s | 0.000899s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000889s | 0.000877s | 0.000896s | byte equality observed |
| integral.test | 10 | 0.000890s | 0.000911s | 0.000913s | byte equality observed |
| integral_version.test | 10 | 0.000894s | 0.000884s | 0.000896s | byte equality observed |
| list_version.test | 10 | 0.000890s | 0.000888s | 0.000898s | byte equality observed |
| map_version.test | 10 | 0.000891s | 0.000884s | 0.000893s | byte equality observed |
| mp11_version.test | 10 | 0.000885s | 0.000884s | 0.000890s | byte equality observed |
| mp_all.test | 10 | 0.000885s | 0.000896s | 0.000897s | byte equality observed |
| mp_all_2.test | 10 | 0.000891s | 0.000890s | 0.000914s | byte equality observed |
| mp_all_of.test | 10 | 0.000890s | 0.000893s | 0.000895s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000888s | 0.000891s | 0.000915s | byte equality observed |
| mp_and.test | 10 | 0.000889s | 0.000893s | 0.000912s | byte equality observed |
| mp_any.test | 10 | 0.000894s | 0.000892s | 0.000924s | byte equality observed |
| mp_any_2.test | 10 | 0.000896s | 0.000891s | 0.000943s | byte equality observed |
| mp_any_of.test | 10 | 0.000889s | 0.000889s | 0.000978s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000891s | 0.000889s | 0.000986s | byte equality observed |
| mp_append.test | 10 | 0.000896s | 0.000897s | 0.000965s | byte equality observed |
| mp_append_2.test | 10 | 0.000914s | 0.000902s | 0.000982s | byte equality observed |
| mp_append_3.test | 10 | 0.000415s | 0.000413s | 0.000989s | byte equality observed |
| mp_append_sf.test | 10 | 0.000897s | 0.000892s | 0.000943s | byte equality observed |
| mp_apply_q.test | 10 | 0.000900s | 0.000925s | 0.000962s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000898s | 0.000894s | 0.000978s | byte equality observed |
| mp_assign.test | 10 | 0.000887s | 0.000898s | 0.000930s | byte equality observed |
| mp_assign_2.test | 10 | 0.000413s | 0.000421s | 0.001022s | byte equality observed |
| mp_at.test | 10 | 0.000891s | 0.000895s | 0.000932s | byte equality observed |
| mp_at_2.test | 10 | 0.000412s | 0.000411s | 0.000989s | byte equality observed |
| mp_at_sf.test | 10 | 0.000892s | 0.000894s | 0.000944s | byte equality observed |
| mp_back.test | 10 | 0.000894s | 0.000893s | 0.000932s | byte equality observed |
| mp_back_2.test | 10 | 0.000416s | 0.000411s | 0.000954s | byte equality observed |
| mp_bind.test | 10 | 0.000892s | 0.000899s | 0.000945s | byte equality observed |
| mp_bind_back.test | 10 | 0.000892s | 0.000900s | 0.000944s | byte equality observed |
| mp_bind_front.test | 10 | 0.000894s | 0.000893s | 0.000988s | byte equality observed |
| mp_bind_q.test | 10 | 0.000906s | 0.000891s | 0.000960s | byte equality observed |
| mp_clear.test | 10 | 0.000950s | 0.000909s | 0.000947s | byte equality observed |
| mp_clear_2.test | 10 | 0.000429s | 0.000415s | 0.000910s | byte equality observed |
| mp_compose.test | 10 | 0.000942s | 0.000938s | 0.000935s | byte equality observed |
| mp_cond.test | 10 | 0.000967s | 0.000965s | 0.000978s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000938s | 0.000967s | 0.000941s | byte equality observed |
| mp_contains.test | 10 | 0.000943s | 0.000989s | 0.000969s | byte equality observed |
| mp_copy_if.test | 10 | 0.000937s | 0.000938s | 0.001009s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000966s | 0.001022s | 0.000952s | byte equality observed |
| mp_count.test | 10 | 0.000980s | 0.000948s | 0.000975s | byte equality observed |
| mp_count_if.test | 10 | 0.000949s | 0.000962s | 0.000986s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000937s | 0.000988s | 0.000951s | byte equality observed |
| mp_defer.test | 10 | 0.000969s | 0.000981s | 0.000939s | byte equality observed |
| mp_drop.test | 10 | 0.000968s | 0.000955s | 0.000976s | byte equality observed |
| mp_drop_2.test | 10 | 0.000430s | 0.000428s | 0.000979s | byte equality observed |
| mp_empty.test | 10 | 0.000953s | 0.000949s | 0.000952s | byte equality observed |
| mp_empty_2.test | 10 | 0.000428s | 0.000428s | 0.000992s | byte equality observed |
| mp_erase.test | 10 | 0.000952s | 0.000962s | 0.000936s | byte equality observed |
| mp_erase_2.test | 10 | 0.000427s | 0.000433s | 0.000954s | byte equality observed |
| mp_eval_if.test | 10 | 0.000972s | 0.000976s | 0.000978s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000971s | 0.000966s | 0.000947s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000937s | 0.000941s | 0.001015s | byte equality observed |
| mp_eval_or.test | 10 | 0.000962s | 0.000942s | 0.000935s | byte equality observed |
| mp_fill.test | 10 | 0.000948s | 0.000938s | 0.000939s | byte equality observed |
| mp_fill_2.test | 10 | 0.000423s | 0.000429s | 0.000950s | byte equality observed |
| mp_filter.test | 10 | 0.000978s | 0.000941s | 0.000944s | byte equality observed |
| mp_find.test | 10 | 0.000968s | 0.000978s | 0.000953s | byte equality observed |
| mp_find_if.test | 10 | 0.000936s | 0.000981s | 0.000930s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000955s | 0.000982s | 0.000992s | byte equality observed |
| mp_flatten.test | 10 | 0.000987s | 0.000927s | 0.000945s | byte equality observed |
| mp_fold.test | 10 | 0.000972s | 0.000941s | 0.000967s | byte equality observed |
| mp_fold_q.test | 10 | 0.000959s | 0.000979s | 0.000962s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000964s | 0.000941s | 0.000933s | byte equality observed |
| mp_for_each.test | 10 | 0.000966s | 0.000922s | 0.000972s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000987s | 0.000964s | 0.000956s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000965s | 0.000973s | 0.000930s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000950s | 0.000987s | 0.000928s | byte equality observed |
| mp_front.test | 10 | 0.000951s | 0.000929s | 0.000919s | byte equality observed |
| mp_front_2.test | 10 | 0.000432s | 0.000425s | 0.000975s | byte equality observed |
| mp_identity.test | 10 | 0.000945s | 0.000958s | 0.000929s | byte equality observed |
| mp_if.test | 10 | 0.000956s | 0.000938s | 0.000988s | byte equality observed |
| mp_if_sf.test | 10 | 0.000950s | 0.000960s | 0.000952s | byte equality observed |
| mp_inherit.test | 10 | 0.000955s | 0.000969s | 0.000955s | byte equality observed |
| mp_insert.test | 10 | 0.000946s | 0.000956s | 0.000941s | byte equality observed |
| mp_insert_2.test | 10 | 0.000430s | 0.000433s | 0.000966s | byte equality observed |
| mp_intersperse.test | 10 | 0.000944s | 0.000949s | 0.000929s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000952s | 0.000949s | 0.000975s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000963s | 0.000987s | 0.000933s | byte equality observed |
| mp_iota.test | 10 | 0.000945s | 0.000958s | 0.000939s | byte equality observed |
| mp_iota_2.test | 10 | 0.000965s | 0.000975s | 0.000949s | byte equality observed |
| mp_is_list.test | 10 | 0.000936s | 0.000935s | 0.000935s | byte equality observed |
| mp_is_map.test | 10 | 0.000937s | 0.000924s | 0.000929s | byte equality observed |
| mp_is_set.test | 10 | 0.000960s | 0.001016s | 0.000976s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000947s | 0.000967s | 0.000974s | byte equality observed |
| mp_iterate.test | 10 | 0.000956s | 0.000980s | 0.000956s | byte equality observed |
| mp_join.test | 10 | 0.000948s | 0.000950s | 0.000968s | byte equality observed |
| mp_lambda.test | 10 | 0.000962s | 0.001001s | 0.000994s | byte equality observed |
| mp_less.test | 10 | 0.000952s | 0.000986s | 0.000981s | byte equality observed |
| mp_list_c.test | 10 | 0.000959s | 0.000972s | 0.000948s | byte equality observed |
| mp_list_v.test | 10 | 0.000426s | 0.000421s | 0.000946s | byte equality observed |
| mp_map_contains.test | 10 | 0.000939s | 0.000949s | 0.000937s | byte equality observed |
| mp_map_erase.test | 10 | 0.000955s | 0.000965s | 0.000956s | byte equality observed |
| mp_map_find.test | 10 | 0.000952s | 0.000987s | 0.000967s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000974s | 0.000976s | 0.000986s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000956s | 0.000949s | 0.001003s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000952s | 0.000932s | 0.000961s | byte equality observed |
| mp_map_insert.test | 10 | 0.000965s | 0.000963s | 0.000972s | byte equality observed |
| mp_map_keys.test | 10 | 0.000944s | 0.000923s | 0.000971s | byte equality observed |
| mp_map_replace.test | 10 | 0.000979s | 0.000960s | 0.000960s | byte equality observed |
| mp_map_update.test | 10 | 0.001002s | 0.000918s | 0.000997s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000985s | 0.000952s | 0.000972s | byte equality observed |
| mp_max.test | 10 | 0.000921s | 0.000926s | 0.000951s | byte equality observed |
| mp_max_element.test | 10 | 0.000972s | 0.000962s | 0.000950s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000433s | 0.000429s | 0.000956s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000972s | 0.000948s | 0.000916s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000421s | 0.000420s | 0.000971s | byte equality observed |
| mp_min.test | 10 | 0.000931s | 0.000928s | 0.000941s | byte equality observed |
| mp_min_element.test | 10 | 0.000955s | 0.000986s | 0.000958s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000427s | 0.000418s | 0.000949s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000962s | 0.000963s | 0.000908s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000436s | 0.000424s | 0.000931s | byte equality observed |
| mp_none_of.test | 10 | 0.000955s | 0.000924s | 0.000919s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000981s | 0.000982s | 0.001000s | byte equality observed |
| mp_not_fn.test | 10 | 0.000990s | 0.000940s | 0.000949s | byte equality observed |
| mp_nth_element.test | 10 | 0.000951s | 0.000931s | 0.000933s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000957s | 0.000994s | 0.000970s | byte equality observed |
| mp_or.test | 10 | 0.000967s | 0.000965s | 0.000968s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000963s | 0.000961s | 0.000974s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000939s | 0.000975s | 0.000992s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000978s | 0.000940s | 0.000942s | byte equality observed |
| mp_partition.test | 10 | 0.000969s | 0.000939s | 0.000922s | byte equality observed |
| mp_partition_q.test | 10 | 0.000947s | 0.000942s | 0.000942s | byte equality observed |
| mp_plus.test | 10 | 0.000954s | 0.000942s | 0.000994s | byte equality observed |
| mp_pop_back.test | 10 | 0.000978s | 0.000955s | 0.000909s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000422s | 0.000413s | 0.000952s | byte equality observed |
| mp_pop_front.test | 10 | 0.000977s | 0.000962s | 0.000930s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000422s | 0.000430s | 0.000943s | byte equality observed |
| mp_power_set.test | 10 | 0.000947s | 0.000932s | 0.000937s | byte equality observed |
| mp_product.test | 10 | 0.000973s | 0.000972s | 0.000928s | byte equality observed |
| mp_push_back.test | 10 | 0.000949s | 0.000959s | 0.000957s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000426s | 0.000419s | 0.000953s | byte equality observed |
| mp_push_front.test | 10 | 0.000968s | 0.000958s | 0.000929s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000425s | 0.000426s | 0.000972s | byte equality observed |
| mp_quote.test | 10 | 0.000935s | 0.000973s | 0.000933s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000927s | 0.000938s | 0.000944s | byte equality observed |
| mp_remove.test | 10 | 0.000945s | 0.000970s | 0.001020s | byte equality observed |
| mp_remove_if.test | 10 | 0.000948s | 0.000979s | 0.000957s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000959s | 0.000977s | 0.000967s | byte equality observed |
| mp_rename.test | 10 | 0.000939s | 0.000981s | 0.000972s | byte equality observed |
| mp_rename_2.test | 10 | 0.000426s | 0.000434s | 0.000904s | byte equality observed |
| mp_rename_v.test | 10 | 0.000439s | 0.000428s | 0.000912s | byte equality observed |
| mp_repeat.test | 10 | 0.000951s | 0.000974s | 0.000913s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000431s | 0.000435s | 0.000979s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000938s | 0.000943s | 0.000995s | byte equality observed |
| mp_replace.test | 10 | 0.000974s | 0.000964s | 0.000958s | byte equality observed |
| mp_replace_at.test | 10 | 0.000964s | 0.000963s | 0.000981s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000952s | 0.000947s | 0.000992s | byte equality observed |
| mp_replace_front.test | 10 | 0.000940s | 0.000966s | 0.000924s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000424s | 0.000424s | 0.001037s | byte equality observed |
| mp_replace_if.test | 10 | 0.000981s | 0.000999s | 0.000954s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000927s | 0.000924s | 0.000996s | byte equality observed |
| mp_replace_second.test | 10 | 0.000939s | 0.000945s | 0.000968s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000422s | 0.000417s | 0.000916s | byte equality observed |
| mp_replace_third.test | 10 | 0.000953s | 0.000936s | 0.000944s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000428s | 0.000430s | 0.001010s | byte equality observed |
| mp_reverse.test | 10 | 0.000940s | 0.000934s | 0.000981s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000963s | 0.000960s | 0.000970s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000920s | 0.000938s | 0.000993s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000978s | 0.000937s | 0.000986s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000964s | 0.000995s | 0.000968s | byte equality observed |
| mp_same.test | 10 | 0.000947s | 0.000954s | 0.000936s | byte equality observed |
| mp_second.test | 10 | 0.000961s | 0.000946s | 0.000926s | byte equality observed |
| mp_second_2.test | 10 | 0.000427s | 0.000429s | 0.000945s | byte equality observed |
| mp_set_contains.test | 10 | 0.000955s | 0.000950s | 0.000942s | byte equality observed |
| mp_set_difference.test | 10 | 0.000951s | 0.000945s | 0.000973s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000956s | 0.000909s | 0.000971s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000943s | 0.000943s | 0.000931s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000962s | 0.000989s | 0.000980s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000954s | 0.000965s | 0.000988s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000966s | 0.000942s | 0.000932s | byte equality observed |
| mp_set_union.test | 10 | 0.000941s | 0.000954s | 0.000956s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000968s | 0.000969s | 0.000976s | byte equality observed |
| mp_similar.test | 10 | 0.000943s | 0.000952s | 0.000954s | byte equality observed |
| mp_size.test | 10 | 0.000944s | 0.000956s | 0.000935s | byte equality observed |
| mp_size_2.test | 10 | 0.000431s | 0.000415s | 0.000917s | byte equality observed |
| mp_slice.test | 10 | 0.000964s | 0.000991s | 0.000915s | byte equality observed |
| mp_slice_2.test | 10 | 0.000414s | 0.000418s | 0.000988s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000958s | 0.000944s | 0.000981s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000981s | 0.000975s | 0.000967s | byte equality observed |
| mp_sort.test | 10 | 0.000947s | 0.000990s | 0.000972s | byte equality observed |
| mp_sort_q.test | 10 | 0.000926s | 0.000958s | 0.000955s | byte equality observed |
| mp_split.test | 10 | 0.000947s | 0.000954s | 0.000974s | byte equality observed |
| mp_starts_with.test | 10 | 0.000929s | 0.000988s | 0.000980s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000933s | 0.000945s | 0.000984s | byte equality observed |
| mp_take.test | 10 | 0.000949s | 0.000942s | 0.000963s | byte equality observed |
| mp_take_2.test | 10 | 0.000431s | 0.000421s | 0.000988s | byte equality observed |
| mp_third.test | 10 | 0.000969s | 0.000959s | 0.000929s | byte equality observed |
| mp_third_2.test | 10 | 0.000423s | 0.000432s | 0.000968s | byte equality observed |
| mp_transform.test | 10 | 0.000931s | 0.000943s | 0.000948s | byte equality observed |
| mp_transform_2.test | 10 | 0.000980s | 0.000925s | 0.000969s | byte equality observed |
| mp_transform_front.test | 10 | 0.000964s | 0.000995s | 0.000945s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000434s | 0.000426s | 0.000942s | byte equality observed |
| mp_transform_if.test | 10 | 0.000956s | 0.000934s | 0.000968s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000958s | 0.000987s | 0.000985s | byte equality observed |
| mp_transform_q.test | 10 | 0.000950s | 0.000945s | 0.000964s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000994s | 0.000919s | 0.000967s | byte equality observed |
| mp_transform_second.test | 10 | 0.000934s | 0.000942s | 0.000942s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000427s | 0.000434s | 0.000929s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000954s | 0.000961s | 0.000961s | byte equality observed |
| mp_transform_third.test | 10 | 0.000968s | 0.000964s | 0.000942s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000423s | 0.000409s | 0.000941s | byte equality observed |
| mp_unique.test | 10 | 0.000954s | 0.000954s | 0.000957s | byte equality observed |
| mp_unique_if.test | 10 | 0.000954s | 0.000935s | 0.000960s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000963s | 0.000947s | 0.000948s | byte equality observed |
| mp_valid.test | 10 | 0.000967s | 0.000968s | 0.000967s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000948s | 0.000940s | 0.000930s | byte equality observed |
| mp_value.test | 10 | 0.000433s | 0.000431s | 0.000970s | byte equality observed |
| mp_with_index.test | 10 | 0.001327s | 0.001252s | 0.001179s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000423s | 0.000415s | 0.000947s | byte equality observed |
| mpl.test | 10 | 0.000968s | 0.000921s | 0.000965s | byte equality observed |
| mpl_list.test | 10 | 0.000953s | 0.000965s | 0.000946s | byte equality observed |
| mpl_tuple.test | 10 | 0.000971s | 0.000936s | 0.000939s | byte equality observed |
| mpl_version.test | 10 | 0.000981s | 0.000928s | 0.000989s | byte equality observed |
| set_version.test | 10 | 0.000950s | 0.000962s | 0.001007s | byte equality observed |
| tuple_apply.test | 10 | 0.000954s | 0.000952s | 0.000941s | byte equality observed |
| tuple_for_each.test | 10 | 0.000984s | 0.001001s | 0.000958s | byte equality observed |
| tuple_transform.test | 10 | 0.000966s | 0.000957s | 0.000961s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000961s | 0.000937s | 0.000980s | byte equality observed |
| tuple_version.test | 10 | 0.000944s | 0.000925s | 0.000974s | byte equality observed |
| utility_version.test | 10 | 0.000959s | 0.000963s | 0.000978s | byte equality observed |
| version.test | 10 | 0.000966s | 0.000962s | 0.000971s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
