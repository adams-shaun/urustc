# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.557177 | 3.428525 | 3.067349 | 0.001666 | 0.001916 | 0.001722 |
| any_completion_executor_select.test | RUN | 0.571809 | 3.447005 | 3.200120 | 0.001812 | 0.001394 | 0.001798 |
| any_completion_handler.test | RUN | 0.582855 | 3.128665 | 2.750568 | 0.001329 | 0.001525 | 0.001424 |
| any_completion_handler_select.test | RUN | 0.599128 | 3.234346 | 2.922369 | 0.001448 | 0.001490 | 0.001350 |
| any_io_executor.test | RUN | 0.601078 | 3.729870 | 3.284485 | 0.001566 | 0.001689 | 0.001711 |
| any_io_executor_select.test | RUN | 0.609294 | 3.671153 | 3.361687 | 0.001462 | 0.001906 | 0.001993 |
| append.test | RUN | 0.511131 | 2.984966 | 2.516106 | 0.001168 | 0.001363 | 0.001339 |
| append_select.test | RUN | 0.512598 | 3.035555 | 2.412092 | 0.001234 | 0.001348 | 0.001416 |
| as_tuple.test | RUN | 0.656294 | 3.525146 | 3.434758 | 0.001456 | 0.001410 | 0.001623 |
| as_tuple_select.test | RUN | 0.654045 | 3.492809 | 3.447930 | 0.001147 | 0.001320 | 0.001628 |
| associated_allocator.test | LINK | 0.127951 | 0.282834 | 0.367394 | — | — | — |
| associated_allocator_select.test | LINK | 0.128537 | 0.282313 | 0.360875 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.138199 | 0.308704 | 0.384391 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.140401 | 0.306451 | 0.396176 | — | — | — |
| associated_executor.test | LINK | 0.203880 | 0.542729 | 0.655889 | — | — | — |
| associated_executor_select.test | LINK | 0.201790 | 0.544137 | 0.679604 | — | — | — |
| associated_immediate_executor.test | LINK | 0.181980 | 0.503851 | 0.577733 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.193582 | 0.505618 | 0.571862 | — | — | — |
| associator.test | LINK | 0.102739 | 0.236912 | 0.299992 | — | — | — |
| associator_select.test | LINK | 0.102160 | 0.235193 | 0.310115 | — | — | — |
| awaitable.test | LINK | 0.101783 | 0.240760 | 0.298191 | — | — | — |
| awaitable_select.test | LINK | 0.105683 | 0.235654 | 0.299385 | — | — | — |
| basic_datagram_socket.test | LINK | 0.325687 | 0.765155 | 1.127261 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.326973 | 0.777737 | 1.147942 | — | — | — |
| basic_deadline_timer.test | LINK | 0.380470 | 0.881500 | 1.275850 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.389967 | 0.912526 | 1.324031 | — | — | — |
| basic_file.test | LINK | 0.103718 | 0.239158 | 0.300655 | — | — | — |
| basic_file_select.test | LINK | 0.101416 | 0.238301 | 0.294842 | — | — | — |
| basic_random_access_file.test | LINK | 0.105974 | 0.233378 | 0.298048 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.103002 | 0.231049 | 0.291268 | — | — | — |
| basic_raw_socket.test | LINK | 0.322898 | 0.757730 | 1.122421 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.324013 | 0.767983 | 1.151782 | — | — | — |
| basic_readable_pipe.test | LINK | 0.311298 | 0.727282 | 0.972504 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.328512 | 0.770406 | 1.196315 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.319821 | 0.755685 | 1.120161 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.327065 | 0.768073 | 1.151115 | — | — | — |
| basic_signal_set.test | LINK | 0.297514 | 0.707332 | 0.895308 | — | — | — |
| basic_signal_set_select.test | LINK | 0.311685 | 0.740669 | 1.111575 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.326685 | 0.780984 | 1.145515 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.330156 | 0.774125 | 1.153901 | — | — | — |
| basic_stream_file.test | LINK | 0.104313 | 0.241238 | 0.303858 | — | — | — |
| basic_stream_file_select.test | LINK | 0.102880 | 0.243320 | 0.294807 | — | — | — |
| basic_stream_socket.test | LINK | 0.323900 | 0.753792 | 1.135545 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.334155 | 0.775712 | 1.158722 | — | — | — |
| basic_streambuf.test | LINK | 0.154558 | 0.348831 | 0.434892 | — | — | — |
| basic_streambuf_select.test | LINK | 0.156598 | 0.346027 | 0.440979 | — | — | — |
| basic_waitable_timer.test | LINK | 0.304745 | 0.704529 | 1.068927 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.307062 | 0.717678 | 1.090197 | — | — | — |
| basic_writable_pipe.test | LINK | 0.305853 | 0.711466 | 0.984793 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.327202 | 0.772249 | 1.194560 | — | — | — |
| bind_allocator.test | RUN | 0.539869 | 2.900287 | 2.675874 | 0.002101 | 0.001656 | 0.001632 |
| bind_allocator_select.test | RUN | 0.555610 | 2.962789 | 2.682826 | 0.001528 | 0.001541 | 0.001493 |
| bind_cancellation_slot.test | RUN | 0.557509 | 3.019666 | 2.734230 | 0.000942 | 0.000926 | 0.001028 |
| bind_cancellation_slot_select.test | RUN | 0.550411 | 2.946226 | 2.626240 | 0.000983 | 0.000938 | 0.001008 |
| bind_executor.test | RUN | 0.372685 | 2.017747 | 1.711304 | 0.001605 | 0.001590 | 0.001710 |
| bind_executor_select.test | RUN | 0.383157 | 2.046108 | 1.704755 | 0.001477 | 0.001392 | 0.001543 |
| bind_immediate_executor.test | RUN | 0.281099 | 1.663974 | 1.084956 | 0.000997 | 0.000900 | 0.001015 |
| bind_immediate_executor_select.test | RUN | 0.286199 | 1.623252 | 1.197030 | 0.000898 | 0.000909 | 0.000934 |
| buffer.test | RUN | 0.177535 | 0.679054 | 0.639519 | 0.000925 | 0.000899 | 0.000945 |
| buffer_select.test | RUN | 0.179796 | 0.685328 | 0.635167 | 0.000874 | 0.000858 | 0.000970 |
| buffer_registration.test | LINK | 0.128140 | 0.336045 | 0.371397 | — | — | — |
| buffer_registration_select.test | LINK | 0.129269 | 0.337608 | 0.374685 | — | — | — |
| buffered_read_stream.test | RUN | 0.662505 | 4.487401 | 3.705167 | 0.001268 | 0.001515 | 0.001856 |
| buffered_read_stream_select.test | RUN | 0.667650 | 4.514964 | 3.890463 | 0.001243 | 0.001520 | 0.001752 |
| buffered_stream.test | RUN | 0.907551 | 7.113151 | 6.723766 | 0.001830 | 0.001641 | 0.001796 |
| buffered_stream_select.test | RUN | 0.918516 | 7.235311 | 6.547967 | 0.001558 | 0.001624 | 0.001836 |
| buffered_write_stream.test | RUN | 1.107172 | 6.133685 | 5.730877 | 0.001848 | 0.001596 | 0.001855 |
| buffered_write_stream_select.test | RUN | 1.135989 | 6.234788 | 5.507496 | 0.001536 | 0.001676 | 0.001700 |
| buffers_iterator.test | RUN | 0.274536 | 0.539395 | 0.918861 | 0.001139 | 0.001157 | 0.001508 |
| buffers_iterator_select.test | RUN | 0.277803 | 0.542124 | 0.914606 | 0.001264 | 0.001374 | 0.001480 |
| cancel_after.test | RUN | 0.861771 | 4.851363 | 4.254372 | 0.002996 | 0.002779 | 0.004166 |
| cancel_after_select.test | RUN | 0.865570 | 4.771410 | 4.250023 | 0.002541 | 0.002758 | 0.003329 |
| cancel_at.test | RUN | 0.759824 | 4.335508 | 4.197788 | 0.002658 | 0.002530 | 0.003574 |
| cancel_at_select.test | RUN | 0.719802 | 4.259985 | 4.147063 | 0.002454 | 0.002347 | 0.003423 |
| cancellation_signal.test | LINK | 0.090802 | 0.201494 | 0.259893 | — | — | — |
| cancellation_signal_select.test | LINK | 0.091056 | 0.196849 | 0.335591 | — | — | — |
| cancellation_state.test | LINK | 0.088960 | 0.197604 | 0.377398 | — | — | — |
| cancellation_state_select.test | LINK | 0.089886 | 0.195436 | 0.379931 | — | — | — |
| cancellation_type.test | LINK | 0.096418 | 0.155529 | 0.296124 | — | — | — |
| cancellation_type_select.test | LINK | 0.089061 | 0.153382 | 0.300099 | — | — | — |
| co_composed.test | RUN | 0.098824 | 0.155689 | 0.300576 | 0.001310 | 0.000883 | 0.001216 |
| co_composed_select.test | RUN | 0.101739 | 0.196312 | 0.293490 | 0.001152 | 0.001234 | 0.001302 |
| co_spawn.test | LINK | 0.099987 | 0.203801 | 0.298107 | — | — | — |
| co_spawn_select.test | LINK | 0.099769 | 0.236724 | 0.301058 | — | — | — |
| completion_condition.test | LINK | 0.130696 | 0.363542 | 0.403920 | — | — | — |
| completion_condition_select.test | LINK | 0.127797 | 0.364537 | 0.399922 | — | — | — |
| compose.test | RUN | 0.669736 | 3.652332 | 3.471690 | 0.001844 | 0.001782 | 0.002362 |
| compose_select.test | RUN | 0.679612 | 3.629341 | 3.423025 | 0.001509 | 0.001240 | 0.002015 |
| composed.test | RUN | 0.668518 | 3.663162 | 3.327786 | 0.001325 | 0.001334 | 0.001714 |
| composed_select.test | RUN | 0.658495 | 3.571533 | 3.355138 | 0.001225 | 0.001269 | 0.001800 |
| config.test | RUN | 0.349436 | 2.258733 | 1.417521 | 0.001410 | 0.001353 | 0.001422 |
| config_select.test | RUN | 0.377997 | 2.479831 | 1.710333 | 0.001403 | 0.001450 | 0.001548 |
| connect.test | LINK | 1.190086 | 7.875033 | 7.270589 | — | — | — |
| connect_select.test | LINK | 1.211324 | 7.745077 | 7.232020 | — | — | — |
| connect_pipe.test | RUN | 0.573375 | 2.927327 | 2.633455 | 0.001374 | 0.001373 | 0.001665 |
| connect_pipe_select.test | RUN | 0.598818 | 3.096952 | 2.863762 | 0.001318 | 0.001286 | 0.001510 |
| consign.test | RUN | 0.476784 | 2.871068 | 2.446227 | 0.001270 | 0.001384 | 0.001631 |
| consign_select.test | RUN | 0.508293 | 2.934321 | 2.447210 | 0.001344 | 0.001368 | 0.001452 |
| coroutine.test | LINK | 0.107799 | 0.279191 | 0.344947 | — | — | — |
| coroutine_select.test | LINK | 0.105593 | 0.270447 | 0.331207 | — | — | — |
| deadline_timer.test | RUN | 0.718293 | 3.771289 | 3.528337 | 0.002758 | 0.003136 | 0.003040 |
| deadline_timer_select.test | RUN | 0.736446 | 3.753656 | 3.491846 | 0.002535 | 0.002235 | 0.002728 |
| deferred.test | RUN | 0.114186 | 0.250926 | 0.319367 | 0.001224 | 0.001191 | 0.001376 |
| deferred_select.test | RUN | 0.110989 | 0.258308 | 0.318770 | 0.001202 | 0.001332 | 0.001458 |
| detached.test | LINK | 0.132867 | 0.284798 | 0.354578 | — | — | — |
| detached_select.test | LINK | 0.124114 | 0.286327 | 0.355887 | — | — | — |
| disposition.test | RUN | 0.141666 | 0.687007 | 0.665273 | 0.000916 | 0.001279 | 0.001459 |
| disposition_select.test | RUN | 0.124179 | 0.685570 | 0.677271 | 0.000920 | 0.001342 | 0.001542 |
| error.test | RUN | 0.112780 | 0.658073 | 0.646796 | 0.000876 | 0.001195 | 0.001477 |
| error_select.test | RUN | 0.112398 | 0.667500 | 0.615824 | 0.000932 | 0.001188 | 0.001458 |
| file_base.test | LINK | 0.137284 | 0.537108 | 0.666868 | — | — | — |
| file_base_select.test | LINK | 0.137341 | 0.547863 | 0.608601 | — | — | — |
| fwd_first.test | LINK | 0.322946 | 0.944243 | 1.205154 | — | — | — |
| fwd_last.test | LINK | 0.321511 | 0.803344 | 1.200147 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.117905 | 0.310957 | 0.421996 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.117407 | 0.312026 | 0.423742 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.542230 | 2.953421 | 2.543900 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.540097 | 2.995026 | 2.527423 | — | — | — |
| generic_raw_protocol.test | LINK | 0.540922 | 2.961647 | 2.579233 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.541009 | 3.003808 | 2.526473 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.468873 | 2.504361 | 2.167571 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.473852 | 2.490480 | 2.162552 | — | — | — |
| generic_stream_protocol.test | LINK | 0.500506 | 2.686994 | 2.391225 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.501191 | 2.712785 | 2.332269 | — | — | — |
| high_resolution_timer.test | LINK | 0.201931 | 0.473930 | 0.666062 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.214618 | 0.483658 | 0.696234 | — | — | — |
| immediate.test | LINK | 0.140542 | 0.359597 | 0.410572 | — | — | — |
| immediate_select.test | LINK | 0.141339 | 0.361318 | 0.415904 | — | — | — |
| inline_executor.test | RUN | 0.173660 | 0.559907 | 0.621135 | 0.000952 | 0.000921 | 0.001001 |
| inline_executor_select.test | RUN | 0.169511 | 0.566865 | 0.628926 | 0.000953 | 0.000937 | 0.001083 |
| inline_or_executor.test | RUN | 0.295832 | 1.710319 | 1.268002 | 0.000977 | 0.000923 | 0.001044 |
| inline_or_executor_select.test | RUN | 0.302026 | 1.770289 | 1.373660 | 0.000939 | 0.000941 | 0.001029 |
| io_context.test | RUN | 0.445044 | 2.628025 | 2.228792 | 0.001896 | 0.001808 | 0.002197 |
| io_context_select.test | RUN | 0.445013 | 2.611251 | 2.200153 | 0.001662 | 0.001786 | 0.002107 |
| io_context_strand.test | RUN | 0.409570 | 2.265907 | 1.892533 | 0.001734 | 0.001615 | 0.001870 |
| io_context_strand_select.test | RUN | 0.414555 | 2.197230 | 1.915108 | 0.001723 | 0.001698 | 0.001840 |
| ip_address.test | LINK | 0.147497 | 0.512071 | 0.525697 | — | — | — |
| ip_address_select.test | LINK | 0.145809 | 0.503032 | 0.515473 | — | — | — |
| ip_address_v4.test | LINK | 0.152078 | 0.540356 | 0.566421 | — | — | — |
| ip_address_v4_select.test | LINK | 0.152498 | 0.529916 | 0.572154 | — | — | — |
| ip_address_v6.test | LINK | 0.190971 | 0.705975 | 1.141352 | — | — | — |
| ip_address_v6_select.test | LINK | 0.195253 | 0.710314 | 1.132073 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.127186 | 0.337827 | 0.608802 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.130678 | 0.336944 | 0.715713 | — | — | — |
| ip_basic_resolver.test | LINK | 0.210270 | 0.723457 | 1.064478 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.215922 | 0.737985 | 1.106465 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.067456 | 0.159980 | 0.303944 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.068002 | 0.206673 | 0.296455 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.124551 | 0.496223 | 0.697673 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.129284 | 0.495435 | 0.692899 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.119589 | 0.478508 | 0.672583 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.119069 | 0.469441 | 0.677112 | — | — | — |
| ip_host_name.test | RUN | 0.134236 | 0.639266 | 0.758164 | 0.000886 | 0.001363 | 0.001538 |
| ip_host_name_select.test | RUN | 0.136351 | 0.647137 | 0.765035 | 0.000889 | 0.001396 | 0.001242 |
| ip_icmp.test | RUN | 0.677522 | 6.261711 | 5.217415 | 0.000934 | 0.001380 | 0.001368 |
| ip_icmp_select.test | RUN | 0.681383 | 6.482292 | 5.140015 | 0.000988 | 0.001501 | 0.001564 |
| ip_multicast.test | RUN | 0.381087 | 3.074833 | 2.876895 | 0.001108 | 0.001488 | 0.001383 |
| ip_multicast_select.test | RUN | 0.393759 | 3.088264 | 2.830015 | 0.001111 | 0.001483 | 0.001684 |
| ip_resolver_query_base.test | LINK | 0.077544 | 0.258066 | 0.310055 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.078286 | 0.261171 | 0.320405 | — | — | — |
| ip_tcp.test | RUN | 1.020906 | 9.365830 | 8.123611 | 0.001340 | 0.001952 | 0.002127 |
| ip_tcp_select.test | RUN | 1.009172 | 9.748103 | 7.805500 | 0.001226 | 0.001880 | 0.001906 |
| ip_udp.test | RUN | 0.719947 | 6.704323 | 5.486166 | 0.001136 | 0.001475 | 0.001772 |
| ip_udp_select.test | RUN | 0.715568 | 6.815596 | 5.403127 | 0.001132 | 0.001347 | 0.001582 |
| ip_unicast.test | RUN | 0.352880 | 2.877668 | 2.533542 | 0.001043 | 0.001504 | 0.001459 |
| ip_unicast_select.test | RUN | 0.354657 | 2.886759 | 2.478984 | 0.001059 | 0.001472 | 0.001404 |
| ip_v6_only.test | RUN | 0.363870 | 2.954719 | 2.605122 | 0.001016 | 0.001387 | 0.001521 |
| ip_v6_only_select.test | RUN | 0.366247 | 3.009702 | 2.623972 | 0.001009 | 0.001468 | 0.001488 |
| is_read_buffered.test | RUN | 0.249929 | 0.864552 | 1.362722 | 0.000955 | 0.001302 | 0.001135 |
| is_read_buffered_select.test | RUN | 0.252318 | 0.898724 | 1.361140 | 0.000915 | 0.001233 | 0.001387 |
| is_write_buffered.test | RUN | 0.248989 | 0.857428 | 1.305739 | 0.000937 | 0.001234 | 0.001362 |
| is_write_buffered_select.test | RUN | 0.251080 | 0.878896 | 1.354110 | 0.000986 | 0.001171 | 0.001372 |
| local_basic_endpoint.test | LINK | 0.125014 | 0.480949 | 0.672434 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.122939 | 0.481952 | 0.684778 | — | — | — |
| local_connect_pair.test | LINK | 0.341313 | 2.896474 | 2.370563 | — | — | — |
| local_connect_pair_select.test | LINK | 0.337738 | 2.870716 | 2.377214 | — | — | — |
| local_datagram_protocol.test | LINK | 0.470112 | 3.768354 | 3.364902 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.471845 | 3.775356 | 3.374940 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.486137 | 3.707096 | 3.364998 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.483694 | 3.765809 | 3.409159 | — | — | — |
| local_stream_protocol.test | LINK | 0.447176 | 3.560724 | 3.217410 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.453901 | 3.550779 | 3.232393 | — | — | — |
| placeholders.test | LINK | 0.077828 | 0.252008 | 0.327801 | — | — | — |
| placeholders_select.test | LINK | 0.078626 | 0.258057 | 0.346189 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.218781 | 0.729991 | 0.997452 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.220817 | 0.782935 | 1.215789 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.218891 | 0.736217 | 0.977129 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.226929 | 0.786074 | 1.195550 | — | — | — |
| posix_descriptor_base.test | LINK | 0.085028 | 0.266843 | 0.324335 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.085845 | 0.263865 | 0.324042 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.453080 | 3.627941 | 3.111942 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.460806 | 3.699253 | 3.172304 | — | — | — |
| prepend.test | RUN | 0.342176 | 2.931197 | 2.472919 | 0.000980 | 0.001418 | 0.001529 |
| prepend_select.test | RUN | 0.379913 | 3.002843 | 2.478142 | 0.001421 | 0.001527 | 0.001436 |
| random_access_file.test | LINK | 0.288286 | 0.666368 | 0.801158 | — | — | — |
| random_access_file_select.test | LINK | 0.299032 | 0.691715 | 0.987018 | — | — | — |
| read.test | RUN | 2.544979 | 18.682993 | 14.276383 | 0.002325 | 0.001781 | 0.002015 |
| read_select.test | RUN | 2.524382 | 18.302319 | 14.597351 | 0.001972 | 0.001767 | 0.002066 |
| read_at.test | RUN | 2.461893 | 24.350143 | 19.392799 | 0.002290 | 0.002300 | 0.002200 |
| read_at_select.test | RUN | 2.490622 | 23.699171 | 19.248304 | 0.002248 | 0.002386 | 0.002175 |
| read_until.test | RUN | 1.094112 | 7.061163 | 5.217974 | 0.001827 | 0.001483 | 0.001618 |
| read_until_select.test | RUN | 1.121027 | 7.208913 | 5.461701 | 0.001560 | 0.001629 | 0.001427 |
| readable_pipe.test | LINK | 0.536120 | 2.956713 | 2.416192 | — | — | — |
| readable_pipe_select.test | LINK | 0.558388 | 3.140300 | 2.567280 | — | — | — |
| recycling_allocator.test | RUN | 0.153745 | 0.414750 | 0.476894 | 0.001276 | 0.001312 | 0.001178 |
| recycling_allocator_select.test | RUN | 0.157016 | 0.413335 | 0.477650 | 0.001240 | 0.001185 | 0.001348 |
| redirect_disposition.test | LINK | 0.697780 | 4.143298 | 3.663103 | — | — | — |
| redirect_disposition_select.test | LINK | 0.712049 | 4.127157 | 3.651672 | — | — | — |
| redirect_error.test | LINK | 0.627855 | 3.417104 | 3.172082 | — | — | — |
| redirect_error_select.test | LINK | 0.644142 | 3.432614 | 3.162602 | — | — | — |
| registered_buffer.test | LINK | 0.152520 | 0.326911 | 0.426423 | — | — | — |
| registered_buffer_select.test | LINK | 0.153090 | 0.334552 | 0.428383 | — | — | — |
| signal_set.test | RUN | 0.511315 | 2.875671 | 2.291381 | 0.001459 | 0.001339 | 0.001323 |
| signal_set_select.test | RUN | 0.535558 | 3.000774 | 2.527297 | 0.001455 | 0.001377 | 0.001378 |
| signal_set_base.test | LINK | 0.122731 | 0.264181 | 0.302834 | — | — | — |
| signal_set_base_select.test | LINK | 0.122810 | 0.267265 | 0.304478 | — | — | — |
| socket_base.test | RUN | 0.669550 | 4.206026 | 3.366894 | 0.001501 | 0.001382 | 0.001540 |
| socket_base_select.test | RUN | 0.669691 | 4.125999 | 3.371584 | 0.001375 | 0.001413 | 0.001477 |
| spawn.test | RUN | 1.118575 | 6.998463 | 5.937079 | 0.001522 | 0.001497 | 0.001653 |
| spawn_select.test | RUN | 1.141257 | 7.007492 | 5.927908 | 0.001755 | 0.001493 | 0.001616 |
| static_thread_pool.test | RUN | 0.279343 | 0.638804 | 0.757805 | 0.001287 | 0.001263 | 0.001157 |
| static_thread_pool_select.test | RUN | 0.291037 | 0.680199 | 0.971973 | 0.001462 | 0.001233 | 0.001194 |
| steady_timer.test | LINK | 0.313018 | 0.717667 | 1.041004 | — | — | — |
| steady_timer_select.test | LINK | 0.316561 | 0.746764 | 1.066199 | — | — | — |
| strand.test | RUN | 0.705880 | 3.916703 | 3.529350 | 0.002216 | 0.002246 | 0.002217 |
| strand_select.test | RUN | 0.713732 | 3.929059 | 3.566042 | 0.002096 | 0.002054 | 0.002286 |
| stream_file.test | LINK | 0.299355 | 0.658050 | 0.789585 | — | — | — |
| stream_file_select.test | LINK | 0.305634 | 0.633078 | 0.999296 | — | — | — |
| streambuf.test | RUN | 0.150543 | 0.423912 | 0.555436 | 0.000931 | 0.000964 | 0.001252 |
| streambuf_select.test | RUN | 0.166409 | 0.374189 | 0.396068 | 0.000939 | 0.000889 | 0.000966 |
| system_timer.test | LINK | 0.453043 | 2.526706 | 2.311002 | — | — | — |
| system_timer_select.test | LINK | 0.458355 | 2.462391 | 2.086366 | — | — | — |
| system_context.test | LINK | 0.192642 | 0.430406 | 0.477672 | — | — | — |
| system_context_select.test | LINK | 0.200558 | 0.449682 | 0.609339 | — | — | — |
| system_executor.test | LINK | 0.261939 | 1.420840 | 0.963359 | — | — | — |
| system_executor_select.test | LINK | 0.269460 | 1.375438 | 1.077588 | — | — | — |
| this_coro.test | LINK | 0.073947 | 0.156738 | 0.186409 | — | — | — |
| this_coro_select.test | LINK | 0.073658 | 0.156508 | 0.188038 | — | — | — |
| thread_pool.test | RUN | 0.314371 | 1.828367 | 1.279568 | 0.001673 | 0.001544 | 0.001608 |
| thread_pool_select.test | RUN | 0.319232 | 1.831121 | 1.360703 | 0.001607 | 0.001536 | 0.001630 |
| time_traits.test | LINK | 0.158388 | 0.329221 | 0.388343 | — | — | — |
| time_traits_select.test | LINK | 0.157158 | 0.324893 | 0.379656 | — | — | — |
| ts_buffer.test | LINK | 0.155991 | 0.408029 | 0.416409 | — | — | — |
| ts_buffer_select.test | LINK | 0.153464 | 0.535868 | 0.404843 | — | — | — |
| ts_executor.test | LINK | 0.221789 | 0.778903 | 0.652378 | — | — | — |
| ts_executor_select.test | LINK | 0.231643 | 0.830202 | 0.790384 | — | — | — |
| ts_internet.test | LINK | 0.242014 | 0.852027 | 0.881177 | — | — | — |
| ts_internet_select.test | LINK | 0.245834 | 0.864009 | 1.203147 | — | — | — |
| ts_io_context.test | LINK | 0.193876 | 0.646848 | 0.774023 | — | — | — |
| ts_io_context_select.test | LINK | 0.204101 | 0.692267 | 0.976462 | — | — | — |
| ts_net.test | LINK | 0.291071 | 1.014017 | 1.563535 | — | — | — |
| ts_net_select.test | LINK | 0.295721 | 1.031926 | 1.604849 | — | — | — |
| ts_netfwd.test | LINK | 0.290056 | 1.000234 | 1.573652 | — | — | — |
| ts_netfwd_select.test | LINK | 0.294600 | 1.047794 | 1.596534 | — | — | — |
| ts_socket.test | LINK | 0.239617 | 0.799563 | 1.182286 | — | — | — |
| ts_socket_select.test | LINK | 0.241827 | 0.813670 | 1.211455 | — | — | — |
| ts_timer.test | LINK | 0.210636 | 0.709918 | 1.038099 | — | — | — |
| ts_timer_select.test | LINK | 0.214438 | 0.733488 | 1.043059 | — | — | — |
| use_awaitable.test | LINK | 0.071241 | 0.245759 | 0.295207 | — | — | — |
| use_awaitable_select.test | LINK | 0.070805 | 0.237587 | 0.293734 | — | — | — |
| wait_traits.test | LINK | 0.070514 | 0.236464 | 0.293145 | — | — | — |
| wait_traits_select.test | LINK | 0.072073 | 0.239199 | 0.295994 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.071186 | 0.232254 | 0.293545 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.070196 | 0.237574 | 0.290898 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.071112 | 0.238758 | 0.285209 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.070924 | 0.241689 | 0.291905 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.070500 | 0.237735 | 0.291288 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.069400 | 0.235912 | 0.289909 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.072356 | 0.236160 | 0.291530 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.071161 | 0.232825 | 0.292461 | — | — | — |
| windows_object_handle.test | LINK | 0.199625 | 0.661232 | 0.779734 | — | — | — |
| windows_object_handle_select.test | LINK | 0.208257 | 0.691774 | 0.989028 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.210043 | 0.690134 | 0.863094 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.217194 | 0.734733 | 1.057903 | — | — | — |
| windows_random_access_handle.test | LINK | 0.201848 | 0.656363 | 0.786979 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.209876 | 0.684763 | 0.991559 | — | — | — |
| windows_stream_handle.test | LINK | 0.198270 | 0.651222 | 0.798547 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.209497 | 0.703875 | 0.991832 | — | — | — |
| writable_pipe.test | LINK | 0.374606 | 2.972456 | 2.530050 | — | — | — |
| writable_pipe_select.test | LINK | 0.414881 | 3.027278 | 2.672198 | — | — | — |
| write.test | RUN | 2.495709 | 15.062969 | 14.197140 | 0.001837 | 0.001820 | 0.001906 |
| write_select.test | RUN | 2.508503 | 15.457350 | 13.985131 | 0.001782 | 0.001653 | 0.001785 |
| write_at.test | RUN | 2.448676 | 20.351931 | 17.649223 | 0.002134 | 0.001862 | 0.002009 |
| write_at_select.test | RUN | 2.498297 | 19.974346 | 17.979056 | 0.002375 | 0.001758 | 0.002168 |
| any_executor.test | RUN | 0.825649 | 6.681687 | 5.757032 | 0.001805 | 0.001834 | 0.001625 |
| blocking.test | RUN | 1.486264 | 9.079441 | 11.530758 | 0.003229 | 0.003342 | 0.003538 |
| blocking_adaptation.test | RUN | 0.782555 | 3.803952 | 5.181203 | 0.002121 | 0.002242 | 0.002254 |
| context_as.test | RUN | 0.435017 | 2.552453 | 1.763410 | 0.001605 | 0.001298 | 0.001313 |
| executor.test | RUN | 0.102278 | 0.244220 | 0.326717 | 0.001293 | 0.001201 | 0.001411 |
| inline_exception_handling.test | RUN | 1.405050 | 8.364281 | 11.465875 | 0.002298 | 0.002302 | 0.002362 |
| invocable_archetype.test | RUN | 0.106661 | 0.246565 | 0.294941 | 0.001282 | 0.001244 | 0.001212 |
| mapping.test | RUN | 1.497755 | 7.819196 | 11.563248 | 0.002290 | 0.002322 | 0.002464 |
| outstanding_work.test | RUN | 0.697583 | 3.567987 | 4.986692 | 0.002072 | 0.002156 | 0.002214 |
| prefer_only.test | RUN | 0.238174 | 1.423346 | 1.105290 | 0.001305 | 0.001309 | 0.001360 |
| relationship.test | RUN | 0.564904 | 3.471197 | 4.439994 | 0.001444 | 0.002134 | 0.001526 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.996×, 0.997× | 1.001× |
| clang | 0.992× | 0.995×, 0.989× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001273s | 0.001263s | 0.001258s | byte equality observed |
| any_completion_executor_select.test | 2 | 0.001259s | 0.001212s | 0.001195s | byte equality observed |
| any_completion_handler.test | 10 | 0.001017s | 0.001029s | 0.000973s | byte equality observed |
| any_completion_handler_select.test | 8 | 0.001017s | 0.001019s | 0.001001s | byte equality observed |
| any_io_executor.test | 10 | 0.001205s | 0.001194s | 0.001178s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001205s | 0.001200s | 0.001127s | byte equality observed |
| append.test | 10 | 0.000980s | 0.000969s | 0.000895s | byte equality observed |
| append_select.test | 9 | 0.000945s | 0.000958s | 0.000935s | byte equality observed |
| as_tuple.test | 10 | 0.001029s | 0.001050s | 0.001003s | byte equality observed |
| as_tuple_select.test | 10 | 0.000970s | 0.000943s | 0.000867s | byte equality observed |
| bind_allocator.test | 1 | 0.001474s | 0.001507s | 0.001459s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001195s | 0.001191s | 0.001070s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000889s | 0.000908s | 0.000899s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000805s | 0.000799s | 0.000791s | byte equality observed |
| bind_executor.test | 1 | 0.001442s | 0.001450s | 0.001545s | byte equality observed |
| bind_executor_select.test | 1 | 0.001779s | 0.001733s | 0.001694s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000903s | 0.000897s | 0.000894s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000889s | 0.000875s | 0.000857s | byte equality observed |
| buffer.test | 10 | 0.000820s | 0.000844s | 0.000840s | byte equality observed |
| buffer_select.test | 10 | 0.000807s | 0.000815s | 0.000820s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001014s | 0.001019s | 0.000990s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000989s | 0.000998s | 0.000996s | byte equality observed |
| buffered_stream.test | 10 | 0.001003s | 0.000988s | 0.000998s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000979s | 0.000993s | 0.000997s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001001s | 0.001019s | 0.001001s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000996s | 0.001007s | 0.000993s | byte equality observed |
| buffers_iterator.test | 10 | 0.000799s | 0.000810s | 0.000829s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000772s | 0.000749s | 0.000774s | byte equality observed |
| cancel_after.test | 1 | 0.003189s | 0.003114s | 0.003342s | byte equality observed |
| cancel_after_select.test | 1 | 0.002720s | 0.002698s | 0.002825s | byte equality observed |
| cancel_at.test | 1 | 0.003397s | 0.003392s | 0.003371s | byte equality observed |
| cancel_at_select.test | 1 | 0.003396s | 0.003285s | 0.003411s | byte equality observed |
| co_composed.test | 10 | 0.000857s | 0.000851s | 0.000853s | byte equality observed |
| co_composed_select.test | 10 | 0.000780s | 0.000780s | 0.000766s | byte equality observed |
| compose.test | 1 | 0.001470s | 0.001520s | 0.001540s | byte equality observed |
| compose_select.test | 1 | 0.001192s | 0.001257s | 0.001201s | byte equality observed |
| composed.test | 1 | 0.001761s | 0.001770s | 0.001775s | byte equality observed |
| composed_select.test | 1 | 0.001356s | 0.001342s | 0.001404s | byte equality observed |
| config.test | 10 | 0.000909s | 0.000882s | 0.000884s | byte equality observed |
| config_select.test | 10 | 0.000899s | 0.000894s | 0.000872s | byte equality observed |
| connect_pipe.test | 10 | 0.000896s | 0.000882s | 0.000874s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000886s | 0.000887s | 0.000886s | byte equality observed |
| consign.test | 10 | 0.000876s | 0.000853s | 0.000831s | byte equality observed |
| consign_select.test | 10 | 0.000828s | 0.000824s | 0.000796s | byte equality observed |
| deadline_timer.test | 1 | 0.002261s | 0.002202s | 0.002248s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001981s | 0.001911s | 0.001916s | byte equality observed |
| deferred.test | 10 | 0.000816s | 0.000828s | 0.000831s | byte equality observed |
| deferred_select.test | 10 | 0.000739s | 0.000733s | 0.000758s | byte equality observed |
| disposition.test | 10 | 0.000789s | 0.000779s | 0.000778s | byte equality observed |
| disposition_select.test | 10 | 0.000759s | 0.000776s | 0.000769s | byte equality observed |
| error.test | 10 | 0.000758s | 0.000761s | 0.000768s | byte equality observed |
| error_select.test | 10 | 0.000751s | 0.000760s | 0.000770s | byte equality observed |
| inline_executor.test | 10 | 0.000762s | 0.000749s | 0.000756s | byte equality observed |
| inline_executor_select.test | 10 | 0.000760s | 0.000764s | 0.000746s | byte equality observed |
| inline_or_executor.test | 10 | 0.000782s | 0.000771s | 0.000762s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000775s | 0.000763s | 0.000743s | byte equality observed |
| io_context.test | 1 | 0.001778s | 0.001752s | 0.001815s | byte equality observed |
| io_context_select.test | 1 | 0.002104s | 0.002090s | 0.002135s | byte equality observed |
| io_context_strand.test | 1 | 0.002070s | 0.002040s | 0.002067s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001733s | 0.001831s | 0.001834s | byte equality observed |
| ip_host_name.test | 10 | 0.000845s | 0.000845s | 0.000821s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000747s | 0.000757s | 0.000727s | byte equality observed |
| ip_icmp.test | 10 | 0.000781s | 0.000770s | 0.000731s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000773s | 0.000777s | 0.000743s | byte equality observed |
| ip_multicast.test | 10 | 0.000843s | 0.000842s | 0.000843s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000818s | 0.000813s | 0.000799s | byte equality observed |
| ip_tcp.test | 10 | 0.001049s | 0.001038s | 0.001026s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001002s | 0.001003s | 0.000987s | byte equality observed |
| ip_udp.test | 10 | 0.000853s | 0.000839s | 0.000843s | byte equality observed |
| ip_udp_select.test | 10 | 0.000834s | 0.000836s | 0.000822s | byte equality observed |
| ip_unicast.test | 10 | 0.000804s | 0.000807s | 0.000800s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000800s | 0.000801s | 0.000780s | byte equality observed |
| ip_v6_only.test | 10 | 0.000818s | 0.000804s | 0.000799s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000806s | 0.000809s | 0.000784s | byte equality observed |
| is_read_buffered.test | 10 | 0.000760s | 0.000745s | 0.000733s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000756s | 0.000734s | 0.000745s | byte equality observed |
| is_write_buffered.test | 10 | 0.000755s | 0.000719s | 0.000736s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000740s | 0.000736s | 0.000733s | byte equality observed |
| prepend.test | 10 | 0.000798s | 0.000811s | 0.000796s | byte equality observed |
| prepend_select.test | 10 | 0.000783s | 0.000788s | 0.000770s | byte equality observed |
| read.test | 10 | 0.001138s | 0.001115s | 0.001060s | byte equality observed |
| read_at.test | 10 | 0.001354s | 0.001445s | 0.001306s | byte equality observed |
| read_at_select.test | 10 | 0.001342s | 0.001428s | 0.001304s | byte equality observed |
| read_select.test | 10 | 0.001182s | 0.001150s | 0.001058s | byte equality observed |
| read_until.test | 10 | 0.000972s | 0.000942s | 0.000878s | byte equality observed |
| read_until_select.test | 10 | 0.000960s | 0.000966s | 0.000877s | byte equality observed |
| recycling_allocator.test | 10 | 0.000810s | 0.000809s | 0.000751s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000793s | 0.000824s | 0.000820s | byte equality observed |
| signal_set.test | 10 | 0.000843s | 0.000869s | 0.000857s | byte equality observed |
| signal_set_select.test | 10 | 0.000829s | 0.000847s | 0.000813s | byte equality observed |
| socket_base.test | 10 | 0.000890s | 0.000911s | 0.000872s | byte equality observed |
| socket_base_select.test | 10 | 0.000890s | 0.000869s | 0.000888s | byte equality observed |
| spawn.test | 10 | 0.000998s | 0.000967s | 0.000956s | byte equality observed |
| spawn_select.test | 10 | 0.000966s | 0.000960s | 0.000950s | byte equality observed |
| static_thread_pool.test | 10 | 0.000822s | 0.000790s | 0.000810s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000765s | 0.000782s | 0.000785s | byte equality observed |
| strand.test | 1 | 0.001762s | 0.001680s | 0.001732s | byte equality observed |
| strand_select.test | 1 | 0.001450s | 0.001427s | 0.001419s | byte equality observed |
| streambuf.test | 10 | 0.000874s | 0.000888s | 0.000888s | byte equality observed |
| streambuf_select.test | 10 | 0.000837s | 0.000822s | 0.000818s | byte equality observed |
| thread_pool.test | 10 | 0.001570s | 0.001546s | 0.001510s | byte equality observed |
| thread_pool_select.test | 10 | 0.001525s | 0.001552s | 0.001544s | byte equality observed |
| write.test | 10 | 0.001230s | 0.001183s | 0.001159s | byte equality observed |
| write_at.test | 10 | 0.001322s | 0.001312s | 0.001309s | byte equality observed |
| write_at_select.test | 10 | 0.001332s | 0.001312s | 0.001280s | byte equality observed |
| write_select.test | 10 | 0.001212s | 0.001147s | 0.001146s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
