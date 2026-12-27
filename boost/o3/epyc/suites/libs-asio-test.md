# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.966222 | 5.122556 | 5.273904 | 0.003375 | 0.002632 | 0.002832 |
| any_completion_executor_select.test | RUN | 1.035618 | 5.137445 | 5.728894 | 0.002870 | 0.002558 | 0.002332 |
| any_completion_handler.test | RUN | 0.970554 | 4.544188 | 4.784215 | 0.002130 | 0.002062 | 0.001890 |
| any_completion_handler_select.test | RUN | 1.005422 | 4.665272 | 5.164927 | 0.001971 | 0.002416 | 0.002345 |
| any_io_executor.test | RUN | 1.031836 | 5.483548 | 5.695896 | 0.002786 | 0.002637 | 0.002830 |
| any_io_executor_select.test | RUN | 1.034068 | 5.375632 | 5.974586 | 0.002338 | 0.003022 | 0.002628 |
| append.test | RUN | 0.840118 | 4.240961 | 4.445030 | 0.001900 | 0.002135 | 0.002206 |
| append_select.test | RUN | 0.820295 | 4.267177 | 4.374090 | 0.001782 | 0.002382 | 0.002148 |
| as_tuple.test | RUN | 1.055262 | 5.128722 | 5.926882 | 0.002153 | 0.002274 | 0.001878 |
| as_tuple_select.test | RUN | 1.068694 | 5.100783 | 5.767855 | 0.001982 | 0.001920 | 0.001895 |
| associated_allocator.test | LINK | 0.233684 | 0.486475 | 0.740549 | — | — | — |
| associated_allocator_select.test | LINK | 0.241765 | 0.459414 | 0.749533 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.254500 | 0.514097 | 0.788888 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.255353 | 0.500703 | 0.809711 | — | — | — |
| associated_executor.test | LINK | 0.372292 | 0.884425 | 1.268403 | — | — | — |
| associated_executor_select.test | LINK | 0.377404 | 0.874715 | 1.188926 | — | — | — |
| associated_immediate_executor.test | LINK | 0.347853 | 0.804433 | 1.130257 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.353016 | 0.814815 | 1.081692 | — | — | — |
| associator.test | LINK | 0.193891 | 0.414183 | 0.613565 | — | — | — |
| associator_select.test | LINK | 0.195505 | 0.375186 | 0.562055 | — | — | — |
| awaitable.test | LINK | 0.192618 | 0.395953 | 0.552221 | — | — | — |
| awaitable_select.test | LINK | 0.198929 | 0.403029 | 0.595316 | — | — | — |
| basic_datagram_socket.test | LINK | 0.569461 | 1.211487 | 2.337596 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.586773 | 1.246399 | 2.365356 | — | — | — |
| basic_deadline_timer.test | LINK | 0.680817 | 1.468584 | 2.642326 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.700058 | 1.485760 | 2.611092 | — | — | — |
| basic_file.test | LINK | 0.186333 | 0.410383 | 0.600669 | — | — | — |
| basic_file_select.test | LINK | 0.192064 | 0.391810 | 0.580081 | — | — | — |
| basic_random_access_file.test | LINK | 0.197394 | 0.381121 | 0.542370 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.189779 | 0.373799 | 0.608149 | — | — | — |
| basic_raw_socket.test | LINK | 0.578123 | 1.235278 | 2.334954 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.599801 | 1.234802 | 2.321099 | — | — | — |
| basic_readable_pipe.test | LINK | 0.557994 | 1.200128 | 1.963649 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.582557 | 1.268313 | 2.461118 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.567828 | 1.219795 | 2.320993 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.585841 | 1.274222 | 2.359764 | — | — | — |
| basic_signal_set.test | LINK | 0.533127 | 1.131775 | 1.726880 | — | — | — |
| basic_signal_set_select.test | LINK | 0.557045 | 1.213457 | 2.195054 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.583047 | 1.205370 | 2.355627 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.604645 | 1.243639 | 2.365385 | — | — | — |
| basic_stream_file.test | LINK | 0.192444 | 0.399855 | 0.595807 | — | — | — |
| basic_stream_file_select.test | LINK | 0.195105 | 0.405613 | 0.586069 | — | — | — |
| basic_stream_socket.test | LINK | 0.575636 | 1.251403 | 2.352624 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.589376 | 1.280665 | 2.386851 | — | — | — |
| basic_streambuf.test | LINK | 0.291312 | 0.558005 | 0.859685 | — | — | — |
| basic_streambuf_select.test | LINK | 0.291981 | 0.577190 | 0.858599 | — | — | — |
| basic_waitable_timer.test | LINK | 0.546199 | 1.147314 | 2.169171 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.572558 | 1.159507 | 2.229860 | — | — | — |
| basic_writable_pipe.test | LINK | 0.585467 | 1.174430 | 1.963098 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.594830 | 1.259722 | 2.473541 | — | — | — |
| bind_allocator.test | RUN | 0.896269 | 4.356676 | 4.812864 | 0.002399 | 0.002754 | 0.002475 |
| bind_allocator_select.test | RUN | 0.916755 | 4.401019 | 4.770048 | 0.002156 | 0.002330 | 0.002018 |
| bind_cancellation_slot.test | RUN | 0.902607 | 4.420660 | 4.929262 | 0.001688 | 0.002272 | 0.001654 |
| bind_cancellation_slot_select.test | RUN | 0.911570 | 4.407991 | 4.489326 | 0.001497 | 0.001652 | 0.001599 |
| bind_executor.test | RUN | 0.583041 | 2.916617 | 2.856552 | 0.002365 | 0.003055 | 0.002871 |
| bind_executor_select.test | RUN | 0.590516 | 3.267181 | 3.119326 | 0.002010 | 0.002796 | 0.002105 |
| bind_immediate_executor.test | RUN | 0.432731 | 2.670010 | 2.195732 | 0.001467 | 0.001620 | 0.001535 |
| bind_immediate_executor_select.test | RUN | 0.447404 | 2.535131 | 2.219742 | 0.001670 | 0.001598 | 0.001584 |
| buffer.test | RUN | 0.290775 | 1.038301 | 1.136163 | 0.001500 | 0.001564 | 0.001344 |
| buffer_select.test | RUN | 0.291643 | 1.033023 | 1.134683 | 0.001548 | 0.001550 | 0.001551 |
| buffer_registration.test | LINK | 0.219616 | 0.527027 | 0.661816 | — | — | — |
| buffer_registration_select.test | LINK | 0.211001 | 0.523656 | 0.674940 | — | — | — |
| buffered_read_stream.test | RUN | 0.935687 | 6.973999 | 7.383785 | 0.002006 | 0.002694 | 0.002761 |
| buffered_read_stream_select.test | RUN | 0.978680 | 7.059040 | 6.812293 | 0.001958 | 0.002784 | 0.002583 |
| buffered_stream.test | RUN | 1.778141 | 10.261981 | 11.362322 | 0.002648 | 0.002802 | 0.002791 |
| buffered_stream_select.test | RUN | 1.913689 | 10.299677 | 11.026554 | 0.002652 | 0.002646 | 0.002666 |
| buffered_write_stream.test | RUN | 1.758132 | 8.918208 | 9.593738 | 0.002482 | 0.002668 | 0.002753 |
| buffered_write_stream_select.test | RUN | 1.747981 | 8.989147 | 9.184914 | 0.002066 | 0.002623 | 0.002818 |
| buffers_iterator.test | RUN | 0.478662 | 0.915401 | 1.675808 | 0.002010 | 0.002096 | 0.001990 |
| buffers_iterator_select.test | RUN | 0.460488 | 0.892821 | 1.694511 | 0.002374 | 0.001969 | 0.002120 |
| cancel_after.test | RUN | 1.378382 | 7.006287 | 7.360525 | 0.004412 | 0.004508 | 0.004258 |
| cancel_after_select.test | RUN | 1.407306 | 6.796096 | 7.280842 | 0.004316 | 0.003697 | 0.004490 |
| cancel_at.test | RUN | 1.338513 | 5.805369 | 6.327064 | 0.003804 | 0.003927 | 0.003651 |
| cancel_at_select.test | RUN | 1.198068 | 5.624949 | 6.301217 | 0.003836 | 0.003613 | 0.003426 |
| cancellation_signal.test | LINK | 0.158100 | 0.312001 | 0.435383 | — | — | — |
| cancellation_signal_select.test | LINK | 0.176696 | 0.321433 | 0.440611 | — | — | — |
| cancellation_state.test | LINK | 0.231335 | 0.323636 | 0.433758 | — | — | — |
| cancellation_state_select.test | LINK | 0.251869 | 0.316655 | 0.436503 | — | — | — |
| cancellation_type.test | LINK | 0.199472 | 0.246146 | 0.466029 | — | — | — |
| cancellation_type_select.test | LINK | 0.192638 | 0.247393 | 0.576186 | — | — | — |
| co_composed.test | RUN | 0.198108 | 0.243324 | 0.567005 | 0.001993 | 0.001482 | 0.002096 |
| co_composed_select.test | RUN | 0.198061 | 0.256679 | 0.586380 | 0.001711 | 0.001583 | 0.002174 |
| co_spawn.test | LINK | 0.190910 | 0.256713 | 0.565002 | — | — | — |
| co_spawn_select.test | LINK | 0.206156 | 0.251713 | 0.568411 | — | — | — |
| completion_condition.test | LINK | 0.250005 | 0.384062 | 0.778346 | — | — | — |
| completion_condition_select.test | LINK | 0.247205 | 0.470090 | 0.764737 | — | — | — |
| compose.test | RUN | 1.108079 | 5.375794 | 5.919271 | 0.002498 | 0.002580 | 0.002557 |
| compose_select.test | RUN | 1.123669 | 5.353846 | 5.864417 | 0.002536 | 0.002095 | 0.001965 |
| composed.test | RUN | 1.037407 | 5.324726 | 5.845928 | 0.002236 | 0.002070 | 0.002184 |
| composed_select.test | RUN | 1.030904 | 5.226596 | 5.790577 | 0.002031 | 0.001934 | 0.001918 |
| config.test | RUN | 0.514702 | 3.530779 | 2.580567 | 0.002302 | 0.002260 | 0.002136 |
| config_select.test | RUN | 0.569522 | 3.640450 | 3.204152 | 0.001972 | 0.002061 | 0.002125 |
| connect.test | LINK | 1.918690 | 11.347447 | 12.496359 | — | — | — |
| connect_select.test | LINK | 1.930904 | 11.390265 | 12.301509 | — | — | — |
| connect_pipe.test | RUN | 0.968522 | 4.356382 | 4.548100 | 0.002196 | 0.002101 | 0.002112 |
| connect_pipe_select.test | RUN | 0.997219 | 4.532195 | 4.990205 | 0.002016 | 0.002266 | 0.002149 |
| consign.test | RUN | 0.836244 | 4.156617 | 4.089582 | 0.002193 | 0.002108 | 0.002158 |
| consign_select.test | RUN | 0.845322 | 4.252931 | 4.058285 | 0.001918 | 0.002264 | 0.001970 |
| coroutine.test | LINK | 0.205283 | 0.461317 | 0.638784 | — | — | — |
| coroutine_select.test | LINK | 0.205603 | 0.459941 | 0.647959 | — | — | — |
| deadline_timer.test | RUN | 1.217709 | 5.520692 | 6.104166 | 0.003304 | 0.003574 | 0.003780 |
| deadline_timer_select.test | RUN | 1.199691 | 5.497628 | 6.016800 | 0.003452 | 0.002958 | 0.003468 |
| deferred.test | RUN | 0.213910 | 0.415509 | 0.664840 | 0.002121 | 0.002091 | 0.002093 |
| deferred_select.test | RUN | 0.234828 | 0.412494 | 0.668490 | 0.002001 | 0.002118 | 0.002122 |
| detached.test | LINK | 0.245869 | 0.466132 | 0.761339 | — | — | — |
| detached_select.test | LINK | 0.240965 | 0.454890 | 0.724485 | — | — | — |
| disposition.test | RUN | 0.245821 | 1.082620 | 1.295772 | 0.001539 | 0.002054 | 0.002090 |
| disposition_select.test | RUN | 0.222649 | 1.074179 | 1.280961 | 0.001472 | 0.002257 | 0.002160 |
| error.test | RUN | 0.184286 | 1.052260 | 1.163600 | 0.001530 | 0.002220 | 0.001886 |
| error_select.test | RUN | 0.182377 | 1.042021 | 1.114754 | 0.001414 | 0.002140 | 0.001896 |
| file_base.test | LINK | 0.225369 | 0.870286 | 1.168189 | — | — | — |
| file_base_select.test | LINK | 0.234387 | 0.887028 | 0.963261 | — | — | — |
| fwd_first.test | LINK | 0.530211 | 1.333149 | 2.109828 | — | — | — |
| fwd_last.test | LINK | 0.524890 | 1.226028 | 2.079179 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.203217 | 0.504598 | 0.773933 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.199809 | 0.493073 | 0.769972 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.807558 | 4.166061 | 3.919642 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.798025 | 4.266731 | 3.858406 | — | — | — |
| generic_raw_protocol.test | LINK | 0.807960 | 4.292294 | 3.830375 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.794015 | 4.463582 | 3.873389 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.725947 | 3.560864 | 3.283392 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.710640 | 3.634047 | 3.344521 | — | — | — |
| generic_stream_protocol.test | LINK | 0.750043 | 3.780006 | 3.593291 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.771038 | 3.919128 | 3.645110 | — | — | — |
| high_resolution_timer.test | LINK | 0.337886 | 0.739704 | 1.184633 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.351551 | 0.763963 | 1.199707 | — | — | — |
| immediate.test | LINK | 0.234385 | 0.561695 | 0.738694 | — | — | — |
| immediate_select.test | LINK | 0.241546 | 0.565849 | 0.718758 | — | — | — |
| inline_executor.test | RUN | 0.291635 | 0.853299 | 1.068546 | 0.001684 | 0.001560 | 0.001544 |
| inline_executor_select.test | RUN | 0.299925 | 0.860417 | 1.096974 | 0.001495 | 0.001561 | 0.001508 |
| inline_or_executor.test | RUN | 0.487965 | 2.460226 | 1.967951 | 0.001618 | 0.001630 | 0.001504 |
| inline_or_executor_select.test | RUN | 0.491912 | 2.550330 | 2.220516 | 0.001500 | 0.001652 | 0.001493 |
| io_context.test | RUN | 0.688886 | 3.738458 | 3.480011 | 0.002588 | 0.002544 | 0.002692 |
| io_context_select.test | RUN | 0.692559 | 3.691123 | 3.471527 | 0.002162 | 0.002353 | 0.002481 |
| io_context_strand.test | RUN | 0.617574 | 4.311564 | 3.731096 | 0.002572 | 0.002671 | 0.002951 |
| io_context_strand_select.test | RUN | 0.634133 | 4.056321 | 4.014815 | 0.002149 | 0.002952 | 0.002929 |
| ip_address.test | LINK | 0.233700 | 1.217043 | 1.683371 | — | — | — |
| ip_address_select.test | LINK | 0.235228 | 1.200180 | 1.699583 | — | — | — |
| ip_address_v4.test | LINK | 0.241728 | 1.276389 | 1.263415 | — | — | — |
| ip_address_v4_select.test | LINK | 0.246702 | 1.211353 | 1.060198 | — | — | — |
| ip_address_v6.test | LINK | 0.306793 | 1.245743 | 1.259891 | — | — | — |
| ip_address_v6_select.test | LINK | 0.301797 | 1.061226 | 1.243898 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.212153 | 0.522994 | 0.811123 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.211425 | 0.522222 | 0.808001 | — | — | — |
| ip_basic_resolver.test | LINK | 0.339116 | 0.751486 | 1.186488 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.347944 | 0.776909 | 1.238811 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.117877 | 0.246775 | 0.342166 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.123584 | 0.252937 | 0.342086 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.214280 | 0.513370 | 0.793878 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.214492 | 0.510816 | 0.770016 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.200509 | 0.491657 | 0.749627 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.203067 | 0.490326 | 0.759408 | — | — | — |
| ip_host_name.test | RUN | 0.217298 | 0.652059 | 0.876297 | 0.001535 | 0.001586 | 0.002076 |
| ip_host_name_select.test | RUN | 0.214749 | 0.665309 | 1.036991 | 0.001660 | 0.001535 | 0.002030 |
| ip_icmp.test | RUN | 0.977240 | 7.570233 | 8.477301 | 0.001572 | 0.001876 | 0.002097 |
| ip_icmp_select.test | RUN | 0.971777 | 7.996204 | 8.431897 | 0.001424 | 0.001982 | 0.002102 |
| ip_multicast.test | RUN | 0.583642 | 4.563475 | 5.049083 | 0.001729 | 0.002124 | 0.002202 |
| ip_multicast_select.test | RUN | 0.596595 | 4.548595 | 5.103557 | 0.001580 | 0.002322 | 0.002246 |
| ip_resolver_query_base.test | LINK | 0.142008 | 0.436990 | 0.596163 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.138601 | 0.419229 | 0.610916 | — | — | — |
| ip_tcp.test | RUN | 1.447310 | 13.140408 | 13.115845 | 0.002287 | 0.002961 | 0.002376 |
| ip_tcp_select.test | RUN | 1.437706 | 13.623195 | 12.707959 | 0.002030 | 0.003164 | 0.003192 |
| ip_udp.test | RUN | 1.048790 | 9.364167 | 9.051111 | 0.001578 | 0.002269 | 0.002283 |
| ip_udp_select.test | RUN | 1.034491 | 9.546714 | 8.772165 | 0.001610 | 0.002223 | 0.001850 |
| ip_unicast.test | RUN | 0.845965 | 4.120028 | 4.384212 | 0.001938 | 0.002277 | 0.002176 |
| ip_unicast_select.test | RUN | 0.870312 | 4.186351 | 4.408814 | 0.001960 | 0.002095 | 0.001937 |
| ip_v6_only.test | RUN | 0.887464 | 4.351571 | 4.583137 | 0.002034 | 0.002184 | 0.002096 |
| ip_v6_only_select.test | RUN | 0.905202 | 4.526329 | 4.680334 | 0.001975 | 0.002081 | 0.002300 |
| is_read_buffered.test | RUN | 0.650652 | 1.376432 | 2.612135 | 0.001757 | 0.001937 | 0.001947 |
| is_read_buffered_select.test | RUN | 0.661137 | 1.442468 | 2.618042 | 0.001743 | 0.002160 | 0.002079 |
| is_write_buffered.test | RUN | 0.659123 | 1.399096 | 2.657271 | 0.001722 | 0.002066 | 0.001796 |
| is_write_buffered_select.test | RUN | 0.671725 | 1.444607 | 2.665372 | 0.001813 | 0.002222 | 0.002066 |
| local_basic_endpoint.test | LINK | 0.330899 | 0.758042 | 1.465332 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.340457 | 0.775414 | 1.476466 | — | — | — |
| local_connect_pair.test | LINK | 0.839291 | 4.294848 | 4.264475 | — | — | — |
| local_connect_pair_select.test | LINK | 0.855280 | 4.241690 | 4.225041 | — | — | — |
| local_datagram_protocol.test | LINK | 1.095061 | 5.464866 | 5.776141 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.110254 | 5.495807 | 5.659335 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.120237 | 5.436360 | 5.740976 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.113723 | 5.566591 | 5.734924 | — | — | — |
| local_stream_protocol.test | LINK | 1.017204 | 5.175756 | 5.515202 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.063835 | 5.181027 | 5.462459 | — | — | — |
| placeholders.test | LINK | 0.218940 | 0.429467 | 0.630412 | — | — | — |
| placeholders_select.test | LINK | 0.214307 | 0.416348 | 0.632896 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.567127 | 1.159151 | 1.955854 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.565088 | 1.227687 | 2.437391 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.548251 | 1.196780 | 1.908186 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.589945 | 1.254936 | 2.400797 | — | — | — |
| posix_descriptor_base.test | LINK | 0.230583 | 0.464001 | 0.626383 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.234542 | 0.458948 | 0.610742 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.069332 | 5.183884 | 5.366982 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.085274 | 5.324351 | 5.651386 | — | — | — |
| prepend.test | RUN | 0.845805 | 4.210223 | 4.385292 | 0.001860 | 0.002031 | 0.002209 |
| prepend_select.test | RUN | 0.860346 | 4.294872 | 4.418380 | 0.001795 | 0.002028 | 0.001996 |
| random_access_file.test | LINK | 0.507006 | 1.047037 | 1.527338 | — | — | — |
| random_access_file_select.test | LINK | 0.550550 | 1.147293 | 1.998974 | — | — | — |
| read.test | RUN | 3.989790 | 25.810340 | 23.927317 | 0.003048 | 0.002840 | 0.002878 |
| read_select.test | RUN | 4.018638 | 25.603779 | 24.047444 | 0.003021 | 0.002728 | 0.002581 |
| read_at.test | RUN | 3.917234 | 36.167067 | 32.908835 | 0.003613 | 0.003796 | 0.003600 |
| read_at_select.test | RUN | 3.919086 | 35.962984 | 33.070394 | 0.003678 | 0.003797 | 0.003642 |
| read_until.test | RUN | 1.715551 | 9.963041 | 8.637295 | 0.002418 | 0.002191 | 0.002396 |
| read_until_select.test | RUN | 1.785943 | 9.999580 | 8.990822 | 0.002338 | 0.002332 | 0.002366 |
| readable_pipe.test | LINK | 0.871297 | 4.331694 | 4.171103 | — | — | — |
| readable_pipe_select.test | LINK | 0.873431 | 4.549641 | 4.618984 | — | — | — |
| recycling_allocator.test | RUN | 0.269948 | 0.681370 | 0.943088 | 0.001770 | 0.001942 | 0.002075 |
| recycling_allocator_select.test | RUN | 0.271489 | 0.687071 | 0.962119 | 0.001880 | 0.002038 | 0.002030 |
| redirect_disposition.test | LINK | 1.138045 | 6.120414 | 6.583034 | — | — | — |
| redirect_disposition_select.test | LINK | 1.125237 | 6.069144 | 6.603355 | — | — | — |
| redirect_error.test | LINK | 1.017043 | 5.006329 | 5.726427 | — | — | — |
| redirect_error_select.test | LINK | 1.067662 | 4.965476 | 5.788808 | — | — | — |
| registered_buffer.test | LINK | 0.277621 | 0.560336 | 0.822008 | — | — | — |
| registered_buffer_select.test | LINK | 0.278279 | 0.564645 | 0.833955 | — | — | — |
| signal_set.test | RUN | 0.817706 | 4.177295 | 3.967911 | 0.001942 | 0.002236 | 0.001977 |
| signal_set_select.test | RUN | 0.854036 | 4.361192 | 4.513592 | 0.002126 | 0.002072 | 0.002094 |
| signal_set_base.test | LINK | 0.237326 | 0.456860 | 0.582798 | — | — | — |
| signal_set_base_select.test | LINK | 0.242500 | 0.468510 | 0.593258 | — | — | — |
| socket_base.test | RUN | 1.102470 | 6.394776 | 6.200282 | 0.002452 | 0.002465 | 0.002284 |
| socket_base_select.test | RUN | 1.113267 | 6.201584 | 6.326147 | 0.002098 | 0.002310 | 0.002389 |
| spawn.test | RUN | 1.730869 | 9.990295 | 9.957737 | 0.002144 | 0.002597 | 0.002428 |
| spawn_select.test | RUN | 1.775158 | 9.998975 | 9.850450 | 0.002422 | 0.002368 | 0.002484 |
| static_thread_pool.test | RUN | 0.498895 | 1.018857 | 1.434281 | 0.001890 | 0.002132 | 0.002080 |
| static_thread_pool_select.test | RUN | 0.503704 | 1.090492 | 2.025276 | 0.001932 | 0.001982 | 0.002066 |
| steady_timer.test | LINK | 0.538924 | 1.183131 | 2.209171 | — | — | — |
| steady_timer_select.test | LINK | 0.552399 | 1.192464 | 2.238158 | — | — | — |
| strand.test | RUN | 1.102555 | 5.633292 | 6.440195 | 0.002696 | 0.003110 | 0.003072 |
| strand_select.test | RUN | 1.150462 | 5.541626 | 6.397943 | 0.002650 | 0.002938 | 0.002970 |
| stream_file.test | LINK | 0.531128 | 1.072826 | 1.484608 | — | — | — |
| stream_file_select.test | LINK | 0.527633 | 1.143775 | 2.032197 | — | — | — |
| streambuf.test | RUN | 0.211415 | 0.811400 | 1.128867 | 0.001473 | 0.001590 | 0.001902 |
| streambuf_select.test | RUN | 0.195406 | 0.697890 | 1.114284 | 0.001443 | 0.001584 | 0.001816 |
| system_timer.test | LINK | 0.656239 | 3.528263 | 4.115418 | — | — | — |
| system_timer_select.test | LINK | 0.663909 | 3.465057 | 3.641915 | — | — | — |
| system_context.test | LINK | 0.300860 | 0.654502 | 0.845048 | — | — | — |
| system_context_select.test | LINK | 0.313697 | 0.705436 | 1.065921 | — | — | — |
| system_executor.test | LINK | 0.397222 | 2.019362 | 1.569725 | — | — | — |
| system_executor_select.test | LINK | 0.409054 | 1.956749 | 1.809101 | — | — | — |
| this_coro.test | LINK | 0.122857 | 0.250428 | 0.337772 | — | — | — |
| this_coro_select.test | LINK | 0.120059 | 0.250248 | 0.340177 | — | — | — |
| thread_pool.test | RUN | 0.475262 | 3.664832 | 2.272321 | 0.003125 | 0.003724 | 0.003436 |
| thread_pool_select.test | RUN | 0.488425 | 3.839569 | 2.622741 | 0.003318 | 0.003462 | 0.003850 |
| time_traits.test | LINK | 0.261631 | 0.736956 | 1.199626 | — | — | — |
| time_traits_select.test | LINK | 0.264749 | 0.831335 | 1.196829 | — | — | — |
| ts_buffer.test | LINK | 0.256952 | 0.887770 | 1.263969 | — | — | — |
| ts_buffer_select.test | LINK | 0.255753 | 0.908296 | 1.311671 | — | — | — |
| ts_executor.test | LINK | 0.354352 | 1.239123 | 1.991769 | — | — | — |
| ts_executor_select.test | LINK | 0.361038 | 1.343825 | 2.517863 | — | — | — |
| ts_internet.test | LINK | 0.390044 | 1.399008 | 2.555654 | — | — | — |
| ts_internet_select.test | LINK | 0.398577 | 1.443680 | 2.670619 | — | — | — |
| ts_io_context.test | LINK | 0.316150 | 1.050305 | 1.509728 | — | — | — |
| ts_io_context_select.test | LINK | 0.322369 | 1.158516 | 2.044882 | — | — | — |
| ts_net.test | LINK | 0.463340 | 1.632942 | 3.108776 | — | — | — |
| ts_net_select.test | LINK | 0.470764 | 1.664307 | 3.232260 | — | — | — |
| ts_netfwd.test | LINK | 0.465517 | 1.647691 | 3.195364 | — | — | — |
| ts_netfwd_select.test | LINK | 0.471170 | 1.715008 | 3.271817 | — | — | — |
| ts_socket.test | LINK | 0.387014 | 1.283017 | 2.511081 | — | — | — |
| ts_socket_select.test | LINK | 0.391101 | 1.316883 | 2.492822 | — | — | — |
| ts_timer.test | LINK | 0.330089 | 1.160235 | 2.146711 | — | — | — |
| ts_timer_select.test | LINK | 0.346016 | 1.211533 | 2.152475 | — | — | — |
| use_awaitable.test | LINK | 0.144681 | 0.399400 | 0.562641 | — | — | — |
| use_awaitable_select.test | LINK | 0.176955 | 0.388120 | 0.608624 | — | — | — |
| wait_traits.test | LINK | 0.197820 | 0.402954 | 0.550035 | — | — | — |
| wait_traits_select.test | LINK | 0.197450 | 0.387958 | 0.559819 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.200121 | 0.382861 | 0.606363 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.196645 | 0.387367 | 0.565272 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.198944 | 0.400425 | 0.608368 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.192765 | 0.370256 | 0.577105 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.191668 | 0.393131 | 0.557708 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.190473 | 0.392328 | 0.598704 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.196920 | 0.386402 | 0.564706 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.190519 | 0.397668 | 0.602742 | — | — | — |
| windows_object_handle.test | LINK | 0.506646 | 1.050628 | 1.542444 | — | — | — |
| windows_object_handle_select.test | LINK | 0.530896 | 1.120723 | 2.019780 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.533580 | 1.110409 | 1.728555 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.560104 | 1.211026 | 2.226204 | — | — | — |
| windows_random_access_handle.test | LINK | 0.509734 | 1.056797 | 1.541912 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.532706 | 1.125548 | 2.037550 | — | — | — |
| windows_stream_handle.test | LINK | 0.507458 | 1.046593 | 1.577616 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.531388 | 1.137512 | 2.063839 | — | — | — |
| writable_pipe.test | LINK | 0.884650 | 4.236556 | 4.468083 | — | — | — |
| writable_pipe_select.test | LINK | 0.909279 | 4.471835 | 4.815071 | — | — | — |
| write.test | RUN | 3.937149 | 21.732915 | 23.536508 | 0.003430 | 0.002646 | 0.002632 |
| write_select.test | RUN | 3.982514 | 21.815858 | 24.039045 | 0.002967 | 0.002881 | 0.002983 |
| write_at.test | RUN | 3.818871 | 30.234339 | 30.780966 | 0.003458 | 0.003286 | 0.003178 |
| write_at_select.test | RUN | 3.854503 | 30.730311 | 30.744869 | 0.003438 | 0.003241 | 0.003213 |
| any_executor.test | RUN | 1.355567 | 9.892677 | 9.084235 | 0.002910 | 0.002670 | 0.002851 |
| blocking.test | RUN | 2.868748 | 12.222170 | 20.306042 | 0.008968 | 0.007467 | 0.009100 |
| blocking_adaptation.test | RUN | 1.391587 | 5.465519 | 9.492396 | 0.004873 | 0.004952 | 0.004662 |
| context_as.test | RUN | 0.784482 | 3.992068 | 3.107221 | 0.002146 | 0.002073 | 0.002304 |
| executor.test | RUN | 0.203820 | 0.400236 | 0.603373 | 0.002010 | 0.001976 | 0.002064 |
| inline_exception_handling.test | RUN | 2.883173 | 11.732021 | 18.496499 | 0.005785 | 0.005742 | 0.005839 |
| invocable_archetype.test | RUN | 0.192213 | 0.415197 | 0.598814 | 0.001974 | 0.002016 | 0.002112 |
| mapping.test | RUN | 2.863324 | 11.912718 | 20.073303 | 0.005968 | 0.007349 | 0.006120 |
| outstanding_work.test | RUN | 1.313268 | 5.181858 | 8.994645 | 0.004642 | 0.004515 | 0.004856 |
| prefer_only.test | RUN | 0.449656 | 2.171445 | 2.077696 | 0.002097 | 0.002128 | 0.002082 |
| relationship.test | RUN | 0.795281 | 4.193945 | 8.285637 | 0.003352 | 0.003317 | 0.003219 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.003×, 1.003× | 1.000× |
| clang | 0.987× | 0.988×, 0.986× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 5 | 0.001963s | 0.002012s | 0.001994s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001978s | 0.001935s | 0.001951s | byte equality observed |
| any_completion_handler.test | 6 | 0.001526s | 0.001521s | 0.001527s | byte equality observed |
| any_completion_handler_select.test | 6 | 0.001530s | 0.001548s | 0.001491s | byte equality observed |
| any_io_executor.test | 3 | 0.001938s | 0.001926s | 0.001908s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001942s | 0.001869s | 0.001929s | byte equality observed |
| append.test | 10 | 0.001458s | 0.001446s | 0.001438s | byte equality observed |
| append_select.test | 8 | 0.001427s | 0.001419s | 0.001420s | byte equality observed |
| as_tuple.test | 7 | 0.001564s | 0.001557s | 0.001544s | byte equality observed |
| as_tuple_select.test | 7 | 0.001479s | 0.001457s | 0.001390s | byte equality observed |
| bind_allocator.test | 1 | 0.001907s | 0.002048s | 0.001776s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001661s | 0.001654s | 0.001550s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001316s | 0.001303s | 0.001301s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001252s | 0.001237s | 0.001210s | byte equality observed |
| bind_executor.test | 1 | 0.001886s | 0.001813s | 0.001884s | byte equality observed |
| bind_executor_select.test | 1 | 0.002122s | 0.002143s | 0.002044s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001331s | 0.001350s | 0.001266s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001272s | 0.001295s | 0.001311s | byte equality observed |
| buffer.test | 10 | 0.001306s | 0.001250s | 0.001228s | byte equality observed |
| buffer_select.test | 10 | 0.001234s | 0.001284s | 0.001229s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001613s | 0.001613s | 0.001616s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001572s | 0.001581s | 0.001567s | byte equality observed |
| buffered_stream.test | 10 | 0.001590s | 0.001575s | 0.001651s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001629s | 0.001641s | 0.001631s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001608s | 0.001572s | 0.001650s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001606s | 0.001554s | 0.001564s | byte equality observed |
| buffers_iterator.test | 10 | 0.001199s | 0.001228s | 0.001219s | byte equality observed |
| buffers_iterator_select.test | 9 | 0.001194s | 0.001228s | 0.001178s | byte equality observed |
| cancel_after.test | 1 | 0.003828s | 0.003785s | 0.003724s | byte equality observed |
| cancel_after_select.test | 1 | 0.003148s | 0.003031s | 0.003128s | byte equality observed |
| cancel_at.test | 1 | 0.003824s | 0.003928s | 0.004011s | byte equality observed |
| cancel_at_select.test | 1 | 0.003876s | 0.003771s | 0.003749s | byte equality observed |
| co_composed.test | 10 | 0.001261s | 0.001316s | 0.001242s | byte equality observed |
| co_composed_select.test | 10 | 0.001194s | 0.001204s | 0.001207s | byte equality observed |
| compose.test | 1 | 0.001953s | 0.001896s | 0.001896s | byte equality observed |
| compose_select.test | 1 | 0.001568s | 0.001538s | 0.001599s | byte equality observed |
| composed.test | 1 | 0.002151s | 0.002203s | 0.002237s | byte equality observed |
| composed_select.test | 1 | 0.001700s | 0.001590s | 0.001698s | byte equality observed |
| config.test | 10 | 0.001324s | 0.001348s | 0.001266s | byte equality observed |
| config_select.test | 10 | 0.001298s | 0.001321s | 0.001260s | byte equality observed |
| connect_pipe.test | 10 | 0.001376s | 0.001318s | 0.001305s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001334s | 0.001395s | 0.001288s | byte equality observed |
| consign.test | 10 | 0.001316s | 0.001325s | 0.001328s | byte equality observed |
| consign_select.test | 10 | 0.001282s | 0.001339s | 0.001283s | byte equality observed |
| deadline_timer.test | 1 | 0.002653s | 0.002731s | 0.002813s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002462s | 0.002399s | 0.002423s | byte equality observed |
| deferred.test | 10 | 0.001149s | 0.001152s | 0.001151s | byte equality observed |
| deferred_select.test | 10 | 0.001097s | 0.001114s | 0.001111s | byte equality observed |
| disposition.test | 10 | 0.001153s | 0.001173s | 0.001170s | byte equality observed |
| disposition_select.test | 10 | 0.001164s | 0.001160s | 0.001162s | byte equality observed |
| error.test | 10 | 0.001136s | 0.001136s | 0.001135s | byte equality observed |
| error_select.test | 10 | 0.001148s | 0.001147s | 0.001131s | byte equality observed |
| inline_executor.test | 10 | 0.001155s | 0.001142s | 0.001142s | byte equality observed |
| inline_executor_select.test | 10 | 0.001153s | 0.001139s | 0.001144s | byte equality observed |
| inline_or_executor.test | 10 | 0.001149s | 0.001155s | 0.001164s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001173s | 0.001179s | 0.001154s | byte equality observed |
| io_context.test | 1 | 0.002157s | 0.002174s | 0.002230s | byte equality observed |
| io_context_select.test | 1 | 0.002490s | 0.002447s | 0.002501s | byte equality observed |
| io_context_strand.test | 1 | 0.002502s | 0.002483s | 0.002498s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002215s | 0.002206s | 0.002265s | byte equality observed |
| ip_host_name.test | 10 | 0.001151s | 0.001156s | 0.001151s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001117s | 0.001119s | 0.001100s | byte equality observed |
| ip_icmp.test | 10 | 0.001162s | 0.001170s | 0.001133s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001157s | 0.001170s | 0.001139s | byte equality observed |
| ip_multicast.test | 10 | 0.001252s | 0.001236s | 0.001233s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001239s | 0.001209s | 0.001200s | byte equality observed |
| ip_tcp.test | 10 | 0.001748s | 0.001732s | 0.001736s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001669s | 0.001666s | 0.001641s | byte equality observed |
| ip_udp.test | 10 | 0.001266s | 0.001299s | 0.001250s | byte equality observed |
| ip_udp_select.test | 10 | 0.001246s | 0.001349s | 0.001249s | byte equality observed |
| ip_unicast.test | 10 | 0.001207s | 0.001346s | 0.001203s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001201s | 0.001305s | 0.001179s | byte equality observed |
| ip_v6_only.test | 10 | 0.001314s | 0.001319s | 0.001196s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001329s | 0.001324s | 0.001199s | byte equality observed |
| is_read_buffered.test | 10 | 0.001277s | 0.001283s | 0.001226s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001248s | 0.001190s | 0.001254s | byte equality observed |
| is_write_buffered.test | 10 | 0.001242s | 0.001217s | 0.001285s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001285s | 0.001281s | 0.001229s | byte equality observed |
| prepend.test | 10 | 0.001338s | 0.001360s | 0.001325s | byte equality observed |
| prepend_select.test | 10 | 0.001286s | 0.001297s | 0.001308s | byte equality observed |
| read.test | 10 | 0.001784s | 0.001727s | 0.001689s | byte equality observed |
| read_at.test | 9 | 0.002096s | 0.002199s | 0.002149s | byte equality observed |
| read_at_select.test | 9 | 0.002134s | 0.002178s | 0.002216s | byte equality observed |
| read_select.test | 10 | 0.001802s | 0.001767s | 0.001708s | byte equality observed |
| read_until.test | 10 | 0.001461s | 0.001465s | 0.001427s | byte equality observed |
| read_until_select.test | 10 | 0.001476s | 0.001459s | 0.001423s | byte equality observed |
| recycling_allocator.test | 10 | 0.001249s | 0.001251s | 0.001208s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001253s | 0.001310s | 0.001182s | byte equality observed |
| signal_set.test | 10 | 0.001291s | 0.001276s | 0.001192s | byte equality observed |
| signal_set_select.test | 10 | 0.001260s | 0.001291s | 0.001264s | byte equality observed |
| socket_base.test | 10 | 0.001392s | 0.001372s | 0.001405s | byte equality observed |
| socket_base_select.test | 10 | 0.001342s | 0.001416s | 0.001392s | byte equality observed |
| spawn.test | 10 | 0.001511s | 0.001436s | 0.001489s | byte equality observed |
| spawn_select.test | 10 | 0.001512s | 0.001439s | 0.001493s | byte equality observed |
| static_thread_pool.test | 10 | 0.001208s | 0.001239s | 0.001219s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001196s | 0.001147s | 0.001173s | byte equality observed |
| strand.test | 1 | 0.002305s | 0.002370s | 0.002240s | byte equality observed |
| strand_select.test | 1 | 0.001902s | 0.001896s | 0.001865s | byte equality observed |
| streambuf.test | 10 | 0.001252s | 0.001260s | 0.001210s | byte equality observed |
| streambuf_select.test | 10 | 0.001234s | 0.001241s | 0.001231s | byte equality observed |
| thread_pool.test | 8 | 0.002851s | 0.002819s | 0.002889s | byte equality observed |
| thread_pool_select.test | 9 | 0.002853s | 0.002816s | 0.002930s | byte equality observed |
| write.test | 10 | 0.001838s | 0.001824s | 0.001790s | byte equality observed |
| write_at.test | 10 | 0.001975s | 0.001955s | 0.001848s | byte equality observed |
| write_at_select.test | 10 | 0.001986s | 0.001962s | 0.001838s | byte equality observed |
| write_select.test | 10 | 0.001805s | 0.001870s | 0.001778s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
