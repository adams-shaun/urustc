# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.567730 | 3.331023 | 2.885669 | 0.002183 | 0.001968 | 0.001972 |
| any_completion_executor_select.test | RUN | 0.576329 | 3.381565 | 2.984727 | 0.001758 | 0.001403 | 0.001564 |
| any_completion_handler.test | RUN | 0.594311 | 3.103290 | 2.625622 | 0.001319 | 0.001468 | 0.001324 |
| any_completion_handler_select.test | RUN | 0.619781 | 3.168232 | 2.893120 | 0.001599 | 0.001581 | 0.001550 |
| any_io_executor.test | RUN | 0.611837 | 3.580158 | 3.215867 | 0.001714 | 0.001997 | 0.002024 |
| any_io_executor_select.test | RUN | 0.627290 | 3.598439 | 3.240198 | 0.001444 | 0.001758 | 0.001893 |
| append.test | RUN | 0.525669 | 2.911848 | 2.356162 | 0.001246 | 0.001477 | 0.001388 |
| append_select.test | RUN | 0.520021 | 2.976686 | 2.412737 | 0.001224 | 0.001513 | 0.001272 |
| as_tuple.test | RUN | 0.658448 | 3.555729 | 3.345567 | 0.001723 | 0.001480 | 0.001331 |
| as_tuple_select.test | RUN | 0.664157 | 3.573895 | 3.247961 | 0.001376 | 0.001372 | 0.000949 |
| associated_allocator.test | LINK | 0.129084 | 0.293216 | 0.358495 | — | — | — |
| associated_allocator_select.test | LINK | 0.130364 | 0.300016 | 0.356037 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.142261 | 0.320125 | 0.379093 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.146711 | 0.333324 | 0.379479 | — | — | — |
| associated_executor.test | LINK | 0.211757 | 0.552393 | 0.654830 | — | — | — |
| associated_executor_select.test | LINK | 0.208182 | 0.552047 | 0.645707 | — | — | — |
| associated_immediate_executor.test | LINK | 0.193587 | 0.516080 | 0.573189 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.202240 | 0.537316 | 0.558273 | — | — | — |
| associator.test | LINK | 0.109150 | 0.247073 | 0.281354 | — | — | — |
| associator_select.test | LINK | 0.105147 | 0.244886 | 0.285395 | — | — | — |
| awaitable.test | LINK | 0.104901 | 0.248525 | 0.282295 | — | — | — |
| awaitable_select.test | LINK | 0.108829 | 0.242075 | 0.283823 | — | — | — |
| basic_datagram_socket.test | LINK | 0.325599 | 0.772250 | 1.074554 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.334853 | 0.802125 | 1.094926 | — | — | — |
| basic_deadline_timer.test | LINK | 0.390719 | 0.887203 | 1.210400 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.402469 | 0.924188 | 1.259567 | — | — | — |
| basic_file.test | LINK | 0.104809 | 0.246033 | 0.282247 | — | — | — |
| basic_file_select.test | LINK | 0.104012 | 0.243254 | 0.289450 | — | — | — |
| basic_random_access_file.test | LINK | 0.108706 | 0.243338 | 0.286503 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.105015 | 0.242753 | 0.284864 | — | — | — |
| basic_raw_socket.test | LINK | 0.337357 | 0.751685 | 1.066668 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.335547 | 0.758785 | 1.095839 | — | — | — |
| basic_readable_pipe.test | LINK | 0.327480 | 0.734347 | 0.912554 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.335111 | 0.778048 | 1.133258 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.327102 | 0.754748 | 1.065450 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.338139 | 0.773887 | 1.085834 | — | — | — |
| basic_signal_set.test | LINK | 0.305729 | 0.706776 | 0.850891 | — | — | — |
| basic_signal_set_select.test | LINK | 0.327420 | 0.759836 | 1.050352 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.347623 | 0.766262 | 1.081807 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.351933 | 0.775463 | 1.111015 | — | — | — |
| basic_stream_file.test | LINK | 0.101653 | 0.239613 | 0.284616 | — | — | — |
| basic_stream_file_select.test | LINK | 0.109939 | 0.243647 | 0.292242 | — | — | — |
| basic_stream_socket.test | LINK | 0.335779 | 0.764116 | 1.082336 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.359323 | 0.782397 | 1.109535 | — | — | — |
| basic_streambuf.test | LINK | 0.157997 | 0.347476 | 0.410335 | — | — | — |
| basic_streambuf_select.test | LINK | 0.158557 | 0.350818 | 0.412779 | — | — | — |
| basic_waitable_timer.test | LINK | 0.311145 | 0.713633 | 0.991516 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.317701 | 0.738372 | 1.029688 | — | — | — |
| basic_writable_pipe.test | LINK | 0.325360 | 0.718869 | 0.913363 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.340692 | 0.783950 | 1.132784 | — | — | — |
| bind_allocator.test | RUN | 0.559948 | 2.915312 | 2.499359 | 0.001812 | 0.001730 | 0.001670 |
| bind_allocator_select.test | RUN | 0.569978 | 3.024685 | 2.493000 | 0.001271 | 0.001681 | 0.001208 |
| bind_cancellation_slot.test | RUN | 0.567709 | 2.998750 | 2.626743 | 0.001022 | 0.001520 | 0.001000 |
| bind_cancellation_slot_select.test | RUN | 0.552583 | 3.019768 | 2.491923 | 0.001120 | 0.001085 | 0.001104 |
| bind_executor.test | RUN | 0.381506 | 2.013688 | 1.784250 | 0.001831 | 0.001727 | 0.001801 |
| bind_executor_select.test | RUN | 0.378556 | 2.065165 | 1.709522 | 0.001546 | 0.001649 | 0.001627 |
| bind_immediate_executor.test | RUN | 0.280143 | 1.707614 | 1.096443 | 0.000968 | 0.001019 | 0.001077 |
| bind_immediate_executor_select.test | RUN | 0.285158 | 1.632115 | 1.232585 | 0.000940 | 0.001035 | 0.001020 |
| buffer.test | RUN | 0.180295 | 0.698822 | 0.645945 | 0.000919 | 0.001002 | 0.000960 |
| buffer_select.test | RUN | 0.177373 | 0.688586 | 0.646058 | 0.001002 | 0.000977 | 0.000979 |
| buffer_registration.test | LINK | 0.130900 | 0.351643 | 0.378046 | — | — | — |
| buffer_registration_select.test | LINK | 0.130901 | 0.355869 | 0.381847 | — | — | — |
| buffered_read_stream.test | RUN | 0.636293 | 4.472701 | 3.630243 | 0.001347 | 0.001730 | 0.001628 |
| buffered_read_stream_select.test | RUN | 0.655321 | 4.715699 | 3.559790 | 0.001200 | 0.001748 | 0.001311 |
| buffered_stream.test | RUN | 0.886874 | 7.210859 | 6.466370 | 0.001977 | 0.001715 | 0.001732 |
| buffered_stream_select.test | RUN | 0.907450 | 7.298668 | 6.344442 | 0.001756 | 0.001851 | 0.001555 |
| buffered_write_stream.test | RUN | 1.136141 | 6.202555 | 5.663349 | 0.001872 | 0.001849 | 0.001591 |
| buffered_write_stream_select.test | RUN | 1.141948 | 6.372781 | 5.347282 | 0.001758 | 0.001653 | 0.001452 |
| buffers_iterator.test | RUN | 0.275177 | 0.552863 | 0.854019 | 0.001471 | 0.001202 | 0.001131 |
| buffers_iterator_select.test | RUN | 0.270643 | 0.557556 | 0.858790 | 0.001146 | 0.001429 | 0.001132 |
| cancel_after.test | RUN | 0.874192 | 4.796266 | 4.025360 | 0.003631 | 0.003348 | 0.003270 |
| cancel_after_select.test | RUN | 0.884396 | 4.865628 | 3.939573 | 0.002809 | 0.003286 | 0.002685 |
| cancel_at.test | RUN | 0.740332 | 4.335577 | 3.979296 | 0.003042 | 0.003081 | 0.002871 |
| cancel_at_select.test | RUN | 0.707969 | 4.255935 | 3.897074 | 0.002776 | 0.002869 | 0.002868 |
| cancellation_signal.test | LINK | 0.095124 | 0.202600 | 0.296922 | — | — | — |
| cancellation_signal_select.test | LINK | 0.094459 | 0.201927 | 0.258317 | — | — | — |
| cancellation_state.test | LINK | 0.093301 | 0.207996 | 0.371587 | — | — | — |
| cancellation_state_select.test | LINK | 0.091321 | 0.199329 | 0.370962 | — | — | — |
| cancellation_type.test | LINK | 0.085188 | 0.158335 | 0.281026 | — | — | — |
| cancellation_type_select.test | LINK | 0.109987 | 0.162468 | 0.292289 | — | — | — |
| co_composed.test | RUN | 0.103494 | 0.158030 | 0.289145 | 0.001482 | 0.001180 | 0.001274 |
| co_composed_select.test | RUN | 0.104993 | 0.179713 | 0.294140 | 0.001233 | 0.001322 | 0.001092 |
| co_spawn.test | LINK | 0.109723 | 0.232621 | 0.281882 | — | — | — |
| co_spawn_select.test | LINK | 0.111441 | 0.219022 | 0.290040 | — | — | — |
| completion_condition.test | LINK | 0.143396 | 0.351979 | 0.383197 | — | — | — |
| completion_condition_select.test | LINK | 0.142365 | 0.368847 | 0.382359 | — | — | — |
| compose.test | RUN | 0.696672 | 3.749108 | 3.263684 | 0.001758 | 0.001815 | 0.001668 |
| compose_select.test | RUN | 0.711225 | 3.662928 | 3.304303 | 0.001378 | 0.001892 | 0.001574 |
| composed.test | RUN | 0.691995 | 3.659394 | 3.195316 | 0.001434 | 0.001336 | 0.001470 |
| composed_select.test | RUN | 0.704919 | 3.567577 | 3.186677 | 0.001481 | 0.001556 | 0.001429 |
| config.test | RUN | 0.354989 | 2.265070 | 1.430470 | 0.001326 | 0.001484 | 0.001158 |
| config_select.test | RUN | 0.399653 | 2.395321 | 1.591901 | 0.001373 | 0.001689 | 0.001096 |
| connect.test | LINK | 1.243490 | 7.966422 | 6.730707 | — | — | — |
| connect_select.test | LINK | 1.245980 | 7.823924 | 6.855128 | — | — | — |
| connect_pipe.test | RUN | 0.600665 | 2.956681 | 2.514304 | 0.001442 | 0.001609 | 0.001349 |
| connect_pipe_select.test | RUN | 0.610487 | 3.084331 | 2.667479 | 0.001387 | 0.001618 | 0.001215 |
| consign.test | RUN | 0.507535 | 2.904893 | 2.347992 | 0.001454 | 0.001492 | 0.001472 |
| consign_select.test | RUN | 0.523186 | 2.962146 | 2.266409 | 0.001327 | 0.001430 | 0.001184 |
| coroutine.test | LINK | 0.106061 | 0.275874 | 0.326943 | — | — | — |
| coroutine_select.test | LINK | 0.111139 | 0.276478 | 0.329129 | — | — | — |
| deadline_timer.test | RUN | 0.752179 | 3.824259 | 3.303950 | 0.002772 | 0.003053 | 0.003329 |
| deadline_timer_select.test | RUN | 0.760803 | 3.739237 | 3.327397 | 0.002486 | 0.002569 | 0.003133 |
| deferred.test | RUN | 0.120421 | 0.267655 | 0.312757 | 0.001304 | 0.001304 | 0.001198 |
| deferred_select.test | RUN | 0.121800 | 0.264104 | 0.321098 | 0.001201 | 0.001312 | 0.001116 |
| detached.test | LINK | 0.135928 | 0.291396 | 0.346872 | — | — | — |
| detached_select.test | LINK | 0.143655 | 0.288412 | 0.356228 | — | — | — |
| disposition.test | RUN | 0.143286 | 0.687257 | 0.640562 | 0.001034 | 0.001332 | 0.001233 |
| disposition_select.test | RUN | 0.129311 | 0.688677 | 0.644314 | 0.001045 | 0.001273 | 0.001194 |
| error.test | RUN | 0.122161 | 0.669229 | 0.582799 | 0.001063 | 0.001253 | 0.001191 |
| error_select.test | RUN | 0.122710 | 0.658306 | 0.596262 | 0.001017 | 0.001184 | 0.001228 |
| file_base.test | LINK | 0.151419 | 0.557113 | 0.568136 | — | — | — |
| file_base_select.test | LINK | 0.148425 | 0.549255 | 0.585742 | — | — | — |
| fwd_first.test | LINK | 0.345261 | 0.859971 | 1.157221 | — | — | — |
| fwd_last.test | LINK | 0.343139 | 0.821893 | 1.109220 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.123298 | 0.313576 | 0.404582 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.124108 | 0.314852 | 0.401892 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.557865 | 2.938043 | 2.407875 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.558148 | 3.082095 | 2.315988 | — | — | — |
| generic_raw_protocol.test | LINK | 0.562573 | 2.990981 | 2.405630 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.549048 | 3.143849 | 2.320662 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.492691 | 2.519363 | 2.013370 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.481441 | 2.601587 | 2.047663 | — | — | — |
| generic_stream_protocol.test | LINK | 0.511913 | 2.701873 | 2.229054 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.502833 | 2.813618 | 2.132823 | — | — | — |
| high_resolution_timer.test | LINK | 0.211178 | 0.482285 | 0.622576 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.211937 | 0.485074 | 0.655668 | — | — | — |
| immediate.test | LINK | 0.144536 | 0.367373 | 0.392151 | — | — | — |
| immediate_select.test | LINK | 0.140493 | 0.389332 | 0.381057 | — | — | — |
| inline_executor.test | RUN | 0.178897 | 0.592784 | 0.593160 | 0.000992 | 0.001021 | 0.000908 |
| inline_executor_select.test | RUN | 0.179629 | 0.588569 | 0.577960 | 0.000976 | 0.001011 | 0.000882 |
| inline_or_executor.test | RUN | 0.303337 | 1.745006 | 1.160109 | 0.001002 | 0.001002 | 0.000986 |
| inline_or_executor_select.test | RUN | 0.308095 | 1.812933 | 1.290802 | 0.000946 | 0.001058 | 0.000994 |
| io_context.test | RUN | 0.450464 | 2.660137 | 2.067657 | 0.001908 | 0.002024 | 0.001960 |
| io_context_select.test | RUN | 0.451382 | 2.668217 | 2.100523 | 0.001558 | 0.001956 | 0.002011 |
| io_context_strand.test | RUN | 0.410972 | 2.246362 | 1.865774 | 0.001897 | 0.001886 | 0.001991 |
| io_context_strand_select.test | RUN | 0.408691 | 2.182666 | 1.805987 | 0.001737 | 0.001751 | 0.001686 |
| ip_address.test | LINK | 0.148566 | 0.504268 | 0.519610 | — | — | — |
| ip_address_select.test | LINK | 0.149259 | 0.511929 | 0.717915 | — | — | — |
| ip_address_v4.test | LINK | 0.149491 | 0.541780 | 0.875084 | — | — | — |
| ip_address_v4_select.test | LINK | 0.147246 | 0.528058 | 0.906131 | — | — | — |
| ip_address_v6.test | LINK | 0.189963 | 0.695695 | 1.113787 | — | — | — |
| ip_address_v6_select.test | LINK | 0.188267 | 0.706281 | 1.087341 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.124169 | 0.330664 | 0.696897 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.123764 | 0.335953 | 0.694006 | — | — | — |
| ip_basic_resolver.test | LINK | 0.206147 | 0.486133 | 1.049360 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.208324 | 0.523559 | 1.066490 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.068867 | 0.215700 | 0.288390 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.066774 | 0.210909 | 0.293713 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.121199 | 0.425689 | 0.678273 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.121973 | 0.472632 | 0.663425 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.122358 | 0.473439 | 0.655696 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.122581 | 0.474390 | 0.643370 | — | — | — |
| ip_host_name.test | RUN | 0.124134 | 0.651730 | 0.746083 | 0.000907 | 0.001689 | 0.001222 |
| ip_host_name_select.test | RUN | 0.124988 | 0.642269 | 0.714825 | 0.000981 | 0.001405 | 0.001179 |
| ip_icmp.test | RUN | 0.662367 | 6.262366 | 5.085061 | 0.000968 | 0.001393 | 0.001192 |
| ip_icmp_select.test | RUN | 0.670681 | 6.377139 | 4.861304 | 0.000990 | 0.001310 | 0.001188 |
| ip_multicast.test | RUN | 0.384049 | 3.174572 | 2.763676 | 0.001110 | 0.001491 | 0.001404 |
| ip_multicast_select.test | RUN | 0.403757 | 3.098123 | 2.810882 | 0.001015 | 0.001433 | 0.001361 |
| ip_resolver_query_base.test | LINK | 0.080724 | 0.265174 | 0.307583 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.079658 | 0.259417 | 0.304039 | — | — | — |
| ip_tcp.test | RUN | 1.058550 | 9.317373 | 7.930812 | 0.001422 | 0.002094 | 0.001951 |
| ip_tcp_select.test | RUN | 1.080081 | 9.733955 | 7.839824 | 0.001275 | 0.002046 | 0.001636 |
| ip_udp.test | RUN | 0.730245 | 6.598587 | 5.513293 | 0.001285 | 0.001565 | 0.001645 |
| ip_udp_select.test | RUN | 0.717601 | 6.733381 | 5.316260 | 0.001137 | 0.001644 | 0.001453 |
| ip_unicast.test | RUN | 0.355570 | 2.885529 | 2.632554 | 0.001060 | 0.001541 | 0.001344 |
| ip_unicast_select.test | RUN | 0.363650 | 2.923342 | 2.548785 | 0.001012 | 0.001473 | 0.001420 |
| ip_v6_only.test | RUN | 0.365643 | 2.993627 | 2.672345 | 0.001083 | 0.001666 | 0.001191 |
| ip_v6_only_select.test | RUN | 0.372809 | 3.118474 | 2.591859 | 0.001025 | 0.001473 | 0.001464 |
| is_read_buffered.test | RUN | 0.246145 | 0.894524 | 1.312492 | 0.000960 | 0.001472 | 0.001141 |
| is_read_buffered_select.test | RUN | 0.251619 | 0.933850 | 1.354707 | 0.000927 | 0.001399 | 0.001130 |
| is_write_buffered.test | RUN | 0.250773 | 0.898166 | 1.271224 | 0.000988 | 0.001349 | 0.001224 |
| is_write_buffered_select.test | RUN | 0.257930 | 0.892315 | 1.303287 | 0.000962 | 0.001283 | 0.001161 |
| local_basic_endpoint.test | LINK | 0.124228 | 0.491055 | 0.661444 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.126569 | 0.487772 | 0.651191 | — | — | — |
| local_connect_pair.test | LINK | 0.340320 | 2.848853 | 2.262922 | — | — | — |
| local_connect_pair_select.test | LINK | 0.345832 | 2.866081 | 2.231631 | — | — | — |
| local_datagram_protocol.test | LINK | 0.468410 | 3.689081 | 3.214704 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.484447 | 3.687895 | 3.152910 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.486461 | 3.703265 | 3.124208 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.485655 | 3.757303 | 3.104700 | — | — | — |
| local_stream_protocol.test | LINK | 0.445032 | 3.456080 | 3.052561 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.461330 | 3.483055 | 2.992520 | — | — | — |
| placeholders.test | LINK | 0.080692 | 0.254374 | 0.323283 | — | — | — |
| placeholders_select.test | LINK | 0.076215 | 0.258630 | 0.324056 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.215525 | 0.748745 | 0.962256 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.229696 | 0.800875 | 1.155322 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.215006 | 0.735841 | 0.989252 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.221673 | 0.781899 | 1.200667 | — | — | — |
| posix_descriptor_base.test | LINK | 0.083990 | 0.270465 | 0.305362 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.084389 | 0.278383 | 0.336072 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.446325 | 3.602307 | 3.015468 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.461102 | 3.654724 | 3.086723 | — | — | — |
| prepend.test | RUN | 0.455943 | 2.953877 | 2.360601 | 0.001463 | 0.001539 | 0.001212 |
| prepend_select.test | RUN | 0.481392 | 3.030220 | 2.360232 | 0.001331 | 0.001394 | 0.001145 |
| random_access_file.test | LINK | 0.299502 | 0.662263 | 0.784448 | — | — | — |
| random_access_file_select.test | LINK | 0.304808 | 0.691592 | 0.962310 | — | — | — |
| read.test | RUN | 2.534059 | 18.313227 | 13.774233 | 0.002278 | 0.001770 | 0.002006 |
| read_select.test | RUN | 2.501584 | 18.560739 | 14.069894 | 0.001608 | 0.001878 | 0.001876 |
| read_at.test | RUN | 2.470311 | 24.363536 | 18.724234 | 0.002139 | 0.002378 | 0.002179 |
| read_at_select.test | RUN | 2.461145 | 23.879608 | 18.538979 | 0.002202 | 0.002605 | 0.001970 |
| read_until.test | RUN | 1.118223 | 7.209234 | 5.052512 | 0.001537 | 0.001428 | 0.001479 |
| read_until_select.test | RUN | 1.112232 | 7.152541 | 5.254303 | 0.001481 | 0.001650 | 0.001438 |
| readable_pipe.test | LINK | 0.531550 | 2.895042 | 2.391865 | — | — | — |
| readable_pipe_select.test | LINK | 0.554288 | 3.040102 | 2.507808 | — | — | — |
| recycling_allocator.test | RUN | 0.159326 | 0.412413 | 0.450759 | 0.001335 | 0.001204 | 0.001280 |
| recycling_allocator_select.test | RUN | 0.163066 | 0.408936 | 0.472975 | 0.001176 | 0.001157 | 0.001274 |
| redirect_disposition.test | LINK | 0.711898 | 4.064532 | 3.582181 | — | — | — |
| redirect_disposition_select.test | LINK | 0.714880 | 4.005005 | 3.646450 | — | — | — |
| redirect_error.test | LINK | 0.633903 | 3.412697 | 3.152402 | — | — | — |
| redirect_error_select.test | LINK | 0.648044 | 3.385264 | 3.184767 | — | — | — |
| registered_buffer.test | LINK | 0.151744 | 0.339454 | 0.421484 | — | — | — |
| registered_buffer_select.test | LINK | 0.157614 | 0.343858 | 0.428639 | — | — | — |
| signal_set.test | RUN | 0.512983 | 2.848264 | 2.197618 | 0.001296 | 0.001277 | 0.001453 |
| signal_set_select.test | RUN | 0.532656 | 2.973341 | 2.444102 | 0.001284 | 0.001351 | 0.001340 |
| signal_set_base.test | LINK | 0.125765 | 0.265681 | 0.303036 | — | — | — |
| signal_set_base_select.test | LINK | 0.124117 | 0.271513 | 0.306944 | — | — | — |
| socket_base.test | RUN | 0.660332 | 4.175896 | 3.359600 | 0.001558 | 0.001479 | 0.001508 |
| socket_base_select.test | RUN | 0.668724 | 4.113058 | 3.363993 | 0.001342 | 0.001364 | 0.001384 |
| spawn.test | RUN | 1.100736 | 6.967410 | 5.687338 | 0.001433 | 0.001536 | 0.001496 |
| spawn_select.test | RUN | 1.113321 | 7.038432 | 5.669126 | 0.001509 | 0.001503 | 0.001368 |
| static_thread_pool.test | RUN | 0.282293 | 0.639105 | 0.757940 | 0.001195 | 0.001337 | 0.001237 |
| static_thread_pool_select.test | RUN | 0.291224 | 0.696000 | 0.959512 | 0.001251 | 0.001332 | 0.001309 |
| steady_timer.test | LINK | 0.319001 | 0.703175 | 1.030345 | — | — | — |
| steady_timer_select.test | LINK | 0.314259 | 0.724853 | 1.057276 | — | — | — |
| strand.test | RUN | 0.711095 | 3.885846 | 3.472776 | 0.002243 | 0.002251 | 0.001912 |
| strand_select.test | RUN | 0.691691 | 3.899554 | 3.337775 | 0.001642 | 0.002250 | 0.001900 |
| stream_file.test | LINK | 0.290644 | 0.625583 | 0.750092 | — | — | — |
| stream_file_select.test | LINK | 0.300990 | 0.560677 | 0.951705 | — | — | — |
| streambuf.test | RUN | 0.169981 | 0.369905 | 0.531490 | 0.001007 | 0.001025 | 0.001281 |
| streambuf_select.test | RUN | 0.147045 | 0.366786 | 0.540620 | 0.000943 | 0.001031 | 0.001149 |
| system_timer.test | LINK | 0.440088 | 2.469868 | 2.184084 | — | — | — |
| system_timer_select.test | LINK | 0.442524 | 2.468608 | 2.011625 | — | — | — |
| system_context.test | LINK | 0.190784 | 0.420143 | 0.458341 | — | — | — |
| system_context_select.test | LINK | 0.196484 | 0.455058 | 0.598296 | — | — | — |
| system_executor.test | LINK | 0.259375 | 1.393145 | 0.940795 | — | — | — |
| system_executor_select.test | LINK | 0.263091 | 1.382556 | 1.072990 | — | — | — |
| this_coro.test | LINK | 0.072261 | 0.157053 | 0.183151 | — | — | — |
| this_coro_select.test | LINK | 0.068756 | 0.160099 | 0.182950 | — | — | — |
| thread_pool.test | RUN | 0.309069 | 1.803065 | 1.232733 | 0.001951 | 0.002001 | 0.001964 |
| thread_pool_select.test | RUN | 0.311847 | 1.861050 | 1.359815 | 0.001891 | 0.001998 | 0.002003 |
| time_traits.test | LINK | 0.165173 | 0.327201 | 0.392453 | — | — | — |
| time_traits_select.test | LINK | 0.165086 | 0.433777 | 0.388283 | — | — | — |
| ts_buffer.test | LINK | 0.153047 | 0.548821 | 0.401668 | — | — | — |
| ts_buffer_select.test | LINK | 0.152875 | 0.571371 | 0.408421 | — | — | — |
| ts_executor.test | LINK | 0.224332 | 0.795780 | 0.626248 | — | — | — |
| ts_executor_select.test | LINK | 0.231374 | 0.840744 | 0.766907 | — | — | — |
| ts_internet.test | LINK | 0.241980 | 0.862308 | 0.999534 | — | — | — |
| ts_internet_select.test | LINK | 0.246757 | 0.880660 | 1.265043 | — | — | — |
| ts_io_context.test | LINK | 0.198878 | 0.659996 | 0.506128 | — | — | — |
| ts_io_context_select.test | LINK | 0.204932 | 0.699710 | 0.957546 | — | — | — |
| ts_net.test | LINK | 0.286006 | 1.022488 | 1.534992 | — | — | — |
| ts_net_select.test | LINK | 0.293638 | 1.039586 | 1.576490 | — | — | — |
| ts_netfwd.test | LINK | 0.288469 | 1.027407 | 1.566111 | — | — | — |
| ts_netfwd_select.test | LINK | 0.292031 | 1.056663 | 1.596393 | — | — | — |
| ts_socket.test | LINK | 0.238782 | 0.805192 | 1.182499 | — | — | — |
| ts_socket_select.test | LINK | 0.238757 | 0.829779 | 1.200292 | — | — | — |
| ts_timer.test | LINK | 0.210257 | 0.726652 | 1.040027 | — | — | — |
| ts_timer_select.test | LINK | 0.211893 | 0.741927 | 1.068981 | — | — | — |
| use_awaitable.test | LINK | 0.069231 | 0.247403 | 0.289458 | — | — | — |
| use_awaitable_select.test | LINK | 0.068463 | 0.240783 | 0.283260 | — | — | — |
| wait_traits.test | LINK | 0.071658 | 0.242754 | 0.283448 | — | — | — |
| wait_traits_select.test | LINK | 0.069355 | 0.241095 | 0.288681 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.072149 | 0.245041 | 0.287375 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.069087 | 0.239139 | 0.300802 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.071384 | 0.239557 | 0.301095 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.068919 | 0.244363 | 0.315421 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.070635 | 0.240806 | 0.314774 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.069441 | 0.238716 | 0.308258 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.071568 | 0.242448 | 0.295985 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.069201 | 0.235627 | 0.305159 | — | — | — |
| windows_object_handle.test | LINK | 0.201676 | 0.663090 | 0.810684 | — | — | — |
| windows_object_handle_select.test | LINK | 0.204963 | 0.689122 | 0.996145 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.205246 | 0.693808 | 0.876260 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.214109 | 0.745422 | 1.068903 | — | — | — |
| windows_random_access_handle.test | LINK | 0.193908 | 0.663239 | 0.781231 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.203970 | 0.704581 | 0.982658 | — | — | — |
| windows_stream_handle.test | LINK | 0.200757 | 0.654044 | 0.780838 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.201040 | 0.702472 | 0.989779 | — | — | — |
| writable_pipe.test | LINK | 0.376439 | 2.934584 | 2.478160 | — | — | — |
| writable_pipe_select.test | LINK | 0.395333 | 3.092282 | 2.641682 | — | — | — |
| write.test | RUN | 2.463702 | 15.480826 | 13.749951 | 0.001956 | 0.001689 | 0.001623 |
| write_select.test | RUN | 2.515356 | 15.193332 | 13.982249 | 0.001944 | 0.001716 | 0.002000 |
| write_at.test | RUN | 2.465117 | 20.686573 | 17.216850 | 0.002218 | 0.002227 | 0.002110 |
| write_at_select.test | RUN | 2.447225 | 20.695800 | 17.588879 | 0.001916 | 0.001904 | 0.001936 |
| any_executor.test | RUN | 0.811019 | 6.806045 | 5.742168 | 0.001768 | 0.002126 | 0.002086 |
| blocking.test | RUN | 1.557450 | 8.979908 | 11.486602 | 0.003428 | 0.003448 | 0.003459 |
| blocking_adaptation.test | RUN | 0.772494 | 3.805865 | 5.059357 | 0.002016 | 0.002211 | 0.002094 |
| context_as.test | RUN | 0.437085 | 2.698665 | 1.711309 | 0.001522 | 0.001123 | 0.001560 |
| executor.test | RUN | 0.117876 | 0.254991 | 0.296427 | 0.001152 | 0.001497 | 0.001159 |
| inline_exception_handling.test | RUN | 1.430623 | 8.110083 | 10.777851 | 0.002504 | 0.002504 | 0.002502 |
| invocable_archetype.test | RUN | 0.105484 | 0.243783 | 0.290703 | 0.001298 | 0.001202 | 0.001289 |
| mapping.test | RUN | 1.569385 | 8.496142 | 11.412750 | 0.002486 | 0.002529 | 0.002604 |
| outstanding_work.test | RUN | 0.708086 | 3.663888 | 4.855011 | 0.002132 | 0.002125 | 0.002232 |
| prefer_only.test | RUN | 0.242171 | 1.445008 | 1.084758 | 0.001386 | 0.001242 | 0.001315 |
| relationship.test | RUN | 0.571146 | 3.346852 | 4.681626 | 0.001626 | 0.002204 | 0.001607 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.989×, 0.993× | 0.998× |
| clang | 0.983× | 0.976×, 0.989× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001303s | 0.001293s | 0.001285s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001265s | 0.001292s | 0.001329s | byte equality observed |
| any_completion_handler.test | 10 | 0.001029s | 0.001048s | 0.001027s | byte equality observed |
| any_completion_handler_select.test | 8 | 0.001035s | 0.001020s | 0.001023s | byte equality observed |
| any_io_executor.test | 4 | 0.001271s | 0.001276s | 0.001260s | byte equality observed |
| any_io_executor_select.test | 10 | 0.001308s | 0.001252s | 0.001262s | byte equality observed |
| append.test | 10 | 0.000989s | 0.000981s | 0.000959s | byte equality observed |
| append_select.test | 10 | 0.000951s | 0.000972s | 0.000952s | byte equality observed |
| as_tuple.test | 10 | 0.001054s | 0.001041s | 0.001039s | byte equality observed |
| as_tuple_select.test | 10 | 0.000992s | 0.000945s | 0.000935s | byte equality observed |
| bind_allocator.test | 1 | 0.001550s | 0.001439s | 0.001434s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001253s | 0.001195s | 0.001156s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000962s | 0.000946s | 0.000907s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000843s | 0.000838s | 0.000832s | byte equality observed |
| bind_executor.test | 1 | 0.001488s | 0.001546s | 0.001512s | byte equality observed |
| bind_executor_select.test | 1 | 0.001832s | 0.001797s | 0.001845s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000953s | 0.000964s | 0.000919s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000927s | 0.000916s | 0.000904s | byte equality observed |
| buffer.test | 10 | 0.000876s | 0.000882s | 0.000895s | byte equality observed |
| buffer_select.test | 10 | 0.000852s | 0.000889s | 0.000864s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001087s | 0.001089s | 0.001083s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001055s | 0.001061s | 0.001061s | byte equality observed |
| buffered_stream.test | 10 | 0.001038s | 0.001061s | 0.001032s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001038s | 0.001073s | 0.001029s | byte equality observed |
| buffered_write_stream.test | 8 | 0.001064s | 0.001041s | 0.001058s | byte equality observed |
| buffered_write_stream_select.test | 9 | 0.001036s | 0.001038s | 0.001012s | byte equality observed |
| buffers_iterator.test | 10 | 0.000831s | 0.000821s | 0.000793s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000794s | 0.000789s | 0.000769s | byte equality observed |
| cancel_after.test | 1 | 0.003051s | 0.002905s | 0.003164s | byte equality observed |
| cancel_after_select.test | 1 | 0.002607s | 0.002370s | 0.002559s | byte equality observed |
| cancel_at.test | 1 | 0.003162s | 0.003144s | 0.003374s | byte equality observed |
| cancel_at_select.test | 1 | 0.003237s | 0.002864s | 0.003093s | byte equality observed |
| co_composed.test | 10 | 0.000923s | 0.000886s | 0.000906s | byte equality observed |
| co_composed_select.test | 10 | 0.000841s | 0.000831s | 0.000827s | byte equality observed |
| compose.test | 1 | 0.001489s | 0.001547s | 0.001672s | byte equality observed |
| compose_select.test | 1 | 0.001226s | 0.001221s | 0.001224s | byte equality observed |
| composed.test | 1 | 0.001796s | 0.001735s | 0.001898s | byte equality observed |
| composed_select.test | 1 | 0.001538s | 0.001555s | 0.001421s | byte equality observed |
| config.test | 10 | 0.000966s | 0.000955s | 0.000989s | byte equality observed |
| config_select.test | 10 | 0.000949s | 0.000926s | 0.000933s | byte equality observed |
| connect_pipe.test | 10 | 0.000913s | 0.000955s | 0.000923s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000901s | 0.000906s | 0.000927s | byte equality observed |
| consign.test | 10 | 0.000912s | 0.000900s | 0.000913s | byte equality observed |
| consign_select.test | 10 | 0.000875s | 0.000874s | 0.000877s | byte equality observed |
| deadline_timer.test | 1 | 0.002172s | 0.002091s | 0.002174s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001909s | 0.001961s | 0.001947s | byte equality observed |
| deferred.test | 10 | 0.000877s | 0.000893s | 0.000888s | byte equality observed |
| deferred_select.test | 10 | 0.000787s | 0.000807s | 0.000790s | byte equality observed |
| disposition.test | 10 | 0.000810s | 0.000827s | 0.000808s | byte equality observed |
| disposition_select.test | 10 | 0.000826s | 0.000810s | 0.000796s | byte equality observed |
| error.test | 10 | 0.000795s | 0.000795s | 0.000798s | byte equality observed |
| error_select.test | 10 | 0.000804s | 0.000802s | 0.000817s | byte equality observed |
| inline_executor.test | 10 | 0.000800s | 0.000802s | 0.000793s | byte equality observed |
| inline_executor_select.test | 10 | 0.000802s | 0.000799s | 0.000807s | byte equality observed |
| inline_or_executor.test | 10 | 0.000810s | 0.000796s | 0.000804s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000818s | 0.000793s | 0.000805s | byte equality observed |
| io_context.test | 1 | 0.001851s | 0.001829s | 0.001876s | byte equality observed |
| io_context_select.test | 1 | 0.002306s | 0.002200s | 0.002290s | byte equality observed |
| io_context_strand.test | 1 | 0.002292s | 0.002250s | 0.002249s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002076s | 0.002013s | 0.002103s | byte equality observed |
| ip_host_name.test | 10 | 0.000894s | 0.000891s | 0.000869s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000801s | 0.000801s | 0.000788s | byte equality observed |
| ip_icmp.test | 10 | 0.000830s | 0.000833s | 0.000780s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000826s | 0.000832s | 0.000779s | byte equality observed |
| ip_multicast.test | 10 | 0.000908s | 0.000890s | 0.000882s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000869s | 0.000861s | 0.000867s | byte equality observed |
| ip_tcp.test | 10 | 0.001105s | 0.001119s | 0.001115s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001063s | 0.001045s | 0.001040s | byte equality observed |
| ip_udp.test | 10 | 0.000900s | 0.000898s | 0.000872s | byte equality observed |
| ip_udp_select.test | 10 | 0.000892s | 0.000888s | 0.000860s | byte equality observed |
| ip_unicast.test | 10 | 0.000855s | 0.000858s | 0.000833s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000846s | 0.000840s | 0.000810s | byte equality observed |
| ip_v6_only.test | 10 | 0.000850s | 0.000917s | 0.000829s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000841s | 0.000926s | 0.000811s | byte equality observed |
| is_read_buffered.test | 10 | 0.000815s | 0.000830s | 0.000775s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000850s | 0.000825s | 0.000780s | byte equality observed |
| is_write_buffered.test | 10 | 0.000846s | 0.000806s | 0.000797s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000843s | 0.000842s | 0.000830s | byte equality observed |
| prepend.test | 10 | 0.000901s | 0.000924s | 0.000897s | byte equality observed |
| prepend_select.test | 10 | 0.000890s | 0.000887s | 0.000890s | byte equality observed |
| read.test | 10 | 0.001242s | 0.001210s | 0.001193s | byte equality observed |
| read_at.test | 10 | 0.001446s | 0.001514s | 0.001455s | byte equality observed |
| read_at_select.test | 10 | 0.001486s | 0.001516s | 0.001467s | byte equality observed |
| read_select.test | 10 | 0.001238s | 0.001171s | 0.001213s | byte equality observed |
| read_until.test | 10 | 0.000995s | 0.001012s | 0.000988s | byte equality observed |
| read_until_select.test | 10 | 0.001009s | 0.000986s | 0.000975s | byte equality observed |
| recycling_allocator.test | 10 | 0.000821s | 0.000838s | 0.000837s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000836s | 0.000805s | 0.000861s | byte equality observed |
| signal_set.test | 10 | 0.000865s | 0.000858s | 0.000841s | byte equality observed |
| signal_set_select.test | 10 | 0.000863s | 0.000887s | 0.000856s | byte equality observed |
| socket_base.test | 10 | 0.000951s | 0.000940s | 0.000927s | byte equality observed |
| socket_base_select.test | 10 | 0.000950s | 0.000929s | 0.000909s | byte equality observed |
| spawn.test | 10 | 0.001035s | 0.000997s | 0.000993s | byte equality observed |
| spawn_select.test | 10 | 0.001026s | 0.001042s | 0.001013s | byte equality observed |
| static_thread_pool.test | 10 | 0.000842s | 0.000837s | 0.000851s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000823s | 0.000809s | 0.000777s | byte equality observed |
| strand.test | 1 | 0.001815s | 0.001906s | 0.001845s | byte equality observed |
| strand_select.test | 1 | 0.001585s | 0.001571s | 0.001520s | byte equality observed |
| streambuf.test | 10 | 0.000955s | 0.000952s | 0.000953s | byte equality observed |
| streambuf_select.test | 10 | 0.000912s | 0.000910s | 0.000872s | byte equality observed |
| thread_pool.test | 6 | 0.002126s | 0.001977s | 0.001969s | byte equality observed |
| thread_pool_select.test | 6 | 0.002028s | 0.002023s | 0.001926s | byte equality observed |
| write.test | 10 | 0.001291s | 0.001218s | 0.001221s | byte equality observed |
| write_at.test | 10 | 0.001401s | 0.001361s | 0.001327s | byte equality observed |
| write_at_select.test | 10 | 0.001418s | 0.001338s | 0.001326s | byte equality observed |
| write_select.test | 10 | 0.001278s | 0.001181s | 0.001194s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
