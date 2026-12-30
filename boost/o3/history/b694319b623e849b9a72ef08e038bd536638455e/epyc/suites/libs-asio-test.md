# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.894973 | 4.747945 | 4.332954 | 0.003626 | 0.003327 | 0.003434 |
| any_completion_executor_select.test | RUN | 0.922696 | 4.648170 | 4.747976 | 0.003597 | 0.002760 | 0.003469 |
| any_completion_handler.test | RUN | 1.003947 | 4.113736 | 4.011598 | 0.002742 | 0.002634 | 0.002526 |
| any_completion_handler_select.test | RUN | 0.993082 | 4.265337 | 4.370385 | 0.002712 | 0.001998 | 0.002667 |
| any_io_executor.test | RUN | 0.976526 | 4.949478 | 4.726549 | 0.002740 | 0.003186 | 0.003228 |
| any_io_executor_select.test | RUN | 0.947863 | 4.872591 | 5.143619 | 0.002743 | 0.003397 | 0.003163 |
| append.test | RUN | 0.833991 | 3.881950 | 3.692633 | 0.002582 | 0.002503 | 0.002722 |
| append_select.test | RUN | 0.815010 | 3.947482 | 3.547204 | 0.002482 | 0.002325 | 0.002201 |
| as_tuple.test | RUN | 1.023363 | 4.774983 | 5.076988 | 0.002790 | 0.002366 | 0.002487 |
| as_tuple_select.test | RUN | 1.046228 | 4.737365 | 5.019874 | 0.002522 | 0.002374 | 0.002118 |
| associated_allocator.test | LINK | 0.233589 | 0.426076 | 0.591977 | — | — | — |
| associated_allocator_select.test | LINK | 0.240799 | 0.451028 | 0.570933 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.246923 | 0.473318 | 0.587576 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.252508 | 0.477390 | 0.643559 | — | — | — |
| associated_executor.test | LINK | 0.369326 | 0.832797 | 1.039146 | — | — | — |
| associated_executor_select.test | LINK | 0.363509 | 0.802208 | 1.063208 | — | — | — |
| associated_immediate_executor.test | LINK | 0.331940 | 0.759991 | 0.860224 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.338364 | 0.732542 | 0.879484 | — | — | — |
| associator.test | LINK | 0.198705 | 0.360524 | 0.478372 | — | — | — |
| associator_select.test | LINK | 0.193648 | 0.352883 | 0.487627 | — | — | — |
| awaitable.test | LINK | 0.189174 | 0.363693 | 0.459736 | — | — | — |
| awaitable_select.test | LINK | 0.190507 | 0.365379 | 0.436170 | — | — | — |
| basic_datagram_socket.test | LINK | 0.585231 | 1.103587 | 1.824847 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.575557 | 1.140581 | 1.886173 | — | — | — |
| basic_deadline_timer.test | LINK | 0.670920 | 1.302679 | 2.055393 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.697931 | 1.365922 | 2.071930 | — | — | — |
| basic_file.test | LINK | 0.196225 | 0.365017 | 0.481127 | — | — | — |
| basic_file_select.test | LINK | 0.198178 | 0.367529 | 0.481053 | — | — | — |
| basic_random_access_file.test | LINK | 0.198389 | 0.350472 | 0.474918 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.198226 | 0.351478 | 0.465696 | — | — | — |
| basic_raw_socket.test | LINK | 0.588624 | 1.145866 | 1.774031 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.585405 | 1.177123 | 1.855648 | — | — | — |
| basic_readable_pipe.test | LINK | 0.550951 | 1.085753 | 1.553180 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.571138 | 1.161762 | 1.888482 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.582791 | 1.104378 | 1.799344 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.583908 | 1.126635 | 1.821683 | — | — | — |
| basic_signal_set.test | LINK | 0.539214 | 1.026689 | 1.446053 | — | — | — |
| basic_signal_set_select.test | LINK | 0.544668 | 1.099009 | 1.746886 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.582462 | 1.105841 | 1.775500 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.604105 | 1.141916 | 1.796836 | — | — | — |
| basic_stream_file.test | LINK | 0.192298 | 0.350553 | 0.495711 | — | — | — |
| basic_stream_file_select.test | LINK | 0.190745 | 0.354579 | 0.505116 | — | — | — |
| basic_stream_socket.test | LINK | 0.581856 | 1.108206 | 1.821416 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.588222 | 1.155881 | 1.831066 | — | — | — |
| basic_streambuf.test | LINK | 0.289942 | 0.547520 | 0.718053 | — | — | — |
| basic_streambuf_select.test | LINK | 0.308839 | 0.515042 | 0.720543 | — | — | — |
| basic_waitable_timer.test | LINK | 0.548940 | 1.057088 | 1.710992 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.546405 | 1.077842 | 1.727593 | — | — | — |
| basic_writable_pipe.test | LINK | 0.547856 | 1.079051 | 1.548354 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.592719 | 1.158430 | 1.881628 | — | — | — |
| bind_allocator.test | RUN | 0.881298 | 4.072735 | 4.004134 | 0.002896 | 0.003013 | 0.002338 |
| bind_allocator_select.test | RUN | 0.898519 | 4.141021 | 3.951245 | 0.002359 | 0.002826 | 0.002656 |
| bind_cancellation_slot.test | RUN | 0.904482 | 4.119076 | 4.010844 | 0.002050 | 0.001949 | 0.001832 |
| bind_cancellation_slot_select.test | RUN | 0.912929 | 4.137887 | 3.825950 | 0.002040 | 0.002138 | 0.001929 |
| bind_executor.test | RUN | 0.630846 | 2.859904 | 2.412968 | 0.003016 | 0.003422 | 0.002931 |
| bind_executor_select.test | RUN | 0.638433 | 3.070799 | 2.439954 | 0.002682 | 0.003244 | 0.003229 |
| bind_immediate_executor.test | RUN | 0.481219 | 2.506441 | 1.594668 | 0.002006 | 0.001768 | 0.001988 |
| bind_immediate_executor_select.test | RUN | 0.505439 | 2.383760 | 1.752942 | 0.002064 | 0.001968 | 0.002066 |
| buffer.test | RUN | 0.304802 | 1.008404 | 0.963001 | 0.002115 | 0.001824 | 0.001961 |
| buffer_select.test | RUN | 0.309887 | 0.998520 | 0.965873 | 0.002140 | 0.001597 | 0.001783 |
| buffer_registration.test | LINK | 0.247625 | 0.514337 | 0.569385 | — | — | — |
| buffer_registration_select.test | LINK | 0.248375 | 0.520791 | 0.554454 | — | — | — |
| buffered_read_stream.test | RUN | 1.032881 | 6.537005 | 6.025320 | 0.002637 | 0.003231 | 0.003042 |
| buffered_read_stream_select.test | RUN | 1.020960 | 6.544130 | 6.368828 | 0.003220 | 0.002750 | 0.003283 |
| buffered_stream.test | RUN | 1.998361 | 9.875982 | 9.937438 | 0.003012 | 0.003186 | 0.002948 |
| buffered_stream_select.test | RUN | 2.025629 | 9.920525 | 9.667080 | 0.002948 | 0.003121 | 0.003112 |
| buffered_write_stream.test | RUN | 1.761041 | 8.570114 | 8.637425 | 0.002642 | 0.002913 | 0.002976 |
| buffered_write_stream_select.test | RUN | 1.780002 | 8.564150 | 8.144790 | 0.002745 | 0.002358 | 0.002863 |
| buffers_iterator.test | RUN | 0.450836 | 0.835296 | 1.387833 | 0.002551 | 0.002527 | 0.002524 |
| buffers_iterator_select.test | RUN | 0.452361 | 0.832870 | 1.401152 | 0.001630 | 0.002402 | 0.002365 |
| cancel_after.test | RUN | 1.354297 | 6.543037 | 6.118727 | 0.005722 | 0.005366 | 0.005248 |
| cancel_after_select.test | RUN | 1.381712 | 6.524000 | 6.061066 | 0.005568 | 0.004545 | 0.005128 |
| cancel_at.test | RUN | 1.287230 | 5.540100 | 5.441632 | 0.004585 | 0.004360 | 0.003916 |
| cancel_at_select.test | RUN | 1.252918 | 5.521292 | 5.392492 | 0.004963 | 0.004469 | 0.004251 |
| cancellation_signal.test | LINK | 0.168703 | 0.312058 | 0.369476 | — | — | — |
| cancellation_signal_select.test | LINK | 0.176085 | 0.309723 | 0.362229 | — | — | — |
| cancellation_state.test | LINK | 0.184008 | 0.313066 | 0.367074 | — | — | — |
| cancellation_state_select.test | LINK | 0.255333 | 0.314182 | 0.377057 | — | — | — |
| cancellation_type.test | LINK | 0.197305 | 0.244456 | 0.298140 | — | — | — |
| cancellation_type_select.test | LINK | 0.197719 | 0.242695 | 0.489871 | — | — | — |
| co_composed.test | RUN | 0.197407 | 0.261585 | 0.450528 | 0.002408 | 0.002031 | 0.001853 |
| co_composed_select.test | RUN | 0.188642 | 0.258546 | 0.488609 | 0.002078 | 0.001858 | 0.001767 |
| co_spawn.test | LINK | 0.193544 | 0.256254 | 0.463991 | — | — | — |
| co_spawn_select.test | LINK | 0.190790 | 0.246995 | 0.477205 | — | — | — |
| completion_condition.test | LINK | 0.255689 | 0.434299 | 0.626972 | — | — | — |
| completion_condition_select.test | LINK | 0.245210 | 0.541833 | 0.620764 | — | — | — |
| compose.test | RUN | 1.133605 | 5.190907 | 5.096133 | 0.002877 | 0.002890 | 0.003067 |
| compose_select.test | RUN | 1.121308 | 5.131394 | 5.024979 | 0.002223 | 0.002658 | 0.003115 |
| composed.test | RUN | 1.097107 | 5.142511 | 4.905362 | 0.002976 | 0.002674 | 0.002806 |
| composed_select.test | RUN | 1.058096 | 5.007380 | 4.996000 | 0.002777 | 0.002426 | 0.002584 |
| config.test | RUN | 0.588778 | 3.225713 | 2.187044 | 0.002610 | 0.002754 | 0.002468 |
| config_select.test | RUN | 0.619214 | 3.453018 | 2.706499 | 0.002548 | 0.002426 | 0.002460 |
| connect.test | LINK | 1.951393 | 10.878196 | 10.426766 | — | — | — |
| connect_select.test | LINK | 1.919274 | 10.814140 | 10.501177 | — | — | — |
| connect_pipe.test | RUN | 0.964980 | 3.986869 | 3.924178 | 0.002624 | 0.002646 | 0.002730 |
| connect_pipe_select.test | RUN | 0.980219 | 4.169959 | 4.202194 | 0.002710 | 0.002589 | 0.002738 |
| consign.test | RUN | 0.822543 | 3.897411 | 3.624865 | 0.002856 | 0.002563 | 0.002460 |
| consign_select.test | RUN | 0.820480 | 4.000374 | 3.529139 | 0.002413 | 0.002455 | 0.002200 |
| coroutine.test | LINK | 0.200788 | 0.409253 | 0.543733 | — | — | — |
| coroutine_select.test | LINK | 0.202547 | 0.412457 | 0.493626 | — | — | — |
| deadline_timer.test | RUN | 1.214845 | 5.203711 | 5.083037 | 0.004678 | 0.004351 | 0.004260 |
| deadline_timer_select.test | RUN | 1.217965 | 5.136478 | 4.962435 | 0.004569 | 0.002889 | 0.004282 |
| deferred.test | RUN | 0.217952 | 0.376808 | 0.535552 | 0.002556 | 0.002583 | 0.002518 |
| deferred_select.test | RUN | 0.218167 | 0.375897 | 0.518516 | 0.002276 | 0.002438 | 0.002522 |
| detached.test | LINK | 0.242809 | 0.414346 | 0.579004 | — | — | — |
| detached_select.test | LINK | 0.248942 | 0.406889 | 0.574004 | — | — | — |
| disposition.test | RUN | 0.230965 | 0.976584 | 1.042285 | 0.001938 | 0.002451 | 0.002295 |
| disposition_select.test | RUN | 0.229175 | 0.983866 | 1.033420 | 0.001834 | 0.002520 | 0.002546 |
| error.test | RUN | 0.210335 | 0.950228 | 0.904623 | 0.002028 | 0.002322 | 0.002580 |
| error_select.test | RUN | 0.208629 | 0.942388 | 0.892389 | 0.001758 | 0.002388 | 0.002324 |
| file_base.test | LINK | 0.267275 | 0.791213 | 0.808729 | — | — | — |
| file_base_select.test | LINK | 0.270288 | 0.790237 | 0.780836 | — | — | — |
| fwd_first.test | LINK | 0.608451 | 1.261697 | 1.784488 | — | — | — |
| fwd_last.test | LINK | 0.603934 | 1.161763 | 1.759779 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.232446 | 0.491104 | 0.628428 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.229848 | 0.485224 | 0.617973 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.888674 | 4.042378 | 3.485046 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.867494 | 4.226468 | 3.421912 | — | — | — |
| generic_raw_protocol.test | LINK | 0.878708 | 4.023022 | 3.519332 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.862097 | 4.180424 | 3.529397 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.786956 | 3.414779 | 3.047317 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.776225 | 3.471506 | 3.052629 | — | — | — |
| generic_stream_protocol.test | LINK | 0.828147 | 3.713818 | 3.275343 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.822526 | 3.845314 | 3.254843 | — | — | — |
| high_resolution_timer.test | LINK | 0.380197 | 0.714664 | 0.988530 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.382046 | 0.747825 | 1.026270 | — | — | — |
| immediate.test | LINK | 0.263242 | 0.547562 | 0.620555 | — | — | — |
| immediate_select.test | LINK | 0.265549 | 0.551827 | 0.624868 | — | — | — |
| inline_executor.test | RUN | 0.322107 | 0.834585 | 0.916549 | 0.002124 | 0.001946 | 0.001884 |
| inline_executor_select.test | RUN | 0.325740 | 0.834863 | 0.929684 | 0.002162 | 0.001940 | 0.001669 |
| inline_or_executor.test | RUN | 0.518619 | 2.459531 | 1.753717 | 0.002077 | 0.001860 | 0.001810 |
| inline_or_executor_select.test | RUN | 0.535268 | 2.510988 | 1.945600 | 0.001677 | 0.001904 | 0.001794 |
| io_context.test | RUN | 0.739521 | 3.754640 | 3.100250 | 0.003288 | 0.003250 | 0.002869 |
| io_context_select.test | RUN | 0.756994 | 3.680534 | 3.119266 | 0.003060 | 0.002788 | 0.003135 |
| io_context_strand.test | RUN | 0.706756 | 4.073122 | 3.719177 | 0.002934 | 0.003351 | 0.003134 |
| io_context_strand_select.test | RUN | 0.713705 | 4.353560 | 3.909914 | 0.003157 | 0.003492 | 0.003490 |
| ip_address.test | LINK | 0.266854 | 1.078988 | 1.291948 | — | — | — |
| ip_address_select.test | LINK | 0.263634 | 1.067082 | 1.250272 | — | — | — |
| ip_address_v4.test | LINK | 0.279081 | 1.150728 | 1.418521 | — | — | — |
| ip_address_v4_select.test | LINK | 0.277910 | 1.136342 | 1.371928 | — | — | — |
| ip_address_v6.test | LINK | 0.320681 | 1.486321 | 1.084932 | — | — | — |
| ip_address_v6_select.test | LINK | 0.328011 | 1.282575 | 1.052758 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.245288 | 0.515655 | 0.663786 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.236153 | 0.493044 | 0.674114 | — | — | — |
| ip_basic_resolver.test | LINK | 0.377242 | 0.717033 | 0.979172 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.377096 | 0.741150 | 1.026209 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.133732 | 0.242522 | 0.302819 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.133772 | 0.236918 | 0.297008 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.238014 | 0.488407 | 0.628093 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.236330 | 0.496985 | 0.632698 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.222581 | 0.482049 | 0.619415 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.223153 | 0.481470 | 0.632136 | — | — | — |
| ip_host_name.test | RUN | 0.235735 | 0.638106 | 0.701857 | 0.001348 | 0.001872 | 0.001870 |
| ip_host_name_select.test | RUN | 0.235589 | 0.632746 | 0.702059 | 0.001866 | 0.001794 | 0.001912 |
| ip_icmp.test | RUN | 1.064818 | 7.108498 | 6.213032 | 0.002194 | 0.002476 | 0.002294 |
| ip_icmp_select.test | RUN | 1.075325 | 7.219948 | 5.819556 | 0.002183 | 0.002334 | 0.002223 |
| ip_multicast.test | RUN | 0.643623 | 4.359312 | 4.086089 | 0.001930 | 0.002340 | 0.002130 |
| ip_multicast_select.test | RUN | 0.666454 | 4.312883 | 4.033997 | 0.001920 | 0.002480 | 0.002150 |
| ip_resolver_query_base.test | LINK | 0.161831 | 0.391510 | 0.451928 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.164001 | 0.378403 | 0.469542 | — | — | — |
| ip_tcp.test | RUN | 1.984002 | 12.300365 | 10.839435 | 0.003682 | 0.003075 | 0.003369 |
| ip_tcp_select.test | RUN | 1.973574 | 12.800261 | 10.533281 | 0.003103 | 0.003447 | 0.002830 |
| ip_udp.test | RUN | 1.711411 | 8.788875 | 7.566908 | 0.002739 | 0.002626 | 0.002084 |
| ip_udp_select.test | RUN | 1.677392 | 9.000317 | 7.359055 | 0.002718 | 0.002720 | 0.002412 |
| ip_unicast.test | RUN | 0.873890 | 3.830728 | 3.693866 | 0.002256 | 0.002667 | 0.002520 |
| ip_unicast_select.test | RUN | 0.884892 | 3.970865 | 3.672918 | 0.002688 | 0.002543 | 0.002014 |
| ip_v6_only.test | RUN | 0.893873 | 4.006955 | 3.617118 | 0.002549 | 0.002580 | 0.002403 |
| ip_v6_only_select.test | RUN | 0.913427 | 4.104110 | 3.670086 | 0.002566 | 0.002601 | 0.002320 |
| is_read_buffered.test | RUN | 0.631149 | 1.278724 | 2.033765 | 0.002373 | 0.002431 | 0.002486 |
| is_read_buffered_select.test | RUN | 0.651691 | 1.332577 | 2.089762 | 0.002398 | 0.002468 | 0.002198 |
| is_write_buffered.test | RUN | 0.640696 | 1.287205 | 1.951287 | 0.002328 | 0.002378 | 0.002428 |
| is_write_buffered_select.test | RUN | 0.648357 | 1.340375 | 2.003091 | 0.002094 | 0.002110 | 0.002292 |
| local_basic_endpoint.test | LINK | 0.332129 | 0.682037 | 1.091456 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.332456 | 0.690567 | 1.076115 | — | — | — |
| local_connect_pair.test | LINK | 0.823399 | 3.954803 | 3.417703 | — | — | — |
| local_connect_pair_select.test | LINK | 0.819094 | 3.935659 | 3.393374 | — | — | — |
| local_datagram_protocol.test | LINK | 1.045219 | 5.215331 | 4.722463 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.071943 | 5.258859 | 4.600159 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.103694 | 5.082290 | 4.815930 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.117884 | 5.131496 | 4.840547 | — | — | — |
| local_stream_protocol.test | LINK | 1.033162 | 4.847861 | 4.479655 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.048681 | 4.837991 | 4.430002 | — | — | — |
| placeholders.test | LINK | 0.219363 | 0.387059 | 0.491930 | — | — | — |
| placeholders_select.test | LINK | 0.214210 | 0.387403 | 0.502987 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.572869 | 1.048906 | 1.485887 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.580252 | 1.101741 | 1.780669 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.568981 | 1.072533 | 1.525057 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.586342 | 1.123418 | 1.836284 | — | — | — |
| posix_descriptor_base.test | LINK | 0.242787 | 0.390960 | 0.470983 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.232056 | 0.411653 | 0.495169 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.067181 | 4.805285 | 4.332053 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.055033 | 4.907791 | 4.475650 | — | — | — |
| prepend.test | RUN | 0.820020 | 3.956479 | 3.499244 | 0.002236 | 0.002420 | 0.002066 |
| prepend_select.test | RUN | 0.834296 | 4.067368 | 3.505355 | 0.002080 | 0.002244 | 0.002127 |
| random_access_file.test | LINK | 0.497063 | 0.963817 | 1.167351 | — | — | — |
| random_access_file_select.test | LINK | 0.528626 | 1.036479 | 1.521400 | — | — | — |
| read.test | RUN | 3.930855 | 25.443353 | 20.027878 | 0.003323 | 0.002977 | 0.003004 |
| read_select.test | RUN | 3.947200 | 25.458599 | 20.366972 | 0.003330 | 0.003304 | 0.003088 |
| read_at.test | RUN | 3.857079 | 37.130244 | 27.318769 | 0.003861 | 0.003665 | 0.003436 |
| read_at_select.test | RUN | 3.878424 | 36.802663 | 27.409508 | 0.003456 | 0.004017 | 0.003478 |
| read_until.test | RUN | 1.687007 | 9.539693 | 7.686491 | 0.002910 | 0.002646 | 0.002435 |
| read_until_select.test | RUN | 1.683288 | 9.605055 | 7.938664 | 0.003266 | 0.002445 | 0.002323 |
| readable_pipe.test | LINK | 0.842256 | 3.986958 | 3.333186 | — | — | — |
| readable_pipe_select.test | LINK | 0.886434 | 4.193806 | 3.610335 | — | — | — |
| recycling_allocator.test | RUN | 0.280511 | 0.624853 | 0.742668 | 0.002235 | 0.002380 | 0.002175 |
| recycling_allocator_select.test | RUN | 0.270534 | 0.621421 | 0.700541 | 0.002269 | 0.002274 | 0.002160 |
| redirect_disposition.test | LINK | 1.101900 | 5.667068 | 5.176236 | — | — | — |
| redirect_disposition_select.test | LINK | 1.154274 | 5.668971 | 5.138515 | — | — | — |
| redirect_error.test | LINK | 1.032864 | 4.765342 | 4.591834 | — | — | — |
| redirect_error_select.test | LINK | 1.041606 | 4.726480 | 4.534681 | — | — | — |
| registered_buffer.test | LINK | 0.268149 | 0.487954 | 0.624678 | — | — | — |
| registered_buffer_select.test | LINK | 0.270651 | 0.488014 | 0.633762 | — | — | — |
| signal_set.test | RUN | 0.792816 | 3.897198 | 3.114240 | 0.002524 | 0.002495 | 0.002082 |
| signal_set_select.test | RUN | 0.856266 | 4.062999 | 3.527218 | 0.002588 | 0.002503 | 0.002058 |
| signal_set_base.test | LINK | 0.242362 | 0.399943 | 0.501876 | — | — | — |
| signal_set_base_select.test | LINK | 0.236174 | 0.405675 | 0.501834 | — | — | — |
| socket_base.test | RUN | 1.058170 | 6.182169 | 4.892076 | 0.002806 | 0.002698 | 0.002420 |
| socket_base_select.test | RUN | 1.140575 | 5.892104 | 4.852698 | 0.002866 | 0.002768 | 0.002646 |
| spawn.test | RUN | 1.762054 | 9.520909 | 8.343748 | 0.002628 | 0.002845 | 0.002575 |
| spawn_select.test | RUN | 1.743555 | 9.451329 | 8.259217 | 0.002724 | 0.002830 | 0.002528 |
| static_thread_pool.test | RUN | 0.492273 | 0.921513 | 1.166850 | 0.002120 | 0.001918 | 0.002364 |
| static_thread_pool_select.test | RUN | 0.519612 | 0.975227 | 1.461588 | 0.002352 | 0.002028 | 0.002295 |
| steady_timer.test | LINK | 0.523377 | 1.035058 | 1.584179 | — | — | — |
| steady_timer_select.test | LINK | 0.546588 | 1.067723 | 1.597761 | — | — | — |
| strand.test | RUN | 1.072685 | 5.329483 | 4.971346 | 0.003326 | 0.003592 | 0.003064 |
| strand_select.test | RUN | 1.140382 | 5.359084 | 4.924193 | 0.002796 | 0.003710 | 0.002678 |
| stream_file.test | LINK | 0.507426 | 0.987312 | 1.200528 | — | — | — |
| stream_file_select.test | LINK | 0.540052 | 1.051848 | 1.512513 | — | — | — |
| streambuf.test | RUN | 0.242427 | 0.636244 | 0.861627 | 0.001762 | 0.002004 | 0.002412 |
| streambuf_select.test | RUN | 0.218466 | 0.570845 | 0.664100 | 0.001807 | 0.001856 | 0.001842 |
| system_timer.test | LINK | 0.708314 | 3.536167 | 3.043866 | — | — | — |
| system_timer_select.test | LINK | 0.729563 | 3.488583 | 2.788636 | — | — | — |
| system_context.test | LINK | 0.340465 | 0.641652 | 0.688416 | — | — | — |
| system_context_select.test | LINK | 0.351327 | 0.693861 | 0.874734 | — | — | — |
| system_executor.test | LINK | 0.439866 | 2.019870 | 1.331477 | — | — | — |
| system_executor_select.test | LINK | 0.451651 | 1.972807 | 1.488031 | — | — | — |
| this_coro.test | LINK | 0.136425 | 0.251737 | 0.280111 | — | — | — |
| this_coro_select.test | LINK | 0.135848 | 0.275484 | 0.282262 | — | — | — |
| thread_pool.test | RUN | 0.505374 | 3.622739 | 1.738162 | 0.003348 | 0.003579 | 0.004042 |
| thread_pool_select.test | RUN | 0.524699 | 3.669614 | 2.118998 | 0.003442 | 0.003315 | 0.003838 |
| time_traits.test | LINK | 0.285688 | 0.800001 | 0.608262 | — | — | — |
| time_traits_select.test | LINK | 0.301093 | 0.799801 | 0.893738 | — | — | — |
| ts_buffer.test | LINK | 0.274255 | 0.839075 | 1.022019 | — | — | — |
| ts_buffer_select.test | LINK | 0.279674 | 0.843020 | 1.018138 | — | — | — |
| ts_executor.test | LINK | 0.390699 | 1.154533 | 1.549124 | — | — | — |
| ts_executor_select.test | LINK | 0.420758 | 1.204747 | 1.909725 | — | — | — |
| ts_internet.test | LINK | 0.411518 | 1.258279 | 2.017058 | — | — | — |
| ts_internet_select.test | LINK | 0.425913 | 1.292280 | 2.067474 | — | — | — |
| ts_io_context.test | LINK | 0.334189 | 0.949433 | 1.164706 | — | — | — |
| ts_io_context_select.test | LINK | 0.356799 | 1.004724 | 1.520567 | — | — | — |
| ts_net.test | LINK | 0.510643 | 1.452069 | 2.374235 | — | — | — |
| ts_net_select.test | LINK | 0.518582 | 1.501016 | 2.382532 | — | — | — |
| ts_netfwd.test | LINK | 0.509577 | 1.464650 | 2.359813 | — | — | — |
| ts_netfwd_select.test | LINK | 0.525289 | 1.518125 | 2.455282 | — | — | — |
| ts_socket.test | LINK | 0.430242 | 1.147067 | 1.876465 | — | — | — |
| ts_socket_select.test | LINK | 0.596159 | 1.172818 | 1.853071 | — | — | — |
| ts_timer.test | LINK | 0.539170 | 1.015912 | 1.615040 | — | — | — |
| ts_timer_select.test | LINK | 0.556468 | 1.057144 | 1.637009 | — | — | — |
| use_awaitable.test | LINK | 0.198058 | 0.344415 | 0.456218 | — | — | — |
| use_awaitable_select.test | LINK | 0.193477 | 0.342254 | 0.452715 | — | — | — |
| wait_traits.test | LINK | 0.203254 | 0.348268 | 0.462732 | — | — | — |
| wait_traits_select.test | LINK | 0.201190 | 0.342266 | 0.482511 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.190357 | 0.354937 | 0.475046 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.190535 | 0.348312 | 0.452868 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.187124 | 0.361488 | 0.463548 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.193371 | 0.360680 | 0.439725 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.191053 | 0.342424 | 0.421198 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.187027 | 0.340783 | 0.435469 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.180586 | 0.355607 | 0.415540 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.190463 | 0.346965 | 0.410290 | — | — | — |
| windows_object_handle.test | LINK | 0.479236 | 0.936924 | 1.181965 | — | — | — |
| windows_object_handle_select.test | LINK | 0.514840 | 1.007335 | 1.508626 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.510944 | 0.991279 | 1.295517 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.541270 | 1.067193 | 1.597738 | — | — | — |
| windows_random_access_handle.test | LINK | 0.490132 | 0.960323 | 1.174433 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.521790 | 1.020115 | 1.524986 | — | — | — |
| windows_stream_handle.test | LINK | 0.500843 | 0.984935 | 1.186218 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.538352 | 1.051390 | 1.499972 | — | — | — |
| writable_pipe.test | LINK | 0.855634 | 3.934800 | 3.505616 | — | — | — |
| writable_pipe_select.test | LINK | 0.893978 | 4.117433 | 3.705520 | — | — | — |
| write.test | RUN | 3.823060 | 21.127854 | 19.202740 | 0.003424 | 0.003342 | 0.002834 |
| write_select.test | RUN | 3.806961 | 21.165249 | 19.298626 | 0.003307 | 0.003337 | 0.002790 |
| write_at.test | RUN | 3.836117 | 30.564373 | 25.223529 | 0.003698 | 0.003550 | 0.002928 |
| write_at_select.test | RUN | 3.896129 | 30.613077 | 25.794665 | 0.003742 | 0.003388 | 0.003204 |
| any_executor.test | RUN | 1.406783 | 10.463449 | 7.412232 | 0.003364 | 0.003484 | 0.002895 |
| blocking.test | RUN | 2.658215 | 11.900863 | 15.754577 | 0.009204 | 0.007971 | 0.009541 |
| blocking_adaptation.test | RUN | 1.298895 | 5.069398 | 7.294389 | 0.005470 | 0.005156 | 0.004973 |
| context_as.test | RUN | 0.720367 | 3.510229 | 2.469941 | 0.001795 | 0.002901 | 0.002640 |
| executor.test | RUN | 0.205315 | 0.372242 | 0.472950 | 0.002305 | 0.002539 | 0.002175 |
| inline_exception_handling.test | RUN | 2.637671 | 10.719487 | 16.187633 | 0.006603 | 0.006469 | 0.006622 |
| invocable_archetype.test | RUN | 0.193563 | 0.366046 | 0.482553 | 0.002526 | 0.002286 | 0.002052 |
| mapping.test | RUN | 2.661964 | 11.615950 | 15.207431 | 0.006431 | 0.006782 | 0.006270 |
| outstanding_work.test | RUN | 1.212790 | 4.613222 | 7.226910 | 0.004989 | 0.004742 | 0.004722 |
| prefer_only.test | RUN | 0.424872 | 1.964503 | 1.659739 | 0.002475 | 0.002484 | 0.002468 |
| relationship.test | RUN | 0.873969 | 4.652637 | 7.232674 | 0.003913 | 0.005177 | 0.005083 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.015×, 0.989× | 0.969× |
| clang | 0.992× | 1.005×, 0.978× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001925s | 0.001836s | 0.001834s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001936s | 0.001812s | 0.001830s | byte equality observed |
| any_completion_handler.test | 5 | 0.001510s | 0.001367s | 0.001437s | byte equality observed |
| any_completion_handler_select.test | 6 | 0.001522s | 0.001435s | 0.001430s | byte equality observed |
| any_io_executor.test | 5 | 0.001919s | 0.001803s | 0.001797s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001873s | 0.001841s | 0.001854s | byte equality observed |
| append.test | 8 | 0.001473s | 0.001411s | 0.001384s | byte equality observed |
| append_select.test | 8 | 0.001400s | 0.001357s | 0.001357s | byte equality observed |
| as_tuple.test | 6 | 0.001529s | 0.001486s | 0.001443s | byte equality observed |
| as_tuple_select.test | 8 | 0.001409s | 0.001375s | 0.001369s | byte equality observed |
| bind_allocator.test | 1 | 0.001946s | 0.001894s | 0.001925s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001675s | 0.001617s | 0.001668s | byte equality observed |
| bind_cancellation_slot.test | 8 | 0.001352s | 0.001353s | 0.001351s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001206s | 0.001224s | 0.001210s | byte equality observed |
| bind_executor.test | 1 | 0.001978s | 0.001906s | 0.001992s | byte equality observed |
| bind_executor_select.test | 1 | 0.002527s | 0.002451s | 0.002544s | byte equality observed |
| bind_immediate_executor.test | 9 | 0.001268s | 0.001295s | 0.001279s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001258s | 0.001233s | 0.001235s | byte equality observed |
| buffer.test | 10 | 0.001237s | 0.001170s | 0.001256s | byte equality observed |
| buffer_select.test | 10 | 0.001194s | 0.001197s | 0.001191s | byte equality observed |
| buffered_read_stream.test | 8 | 0.001545s | 0.001527s | 0.001625s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001482s | 0.001485s | 0.001505s | byte equality observed |
| buffered_stream.test | 10 | 0.001564s | 0.001589s | 0.001563s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001478s | 0.001492s | 0.001513s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001551s | 0.001555s | 0.001536s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001498s | 0.001516s | 0.001582s | byte equality observed |
| buffers_iterator.test | 10 | 0.001155s | 0.001173s | 0.001135s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001117s | 0.001161s | 0.001093s | byte equality observed |
| cancel_after.test | 1 | 0.003961s | 0.003876s | 0.004018s | byte equality observed |
| cancel_after_select.test | 1 | 0.003325s | 0.003317s | 0.003304s | byte equality observed |
| cancel_at.test | 1 | 0.004345s | 0.004309s | 0.004181s | byte equality observed |
| cancel_at_select.test | 1 | 0.004240s | 0.004241s | 0.004400s | byte equality observed |
| co_composed.test | 10 | 0.001218s | 0.001266s | 0.001209s | byte equality observed |
| co_composed_select.test | 10 | 0.001152s | 0.001222s | 0.001146s | byte equality observed |
| compose.test | 1 | 0.001999s | 0.002007s | 0.002096s | byte equality observed |
| compose_select.test | 1 | 0.001688s | 0.001676s | 0.001688s | byte equality observed |
| composed.test | 1 | 0.002547s | 0.002388s | 0.002551s | byte equality observed |
| composed_select.test | 1 | 0.001843s | 0.001791s | 0.001851s | byte equality observed |
| config.test | 9 | 0.001288s | 0.001290s | 0.001289s | byte equality observed |
| config_select.test | 9 | 0.001263s | 0.001284s | 0.001244s | byte equality observed |
| connect_pipe.test | 9 | 0.001278s | 0.001328s | 0.001324s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001305s | 0.001240s | 0.001283s | byte equality observed |
| consign.test | 10 | 0.001291s | 0.001282s | 0.001315s | byte equality observed |
| consign_select.test | 10 | 0.001165s | 0.001178s | 0.001247s | byte equality observed |
| deadline_timer.test | 1 | 0.002881s | 0.002819s | 0.002873s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002592s | 0.002565s | 0.002635s | byte equality observed |
| deferred.test | 10 | 0.001171s | 0.001170s | 0.001190s | byte equality observed |
| deferred_select.test | 10 | 0.001114s | 0.001097s | 0.001082s | byte equality observed |
| disposition.test | 10 | 0.001168s | 0.001147s | 0.001128s | byte equality observed |
| disposition_select.test | 10 | 0.001151s | 0.001140s | 0.001133s | byte equality observed |
| error.test | 10 | 0.001124s | 0.001132s | 0.001099s | byte equality observed |
| error_select.test | 10 | 0.001110s | 0.001128s | 0.001123s | byte equality observed |
| inline_executor.test | 10 | 0.001116s | 0.001130s | 0.001118s | byte equality observed |
| inline_executor_select.test | 10 | 0.001118s | 0.001104s | 0.001111s | byte equality observed |
| inline_or_executor.test | 10 | 0.001128s | 0.001116s | 0.001138s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001125s | 0.001128s | 0.001128s | byte equality observed |
| io_context.test | 1 | 0.002227s | 0.002264s | 0.002286s | byte equality observed |
| io_context_select.test | 1 | 0.002790s | 0.002725s | 0.002674s | byte equality observed |
| io_context_strand.test | 1 | 0.002844s | 0.002942s | 0.002837s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002564s | 0.002631s | 0.002520s | byte equality observed |
| ip_host_name.test | 10 | 0.001199s | 0.001198s | 0.001170s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001118s | 0.001127s | 0.001089s | byte equality observed |
| ip_icmp.test | 10 | 0.001155s | 0.001173s | 0.001112s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001165s | 0.001146s | 0.001095s | byte equality observed |
| ip_multicast.test | 10 | 0.001262s | 0.001245s | 0.001216s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001235s | 0.001212s | 0.001190s | byte equality observed |
| ip_tcp.test | 10 | 0.001729s | 0.001792s | 0.001658s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001623s | 0.001712s | 0.001535s | byte equality observed |
| ip_udp.test | 10 | 0.001217s | 0.001311s | 0.001206s | byte equality observed |
| ip_udp_select.test | 10 | 0.001236s | 0.001328s | 0.001204s | byte equality observed |
| ip_unicast.test | 10 | 0.001169s | 0.001293s | 0.001203s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001148s | 0.001243s | 0.001188s | byte equality observed |
| ip_v6_only.test | 10 | 0.001195s | 0.001255s | 0.001203s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001236s | 0.001241s | 0.001204s | byte equality observed |
| is_read_buffered.test | 10 | 0.001150s | 0.001193s | 0.001141s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001202s | 0.001190s | 0.001158s | byte equality observed |
| is_write_buffered.test | 10 | 0.001175s | 0.001195s | 0.001146s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001149s | 0.001242s | 0.001178s | byte equality observed |
| prepend.test | 10 | 0.001228s | 0.001330s | 0.001267s | byte equality observed |
| prepend_select.test | 10 | 0.001206s | 0.001259s | 0.001249s | byte equality observed |
| read.test | 10 | 0.001675s | 0.001747s | 0.001691s | byte equality observed |
| read_at.test | 9 | 0.002026s | 0.002223s | 0.001973s | byte equality observed |
| read_at_select.test | 9 | 0.001997s | 0.002268s | 0.001982s | byte equality observed |
| read_select.test | 10 | 0.001723s | 0.001757s | 0.001670s | byte equality observed |
| read_until.test | 10 | 0.001376s | 0.001427s | 0.001368s | byte equality observed |
| read_until_select.test | 10 | 0.001379s | 0.001381s | 0.001362s | byte equality observed |
| recycling_allocator.test | 10 | 0.001143s | 0.001182s | 0.001178s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001160s | 0.001194s | 0.001166s | byte equality observed |
| signal_set.test | 10 | 0.001195s | 0.001248s | 0.001133s | byte equality observed |
| signal_set_select.test | 10 | 0.001215s | 0.001211s | 0.001138s | byte equality observed |
| socket_base.test | 10 | 0.001342s | 0.001394s | 0.001289s | byte equality observed |
| socket_base_select.test | 10 | 0.001290s | 0.001368s | 0.001258s | byte equality observed |
| spawn.test | 10 | 0.001416s | 0.001454s | 0.001367s | byte equality observed |
| spawn_select.test | 10 | 0.001391s | 0.001405s | 0.001404s | byte equality observed |
| static_thread_pool.test | 10 | 0.001180s | 0.001120s | 0.001144s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001125s | 0.001115s | 0.001129s | byte equality observed |
| strand.test | 1 | 0.002230s | 0.002255s | 0.002269s | byte equality observed |
| strand_select.test | 1 | 0.001932s | 0.001943s | 0.001968s | byte equality observed |
| streambuf.test | 10 | 0.001228s | 0.001234s | 0.001267s | byte equality observed |
| streambuf_select.test | 10 | 0.001200s | 0.001192s | 0.001224s | byte equality observed |
| thread_pool.test | 8 | 0.002620s | 0.002621s | 0.002588s | byte equality observed |
| thread_pool_select.test | 8 | 0.002566s | 0.002584s | 0.002529s | byte equality observed |
| write.test | 10 | 0.001746s | 0.001637s | 0.001686s | byte equality observed |
| write_at.test | 10 | 0.001872s | 0.001792s | 0.001806s | byte equality observed |
| write_at_select.test | 9 | 0.001827s | 0.001762s | 0.001803s | byte equality observed |
| write_select.test | 10 | 0.001756s | 0.001667s | 0.001718s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
