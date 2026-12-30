# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.559511 | 3.095458 | 2.570300 | 0.002219 | 0.002185 | 0.002132 |
| any_completion_executor_select.test | RUN | 0.563485 | 3.072627 | 2.692621 | 0.002248 | 0.002158 | 0.002105 |
| any_completion_handler.test | RUN | 0.557442 | 2.840668 | 2.377201 | 0.001767 | 0.001867 | 0.001730 |
| any_completion_handler_select.test | RUN | 0.581338 | 2.936136 | 2.496153 | 0.001504 | 0.001848 | 0.001785 |
| any_io_executor.test | RUN | 0.549123 | 3.327994 | 2.897058 | 0.001690 | 0.002616 | 0.002056 |
| any_io_executor_select.test | RUN | 0.564058 | 3.273500 | 2.889778 | 0.002119 | 0.001835 | 0.002226 |
| append.test | RUN | 0.474656 | 2.718891 | 2.167440 | 0.001468 | 0.001882 | 0.001748 |
| append_select.test | RUN | 0.492032 | 2.787899 | 2.150784 | 0.001646 | 0.001467 | 0.001700 |
| as_tuple.test | RUN | 0.630616 | 3.334922 | 2.999147 | 0.001775 | 0.001858 | 0.001765 |
| as_tuple_select.test | RUN | 0.628495 | 3.383332 | 3.009044 | 0.003177 | 0.001672 | 0.001758 |
| associated_allocator.test | LINK | 0.134382 | 0.264376 | 0.326650 | — | — | — |
| associated_allocator_select.test | LINK | 0.137418 | 0.268167 | 0.319779 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.151112 | 0.293843 | 0.344253 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.185776 | 0.294626 | 0.371189 | — | — | — |
| associated_executor.test | LINK | 0.226996 | 0.495342 | 0.583645 | — | — | — |
| associated_executor_select.test | LINK | 0.211631 | 0.500756 | 0.584434 | — | — | — |
| associated_immediate_executor.test | LINK | 0.194886 | 0.470824 | 0.546119 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.195692 | 0.489753 | 0.490941 | — | — | — |
| associator.test | LINK | 0.113183 | 0.229964 | 0.277815 | — | — | — |
| associator_select.test | LINK | 0.112639 | 0.244935 | 0.269361 | — | — | — |
| awaitable.test | LINK | 0.111852 | 0.231886 | 0.266730 | — | — | — |
| awaitable_select.test | LINK | 0.116202 | 0.233738 | 0.265867 | — | — | — |
| basic_datagram_socket.test | LINK | 0.318551 | 0.722672 | 0.997916 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.325672 | 0.747213 | 1.012586 | — | — | — |
| basic_deadline_timer.test | LINK | 0.395605 | 0.831545 | 1.105758 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.412057 | 0.854177 | 1.133099 | — | — | — |
| basic_file.test | LINK | 0.113480 | 0.232424 | 0.258007 | — | — | — |
| basic_file_select.test | LINK | 0.111171 | 0.225392 | 0.256739 | — | — | — |
| basic_random_access_file.test | LINK | 0.108318 | 0.220794 | 0.259304 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.108515 | 0.221888 | 0.253854 | — | — | — |
| basic_raw_socket.test | LINK | 0.330113 | 0.700900 | 0.982487 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.342788 | 0.728179 | 1.007320 | — | — | — |
| basic_readable_pipe.test | LINK | 0.316260 | 0.670963 | 0.862236 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.326518 | 0.720822 | 1.035062 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.328894 | 0.726739 | 1.014873 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.338652 | 0.756208 | 1.021780 | — | — | — |
| basic_signal_set.test | LINK | 0.305336 | 0.666610 | 0.789496 | — | — | — |
| basic_signal_set_select.test | LINK | 0.318799 | 0.723081 | 0.984732 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.324316 | 0.723090 | 1.026805 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.333178 | 0.738662 | 1.066661 | — | — | — |
| basic_stream_file.test | LINK | 0.109582 | 0.237898 | 0.271473 | — | — | — |
| basic_stream_file_select.test | LINK | 0.113431 | 0.233768 | 0.288899 | — | — | — |
| basic_stream_socket.test | LINK | 0.319769 | 0.715092 | 1.079750 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.331796 | 0.744125 | 1.112917 | — | — | — |
| basic_streambuf.test | LINK | 0.157675 | 0.320917 | 0.435222 | — | — | — |
| basic_streambuf_select.test | LINK | 0.162661 | 0.325661 | 0.425987 | — | — | — |
| basic_waitable_timer.test | LINK | 0.317004 | 0.664737 | 0.975236 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.316367 | 0.662568 | 0.986717 | — | — | — |
| basic_writable_pipe.test | LINK | 0.325706 | 0.667642 | 0.886442 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.334421 | 0.717291 | 1.112327 | — | — | — |
| bind_allocator.test | RUN | 0.521446 | 2.759617 | 2.548942 | 0.002086 | 0.002374 | 0.001864 |
| bind_allocator_select.test | RUN | 0.541698 | 2.825848 | 2.536015 | 0.001835 | 0.001949 | 0.001987 |
| bind_cancellation_slot.test | RUN | 0.546255 | 2.840091 | 2.552413 | 0.001372 | 0.001624 | 0.001414 |
| bind_cancellation_slot_select.test | RUN | 0.552479 | 2.831338 | 2.470963 | 0.001230 | 0.001412 | 0.001378 |
| bind_executor.test | RUN | 0.379189 | 2.019500 | 1.570263 | 0.001808 | 0.002129 | 0.002138 |
| bind_executor_select.test | RUN | 0.384524 | 2.006494 | 1.577653 | 0.001720 | 0.001978 | 0.001849 |
| bind_immediate_executor.test | RUN | 0.271033 | 1.637225 | 0.936114 | 0.001235 | 0.001304 | 0.001204 |
| bind_immediate_executor_select.test | RUN | 0.280360 | 1.598423 | 1.017870 | 0.001198 | 0.001328 | 0.001232 |
| buffer.test | RUN | 0.176856 | 0.640182 | 0.543610 | 0.001219 | 0.001258 | 0.001238 |
| buffer_select.test | RUN | 0.180139 | 0.644135 | 0.551364 | 0.001209 | 0.001288 | 0.001288 |
| buffer_registration.test | LINK | 0.146857 | 0.330532 | 0.336792 | — | — | — |
| buffer_registration_select.test | LINK | 0.146760 | 0.327326 | 0.334220 | — | — | — |
| buffered_read_stream.test | RUN | 0.620856 | 3.982818 | 3.171896 | 0.001778 | 0.002311 | 0.002143 |
| buffered_read_stream_select.test | RUN | 0.633794 | 4.198723 | 2.981554 | 0.001569 | 0.002136 | 0.002117 |
| buffered_stream.test | RUN | 0.771625 | 6.666580 | 6.068002 | 0.002122 | 0.002363 | 0.001884 |
| buffered_stream_select.test | RUN | 0.785208 | 6.671464 | 5.877404 | 0.001957 | 0.002354 | 0.002220 |
| buffered_write_stream.test | RUN | 1.002769 | 5.693003 | 5.279510 | 0.002158 | 0.002354 | 0.001993 |
| buffered_write_stream_select.test | RUN | 1.008518 | 5.757763 | 5.043904 | 0.002060 | 0.002368 | 0.002074 |
| buffers_iterator.test | RUN | 0.252836 | 0.501465 | 0.802393 | 0.001466 | 0.001786 | 0.001504 |
| buffers_iterator_select.test | RUN | 0.260914 | 0.515388 | 0.793985 | 0.001556 | 0.001792 | 0.001639 |
| cancel_after.test | RUN | 0.830385 | 4.532522 | 3.904905 | 0.002938 | 0.003510 | 0.003958 |
| cancel_after_select.test | RUN | 0.834062 | 4.518269 | 3.843409 | 0.003061 | 0.003190 | 0.003955 |
| cancel_at.test | RUN | 0.703500 | 4.248953 | 3.880270 | 0.002695 | 0.002795 | 0.003870 |
| cancel_at_select.test | RUN | 0.666474 | 4.114814 | 3.808397 | 0.002255 | 0.002716 | 0.003268 |
| cancellation_signal.test | LINK | 0.099758 | 0.206349 | 0.279261 | — | — | — |
| cancellation_signal_select.test | LINK | 0.103566 | 0.208150 | 0.327279 | — | — | — |
| cancellation_state.test | LINK | 0.099064 | 0.202337 | 0.329789 | — | — | — |
| cancellation_state_select.test | LINK | 0.103077 | 0.199719 | 0.345841 | — | — | — |
| cancellation_type.test | LINK | 0.107338 | 0.191342 | 0.262464 | — | — | — |
| cancellation_type_select.test | LINK | 0.107017 | 0.172419 | 0.274516 | — | — | — |
| co_composed.test | RUN | 0.112441 | 0.201759 | 0.281964 | 0.001385 | 0.001670 | 0.001752 |
| co_composed_select.test | RUN | 0.111312 | 0.221124 | 0.260485 | 0.001472 | 0.001332 | 0.001370 |
| co_spawn.test | LINK | 0.110793 | 0.220606 | 0.266951 | — | — | — |
| co_spawn_select.test | LINK | 0.107494 | 0.218765 | 0.268648 | — | — | — |
| completion_condition.test | LINK | 0.138874 | 0.364170 | 0.376905 | — | — | — |
| completion_condition_select.test | LINK | 0.140971 | 0.370334 | 0.376152 | — | — | — |
| compose.test | RUN | 0.638757 | 3.438142 | 3.113402 | 0.001892 | 0.002299 | 0.002367 |
| compose_select.test | RUN | 0.644604 | 3.402301 | 3.051327 | 0.001571 | 0.002094 | 0.002283 |
| composed.test | RUN | 0.636050 | 3.413227 | 3.019839 | 0.001702 | 0.001996 | 0.002072 |
| composed_select.test | RUN | 0.636107 | 3.323973 | 3.020428 | 0.001602 | 0.001700 | 0.001962 |
| config.test | RUN | 0.342580 | 2.064151 | 1.359138 | 0.001705 | 0.001588 | 0.001948 |
| config_select.test | RUN | 0.373464 | 2.149733 | 1.531234 | 0.001481 | 0.001793 | 0.001864 |
| connect.test | LINK | 1.171851 | 7.113581 | 6.347488 | — | — | — |
| connect_select.test | LINK | 1.161366 | 7.075128 | 6.432742 | — | — | — |
| connect_pipe.test | RUN | 0.598933 | 2.706284 | 2.406993 | 0.001710 | 0.001962 | 0.001883 |
| connect_pipe_select.test | RUN | 0.634261 | 2.812797 | 2.527015 | 0.001801 | 0.001850 | 0.001792 |
| consign.test | RUN | 0.476203 | 2.717433 | 2.056893 | 0.001889 | 0.001821 | 0.001669 |
| consign_select.test | RUN | 0.475326 | 2.774455 | 2.046425 | 0.001854 | 0.001994 | 0.001619 |
| coroutine.test | LINK | 0.111512 | 0.273478 | 0.301386 | — | — | — |
| coroutine_select.test | LINK | 0.120010 | 0.275449 | 0.302198 | — | — | — |
| deadline_timer.test | RUN | 0.726622 | 3.672544 | 3.058013 | 0.002869 | 0.003350 | 0.003459 |
| deadline_timer_select.test | RUN | 0.733259 | 3.624583 | 3.023894 | 0.002706 | 0.002806 | 0.003064 |
| deferred.test | RUN | 0.123399 | 0.253304 | 0.300148 | 0.001536 | 0.001802 | 0.001561 |
| deferred_select.test | RUN | 0.123232 | 0.256328 | 0.292663 | 0.001541 | 0.001711 | 0.001740 |
| detached.test | LINK | 0.136323 | 0.280181 | 0.321376 | — | — | — |
| detached_select.test | LINK | 0.148057 | 0.289399 | 0.331884 | — | — | — |
| disposition.test | RUN | 0.139241 | 0.688083 | 0.594809 | 0.001192 | 0.001841 | 0.001880 |
| disposition_select.test | RUN | 0.135887 | 0.679042 | 0.591971 | 0.001191 | 0.001830 | 0.001798 |
| error.test | RUN | 0.119935 | 0.672855 | 0.553592 | 0.001226 | 0.002039 | 0.001600 |
| error_select.test | RUN | 0.120397 | 0.680689 | 0.535448 | 0.001309 | 0.001874 | 0.001774 |
| file_base.test | LINK | 0.145599 | 0.542992 | 0.540602 | — | — | — |
| file_base_select.test | LINK | 0.148812 | 0.554375 | 0.472608 | — | — | — |
| fwd_first.test | LINK | 0.342201 | 0.821319 | 1.064315 | — | — | — |
| fwd_last.test | LINK | 0.347599 | 0.762777 | 1.045990 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.130378 | 0.311275 | 0.382192 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.131032 | 0.314072 | 0.379667 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.518763 | 2.797526 | 2.170147 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.513276 | 2.806859 | 2.115426 | — | — | — |
| generic_raw_protocol.test | LINK | 0.519986 | 2.791459 | 2.207079 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.506520 | 2.878933 | 2.114114 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.444730 | 2.367027 | 1.955792 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.444580 | 2.387797 | 1.900380 | — | — | — |
| generic_stream_protocol.test | LINK | 0.472510 | 2.551607 | 2.033885 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.474959 | 2.608169 | 2.012770 | — | — | — |
| high_resolution_timer.test | LINK | 0.262072 | 0.470592 | 0.629883 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.262287 | 0.496282 | 0.633608 | — | — | — |
| immediate.test | LINK | 0.152542 | 0.367975 | 0.376741 | — | — | — |
| immediate_select.test | LINK | 0.154437 | 0.371536 | 0.370336 | — | — | — |
| inline_executor.test | RUN | 0.190990 | 0.576010 | 0.570854 | 0.001374 | 0.001420 | 0.001314 |
| inline_executor_select.test | RUN | 0.193514 | 0.574766 | 0.560124 | 0.001488 | 0.001350 | 0.001156 |
| inline_or_executor.test | RUN | 0.338642 | 1.698468 | 1.074566 | 0.001271 | 0.001505 | 0.001230 |
| inline_or_executor_select.test | RUN | 0.317138 | 1.758984 | 1.174435 | 0.001266 | 0.001387 | 0.001469 |
| io_context.test | RUN | 0.428348 | 2.585880 | 1.934422 | 0.002034 | 0.002380 | 0.002002 |
| io_context_select.test | RUN | 0.431785 | 2.510583 | 1.933359 | 0.001809 | 0.002061 | 0.001873 |
| io_context_strand.test | RUN | 0.409121 | 2.178051 | 1.742232 | 0.002110 | 0.002220 | 0.002018 |
| io_context_strand_select.test | RUN | 0.442171 | 2.113426 | 1.748304 | 0.001816 | 0.001825 | 0.001891 |
| ip_address.test | LINK | 0.156858 | 0.488155 | 0.455302 | — | — | — |
| ip_address_select.test | LINK | 0.160931 | 0.479533 | 0.456524 | — | — | — |
| ip_address_v4.test | LINK | 0.159960 | 0.514052 | 0.827642 | — | — | — |
| ip_address_v4_select.test | LINK | 0.160578 | 0.511086 | 0.849810 | — | — | — |
| ip_address_v6.test | LINK | 0.190640 | 0.664349 | 1.040573 | — | — | — |
| ip_address_v6_select.test | LINK | 0.188726 | 0.665888 | 1.037475 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.140863 | 0.419692 | 0.624648 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.141586 | 0.347246 | 0.620843 | — | — | — |
| ip_basic_resolver.test | LINK | 0.216121 | 0.699560 | 0.967773 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.222454 | 0.710196 | 0.984042 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.086734 | 0.232804 | 0.268629 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.080117 | 0.234119 | 0.264521 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.142799 | 0.472262 | 0.627256 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.148841 | 0.483535 | 0.626733 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.172323 | 0.448099 | 0.598788 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.145566 | 0.457682 | 0.599668 | — | — | — |
| ip_host_name.test | RUN | 0.146876 | 0.609330 | 0.689716 | 0.001265 | 0.001798 | 0.001370 |
| ip_host_name_select.test | RUN | 0.148734 | 0.621669 | 0.684383 | 0.001232 | 0.001640 | 0.001487 |
| ip_icmp.test | RUN | 0.659564 | 5.859888 | 4.575185 | 0.001239 | 0.001852 | 0.001395 |
| ip_icmp_select.test | RUN | 0.650312 | 5.990777 | 4.449562 | 0.001204 | 0.001898 | 0.001699 |
| ip_multicast.test | RUN | 0.371530 | 2.911236 | 2.474694 | 0.001418 | 0.001657 | 0.001645 |
| ip_multicast_select.test | RUN | 0.386433 | 2.900868 | 2.470902 | 0.001322 | 0.001933 | 0.001611 |
| ip_resolver_query_base.test | LINK | 0.091904 | 0.258824 | 0.290812 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.095359 | 0.256002 | 0.289364 | — | — | — |
| ip_tcp.test | RUN | 0.965436 | 8.415244 | 7.202554 | 0.001973 | 0.002548 | 0.002296 |
| ip_tcp_select.test | RUN | 0.947393 | 8.730601 | 6.977517 | 0.001778 | 0.002584 | 0.002415 |
| ip_udp.test | RUN | 0.687906 | 6.082996 | 4.809424 | 0.001434 | 0.001949 | 0.001610 |
| ip_udp_select.test | RUN | 0.677466 | 6.215783 | 4.719139 | 0.001306 | 0.002029 | 0.001782 |
| ip_unicast.test | RUN | 0.341088 | 2.572375 | 2.223423 | 0.001375 | 0.002007 | 0.001792 |
| ip_unicast_select.test | RUN | 0.341354 | 2.650453 | 2.173187 | 0.001216 | 0.002000 | 0.001761 |
| ip_v6_only.test | RUN | 0.347718 | 2.662649 | 2.284466 | 0.001361 | 0.001832 | 0.001494 |
| ip_v6_only_select.test | RUN | 0.349646 | 2.760991 | 2.186541 | 0.001291 | 0.002020 | 0.001762 |
| is_read_buffered.test | RUN | 0.258595 | 0.830357 | 1.217588 | 0.001288 | 0.001597 | 0.001404 |
| is_read_buffered_select.test | RUN | 0.256264 | 0.816496 | 1.219509 | 0.001164 | 0.001859 | 0.001296 |
| is_write_buffered.test | RUN | 0.251910 | 0.806624 | 1.185332 | 0.001268 | 0.001661 | 0.001612 |
| is_write_buffered_select.test | RUN | 0.254316 | 0.845081 | 1.181435 | 0.001120 | 0.001813 | 0.001522 |
| local_basic_endpoint.test | LINK | 0.130867 | 0.447281 | 0.608207 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.134863 | 0.451850 | 0.608610 | — | — | — |
| local_connect_pair.test | LINK | 0.320846 | 2.617359 | 2.158457 | — | — | — |
| local_connect_pair_select.test | LINK | 0.324698 | 2.634123 | 2.133860 | — | — | — |
| local_datagram_protocol.test | LINK | 0.440873 | 3.524107 | 3.056856 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.446013 | 3.583863 | 2.951511 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.447835 | 3.559112 | 2.991796 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.452204 | 3.617869 | 2.957193 | — | — | — |
| local_stream_protocol.test | LINK | 0.421427 | 3.379335 | 2.867146 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.427871 | 3.355366 | 2.748375 | — | — | — |
| placeholders.test | LINK | 0.086052 | 0.255908 | 0.304074 | — | — | — |
| placeholders_select.test | LINK | 0.087950 | 0.251540 | 0.288029 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.230492 | 0.678710 | 0.892263 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.241364 | 0.732931 | 1.059596 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.230329 | 0.692899 | 0.872620 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.231233 | 0.722295 | 1.063203 | — | — | — |
| posix_descriptor_base.test | LINK | 0.097181 | 0.261863 | 0.275334 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.095939 | 0.272738 | 0.284495 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.430439 | 3.303208 | 2.789661 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.429915 | 3.295109 | 2.814590 | — | — | — |
| prepend.test | RUN | 0.435234 | 2.660661 | 2.203707 | 0.001544 | 0.001822 | 0.001581 |
| prepend_select.test | RUN | 0.460554 | 2.745418 | 2.152090 | 0.001433 | 0.001622 | 0.001684 |
| random_access_file.test | LINK | 0.290650 | 0.611012 | 0.714342 | — | — | — |
| random_access_file_select.test | LINK | 0.305039 | 0.641840 | 0.885135 | — | — | — |
| read.test | RUN | 2.252167 | 16.532218 | 12.879556 | 0.002302 | 0.002231 | 0.002246 |
| read_select.test | RUN | 2.271419 | 16.511664 | 13.007015 | 0.002200 | 0.001956 | 0.002190 |
| read_at.test | RUN | 2.231276 | 24.780744 | 17.906830 | 0.002228 | 0.003096 | 0.002400 |
| read_at_select.test | RUN | 2.219845 | 24.462997 | 17.989600 | 0.002103 | 0.002791 | 0.002369 |
| read_until.test | RUN | 0.996277 | 6.310258 | 4.677877 | 0.001724 | 0.001825 | 0.002150 |
| read_until_select.test | RUN | 1.007621 | 6.420370 | 4.859521 | 0.001930 | 0.002119 | 0.001970 |
| readable_pipe.test | LINK | 0.497370 | 2.717207 | 2.195131 | — | — | — |
| readable_pipe_select.test | LINK | 0.520094 | 2.841072 | 2.278274 | — | — | — |
| recycling_allocator.test | RUN | 0.158402 | 0.415564 | 0.440283 | 0.001481 | 0.001808 | 0.001522 |
| recycling_allocator_select.test | RUN | 0.161880 | 0.405966 | 0.417018 | 0.001400 | 0.001812 | 0.001552 |
| redirect_disposition.test | LINK | 0.648967 | 3.935886 | 3.368333 | — | — | — |
| redirect_disposition_select.test | LINK | 0.652174 | 3.879263 | 3.375622 | — | — | — |
| redirect_error.test | LINK | 0.607834 | 3.295790 | 2.886654 | — | — | — |
| redirect_error_select.test | LINK | 0.611620 | 3.307649 | 2.935321 | — | — | — |
| registered_buffer.test | LINK | 0.150928 | 0.329219 | 0.397827 | — | — | — |
| registered_buffer_select.test | LINK | 0.159309 | 0.314004 | 0.397648 | — | — | — |
| signal_set.test | RUN | 0.499173 | 2.677928 | 2.166004 | 0.001480 | 0.001840 | 0.001769 |
| signal_set_select.test | RUN | 0.520905 | 2.806663 | 2.380014 | 0.001681 | 0.001746 | 0.001719 |
| signal_set_base.test | LINK | 0.129045 | 0.262428 | 0.282491 | — | — | — |
| signal_set_base_select.test | LINK | 0.132531 | 0.265391 | 0.282423 | — | — | — |
| socket_base.test | RUN | 0.629291 | 4.330680 | 3.139201 | 0.001860 | 0.002166 | 0.001847 |
| socket_base_select.test | RUN | 0.650295 | 4.150983 | 3.066771 | 0.001930 | 0.001770 | 0.001811 |
| spawn.test | RUN | 1.096482 | 6.616539 | 5.344599 | 0.001816 | 0.002110 | 0.001944 |
| spawn_select.test | RUN | 1.115521 | 6.572992 | 5.344429 | 0.001865 | 0.002090 | 0.001946 |
| static_thread_pool.test | RUN | 0.343839 | 0.643585 | 0.649471 | 0.001696 | 0.001790 | 0.001604 |
| static_thread_pool_select.test | RUN | 0.356565 | 0.680809 | 0.870043 | 0.001326 | 0.002185 | 0.001591 |
| steady_timer.test | LINK | 0.306933 | 0.710882 | 0.944858 | — | — | — |
| steady_timer_select.test | LINK | 0.308261 | 0.728232 | 0.950658 | — | — | — |
| strand.test | RUN | 0.652856 | 3.730003 | 3.130303 | 0.002159 | 0.002622 | 0.002416 |
| strand_select.test | RUN | 0.656823 | 3.703289 | 3.094576 | 0.002210 | 0.002536 | 0.002186 |
| stream_file.test | LINK | 0.296353 | 0.660719 | 0.750066 | — | — | — |
| stream_file_select.test | LINK | 0.306698 | 0.695777 | 0.912603 | — | — | — |
| streambuf.test | RUN | 0.153214 | 0.447283 | 0.505924 | 0.001178 | 0.001429 | 0.001192 |
| streambuf_select.test | RUN | 0.133108 | 0.386488 | 0.365914 | 0.002076 | 0.001395 | 0.001174 |
| system_timer.test | LINK | 0.513214 | 2.453992 | 1.931223 | — | — | — |
| system_timer_select.test | LINK | 0.466167 | 2.449626 | 1.814958 | — | — | — |
| system_context.test | LINK | 0.196517 | 0.409800 | 0.427420 | — | — | — |
| system_context_select.test | LINK | 0.206652 | 0.451708 | 0.549089 | — | — | — |
| system_executor.test | LINK | 0.263561 | 1.382948 | 0.846503 | — | — | — |
| system_executor_select.test | LINK | 0.272534 | 1.360756 | 1.013574 | — | — | — |
| this_coro.test | LINK | 0.085049 | 0.161555 | 0.186330 | — | — | — |
| this_coro_select.test | LINK | 0.081634 | 0.161793 | 0.185529 | — | — | — |
| thread_pool.test | RUN | 0.308410 | 1.770453 | 1.185994 | 0.002232 | 0.002462 | 0.002597 |
| thread_pool_select.test | RUN | 0.326829 | 1.777352 | 1.312783 | 0.002233 | 0.002568 | 0.002509 |
| time_traits.test | LINK | 0.172788 | 0.332736 | 0.372827 | — | — | — |
| time_traits_select.test | LINK | 0.175440 | 0.330681 | 0.369407 | — | — | — |
| ts_buffer.test | LINK | 0.166563 | 0.385807 | 0.396842 | — | — | — |
| ts_buffer_select.test | LINK | 0.165559 | 0.458675 | 0.399123 | — | — | — |
| ts_executor.test | LINK | 0.225807 | 0.781590 | 0.621587 | — | — | — |
| ts_executor_select.test | LINK | 0.256968 | 0.810806 | 0.746907 | — | — | — |
| ts_internet.test | LINK | 0.243896 | 0.848596 | 0.900614 | — | — | — |
| ts_internet_select.test | LINK | 0.251204 | 0.860111 | 0.867775 | — | — | — |
| ts_io_context.test | LINK | 0.203517 | 0.639904 | 0.746097 | — | — | — |
| ts_io_context_select.test | LINK | 0.216651 | 0.668088 | 0.918628 | — | — | — |
| ts_net.test | LINK | 0.289325 | 0.990668 | 1.460953 | — | — | — |
| ts_net_select.test | LINK | 0.304893 | 0.998210 | 1.472179 | — | — | — |
| ts_netfwd.test | LINK | 0.290436 | 0.978328 | 1.428734 | — | — | — |
| ts_netfwd_select.test | LINK | 0.299540 | 0.999519 | 1.458216 | — | — | — |
| ts_socket.test | LINK | 0.233485 | 0.776862 | 1.053965 | — | — | — |
| ts_socket_select.test | LINK | 0.240378 | 0.775161 | 1.106759 | — | — | — |
| ts_timer.test | LINK | 0.219967 | 0.694484 | 0.918093 | — | — | — |
| ts_timer_select.test | LINK | 0.236739 | 0.688239 | 0.984898 | — | — | — |
| use_awaitable.test | LINK | 0.076822 | 0.231893 | 0.255128 | — | — | — |
| use_awaitable_select.test | LINK | 0.085630 | 0.234923 | 0.270384 | — | — | — |
| wait_traits.test | LINK | 0.103128 | 0.233350 | 0.261486 | — | — | — |
| wait_traits_select.test | LINK | 0.082585 | 0.232024 | 0.282945 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.082486 | 0.231445 | 0.274484 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.079354 | 0.236516 | 0.280750 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.079314 | 0.238718 | 0.273391 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.085645 | 0.237176 | 0.252282 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.087430 | 0.237806 | 0.282881 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.081008 | 0.243548 | 0.268859 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.082679 | 0.234750 | 0.269688 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.100308 | 0.235335 | 0.264779 | — | — | — |
| windows_object_handle.test | LINK | 0.211333 | 0.648385 | 0.702685 | — | — | — |
| windows_object_handle_select.test | LINK | 0.211813 | 0.698534 | 0.883250 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.208250 | 0.669256 | 0.785792 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.213864 | 0.734400 | 0.944455 | — | — | — |
| windows_random_access_handle.test | LINK | 0.208167 | 0.663544 | 0.711665 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.212486 | 0.712392 | 0.883081 | — | — | — |
| windows_stream_handle.test | LINK | 0.204882 | 0.664964 | 0.714038 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.260001 | 0.743211 | 0.899020 | — | — | — |
| writable_pipe.test | LINK | 0.518764 | 2.821627 | 2.269655 | — | — | — |
| writable_pipe_select.test | LINK | 0.550811 | 2.878769 | 2.365978 | — | — | — |
| write.test | RUN | 2.250298 | 14.371089 | 13.005482 | 0.002275 | 0.002339 | 0.002570 |
| write_select.test | RUN | 2.269882 | 14.478626 | 13.172901 | 0.002394 | 0.002528 | 0.002280 |
| write_at.test | RUN | 2.235288 | 22.143245 | 17.507405 | 0.002580 | 0.002617 | 0.002561 |
| write_at_select.test | RUN | 2.229877 | 21.683812 | 17.533563 | 0.002300 | 0.002542 | 0.002593 |
| any_executor.test | RUN | 0.759323 | 7.084784 | 5.332389 | 0.002496 | 0.002556 | 0.002492 |
| blocking.test | RUN | 1.383051 | 8.278735 | 10.118852 | 0.007796 | 0.006493 | 0.006717 |
| blocking_adaptation.test | RUN | 0.711401 | 3.422263 | 4.700434 | 0.003693 | 0.003525 | 0.003820 |
| context_as.test | RUN | 0.433418 | 2.433637 | 1.698762 | 0.001641 | 0.002024 | 0.001966 |
| executor.test | RUN | 0.119434 | 0.237373 | 0.290699 | 0.001554 | 0.001734 | 0.001784 |
| inline_exception_handling.test | RUN | 1.373424 | 7.192744 | 9.586187 | 0.004425 | 0.004695 | 0.004722 |
| invocable_archetype.test | RUN | 0.117775 | 0.231380 | 0.294642 | 0.001692 | 0.001827 | 0.001709 |
| mapping.test | RUN | 1.268913 | 7.386265 | 10.137220 | 0.004872 | 0.004809 | 0.004921 |
| outstanding_work.test | RUN | 0.644356 | 3.221781 | 4.531218 | 0.003552 | 0.003487 | 0.003607 |
| prefer_only.test | RUN | 0.241943 | 1.306713 | 1.014771 | 0.001736 | 0.001795 | 0.001833 |
| relationship.test | RUN | 0.593283 | 3.125719 | 4.563754 | 0.002494 | 0.003869 | 0.003774 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994×† | 1.032×, 0.956× | 1.016× |
| clang | 0.992×† | 0.964×, 1.020× | 1.071× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 6 | 0.001491s | 0.001486s | 0.001467s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001488s | 0.001471s | 0.001468s | byte equality observed |
| any_completion_handler.test | 9 | 0.001178s | 0.001175s | 0.001112s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001173s | 0.001159s | 0.001129s | byte equality observed |
| any_io_executor.test | 4 | 0.001487s | 0.001437s | 0.001436s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001496s | 0.001461s | 0.001415s | byte equality observed |
| append.test | 10 | 0.001115s | 0.001116s | 0.001094s | byte equality observed |
| append_select.test | 7 | 0.001105s | 0.001090s | 0.001072s | byte equality observed |
| as_tuple.test | 8 | 0.001176s | 0.001179s | 0.001167s | byte equality observed |
| as_tuple_select.test | 10 | 0.001125s | 0.001131s | 0.001087s | byte equality observed |
| bind_allocator.test | 1 | 0.001636s | 0.001579s | 0.001620s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001360s | 0.001283s | 0.001211s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001123s | 0.001066s | 0.001084s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000977s | 0.000977s | 0.000934s | byte equality observed |
| bind_executor.test | 1 | 0.001670s | 0.001679s | 0.001659s | byte equality observed |
| bind_executor_select.test | 1 | 0.001985s | 0.001906s | 0.001944s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001007s | 0.001030s | 0.000956s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000968s | 0.000976s | 0.000960s | byte equality observed |
| buffer.test | 10 | 0.000953s | 0.000943s | 0.000923s | byte equality observed |
| buffer_select.test | 10 | 0.000955s | 0.000947s | 0.000945s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001245s | 0.001205s | 0.001256s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001201s | 0.001185s | 0.001205s | byte equality observed |
| buffered_stream.test | 10 | 0.001216s | 0.001191s | 0.001226s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001211s | 0.001164s | 0.001196s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001233s | 0.001174s | 0.001236s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001200s | 0.001190s | 0.001217s | byte equality observed |
| buffers_iterator.test | 10 | 0.000928s | 0.000882s | 0.000942s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000888s | 0.000868s | 0.000884s | byte equality observed |
| cancel_after.test | 1 | 0.003418s | 0.003069s | 0.003560s | byte equality observed |
| cancel_after_select.test | 1 | 0.002729s | 0.002533s | 0.002641s | byte equality observed |
| cancel_at.test | 1 | 0.003437s | 0.003589s | 0.003609s | byte equality observed |
| cancel_at_select.test | 1 | 0.003397s | 0.003398s | 0.003746s | byte equality observed |
| co_composed.test | 10 | 0.000926s | 0.000975s | 0.000967s | byte equality observed |
| co_composed_select.test | 10 | 0.000892s | 0.000931s | 0.000921s | byte equality observed |
| compose.test | 1 | 0.001566s | 0.001632s | 0.001594s | byte equality observed |
| compose_select.test | 1 | 0.001259s | 0.001254s | 0.001337s | byte equality observed |
| composed.test | 1 | 0.001985s | 0.002066s | 0.002076s | byte equality observed |
| composed_select.test | 1 | 0.001427s | 0.001403s | 0.001468s | byte equality observed |
| config.test | 9 | 0.001011s | 0.001051s | 0.000998s | byte equality observed |
| config_select.test | 8 | 0.000971s | 0.000967s | 0.000958s | byte equality observed |
| connect_pipe.test | 10 | 0.000994s | 0.001002s | 0.001018s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000992s | 0.001005s | 0.001017s | byte equality observed |
| consign.test | 10 | 0.000988s | 0.000979s | 0.000992s | byte equality observed |
| consign_select.test | 10 | 0.000936s | 0.000976s | 0.000924s | byte equality observed |
| deadline_timer.test | 1 | 0.002286s | 0.002396s | 0.002268s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002084s | 0.002124s | 0.002104s | byte equality observed |
| deferred.test | 7 | 0.000926s | 0.000927s | 0.000948s | byte equality observed |
| deferred_select.test | 10 | 0.000855s | 0.000825s | 0.000880s | byte equality observed |
| disposition.test | 10 | 0.000908s | 0.000897s | 0.000906s | byte equality observed |
| disposition_select.test | 10 | 0.000889s | 0.000916s | 0.000915s | byte equality observed |
| error.test | 7 | 0.000867s | 0.000895s | 0.000864s | byte equality observed |
| error_select.test | 7 | 0.000863s | 0.000899s | 0.000872s | byte equality observed |
| inline_executor.test | 8 | 0.000889s | 0.000880s | 0.000868s | byte equality observed |
| inline_executor_select.test | 9 | 0.000887s | 0.000886s | 0.000859s | byte equality observed |
| inline_or_executor.test | 5 | 0.000910s | 0.000905s | 0.000866s | byte equality observed |
| inline_or_executor_select.test | 7 | 0.000886s | 0.000903s | 0.000862s | byte equality observed |
| io_context.test | 1 | 0.001774s | 0.001899s | 0.001868s | byte equality observed |
| io_context_select.test | 1 | 0.002203s | 0.002193s | 0.002250s | byte equality observed |
| io_context_strand.test | 1 | 0.002224s | 0.002210s | 0.002208s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001946s | 0.001961s | 0.001939s | byte equality observed |
| ip_host_name.test | 10 | 0.000908s | 0.000916s | 0.000930s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000857s | 0.000850s | 0.000878s | byte equality observed |
| ip_icmp.test | 10 | 0.000886s | 0.000882s | 0.000903s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000883s | 0.000875s | 0.000879s | byte equality observed |
| ip_multicast.test | 10 | 0.000980s | 0.000942s | 0.000959s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000944s | 0.000924s | 0.000940s | byte equality observed |
| ip_tcp.test | 10 | 0.001346s | 0.001325s | 0.001357s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001271s | 0.001264s | 0.001301s | byte equality observed |
| ip_udp.test | 10 | 0.000977s | 0.000974s | 0.001007s | byte equality observed |
| ip_udp_select.test | 10 | 0.000960s | 0.000954s | 0.000997s | byte equality observed |
| ip_unicast.test | 10 | 0.000940s | 0.000924s | 0.000964s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000924s | 0.000947s | 0.000933s | byte equality observed |
| ip_v6_only.test | 10 | 0.000946s | 0.000959s | 0.000955s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000929s | 0.000942s | 0.000934s | byte equality observed |
| is_read_buffered.test | 10 | 0.000878s | 0.000883s | 0.000890s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000889s | 0.000861s | 0.000881s | byte equality observed |
| is_write_buffered.test | 10 | 0.000889s | 0.000892s | 0.000881s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000877s | 0.000903s | 0.000873s | byte equality observed |
| prepend.test | 10 | 0.000979s | 0.000987s | 0.000956s | byte equality observed |
| prepend_select.test | 10 | 0.000942s | 0.000950s | 0.000941s | byte equality observed |
| read.test | 10 | 0.001343s | 0.001301s | 0.001299s | byte equality observed |
| read_at.test | 10 | 0.001511s | 0.001528s | 0.001461s | byte equality observed |
| read_at_select.test | 10 | 0.001507s | 0.001524s | 0.001444s | byte equality observed |
| read_select.test | 10 | 0.001295s | 0.001287s | 0.001306s | byte equality observed |
| read_until.test | 10 | 0.001091s | 0.001062s | 0.001103s | byte equality observed |
| read_until_select.test | 10 | 0.001108s | 0.001066s | 0.001089s | byte equality observed |
| recycling_allocator.test | 10 | 0.000908s | 0.000905s | 0.000936s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000932s | 0.000892s | 0.000910s | byte equality observed |
| signal_set.test | 10 | 0.000936s | 0.000967s | 0.000924s | byte equality observed |
| signal_set_select.test | 10 | 0.000912s | 0.000923s | 0.000942s | byte equality observed |
| socket_base.test | 10 | 0.001038s | 0.001054s | 0.001037s | byte equality observed |
| socket_base_select.test | 10 | 0.000988s | 0.001007s | 0.001030s | byte equality observed |
| spawn.test | 10 | 0.001093s | 0.001095s | 0.001120s | byte equality observed |
| spawn_select.test | 10 | 0.001095s | 0.001097s | 0.001102s | byte equality observed |
| static_thread_pool.test | 10 | 0.000892s | 0.000904s | 0.000919s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000889s | 0.000865s | 0.000905s | byte equality observed |
| strand.test | 1 | 0.001890s | 0.001802s | 0.001815s | byte equality observed |
| strand_select.test | 1 | 0.001491s | 0.001500s | 0.001517s | byte equality observed |
| streambuf.test | 10 | 0.000972s | 0.000973s | 0.001018s | byte equality observed |
| streambuf_select.test | 10 | 0.000956s | 0.000925s | 0.000969s | byte equality observed |
| thread_pool.test | 10 | 0.001957s | 0.001998s | 0.002017s | byte equality observed |
| thread_pool_select.test | 10 | 0.001937s | 0.001973s | 0.002049s | byte equality observed |
| write.test | 10 | 0.001360s | 0.001383s | 0.001373s | byte equality observed |
| write_at.test | 10 | 0.001455s | 0.001460s | 0.001458s | byte equality observed |
| write_at_select.test | 10 | 0.001428s | 0.001472s | 0.001441s | byte equality observed |
| write_select.test | 10 | 0.001376s | 0.001351s | 0.001361s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
