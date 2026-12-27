# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.593484 | 3.628834 | 2.974310 | 0.001759 | 0.002142 | 0.002037 |
| any_completion_executor_select.test | RUN | 0.625206 | 3.644566 | 3.100882 | 0.002272 | 0.001967 | 0.001720 |
| any_completion_handler.test | RUN | 0.646553 | 3.302827 | 2.708397 | 0.001783 | 0.001690 | 0.001505 |
| any_completion_handler_select.test | RUN | 0.654691 | 3.375057 | 2.946711 | 0.001667 | 0.001772 | 0.001489 |
| any_io_executor.test | RUN | 0.643892 | 3.892155 | 3.289953 | 0.001798 | 0.001907 | 0.001999 |
| any_io_executor_select.test | RUN | 0.667541 | 3.868074 | 3.390583 | 0.001739 | 0.002075 | 0.001546 |
| append.test | RUN | 0.553231 | 3.080553 | 2.451824 | 0.001308 | 0.001621 | 0.001435 |
| append_select.test | RUN | 0.566973 | 3.167310 | 2.472124 | 0.001560 | 0.001681 | 0.001277 |
| as_tuple.test | RUN | 0.727882 | 3.818794 | 3.421006 | 0.001243 | 0.001532 | 0.001563 |
| as_tuple_select.test | RUN | 0.721866 | 3.764786 | 3.398182 | 0.001490 | 0.001491 | 0.001310 |
| associated_allocator.test | LINK | 0.143621 | 0.313038 | 0.360902 | — | — | — |
| associated_allocator_select.test | LINK | 0.146704 | 0.309633 | 0.364287 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.156642 | 0.336023 | 0.387622 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.161902 | 0.344074 | 0.392628 | — | — | — |
| associated_executor.test | LINK | 0.226225 | 0.586801 | 0.640555 | — | — | — |
| associated_executor_select.test | LINK | 0.225751 | 0.589774 | 0.647090 | — | — | — |
| associated_immediate_executor.test | LINK | 0.211470 | 0.543935 | 0.582783 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.216231 | 0.551257 | 0.595687 | — | — | — |
| associator.test | LINK | 0.111913 | 0.250858 | 0.295397 | — | — | — |
| associator_select.test | LINK | 0.106545 | 0.260566 | 0.298619 | — | — | — |
| awaitable.test | LINK | 0.110131 | 0.255114 | 0.302306 | — | — | — |
| awaitable_select.test | LINK | 0.118937 | 0.254762 | 0.300017 | — | — | — |
| basic_datagram_socket.test | LINK | 0.359904 | 0.818943 | 1.128100 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.367765 | 0.837399 | 1.155467 | — | — | — |
| basic_deadline_timer.test | LINK | 0.429132 | 0.965917 | 1.306494 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.443257 | 0.990468 | 1.328757 | — | — | — |
| basic_file.test | LINK | 0.115066 | 0.253567 | 0.299292 | — | — | — |
| basic_file_select.test | LINK | 0.113376 | 0.259368 | 0.297601 | — | — | — |
| basic_random_access_file.test | LINK | 0.119168 | 0.261625 | 0.311553 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.117593 | 0.257870 | 0.309105 | — | — | — |
| basic_raw_socket.test | LINK | 0.365204 | 0.825453 | 1.157150 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.365221 | 0.863435 | 1.186949 | — | — | — |
| basic_readable_pipe.test | LINK | 0.342895 | 0.784384 | 0.982969 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.380049 | 0.831099 | 1.190436 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.356703 | 0.827670 | 1.113159 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.376016 | 0.840771 | 1.133317 | — | — | — |
| basic_signal_set.test | LINK | 0.341460 | 0.754495 | 0.878163 | — | — | — |
| basic_signal_set_select.test | LINK | 0.358259 | 0.796987 | 1.081304 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.363650 | 0.771696 | 1.140595 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.369962 | 0.794109 | 1.160701 | — | — | — |
| basic_stream_file.test | LINK | 0.112430 | 0.265410 | 0.295979 | — | — | — |
| basic_stream_file_select.test | LINK | 0.115276 | 0.265212 | 0.292820 | — | — | — |
| basic_stream_socket.test | LINK | 0.364676 | 0.795886 | 1.115945 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.378670 | 0.860257 | 1.127732 | — | — | — |
| basic_streambuf.test | LINK | 0.182406 | 0.372782 | 0.438348 | — | — | — |
| basic_streambuf_select.test | LINK | 0.176514 | 0.372431 | 0.438487 | — | — | — |
| basic_waitable_timer.test | LINK | 0.332727 | 0.774344 | 1.042161 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.339320 | 0.798454 | 1.047003 | — | — | — |
| basic_writable_pipe.test | LINK | 0.349452 | 0.781870 | 0.956575 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.371123 | 0.847920 | 1.150431 | — | — | — |
| bind_allocator.test | RUN | 0.594842 | 3.259516 | 2.623451 | 0.002012 | 0.001907 | 0.001560 |
| bind_allocator_select.test | RUN | 0.595895 | 3.235330 | 2.608985 | 0.001484 | 0.001679 | 0.001646 |
| bind_cancellation_slot.test | RUN | 0.608129 | 3.210739 | 2.660894 | 0.001007 | 0.001368 | 0.001062 |
| bind_cancellation_slot_select.test | RUN | 0.573637 | 3.153784 | 2.566828 | 0.001101 | 0.001089 | 0.000966 |
| bind_executor.test | RUN | 0.411961 | 2.190364 | 1.673541 | 0.001765 | 0.001799 | 0.001730 |
| bind_executor_select.test | RUN | 0.415185 | 2.182834 | 1.659628 | 0.001586 | 0.001748 | 0.001446 |
| bind_immediate_executor.test | RUN | 0.310962 | 1.795630 | 1.059331 | 0.001035 | 0.001003 | 0.001042 |
| bind_immediate_executor_select.test | RUN | 0.325388 | 1.748769 | 1.163797 | 0.001017 | 0.001128 | 0.000915 |
| buffer.test | RUN | 0.198653 | 0.744807 | 0.629969 | 0.001001 | 0.000936 | 0.000910 |
| buffer_select.test | RUN | 0.197003 | 0.743836 | 0.627239 | 0.000974 | 0.000991 | 0.000881 |
| buffer_registration.test | LINK | 0.144928 | 0.354793 | 0.365203 | — | — | — |
| buffer_registration_select.test | LINK | 0.144141 | 0.353933 | 0.364033 | — | — | — |
| buffered_read_stream.test | RUN | 0.703199 | 4.978770 | 3.783460 | 0.001355 | 0.001854 | 0.001614 |
| buffered_read_stream_select.test | RUN | 0.709866 | 4.832322 | 3.729290 | 0.001204 | 0.001994 | 0.001717 |
| buffered_stream.test | RUN | 1.013147 | 7.703667 | 6.752114 | 0.001952 | 0.001891 | 0.001485 |
| buffered_stream_select.test | RUN | 1.075423 | 7.673983 | 6.484319 | 0.001873 | 0.001876 | 0.001553 |
| buffered_write_stream.test | RUN | 1.201380 | 6.680400 | 5.790244 | 0.001935 | 0.001990 | 0.001706 |
| buffered_write_stream_select.test | RUN | 1.219048 | 6.778074 | 5.527717 | 0.001954 | 0.001736 | 0.001708 |
| buffers_iterator.test | RUN | 0.303700 | 0.596655 | 0.901310 | 0.001346 | 0.001356 | 0.001164 |
| buffers_iterator_select.test | RUN | 0.291638 | 0.594788 | 0.890950 | 0.001404 | 0.001245 | 0.000951 |
| cancel_after.test | RUN | 0.945659 | 5.215131 | 4.209699 | 0.003365 | 0.003544 | 0.002829 |
| cancel_after_select.test | RUN | 0.948079 | 5.128035 | 4.189728 | 0.002930 | 0.003017 | 0.003288 |
| cancel_at.test | RUN | 0.869530 | 4.554157 | 4.127047 | 0.002878 | 0.002917 | 0.003090 |
| cancel_at_select.test | RUN | 0.818730 | 4.474153 | 4.078868 | 0.002876 | 0.002955 | 0.002596 |
| cancellation_signal.test | LINK | 0.104413 | 0.214532 | 0.252819 | — | — | — |
| cancellation_signal_select.test | LINK | 0.104006 | 0.215256 | 0.248857 | — | — | — |
| cancellation_state.test | LINK | 0.138055 | 0.213030 | 0.383185 | — | — | — |
| cancellation_state_select.test | LINK | 0.150479 | 0.218344 | 0.380441 | — | — | — |
| cancellation_type.test | LINK | 0.076787 | 0.171471 | 0.305718 | — | — | — |
| cancellation_type_select.test | LINK | 0.113794 | 0.170660 | 0.300032 | — | — | — |
| co_composed.test | RUN | 0.115422 | 0.170564 | 0.300423 | 0.001133 | 0.001022 | 0.001085 |
| co_composed_select.test | RUN | 0.111543 | 0.172380 | 0.296523 | 0.001325 | 0.001562 | 0.001218 |
| co_spawn.test | LINK | 0.110906 | 0.179252 | 0.295819 | — | — | — |
| co_spawn_select.test | LINK | 0.114979 | 0.247281 | 0.293479 | — | — | — |
| completion_condition.test | LINK | 0.146595 | 0.396206 | 0.409213 | — | — | — |
| completion_condition_select.test | LINK | 0.146464 | 0.391001 | 0.403976 | — | — | — |
| compose.test | RUN | 0.726414 | 3.985868 | 3.405172 | 0.001742 | 0.002200 | 0.001792 |
| compose_select.test | RUN | 0.731432 | 3.884253 | 3.362153 | 0.001462 | 0.002075 | 0.001722 |
| composed.test | RUN | 0.711831 | 3.876072 | 3.269674 | 0.001593 | 0.001460 | 0.001401 |
| composed_select.test | RUN | 0.717275 | 3.849903 | 3.250063 | 0.001340 | 0.001602 | 0.001454 |
| config.test | RUN | 0.322815 | 2.457723 | 1.441844 | 0.001356 | 0.001431 | 0.001400 |
| config_select.test | RUN | 0.386067 | 2.607978 | 1.598853 | 0.001387 | 0.001444 | 0.001438 |
| connect.test | LINK | 1.296806 | 8.411901 | 7.039243 | — | — | — |
| connect_select.test | LINK | 1.303240 | 8.409170 | 7.149686 | — | — | — |
| connect_pipe.test | RUN | 0.634613 | 3.173683 | 2.608475 | 0.001495 | 0.001623 | 0.001607 |
| connect_pipe_select.test | RUN | 0.643960 | 3.317290 | 2.775488 | 0.001332 | 0.001634 | 0.001368 |
| consign.test | RUN | 0.535027 | 3.125826 | 2.436155 | 0.001339 | 0.001484 | 0.001525 |
| consign_select.test | RUN | 0.537227 | 3.204811 | 2.350906 | 0.001394 | 0.001411 | 0.001250 |
| coroutine.test | LINK | 0.117113 | 0.303532 | 0.334155 | — | — | — |
| coroutine_select.test | LINK | 0.124619 | 0.303590 | 0.320923 | — | — | — |
| deadline_timer.test | RUN | 0.790617 | 4.042488 | 3.425898 | 0.002910 | 0.003286 | 0.003146 |
| deadline_timer_select.test | RUN | 0.788170 | 3.983672 | 3.405079 | 0.002206 | 0.002639 | 0.002467 |
| deferred.test | RUN | 0.124028 | 0.281768 | 0.318782 | 0.001320 | 0.001489 | 0.001111 |
| deferred_select.test | RUN | 0.129981 | 0.284138 | 0.319218 | 0.001170 | 0.001454 | 0.001330 |
| detached.test | LINK | 0.142710 | 0.311748 | 0.361088 | — | — | — |
| detached_select.test | LINK | 0.144184 | 0.312405 | 0.360724 | — | — | — |
| disposition.test | RUN | 0.202095 | 0.753698 | 0.665477 | 0.000994 | 0.001358 | 0.001317 |
| disposition_select.test | RUN | 0.153067 | 0.749097 | 0.663636 | 0.000927 | 0.001382 | 0.001217 |
| error.test | RUN | 0.122548 | 0.730843 | 0.594217 | 0.001046 | 0.001277 | 0.001268 |
| error_select.test | RUN | 0.121190 | 0.721307 | 0.589534 | 0.000940 | 0.001257 | 0.001146 |
| file_base.test | LINK | 0.156932 | 0.583293 | 0.658900 | — | — | — |
| file_base_select.test | LINK | 0.155387 | 0.587943 | 0.657129 | — | — | — |
| fwd_first.test | LINK | 0.357816 | 0.856256 | 1.191150 | — | — | — |
| fwd_last.test | LINK | 0.357405 | 0.846935 | 1.184401 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.130063 | 0.336513 | 0.419174 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.132247 | 0.333839 | 0.413936 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.565922 | 3.160229 | 2.479530 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.561338 | 3.263079 | 2.448362 | — | — | — |
| generic_raw_protocol.test | LINK | 0.579456 | 3.161170 | 2.496383 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.572361 | 3.246399 | 2.457858 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.524460 | 2.684443 | 2.125384 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.512494 | 2.702449 | 2.146079 | — | — | — |
| generic_stream_protocol.test | LINK | 0.547398 | 2.891002 | 2.271424 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.539796 | 2.945335 | 2.260575 | — | — | — |
| high_resolution_timer.test | LINK | 0.226584 | 0.511933 | 0.662665 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.229151 | 0.519590 | 0.680831 | — | — | — |
| immediate.test | LINK | 0.154723 | 0.375952 | 0.402921 | — | — | — |
| immediate_select.test | LINK | 0.150004 | 0.391072 | 0.400626 | — | — | — |
| inline_executor.test | RUN | 0.191710 | 0.602058 | 0.605164 | 0.000974 | 0.001025 | 0.001053 |
| inline_executor_select.test | RUN | 0.192568 | 0.613497 | 0.603950 | 0.001040 | 0.001072 | 0.000952 |
| inline_or_executor.test | RUN | 0.323922 | 1.866836 | 1.220908 | 0.001031 | 0.001089 | 0.000980 |
| inline_or_executor_select.test | RUN | 0.331664 | 1.932827 | 1.322347 | 0.001045 | 0.001069 | 0.000988 |
| io_context.test | RUN | 0.483867 | 2.851271 | 2.150750 | 0.001895 | 0.002172 | 0.002069 |
| io_context_select.test | RUN | 0.488961 | 2.792002 | 2.141518 | 0.001622 | 0.002059 | 0.001760 |
| io_context_strand.test | RUN | 0.435795 | 2.457219 | 1.873707 | 0.001839 | 0.001875 | 0.001949 |
| io_context_strand_select.test | RUN | 0.440204 | 2.437616 | 1.858289 | 0.001593 | 0.002031 | 0.001795 |
| ip_address.test | LINK | 0.157597 | 0.550251 | 0.539976 | — | — | — |
| ip_address_select.test | LINK | 0.160340 | 0.557104 | 0.532553 | — | — | — |
| ip_address_v4.test | LINK | 0.165783 | 0.578106 | 0.743584 | — | — | — |
| ip_address_v4_select.test | LINK | 0.164242 | 0.575787 | 0.727183 | — | — | — |
| ip_address_v6.test | LINK | 0.209950 | 0.762696 | 1.150713 | — | — | — |
| ip_address_v6_select.test | LINK | 0.206288 | 0.754408 | 1.125832 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.146234 | 0.357247 | 0.725429 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.140544 | 0.352657 | 0.715193 | — | — | — |
| ip_basic_resolver.test | LINK | 0.235880 | 0.510820 | 1.064856 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.227351 | 0.525459 | 1.098873 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.074638 | 0.167388 | 0.292080 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.072940 | 0.165042 | 0.289179 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.135373 | 0.345219 | 0.688295 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.134043 | 0.342240 | 0.685391 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.133943 | 0.330289 | 0.672347 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.134079 | 0.331347 | 0.676009 | — | — | — |
| ip_host_name.test | RUN | 0.140184 | 0.463857 | 0.762580 | 0.001000 | 0.001459 | 0.001306 |
| ip_host_name_select.test | RUN | 0.140258 | 0.685557 | 0.771123 | 0.000886 | 0.001603 | 0.001181 |
| ip_icmp.test | RUN | 0.729481 | 6.498066 | 5.100269 | 0.000999 | 0.001506 | 0.001242 |
| ip_icmp_select.test | RUN | 0.723261 | 6.551076 | 5.011113 | 0.000992 | 0.001471 | 0.001128 |
| ip_multicast.test | RUN | 0.409600 | 3.247677 | 2.822436 | 0.001122 | 0.001340 | 0.001257 |
| ip_multicast_select.test | RUN | 0.414194 | 3.226832 | 2.810687 | 0.001107 | 0.001387 | 0.001387 |
| ip_resolver_query_base.test | LINK | 0.088299 | 0.269302 | 0.318777 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.088508 | 0.270367 | 0.319203 | — | — | — |
| ip_tcp.test | RUN | 1.097990 | 9.943542 | 7.914578 | 0.001393 | 0.002080 | 0.001960 |
| ip_tcp_select.test | RUN | 1.091806 | 10.405057 | 7.732393 | 0.001365 | 0.002070 | 0.001885 |
| ip_udp.test | RUN | 0.766443 | 7.132881 | 5.396555 | 0.001120 | 0.001868 | 0.001568 |
| ip_udp_select.test | RUN | 0.756617 | 7.229239 | 5.313290 | 0.001156 | 0.001806 | 0.001352 |
| ip_unicast.test | RUN | 0.366958 | 3.021627 | 2.475484 | 0.001098 | 0.001487 | 0.001430 |
| ip_unicast_select.test | RUN | 0.377961 | 3.039315 | 2.439685 | 0.001026 | 0.001677 | 0.001300 |
| ip_v6_only.test | RUN | 0.388078 | 3.101359 | 2.554717 | 0.001059 | 0.001566 | 0.001608 |
| ip_v6_only_select.test | RUN | 0.402840 | 3.188669 | 2.567300 | 0.001052 | 0.001640 | 0.001556 |
| is_read_buffered.test | RUN | 0.270016 | 0.918441 | 1.333060 | 0.000952 | 0.001508 | 0.001176 |
| is_read_buffered_select.test | RUN | 0.272553 | 0.943726 | 1.341922 | 0.000983 | 0.001252 | 0.001111 |
| is_write_buffered.test | RUN | 0.269103 | 0.946202 | 1.341926 | 0.000991 | 0.001255 | 0.001385 |
| is_write_buffered_select.test | RUN | 0.274046 | 0.970640 | 1.384569 | 0.000947 | 0.001218 | 0.001233 |
| local_basic_endpoint.test | LINK | 0.132975 | 0.516100 | 0.724839 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.134841 | 0.513240 | 0.704644 | — | — | — |
| local_connect_pair.test | LINK | 0.362910 | 3.010067 | 2.409671 | — | — | — |
| local_connect_pair_select.test | LINK | 0.366899 | 3.009468 | 2.345356 | — | — | — |
| local_datagram_protocol.test | LINK | 0.497847 | 3.957098 | 3.356558 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.503064 | 4.026403 | 3.344167 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.505980 | 3.948754 | 3.412694 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.506382 | 3.987439 | 3.412986 | — | — | — |
| local_stream_protocol.test | LINK | 0.458576 | 3.697911 | 3.237250 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.466375 | 3.710039 | 3.234410 | — | — | — |
| placeholders.test | LINK | 0.085228 | 0.278897 | 0.342604 | — | — | — |
| placeholders_select.test | LINK | 0.082869 | 0.272607 | 0.336687 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.231889 | 0.768213 | 1.017958 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.236918 | 0.817551 | 1.214022 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.229969 | 0.776533 | 0.991327 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.236922 | 0.819704 | 1.221876 | — | — | — |
| posix_descriptor_base.test | LINK | 0.094108 | 0.279431 | 0.342497 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.110959 | 0.292163 | 0.330214 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.699380 | 3.784923 | 3.117223 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.699573 | 3.838905 | 3.195851 | — | — | — |
| prepend.test | RUN | 0.533949 | 3.073121 | 2.474874 | 0.001354 | 0.001616 | 0.001436 |
| prepend_select.test | RUN | 0.537901 | 3.108998 | 2.454078 | 0.001449 | 0.001213 | 0.001336 |
| random_access_file.test | LINK | 0.323310 | 0.703959 | 0.820166 | — | — | — |
| random_access_file_select.test | LINK | 0.322920 | 0.740392 | 1.027373 | — | — | — |
| read.test | RUN | 2.638223 | 19.548979 | 14.842960 | 0.001851 | 0.001820 | 0.001935 |
| read_select.test | RUN | 2.642591 | 19.262792 | 14.981724 | 0.001810 | 0.001934 | 0.002138 |
| read_at.test | RUN | 2.596199 | 25.147820 | 20.033391 | 0.002256 | 0.002504 | 0.002438 |
| read_at_select.test | RUN | 2.602396 | 25.264959 | 20.162208 | 0.002306 | 0.002606 | 0.002183 |
| read_until.test | RUN | 1.134453 | 7.403802 | 5.424375 | 0.001559 | 0.001438 | 0.001636 |
| read_until_select.test | RUN | 1.141836 | 7.518495 | 5.674181 | 0.001488 | 0.001389 | 0.001728 |
| readable_pipe.test | LINK | 0.543411 | 3.068303 | 2.487460 | — | — | — |
| readable_pipe_select.test | LINK | 0.563727 | 3.215214 | 2.654457 | — | — | — |
| recycling_allocator.test | RUN | 0.170827 | 0.425610 | 0.489734 | 0.001401 | 0.001324 | 0.001528 |
| recycling_allocator_select.test | RUN | 0.168827 | 0.445260 | 0.489709 | 0.001223 | 0.001354 | 0.001378 |
| redirect_disposition.test | LINK | 0.752993 | 4.325816 | 3.861979 | — | — | — |
| redirect_disposition_select.test | LINK | 0.762868 | 4.205636 | 3.846903 | — | — | — |
| redirect_error.test | LINK | 0.679076 | 3.566386 | 3.370164 | — | — | — |
| redirect_error_select.test | LINK | 0.686171 | 3.555114 | 3.384240 | — | — | — |
| registered_buffer.test | LINK | 0.166909 | 0.349567 | 0.448137 | — | — | — |
| registered_buffer_select.test | LINK | 0.164814 | 0.354224 | 0.458648 | — | — | — |
| signal_set.test | RUN | 0.551500 | 3.050247 | 2.396173 | 0.001465 | 0.001267 | 0.001442 |
| signal_set_select.test | RUN | 0.581782 | 3.153358 | 2.644287 | 0.001317 | 0.001327 | 0.001499 |
| signal_set_base.test | LINK | 0.130704 | 0.281299 | 0.330544 | — | — | — |
| signal_set_base_select.test | LINK | 0.128277 | 0.279493 | 0.325634 | — | — | — |
| socket_base.test | RUN | 0.721948 | 4.406340 | 3.625675 | 0.001362 | 0.001432 | 0.001710 |
| socket_base_select.test | RUN | 0.714295 | 4.320558 | 3.630990 | 0.001364 | 0.001084 | 0.001428 |
| spawn.test | RUN | 1.172506 | 7.407350 | 6.307476 | 0.001610 | 0.001585 | 0.001622 |
| spawn_select.test | RUN | 1.176661 | 7.392798 | 6.310433 | 0.001487 | 0.001771 | 0.001578 |
| static_thread_pool.test | RUN | 0.300631 | 0.680163 | 0.811490 | 0.001357 | 0.001341 | 0.001577 |
| static_thread_pool_select.test | RUN | 0.314145 | 0.703524 | 1.024206 | 0.001236 | 0.001401 | 0.001261 |
| steady_timer.test | LINK | 0.330575 | 0.746466 | 1.148186 | — | — | — |
| steady_timer_select.test | LINK | 0.336088 | 0.765661 | 1.181593 | — | — | — |
| strand.test | RUN | 0.729338 | 4.174248 | 3.701136 | 0.002107 | 0.002352 | 0.002382 |
| strand_select.test | RUN | 0.739511 | 4.108336 | 3.732483 | 0.001644 | 0.001908 | 0.001886 |
| stream_file.test | LINK | 0.310695 | 0.696302 | 0.856907 | — | — | — |
| stream_file_select.test | LINK | 0.323649 | 0.709145 | 1.073987 | — | — | — |
| streambuf.test | RUN | 0.161565 | 0.386036 | 0.580651 | 0.000927 | 0.001001 | 0.000922 |
| streambuf_select.test | RUN | 0.158007 | 0.384483 | 0.578511 | 0.000942 | 0.000968 | 0.000958 |
| system_timer.test | LINK | 0.466004 | 2.644527 | 2.211217 | — | — | — |
| system_timer_select.test | LINK | 0.478123 | 2.604602 | 2.139140 | — | — | — |
| system_context.test | LINK | 0.198612 | 0.445010 | 0.503615 | — | — | — |
| system_context_select.test | LINK | 0.205544 | 0.469375 | 0.626028 | — | — | — |
| system_executor.test | LINK | 0.272242 | 1.486425 | 1.015831 | — | — | — |
| system_executor_select.test | LINK | 0.282869 | 1.443739 | 1.128768 | — | — | — |
| this_coro.test | LINK | 0.075423 | 0.166519 | 0.197767 | — | — | — |
| this_coro_select.test | LINK | 0.075599 | 0.166854 | 0.199160 | — | — | — |
| thread_pool.test | RUN | 0.330785 | 1.878866 | 1.316254 | 0.001902 | 0.001908 | 0.002044 |
| thread_pool_select.test | RUN | 0.340349 | 1.885406 | 1.414782 | 0.001892 | 0.002008 | 0.001942 |
| time_traits.test | LINK | 0.170103 | 0.450583 | 0.403676 | — | — | — |
| time_traits_select.test | LINK | 0.167250 | 0.506635 | 0.403704 | — | — | — |
| ts_buffer.test | LINK | 0.163403 | 0.585906 | 0.417843 | — | — | — |
| ts_buffer_select.test | LINK | 0.162990 | 0.580458 | 0.425348 | — | — | — |
| ts_executor.test | LINK | 0.238139 | 0.822401 | 0.717716 | — | — | — |
| ts_executor_select.test | LINK | 0.248813 | 0.865523 | 0.893336 | — | — | — |
| ts_internet.test | LINK | 0.257122 | 0.904512 | 1.235194 | — | — | — |
| ts_internet_select.test | LINK | 0.260381 | 0.915924 | 1.345769 | — | — | — |
| ts_io_context.test | LINK | 0.208471 | 0.669515 | 0.822219 | — | — | — |
| ts_io_context_select.test | LINK | 0.215314 | 0.709090 | 1.024708 | — | — | — |
| ts_net.test | LINK | 0.317716 | 1.077801 | 1.647319 | — | — | — |
| ts_net_select.test | LINK | 0.314260 | 1.102892 | 1.672837 | — | — | — |
| ts_netfwd.test | LINK | 0.317371 | 1.088053 | 1.629975 | — | — | — |
| ts_netfwd_select.test | LINK | 0.318891 | 1.110439 | 1.661495 | — | — | — |
| ts_socket.test | LINK | 0.257580 | 0.847710 | 1.237393 | — | — | — |
| ts_socket_select.test | LINK | 0.260792 | 0.872852 | 1.273819 | — | — | — |
| ts_timer.test | LINK | 0.228206 | 0.773504 | 1.070318 | — | — | — |
| ts_timer_select.test | LINK | 0.228581 | 0.783843 | 1.106761 | — | — | — |
| use_awaitable.test | LINK | 0.075248 | 0.254884 | 0.299047 | — | — | — |
| use_awaitable_select.test | LINK | 0.076253 | 0.263625 | 0.307676 | — | — | — |
| wait_traits.test | LINK | 0.077039 | 0.260238 | 0.296037 | — | — | — |
| wait_traits_select.test | LINK | 0.076406 | 0.256721 | 0.309090 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.076707 | 0.260662 | 0.303469 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.077562 | 0.254606 | 0.313640 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.077727 | 0.252468 | 0.312619 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.076653 | 0.251078 | 0.306029 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.076485 | 0.252453 | 0.308568 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.075339 | 0.249261 | 0.304179 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.077968 | 0.250813 | 0.304884 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.077988 | 0.244228 | 0.303748 | — | — | — |
| windows_object_handle.test | LINK | 0.215268 | 0.693526 | 0.827747 | — | — | — |
| windows_object_handle_select.test | LINK | 0.223628 | 0.729059 | 1.030404 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.219916 | 0.729397 | 0.902361 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.228571 | 0.772828 | 1.100643 | — | — | — |
| windows_random_access_handle.test | LINK | 0.209228 | 0.686481 | 0.822778 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.216146 | 0.736024 | 1.044654 | — | — | — |
| windows_stream_handle.test | LINK | 0.211639 | 0.707437 | 0.814560 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.218538 | 0.737553 | 1.024560 | — | — | — |
| writable_pipe.test | LINK | 0.573312 | 3.078006 | 2.627239 | — | — | — |
| writable_pipe_select.test | LINK | 0.595521 | 3.198113 | 2.765893 | — | — | — |
| write.test | RUN | 2.620032 | 16.001921 | 14.636587 | 0.002178 | 0.001668 | 0.002265 |
| write_select.test | RUN | 2.637699 | 15.906088 | 14.855942 | 0.001910 | 0.002032 | 0.002210 |
| write_at.test | RUN | 2.583906 | 21.406411 | 18.665028 | 0.002380 | 0.001868 | 0.002232 |
| write_at_select.test | RUN | 2.611599 | 21.292374 | 18.772200 | 0.002345 | 0.002198 | 0.002280 |
| any_executor.test | RUN | 0.872677 | 7.204361 | 6.123133 | 0.001994 | 0.001681 | 0.002124 |
| blocking.test | RUN | 1.676408 | 9.434131 | 12.129751 | 0.003603 | 0.003486 | 0.003811 |
| blocking_adaptation.test | RUN | 0.836699 | 3.957013 | 5.455381 | 0.002254 | 0.002500 | 0.002304 |
| context_as.test | RUN | 0.475866 | 2.763263 | 1.871022 | 0.001089 | 0.001525 | 0.001711 |
| executor.test | RUN | 0.116326 | 0.261549 | 0.331815 | 0.001210 | 0.001266 | 0.001504 |
| inline_exception_handling.test | RUN | 1.637816 | 8.318480 | 12.017468 | 0.002508 | 0.002595 | 0.002763 |
| invocable_archetype.test | RUN | 0.113531 | 0.246845 | 0.313331 | 0.001188 | 0.001414 | 0.001384 |
| mapping.test | RUN | 1.576044 | 9.020585 | 12.090333 | 0.002571 | 0.002647 | 0.002658 |
| outstanding_work.test | RUN | 0.767060 | 3.649220 | 5.130653 | 0.002136 | 0.002433 | 0.002418 |
| prefer_only.test | RUN | 0.264834 | 1.453359 | 1.145934 | 0.001416 | 0.001329 | 0.001539 |
| relationship.test | RUN | 0.594619 | 3.725368 | 4.687229 | 0.002264 | 0.002428 | 0.001677 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.017× | 1.013×, 1.020× | 0.997× |
| clang | 0.992× | 1.005×, 0.978× | 0.986× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001266s | 0.001302s | 0.001220s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001238s | 0.001256s | 0.001278s | byte equality observed |
| any_completion_handler.test | 10 | 0.001014s | 0.001022s | 0.001015s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001007s | 0.000998s | 0.001023s | byte equality observed |
| any_io_executor.test | 7 | 0.001253s | 0.001253s | 0.001216s | byte equality observed |
| any_io_executor_select.test | 7 | 0.001249s | 0.001248s | 0.001215s | byte equality observed |
| append.test | 10 | 0.000962s | 0.000965s | 0.000969s | byte equality observed |
| append_select.test | 10 | 0.000942s | 0.000927s | 0.000929s | byte equality observed |
| as_tuple.test | 10 | 0.001002s | 0.001013s | 0.001022s | byte equality observed |
| as_tuple_select.test | 10 | 0.000944s | 0.000933s | 0.000954s | byte equality observed |
| bind_allocator.test | 1 | 0.001480s | 0.001442s | 0.001465s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001163s | 0.001267s | 0.001151s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000950s | 0.000928s | 0.000931s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000844s | 0.000808s | 0.000839s | byte equality observed |
| bind_executor.test | 1 | 0.001409s | 0.001499s | 0.001464s | byte equality observed |
| bind_executor_select.test | 1 | 0.001697s | 0.001727s | 0.001683s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000938s | 0.000938s | 0.000955s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000892s | 0.000885s | 0.000890s | byte equality observed |
| buffer.test | 10 | 0.000813s | 0.000825s | 0.000838s | byte equality observed |
| buffer_select.test | 10 | 0.000834s | 0.000828s | 0.000842s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001056s | 0.001040s | 0.001079s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001023s | 0.001020s | 0.001051s | byte equality observed |
| buffered_stream.test | 10 | 0.001045s | 0.001039s | 0.001054s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001017s | 0.001013s | 0.001045s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001038s | 0.001044s | 0.001056s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001020s | 0.001053s | 0.001015s | byte equality observed |
| buffers_iterator.test | 10 | 0.000823s | 0.000819s | 0.000843s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000782s | 0.000792s | 0.000806s | byte equality observed |
| cancel_after.test | 1 | 0.002720s | 0.003105s | 0.002860s | byte equality observed |
| cancel_after_select.test | 1 | 0.002292s | 0.002481s | 0.002156s | byte equality observed |
| cancel_at.test | 1 | 0.002957s | 0.003156s | 0.003148s | byte equality observed |
| cancel_at_select.test | 1 | 0.002780s | 0.002974s | 0.002869s | byte equality observed |
| co_composed.test | 10 | 0.000915s | 0.000879s | 0.000902s | byte equality observed |
| co_composed_select.test | 10 | 0.000839s | 0.000833s | 0.000853s | byte equality observed |
| compose.test | 1 | 0.001448s | 0.001584s | 0.001425s | byte equality observed |
| compose_select.test | 1 | 0.001227s | 0.001235s | 0.001198s | byte equality observed |
| composed.test | 1 | 0.001682s | 0.001788s | 0.001750s | byte equality observed |
| composed_select.test | 1 | 0.001463s | 0.001396s | 0.001322s | byte equality observed |
| config.test | 10 | 0.000963s | 0.000940s | 0.000948s | byte equality observed |
| config_select.test | 10 | 0.000936s | 0.000921s | 0.000898s | byte equality observed |
| connect_pipe.test | 10 | 0.000904s | 0.000905s | 0.000920s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000907s | 0.000859s | 0.000884s | byte equality observed |
| consign.test | 10 | 0.000889s | 0.000906s | 0.000888s | byte equality observed |
| consign_select.test | 10 | 0.000852s | 0.000884s | 0.000859s | byte equality observed |
| deadline_timer.test | 1 | 0.002079s | 0.002064s | 0.002079s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001870s | 0.001943s | 0.001880s | byte equality observed |
| deferred.test | 10 | 0.000869s | 0.000850s | 0.000876s | byte equality observed |
| deferred_select.test | 10 | 0.000773s | 0.000746s | 0.000774s | byte equality observed |
| disposition.test | 10 | 0.000803s | 0.000784s | 0.000802s | byte equality observed |
| disposition_select.test | 10 | 0.000810s | 0.000795s | 0.000805s | byte equality observed |
| error.test | 10 | 0.000803s | 0.000780s | 0.000797s | byte equality observed |
| error_select.test | 10 | 0.000787s | 0.000777s | 0.000789s | byte equality observed |
| inline_executor.test | 10 | 0.000803s | 0.000790s | 0.000797s | byte equality observed |
| inline_executor_select.test | 10 | 0.000807s | 0.000791s | 0.000777s | byte equality observed |
| inline_or_executor.test | 10 | 0.000814s | 0.000825s | 0.000775s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000812s | 0.000819s | 0.000780s | byte equality observed |
| io_context.test | 1 | 0.001747s | 0.001755s | 0.001801s | byte equality observed |
| io_context_select.test | 1 | 0.002105s | 0.002015s | 0.002190s | byte equality observed |
| io_context_strand.test | 1 | 0.002160s | 0.002102s | 0.002188s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001906s | 0.001916s | 0.001888s | byte equality observed |
| ip_host_name.test | 10 | 0.000865s | 0.000880s | 0.000855s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000775s | 0.000769s | 0.000775s | byte equality observed |
| ip_icmp.test | 10 | 0.000812s | 0.000812s | 0.000792s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000821s | 0.000800s | 0.000797s | byte equality observed |
| ip_multicast.test | 10 | 0.000880s | 0.000857s | 0.000882s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000857s | 0.000837s | 0.000841s | byte equality observed |
| ip_tcp.test | 10 | 0.001099s | 0.001060s | 0.001080s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001043s | 0.001037s | 0.001038s | byte equality observed |
| ip_udp.test | 10 | 0.000858s | 0.000893s | 0.000890s | byte equality observed |
| ip_udp_select.test | 10 | 0.000850s | 0.000904s | 0.000862s | byte equality observed |
| ip_unicast.test | 10 | 0.000808s | 0.000850s | 0.000836s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000815s | 0.000858s | 0.000818s | byte equality observed |
| ip_v6_only.test | 10 | 0.000825s | 0.000896s | 0.000828s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000839s | 0.000842s | 0.000803s | byte equality observed |
| is_read_buffered.test | 10 | 0.000800s | 0.000806s | 0.000760s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000795s | 0.000794s | 0.000745s | byte equality observed |
| is_write_buffered.test | 10 | 0.000840s | 0.000793s | 0.000749s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000844s | 0.000818s | 0.000765s | byte equality observed |
| prepend.test | 10 | 0.000891s | 0.000858s | 0.000867s | byte equality observed |
| prepend_select.test | 10 | 0.000858s | 0.000865s | 0.000865s | byte equality observed |
| read.test | 10 | 0.001187s | 0.001187s | 0.001161s | byte equality observed |
| read_at.test | 10 | 0.001443s | 0.001440s | 0.001408s | byte equality observed |
| read_at_select.test | 10 | 0.001431s | 0.001494s | 0.001414s | byte equality observed |
| read_select.test | 10 | 0.001220s | 0.001200s | 0.001154s | byte equality observed |
| read_until.test | 10 | 0.000987s | 0.000944s | 0.000950s | byte equality observed |
| read_until_select.test | 10 | 0.000994s | 0.000941s | 0.000980s | byte equality observed |
| recycling_allocator.test | 10 | 0.000829s | 0.000806s | 0.000821s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000831s | 0.000809s | 0.000835s | byte equality observed |
| signal_set.test | 10 | 0.000847s | 0.000835s | 0.000837s | byte equality observed |
| signal_set_select.test | 10 | 0.000859s | 0.000825s | 0.000832s | byte equality observed |
| socket_base.test | 10 | 0.000912s | 0.000895s | 0.000954s | byte equality observed |
| socket_base_select.test | 10 | 0.000902s | 0.000879s | 0.000904s | byte equality observed |
| spawn.test | 10 | 0.000987s | 0.000961s | 0.000987s | byte equality observed |
| spawn_select.test | 10 | 0.000986s | 0.000952s | 0.000986s | byte equality observed |
| static_thread_pool.test | 10 | 0.000813s | 0.000824s | 0.000834s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000815s | 0.000801s | 0.000779s | byte equality observed |
| strand.test | 1 | 0.001700s | 0.001766s | 0.001736s | byte equality observed |
| strand_select.test | 1 | 0.001477s | 0.001602s | 0.001538s | byte equality observed |
| streambuf.test | 10 | 0.000918s | 0.000939s | 0.000919s | byte equality observed |
| streambuf_select.test | 10 | 0.000890s | 0.000902s | 0.000896s | byte equality observed |
| thread_pool.test | 6 | 0.002012s | 0.002008s | 0.001899s | byte equality observed |
| thread_pool_select.test | 5 | 0.001907s | 0.002037s | 0.001899s | byte equality observed |
| write.test | 10 | 0.001262s | 0.001212s | 0.001225s | byte equality observed |
| write_at.test | 10 | 0.001347s | 0.001303s | 0.001313s | byte equality observed |
| write_at_select.test | 10 | 0.001369s | 0.001317s | 0.001358s | byte equality observed |
| write_select.test | 10 | 0.001232s | 0.001181s | 0.001218s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
