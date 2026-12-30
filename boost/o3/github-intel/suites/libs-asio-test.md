# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.580227 | 3.480894 | 2.936764 | 0.002027 | 0.001706 | 0.001788 |
| any_completion_executor_select.test | RUN | 0.594333 | 3.465564 | 3.115633 | 0.001950 | 0.001916 | 0.001876 |
| any_completion_handler.test | RUN | 0.599874 | 3.185617 | 2.776378 | 0.001478 | 0.001470 | 0.001333 |
| any_completion_handler_select.test | RUN | 0.613915 | 3.293360 | 2.896602 | 0.001487 | 0.001493 | 0.001434 |
| any_io_executor.test | RUN | 0.603704 | 3.720980 | 3.246237 | 0.001503 | 0.002062 | 0.001945 |
| any_io_executor_select.test | RUN | 0.615451 | 3.650851 | 3.370564 | 0.001584 | 0.002008 | 0.001785 |
| append.test | RUN | 0.517015 | 3.008200 | 2.447413 | 0.001391 | 0.001626 | 0.001301 |
| append_select.test | RUN | 0.526247 | 3.053393 | 2.430942 | 0.001356 | 0.001416 | 0.001240 |
| as_tuple.test | RUN | 0.680609 | 3.651526 | 3.379411 | 0.001446 | 0.001441 | 0.001344 |
| as_tuple_select.test | RUN | 0.689297 | 3.601232 | 3.365310 | 0.001264 | 0.001595 | 0.001356 |
| associated_allocator.test | LINK | 0.132355 | 0.282038 | 0.352542 | — | — | — |
| associated_allocator_select.test | LINK | 0.131528 | 0.289500 | 0.359144 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.137525 | 0.313481 | 0.387814 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.144246 | 0.313560 | 0.407424 | — | — | — |
| associated_executor.test | LINK | 0.210353 | 0.551351 | 0.644359 | — | — | — |
| associated_executor_select.test | LINK | 0.208213 | 0.554058 | 0.643100 | — | — | — |
| associated_immediate_executor.test | LINK | 0.188352 | 0.516710 | 0.601298 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.192691 | 0.518614 | 0.568646 | — | — | — |
| associator.test | LINK | 0.102498 | 0.244831 | 0.302176 | — | — | — |
| associator_select.test | LINK | 0.101158 | 0.245301 | 0.287586 | — | — | — |
| awaitable.test | LINK | 0.103060 | 0.246081 | 0.289457 | — | — | — |
| awaitable_select.test | LINK | 0.105361 | 0.244788 | 0.288195 | — | — | — |
| basic_datagram_socket.test | LINK | 0.329492 | 0.771358 | 1.105169 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.333691 | 0.798419 | 1.135046 | — | — | — |
| basic_deadline_timer.test | LINK | 0.386934 | 0.927423 | 1.259434 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.402115 | 0.946208 | 1.292382 | — | — | — |
| basic_file.test | LINK | 0.106039 | 0.247035 | 0.286372 | — | — | — |
| basic_file_select.test | LINK | 0.104782 | 0.246820 | 0.289772 | — | — | — |
| basic_random_access_file.test | LINK | 0.103229 | 0.245070 | 0.298219 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.099768 | 0.244624 | 0.293600 | — | — | — |
| basic_raw_socket.test | LINK | 0.329221 | 0.785719 | 1.109836 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.335673 | 0.802952 | 1.134509 | — | — | — |
| basic_readable_pipe.test | LINK | 0.312902 | 0.744302 | 0.958476 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.332164 | 0.785085 | 1.154743 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.330958 | 0.786263 | 1.118381 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.334379 | 0.795667 | 1.148849 | — | — | — |
| basic_signal_set.test | LINK | 0.299839 | 0.723616 | 0.871970 | — | — | — |
| basic_signal_set_select.test | LINK | 0.324721 | 0.770920 | 1.083639 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.330518 | 0.782735 | 1.119904 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.334698 | 0.801082 | 1.155287 | — | — | — |
| basic_stream_file.test | LINK | 0.104831 | 0.248492 | 0.299017 | — | — | — |
| basic_stream_file_select.test | LINK | 0.103082 | 0.251360 | 0.296437 | — | — | — |
| basic_stream_socket.test | LINK | 0.333735 | 0.778690 | 1.118929 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.340854 | 0.806187 | 1.140547 | — | — | — |
| basic_streambuf.test | LINK | 0.158276 | 0.360147 | 0.434038 | — | — | — |
| basic_streambuf_select.test | LINK | 0.158096 | 0.358320 | 0.434497 | — | — | — |
| basic_waitable_timer.test | LINK | 0.310360 | 0.734378 | 1.047221 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.319065 | 0.753308 | 1.071684 | — | — | — |
| basic_writable_pipe.test | LINK | 0.317082 | 0.743383 | 0.970475 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.334617 | 0.796442 | 1.182257 | — | — | — |
| bind_allocator.test | RUN | 0.554849 | 3.015097 | 2.645284 | 0.001898 | 0.001778 | 0.001790 |
| bind_allocator_select.test | RUN | 0.567359 | 3.083475 | 2.632615 | 0.001512 | 0.001325 | 0.001202 |
| bind_cancellation_slot.test | RUN | 0.567829 | 3.071039 | 2.716899 | 0.000999 | 0.001083 | 0.000980 |
| bind_cancellation_slot_select.test | RUN | 0.565573 | 3.087496 | 2.630192 | 0.000976 | 0.000980 | 0.001028 |
| bind_executor.test | RUN | 0.382202 | 2.082907 | 1.720856 | 0.001736 | 0.001614 | 0.001722 |
| bind_executor_select.test | RUN | 0.390161 | 2.103819 | 1.691789 | 0.001403 | 0.001547 | 0.001487 |
| bind_immediate_executor.test | RUN | 0.287009 | 1.699684 | 1.084031 | 0.000966 | 0.001018 | 0.000979 |
| bind_immediate_executor_select.test | RUN | 0.296126 | 1.648864 | 1.185219 | 0.000911 | 0.000948 | 0.000974 |
| buffer.test | RUN | 0.185610 | 0.691609 | 0.636300 | 0.000953 | 0.001002 | 0.000932 |
| buffer_select.test | RUN | 0.186358 | 0.695650 | 0.632882 | 0.000879 | 0.000949 | 0.000953 |
| buffer_registration.test | LINK | 0.128919 | 0.347601 | 0.371358 | — | — | — |
| buffer_registration_select.test | LINK | 0.129238 | 0.343679 | 0.370836 | — | — | — |
| buffered_read_stream.test | RUN | 0.657219 | 4.524247 | 3.835998 | 0.001235 | 0.001718 | 0.001897 |
| buffered_read_stream_select.test | RUN | 0.666319 | 4.685265 | 3.767710 | 0.001160 | 0.001800 | 0.001641 |
| buffered_stream.test | RUN | 0.916878 | 7.323779 | 6.650568 | 0.001722 | 0.001770 | 0.001666 |
| buffered_stream_select.test | RUN | 0.972730 | 7.395984 | 6.493841 | 0.001672 | 0.001714 | 0.001792 |
| buffered_write_stream.test | RUN | 1.160389 | 6.320936 | 5.772210 | 0.001698 | 0.001782 | 0.001668 |
| buffered_write_stream_select.test | RUN | 1.167617 | 6.440931 | 5.559197 | 0.001668 | 0.001797 | 0.001592 |
| buffers_iterator.test | RUN | 0.266562 | 0.555481 | 0.898374 | 0.001312 | 0.001375 | 0.001200 |
| buffers_iterator_select.test | RUN | 0.267841 | 0.550631 | 0.891891 | 0.001122 | 0.001346 | 0.001242 |
| cancel_after.test | RUN | 0.904503 | 4.910092 | 4.199840 | 0.003358 | 0.003486 | 0.003709 |
| cancel_after_select.test | RUN | 0.910741 | 4.884287 | 4.202158 | 0.003249 | 0.003384 | 0.003906 |
| cancel_at.test | RUN | 0.790676 | 4.470747 | 4.124540 | 0.003038 | 0.002970 | 0.003542 |
| cancel_at_select.test | RUN | 0.769279 | 4.351502 | 4.057931 | 0.002675 | 0.002868 | 0.003375 |
| cancellation_signal.test | LINK | 0.094797 | 0.204413 | 0.240478 | — | — | — |
| cancellation_signal_select.test | LINK | 0.094861 | 0.203261 | 0.246004 | — | — | — |
| cancellation_state.test | LINK | 0.094718 | 0.200066 | 0.382273 | — | — | — |
| cancellation_state_select.test | LINK | 0.092925 | 0.202785 | 0.377662 | — | — | — |
| cancellation_type.test | LINK | 0.105672 | 0.160159 | 0.300313 | — | — | — |
| cancellation_type_select.test | LINK | 0.097848 | 0.159416 | 0.304467 | — | — | — |
| co_composed.test | RUN | 0.103827 | 0.166926 | 0.299428 | 0.001180 | 0.001236 | 0.001137 |
| co_composed_select.test | RUN | 0.104311 | 0.189408 | 0.298940 | 0.001196 | 0.001344 | 0.001111 |
| co_spawn.test | LINK | 0.107014 | 0.217463 | 0.294442 | — | — | — |
| co_spawn_select.test | LINK | 0.103152 | 0.242317 | 0.297877 | — | — | — |
| completion_condition.test | LINK | 0.133414 | 0.364870 | 0.406703 | — | — | — |
| completion_condition_select.test | LINK | 0.132003 | 0.363652 | 0.397710 | — | — | — |
| compose.test | RUN | 0.701199 | 3.818679 | 3.408887 | 0.001812 | 0.002128 | 0.001733 |
| compose_select.test | RUN | 0.705289 | 3.728624 | 3.400798 | 0.001596 | 0.001838 | 0.001803 |
| composed.test | RUN | 0.694308 | 3.740606 | 3.287640 | 0.001454 | 0.001630 | 0.001594 |
| composed_select.test | RUN | 0.699908 | 3.672128 | 3.277866 | 0.001288 | 0.001757 | 0.001370 |
| config.test | RUN | 0.370048 | 2.440294 | 1.425128 | 0.001389 | 0.001444 | 0.001359 |
| config_select.test | RUN | 0.393211 | 2.542399 | 1.587371 | 0.001312 | 0.001454 | 0.001355 |
| connect.test | LINK | 1.274027 | 8.081781 | 7.146657 | — | — | — |
| connect_select.test | LINK | 1.263563 | 8.058610 | 7.154764 | — | — | — |
| connect_pipe.test | RUN | 0.589024 | 3.047496 | 2.623658 | 0.001320 | 0.001522 | 0.001479 |
| connect_pipe_select.test | RUN | 0.611319 | 3.171850 | 2.804855 | 0.001485 | 0.001563 | 0.001458 |
| consign.test | RUN | 0.495854 | 2.981309 | 2.419155 | 0.001354 | 0.001242 | 0.001516 |
| consign_select.test | RUN | 0.510392 | 3.026943 | 2.399921 | 0.001173 | 0.001420 | 0.001588 |
| coroutine.test | LINK | 0.105862 | 0.285708 | 0.341354 | — | — | — |
| coroutine_select.test | LINK | 0.107296 | 0.284194 | 0.326417 | — | — | — |
| deadline_timer.test | RUN | 0.761283 | 3.931006 | 3.487026 | 0.002765 | 0.003453 | 0.003254 |
| deadline_timer_select.test | RUN | 0.765652 | 3.869500 | 3.471573 | 0.002506 | 0.002947 | 0.002657 |
| deferred.test | RUN | 0.115750 | 0.259987 | 0.316402 | 0.001207 | 0.001518 | 0.001285 |
| deferred_select.test | RUN | 0.118463 | 0.265526 | 0.312471 | 0.001154 | 0.001274 | 0.001382 |
| detached.test | LINK | 0.134425 | 0.294255 | 0.352340 | — | — | — |
| detached_select.test | LINK | 0.133323 | 0.291612 | 0.354722 | — | — | — |
| disposition.test | RUN | 0.162909 | 0.710084 | 0.663172 | 0.000899 | 0.001300 | 0.001492 |
| disposition_select.test | RUN | 0.147785 | 0.707420 | 0.671068 | 0.000918 | 0.001317 | 0.001517 |
| error.test | RUN | 0.116762 | 0.682033 | 0.591075 | 0.000928 | 0.001285 | 0.001255 |
| error_select.test | RUN | 0.114771 | 0.677839 | 0.587758 | 0.000902 | 0.001462 | 0.001289 |
| file_base.test | LINK | 0.142454 | 0.566697 | 0.646507 | — | — | — |
| file_base_select.test | LINK | 0.142474 | 0.568105 | 0.637153 | — | — | — |
| fwd_first.test | LINK | 0.331626 | 0.963762 | 1.211380 | — | — | — |
| fwd_last.test | LINK | 0.329545 | 0.841319 | 1.189699 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.121607 | 0.326333 | 0.419101 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.116909 | 0.327747 | 0.418573 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.562646 | 3.078093 | 2.478535 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.553405 | 3.142978 | 2.468872 | — | — | — |
| generic_raw_protocol.test | LINK | 0.564443 | 3.065409 | 2.502135 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.555778 | 3.136898 | 2.481834 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.487988 | 2.590006 | 2.114810 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.478771 | 2.608460 | 2.120107 | — | — | — |
| generic_stream_protocol.test | LINK | 0.520565 | 2.785054 | 2.259084 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.512605 | 2.842313 | 2.254488 | — | — | — |
| high_resolution_timer.test | LINK | 0.210042 | 0.499078 | 0.659685 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.212660 | 0.509378 | 0.677599 | — | — | — |
| immediate.test | LINK | 0.140465 | 0.377991 | 0.404851 | — | — | — |
| immediate_select.test | LINK | 0.141911 | 0.379199 | 0.402325 | — | — | — |
| inline_executor.test | RUN | 0.178205 | 0.591470 | 0.611966 | 0.000967 | 0.001027 | 0.000970 |
| inline_executor_select.test | RUN | 0.179961 | 0.594041 | 0.614439 | 0.000852 | 0.001052 | 0.000979 |
| inline_or_executor.test | RUN | 0.309892 | 1.795717 | 1.224900 | 0.000953 | 0.001079 | 0.000951 |
| inline_or_executor_select.test | RUN | 0.317660 | 1.843439 | 1.331990 | 0.000915 | 0.001024 | 0.001001 |
| io_context.test | RUN | 0.460494 | 2.763520 | 2.150844 | 0.002015 | 0.001979 | 0.002070 |
| io_context_select.test | RUN | 0.465704 | 2.709394 | 2.147079 | 0.001528 | 0.001841 | 0.001955 |
| io_context_strand.test | RUN | 0.421229 | 2.295315 | 1.881812 | 0.001764 | 0.001728 | 0.001926 |
| io_context_strand_select.test | RUN | 0.424130 | 2.253604 | 1.857537 | 0.001560 | 0.001703 | 0.001798 |
| ip_address.test | LINK | 0.149617 | 0.524095 | 0.521246 | — | — | — |
| ip_address_select.test | LINK | 0.147775 | 0.523436 | 0.519110 | — | — | — |
| ip_address_v4.test | LINK | 0.153322 | 0.547404 | 0.761878 | — | — | — |
| ip_address_v4_select.test | LINK | 0.152960 | 0.544540 | 0.728189 | — | — | — |
| ip_address_v6.test | LINK | 0.190923 | 0.715267 | 1.136496 | — | — | — |
| ip_address_v6_select.test | LINK | 0.190106 | 0.714912 | 1.130240 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.128219 | 0.343564 | 0.719235 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.128108 | 0.339882 | 0.716799 | — | — | — |
| ip_basic_resolver.test | LINK | 0.212031 | 0.490818 | 1.070811 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.217233 | 0.506507 | 1.104523 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.071967 | 0.161451 | 0.298872 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.070877 | 0.161348 | 0.298751 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.128018 | 0.489992 | 0.692022 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.128091 | 0.339080 | 0.682596 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.121005 | 0.481865 | 0.672756 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.121198 | 0.483141 | 0.680816 | — | — | — |
| ip_host_name.test | RUN | 0.133468 | 0.655355 | 0.756949 | 0.000877 | 0.001345 | 0.001122 |
| ip_host_name_select.test | RUN | 0.133231 | 0.654498 | 0.761801 | 0.000986 | 0.001339 | 0.001239 |
| ip_icmp.test | RUN | 0.707790 | 6.424976 | 5.150192 | 0.000940 | 0.001478 | 0.001281 |
| ip_icmp_select.test | RUN | 0.696829 | 6.550284 | 4.997621 | 0.001001 | 0.001488 | 0.001226 |
| ip_multicast.test | RUN | 0.401525 | 3.138099 | 2.825139 | 0.001040 | 0.001600 | 0.001269 |
| ip_multicast_select.test | RUN | 0.412487 | 3.119703 | 2.797848 | 0.000994 | 0.001460 | 0.001473 |
| ip_resolver_query_base.test | LINK | 0.081974 | 0.265416 | 0.313496 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.080943 | 0.261705 | 0.322401 | — | — | — |
| ip_tcp.test | RUN | 1.063363 | 9.509112 | 7.985781 | 0.001311 | 0.001664 | 0.001833 |
| ip_tcp_select.test | RUN | 1.051402 | 9.880964 | 7.701518 | 0.001387 | 0.001964 | 0.001846 |
| ip_udp.test | RUN | 0.758284 | 6.800425 | 5.433534 | 0.001075 | 0.001613 | 0.001409 |
| ip_udp_select.test | RUN | 0.745918 | 6.868542 | 5.289766 | 0.001040 | 0.001469 | 0.001512 |
| ip_unicast.test | RUN | 0.356082 | 2.899199 | 2.496272 | 0.001008 | 0.001545 | 0.001454 |
| ip_unicast_select.test | RUN | 0.358335 | 2.925809 | 2.462684 | 0.000933 | 0.001276 | 0.001265 |
| ip_v6_only.test | RUN | 0.378253 | 2.944977 | 2.589696 | 0.001029 | 0.001463 | 0.001405 |
| ip_v6_only_select.test | RUN | 0.382830 | 3.088501 | 2.583572 | 0.000981 | 0.001373 | 0.001435 |
| is_read_buffered.test | RUN | 0.247761 | 0.879993 | 1.341438 | 0.000934 | 0.001428 | 0.001358 |
| is_read_buffered_select.test | RUN | 0.249650 | 0.900583 | 1.360172 | 0.000899 | 0.001210 | 0.001185 |
| is_write_buffered.test | RUN | 0.248807 | 0.874822 | 1.291167 | 0.000903 | 0.001319 | 0.001464 |
| is_write_buffered_select.test | RUN | 0.252708 | 0.914539 | 1.327716 | 0.000897 | 0.001276 | 0.001255 |
| local_basic_endpoint.test | LINK | 0.121658 | 0.485042 | 0.672161 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.121043 | 0.490918 | 0.665788 | — | — | — |
| local_connect_pair.test | LINK | 0.342909 | 2.917762 | 2.368196 | — | — | — |
| local_connect_pair_select.test | LINK | 0.342265 | 2.940819 | 2.314042 | — | — | — |
| local_datagram_protocol.test | LINK | 0.470415 | 3.793479 | 3.341287 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.476532 | 3.854879 | 3.294454 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.480853 | 3.753612 | 3.342647 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.475857 | 3.851546 | 3.304341 | — | — | — |
| local_stream_protocol.test | LINK | 0.449586 | 3.603493 | 3.177423 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.454547 | 3.595918 | 3.143196 | — | — | — |
| placeholders.test | LINK | 0.078039 | 0.259441 | 0.328878 | — | — | — |
| placeholders_select.test | LINK | 0.076535 | 0.261708 | 0.322011 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.217562 | 0.747362 | 0.982623 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.224518 | 0.782342 | 1.169653 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.214961 | 0.749080 | 0.972457 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.222587 | 0.799058 | 1.195367 | — | — | — |
| posix_descriptor_base.test | LINK | 0.083545 | 0.275815 | 0.325943 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.084472 | 0.269470 | 0.317086 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.455526 | 3.676923 | 3.117907 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.463001 | 3.753757 | 3.173011 | — | — | — |
| prepend.test | RUN | 0.450227 | 2.955121 | 2.445314 | 0.001245 | 0.001582 | 0.001463 |
| prepend_select.test | RUN | 0.470651 | 3.026543 | 2.427212 | 0.001261 | 0.001375 | 0.001717 |
| random_access_file.test | LINK | 0.295351 | 0.678116 | 0.803008 | — | — | — |
| random_access_file_select.test | LINK | 0.308885 | 0.718907 | 1.004532 | — | — | — |
| read.test | RUN | 2.792882 | 18.548421 | 14.327121 | 0.001923 | 0.001752 | 0.001956 |
| read_select.test | RUN | 2.799016 | 18.521053 | 14.556530 | 0.001691 | 0.001942 | 0.002240 |
| read_at.test | RUN | 2.763162 | 24.555950 | 19.232642 | 0.002205 | 0.002156 | 0.002144 |
| read_at_select.test | RUN | 2.760742 | 24.440284 | 19.358150 | 0.002038 | 0.002482 | 0.002213 |
| read_until.test | RUN | 1.155581 | 7.231537 | 5.482751 | 0.001776 | 0.001482 | 0.001544 |
| read_until_select.test | RUN | 1.171271 | 7.295376 | 5.641106 | 0.001592 | 0.001491 | 0.001443 |
| readable_pipe.test | LINK | 0.546681 | 2.941994 | 2.465798 | — | — | — |
| readable_pipe_select.test | LINK | 0.561344 | 3.074797 | 2.596260 | — | — | — |
| recycling_allocator.test | RUN | 0.156161 | 0.409199 | 0.482393 | 0.001231 | 0.001382 | 0.001257 |
| recycling_allocator_select.test | RUN | 0.154457 | 0.412614 | 0.473502 | 0.001034 | 0.001394 | 0.001364 |
| redirect_disposition.test | LINK | 0.728307 | 4.148789 | 3.780960 | — | — | — |
| redirect_disposition_select.test | LINK | 0.733370 | 4.172564 | 3.745358 | — | — | — |
| redirect_error.test | LINK | 0.652023 | 3.450045 | 3.274403 | — | — | — |
| redirect_error_select.test | LINK | 0.666570 | 3.413808 | 3.253457 | — | — | — |
| registered_buffer.test | LINK | 0.153451 | 0.331898 | 0.433920 | — | — | — |
| registered_buffer_select.test | LINK | 0.152986 | 0.338374 | 0.441418 | — | — | — |
| signal_set.test | RUN | 0.528345 | 2.902235 | 2.316639 | 0.001417 | 0.001360 | 0.001283 |
| signal_set_select.test | RUN | 0.547509 | 3.013398 | 2.509566 | 0.001363 | 0.001406 | 0.001314 |
| signal_set_base.test | LINK | 0.121387 | 0.267883 | 0.315674 | — | — | — |
| signal_set_base_select.test | LINK | 0.120763 | 0.266095 | 0.311532 | — | — | — |
| socket_base.test | RUN | 0.713842 | 4.280999 | 3.508196 | 0.001411 | 0.001472 | 0.001643 |
| socket_base_select.test | RUN | 0.717247 | 4.158249 | 3.491444 | 0.001384 | 0.001587 | 0.001418 |
| spawn.test | RUN | 1.171547 | 7.143619 | 6.136472 | 0.001548 | 0.001630 | 0.001781 |
| spawn_select.test | RUN | 1.177600 | 7.131750 | 6.060716 | 0.001543 | 0.001662 | 0.001592 |
| static_thread_pool.test | RUN | 0.286008 | 0.660390 | 0.777252 | 0.001213 | 0.001284 | 0.001405 |
| static_thread_pool_select.test | RUN | 0.298177 | 0.684733 | 0.980732 | 0.001129 | 0.001293 | 0.001296 |
| steady_timer.test | LINK | 0.316301 | 0.722441 | 1.112444 | — | — | — |
| steady_timer_select.test | LINK | 0.327382 | 0.737394 | 1.133128 | — | — | — |
| strand.test | RUN | 0.715569 | 4.009233 | 3.615711 | 0.001870 | 0.002122 | 0.002241 |
| strand_select.test | RUN | 0.724865 | 3.965791 | 3.469024 | 0.002033 | 0.001744 | 0.002088 |
| stream_file.test | LINK | 0.299199 | 0.664831 | 0.792068 | — | — | — |
| stream_file_select.test | LINK | 0.310018 | 0.603836 | 1.006573 | — | — | — |
| streambuf.test | RUN | 0.185852 | 0.373955 | 0.560690 | 0.000915 | 0.001007 | 0.001401 |
| streambuf_select.test | RUN | 0.182476 | 0.374698 | 0.525682 | 0.001040 | 0.000990 | 0.000950 |
| system_timer.test | LINK | 0.459656 | 2.559591 | 2.242839 | — | — | — |
| system_timer_select.test | LINK | 0.460008 | 2.522367 | 2.090153 | — | — | — |
| system_context.test | LINK | 0.192125 | 0.429343 | 0.486307 | — | — | — |
| system_context_select.test | LINK | 0.198016 | 0.463290 | 0.613090 | — | — | — |
| system_executor.test | LINK | 0.266043 | 1.440939 | 0.984085 | — | — | — |
| system_executor_select.test | LINK | 0.269935 | 1.408291 | 1.099572 | — | — | — |
| this_coro.test | LINK | 0.070862 | 0.160095 | 0.189466 | — | — | — |
| this_coro_select.test | LINK | 0.070548 | 0.161649 | 0.192594 | — | — | — |
| thread_pool.test | RUN | 0.315485 | 1.852198 | 1.280960 | 0.001627 | 0.001750 | 0.001746 |
| thread_pool_select.test | RUN | 0.325041 | 1.889091 | 1.395561 | 0.001513 | 0.001717 | 0.001856 |
| time_traits.test | LINK | 0.160566 | 0.379018 | 0.389880 | — | — | — |
| time_traits_select.test | LINK | 0.159086 | 0.500985 | 0.393116 | — | — | — |
| ts_buffer.test | LINK | 0.156070 | 0.554364 | 0.412882 | — | — | — |
| ts_buffer_select.test | LINK | 0.153251 | 0.564567 | 0.418228 | — | — | — |
| ts_executor.test | LINK | 0.224061 | 0.789993 | 0.651762 | — | — | — |
| ts_executor_select.test | LINK | 0.232718 | 0.842300 | 0.949273 | — | — | — |
| ts_internet.test | LINK | 0.244576 | 0.861307 | 1.251694 | — | — | — |
| ts_internet_select.test | LINK | 0.247474 | 0.883655 | 1.065029 | — | — | — |
| ts_io_context.test | LINK | 0.196240 | 0.656383 | 0.782570 | — | — | — |
| ts_io_context_select.test | LINK | 0.204781 | 0.691414 | 0.985602 | — | — | — |
| ts_net.test | LINK | 0.292046 | 1.027057 | 1.579107 | — | — | — |
| ts_net_select.test | LINK | 0.299355 | 1.068519 | 1.613780 | — | — | — |
| ts_netfwd.test | LINK | 0.292154 | 1.042666 | 1.581786 | — | — | — |
| ts_netfwd_select.test | LINK | 0.294937 | 1.060836 | 1.619537 | — | — | — |
| ts_socket.test | LINK | 0.239776 | 0.814364 | 1.198320 | — | — | — |
| ts_socket_select.test | LINK | 0.244212 | 0.836653 | 1.232202 | — | — | — |
| ts_timer.test | LINK | 0.214938 | 0.732521 | 1.047231 | — | — | — |
| ts_timer_select.test | LINK | 0.217315 | 0.745823 | 1.089166 | — | — | — |
| use_awaitable.test | LINK | 0.071829 | 0.250458 | 0.287355 | — | — | — |
| use_awaitable_select.test | LINK | 0.071378 | 0.241613 | 0.291738 | — | — | — |
| wait_traits.test | LINK | 0.071686 | 0.241272 | 0.297417 | — | — | — |
| wait_traits_select.test | LINK | 0.071356 | 0.242230 | 0.288504 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.071321 | 0.245288 | 0.299717 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.070578 | 0.241537 | 0.298419 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.072091 | 0.243899 | 0.299628 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.071132 | 0.243856 | 0.293568 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.071533 | 0.242799 | 0.298032 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.071631 | 0.240383 | 0.297100 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.071252 | 0.244568 | 0.294295 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.071444 | 0.231458 | 0.294644 | — | — | — |
| windows_object_handle.test | LINK | 0.195910 | 0.658140 | 0.796530 | — | — | — |
| windows_object_handle_select.test | LINK | 0.204832 | 0.696425 | 0.999608 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.203721 | 0.695609 | 0.870734 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.212229 | 0.750621 | 1.088463 | — | — | — |
| windows_random_access_handle.test | LINK | 0.199843 | 0.666616 | 0.797036 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.205075 | 0.708800 | 0.998366 | — | — | — |
| windows_stream_handle.test | LINK | 0.198628 | 0.662856 | 0.797482 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.205039 | 0.719208 | 1.006506 | — | — | — |
| writable_pipe.test | LINK | 0.370324 | 2.961985 | 2.546903 | — | — | — |
| writable_pipe_select.test | LINK | 0.384120 | 3.093293 | 2.679886 | — | — | — |
| write.test | RUN | 2.670973 | 15.453733 | 14.103322 | 0.001806 | 0.001732 | 0.002010 |
| write_select.test | RUN | 2.674118 | 15.457841 | 14.371207 | 0.001833 | 0.001851 | 0.002044 |
| write_at.test | RUN | 2.674256 | 20.444594 | 17.996369 | 0.001934 | 0.001932 | 0.002249 |
| write_at_select.test | RUN | 2.704007 | 20.694089 | 18.116363 | 0.002054 | 0.002120 | 0.001909 |
| any_executor.test | RUN | 0.839002 | 6.821056 | 5.895053 | 0.001720 | 0.001734 | 0.001910 |
| blocking.test | RUN | 1.529078 | 8.929922 | 11.762635 | 0.003266 | 0.003366 | 0.003498 |
| blocking_adaptation.test | RUN | 0.757613 | 3.818439 | 5.211709 | 0.002194 | 0.002304 | 0.002272 |
| context_as.test | RUN | 0.440737 | 2.690234 | 1.769788 | 0.001450 | 0.001460 | 0.001371 |
| executor.test | RUN | 0.111727 | 0.248659 | 0.312285 | 0.001118 | 0.001502 | 0.001250 |
| inline_exception_handling.test | RUN | 1.517871 | 8.433441 | 11.486916 | 0.002805 | 0.002348 | 0.002470 |
| invocable_archetype.test | RUN | 0.105255 | 0.245055 | 0.297671 | 0.001220 | 0.001278 | 0.001202 |
| mapping.test | RUN | 1.546626 | 8.115180 | 11.498145 | 0.002400 | 0.002336 | 0.002519 |
| outstanding_work.test | RUN | 0.690512 | 3.545223 | 5.035986 | 0.001980 | 0.002172 | 0.002140 |
| prefer_only.test | RUN | 0.242278 | 1.412450 | 1.124717 | 0.001418 | 0.001225 | 0.001349 |
| relationship.test | RUN | 0.463502 | 3.479771 | 4.646280 | 0.001411 | 0.002126 | 0.002222 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.992×, 1.008× | 1.022× |
| clang | 0.990× | 0.994×, 0.986× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001222s | 0.001199s | 0.001205s | byte equality observed |
| any_completion_executor_select.test | 6 | 0.001148s | 0.001201s | 0.001213s | byte equality observed |
| any_completion_handler.test | 10 | 0.000976s | 0.001009s | 0.000953s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.000983s | 0.000998s | 0.000948s | byte equality observed |
| any_io_executor.test | 9 | 0.001150s | 0.001192s | 0.001169s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001124s | 0.001176s | 0.001165s | byte equality observed |
| append.test | 10 | 0.000949s | 0.000953s | 0.000955s | byte equality observed |
| append_select.test | 10 | 0.000919s | 0.000938s | 0.000928s | byte equality observed |
| as_tuple.test | 10 | 0.001003s | 0.001008s | 0.000986s | byte equality observed |
| as_tuple_select.test | 10 | 0.000940s | 0.000943s | 0.000968s | byte equality observed |
| bind_allocator.test | 1 | 0.001437s | 0.001470s | 0.001440s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001115s | 0.001127s | 0.001218s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000879s | 0.000889s | 0.000883s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000794s | 0.000803s | 0.000774s | byte equality observed |
| bind_executor.test | 1 | 0.001471s | 0.001468s | 0.001397s | byte equality observed |
| bind_executor_select.test | 1 | 0.001698s | 0.001633s | 0.001670s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000891s | 0.000898s | 0.000895s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000858s | 0.000843s | 0.000852s | byte equality observed |
| buffer.test | 10 | 0.000795s | 0.000792s | 0.000802s | byte equality observed |
| buffer_select.test | 10 | 0.000806s | 0.000819s | 0.000793s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001017s | 0.000999s | 0.000980s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001015s | 0.000984s | 0.000990s | byte equality observed |
| buffered_stream.test | 10 | 0.001002s | 0.000989s | 0.001003s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000966s | 0.000983s | 0.000960s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000999s | 0.000980s | 0.000978s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000976s | 0.000995s | 0.000948s | byte equality observed |
| buffers_iterator.test | 10 | 0.000821s | 0.000780s | 0.000798s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000787s | 0.000749s | 0.000789s | byte equality observed |
| cancel_after.test | 1 | 0.003118s | 0.002916s | 0.003083s | byte equality observed |
| cancel_after_select.test | 1 | 0.002596s | 0.002515s | 0.002601s | byte equality observed |
| cancel_at.test | 1 | 0.003318s | 0.003135s | 0.003252s | byte equality observed |
| cancel_at_select.test | 1 | 0.003186s | 0.002984s | 0.003079s | byte equality observed |
| co_composed.test | 10 | 0.000847s | 0.000830s | 0.000859s | byte equality observed |
| co_composed_select.test | 10 | 0.000777s | 0.000754s | 0.000818s | byte equality observed |
| compose.test | 1 | 0.001439s | 0.001433s | 0.001433s | byte equality observed |
| compose_select.test | 1 | 0.001220s | 0.001184s | 0.001218s | byte equality observed |
| composed.test | 1 | 0.001703s | 0.001640s | 0.001680s | byte equality observed |
| composed_select.test | 1 | 0.001349s | 0.001365s | 0.001401s | byte equality observed |
| config.test | 10 | 0.000899s | 0.000890s | 0.000918s | byte equality observed |
| config_select.test | 10 | 0.000881s | 0.000864s | 0.000865s | byte equality observed |
| connect_pipe.test | 10 | 0.000868s | 0.000857s | 0.000879s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000857s | 0.000874s | 0.000881s | byte equality observed |
| consign.test | 10 | 0.000858s | 0.000826s | 0.000865s | byte equality observed |
| consign_select.test | 10 | 0.000836s | 0.000800s | 0.000850s | byte equality observed |
| deadline_timer.test | 1 | 0.002230s | 0.002233s | 0.002191s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001875s | 0.001897s | 0.001944s | byte equality observed |
| deferred.test | 10 | 0.000805s | 0.000820s | 0.000807s | byte equality observed |
| deferred_select.test | 10 | 0.000724s | 0.000730s | 0.000728s | byte equality observed |
| disposition.test | 10 | 0.000764s | 0.000754s | 0.000751s | byte equality observed |
| disposition_select.test | 10 | 0.000772s | 0.000776s | 0.000761s | byte equality observed |
| error.test | 10 | 0.000750s | 0.000747s | 0.000743s | byte equality observed |
| error_select.test | 10 | 0.000743s | 0.000731s | 0.000749s | byte equality observed |
| inline_executor.test | 10 | 0.000752s | 0.000752s | 0.000760s | byte equality observed |
| inline_executor_select.test | 10 | 0.000754s | 0.000747s | 0.000757s | byte equality observed |
| inline_or_executor.test | 10 | 0.000755s | 0.000761s | 0.000755s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000769s | 0.000762s | 0.000767s | byte equality observed |
| io_context.test | 1 | 0.001791s | 0.001756s | 0.001738s | byte equality observed |
| io_context_select.test | 1 | 0.002078s | 0.002063s | 0.002105s | byte equality observed |
| io_context_strand.test | 1 | 0.002051s | 0.001993s | 0.002064s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001746s | 0.001726s | 0.001779s | byte equality observed |
| ip_host_name.test | 10 | 0.000833s | 0.000827s | 0.000830s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000748s | 0.000726s | 0.000728s | byte equality observed |
| ip_icmp.test | 10 | 0.000765s | 0.000784s | 0.000745s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000769s | 0.000754s | 0.000734s | byte equality observed |
| ip_multicast.test | 10 | 0.000829s | 0.000829s | 0.000823s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000818s | 0.000814s | 0.000800s | byte equality observed |
| ip_tcp.test | 10 | 0.001032s | 0.001027s | 0.001019s | byte equality observed |
| ip_tcp_select.test | 10 | 0.000981s | 0.001004s | 0.000982s | byte equality observed |
| ip_udp.test | 10 | 0.000840s | 0.000842s | 0.000830s | byte equality observed |
| ip_udp_select.test | 10 | 0.000833s | 0.000829s | 0.000819s | byte equality observed |
| ip_unicast.test | 10 | 0.000795s | 0.000793s | 0.000789s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000783s | 0.000800s | 0.000784s | byte equality observed |
| ip_v6_only.test | 10 | 0.000793s | 0.000798s | 0.000793s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000789s | 0.000788s | 0.000786s | byte equality observed |
| is_read_buffered.test | 10 | 0.000745s | 0.000718s | 0.000730s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000740s | 0.000719s | 0.000730s | byte equality observed |
| is_write_buffered.test | 10 | 0.000734s | 0.000724s | 0.000735s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000737s | 0.000741s | 0.000729s | byte equality observed |
| prepend.test | 10 | 0.000788s | 0.000806s | 0.000770s | byte equality observed |
| prepend_select.test | 10 | 0.000777s | 0.000775s | 0.000769s | byte equality observed |
| read.test | 10 | 0.001081s | 0.001109s | 0.001048s | byte equality observed |
| read_at.test | 10 | 0.001306s | 0.001425s | 0.001290s | byte equality observed |
| read_at_select.test | 10 | 0.001333s | 0.001440s | 0.001294s | byte equality observed |
| read_select.test | 10 | 0.001117s | 0.001147s | 0.001043s | byte equality observed |
| read_until.test | 10 | 0.000929s | 0.000932s | 0.000867s | byte equality observed |
| read_until_select.test | 10 | 0.000948s | 0.000930s | 0.000863s | byte equality observed |
| recycling_allocator.test | 10 | 0.000783s | 0.000807s | 0.000714s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000794s | 0.000775s | 0.000727s | byte equality observed |
| signal_set.test | 10 | 0.000824s | 0.000827s | 0.000806s | byte equality observed |
| signal_set_select.test | 10 | 0.000808s | 0.000843s | 0.000794s | byte equality observed |
| socket_base.test | 10 | 0.000876s | 0.000879s | 0.000903s | byte equality observed |
| socket_base_select.test | 10 | 0.000870s | 0.000866s | 0.000870s | byte equality observed |
| spawn.test | 10 | 0.000944s | 0.000976s | 0.000964s | byte equality observed |
| spawn_select.test | 10 | 0.000958s | 0.000947s | 0.000921s | byte equality observed |
| static_thread_pool.test | 10 | 0.000785s | 0.000822s | 0.000776s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000766s | 0.000751s | 0.000785s | byte equality observed |
| strand.test | 1 | 0.001638s | 0.001654s | 0.001742s | byte equality observed |
| strand_select.test | 1 | 0.001390s | 0.001405s | 0.001453s | byte equality observed |
| streambuf.test | 10 | 0.000845s | 0.000873s | 0.000841s | byte equality observed |
| streambuf_select.test | 10 | 0.000821s | 0.000816s | 0.000821s | byte equality observed |
| thread_pool.test | 10 | 0.001500s | 0.001553s | 0.001516s | byte equality observed |
| thread_pool_select.test | 10 | 0.001513s | 0.001527s | 0.001517s | byte equality observed |
| write.test | 10 | 0.001177s | 0.001172s | 0.001167s | byte equality observed |
| write_at.test | 10 | 0.001252s | 0.001281s | 0.001269s | byte equality observed |
| write_at_select.test | 10 | 0.001285s | 0.001282s | 0.001245s | byte equality observed |
| write_select.test | 10 | 0.001146s | 0.001146s | 0.001152s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
