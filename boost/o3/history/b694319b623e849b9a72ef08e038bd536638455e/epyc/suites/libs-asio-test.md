# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.906368 | 5.055882 | 5.108701 | 0.002672 | 0.002938 | 0.002739 |
| any_completion_executor_select.test | RUN | 0.927372 | 5.039714 | 5.514015 | 0.002776 | 0.002916 | 0.002614 |
| any_completion_handler.test | RUN | 0.940200 | 4.398922 | 4.679312 | 0.002168 | 0.002321 | 0.002120 |
| any_completion_handler_select.test | RUN | 1.002649 | 4.635830 | 5.099005 | 0.001874 | 0.002500 | 0.002162 |
| any_io_executor.test | RUN | 0.893491 | 5.295127 | 5.526613 | 0.002620 | 0.002824 | 0.002740 |
| any_io_executor_select.test | RUN | 0.946412 | 5.284614 | 5.918665 | 0.002768 | 0.002787 | 0.002800 |
| append.test | RUN | 0.764728 | 4.212864 | 4.212992 | 0.001879 | 0.002112 | 0.002113 |
| append_select.test | RUN | 0.816807 | 4.322317 | 4.130643 | 0.002197 | 0.002188 | 0.001866 |
| as_tuple.test | RUN | 1.070349 | 5.006981 | 5.909826 | 0.002151 | 0.002730 | 0.002346 |
| as_tuple_select.test | RUN | 1.055948 | 4.987557 | 5.898323 | 0.001928 | 0.002245 | 0.002192 |
| associated_allocator.test | LINK | 0.227915 | 0.453422 | 0.722915 | — | — | — |
| associated_allocator_select.test | LINK | 0.248872 | 0.459935 | 0.721899 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.256180 | 0.488263 | 0.796714 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.254744 | 0.491175 | 0.770095 | — | — | — |
| associated_executor.test | LINK | 0.371380 | 0.838711 | 1.290435 | — | — | — |
| associated_executor_select.test | LINK | 0.365858 | 0.852242 | 1.229982 | — | — | — |
| associated_immediate_executor.test | LINK | 0.332309 | 0.783345 | 1.152483 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.339670 | 0.808236 | 1.096616 | — | — | — |
| associator.test | LINK | 0.187747 | 0.381892 | 0.592218 | — | — | — |
| associator_select.test | LINK | 0.179920 | 0.390198 | 0.584074 | — | — | — |
| awaitable.test | LINK | 0.190893 | 0.375197 | 0.570012 | — | — | — |
| awaitable_select.test | LINK | 0.194995 | 0.381992 | 0.577314 | — | — | — |
| basic_datagram_socket.test | LINK | 0.560178 | 1.186526 | 2.236811 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.566758 | 1.228460 | 2.343613 | — | — | — |
| basic_deadline_timer.test | LINK | 0.671483 | 1.450123 | 2.606443 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.692837 | 1.479815 | 2.622176 | — | — | — |
| basic_file.test | LINK | 0.194627 | 0.407085 | 0.591341 | — | — | — |
| basic_file_select.test | LINK | 0.185654 | 0.387681 | 0.574355 | — | — | — |
| basic_random_access_file.test | LINK | 0.185781 | 0.371511 | 0.564712 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.187595 | 0.371785 | 0.571031 | — | — | — |
| basic_raw_socket.test | LINK | 0.556871 | 1.207357 | 2.270336 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.567759 | 1.226754 | 2.327418 | — | — | — |
| basic_readable_pipe.test | LINK | 0.544710 | 1.183595 | 1.915565 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.569083 | 1.245993 | 2.418788 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.555777 | 1.171406 | 2.245030 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.562392 | 1.233246 | 2.366429 | — | — | — |
| basic_signal_set.test | LINK | 0.520861 | 1.122520 | 1.705556 | — | — | — |
| basic_signal_set_select.test | LINK | 0.553376 | 1.185105 | 2.153603 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.551384 | 1.199495 | 2.270404 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.571966 | 1.212005 | 2.348445 | — | — | — |
| basic_stream_file.test | LINK | 0.182763 | 0.395818 | 0.538559 | — | — | — |
| basic_stream_file_select.test | LINK | 0.199558 | 0.396192 | 0.545494 | — | — | — |
| basic_stream_socket.test | LINK | 0.548494 | 1.201274 | 2.256293 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.560180 | 1.201904 | 2.338677 | — | — | — |
| basic_streambuf.test | LINK | 0.276154 | 0.566119 | 0.838734 | — | — | — |
| basic_streambuf_select.test | LINK | 0.290013 | 0.579594 | 0.819777 | — | — | — |
| basic_waitable_timer.test | LINK | 0.521470 | 1.117818 | 2.105778 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.548047 | 1.148646 | 2.159583 | — | — | — |
| basic_writable_pipe.test | LINK | 0.537472 | 1.151562 | 1.922652 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.579731 | 1.229985 | 2.411889 | — | — | — |
| bind_allocator.test | RUN | 0.879836 | 4.278523 | 4.656177 | 0.002241 | 0.002470 | 0.002623 |
| bind_allocator_select.test | RUN | 0.917698 | 4.236476 | 4.738882 | 0.002397 | 0.002456 | 0.002456 |
| bind_cancellation_slot.test | RUN | 0.913039 | 4.237718 | 4.681950 | 0.001552 | 0.001627 | 0.001474 |
| bind_cancellation_slot_select.test | RUN | 0.900562 | 4.260675 | 4.411728 | 0.001535 | 0.001667 | 0.001578 |
| bind_executor.test | RUN | 0.550847 | 2.830218 | 2.780047 | 0.002132 | 0.002786 | 0.002658 |
| bind_executor_select.test | RUN | 0.563295 | 3.075908 | 3.002046 | 0.002128 | 0.002106 | 0.002698 |
| bind_immediate_executor.test | RUN | 0.424909 | 2.584817 | 1.830851 | 0.001461 | 0.001537 | 0.001563 |
| bind_immediate_executor_select.test | RUN | 0.436746 | 2.385527 | 2.210230 | 0.001506 | 0.001515 | 0.001451 |
| buffer.test | RUN | 0.273730 | 0.987227 | 1.106719 | 0.001495 | 0.001433 | 0.001390 |
| buffer_select.test | RUN | 0.272900 | 0.997790 | 1.108494 | 0.001464 | 0.001272 | 0.001387 |
| buffer_registration.test | LINK | 0.203811 | 0.508604 | 0.660775 | — | — | — |
| buffer_registration_select.test | LINK | 0.203790 | 0.511008 | 0.677820 | — | — | — |
| buffered_read_stream.test | RUN | 0.919103 | 6.660317 | 7.071282 | 0.001978 | 0.002704 | 0.002687 |
| buffered_read_stream_select.test | RUN | 0.936405 | 6.957118 | 6.915641 | 0.002013 | 0.002696 | 0.002630 |
| buffered_stream.test | RUN | 1.721838 | 10.035108 | 11.265392 | 0.002508 | 0.002605 | 0.002870 |
| buffered_stream_select.test | RUN | 1.836028 | 10.139610 | 10.830800 | 0.002553 | 0.002619 | 0.002636 |
| buffered_write_stream.test | RUN | 1.716486 | 8.684938 | 9.500943 | 0.002454 | 0.002650 | 0.002349 |
| buffered_write_stream_select.test | RUN | 1.730825 | 8.826230 | 9.117736 | 0.002584 | 0.002658 | 0.002436 |
| buffers_iterator.test | RUN | 0.441768 | 0.893537 | 1.700230 | 0.001978 | 0.001954 | 0.002036 |
| buffers_iterator_select.test | RUN | 0.441591 | 0.879387 | 1.682792 | 0.002162 | 0.001926 | 0.002066 |
| cancel_after.test | RUN | 1.360084 | 6.846018 | 7.042098 | 0.004152 | 0.004149 | 0.004268 |
| cancel_after_select.test | RUN | 1.374020 | 6.833451 | 6.953809 | 0.003908 | 0.004003 | 0.004194 |
| cancel_at.test | RUN | 1.343789 | 5.745073 | 6.299806 | 0.003708 | 0.003531 | 0.003732 |
| cancel_at_select.test | RUN | 1.253137 | 5.383985 | 6.184224 | 0.003753 | 0.003540 | 0.003411 |
| cancellation_signal.test | LINK | 0.145843 | 0.304858 | 0.427596 | — | — | — |
| cancellation_signal_select.test | LINK | 0.181706 | 0.307340 | 0.437865 | — | — | — |
| cancellation_state.test | LINK | 0.207988 | 0.312345 | 0.428607 | — | — | — |
| cancellation_state_select.test | LINK | 0.241811 | 0.310037 | 0.429065 | — | — | — |
| cancellation_type.test | LINK | 0.185407 | 0.245131 | 0.343877 | — | — | — |
| cancellation_type_select.test | LINK | 0.185555 | 0.245527 | 0.515968 | — | — | — |
| co_composed.test | RUN | 0.184012 | 0.246420 | 0.590152 | 0.001995 | 0.001526 | 0.001833 |
| co_composed_select.test | RUN | 0.188062 | 0.253490 | 0.560176 | 0.001717 | 0.001540 | 0.001792 |
| co_spawn.test | LINK | 0.190502 | 0.251768 | 0.597789 | — | — | — |
| co_spawn_select.test | LINK | 0.183362 | 0.249622 | 0.551359 | — | — | — |
| completion_condition.test | LINK | 0.239068 | 0.478917 | 0.765459 | — | — | — |
| completion_condition_select.test | LINK | 0.241030 | 0.425298 | 0.805809 | — | — | — |
| compose.test | RUN | 1.079519 | 5.328342 | 6.029836 | 0.002523 | 0.002211 | 0.002524 |
| compose_select.test | RUN | 1.098080 | 5.231313 | 5.883255 | 0.002155 | 0.002170 | 0.002528 |
| composed.test | RUN | 1.068456 | 5.262465 | 5.744211 | 0.002194 | 0.002080 | 0.002220 |
| composed_select.test | RUN | 1.054921 | 5.163740 | 5.720115 | 0.002224 | 0.002112 | 0.001950 |
| config.test | RUN | 0.490848 | 3.454004 | 2.449701 | 0.002088 | 0.002118 | 0.002131 |
| config_select.test | RUN | 0.581016 | 3.649818 | 3.159180 | 0.002298 | 0.001894 | 0.002105 |
| connect.test | LINK | 1.913865 | 11.010117 | 12.305239 | — | — | — |
| connect_select.test | LINK | 1.899045 | 11.055686 | 12.315637 | — | — | — |
| connect_pipe.test | RUN | 0.954575 | 4.266135 | 4.521341 | 0.001984 | 0.002388 | 0.002036 |
| connect_pipe_select.test | RUN | 0.965235 | 4.425138 | 4.916977 | 0.002183 | 0.002288 | 0.002204 |
| consign.test | RUN | 0.799703 | 4.202984 | 4.160852 | 0.001934 | 0.002097 | 0.002328 |
| consign_select.test | RUN | 0.810597 | 4.329473 | 4.026230 | 0.002138 | 0.001803 | 0.001758 |
| coroutine.test | LINK | 0.206404 | 0.452976 | 0.620574 | — | — | — |
| coroutine_select.test | LINK | 0.206971 | 0.453164 | 0.597606 | — | — | — |
| deadline_timer.test | RUN | 1.169476 | 5.393284 | 6.077910 | 0.003674 | 0.002935 | 0.003315 |
| deadline_timer_select.test | RUN | 1.205073 | 5.341511 | 6.014187 | 0.003477 | 0.003343 | 0.003740 |
| deferred.test | RUN | 0.204415 | 0.406606 | 0.603678 | 0.002136 | 0.001892 | 0.001927 |
| deferred_select.test | RUN | 0.226996 | 0.413567 | 0.603614 | 0.001956 | 0.001862 | 0.002037 |
| detached.test | LINK | 0.243685 | 0.460680 | 0.685430 | — | — | — |
| detached_select.test | LINK | 0.229595 | 0.455293 | 0.686382 | — | — | — |
| disposition.test | RUN | 0.287749 | 1.046282 | 1.234569 | 0.001571 | 0.002179 | 0.002039 |
| disposition_select.test | RUN | 0.199554 | 1.037790 | 1.215672 | 0.002102 | 0.002177 | 0.002103 |
| error.test | RUN | 0.200599 | 1.010239 | 1.106810 | 0.001550 | 0.002098 | 0.002050 |
| error_select.test | RUN | 0.186460 | 1.030906 | 1.149209 | 0.001514 | 0.001961 | 0.002064 |
| file_base.test | LINK | 0.225421 | 0.863368 | 1.211885 | — | — | — |
| file_base_select.test | LINK | 0.222532 | 0.762722 | 1.105725 | — | — | — |
| fwd_first.test | LINK | 0.504505 | 1.235569 | 2.115845 | — | — | — |
| fwd_last.test | LINK | 0.495556 | 1.151086 | 2.078165 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.191267 | 0.480112 | 0.778892 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.190047 | 0.479703 | 0.779803 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.789704 | 4.050105 | 3.885315 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.769138 | 4.142252 | 3.851304 | — | — | — |
| generic_raw_protocol.test | LINK | 0.804260 | 4.038776 | 3.848928 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.791268 | 4.137307 | 3.766939 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.706289 | 3.422058 | 3.253694 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.693351 | 3.454029 | 3.305971 | — | — | — |
| generic_stream_protocol.test | LINK | 0.746895 | 3.708821 | 3.526031 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.753299 | 3.759512 | 3.550414 | — | — | — |
| high_resolution_timer.test | LINK | 0.317025 | 0.719853 | 1.151031 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.321477 | 0.738375 | 1.151311 | — | — | — |
| immediate.test | LINK | 0.217235 | 0.553686 | 0.726773 | — | — | — |
| immediate_select.test | LINK | 0.219484 | 0.554203 | 0.733012 | — | — | — |
| inline_executor.test | RUN | 0.267966 | 0.832531 | 1.080786 | 0.001528 | 0.001496 | 0.001511 |
| inline_executor_select.test | RUN | 0.270214 | 0.841167 | 1.086944 | 0.001414 | 0.001517 | 0.001492 |
| inline_or_executor.test | RUN | 0.449236 | 2.409247 | 1.987417 | 0.001548 | 0.001568 | 0.001459 |
| inline_or_executor_select.test | RUN | 0.463811 | 2.506328 | 2.201511 | 0.001462 | 0.001573 | 0.001424 |
| io_context.test | RUN | 0.657132 | 3.654142 | 3.397077 | 0.002649 | 0.002418 | 0.002547 |
| io_context_select.test | RUN | 0.673347 | 3.608132 | 3.400025 | 0.002376 | 0.002310 | 0.002522 |
| io_context_strand.test | RUN | 0.607211 | 4.563497 | 4.149447 | 0.002451 | 0.002742 | 0.002998 |
| io_context_strand_select.test | RUN | 0.618634 | 4.420464 | 3.918700 | 0.002213 | 0.002928 | 0.002886 |
| ip_address.test | LINK | 0.229190 | 1.182152 | 1.711153 | — | — | — |
| ip_address_select.test | LINK | 0.225447 | 1.190603 | 1.646429 | — | — | — |
| ip_address_v4.test | LINK | 0.232463 | 1.277851 | 1.536263 | — | — | — |
| ip_address_v4_select.test | LINK | 0.230595 | 1.259693 | 1.353410 | — | — | — |
| ip_address_v6.test | LINK | 0.284706 | 1.596906 | 1.237429 | — | — | — |
| ip_address_v6_select.test | LINK | 0.284594 | 1.368699 | 1.220758 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.209066 | 0.514344 | 0.804378 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.205690 | 0.516571 | 0.806668 | — | — | — |
| ip_basic_resolver.test | LINK | 0.330891 | 0.725204 | 1.199801 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.335162 | 0.751008 | 1.248386 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.115719 | 0.240944 | 0.343078 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.118227 | 0.246397 | 0.343525 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.207231 | 0.496218 | 0.753602 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.206224 | 0.498669 | 0.785129 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.201012 | 0.482891 | 0.750344 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.197851 | 0.482097 | 0.736052 | — | — | — |
| ip_host_name.test | RUN | 0.208980 | 0.634142 | 0.824665 | 0.001532 | 0.001442 | 0.001446 |
| ip_host_name_select.test | RUN | 0.207484 | 0.632056 | 0.843390 | 0.001389 | 0.001516 | 0.001450 |
| ip_icmp.test | RUN | 0.962439 | 7.042173 | 8.390443 | 0.001493 | 0.002116 | 0.002166 |
| ip_icmp_select.test | RUN | 0.956267 | 7.329904 | 8.325412 | 0.001370 | 0.002078 | 0.001898 |
| ip_multicast.test | RUN | 0.585393 | 4.460447 | 5.081909 | 0.001670 | 0.002197 | 0.001998 |
| ip_multicast_select.test | RUN | 0.608078 | 4.444556 | 4.949126 | 0.001537 | 0.002064 | 0.002207 |
| ip_resolver_query_base.test | LINK | 0.135083 | 0.426361 | 0.600430 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.136957 | 0.417004 | 0.600904 | — | — | — |
| ip_tcp.test | RUN | 1.448393 | 13.040218 | 12.653453 | 0.001973 | 0.003292 | 0.003243 |
| ip_tcp_select.test | RUN | 1.417553 | 13.528099 | 12.151233 | 0.002046 | 0.002797 | 0.003063 |
| ip_udp.test | RUN | 1.050032 | 9.158522 | 8.846765 | 0.001698 | 0.002418 | 0.001831 |
| ip_udp_select.test | RUN | 1.029933 | 9.477314 | 8.615625 | 0.001419 | 0.002306 | 0.002114 |
| ip_unicast.test | RUN | 0.529495 | 4.031993 | 4.441218 | 0.001946 | 0.001966 | 0.001818 |
| ip_unicast_select.test | RUN | 0.572593 | 4.205406 | 4.378001 | 0.001900 | 0.002253 | 0.001930 |
| ip_v6_only.test | RUN | 0.871567 | 4.302747 | 4.602080 | 0.001895 | 0.002338 | 0.002186 |
| ip_v6_only_select.test | RUN | 0.895719 | 4.419022 | 4.595047 | 0.002114 | 0.002111 | 0.002413 |
| is_read_buffered.test | RUN | 0.637738 | 1.396434 | 2.564728 | 0.001698 | 0.002340 | 0.001972 |
| is_read_buffered_select.test | RUN | 0.662078 | 1.457113 | 2.729111 | 0.001630 | 0.002030 | 0.001969 |
| is_write_buffered.test | RUN | 0.604732 | 1.422696 | 2.669609 | 0.001896 | 0.001964 | 0.001907 |
| is_write_buffered_select.test | RUN | 0.621234 | 1.415357 | 2.601753 | 0.001782 | 0.002062 | 0.001836 |
| local_basic_endpoint.test | LINK | 0.317975 | 0.777906 | 1.366883 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.324247 | 0.759080 | 1.395215 | — | — | — |
| local_connect_pair.test | LINK | 0.808483 | 4.178850 | 4.213455 | — | — | — |
| local_connect_pair_select.test | LINK | 0.821186 | 4.143298 | 4.130678 | — | — | — |
| local_datagram_protocol.test | LINK | 1.066189 | 5.386143 | 5.606298 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.093253 | 5.463432 | 5.494880 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.083188 | 5.275923 | 5.660125 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.095493 | 5.384032 | 5.627068 | — | — | — |
| local_stream_protocol.test | LINK | 1.028550 | 5.100503 | 5.373155 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.041145 | 5.096155 | 5.399595 | — | — | — |
| placeholders.test | LINK | 0.195517 | 0.426881 | 0.638713 | — | — | — |
| placeholders_select.test | LINK | 0.193527 | 0.428543 | 0.631151 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.547846 | 1.129482 | 1.918429 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.553220 | 1.216675 | 2.388193 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.550906 | 1.187283 | 1.961195 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.564667 | 1.212461 | 2.386802 | — | — | — |
| posix_descriptor_base.test | LINK | 0.223665 | 0.461253 | 0.598654 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.218757 | 0.456398 | 0.607281 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.035896 | 5.091588 | 5.208155 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.079569 | 5.229927 | 5.580364 | — | — | — |
| prepend.test | RUN | 0.814358 | 4.230807 | 4.373474 | 0.001944 | 0.002214 | 0.001856 |
| prepend_select.test | RUN | 0.841940 | 4.269626 | 4.342431 | 0.001862 | 0.001919 | 0.001770 |
| random_access_file.test | LINK | 0.487829 | 1.020187 | 1.482312 | — | — | — |
| random_access_file_select.test | LINK | 0.506380 | 1.101157 | 1.979650 | — | — | — |
| read.test | RUN | 3.887841 | 25.827811 | 23.199824 | 0.002926 | 0.002611 | 0.002428 |
| read_select.test | RUN | 3.941431 | 25.846411 | 23.329312 | 0.002877 | 0.002731 | 0.002594 |
| read_at.test | RUN | 3.828714 | 36.022950 | 32.657234 | 0.003354 | 0.003672 | 0.003456 |
| read_at_select.test | RUN | 3.871902 | 35.592469 | 33.066992 | 0.003483 | 0.003232 | 0.003570 |
| read_until.test | RUN | 1.705505 | 10.001862 | 8.472252 | 0.002448 | 0.002230 | 0.002070 |
| read_until_select.test | RUN | 1.731688 | 10.063193 | 8.859231 | 0.002443 | 0.002296 | 0.002137 |
| readable_pipe.test | LINK | 0.853246 | 4.236591 | 4.087961 | — | — | — |
| readable_pipe_select.test | LINK | 0.887845 | 4.443524 | 4.423162 | — | — | — |
| recycling_allocator.test | RUN | 0.273122 | 0.664805 | 0.947134 | 0.002040 | 0.001935 | 0.002034 |
| recycling_allocator_select.test | RUN | 0.271707 | 0.663873 | 0.950469 | 0.001888 | 0.002070 | 0.001988 |
| redirect_disposition.test | LINK | 1.111945 | 5.983996 | 6.475888 | — | — | — |
| redirect_disposition_select.test | LINK | 1.130925 | 5.982716 | 6.360718 | — | — | — |
| redirect_error.test | LINK | 1.025070 | 4.877084 | 5.698412 | — | — | — |
| redirect_error_select.test | LINK | 1.024563 | 4.851892 | 5.737140 | — | — | — |
| registered_buffer.test | LINK | 0.265321 | 0.529637 | 0.827985 | — | — | — |
| registered_buffer_select.test | LINK | 0.267293 | 0.543709 | 0.810479 | — | — | — |
| signal_set.test | RUN | 0.808115 | 4.079817 | 3.883551 | 0.001938 | 0.002033 | 0.002082 |
| signal_set_select.test | RUN | 0.847184 | 4.269690 | 4.411961 | 0.002082 | 0.002104 | 0.002026 |
| signal_set_base.test | LINK | 0.231726 | 0.425476 | 0.632354 | — | — | — |
| signal_set_base_select.test | LINK | 0.212839 | 0.428944 | 0.629948 | — | — | — |
| socket_base.test | RUN | 1.111324 | 6.050972 | 6.079218 | 0.002220 | 0.002102 | 0.001956 |
| socket_base_select.test | RUN | 1.141942 | 5.903081 | 6.088730 | 0.002258 | 0.002320 | 0.002240 |
| spawn.test | RUN | 1.751799 | 9.952121 | 9.793776 | 0.002060 | 0.002504 | 0.002339 |
| spawn_select.test | RUN | 1.782881 | 9.940880 | 9.707359 | 0.002288 | 0.002528 | 0.002499 |
| static_thread_pool.test | RUN | 0.486877 | 1.008757 | 1.463217 | 0.002094 | 0.002152 | 0.002023 |
| static_thread_pool_select.test | RUN | 0.522668 | 1.076240 | 2.022058 | 0.001737 | 0.001905 | 0.002083 |
| steady_timer.test | LINK | 0.526514 | 1.151440 | 2.169549 | — | — | — |
| steady_timer_select.test | LINK | 0.547499 | 1.174977 | 2.122926 | — | — | — |
| strand.test | RUN | 1.131267 | 5.631472 | 6.282853 | 0.002770 | 0.002494 | 0.002948 |
| strand_select.test | RUN | 1.146086 | 5.573615 | 6.174329 | 0.002708 | 0.002782 | 0.002339 |
| stream_file.test | LINK | 0.493394 | 1.060700 | 1.491301 | — | — | — |
| stream_file_select.test | LINK | 0.525272 | 1.125912 | 2.057194 | — | — | — |
| streambuf.test | RUN | 0.297465 | 0.844871 | 1.059658 | 0.001490 | 0.001532 | 0.002084 |
| streambuf_select.test | RUN | 0.195116 | 0.741864 | 1.014011 | 0.001605 | 0.001544 | 0.002026 |
| system_timer.test | LINK | 0.668333 | 3.468060 | 3.911967 | — | — | — |
| system_timer_select.test | LINK | 0.671467 | 3.449932 | 3.467255 | — | — | — |
| system_context.test | LINK | 0.296857 | 0.648199 | 0.851386 | — | — | — |
| system_context_select.test | LINK | 0.310209 | 0.691084 | 1.077599 | — | — | — |
| system_executor.test | LINK | 0.391655 | 2.013057 | 1.570111 | — | — | — |
| system_executor_select.test | LINK | 0.405882 | 1.981118 | 1.771934 | — | — | — |
| this_coro.test | LINK | 0.119869 | 0.247789 | 0.323383 | — | — | — |
| this_coro_select.test | LINK | 0.119991 | 0.246944 | 0.337916 | — | — | — |
| thread_pool.test | RUN | 0.464117 | 3.441078 | 2.509635 | 0.003294 | 0.003842 | 0.003108 |
| thread_pool_select.test | RUN | 0.476553 | 3.685047 | 2.763868 | 0.003218 | 0.003703 | 0.003514 |
| time_traits.test | LINK | 0.254621 | 0.839186 | 1.236355 | — | — | — |
| time_traits_select.test | LINK | 0.256015 | 0.852258 | 1.219322 | — | — | — |
| ts_buffer.test | LINK | 0.246303 | 0.897072 | 1.274313 | — | — | — |
| ts_buffer_select.test | LINK | 0.245564 | 0.879138 | 1.304037 | — | — | — |
| ts_executor.test | LINK | 0.348466 | 1.197352 | 1.985308 | — | — | — |
| ts_executor_select.test | LINK | 0.358093 | 1.268784 | 2.465896 | — | — | — |
| ts_internet.test | LINK | 0.374326 | 1.371799 | 2.593161 | — | — | — |
| ts_internet_select.test | LINK | 0.384383 | 1.375164 | 2.641692 | — | — | — |
| ts_io_context.test | LINK | 0.304358 | 1.047323 | 1.451173 | — | — | — |
| ts_io_context_select.test | LINK | 0.318991 | 1.126356 | 2.017183 | — | — | — |
| ts_net.test | LINK | 0.445414 | 1.619434 | 3.072944 | — | — | — |
| ts_net_select.test | LINK | 0.481045 | 1.630825 | 3.216663 | — | — | — |
| ts_netfwd.test | LINK | 0.443066 | 1.609131 | 3.164721 | — | — | — |
| ts_netfwd_select.test | LINK | 0.459529 | 1.662919 | 3.164599 | — | — | — |
| ts_socket.test | LINK | 0.363834 | 1.276519 | 2.443315 | — | — | — |
| ts_socket_select.test | LINK | 0.370540 | 1.278701 | 2.501766 | — | — | — |
| ts_timer.test | LINK | 0.322229 | 1.135318 | 2.135326 | — | — | — |
| ts_timer_select.test | LINK | 0.323724 | 1.198465 | 2.095384 | — | — | — |
| use_awaitable.test | LINK | 0.111536 | 0.394366 | 0.599833 | — | — | — |
| use_awaitable_select.test | LINK | 0.139140 | 0.373345 | 0.554659 | — | — | — |
| wait_traits.test | LINK | 0.169055 | 0.383686 | 0.547601 | — | — | — |
| wait_traits_select.test | LINK | 0.188371 | 0.380146 | 0.553926 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.183319 | 0.386731 | 0.589785 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.182611 | 0.392728 | 0.591779 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.181354 | 0.381268 | 0.547314 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.183732 | 0.384056 | 0.572179 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.180638 | 0.395188 | 0.561193 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.187333 | 0.396199 | 0.572168 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.184674 | 0.377018 | 0.550883 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.193750 | 0.392482 | 0.595927 | — | — | — |
| windows_object_handle.test | LINK | 0.480719 | 1.040148 | 1.525499 | — | — | — |
| windows_object_handle_select.test | LINK | 0.509128 | 1.132229 | 1.992843 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.509332 | 1.133891 | 1.667734 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.533610 | 1.193803 | 2.229701 | — | — | — |
| windows_random_access_handle.test | LINK | 0.481736 | 1.066815 | 1.488418 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.506616 | 1.111852 | 1.953158 | — | — | — |
| windows_stream_handle.test | LINK | 0.487822 | 1.063672 | 1.538526 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.510394 | 1.143107 | 1.986307 | — | — | — |
| writable_pipe.test | LINK | 0.858824 | 4.243814 | 4.437888 | — | — | — |
| writable_pipe_select.test | LINK | 0.895914 | 4.429259 | 4.672433 | — | — | — |
| write.test | RUN | 3.770290 | 21.226923 | 23.266787 | 0.002793 | 0.002704 | 0.002600 |
| write_select.test | RUN | 3.777503 | 21.316649 | 23.495204 | 0.003013 | 0.003075 | 0.002979 |
| write_at.test | RUN | 3.835633 | 29.276679 | 30.020001 | 0.003052 | 0.002971 | 0.003217 |
| write_at_select.test | RUN | 3.886708 | 29.270957 | 30.095789 | 0.003219 | 0.003355 | 0.003052 |
| any_executor.test | RUN | 1.349024 | 10.328557 | 8.772939 | 0.003217 | 0.002652 | 0.002402 |
| blocking.test | RUN | 2.839789 | 12.371264 | 19.609419 | 0.008353 | 0.008818 | 0.007891 |
| blocking_adaptation.test | RUN | 1.438774 | 5.507174 | 9.113010 | 0.004349 | 0.004376 | 0.004458 |
| context_as.test | RUN | 0.730021 | 3.773385 | 3.033127 | 0.002162 | 0.002226 | 0.002138 |
| executor.test | RUN | 0.200045 | 0.392787 | 0.597140 | 0.001829 | 0.002064 | 0.001964 |
| inline_exception_handling.test | RUN | 2.680360 | 11.484728 | 18.175725 | 0.005545 | 0.005668 | 0.008477 |
| invocable_archetype.test | RUN | 0.193951 | 0.414462 | 0.600357 | 0.001870 | 0.002170 | 0.002057 |
| mapping.test | RUN | 2.682142 | 11.669017 | 19.431212 | 0.005734 | 0.005889 | 0.005800 |
| outstanding_work.test | RUN | 1.365858 | 5.229138 | 8.898052 | 0.004678 | 0.004218 | 0.004645 |
| prefer_only.test | RUN | 0.417102 | 2.191639 | 2.017122 | 0.002122 | 0.002062 | 0.002047 |
| relationship.test | RUN | 1.021508 | 4.436005 | 8.020216 | 0.003210 | 0.003228 | 0.003248 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.002×, 0.999× | 0.992× |
| clang | 0.996× | 0.997×, 0.994× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001956s | 0.001944s | 0.001961s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001900s | 0.001891s | 0.001943s | byte equality observed |
| any_completion_handler.test | 10 | 0.001491s | 0.001480s | 0.001472s | byte equality observed |
| any_completion_handler_select.test | 9 | 0.001486s | 0.001504s | 0.001500s | byte equality observed |
| any_io_executor.test | 4 | 0.001882s | 0.001918s | 0.001881s | byte equality observed |
| any_io_executor_select.test | 7 | 0.001918s | 0.001891s | 0.001910s | byte equality observed |
| append.test | 9 | 0.001422s | 0.001415s | 0.001405s | byte equality observed |
| append_select.test | 7 | 0.001386s | 0.001393s | 0.001420s | byte equality observed |
| as_tuple.test | 8 | 0.001534s | 0.001514s | 0.001571s | byte equality observed |
| as_tuple_select.test | 8 | 0.001424s | 0.001441s | 0.001426s | byte equality observed |
| bind_allocator.test | 1 | 0.001884s | 0.001794s | 0.001894s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001484s | 0.001615s | 0.001510s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001284s | 0.001294s | 0.001263s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001214s | 0.001206s | 0.001187s | byte equality observed |
| bind_executor.test | 1 | 0.001784s | 0.001792s | 0.001777s | byte equality observed |
| bind_executor_select.test | 1 | 0.002047s | 0.002054s | 0.002037s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001237s | 0.001268s | 0.001233s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001314s | 0.001287s | 0.001255s | byte equality observed |
| buffer.test | 9 | 0.001261s | 0.001248s | 0.001217s | byte equality observed |
| buffer_select.test | 9 | 0.001223s | 0.001285s | 0.001198s | byte equality observed |
| buffered_read_stream.test | 7 | 0.001607s | 0.001576s | 0.001637s | byte equality observed |
| buffered_read_stream_select.test | 8 | 0.001540s | 0.001598s | 0.001578s | byte equality observed |
| buffered_stream.test | 10 | 0.001576s | 0.001594s | 0.001642s | byte equality observed |
| buffered_stream_select.test | 9 | 0.001542s | 0.001521s | 0.001579s | byte equality observed |
| buffered_write_stream.test | 8 | 0.001624s | 0.001564s | 0.001574s | byte equality observed |
| buffered_write_stream_select.test | 9 | 0.001597s | 0.001568s | 0.001628s | byte equality observed |
| buffers_iterator.test | 10 | 0.001190s | 0.001213s | 0.001170s | byte equality observed |
| buffers_iterator_select.test | 8 | 0.001138s | 0.001167s | 0.001140s | byte equality observed |
| cancel_after.test | 1 | 0.003218s | 0.003201s | 0.003325s | byte equality observed |
| cancel_after_select.test | 1 | 0.002802s | 0.002742s | 0.002743s | byte equality observed |
| cancel_at.test | 1 | 0.003417s | 0.003384s | 0.003362s | byte equality observed |
| cancel_at_select.test | 1 | 0.003249s | 0.003237s | 0.003224s | byte equality observed |
| co_composed.test | 10 | 0.001195s | 0.001182s | 0.001200s | byte equality observed |
| co_composed_select.test | 10 | 0.001127s | 0.001157s | 0.001154s | byte equality observed |
| compose.test | 1 | 0.001791s | 0.001846s | 0.001853s | byte equality observed |
| compose_select.test | 1 | 0.001506s | 0.001511s | 0.001505s | byte equality observed |
| composed.test | 1 | 0.002064s | 0.002063s | 0.002041s | byte equality observed |
| composed_select.test | 1 | 0.001610s | 0.001576s | 0.001602s | byte equality observed |
| config.test | 6 | 0.001234s | 0.001274s | 0.001272s | byte equality observed |
| config_select.test | 7 | 0.001295s | 0.001271s | 0.001280s | byte equality observed |
| connect_pipe.test | 10 | 0.001332s | 0.001348s | 0.001301s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001370s | 0.001322s | 0.001312s | byte equality observed |
| consign.test | 10 | 0.001309s | 0.001293s | 0.001373s | byte equality observed |
| consign_select.test | 8 | 0.001220s | 0.001236s | 0.001233s | byte equality observed |
| deadline_timer.test | 1 | 0.002512s | 0.002553s | 0.002554s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002306s | 0.002276s | 0.002298s | byte equality observed |
| deferred.test | 10 | 0.001118s | 0.001104s | 0.001117s | byte equality observed |
| deferred_select.test | 10 | 0.001065s | 0.001092s | 0.001103s | byte equality observed |
| disposition.test | 10 | 0.001141s | 0.001141s | 0.001154s | byte equality observed |
| disposition_select.test | 10 | 0.001141s | 0.001147s | 0.001146s | byte equality observed |
| error.test | 10 | 0.001110s | 0.001137s | 0.001109s | byte equality observed |
| error_select.test | 10 | 0.001127s | 0.001128s | 0.001129s | byte equality observed |
| inline_executor.test | 10 | 0.001140s | 0.001154s | 0.001141s | byte equality observed |
| inline_executor_select.test | 10 | 0.001137s | 0.001138s | 0.001142s | byte equality observed |
| inline_or_executor.test | 10 | 0.001144s | 0.001148s | 0.001138s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001142s | 0.001154s | 0.001130s | byte equality observed |
| io_context.test | 1 | 0.002056s | 0.002031s | 0.002091s | byte equality observed |
| io_context_select.test | 1 | 0.002403s | 0.002231s | 0.002449s | byte equality observed |
| io_context_strand.test | 1 | 0.002345s | 0.002379s | 0.002365s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002162s | 0.002090s | 0.002215s | byte equality observed |
| ip_host_name.test | 10 | 0.001147s | 0.001145s | 0.001145s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001105s | 0.001114s | 0.001099s | byte equality observed |
| ip_icmp.test | 10 | 0.001148s | 0.001151s | 0.001126s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001141s | 0.001153s | 0.001126s | byte equality observed |
| ip_multicast.test | 10 | 0.001233s | 0.001234s | 0.001228s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001210s | 0.001200s | 0.001200s | byte equality observed |
| ip_tcp.test | 10 | 0.001721s | 0.001714s | 0.001705s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001638s | 0.001653s | 0.001646s | byte equality observed |
| ip_udp.test | 10 | 0.001246s | 0.001319s | 0.001240s | byte equality observed |
| ip_udp_select.test | 10 | 0.001238s | 0.001380s | 0.001229s | byte equality observed |
| ip_unicast.test | 10 | 0.001200s | 0.001313s | 0.001190s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001178s | 0.001316s | 0.001172s | byte equality observed |
| ip_v6_only.test | 10 | 0.001281s | 0.001317s | 0.001193s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001335s | 0.001342s | 0.001173s | byte equality observed |
| is_read_buffered.test | 10 | 0.001267s | 0.001183s | 0.001096s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001210s | 0.001210s | 0.001161s | byte equality observed |
| is_write_buffered.test | 10 | 0.001270s | 0.001229s | 0.001293s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001254s | 0.001187s | 0.001251s | byte equality observed |
| prepend.test | 10 | 0.001287s | 0.001283s | 0.001281s | byte equality observed |
| prepend_select.test | 10 | 0.001244s | 0.001262s | 0.001249s | byte equality observed |
| read.test | 10 | 0.001724s | 0.001679s | 0.001644s | byte equality observed |
| read_at.test | 9 | 0.002047s | 0.002193s | 0.002112s | byte equality observed |
| read_at_select.test | 9 | 0.002082s | 0.002172s | 0.002174s | byte equality observed |
| read_select.test | 10 | 0.001716s | 0.001736s | 0.001662s | byte equality observed |
| read_until.test | 10 | 0.001456s | 0.001418s | 0.001442s | byte equality observed |
| read_until_select.test | 10 | 0.001439s | 0.001432s | 0.001417s | byte equality observed |
| recycling_allocator.test | 10 | 0.001244s | 0.001203s | 0.001190s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001254s | 0.001291s | 0.001232s | byte equality observed |
| signal_set.test | 10 | 0.001260s | 0.001239s | 0.001236s | byte equality observed |
| signal_set_select.test | 10 | 0.001261s | 0.001267s | 0.001194s | byte equality observed |
| socket_base.test | 10 | 0.001350s | 0.001367s | 0.001360s | byte equality observed |
| socket_base_select.test | 10 | 0.001331s | 0.001316s | 0.001345s | byte equality observed |
| spawn.test | 10 | 0.001444s | 0.001429s | 0.001517s | byte equality observed |
| spawn_select.test | 10 | 0.001459s | 0.001490s | 0.001487s | byte equality observed |
| static_thread_pool.test | 10 | 0.001199s | 0.001227s | 0.001190s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001131s | 0.001157s | 0.001158s | byte equality observed |
| strand.test | 1 | 0.002213s | 0.002123s | 0.002306s | byte equality observed |
| strand_select.test | 1 | 0.001852s | 0.001862s | 0.001813s | byte equality observed |
| streambuf.test | 10 | 0.001234s | 0.001246s | 0.001229s | byte equality observed |
| streambuf_select.test | 10 | 0.001248s | 0.001255s | 0.001250s | byte equality observed |
| thread_pool.test | 8 | 0.002832s | 0.002853s | 0.002798s | byte equality observed |
| thread_pool_select.test | 8 | 0.002825s | 0.002853s | 0.002837s | byte equality observed |
| write.test | 10 | 0.001845s | 0.001752s | 0.001701s | byte equality observed |
| write_at.test | 10 | 0.001909s | 0.001949s | 0.001886s | byte equality observed |
| write_at_select.test | 10 | 0.001923s | 0.001985s | 0.001886s | byte equality observed |
| write_select.test | 9 | 0.001807s | 0.001729s | 0.001809s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
