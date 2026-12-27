# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.942998 | 5.058130 | 5.091479 | 0.003030 | 0.002608 | 0.002453 |
| any_completion_executor_select.test | RUN | 0.964933 | 5.064712 | 5.474984 | 0.002784 | 0.002832 | 0.002472 |
| any_completion_handler.test | RUN | 0.970325 | 4.463022 | 4.640882 | 0.002276 | 0.002254 | 0.002004 |
| any_completion_handler_select.test | RUN | 0.996306 | 4.472591 | 4.968370 | 0.002013 | 0.002260 | 0.001932 |
| any_io_executor.test | RUN | 0.963016 | 5.314166 | 5.517021 | 0.002722 | 0.002920 | 0.002678 |
| any_io_executor_select.test | RUN | 0.990436 | 5.369681 | 6.026638 | 0.002639 | 0.002971 | 0.002960 |
| append.test | RUN | 0.835601 | 4.110814 | 4.256040 | 0.001956 | 0.002127 | 0.001976 |
| append_select.test | RUN | 0.826660 | 4.278907 | 4.182309 | 0.001872 | 0.002284 | 0.002044 |
| as_tuple.test | RUN | 1.061327 | 5.012649 | 5.824892 | 0.002363 | 0.002381 | 0.002492 |
| as_tuple_select.test | RUN | 1.075443 | 4.993012 | 5.649761 | 0.001950 | 0.001987 | 0.002141 |
| associated_allocator.test | LINK | 0.236866 | 0.479116 | 0.714233 | — | — | — |
| associated_allocator_select.test | LINK | 0.242273 | 0.480210 | 0.730872 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.248200 | 0.516438 | 0.773703 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.254670 | 0.523827 | 0.762654 | — | — | — |
| associated_executor.test | LINK | 0.370926 | 0.865821 | 1.239945 | — | — | — |
| associated_executor_select.test | LINK | 0.369489 | 0.880180 | 1.177701 | — | — | — |
| associated_immediate_executor.test | LINK | 0.351047 | 0.793720 | 1.070174 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.358350 | 0.797254 | 1.063810 | — | — | — |
| associator.test | LINK | 0.200164 | 0.379182 | 0.588270 | — | — | — |
| associator_select.test | LINK | 0.196297 | 0.384079 | 0.512919 | — | — | — |
| awaitable.test | LINK | 0.192807 | 0.375150 | 0.551185 | — | — | — |
| awaitable_select.test | LINK | 0.202623 | 0.374996 | 0.562713 | — | — | — |
| basic_datagram_socket.test | LINK | 0.570837 | 1.208847 | 2.276519 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.587273 | 1.274846 | 2.311897 | — | — | — |
| basic_deadline_timer.test | LINK | 0.689144 | 1.396112 | 2.571383 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.701779 | 1.445393 | 2.573733 | — | — | — |
| basic_file.test | LINK | 0.188868 | 0.396261 | 0.585184 | — | — | — |
| basic_file_select.test | LINK | 0.190878 | 0.382746 | 0.580661 | — | — | — |
| basic_random_access_file.test | LINK | 0.194814 | 0.377667 | 0.571616 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.188182 | 0.385415 | 0.575321 | — | — | — |
| basic_raw_socket.test | LINK | 0.581551 | 1.222581 | 2.284271 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.587661 | 1.232687 | 2.277295 | — | — | — |
| basic_readable_pipe.test | LINK | 0.573791 | 1.159651 | 1.914720 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.605245 | 1.224016 | 2.384268 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.588481 | 1.214388 | 2.234375 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.594501 | 1.222601 | 2.349239 | — | — | — |
| basic_signal_set.test | LINK | 0.535176 | 1.111528 | 1.726133 | — | — | — |
| basic_signal_set_select.test | LINK | 0.562314 | 1.190526 | 2.229527 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.586664 | 1.211025 | 2.211088 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.598830 | 1.238684 | 2.266669 | — | — | — |
| basic_stream_file.test | LINK | 0.188681 | 0.386822 | 0.592734 | — | — | — |
| basic_stream_file_select.test | LINK | 0.191919 | 0.407977 | 0.598606 | — | — | — |
| basic_stream_socket.test | LINK | 0.554961 | 1.235656 | 2.266249 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.573850 | 1.223854 | 2.257295 | — | — | — |
| basic_streambuf.test | LINK | 0.294482 | 0.583965 | 0.899952 | — | — | — |
| basic_streambuf_select.test | LINK | 0.310116 | 0.577815 | 0.883182 | — | — | — |
| basic_waitable_timer.test | LINK | 0.545146 | 1.131871 | 2.118497 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.567542 | 1.159717 | 2.132870 | — | — | — |
| basic_writable_pipe.test | LINK | 0.571528 | 1.165299 | 1.858181 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.580590 | 1.235907 | 2.414971 | — | — | — |
| bind_allocator.test | RUN | 0.905239 | 4.223534 | 4.731078 | 0.002394 | 0.002352 | 0.001924 |
| bind_allocator_select.test | RUN | 0.908353 | 4.314289 | 4.631436 | 0.002309 | 0.001851 | 0.002107 |
| bind_cancellation_slot.test | RUN | 0.903113 | 4.318129 | 4.678985 | 0.001573 | 0.001538 | 0.001505 |
| bind_cancellation_slot_select.test | RUN | 0.933398 | 4.320623 | 4.421187 | 0.001568 | 0.001528 | 0.001601 |
| bind_executor.test | RUN | 0.561122 | 2.939909 | 2.696707 | 0.002233 | 0.002787 | 0.002455 |
| bind_executor_select.test | RUN | 0.576188 | 2.977447 | 2.758406 | 0.001823 | 0.002726 | 0.002136 |
| bind_immediate_executor.test | RUN | 0.419925 | 2.538426 | 1.977120 | 0.001504 | 0.001545 | 0.001409 |
| bind_immediate_executor_select.test | RUN | 0.437451 | 2.421686 | 2.172083 | 0.001461 | 0.001429 | 0.001380 |
| buffer.test | RUN | 0.277961 | 1.010431 | 1.111936 | 0.001623 | 0.001516 | 0.001450 |
| buffer_select.test | RUN | 0.280638 | 1.009660 | 1.117541 | 0.001470 | 0.001409 | 0.001364 |
| buffer_registration.test | LINK | 0.212870 | 0.513163 | 0.649218 | — | — | — |
| buffer_registration_select.test | LINK | 0.216812 | 0.513986 | 0.632896 | — | — | — |
| buffered_read_stream.test | RUN | 0.942958 | 6.624581 | 7.452760 | 0.002088 | 0.002684 | 0.002518 |
| buffered_read_stream_select.test | RUN | 0.957291 | 6.776500 | 6.974322 | 0.001834 | 0.002515 | 0.002284 |
| buffered_stream.test | RUN | 1.822177 | 9.812337 | 11.042261 | 0.002627 | 0.002517 | 0.002678 |
| buffered_stream_select.test | RUN | 1.895271 | 9.844342 | 10.722534 | 0.002388 | 0.002330 | 0.002596 |
| buffered_write_stream.test | RUN | 1.735150 | 8.759242 | 9.530686 | 0.002429 | 0.002648 | 0.002639 |
| buffered_write_stream_select.test | RUN | 1.743105 | 8.910330 | 9.016264 | 0.002479 | 0.002544 | 0.002623 |
| buffers_iterator.test | RUN | 0.454574 | 0.883250 | 1.675221 | 0.002119 | 0.002078 | 0.001942 |
| buffers_iterator_select.test | RUN | 0.459645 | 0.885873 | 1.620153 | 0.001998 | 0.001838 | 0.001956 |
| cancel_after.test | RUN | 1.321266 | 6.875486 | 7.077398 | 0.003975 | 0.004120 | 0.003996 |
| cancel_after_select.test | RUN | 1.304113 | 6.819218 | 6.942489 | 0.003897 | 0.003598 | 0.003991 |
| cancel_at.test | RUN | 1.224017 | 5.643752 | 6.050606 | 0.003665 | 0.003596 | 0.003506 |
| cancel_at_select.test | RUN | 1.196411 | 5.441445 | 5.833795 | 0.003654 | 0.003536 | 0.003230 |
| cancellation_signal.test | LINK | 0.152002 | 0.305815 | 0.420442 | — | — | — |
| cancellation_signal_select.test | LINK | 0.152371 | 0.307033 | 0.432223 | — | — | — |
| cancellation_state.test | LINK | 0.236789 | 0.306667 | 0.423033 | — | — | — |
| cancellation_state_select.test | LINK | 0.248387 | 0.308223 | 0.431357 | — | — | — |
| cancellation_type.test | LINK | 0.169908 | 0.242669 | 0.339054 | — | — | — |
| cancellation_type_select.test | LINK | 0.190154 | 0.243058 | 0.348060 | — | — | — |
| co_composed.test | RUN | 0.193779 | 0.243874 | 0.426831 | 0.001680 | 0.001513 | 0.001964 |
| co_composed_select.test | RUN | 0.183518 | 0.243769 | 0.440649 | 0.001828 | 0.001476 | 0.001897 |
| co_spawn.test | LINK | 0.195815 | 0.242614 | 0.576293 | — | — | — |
| co_spawn_select.test | LINK | 0.190219 | 0.240721 | 0.546028 | — | — | — |
| completion_condition.test | LINK | 0.246138 | 0.416111 | 0.800935 | — | — | — |
| completion_condition_select.test | LINK | 0.244204 | 0.443204 | 0.767158 | — | — | — |
| compose.test | RUN | 1.104596 | 5.385798 | 5.806515 | 0.002652 | 0.002432 | 0.002505 |
| compose_select.test | RUN | 1.107545 | 5.240525 | 5.860895 | 0.002509 | 0.002000 | 0.002400 |
| composed.test | RUN | 1.045144 | 5.282054 | 5.722087 | 0.002231 | 0.001962 | 0.001948 |
| composed_select.test | RUN | 1.013686 | 5.250804 | 5.524795 | 0.002048 | 0.002050 | 0.001809 |
| config.test | RUN | 0.486308 | 3.485498 | 2.516419 | 0.002073 | 0.002061 | 0.002279 |
| config_select.test | RUN | 0.571628 | 3.721187 | 3.063824 | 0.002186 | 0.002140 | 0.002009 |
| connect.test | LINK | 1.865827 | 11.133414 | 11.901565 | — | — | — |
| connect_select.test | LINK | 1.847722 | 11.093248 | 12.095706 | — | — | — |
| connect_pipe.test | RUN | 0.944485 | 4.223455 | 4.468461 | 0.002240 | 0.002284 | 0.002175 |
| connect_pipe_select.test | RUN | 0.975981 | 4.393874 | 4.962773 | 0.001638 | 0.002222 | 0.002224 |
| consign.test | RUN | 0.832562 | 4.239768 | 4.026735 | 0.002200 | 0.002237 | 0.002178 |
| consign_select.test | RUN | 0.854790 | 4.366714 | 3.943724 | 0.002234 | 0.002130 | 0.001811 |
| coroutine.test | LINK | 0.196915 | 0.438855 | 0.593047 | — | — | — |
| coroutine_select.test | LINK | 0.196751 | 0.437896 | 0.625760 | — | — | — |
| deadline_timer.test | RUN | 1.202211 | 5.400627 | 5.904717 | 0.003046 | 0.003626 | 0.003611 |
| deadline_timer_select.test | RUN | 1.210504 | 5.376009 | 5.936118 | 0.003313 | 0.003128 | 0.002954 |
| deferred.test | RUN | 0.211351 | 0.436278 | 0.656813 | 0.002052 | 0.002020 | 0.002110 |
| deferred_select.test | RUN | 0.215410 | 0.432231 | 0.653988 | 0.002070 | 0.002181 | 0.001918 |
| detached.test | LINK | 0.238177 | 0.475267 | 0.747271 | — | — | — |
| detached_select.test | LINK | 0.239803 | 0.482968 | 0.699097 | — | — | — |
| disposition.test | RUN | 0.273542 | 1.089181 | 1.253381 | 0.001586 | 0.002068 | 0.002154 |
| disposition_select.test | RUN | 0.211352 | 1.076763 | 1.250290 | 0.001595 | 0.002000 | 0.002119 |
| error.test | RUN | 0.191906 | 1.043447 | 1.142287 | 0.001642 | 0.002102 | 0.001818 |
| error_select.test | RUN | 0.191877 | 1.032639 | 1.093763 | 0.001554 | 0.002140 | 0.001856 |
| file_base.test | LINK | 0.237848 | 0.859128 | 1.138604 | — | — | — |
| file_base_select.test | LINK | 0.238425 | 0.659311 | 0.973845 | — | — | — |
| fwd_first.test | LINK | 0.533819 | 1.190628 | 2.040481 | — | — | — |
| fwd_last.test | LINK | 0.534761 | 1.181116 | 2.041094 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.211080 | 0.482949 | 0.722373 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.205184 | 0.479503 | 0.742632 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.802090 | 4.026839 | 3.737680 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.796883 | 4.187259 | 3.746134 | — | — | — |
| generic_raw_protocol.test | LINK | 0.804335 | 4.044823 | 3.789031 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.796604 | 4.168796 | 3.750829 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.696468 | 3.493215 | 3.270659 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.705264 | 3.456905 | 3.262821 | — | — | — |
| generic_stream_protocol.test | LINK | 0.745485 | 3.682296 | 3.529654 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.746000 | 3.782119 | 3.511887 | — | — | — |
| high_resolution_timer.test | LINK | 0.332834 | 0.725148 | 1.159692 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.345849 | 0.742671 | 1.201951 | — | — | — |
| immediate.test | LINK | 0.237379 | 0.552749 | 0.688469 | — | — | — |
| immediate_select.test | LINK | 0.245600 | 0.550434 | 0.710638 | — | — | — |
| inline_executor.test | RUN | 0.288880 | 0.844097 | 1.026706 | 0.001593 | 0.001568 | 0.001428 |
| inline_executor_select.test | RUN | 0.290872 | 0.854210 | 1.045649 | 0.001489 | 0.001605 | 0.001364 |
| inline_or_executor.test | RUN | 0.461320 | 2.420688 | 1.950512 | 0.001594 | 0.001562 | 0.001525 |
| inline_or_executor_select.test | RUN | 0.472560 | 2.530462 | 2.153522 | 0.001543 | 0.001458 | 0.001420 |
| io_context.test | RUN | 0.656485 | 3.672397 | 3.390264 | 0.002486 | 0.002443 | 0.002674 |
| io_context_select.test | RUN | 0.669647 | 3.623195 | 3.378422 | 0.002340 | 0.002447 | 0.002273 |
| io_context_strand.test | RUN | 0.610252 | 4.176718 | 4.136583 | 0.002476 | 0.002757 | 0.002876 |
| io_context_strand_select.test | RUN | 0.617980 | 4.421640 | 4.451502 | 0.002206 | 0.002380 | 0.002286 |
| ip_address.test | LINK | 0.238962 | 1.186388 | 1.672730 | — | — | — |
| ip_address_select.test | LINK | 0.241372 | 1.185232 | 1.687507 | — | — | — |
| ip_address_v4.test | LINK | 0.242297 | 1.283725 | 1.667418 | — | — | — |
| ip_address_v4_select.test | LINK | 0.253772 | 1.255136 | 1.569087 | — | — | — |
| ip_address_v6.test | LINK | 0.310430 | 1.480626 | 1.221612 | — | — | — |
| ip_address_v6_select.test | LINK | 0.314323 | 1.200958 | 1.192686 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.223749 | 0.518674 | 0.796587 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.229353 | 0.514780 | 0.789578 | — | — | — |
| ip_basic_resolver.test | LINK | 0.358605 | 0.737139 | 1.170269 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.367436 | 0.764642 | 1.202690 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.126522 | 0.243498 | 0.337266 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.123907 | 0.243130 | 0.335079 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.216490 | 0.498091 | 0.783094 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.214478 | 0.502289 | 0.761852 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.205893 | 0.482343 | 0.751174 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.210160 | 0.481105 | 0.766726 | — | — | — |
| ip_host_name.test | RUN | 0.222200 | 0.633058 | 0.825415 | 0.001562 | 0.001556 | 0.001445 |
| ip_host_name_select.test | RUN | 0.219917 | 0.636012 | 0.826797 | 0.001537 | 0.001720 | 0.001400 |
| ip_icmp.test | RUN | 0.971882 | 7.189318 | 8.171581 | 0.001577 | 0.001998 | 0.001984 |
| ip_icmp_select.test | RUN | 0.965340 | 7.524862 | 7.726997 | 0.001568 | 0.001814 | 0.002074 |
| ip_multicast.test | RUN | 0.632077 | 4.489595 | 5.032996 | 0.001641 | 0.002045 | 0.002074 |
| ip_multicast_select.test | RUN | 0.607608 | 4.420284 | 4.921722 | 0.001673 | 0.001913 | 0.002173 |
| ip_resolver_query_base.test | LINK | 0.146883 | 0.417887 | 0.588631 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.145142 | 0.410312 | 0.584896 | — | — | — |
| ip_tcp.test | RUN | 1.441652 | 12.799177 | 12.691007 | 0.002343 | 0.003087 | 0.003102 |
| ip_tcp_select.test | RUN | 1.424423 | 13.408657 | 12.178680 | 0.002134 | 0.002916 | 0.003147 |
| ip_udp.test | RUN | 1.035100 | 9.191946 | 8.721332 | 0.001760 | 0.002306 | 0.002115 |
| ip_udp_select.test | RUN | 1.031919 | 9.410177 | 8.523486 | 0.001822 | 0.002181 | 0.002059 |
| ip_unicast.test | RUN | 0.797697 | 4.030664 | 4.226019 | 0.002088 | 0.002340 | 0.002222 |
| ip_unicast_select.test | RUN | 0.865794 | 4.107030 | 4.270936 | 0.001772 | 0.002338 | 0.002032 |
| ip_v6_only.test | RUN | 0.869272 | 4.198051 | 4.495296 | 0.002097 | 0.002176 | 0.002242 |
| ip_v6_only_select.test | RUN | 0.881812 | 4.331762 | 4.464991 | 0.001770 | 0.002102 | 0.002192 |
| is_read_buffered.test | RUN | 0.638814 | 1.396281 | 2.566001 | 0.002122 | 0.002020 | 0.001958 |
| is_read_buffered_select.test | RUN | 0.666577 | 1.475521 | 2.592940 | 0.001800 | 0.002048 | 0.001856 |
| is_write_buffered.test | RUN | 0.639164 | 1.369089 | 2.536071 | 0.001996 | 0.002069 | 0.001960 |
| is_write_buffered_select.test | RUN | 0.650245 | 1.415271 | 2.587113 | 0.001664 | 0.002000 | 0.001930 |
| local_basic_endpoint.test | LINK | 0.329213 | 0.764923 | 1.425302 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.325028 | 0.746427 | 1.430303 | — | — | — |
| local_connect_pair.test | LINK | 0.826800 | 4.153408 | 4.249980 | — | — | — |
| local_connect_pair_select.test | LINK | 0.835552 | 4.154588 | 4.217126 | — | — | — |
| local_datagram_protocol.test | LINK | 1.072429 | 5.316267 | 5.751900 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.107627 | 5.359921 | 5.653855 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.104782 | 5.258326 | 5.688240 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.103155 | 5.405447 | 5.723875 | — | — | — |
| local_stream_protocol.test | LINK | 1.040041 | 5.040457 | 5.371920 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.024430 | 5.108722 | 5.402131 | — | — | — |
| placeholders.test | LINK | 0.219071 | 0.405264 | 0.647110 | — | — | — |
| placeholders_select.test | LINK | 0.207544 | 0.411950 | 0.620349 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.556517 | 1.138992 | 1.899753 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.578365 | 1.202785 | 2.427669 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.547336 | 1.184719 | 1.892181 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.594421 | 1.247968 | 2.404749 | — | — | — |
| posix_descriptor_base.test | LINK | 0.232623 | 0.441170 | 0.663718 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.230298 | 0.432780 | 0.587948 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.045063 | 5.087907 | 5.225932 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.086251 | 5.181952 | 5.514484 | — | — | — |
| prepend.test | RUN | 0.820660 | 4.220128 | 4.244976 | 0.002054 | 0.002096 | 0.002114 |
| prepend_select.test | RUN | 0.844631 | 4.285524 | 4.328278 | 0.001920 | 0.002058 | 0.002054 |
| random_access_file.test | LINK | 0.503321 | 1.024055 | 1.527724 | — | — | — |
| random_access_file_select.test | LINK | 0.524218 | 1.092658 | 1.998115 | — | — | — |
| read.test | RUN | 3.624610 | 25.369513 | 23.157471 | 0.003156 | 0.002801 | 0.002430 |
| read_select.test | RUN | 3.647753 | 25.134781 | 23.519477 | 0.002830 | 0.002706 | 0.002999 |
| read_at.test | RUN | 3.516144 | 34.531171 | 31.955510 | 0.003316 | 0.003510 | 0.003444 |
| read_at_select.test | RUN | 3.644938 | 34.504818 | 32.783217 | 0.003690 | 0.003717 | 0.003482 |
| read_until.test | RUN | 1.584740 | 9.831393 | 8.457769 | 0.002204 | 0.002070 | 0.002172 |
| read_until_select.test | RUN | 1.662309 | 9.844901 | 8.809763 | 0.002302 | 0.002152 | 0.002292 |
| readable_pipe.test | LINK | 0.862655 | 4.256915 | 4.083495 | — | — | — |
| readable_pipe_select.test | LINK | 0.894486 | 4.468067 | 4.525513 | — | — | — |
| recycling_allocator.test | RUN | 0.298192 | 0.662495 | 0.939119 | 0.001963 | 0.002098 | 0.002102 |
| recycling_allocator_select.test | RUN | 0.281669 | 0.675163 | 0.942472 | 0.001900 | 0.002010 | 0.002002 |
| redirect_disposition.test | LINK | 1.128017 | 5.993946 | 6.490292 | — | — | — |
| redirect_disposition_select.test | LINK | 1.121028 | 5.951178 | 6.559546 | — | — | — |
| redirect_error.test | LINK | 1.014376 | 4.913463 | 5.680519 | — | — | — |
| redirect_error_select.test | LINK | 1.046400 | 4.889272 | 5.595516 | — | — | — |
| registered_buffer.test | LINK | 0.272370 | 0.567046 | 0.793204 | — | — | — |
| registered_buffer_select.test | LINK | 0.277608 | 0.554770 | 0.830348 | — | — | — |
| signal_set.test | RUN | 0.815429 | 4.129020 | 3.920566 | 0.002071 | 0.002001 | 0.002511 |
| signal_set_select.test | RUN | 0.839103 | 4.324883 | 4.387625 | 0.002054 | 0.002227 | 0.002054 |
| signal_set_base.test | LINK | 0.238252 | 0.450099 | 0.624562 | — | — | — |
| signal_set_base_select.test | LINK | 0.237110 | 0.450542 | 0.649606 | — | — | — |
| socket_base.test | RUN | 1.083769 | 6.282664 | 6.101658 | 0.002387 | 0.002101 | 0.002211 |
| socket_base_select.test | RUN | 1.123077 | 6.167832 | 6.060091 | 0.002223 | 0.002389 | 0.002272 |
| spawn.test | RUN | 1.710464 | 9.878175 | 9.996148 | 0.002288 | 0.002530 | 0.002486 |
| spawn_select.test | RUN | 1.713888 | 9.899077 | 10.162615 | 0.002422 | 0.002437 | 0.002479 |
| static_thread_pool.test | RUN | 0.499913 | 1.039907 | 1.472187 | 0.001795 | 0.001884 | 0.002016 |
| static_thread_pool_select.test | RUN | 0.499390 | 1.094700 | 2.014134 | 0.001790 | 0.001971 | 0.002085 |
| steady_timer.test | LINK | 0.545547 | 1.122193 | 2.134768 | — | — | — |
| steady_timer_select.test | LINK | 0.565333 | 1.149826 | 2.189084 | — | — | — |
| strand.test | RUN | 1.123025 | 5.615235 | 6.123233 | 0.002460 | 0.002559 | 0.003036 |
| strand_select.test | RUN | 1.150234 | 5.533783 | 5.994978 | 0.002755 | 0.002466 | 0.002382 |
| stream_file.test | LINK | 0.516025 | 1.055008 | 1.549158 | — | — | — |
| stream_file_select.test | LINK | 0.547623 | 1.116679 | 2.064520 | — | — | — |
| streambuf.test | RUN | 0.234755 | 0.844301 | 1.077914 | 0.001521 | 0.002080 | 0.002006 |
| streambuf_select.test | RUN | 0.221819 | 0.845836 | 1.034968 | 0.001526 | 0.001786 | 0.001906 |
| system_timer.test | LINK | 0.654506 | 3.590959 | 3.798826 | — | — | — |
| system_timer_select.test | LINK | 0.676423 | 3.463568 | 3.337662 | — | — | — |
| system_context.test | LINK | 0.306053 | 0.644936 | 0.844033 | — | — | — |
| system_context_select.test | LINK | 0.319510 | 0.687227 | 1.046017 | — | — | — |
| system_executor.test | LINK | 0.407993 | 1.988035 | 1.571615 | — | — | — |
| system_executor_select.test | LINK | 0.413393 | 1.944517 | 1.773134 | — | — | — |
| this_coro.test | LINK | 0.124390 | 0.246783 | 0.322867 | — | — | — |
| this_coro_select.test | LINK | 0.125048 | 0.246718 | 0.333899 | — | — | — |
| thread_pool.test | RUN | 0.459724 | 3.252412 | 2.500714 | 0.003210 | 0.003474 | 0.003610 |
| thread_pool_select.test | RUN | 0.488744 | 3.432679 | 2.670190 | 0.003176 | 0.003866 | 0.003378 |
| time_traits.test | LINK | 0.268652 | 0.829432 | 1.288227 | — | — | — |
| time_traits_select.test | LINK | 0.270696 | 0.824402 | 1.175206 | — | — | — |
| ts_buffer.test | LINK | 0.257853 | 0.874027 | 1.299204 | — | — | — |
| ts_buffer_select.test | LINK | 0.254759 | 0.869725 | 1.261468 | — | — | — |
| ts_executor.test | LINK | 0.359940 | 1.229743 | 2.004331 | — | — | — |
| ts_executor_select.test | LINK | 0.372632 | 1.293705 | 2.510123 | — | — | — |
| ts_internet.test | LINK | 0.390586 | 1.372859 | 2.492067 | — | — | — |
| ts_internet_select.test | LINK | 0.396440 | 1.394446 | 2.622576 | — | — | — |
| ts_io_context.test | LINK | 0.308032 | 1.021213 | 1.476876 | — | — | — |
| ts_io_context_select.test | LINK | 0.326722 | 1.117964 | 2.055100 | — | — | — |
| ts_net.test | LINK | 0.460649 | 1.605207 | 3.090734 | — | — | — |
| ts_net_select.test | LINK | 0.467715 | 1.663588 | 3.148614 | — | — | — |
| ts_netfwd.test | LINK | 0.461231 | 1.614925 | 3.164897 | — | — | — |
| ts_netfwd_select.test | LINK | 0.473104 | 1.677827 | 3.228117 | — | — | — |
| ts_socket.test | LINK | 0.380690 | 1.269340 | 2.458858 | — | — | — |
| ts_socket_select.test | LINK | 0.377962 | 1.327240 | 2.504516 | — | — | — |
| ts_timer.test | LINK | 0.337753 | 1.136025 | 2.172191 | — | — | — |
| ts_timer_select.test | LINK | 0.375633 | 1.197646 | 2.134912 | — | — | — |
| use_awaitable.test | LINK | 0.157710 | 0.384348 | 0.606245 | — | — | — |
| use_awaitable_select.test | LINK | 0.195575 | 0.377894 | 0.560410 | — | — | — |
| wait_traits.test | LINK | 0.193085 | 0.390385 | 0.560239 | — | — | — |
| wait_traits_select.test | LINK | 0.185488 | 0.390986 | 0.558521 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.196326 | 0.387299 | 0.553567 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.188236 | 0.382834 | 0.559781 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.188013 | 0.383585 | 0.549899 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.189370 | 0.377491 | 0.554065 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.195513 | 0.385162 | 0.556424 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.189209 | 0.391030 | 0.555341 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.187344 | 0.384958 | 0.558936 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.185435 | 0.393350 | 0.538708 | — | — | — |
| windows_object_handle.test | LINK | 0.496371 | 1.028935 | 1.503665 | — | — | — |
| windows_object_handle_select.test | LINK | 0.528733 | 1.100602 | 2.022320 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.528985 | 1.117097 | 1.623512 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.554306 | 1.186162 | 2.158894 | — | — | — |
| windows_random_access_handle.test | LINK | 0.510068 | 1.033689 | 1.472643 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.525759 | 1.103715 | 2.037088 | — | — | — |
| windows_stream_handle.test | LINK | 0.520227 | 1.051687 | 1.493608 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.532040 | 1.126035 | 1.977612 | — | — | — |
| writable_pipe.test | LINK | 0.871309 | 4.194565 | 4.359756 | — | — | — |
| writable_pipe_select.test | LINK | 0.891322 | 4.406654 | 4.675980 | — | — | — |
| write.test | RUN | 3.613861 | 21.131054 | 23.217472 | 0.003286 | 0.002817 | 0.002944 |
| write_select.test | RUN | 3.622446 | 21.327484 | 23.334041 | 0.002953 | 0.002905 | 0.002944 |
| write_at.test | RUN | 3.555882 | 29.796288 | 29.564384 | 0.003502 | 0.002844 | 0.002995 |
| write_at_select.test | RUN | 3.547723 | 29.401764 | 30.596160 | 0.003271 | 0.003264 | 0.002659 |
| any_executor.test | RUN | 1.246994 | 9.847960 | 8.813338 | 0.002852 | 0.002608 | 0.002832 |
| blocking.test | RUN | 2.813570 | 12.076940 | 19.398907 | 0.008671 | 0.008049 | 0.008366 |
| blocking_adaptation.test | RUN | 1.446954 | 5.497583 | 8.951665 | 0.004778 | 0.004965 | 0.004817 |
| context_as.test | RUN | 0.674760 | 3.905653 | 2.908880 | 0.002304 | 0.002316 | 0.002234 |
| executor.test | RUN | 0.198415 | 0.417237 | 0.616207 | 0.002028 | 0.002022 | 0.001991 |
| inline_exception_handling.test | RUN | 2.939012 | 11.656270 | 19.720790 | 0.007624 | 0.005634 | 0.005529 |
| invocable_archetype.test | RUN | 0.208305 | 0.419028 | 0.580157 | 0.001824 | 0.002120 | 0.002101 |
| mapping.test | RUN | 2.712943 | 11.565643 | 18.290209 | 0.005970 | 0.005790 | 0.005814 |
| outstanding_work.test | RUN | 1.398021 | 4.978980 | 8.886364 | 0.004791 | 0.004661 | 0.004792 |
| prefer_only.test | RUN | 0.439190 | 2.074627 | 2.039208 | 0.002130 | 0.002264 | 0.001904 |
| relationship.test | RUN | 0.832901 | 5.087349 | 8.702624 | 0.003560 | 0.004671 | 0.004633 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.007×, 1.002× | 0.992× |
| clang | 0.993× | 0.998×, 0.989× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001908s | 0.001915s | 0.001956s | byte equality observed |
| any_completion_executor_select.test | 6 | 0.001885s | 0.001923s | 0.001935s | byte equality observed |
| any_completion_handler.test | 8 | 0.001494s | 0.001501s | 0.001473s | byte equality observed |
| any_completion_handler_select.test | 7 | 0.001497s | 0.001506s | 0.001497s | byte equality observed |
| any_io_executor.test | 3 | 0.001909s | 0.001889s | 0.001960s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001902s | 0.001898s | 0.001973s | byte equality observed |
| append.test | 10 | 0.001434s | 0.001428s | 0.001418s | byte equality observed |
| append_select.test | 8 | 0.001396s | 0.001396s | 0.001438s | byte equality observed |
| as_tuple.test | 7 | 0.001518s | 0.001515s | 0.001523s | byte equality observed |
| as_tuple_select.test | 7 | 0.001436s | 0.001425s | 0.001324s | byte equality observed |
| bind_allocator.test | 1 | 0.001841s | 0.001794s | 0.001881s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001595s | 0.001587s | 0.001398s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001342s | 0.001309s | 0.001340s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001217s | 0.001182s | 0.001202s | byte equality observed |
| bind_executor.test | 1 | 0.001851s | 0.001776s | 0.001811s | byte equality observed |
| bind_executor_select.test | 1 | 0.002019s | 0.002070s | 0.002048s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001212s | 0.001225s | 0.001204s | byte equality observed |
| bind_immediate_executor_select.test | 8 | 0.001286s | 0.001288s | 0.001222s | byte equality observed |
| buffer.test | 10 | 0.001241s | 0.001248s | 0.001214s | byte equality observed |
| buffer_select.test | 10 | 0.001216s | 0.001235s | 0.001227s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001575s | 0.001597s | 0.001599s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001602s | 0.001570s | 0.001567s | byte equality observed |
| buffered_stream.test | 10 | 0.001570s | 0.001582s | 0.001564s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001612s | 0.001663s | 0.001594s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001586s | 0.001600s | 0.001614s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001537s | 0.001560s | 0.001513s | byte equality observed |
| buffers_iterator.test | 10 | 0.001235s | 0.001204s | 0.001217s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001159s | 0.001132s | 0.001203s | byte equality observed |
| cancel_after.test | 1 | 0.003303s | 0.003126s | 0.003456s | byte equality observed |
| cancel_after_select.test | 1 | 0.002770s | 0.002729s | 0.002819s | byte equality observed |
| cancel_at.test | 1 | 0.003381s | 0.003372s | 0.003513s | byte equality observed |
| cancel_at_select.test | 1 | 0.003231s | 0.003274s | 0.003316s | byte equality observed |
| co_composed.test | 10 | 0.001154s | 0.001179s | 0.001215s | byte equality observed |
| co_composed_select.test | 10 | 0.001131s | 0.001149s | 0.001163s | byte equality observed |
| compose.test | 1 | 0.001808s | 0.001787s | 0.001817s | byte equality observed |
| compose_select.test | 1 | 0.001507s | 0.001492s | 0.001522s | byte equality observed |
| composed.test | 1 | 0.002047s | 0.002015s | 0.002076s | byte equality observed |
| composed_select.test | 1 | 0.001573s | 0.001555s | 0.001566s | byte equality observed |
| config.test | 10 | 0.001235s | 0.001270s | 0.001276s | byte equality observed |
| config_select.test | 10 | 0.001280s | 0.001345s | 0.001310s | byte equality observed |
| connect_pipe.test | 10 | 0.001301s | 0.001303s | 0.001385s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001302s | 0.001324s | 0.001300s | byte equality observed |
| consign.test | 10 | 0.001281s | 0.001273s | 0.001283s | byte equality observed |
| consign_select.test | 10 | 0.001204s | 0.001206s | 0.001238s | byte equality observed |
| deadline_timer.test | 1 | 0.002562s | 0.002543s | 0.002602s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002326s | 0.002265s | 0.002384s | byte equality observed |
| deferred.test | 10 | 0.001106s | 0.001121s | 0.001135s | byte equality observed |
| deferred_select.test | 10 | 0.001059s | 0.001080s | 0.001087s | byte equality observed |
| disposition.test | 10 | 0.001144s | 0.001134s | 0.001152s | byte equality observed |
| disposition_select.test | 10 | 0.001130s | 0.001150s | 0.001143s | byte equality observed |
| error.test | 10 | 0.001126s | 0.001123s | 0.001110s | byte equality observed |
| error_select.test | 10 | 0.001126s | 0.001131s | 0.001119s | byte equality observed |
| inline_executor.test | 10 | 0.001134s | 0.001138s | 0.001130s | byte equality observed |
| inline_executor_select.test | 10 | 0.001139s | 0.001133s | 0.001129s | byte equality observed |
| inline_or_executor.test | 10 | 0.001144s | 0.001124s | 0.001130s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001131s | 0.001112s | 0.001131s | byte equality observed |
| io_context.test | 1 | 0.002069s | 0.001998s | 0.002083s | byte equality observed |
| io_context_select.test | 1 | 0.002282s | 0.002403s | 0.002456s | byte equality observed |
| io_context_strand.test | 1 | 0.002357s | 0.002365s | 0.002358s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002065s | 0.002123s | 0.002126s | byte equality observed |
| ip_host_name.test | 10 | 0.001138s | 0.001136s | 0.001135s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001101s | 0.001098s | 0.001101s | byte equality observed |
| ip_icmp.test | 10 | 0.001141s | 0.001148s | 0.001129s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001133s | 0.001141s | 0.001124s | byte equality observed |
| ip_multicast.test | 10 | 0.001214s | 0.001226s | 0.001220s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001192s | 0.001212s | 0.001206s | byte equality observed |
| ip_tcp.test | 10 | 0.001683s | 0.001705s | 0.001725s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001620s | 0.001618s | 0.001631s | byte equality observed |
| ip_udp.test | 10 | 0.001227s | 0.001233s | 0.001238s | byte equality observed |
| ip_udp_select.test | 10 | 0.001222s | 0.001254s | 0.001229s | byte equality observed |
| ip_unicast.test | 10 | 0.001192s | 0.001259s | 0.001191s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001202s | 0.001283s | 0.001165s | byte equality observed |
| ip_v6_only.test | 10 | 0.001350s | 0.001360s | 0.001190s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001267s | 0.001312s | 0.001188s | byte equality observed |
| is_read_buffered.test | 10 | 0.001205s | 0.001203s | 0.001118s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001212s | 0.001226s | 0.001205s | byte equality observed |
| is_write_buffered.test | 10 | 0.001247s | 0.001230s | 0.001212s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001227s | 0.001226s | 0.001178s | byte equality observed |
| prepend.test | 10 | 0.001275s | 0.001299s | 0.001257s | byte equality observed |
| prepend_select.test | 10 | 0.001282s | 0.001249s | 0.001212s | byte equality observed |
| read.test | 10 | 0.001748s | 0.001702s | 0.001686s | byte equality observed |
| read_at.test | 10 | 0.002065s | 0.002156s | 0.002074s | byte equality observed |
| read_at_select.test | 9 | 0.002098s | 0.002151s | 0.002090s | byte equality observed |
| read_select.test | 10 | 0.001752s | 0.001654s | 0.001687s | byte equality observed |
| read_until.test | 10 | 0.001445s | 0.001403s | 0.001435s | byte equality observed |
| read_until_select.test | 10 | 0.001452s | 0.001437s | 0.001422s | byte equality observed |
| recycling_allocator.test | 10 | 0.001202s | 0.001201s | 0.001186s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001223s | 0.001262s | 0.001174s | byte equality observed |
| signal_set.test | 10 | 0.001302s | 0.001263s | 0.001175s | byte equality observed |
| signal_set_select.test | 10 | 0.001248s | 0.001246s | 0.001256s | byte equality observed |
| socket_base.test | 10 | 0.001384s | 0.001381s | 0.001358s | byte equality observed |
| socket_base_select.test | 10 | 0.001346s | 0.001367s | 0.001322s | byte equality observed |
| spawn.test | 10 | 0.001451s | 0.001470s | 0.001494s | byte equality observed |
| spawn_select.test | 10 | 0.001457s | 0.001453s | 0.001438s | byte equality observed |
| static_thread_pool.test | 10 | 0.001229s | 0.001181s | 0.001184s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001135s | 0.001111s | 0.001112s | byte equality observed |
| strand.test | 1 | 0.002299s | 0.002200s | 0.002159s | byte equality observed |
| strand_select.test | 1 | 0.001820s | 0.001829s | 0.001825s | byte equality observed |
| streambuf.test | 10 | 0.001215s | 0.001224s | 0.001181s | byte equality observed |
| streambuf_select.test | 10 | 0.001233s | 0.001228s | 0.001208s | byte equality observed |
| thread_pool.test | 9 | 0.002785s | 0.002785s | 0.002810s | byte equality observed |
| thread_pool_select.test | 8 | 0.002784s | 0.002798s | 0.002855s | byte equality observed |
| write.test | 10 | 0.001826s | 0.001803s | 0.001778s | byte equality observed |
| write_at.test | 10 | 0.001966s | 0.001904s | 0.001955s | byte equality observed |
| write_at_select.test | 10 | 0.001933s | 0.001882s | 0.001832s | byte equality observed |
| write_select.test | 10 | 0.001829s | 0.001772s | 0.001777s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
